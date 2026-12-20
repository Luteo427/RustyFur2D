# Записи 1173001–1174000

[По модулям](README.md) · [Предыдущий том](symbols-1173.md) · [Следующий том](symbols-1175.md)

<a id="sym-1173001"></a>

## FLinuxApplication::GetSDLDoubleClickTime

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 243 · prototype

```
const uint32 FLinuxApplication::GetSDLDoubleClickTime()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170818)

<a id="sym-1173002"></a>

## FLinuxApplication::GetSDLDoubleClickRadius

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 244 · prototype

```
const uint32 FLinuxApplication::GetSDLDoubleClickRadius()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170819)

<a id="sym-1173003"></a>

## FLinuxApplication::SDLControllerState::SDLControllerState

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 282 · function

```
FLinuxApplication::SDLControllerState::SDLControllerState()
```

AST · строки 282–287

```
283 Инициализирует — : Controller(nullptr) , DeviceId(INPUTDEVICEID_NONE)
286 Вызывает FMemory::Memzero(AnalogOverThreshold)
```

<a id="sym-1173004"></a>

## FLinuxApplication::SDLControllerState::UpdateHapticEffect

Source/Runtime/ApplicationCore/Public/Linux/LinuxApplication.h, строка 289 · prototype

```
void FLinuxApplication::SDLControllerState::UpdateHapticEffect()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170814)

<a id="sym-1173005"></a>

## FLinuxConsoleOutputDevice::FLinuxConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 36 · prototype

```
FLinuxConsoleOutputDevice::FLinuxConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170820)

Комментарий исходника

```
Constructor, setting console control handler.
```

<a id="sym-1173006"></a>

## FLinuxConsoleOutputDevice::~FLinuxConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 37 · prototype

```
FLinuxConsoleOutputDevice::~FLinuxConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170821)

<a id="sym-1173007"></a>

## FLinuxConsoleOutputDevice::Show

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 44 · prototype

```
void FLinuxConsoleOutputDevice::Show(bool bShowWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170822)

Комментарий исходника

```
Shows or hides the console window.

@param ShowWindow	Whether to show (true) or hide (false) the console window.
```

<a id="sym-1173008"></a>

## FLinuxConsoleOutputDevice::IsShown

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 51 · prototype

```
bool FLinuxConsoleOutputDevice::IsShown()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170823)

Комментарий исходника

```
Returns whether console is currently shown or not

@return true if console is shown, false otherwise
```

<a id="sym-1173009"></a>

## FLinuxConsoleOutputDevice::IsAttached

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 53 · function

```
bool FLinuxConsoleOutputDevice::IsAttached()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1173010"></a>

## FLinuxConsoleOutputDevice::CanBeUsedOnAnyThread

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 55 · prototype

```
bool FLinuxConsoleOutputDevice::CanBeUsedOnAnyThread() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170825)

<a id="sym-1173011"></a>

## FLinuxConsoleOutputDevice::CanBeUsedOnPanicThread

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 56 · prototype

```
bool FLinuxConsoleOutputDevice::CanBeUsedOnPanicThread() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170826)

<a id="sym-1173012"></a>

## FLinuxConsoleOutputDevice::Serialize

Source/Runtime/ApplicationCore/Public/Linux/LinuxConsoleOutputDevice.h, строка 64 · prototype

```
void FLinuxConsoleOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170824)

Комментарий исходника

```
Displays text on the console and scrolls if necessary.

@param Data	Text to display
@param Event	Event type, used for filtering/ suppression
```

<a id="sym-1173013"></a>

## FLinuxCursor::FLinuxCursor

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 15 · prototype

```
FLinuxCursor::FLinuxCursor()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170827)

<a id="sym-1173014"></a>

## FLinuxCursor::~FLinuxCursor

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 17 · prototype

```
FLinuxCursor::~FLinuxCursor()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170828)

<a id="sym-1173015"></a>

## FLinuxCursor::IsCreateCursorFromRGBABufferSupported

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 19 · function

```
bool FLinuxCursor::IsCreateCursorFromRGBABufferSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1173016"></a>

## FLinuxCursor::CreateCursorFromRGBABuffer

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 24 · prototype

```
void * FLinuxCursor::CreateCursorFromRGBABuffer(const FColor * Pixels,int32 Width,int32 Height,FVector2D InHotSpot)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170829)

<a id="sym-1173017"></a>

## FLinuxCursor::GetPosition

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 26 · prototype

```
FVector2D FLinuxCursor::GetPosition() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170831)

<a id="sym-1173018"></a>

## FLinuxCursor::SetPosition

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 28 · prototype

```
void FLinuxCursor::SetPosition(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170834)

<a id="sym-1173019"></a>

## FLinuxCursor::SetType

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 30 · prototype

```
void FLinuxCursor::SetType(const EMouseCursor::Type InNewCursor)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170835)

<a id="sym-1173020"></a>

## FLinuxCursor::GetType

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 32 · function

```
EMouseCursor::Type FLinuxCursor::GetType() const
```

AST · строки 32–35

```
34 Возвращает CurrentType
```

<a id="sym-1173021"></a>

## FLinuxCursor::GetSize

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 37 · prototype

```
void FLinuxCursor::GetSize(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170836)

<a id="sym-1173022"></a>

## FLinuxCursor::Show

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 39 · prototype

```
void FLinuxCursor::Show(bool bShow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170837)

<a id="sym-1173023"></a>

## FLinuxCursor::Lock

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 41 · prototype

```
void FLinuxCursor::Lock(const RECT * const Bounds)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170839)

<a id="sym-1173024"></a>

## FLinuxCursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 43 · prototype

```
void FLinuxCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170841)

<a id="sym-1173025"></a>

## FLinuxCursor::SetCustomShape

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 52 · prototype

```
void FLinuxCursor::SetCustomShape(SDL_HCursor CursorHandle)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170830)

Комментарий исходника

```
Defines a custom cursor shape for the EMouseCursor::Custom type.

@param CursorHandle	A native cursor handle to show when EMouseCursor::Custom is selected.
```

<a id="sym-1173026"></a>

## FLinuxCursor::IsHidden

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 54 · prototype

```
bool FLinuxCursor::IsHidden()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170840)

<a id="sym-1173027"></a>

## FLinuxCursor::InvalidateCaches

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 59 · prototype

```
void FLinuxCursor::InvalidateCaches()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170832)

Комментарий исходника

```
Invalidates whatever cached data cursor may have
```

<a id="sym-1173028"></a>

## FLinuxCursor::SetCachedPosition

Source/Runtime/ApplicationCore/Public/Linux/LinuxCursor.h, строка 62 · prototype

```
void FLinuxCursor::SetCachedPosition(const float X,const float Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170833)

Комментарий исходника

```
Set the internal cached position, setting the cache to valid
```

<a id="sym-1173029"></a>

## FLinuxPlatformApplicationMisc::PreInit

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 9 · prototype

```
void FLinuxPlatformApplicationMisc::PreInit()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170847)

<a id="sym-1173030"></a>

## FLinuxPlatformApplicationMisc::Init

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 10 · prototype

```
void FLinuxPlatformApplicationMisc::Init()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170848)

<a id="sym-1173031"></a>

## FLinuxPlatformApplicationMisc::InitSDL

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 11 · prototype

```
bool FLinuxPlatformApplicationMisc::InitSDL()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170853)

<a id="sym-1173032"></a>

## FLinuxPlatformApplicationMisc::TearDown

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 12 · prototype

```
void FLinuxPlatformApplicationMisc::TearDown()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170857)

<a id="sym-1173033"></a>

## FLinuxPlatformApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 13 · prototype

```
void FLinuxPlatformApplicationMisc::LoadPreInitModules()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170858)

<a id="sym-1173034"></a>

## FLinuxPlatformApplicationMisc::LoadStartupModules

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 14 · prototype

```
void FLinuxPlatformApplicationMisc::LoadStartupModules()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170859)

<a id="sym-1173035"></a>

## FLinuxPlatformApplicationMisc::WindowStyle

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 15 · prototype

```
uint64 FLinuxPlatformApplicationMisc::WindowStyle()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170846)

<a id="sym-1173036"></a>

## FLinuxPlatformApplicationMisc::CreateConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 16 · prototype

```
class:FOutputDeviceConsole * FLinuxPlatformApplicationMisc::CreateConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170860)

<a id="sym-1173037"></a>

## FLinuxPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 17 · prototype

```
class:FOutputDeviceError * FLinuxPlatformApplicationMisc::GetErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170861)

<a id="sym-1173038"></a>

## FLinuxPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 18 · prototype

```
class:FFeedbackContext * FLinuxPlatformApplicationMisc::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170862)

<a id="sym-1173039"></a>

## FLinuxPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 19 · prototype

```
class:GenericApplication * FLinuxPlatformApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170863)

<a id="sym-1173040"></a>

## FLinuxPlatformApplicationMisc::IsThisApplicationForeground

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 20 · prototype

```
bool FLinuxPlatformApplicationMisc::IsThisApplicationForeground()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170864)

<a id="sym-1173041"></a>

## FLinuxPlatformApplicationMisc::PumpMessages

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 21 · prototype

```
void FLinuxPlatformApplicationMisc::PumpMessages(bool bFromMainLoop)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170870)

<a id="sym-1173042"></a>

## FLinuxPlatformApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 22 · prototype

```
bool FLinuxPlatformApplicationMisc::IsScreensaverEnabled()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170871)

<a id="sym-1173043"></a>

## FLinuxPlatformApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 23 · prototype

```
bool FLinuxPlatformApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170872)

<a id="sym-1173044"></a>

## FLinuxPlatformApplicationMisc::GetDPIScaleFactorAtPoint

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 24 · prototype

```
float FLinuxPlatformApplicationMisc::GetDPIScaleFactorAtPoint(float X,float Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170874)

<a id="sym-1173045"></a>

## FLinuxPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 25 · prototype

```
void FLinuxPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170875)

<a id="sym-1173046"></a>

## FLinuxPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 26 · prototype

```
void FLinuxPlatformApplicationMisc::ClipboardPaste(class FString & Dest)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170876)

<a id="sym-1173047"></a>

## FLinuxPlatformApplicationMisc::FullscreenSameAsWindowedFullscreen

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 27 · function

```
bool FLinuxPlatformApplicationMisc::FullscreenSameAsWindowedFullscreen()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1173048"></a>

## FLinuxPlatformApplicationMisc::IsUsingWayland

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 28 · prototype

```
bool FLinuxPlatformApplicationMisc::IsUsingWayland()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170854)

<a id="sym-1173049"></a>

## FLinuxPlatformApplicationMisc::IsUsingX11

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 29 · prototype

```
bool FLinuxPlatformApplicationMisc::IsUsingX11()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170855)

<a id="sym-1173050"></a>

## FLinuxPlatformApplicationMisc::RequiresParentedNotifications

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 30 · prototype

```
bool FLinuxPlatformApplicationMisc::RequiresParentedNotifications()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170856)

<a id="sym-1173051"></a>

## FLinuxPlatformApplicationMisc::EarlyUnixInitialization

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 33 · prototype

```
void FLinuxPlatformApplicationMisc::EarlyUnixInitialization(class FString & OutCommandLine)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170877)

Комментарий исходника

```
Unix specific
```

<a id="sym-1173052"></a>

## FLinuxPlatformApplicationMisc::ShouldIncreaseProcessLimits

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 34 · function

```
bool FLinuxPlatformApplicationMisc::ShouldIncreaseProcessLimits()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1173053"></a>

## FLinuxPlatformApplicationMisc::DeferDestroyWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 39 · prototype

```
void FLinuxPlatformApplicationMisc::DeferDestroyWindow(struct SDL_Window * Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170867)

Комментарий исходника

```
Mark a window for destruction once all RHI surface refs are released. The actual
 SDL_DestroyWindow runs on the game thread in PumpMessages once the refcount reaches
 zero (or a wall-clock backstop elapses). Replaces the old fixed-frame defer.
```

<a id="sym-1173054"></a>

## FLinuxPlatformApplicationMisc::AcquireWindowForRHI

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 46 · prototype

```
uint32 FLinuxPlatformApplicationMisc::AcquireWindowForRHI(void * SdlWindow)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170865)

Комментарий исходника

```
Register that an RHI surface now backs this window. Called from the RHI right after a
 Vulkan surface is created for the window. Thread-safe (RHI thread). Returns the SDL window
 id the ref was recorded under (0 on failure). Release must be keyed on this immutable,
 never-recycled id (the RHI carries it on the window context / swapchain) rather than on a
 pointer that may be stale or reused by destroy time.
```

<a id="sym-1173055"></a>

## FLinuxPlatformApplicationMisc::ReleaseWindowForRHI

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 53 · prototype

```
void FLinuxPlatformApplicationMisc::ReleaseWindowForRHI(uint32 WindowId)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170866)

Комментарий исходника

```
Release an RHI surface ref for the window previously acquired under WindowId. Called from
 the RHI right after the Vulkan surface is destroyed. Thread-safe (RHI thread). Never destroys
 the window itself. Keyed on the immutable, never-recycled SDL window id, so a release that
 arrives after the window is already gone (e.g. via the destroy backstop) is a safe no-op and
 can never decrement a different window's refcount.
```

<a id="sym-1173056"></a>

## FLinuxPlatformApplicationMisc::DeferHideWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 57 · prototype

```
void FLinuxPlatformApplicationMisc::DeferHideWindow(struct SDL_Window * Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170868)

Комментарий исходника

```
Queue SDL_HideWindow for 3 PumpMessages ticks. Caller must set
 UE.window.present_enabled=false on the window first.
```

<a id="sym-1173057"></a>

## FLinuxPlatformApplicationMisc::CancelDeferredHideWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 60 · prototype

```
void FLinuxPlatformApplicationMisc::CancelDeferredHideWindow(struct SDL_Window * Window)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170869)

Комментарий исходника

```
Remove a window from the deferred-hide queue. No-op if not queued.
```

<a id="sym-1173058"></a>

## FLinuxPlatformApplicationMisc::UsingVulkan

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 64 · prototype

```
void FLinuxPlatformApplicationMisc::UsingVulkan()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170878)

Комментарий исходника

```
Informs ApplicationCore that it needs to create Vulkan-compatible windows (mutually exclusive with OpenGL)
```

<a id="sym-1173059"></a>

## FLinuxPlatformApplicationMisc::UsingOpenGL

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformApplicationMisc.h, строка 66 · prototype

```
void FLinuxPlatformApplicationMisc::UsingOpenGL()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170879)

Комментарий исходника

```
Informs ApplicationCore that it needs to create OpenGL-compatible windows (mutually exclusive with Vulkan)
```

<a id="sym-1173060"></a>

## FLinuxPlatformSplash::Show

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformSplash.h, строка 20 · prototype

```
void FLinuxPlatformSplash::Show()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170899)

Комментарий исходника

```
Show the splash screen
```

<a id="sym-1173061"></a>

## FLinuxPlatformSplash::Hide

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformSplash.h, строка 24 · prototype

```
void FLinuxPlatformSplash::Hide()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170900)

Комментарий исходника

```
Hide the splash screen
```

<a id="sym-1173062"></a>

## FLinuxPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Public/Linux/LinuxPlatformSplash.h, строка 33 · prototype

```
void FLinuxPlatformSplash::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170901)

<a id="sym-1173063"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLinuxWindow,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173064"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLinuxWindowType,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173065"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLinuxWindowEvent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173066"></a>

## FLinuxWindow::~FLinuxWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 30 · prototype

```
FLinuxWindow::~FLinuxWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170905)

<a id="sym-1173067"></a>

## FLinuxWindow::Make

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 40 · prototype

```
TSharedRef<FLinuxWindow> FLinuxWindow::Make()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170906)

Комментарий исходника

```
Create a new SDLWindow.

@param SlateWindows		List of all top level Slate windows.  This function will add the owner window to this list.
@param OwnerWindow		The SlateWindow for which we are crating a backing Win32Window
@param InHInstance		Win32 application instance handle
@param InParent			Parent Win32 window; usually NULL.
@param bShowImmediately	True to show this window as soon as its initialized
```

<a id="sym-1173068"></a>

## FLinuxWindow::GetHWnd

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 42 · prototype

```
SDL_HWindow FLinuxWindow::GetHWnd() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170908)

<a id="sym-1173069"></a>

## FLinuxWindow::Initialize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 44 · prototype

```
void FLinuxWindow::Initialize(class FLinuxApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FLinuxWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170909)

<a id="sym-1173070"></a>

## FLinuxWindow::IsRegularWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 47 · prototype

```
bool FLinuxWindow::IsRegularWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170937)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173071"></a>

## FLinuxWindow::IsPopupMenuWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 50 · prototype

```
bool FLinuxWindow::IsPopupMenuWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170938)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173072"></a>

## FLinuxWindow::IsTooltipWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 53 · prototype

```
bool FLinuxWindow::IsTooltipWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170939)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173073"></a>

## FLinuxWindow::IsNotificationWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 56 · prototype

```
bool FLinuxWindow::IsNotificationWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170940)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173074"></a>

## FLinuxWindow::IsTopLevelWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 59 · prototype

```
bool FLinuxWindow::IsTopLevelWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170941)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173075"></a>

## FLinuxWindow::IsModalWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 62 · prototype

```
bool FLinuxWindow::IsModalWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170942)

Комментарий исходника

```
@return true if this is a modal window
```

<a id="sym-1173076"></a>

## FLinuxWindow::IsDialogWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 65 · prototype

```
bool FLinuxWindow::IsDialogWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170943)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173077"></a>

## FLinuxWindow::IsDragAndDropWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 68 · prototype

```
bool FLinuxWindow::IsDragAndDropWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170944)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173078"></a>

## FLinuxWindow::IsUtilityWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 71 · prototype

```
bool FLinuxWindow::IsUtilityWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170945)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173079"></a>

## FLinuxWindow::GetActivationPolicy

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 74 · prototype

```
EWindowActivationPolicy FLinuxWindow::GetActivationPolicy() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170946)

Комментарий исходника

```
@return the window activation policy used when showing the window
```

<a id="sym-1173080"></a>

## FLinuxWindow::IsFocusWhenFirstShown

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 77 · prototype

```
bool FLinuxWindow::IsFocusWhenFirstShown() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170947)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173081"></a>

## FLinuxWindow::GetParent

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 80 · prototype

```
const TSharedPtr<FLinuxWindow> & FLinuxWindow::GetParent() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170950)

Комментарий исходника

```
TODO: describe
```

<a id="sym-1173082"></a>

## FLinuxWindow::GetID

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 83 · prototype

```
uint32 FLinuxWindow::GetID() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170948)

Комментарий исходника

```
Internal ID using for debugging
```

<a id="sym-1173083"></a>

## FLinuxWindow::LogInfo

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 86 · prototype

```
void FLinuxWindow::LogInfo()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170949)

Комментарий исходника

```
Debugging function - dumps window info to log
```

<a id="sym-1173084"></a>

## FLinuxWindow::IsNativeMoving

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 88 · prototype

```
bool FLinuxWindow::IsNativeMoving() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1173085"></a>

## FLinuxWindow::BeginNativeMove

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 89 · prototype

```
bool FLinuxWindow::BeginNativeMove()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173086"></a>

## FLinuxWindow::AfterNativeMove

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 90 · prototype

```
void FLinuxWindow::AfterNativeMove()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173087"></a>

## FLinuxWindow::EndNativeMove

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 91 · prototype

```
void FLinuxWindow::EndNativeMove()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173088"></a>

## FLinuxWindow::IsNativeResizing

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 107 · prototype

```
bool FLinuxWindow::IsNativeResizing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1173089"></a>

## FLinuxWindow::BeginNativeResize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 108 · prototype

```
bool FLinuxWindow::BeginNativeResize(NativeResizeDirection Direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173090"></a>

## FLinuxWindow::AfterNativeResize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 109 · prototype

```
void FLinuxWindow::AfterNativeResize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173091"></a>

## FLinuxWindow::EndNativeResize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 110 · prototype

```
void FLinuxWindow::EndNativeResize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173092"></a>

## FLinuxWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 113 · prototype

```
void FLinuxWindow::ReshapeWindow(int32 X,int32 Y,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170922)

<a id="sym-1173093"></a>

## FLinuxWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 115 · function

```
void * FLinuxWindow::GetOSWindowHandle() const
```

AST · строки 115–115

```
115 Возвращает HWnd
```

<a id="sym-1173094"></a>

## FLinuxWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 118 · prototype

```
bool FLinuxWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170925)

Комментарий исходника

```
not finished
```

<a id="sym-1173095"></a>

## FLinuxWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 120 · prototype

```
void FLinuxWindow::MoveWindowTo(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170913)

<a id="sym-1173096"></a>

## FLinuxWindow::BringToFront

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 122 · prototype

```
void FLinuxWindow::BringToFront(bool bForce=false)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170914)

<a id="sym-1173097"></a>

## FLinuxWindow::Destroy

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 124 · prototype

```
void FLinuxWindow::Destroy()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170915)

<a id="sym-1173098"></a>

## FLinuxWindow::Minimize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 126 · prototype

```
void FLinuxWindow::Minimize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170916)

<a id="sym-1173099"></a>

## FLinuxWindow::Maximize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 128 · prototype

```
void FLinuxWindow::Maximize()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170917)

<a id="sym-1173100"></a>

## FLinuxWindow::Restore

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 130 · prototype

```
void FLinuxWindow::Restore()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170918)

<a id="sym-1173101"></a>

## FLinuxWindow::Show

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 132 · prototype

```
void FLinuxWindow::Show()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170919)

<a id="sym-1173102"></a>

## FLinuxWindow::Hide

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 134 · prototype

```
void FLinuxWindow::Hide()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170920)

<a id="sym-1173103"></a>

## FLinuxWindow::SetWindowMode

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 136 · prototype

```
void FLinuxWindow::SetWindowMode(EWindowMode::Type NewWindowMode)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170923)

<a id="sym-1173104"></a>

## FLinuxWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 138 · function

```
EWindowMode::Type FLinuxWindow::GetWindowMode() const
```

AST · строки 138–138

```
138 Возвращает WindowMode
```

<a id="sym-1173105"></a>

## FLinuxWindow::IsMaximized

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 140 · prototype

```
bool FLinuxWindow::IsMaximized() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170926)

<a id="sym-1173106"></a>

## FLinuxWindow::IsVisible

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 142 · prototype

```
bool FLinuxWindow::IsVisible() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170928)

<a id="sym-1173107"></a>

## FLinuxWindow::IsMinimized

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 144 · prototype

```
bool FLinuxWindow::IsMinimized() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170927)

<a id="sym-1173108"></a>

## FLinuxWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 146 · prototype

```
bool FLinuxWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170929)

<a id="sym-1173109"></a>

## FLinuxWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 148 · prototype

```
void FLinuxWindow::SetWindowFocus()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170930)

<a id="sym-1173110"></a>

## FLinuxWindow::SetOpacity

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 150 · prototype

```
void FLinuxWindow::SetOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170931)

<a id="sym-1173111"></a>

## FLinuxWindow::Enable

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 152 · prototype

```
void FLinuxWindow::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170932)

<a id="sym-1173112"></a>

## FLinuxWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 154 · prototype

```
bool FLinuxWindow::IsPointInWindow(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170933)

<a id="sym-1173113"></a>

## FLinuxWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 156 · prototype

```
int32 FLinuxWindow::GetWindowBorderSize() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170934)

<a id="sym-1173114"></a>

## FLinuxWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 158 · prototype

```
bool FLinuxWindow::IsForegroundWindow() const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170935)

<a id="sym-1173115"></a>

## FLinuxWindow::SetText

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 164 · prototype

```
void FLinuxWindow::SetText(const TCHAR * const Text)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170936)

Комментарий исходника

```
Sets the window text - usually the title but can also be text content for things like controls

@param Text	The window's title or content text
```

<a id="sym-1173116"></a>

## FLinuxWindow::AdjustCachedSize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 167 · prototype

```
void FLinuxWindow::AdjustCachedSize(FVector2D & Size) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170924)

Комментарий исходника

```
@return	Gives the native window a chance to adjust our stored window size before we cache it off
```

<a id="sym-1173117"></a>

## FLinuxWindow::GetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 169 · function

```
float FLinuxWindow::GetDPIScaleFactor() const
```

AST · строки 169–172

```
171 Возвращает DPIScaleFactor
```

<a id="sym-1173118"></a>

## FLinuxWindow::SetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 174 · function

```
void FLinuxWindow::SetDPIScaleFactor(float Value)
```

Выполняет присваивание DPIScaleFactor из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в DPIScaleFactor значение Value
```

<a id="sym-1173119"></a>

## FLinuxWindow::GetNativeBordersSize

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 185 · prototype

```
void FLinuxWindow::GetNativeBordersSize(int32 & OutLeftBorderWidth,int32 & OutTopBorderHeight) const
```

[Разбор связанной реализации](symbols-1171.md#sym-1170951)

Комментарий исходника

```
Returns window border sizes (frame extents).

@param BorderWidth - width of a vertical border (left side)
@param BorderHeight - height of a horizontal border (from the top)
```

<a id="sym-1173120"></a>

## FLinuxWindow::CacheNativeProperties

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 191 · prototype

```
void FLinuxWindow::CacheNativeProperties()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170952)

Комментарий исходника

```
Caches window properties that are too expensive to query all the time.
 (e.g. border sizes)
```

<a id="sym-1173121"></a>

## FLinuxWindow::FLinuxWindow

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 198 · prototype

```
FLinuxWindow::FLinuxWindow()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170907)

Комментарий исходника

```
Protect the constructor; only TSharedRefs of this class can be made.
```

<a id="sym-1173122"></a>

## FLinuxWindow::HitTest

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 261 · prototype

```
SDL_HitTestResult FLinuxWindow::HitTest(SDL_Window * SDLwin,const SDL_Point * point,void * data)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170910)

<a id="sym-1173123"></a>

## FLinuxWindow::ConvertToParentRelativePosition

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 272 · prototype

```
void FLinuxWindow::ConvertToParentRelativePosition(SDL_Window * ThisWindow,int32 & X,int32 & Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170911)

Комментарий исходника

```
Converts screen-absolute coordinates to parent-relative coordinates for popup menu
and tooltip windows. Walks the parent chain to accumulate offsets. For windows that
are not parent-relative, X and Y are left unmodified.

@param ThisWindow	The window whose position is being converted.
@param X				In/out X coordinate to convert.
@param Y				In/out Y coordinate to convert.
```

<a id="sym-1173124"></a>

## FLinuxWindow::GetParentRelativeOffset

Source/Runtime/ApplicationCore/Public/Linux/LinuxWindow.h, строка 284 · prototype

```
void FLinuxWindow::GetParentRelativeOffset(SDL_PropertiesID Props,SDL_Window * StartParent,int32 & X,int32 & Y)
```

[Разбор связанной реализации](symbols-1171.md#sym-1170912)

Комментарий исходника

```
Gets the offset from screen-absolute to parent-relative coordinates during window
creation. If Props indicates the window is not parent-relative, X and Y are set to 0.
Use ConvertToParentRelativePosition() if the window already exists.

@param Props			SDL properties for the window being created.
@param StartParent	The parent window for the window being created.
@param X				Out: X offset to apply.
@param Y				Out: Y offset to apply.
```

<a id="sym-1173125"></a>

## FDeferredMacEvent::FDeferredMacEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 19 · function

```
FDeferredMacEvent::FDeferredMacEvent()
```

AST · строки 19–43

```
20 Инициализирует — : Event(nullptr) , Window(nullptr) , Type(0) , LocationInWindow(FVector2D::ZeroVector) , ModifierFlags(0) , Timestamp(0.0) , WindowNumber(0) , Context(nullptr) , Delta(FVector2D::ZeroVector) , ScrollingDelta(FVector2D::ZeroVector) , ButtonNumber(0) , ClickCount(0) , Phase(NSEventPhaseNone) , MomentumPhase(NSEventPhaseNone) , IsDirectionInvertedFromDevice(false) , Character(0) , CharCode(0) , IsRepeat(false) , IsPrintable(false) , KeyCode(0) , NotificationName(nullptr) , DraggingPasteboard(nullptr)
42 Пустое тело функции.
```

<a id="sym-1173126"></a>

## FDeferredMacEvent::FDeferredMacEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 45 · function

```
FDeferredMacEvent::FDeferredMacEvent(const FDeferredMacEvent & Other)
```

AST · строки 45–69

```
46 Инициализирует — : Event(Other.Event ? [Other.Event retain] : nullptr) , Window(Other.Window) , Type(Other.Type) , LocationInWindow(Other.LocationInWindow) , ModifierFlags(Other.ModifierFlags) , Timestamp(Other.Timestamp) , WindowNumber(Other.WindowNumber) , Context(Other.Context ? [Other.Context retain] : nullptr) , Delta(Other.Delta) , ScrollingDelta(Other.ScrollingDelta) , ButtonNumber(Other.ButtonNumber) , ClickCount(Other.ClickCount) , Phase(Other.Phase) , MomentumPhase(Other.MomentumPhase) , IsDirectionInvertedFromDevice(Other.IsDirectionInvertedFromDevice) , Character(Other.Character) , CharCode(Other.CharCode) , IsRepeat(Other.IsRepeat) , IsPrintable(Other.IsPrintable) , KeyCode(Other.KeyCode) , NotificationName(Other.NotificationName ? [Other.NotificationName retain] : nullptr) , DraggingPasteboard(Other.DraggingPasteboard ? [Other.DraggingPasteboard retain] : nullptr)
68 Пустое тело функции.
```

<a id="sym-1173127"></a>

## FDeferredMacEvent::~FDeferredMacEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 71 · function

```
FDeferredMacEvent::~FDeferredMacEvent()
```

AST с фрагментами · строки 71–90

```
73 Операция — SCOPED_AUTORELEASE_POOL
74 Если (Event)
76   Фрагмент с неоднозначным синтаксисом — [Event release]
76   Операция — ;
78 Если (Context)
80   Фрагмент с неоднозначным синтаксисом — [Context release]
80   Операция — ;
82 Если (NotificationName)
84   Фрагмент с неоднозначным синтаксисом — [NotificationName release]
84   Операция — ;
86 Если (DraggingPasteboard)
88   Фрагмент с неоднозначным синтаксисом — [DraggingPasteboard release]
88   Операция — ;
```

<a id="sym-1173128"></a>

## FMacScreen::FMacScreen

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 130 · function

```
FMacScreen::FMacScreen(NSScreen * InScreen)
```

AST · строки 130–132

```
130 Инициализирует — : Screen([InScreen retain]), Frame(InScreen.frame), VisibleFrame(InScreen.visibleFrame), FramePixels(InScreen.frame), VisibleFramePixels(InScreen.visibleFrame), SafeAreaInsets(InScreen.safeAreaInsets)
132 Пустое тело функции.
```

<a id="sym-1173129"></a>

## FMacScreen::~FMacScreen

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 133 · function

```
FMacScreen::~FMacScreen()
```

AST с фрагментами · строки 133–133

```
133 Фрагмент с неоднозначным синтаксисом — [Screen release]
133 Операция — ;
```

<a id="sym-1173130"></a>

## FMacApplication::CreateMacApplication

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 146 · prototype

```
FMacApplication * FMacApplication::CreateMacApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170996)

<a id="sym-1173131"></a>

## FMacApplication::~FMacApplication

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 150 · prototype

```
FMacApplication::~FMacApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170999)

<a id="sym-1173132"></a>

## FMacApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 154 · prototype

```
void FMacApplication::SetMessageHandler(const TSharedRef<class FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1171.md#sym-1171000)

<a id="sym-1173133"></a>

## FMacApplication::SetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 156 · prototype

```
void FMacApplication::SetAccessibleMessageHandler(const TSharedRef<FGenericAccessibleMessageHandler> & InAccessibleMessageHandler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171001)

<a id="sym-1173134"></a>

## FMacApplication::OnVoiceoverEnabled

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 159 · prototype

```
void FMacApplication::OnVoiceoverEnabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171082)

Комментарий исходника

```
Called when Voiceover is enabled. FMacAccessibilityManager should be the only class to call this
```

<a id="sym-1173135"></a>

## FMacApplication::OnVoiceoverDisabled

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 162 · prototype

```
void FMacApplication::OnVoiceoverDisabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171083)

Комментарий исходника

```
Called when Voiceover is disabled. FMacAccessibilityManager should be the only class to call this
```

<a id="sym-1173136"></a>

## FMacApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 166 · prototype

```
void FMacApplication::PollGameDeviceState(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171002)

<a id="sym-1173137"></a>

## FMacApplication::PumpMessages

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 168 · prototype

```
void FMacApplication::PumpMessages(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171003)

<a id="sym-1173138"></a>

## FMacApplication::ProcessDeferredEvents

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 170 · prototype

```
void FMacApplication::ProcessDeferredEvents(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171005)

<a id="sym-1173139"></a>

## FMacApplication::DismissAllMenusOnGameThread

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 172 · prototype

```
void FMacApplication::DismissAllMenusOnGameThread()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171004)

<a id="sym-1173140"></a>

## FMacApplication::MakeWindow

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 174 · prototype

```
TSharedRef<FGenericWindow> FMacApplication::MakeWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171006)

<a id="sym-1173141"></a>

## FMacApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 176 · prototype

```
void FMacApplication::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171007)

<a id="sym-1173142"></a>

## FMacApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 178 · prototype

```
FModifierKeysState FMacApplication::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171008)

<a id="sym-1173143"></a>

## FMacApplication::IsCursorDirectlyOverSlateWindow

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 180 · prototype

```
bool FMacApplication::IsCursorDirectlyOverSlateWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171009)

<a id="sym-1173144"></a>

## FMacApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 182 · prototype

```
TSharedPtr<FGenericWindow> FMacApplication::GetWindowUnderCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171010)

<a id="sym-1173145"></a>

## FMacApplication::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 184 · prototype

```
void FMacApplication::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171011)

<a id="sym-1173146"></a>

## FMacApplication::IsUsingHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 186 · function

```
bool FMacApplication::IsUsingHighPrecisionMouseMode() const
```

AST · строки 186–186

```
186 Возвращает bUsingHighPrecisionMouseInput
```

<a id="sym-1173147"></a>

## FMacApplication::IsUsingTrackpad

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 188 · function

```
bool FMacApplication::IsUsingTrackpad() const
```

AST · строки 188–188

```
188 Возвращает bUsingTrackpad
```

<a id="sym-1173148"></a>

## FMacApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 190 · prototype

```
bool FMacApplication::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171013)

<a id="sym-1173149"></a>

## FMacApplication::GetWorkArea

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 192 · prototype

```
FPlatformRect FMacApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171014)

<a id="sym-1173150"></a>

## FMacApplication::GetWindowTitleAlignment

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 194 · function

```
EWindowTitleAlignment::Type FMacApplication::GetWindowTitleAlignment() const
```

AST · строки 194–194

```
194 Возвращает EWindowTitleAlignment::Center
```

<a id="sym-1173151"></a>

## FMacApplication::GetWindowTransparencySupport

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 196 · function

```
EWindowTransparency FMacApplication::GetWindowTransparencySupport() const
```

AST · строки 196–196

```
196 Возвращает EWindowTransparency::PerWindow
```

<a id="sym-1173152"></a>

## FMacApplication::GetTextInputMethodSystem

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 198 · function

```
ITextInputMethodSystem * FMacApplication::GetTextInputMethodSystem()
```

Возвращает результат TextInputMethodSystem.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает TextInputMethodSystem.Get()
```

<a id="sym-1173153"></a>

## FMacApplication::SendAnalytics

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 201 · prototype

```
void FMacApplication::SendAnalytics(IAnalyticsProvider * Provider)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171015)

<a id="sym-1173154"></a>

## FMacApplication::StartScopedModalEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 203 · prototype

```
void FMacApplication::StartScopedModalEvent(const FCoreDelegates::FModalWindowContext & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171016)

<a id="sym-1173155"></a>

## FMacApplication::EndScopedModalEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 205 · prototype

```
void FMacApplication::EndScopedModalEvent(const FCoreDelegates::FModalWindowContext & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171017)

<a id="sym-1173156"></a>

## FMacApplication::ResendLastEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 209 · prototype

```
void FMacApplication::ResendLastEvent()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171026)

<a id="sym-1173157"></a>

## FMacApplication::CloseWindow

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 211 · prototype

```
void FMacApplication::CloseWindow(TSharedRef<FMacWindow> Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171018)

<a id="sym-1173158"></a>

## FMacApplication::DeferEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 213 · prototype

```
void FMacApplication::DeferEvent(NSObject * Object)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171019)

<a id="sym-1173159"></a>

## FMacApplication::IsProcessingDeferredEvents

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 215 · function

```
bool FMacApplication::IsProcessingDeferredEvents() const
```

AST · строки 215–215

```
215 Возвращает bIsProcessingDeferredEvents
```

<a id="sym-1173160"></a>

## FMacApplication::FindWindowByNSWindow

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 217 · prototype

```
TSharedPtr<FMacWindow> FMacApplication::FindWindowByNSWindow(FCocoaWindow * WindowHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171020)

<a id="sym-1173161"></a>

## FMacApplication::OnWindowWillResize

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 219 · prototype

```
void FMacApplication::OnWindowWillResize(TSharedRef<FMacWindow> Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171037)

<a id="sym-1173162"></a>

## FMacApplication::InvalidateTextLayout

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 222 · prototype

```
void FMacApplication::InvalidateTextLayout(FCocoaWindow * Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171021)

Комментарий исходника

```
Queues a window for text layout invalidation when safe
```

<a id="sym-1173163"></a>

## FMacApplication::ResetModifierKeys

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 224 · function

```
void FMacApplication::ResetModifierKeys()
```

Выполняет присваивание ModifierKeysFlags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в ModifierKeysFlags значение 0
```

<a id="sym-1173164"></a>

## FMacApplication::ReassociateMouseInput

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 228 · prototype

```
void FMacApplication::ReassociateMouseInput()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171012)

Комментарий исходника

```
Restore mouse input state after macOS state transitions (sleep, minimize, app switch)
 that may silently reset CGAssociate or invalidate GCMouse handlers.
```

<a id="sym-1173165"></a>

## FMacApplication::IsWorkspaceSessionActive

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 230 · function

```
bool FMacApplication::IsWorkspaceSessionActive() const
```

AST · строки 230–230

```
230 Возвращает bIsWorkspaceSessionActive
```

<a id="sym-1173166"></a>

## FMacApplication::SystemModalMode

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 232 · function

```
void FMacApplication::SystemModalMode(bool const bInSystemModalMode)
```

Выполняет присваивание bSystemModalMode из bInSystemModalMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в bSystemModalMode значение bInSystemModalMode
```

<a id="sym-1173167"></a>

## FMacApplication::GetAllWindows

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 234 · function

```
const TArray<TSharedRef<FMacWindow>> & FMacApplication::GetAllWindows() const
```

Границы Ctags · строки 234–234

```
234 Возвращает Windows
```

<a id="sym-1173168"></a>

## FMacApplication::GetWindowsArrayMutex

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 236 · function

```
FCriticalSection & FMacApplication::GetWindowsArrayMutex()
```

Границы Ctags · строки 236–236

```
236 Возвращает WindowsMutex
```

<a id="sym-1173169"></a>

## FMacApplication::OnCursorLock

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 238 · prototype

```
void FMacApplication::OnCursorLock()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171048)

<a id="sym-1173170"></a>

## FMacApplication::IgnoreMouseMoveDelta

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 240 · function

```
void FMacApplication::IgnoreMouseMoveDelta()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bIgnoreMouseMoveDelta, 1. Сам вызов записан как отдельная инструкция.

AST · строки 240–240

```
240 Вызывает FPlatformAtomics::InterlockedExchange(&bIgnoreMouseMoveDelta, 1)
```

<a id="sym-1173171"></a>

## FMacApplication::SetIsRightClickEmulationEnabled

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 242 · function

```
void FMacApplication::SetIsRightClickEmulationEnabled(bool bEnabled)
```

Выполняет присваивание bIsRightClickEmulationEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в bIsRightClickEmulationEnabled значение bEnabled
```

<a id="sym-1173172"></a>

## FMacApplication::OnWindowDidResize

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 244 · prototype

```
void FMacApplication::OnWindowDidResize(TSharedRef<FMacWindow> Window,bool bRestoreMouseCursorLocking=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171038)

<a id="sym-1173173"></a>

## FMacApplication::OnWindowChangedScreen

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 246 · prototype

```
void FMacApplication::OnWindowChangedScreen(TSharedRef<FMacWindow> Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171039)

<a id="sym-1173174"></a>

## FMacApplication::OnWindowOrderedFront

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 248 · prototype

```
void FMacApplication::OnWindowOrderedFront(TSharedRef<FMacWindow> Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171042)

<a id="sym-1173175"></a>

## FMacApplication::OnWindowActivationChanged

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 250 · prototype

```
void FMacApplication::OnWindowActivationChanged(const TSharedRef<FMacWindow> & Window,const EWindowActivation ActivationType)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171043)

<a id="sym-1173176"></a>

## FMacApplication::OnDisplayReconfiguration

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 252 · prototype

```
void FMacApplication::OnDisplayReconfiguration(CGDirectDisplayID Display,CGDisplayChangeSummaryFlags Flags,void * UserInfo)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171023)

<a id="sym-1173177"></a>

## FMacApplication::IsDisplayReconfiguring

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 254 · function

```
bool FMacApplication::IsDisplayReconfiguring() const
```

AST · строки 254–254

```
254 Возвращает bDisplayReconfiguring
```

<a id="sym-1173178"></a>

## FMacApplication::GetInputInterface

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 257 · function

```
IInputInterface * FMacApplication::GetInputInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 257–257

```
257 Возвращает this
```

<a id="sym-1173179"></a>

## FMacApplication::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 261 · prototype

```
void FMacApplication::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171053)

<a id="sym-1173180"></a>

## FMacApplication::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 262 · prototype

```
void FMacApplication::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171054)

<a id="sym-1173181"></a>

## FMacApplication::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 263 · prototype

```
void FMacApplication::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171058)

<a id="sym-1173182"></a>

## FMacApplication::SetLightColor

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 264 · prototype

```
void FMacApplication::SetLightColor(int32 ControllerId,FColor Color)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171055)

<a id="sym-1173183"></a>

## FMacApplication::ResetLightColor

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 265 · prototype

```
void FMacApplication::ResetLightColor(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171056)

<a id="sym-1173184"></a>

## FMacApplication::SetDeviceProperty

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 266 · prototype

```
void FMacApplication::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171057)

<a id="sym-1173185"></a>

## FMacApplication::UpdateScreensArray

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 269 · prototype

```
void FMacApplication::UpdateScreensArray()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171059)

<a id="sym-1173186"></a>

## FMacApplication::FindScreenBySlatePosition

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 271 · prototype

```
FMacScreenRef FMacApplication::FindScreenBySlatePosition(double X,double Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171064)

<a id="sym-1173187"></a>

## FMacApplication::FindScreenByCocoaPosition

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 273 · prototype

```
FMacScreenRef FMacApplication::FindScreenByCocoaPosition(double X,double Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171065)

<a id="sym-1173188"></a>

## FMacApplication::ConvertSlatePositionToCocoa

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 275 · prototype

```
FVector2D FMacApplication::ConvertSlatePositionToCocoa(double X,double Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171066)

<a id="sym-1173189"></a>

## FMacApplication::ConvertCocoaPositionToSlate

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 277 · prototype

```
FVector2D FMacApplication::ConvertCocoaPositionToSlate(double X,double Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171067)

<a id="sym-1173190"></a>

## FMacApplication::ConvertSlatePositionToCGPoint

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 279 · prototype

```
CGPoint FMacApplication::ConvertSlatePositionToCGPoint(double X,double Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171068)

<a id="sym-1173191"></a>

## FMacApplication::CalculateScreenOrigin

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 281 · prototype

```
FVector2D FMacApplication::CalculateScreenOrigin(NSScreen * Screen)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171062)

<a id="sym-1173192"></a>

## FMacApplication::GetPrimaryScreenBackingScaleFactor

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 283 · prototype

```
float FMacApplication::GetPrimaryScreenBackingScaleFactor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171063)

<a id="sym-1173193"></a>

## FMacApplication::TranslateKeyCodeToUniCode

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 288 · prototype

```
unichar FMacApplication::TranslateKeyCodeToUniCode(uint32 KeyCode,uint32 Modifier)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171074)

<a id="sym-1173194"></a>

## FMacApplication::HandleNSEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 292 · prototype

```
NSEvent * FMacApplication::HandleNSEvent(NSEvent * Event)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171022)

<a id="sym-1173195"></a>

## FMacApplication::MTContactCallback

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 294 · prototype

```
int32 FMacApplication::MTContactCallback(void * Device,void * Data,int32 NumFingers,double TimeStamp,int32 Frame)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171024)

<a id="sym-1173196"></a>

## FMacApplication::FMacApplication

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 297 · prototype

```
FMacApplication::FMacApplication()
```

[Разбор связанной реализации](symbols-1171.md#sym-1170997)

<a id="sym-1173197"></a>

## FMacApplication::ProcessEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 299 · prototype

```
void FMacApplication::ProcessEvent(const FDeferredMacEvent & Event)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171025)

<a id="sym-1173198"></a>

## FMacApplication::ResendEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 300 · prototype

```
void FMacApplication::ResendEvent(NSEvent * Event)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171027)

<a id="sym-1173199"></a>

## FMacApplication::ProcessMouseMovedEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 302 · prototype

```
void FMacApplication::ProcessMouseMovedEvent(const FDeferredMacEvent & Event,TSharedPtr<FMacWindow> EventWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171029)

<a id="sym-1173200"></a>

## FMacApplication::ProcessMouseDownEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 303 · prototype

```
void FMacApplication::ProcessMouseDownEvent(const FDeferredMacEvent & Event,TSharedPtr<FMacWindow> EventWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171030)

<a id="sym-1173201"></a>

## FMacApplication::ProcessMouseUpEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 304 · prototype

```
void FMacApplication::ProcessMouseUpEvent(const FDeferredMacEvent & Event,TSharedPtr<FMacWindow> EventWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171031)

<a id="sym-1173202"></a>

## FMacApplication::ProcessScrollWheelEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 305 · prototype

```
void FMacApplication::ProcessScrollWheelEvent(const FDeferredMacEvent & Event,TSharedPtr<FMacWindow> EventWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171032)

<a id="sym-1173203"></a>

## FMacApplication::ProcessGestureEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 306 · prototype

```
void FMacApplication::ProcessGestureEvent(const FDeferredMacEvent & Event)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171033)

<a id="sym-1173204"></a>

## FMacApplication::ProcessKeyDownEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 307 · prototype

```
void FMacApplication::ProcessKeyDownEvent(const FDeferredMacEvent & Event,TSharedPtr<FMacWindow> EventWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171034)

<a id="sym-1173205"></a>

## FMacApplication::ProcessKeyUpEvent

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 308 · prototype

```
void FMacApplication::ProcessKeyUpEvent(const FDeferredMacEvent & Event)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171035)

<a id="sym-1173206"></a>

## FMacApplication::OnWindowDidMove

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 310 · prototype

```
void FMacApplication::OnWindowDidMove(TSharedRef<FMacWindow> Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171036)

<a id="sym-1173207"></a>

## FMacApplication::OnWindowDestroyed

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 311 · prototype

```
bool FMacApplication::OnWindowDestroyed(TSharedRef<FMacWindow> DestroyedWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171040)

<a id="sym-1173208"></a>

## FMacApplication::OnWindowActivated

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 312 · prototype

```
void FMacApplication::OnWindowActivated(TSharedRef<FMacWindow> Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171041)

<a id="sym-1173209"></a>

## FMacApplication::OnApplicationDidBecomeActive

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 314 · prototype

```
void FMacApplication::OnApplicationDidBecomeActive()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171044)

<a id="sym-1173210"></a>

## FMacApplication::OnApplicationWillResignActive

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 315 · prototype

```
void FMacApplication::OnApplicationWillResignActive()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171045)

<a id="sym-1173211"></a>

## FMacApplication::OnWindowsReordered

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 316 · prototype

```
void FMacApplication::OnWindowsReordered()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171046)

<a id="sym-1173212"></a>

## FMacApplication::OnActiveSpaceDidChange

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 317 · prototype

```
void FMacApplication::OnActiveSpaceDidChange()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171047)

<a id="sym-1173213"></a>

## FMacApplication::CacheKeyboardInputSource

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 319 · prototype

```
void FMacApplication::CacheKeyboardInputSource()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171073)

<a id="sym-1173214"></a>

## FMacApplication::ConditionallyUpdateModifierKeys

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 321 · prototype

```
void FMacApplication::ConditionallyUpdateModifierKeys(const FDeferredMacEvent & Event)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171049)

<a id="sym-1173215"></a>

## FMacApplication::HandleModifierChange

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 322 · prototype

```
void FMacApplication::HandleModifierChange(NSUInteger NewModifierFlags,NSUInteger FlagsShift,NSUInteger UEShift,EMacModifierKeys TranslatedCode)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171050)

<a id="sym-1173216"></a>

## FMacApplication::FindEventWindow

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 324 · prototype

```
FCocoaWindow * FMacApplication::FindEventWindow(NSEvent * CocoaEvent) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171051)

<a id="sym-1173217"></a>

## FMacApplication::FindSlateWindowUnderCursor

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 325 · prototype

```
FCocoaWindow * FMacApplication::FindSlateWindowUnderCursor() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171052)

<a id="sym-1173218"></a>

## FMacApplication::GetCurrentWindowZone

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 326 · prototype

```
EWindowZone::Type FMacApplication::GetCurrentWindowZone(const TSharedRef<FMacWindow> & Window) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171069)

<a id="sym-1173219"></a>

## FMacApplication::IsEdgeZone

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 327 · prototype

```
bool FMacApplication::IsEdgeZone(EWindowZone::Type Zone) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171070)

<a id="sym-1173220"></a>

## FMacApplication::IsPrintableKey

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 328 · prototype

```
bool FMacApplication::IsPrintableKey(uint32 Character) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171071)

<a id="sym-1173221"></a>

## FMacApplication::ConvertChar

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 329 · prototype

```
TCHAR FMacApplication::ConvertChar(TCHAR Character) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171072)

<a id="sym-1173222"></a>

## FMacApplication::TranslateCharCode

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 330 · prototype

```
TCHAR FMacApplication::TranslateCharCode(TCHAR CharCode,uint32 KeyCode) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171075)

<a id="sym-1173223"></a>

## FMacApplication::CloseQueuedWindows

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 332 · prototype

```
void FMacApplication::CloseQueuedWindows()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171076)

<a id="sym-1173224"></a>

## FMacApplication::InvalidateTextLayouts

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 335 · prototype

```
void FMacApplication::InvalidateTextLayouts()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171077)

Комментарий исходника

```
Invalidates all queued windows requiring text layout changes
```

<a id="sym-1173225"></a>

## FMacApplication::RecordUsage

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 338 · prototype

```
void FMacApplication::RecordUsage(EGestureEvent Gesture)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171078)

<a id="sym-1173226"></a>

## FMacApplication::RecordUsage

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 340 · function

```
void FMacApplication::RecordUsage(EGestureEvent Gesture)
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-1173227"></a>

## FMacApplication::OnAccessibleEventRaised

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 344 · prototype

```
void FMacApplication::OnAccessibleEventRaised(const FAccessibleEventArgs & Args)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171081)

<a id="sym-1173228"></a>

## FMacApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 347 · prototype

```
void FMacApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171080)

<a id="sym-1173229"></a>

## FMacApplication::FSavedWindowOrderInfo::FSavedWindowOrderInfo

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 369 · function

```
FMacApplication::FSavedWindowOrderInfo::FSavedWindowOrderInfo(int32 InWindowNumber,int32 InLevel)
```

AST · строки 369–369

```
369 Инициализирует — : WindowNumber(InWindowNumber), Level(InLevel)
369 Пустое тело функции.
```

<a id="sym-1173230"></a>

## FMacApplication::HandleMouseControllerMovement

Source/Runtime/ApplicationCore/Public/Mac/MacApplication.h, строка 377 · prototype

```
void FMacApplication::HandleMouseControllerMovement(FIntVector2 Delta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171028)

<a id="sym-1173231"></a>

## FMacApplicationErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/ApplicationCore/Public/Mac/MacApplicationErrorOutputDevice.h, строка 11 · prototype

```
void FMacApplicationErrorOutputDevice::HandleErrorRestoreUI()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171084)

<a id="sym-1173232"></a>

## FMacConsoleOutputDevice::SaveToINI

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 42 · prototype

```
void FMacConsoleOutputDevice::SaveToINI()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171087)

Комментарий исходника

```
Saves the console window's position and size to the game .ini
```

<a id="sym-1173233"></a>

## FMacConsoleOutputDevice::CreateConsole

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 47 · prototype

```
void FMacConsoleOutputDevice::CreateConsole()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171088)

Комментарий исходника

```
Creates console window
```

<a id="sym-1173234"></a>

## FMacConsoleOutputDevice::DestroyConsole

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 52 · prototype

```
void FMacConsoleOutputDevice::DestroyConsole()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171089)

Комментарий исходника

```
Destroys console window
```

<a id="sym-1173235"></a>

## FMacConsoleOutputDevice::SetDefaultTextColor

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 57 · prototype

```
void FMacConsoleOutputDevice::SetDefaultTextColor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171093)

<a id="sym-1173236"></a>

## FMacConsoleOutputDevice::FMacConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 64 · prototype

```
FMacConsoleOutputDevice::FMacConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171085)

Комментарий исходника

```
Constructor, setting console control handler.
```

<a id="sym-1173237"></a>

## FMacConsoleOutputDevice::~FMacConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 65 · prototype

```
FMacConsoleOutputDevice::~FMacConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171086)

<a id="sym-1173238"></a>

## FMacConsoleOutputDevice::Show

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 72 · prototype

```
void FMacConsoleOutputDevice::Show(bool ShowWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171090)

Комментарий исходника

```
Shows or hides the console window. 

@param ShowWindow	Whether to show (true) or hide (false) the console window.
```

<a id="sym-1173239"></a>

## FMacConsoleOutputDevice::IsShown

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 79 · prototype

```
bool FMacConsoleOutputDevice::IsShown()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171091)

Комментарий исходника

```
Returns whether console is currently shown or not

@return true if console is shown, false otherwise
```

<a id="sym-1173240"></a>

## FMacConsoleOutputDevice::IsAttached

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 81 · function

```
bool FMacConsoleOutputDevice::IsAttached()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1173241"></a>

## FMacConsoleOutputDevice::Serialize

Source/Runtime/ApplicationCore/Public/Mac/MacConsoleOutputDevice.h, строка 89 · prototype

```
void FMacConsoleOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171092)

Комментарий исходника

```
Displays text on the console and scrolls if necessary.

@param Data	Text to display
@param Event	Event type, used for filtering/ suppression
```

<a id="sym-1173242"></a>

## FMacCursor::FMacCursor

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 16 · prototype

```
FMacCursor::FMacCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171094)

<a id="sym-1173243"></a>

## FMacCursor::~FMacCursor

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 18 · prototype

```
FMacCursor::~FMacCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171095)

<a id="sym-1173244"></a>

## FMacCursor::CreateCursorFromFile

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 20 · prototype

```
void * FMacCursor::CreateCursorFromFile(const FString & InPathToCursorWithoutExtension,FVector2D HotSpot)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171096)

<a id="sym-1173245"></a>

## FMacCursor::IsCreateCursorFromRGBABufferSupported

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 22 · function

```
bool FMacCursor::IsCreateCursorFromRGBABufferSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1173246"></a>

## FMacCursor::CreateCursorFromRGBABuffer

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 24 · prototype

```
void * FMacCursor::CreateCursorFromRGBABuffer(const FColor * Pixels,int32 Width,int32 Height,FVector2D InHotSpot)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171097)

<a id="sym-1173247"></a>

## FMacCursor::GetPosition

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 26 · prototype

```
FVector2D FMacCursor::GetPosition() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171099)

<a id="sym-1173248"></a>

## FMacCursor::SetPosition

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 28 · prototype

```
void FMacCursor::SetPosition(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171100)

<a id="sym-1173249"></a>

## FMacCursor::SetType

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 30 · prototype

```
void FMacCursor::SetType(const EMouseCursor::Type InNewCursor)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171101)

<a id="sym-1173250"></a>

## FMacCursor::GetType

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 32 · function

```
EMouseCursor::Type FMacCursor::GetType() const
```

AST · строки 32–32

```
32 Возвращает CurrentType
```

<a id="sym-1173251"></a>

## FMacCursor::GetSize

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 34 · prototype

```
void FMacCursor::GetSize(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171102)

<a id="sym-1173252"></a>

## FMacCursor::Show

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 36 · prototype

```
void FMacCursor::Show(bool bShow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171103)

<a id="sym-1173253"></a>

## FMacCursor::Lock

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 38 · prototype

```
void FMacCursor::Lock(const RECT * const Bounds)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171104)

<a id="sym-1173254"></a>

## FMacCursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 40 · prototype

```
void FMacCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171111)

<a id="sym-1173255"></a>

## FMacCursor::UpdateCursorClipping

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 44 · prototype

```
bool FMacCursor::UpdateCursorClipping(FIntVector2 & CursorPosition)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171105)

<a id="sym-1173256"></a>

## FMacCursor::WarpCursor

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 46 · prototype

```
void FMacCursor::WarpCursor(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171108)

<a id="sym-1173257"></a>

## FMacCursor::GetIntPosition

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 48 · prototype

```
FIntVector2 FMacCursor::GetIntPosition() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171098)

<a id="sym-1173258"></a>

## FMacCursor::GetMouseWarpDelta

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 50 · prototype

```
FIntVector2 FMacCursor::GetMouseWarpDelta()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171109)

<a id="sym-1173259"></a>

## FMacCursor::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 52 · prototype

```
void FMacCursor::SetHighPrecisionMouseMode(const bool bEnable)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171110)

<a id="sym-1173260"></a>

## FMacCursor::UpdateCurrentPosition

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 54 · prototype

```
void FMacCursor::UpdateCurrentPosition(const FIntVector2 & Position)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171107)

<a id="sym-1173261"></a>

## FMacCursor::UpdateVisibility

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 56 · prototype

```
void FMacCursor::UpdateVisibility()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171106)

<a id="sym-1173262"></a>

## FMacCursor::IsLocked

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 58 · function

```
bool FMacCursor::IsLocked() const
```

AST · строки 58–58

```
58 Возвращает CursorClipRect.Area() > 0
```

<a id="sym-1173263"></a>

## FMacCursor::SetShouldIgnoreLocking

Source/Runtime/ApplicationCore/Public/Mac/MacCursor.h, строка 60 · function

```
void FMacCursor::SetShouldIgnoreLocking(bool bIgnore)
```

Выполняет присваивание bShouldIgnoreLocking из bIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в bShouldIgnoreLocking значение bIgnore
```

<a id="sym-1173264"></a>

## FMacFeedbackContext::YesNof

Source/Runtime/ApplicationCore/Public/Mac/MacFeedbackContext.h, строка 20 · function

```
bool FMacFeedbackContext::YesNof(const FText & Question)
```

AST · строки 20–23

```
22 Возвращает FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *Question.ToString(), TEXT("")) == EAppReturnType::Yes
```

<a id="sym-1173265"></a>

## FMacFeedbackContext::GetContext

Source/Runtime/ApplicationCore/Public/Mac/MacFeedbackContext.h, строка 25 · function

```
FContextSupplier * FMacFeedbackContext::GetContext() const
```

AST · строки 25–25

```
25 Возвращает Context
```

<a id="sym-1173266"></a>

## FMacFeedbackContext::SetContext

Source/Runtime/ApplicationCore/Public/Mac/MacFeedbackContext.h, строка 26 · function

```
void FMacFeedbackContext::SetContext(FContextSupplier * InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в Context значение InContext
```

<a id="sym-1173267"></a>

## FMacPlatformApplicationMisc::PreInit

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 16 · prototype

```
void FMacPlatformApplicationMisc::PreInit()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171114)

<a id="sym-1173268"></a>

## FMacPlatformApplicationMisc::PostInit

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 17 · prototype

```
void FMacPlatformApplicationMisc::PostInit()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171115)

<a id="sym-1173269"></a>

## FMacPlatformApplicationMisc::TearDown

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 18 · prototype

```
void FMacPlatformApplicationMisc::TearDown()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171117)

<a id="sym-1173270"></a>

## FMacPlatformApplicationMisc::LoadPreInitModules

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 19 · prototype

```
void FMacPlatformApplicationMisc::LoadPreInitModules()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171118)

<a id="sym-1173271"></a>

## FMacPlatformApplicationMisc::CreateConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 20 · prototype

```
class:FOutputDeviceConsole * FMacPlatformApplicationMisc::CreateConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171119)

<a id="sym-1173272"></a>

## FMacPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 21 · prototype

```
class:FOutputDeviceError * FMacPlatformApplicationMisc::GetErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171120)

<a id="sym-1173273"></a>

## FMacPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 22 · prototype

```
class:FFeedbackContext * FMacPlatformApplicationMisc::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171121)

<a id="sym-1173274"></a>

## FMacPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 23 · prototype

```
class:GenericApplication * FMacPlatformApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171122)

<a id="sym-1173275"></a>

## FMacPlatformApplicationMisc::RequestMinimize

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 24 · prototype

```
void FMacPlatformApplicationMisc::RequestMinimize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171123)

<a id="sym-1173276"></a>

## FMacPlatformApplicationMisc::IsThisApplicationForeground

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 25 · prototype

```
bool FMacPlatformApplicationMisc::IsThisApplicationForeground()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171124)

<a id="sym-1173277"></a>

## FMacPlatformApplicationMisc::IsScreensaverEnabled

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 26 · prototype

```
bool FMacPlatformApplicationMisc::IsScreensaverEnabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171125)

<a id="sym-1173278"></a>

## FMacPlatformApplicationMisc::ControlScreensaver

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 27 · prototype

```
bool FMacPlatformApplicationMisc::ControlScreensaver(EScreenSaverAction Action)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171126)

<a id="sym-1173279"></a>

## FMacPlatformApplicationMisc::ActivateApplication

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 28 · prototype

```
void FMacPlatformApplicationMisc::ActivateApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171135)

<a id="sym-1173280"></a>

## FMacPlatformApplicationMisc::UpdateApplicationMenu

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 29 · prototype

```
void FMacPlatformApplicationMisc::UpdateApplicationMenu()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171136)

<a id="sym-1173281"></a>

## FMacPlatformApplicationMisc::LanguageChanged

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 30 · prototype

```
void FMacPlatformApplicationMisc::LanguageChanged()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171137)

<a id="sym-1173282"></a>

## FMacPlatformApplicationMisc::UpdateWindowMenu

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 31 · prototype

```
void FMacPlatformApplicationMisc::UpdateWindowMenu()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171138)

<a id="sym-1173283"></a>

## FMacPlatformApplicationMisc::UpdateCocoaWindows

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 32 · prototype

```
void FMacPlatformApplicationMisc::UpdateCocoaWindows()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171139)

<a id="sym-1173284"></a>

## FMacPlatformApplicationMisc::GetScreenPixelColor

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 33 · prototype

```
struct:FLinearColor FMacPlatformApplicationMisc::GetScreenPixelColor(const FVector2D & InScreenPos,float InGamma=1.0f)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171127)

<a id="sym-1173285"></a>

## FMacPlatformApplicationMisc::GetDPIScaleFactorAtPoint

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 34 · prototype

```
float FMacPlatformApplicationMisc::GetDPIScaleFactorAtPoint(float X,float Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171128)

<a id="sym-1173286"></a>

## FMacPlatformApplicationMisc::IsHighDPIModeEnabled

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 35 · function

```
bool FMacPlatformApplicationMisc::IsHighDPIModeEnabled()
```

AST · строки 35–35

```
35 Возвращает bIsHighResolutionCapable && IsHighDPIAwarenessEnabled()
```

<a id="sym-1173287"></a>

## FMacPlatformApplicationMisc::PumpMessages

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 36 · prototype

```
void FMacPlatformApplicationMisc::PumpMessages(bool bFromMainLoop)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171129)

<a id="sym-1173288"></a>

## FMacPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 37 · prototype

```
void FMacPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171130)

<a id="sym-1173289"></a>

## FMacPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 38 · prototype

```
void FMacPlatformApplicationMisc::ClipboardPaste(class FString & Dest)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171131)

<a id="sym-1173290"></a>

## FMacPlatformApplicationMisc::GetActiveWindowPtr

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 40 · prototype

```
void * FMacPlatformApplicationMisc::GetActiveWindowPtr()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171132)

<a id="sym-1173291"></a>

## FMacPlatformApplicationMisc::ProcessAsyncTasks

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 43 · prototype

```
void FMacPlatformApplicationMisc::ProcessAsyncTasks()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171133)

Комментарий исходника

```
MAC ONLY
```

<a id="sym-1173292"></a>

## FMacPlatformApplicationMisc::IsMainThread

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformApplicationMisc.h, строка 44 · prototype

```
bool FMacPlatformApplicationMisc::IsMainThread()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171134)

<a id="sym-1173293"></a>

## FMacPlatformRHIFramePacer::IsEnabled

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformFramePacer.h, строка 22 · prototype

```
bool FMacPlatformRHIFramePacer::IsEnabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171156)

Комментарий исходника

```
FGenericPlatformRHIFramePacer interface
```

<a id="sym-1173294"></a>

## FMacPlatformRHIFramePacer::InitWithEvent

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformFramePacer.h, строка 23 · prototype

```
void FMacPlatformRHIFramePacer::InitWithEvent(class FEvent * TriggeredEvent)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171157)

<a id="sym-1173295"></a>

## FMacPlatformRHIFramePacer::AddHandler

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformFramePacer.h, строка 24 · prototype

```
void FMacPlatformRHIFramePacer::AddHandler(FMacFramePacerHandler Handler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171158)

<a id="sym-1173296"></a>

## FMacPlatformRHIFramePacer::AddEvent

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformFramePacer.h, строка 25 · prototype

```
void FMacPlatformRHIFramePacer::AddEvent(uint32 CGDirectDisplayID,class FEvent * TriggeredEvent)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171159)

<a id="sym-1173297"></a>

## FMacPlatformRHIFramePacer::RemoveHandler

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformFramePacer.h, строка 26 · prototype

```
void FMacPlatformRHIFramePacer::RemoveHandler(FMacFramePacerHandler Handler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171160)

<a id="sym-1173298"></a>

## FMacPlatformRHIFramePacer::Destroy

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformFramePacer.h, строка 27 · prototype

```
void FMacPlatformRHIFramePacer::Destroy()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171161)

<a id="sym-1173299"></a>

## FMacPlatformSplash::Show

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformSplash.h, строка 17 · prototype

```
void FMacPlatformSplash::Show()
```

Комментарий исходника

```
Show the splash screen
```

<a id="sym-1173300"></a>

## FMacPlatformSplash::Hide

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformSplash.h, строка 21 · prototype

```
void FMacPlatformSplash::Hide()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171165)

Комментарий исходника

```
Hide the splash screen
```

<a id="sym-1173301"></a>

## FMacPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformSplash.h, строка 30 · prototype

```
void FMacPlatformSplash::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171167)

<a id="sym-1173302"></a>

## FMacPlatformSplash::IsShown

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformSplash.h, строка 35 · prototype

```
bool FMacPlatformSplash::IsShown()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171166)

Комментарий исходника

```
Return whether the splash screen is being shown or not
```

<a id="sym-1173303"></a>

## FMacPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformSurvey.h, строка 19 · prototype

```
bool FMacPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171168)

Комментарий исходника

```
Start, or check on, the hardware survey
```

<a id="sym-1173304"></a>

## FMacPlatformSurvey::WriteFStringToResults

Source/Runtime/ApplicationCore/Public/Mac/MacPlatformSurvey.h, строка 25 · prototype

```
void FMacPlatformSurvey::WriteFStringToResults(TCHAR * OutBuffer,const FString & InString)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171169)

Комментарий исходника

```
Safely write strings into the fixed length TCHAR buffers of a FHardwareSurveyResults member
```

<a id="sym-1173305"></a>

## FMacTextInputMethodSystem::~FMacTextInputMethodSystem

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 10 · function

```
FMacTextInputMethodSystem::~FMacTextInputMethodSystem()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1173306"></a>

## FMacTextInputMethodSystem::Initialize

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 11 · prototype

```
bool FMacTextInputMethodSystem::Initialize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171192)

<a id="sym-1173307"></a>

## FMacTextInputMethodSystem::Terminate

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 12 · prototype

```
void FMacTextInputMethodSystem::Terminate()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171193)

<a id="sym-1173308"></a>

## FMacTextInputMethodSystem::ApplyDefaults

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 15 · prototype

```
void FMacTextInputMethodSystem::ApplyDefaults(const TSharedRef<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171194)

Комментарий исходника

```
ITextInputMethodSystem Interface Begin
```

<a id="sym-1173309"></a>

## FMacTextInputMethodSystem::RegisterContext

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 16 · prototype

```
TSharedPtr<ITextInputMethodChangeNotifier> FMacTextInputMethodSystem::RegisterContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171195)

<a id="sym-1173310"></a>

## FMacTextInputMethodSystem::UnregisterContext

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 17 · prototype

```
void FMacTextInputMethodSystem::UnregisterContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171196)

<a id="sym-1173311"></a>

## FMacTextInputMethodSystem::ActivateContext

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 18 · prototype

```
void FMacTextInputMethodSystem::ActivateContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171197)

<a id="sym-1173312"></a>

## FMacTextInputMethodSystem::DeactivateContext

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 19 · prototype

```
void FMacTextInputMethodSystem::DeactivateContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171198)

<a id="sym-1173313"></a>

## FMacTextInputMethodSystem::IsActiveContext

Source/Runtime/ApplicationCore/Public/Mac/MacTextInputMethodSystem.h, строка 20 · prototype

```
bool FMacTextInputMethodSystem::IsActiveContext(const TSharedRef<ITextInputMethodContext> & Context) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171199)

<a id="sym-1173314"></a>

## FMacWindow::~FMacWindow

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 16 · prototype

```
FMacWindow::~FMacWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171201)

<a id="sym-1173315"></a>

## FMacWindow::Make

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 18 · prototype

```
TSharedRef<FMacWindow> FMacWindow::Make()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171202)

<a id="sym-1173316"></a>

## FMacWindow::GetWindowHandle

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 20 · prototype

```
FCocoaWindow * FMacWindow::GetWindowHandle() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171204)

<a id="sym-1173317"></a>

## FMacWindow::Initialize

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 22 · prototype

```
void FMacWindow::Initialize(class FMacApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FMacWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171203)

<a id="sym-1173318"></a>

## FMacWindow::OnDisplayReconfiguration

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 24 · prototype

```
void FMacWindow::OnDisplayReconfiguration(CGDirectDisplayID Display,CGDisplayChangeSummaryFlags Flags)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171230)

<a id="sym-1173319"></a>

## FMacWindow::OnWindowDidChangeScreen

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 26 · prototype

```
void FMacWindow::OnWindowDidChangeScreen()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171231)

<a id="sym-1173320"></a>

## FMacWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 30 · prototype

```
void FMacWindow::ReshapeWindow(int32 X,int32 Y,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171205)

<a id="sym-1173321"></a>

## FMacWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 32 · prototype

```
bool FMacWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171206)

<a id="sym-1173322"></a>

## FMacWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 34 · prototype

```
void FMacWindow::MoveWindowTo(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171207)

<a id="sym-1173323"></a>

## FMacWindow::BringToFront

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 36 · prototype

```
void FMacWindow::BringToFront(bool bForce=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171208)

<a id="sym-1173324"></a>

## FMacWindow::Destroy

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 38 · prototype

```
void FMacWindow::Destroy()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171209)

<a id="sym-1173325"></a>

## FMacWindow::Minimize

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 40 · prototype

```
void FMacWindow::Minimize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171210)

<a id="sym-1173326"></a>

## FMacWindow::Maximize

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 42 · prototype

```
void FMacWindow::Maximize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171211)

<a id="sym-1173327"></a>

## FMacWindow::Restore

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 44 · prototype

```
void FMacWindow::Restore()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171212)

<a id="sym-1173328"></a>

## FMacWindow::Show

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 46 · prototype

```
void FMacWindow::Show()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171213)

<a id="sym-1173329"></a>

## FMacWindow::Hide

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 48 · prototype

```
void FMacWindow::Hide()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171214)

<a id="sym-1173330"></a>

## FMacWindow::SetWindowMode

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 50 · prototype

```
void FMacWindow::SetWindowMode(EWindowMode::Type NewWindowMode)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171215)

<a id="sym-1173331"></a>

## FMacWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 52 · prototype

```
EWindowMode::Type FMacWindow::GetWindowMode() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171216)

<a id="sym-1173332"></a>

## FMacWindow::IsMaximized

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 54 · prototype

```
bool FMacWindow::IsMaximized() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171217)

<a id="sym-1173333"></a>

## FMacWindow::IsMinimized

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 56 · prototype

```
bool FMacWindow::IsMinimized() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171218)

<a id="sym-1173334"></a>

## FMacWindow::IsVisible

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 58 · prototype

```
bool FMacWindow::IsVisible() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171219)

<a id="sym-1173335"></a>

## FMacWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 60 · prototype

```
bool FMacWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171220)

<a id="sym-1173336"></a>

## FMacWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 62 · prototype

```
void FMacWindow::SetWindowFocus()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171221)

<a id="sym-1173337"></a>

## FMacWindow::SetOpacity

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 64 · prototype

```
void FMacWindow::SetOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171222)

<a id="sym-1173338"></a>

## FMacWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 66 · prototype

```
bool FMacWindow::IsPointInWindow(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171223)

<a id="sym-1173339"></a>

## FMacWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 68 · prototype

```
int32 FMacWindow::GetWindowBorderSize() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171224)

<a id="sym-1173340"></a>

## FMacWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 70 · function

```
void * FMacWindow::GetOSWindowHandle() const
```

AST · строки 70–70

```
70 Возвращает WindowHandle
```

<a id="sym-1173341"></a>

## FMacWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 72 · prototype

```
bool FMacWindow::IsForegroundWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171225)

<a id="sym-1173342"></a>

## FMacWindow::SetText

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 74 · prototype

```
void FMacWindow::SetText(const TCHAR * const Text)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171226)

<a id="sym-1173343"></a>

## FMacWindow::GetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 76 · prototype

```
float FMacWindow::GetDPIScaleFactor() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171228)

<a id="sym-1173344"></a>

## FMacWindow::SetNativeWindowButtonsVisibility

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 78 · prototype

```
void FMacWindow::SetNativeWindowButtonsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171229)

<a id="sym-1173345"></a>

## FMacWindow::IsRegularWindow

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 80 · prototype

```
bool FMacWindow::IsRegularWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171227)

<a id="sym-1173346"></a>

## FMacWindow::FMacWindow

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 91 · prototype

```
FMacWindow::FMacWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171200)

Комментарий исходника

```
Protect the constructor; only TSharedRefs of this class can be made.
```

<a id="sym-1173347"></a>

## FMacWindow::GetDisplayID

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 93 · function

```
const CGDirectDisplayID FMacWindow::GetDisplayID() const
```

AST · строки 93–93

```
93 Возвращает DisplayID
```

<a id="sym-1173348"></a>

## FMacWindow::ApplySizeAndModeChanges

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 95 · prototype

```
void FMacWindow::ApplySizeAndModeChanges(int32 X,int32 Y,int32 Width,int32 Height,EWindowMode::Type WindowMode)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171232)

<a id="sym-1173349"></a>

## FMacWindow::UpdateFullScreenState

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 96 · prototype

```
void FMacWindow::UpdateFullScreenState(bool bToggleFullScreen)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171233)

<a id="sym-1173350"></a>

## FMacWindow::WaitForFullScreenTransition

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 97 · prototype

```
void FMacWindow::WaitForFullScreenTransition()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171234)

<a id="sym-1173351"></a>

## FMacWindow::FWindowedModeSavedState::FWindowedModeSavedState

Source/Runtime/ApplicationCore/Public/Mac/MacWindow.h, строка 116 · function

```
FMacWindow::FWindowedModeSavedState::FWindowedModeSavedState()
```

AST · строки 116–116

```
116 Инициализирует — : CapturedDisplayID(kCGNullDirectDisplay), DesktopDisplayMode(nullptr), WindowLevel(NSNormalWindowLevel)
116 Пустое тело функции.
```

<a id="sym-1173352"></a>

## FNullPlatformDisplayMetrics::RebuildDisplayMetrics

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 27 · prototype

```
void FNullPlatformDisplayMetrics::RebuildDisplayMetrics(struct FDisplayMetrics & OutDisplayMetrics)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171272)

<a id="sym-1173353"></a>

## FNullApplication::CreateNullApplication

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 37 · prototype

```
FNullApplication * FNullApplication::CreateNullApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171235)

<a id="sym-1173354"></a>

## FNullApplication::MoveWindowTo

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 39 · prototype

```
void FNullApplication::MoveWindowTo(FGenericWindow * Window,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171236)

<a id="sym-1173355"></a>

## FNullApplication::OnSizeChanged

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 41 · prototype

```
void FNullApplication::OnSizeChanged(FGenericWindow * Window,const int32 Width,const int32 Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171237)

<a id="sym-1173356"></a>

## FNullApplication::GetFullscreenInfo

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 43 · prototype

```
void FNullApplication::GetFullscreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171238)

<a id="sym-1173357"></a>

## FNullApplication::ShowWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 45 · prototype

```
void FNullApplication::ShowWindow(FGenericWindow * Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171239)

<a id="sym-1173358"></a>

## FNullApplication::HideWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 47 · prototype

```
void FNullApplication::HideWindow(FGenericWindow * Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171240)

<a id="sym-1173359"></a>

## FNullApplication::DestroyWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 49 · prototype

```
void FNullApplication::DestroyWindow(FGenericWindow * Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171241)

<a id="sym-1173360"></a>

## FNullApplication::~FNullApplication

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 52 · prototype

```
FNullApplication::~FNullApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171244)

<a id="sym-1173361"></a>

## FNullApplication::DestroyApplication

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 54 · prototype

```
void FNullApplication::DestroyApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171245)

<a id="sym-1173362"></a>

## FNullApplication::Exec_Dev

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 57 · prototype

```
bool FNullApplication::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171264)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-1173363"></a>

## FNullApplication::FindWindowByPtr

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 59 · prototype

```
TSharedPtr<FNullWindow> FNullApplication::FindWindowByPtr(FGenericWindow * WindowToFind)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171249)

<a id="sym-1173364"></a>

## FNullApplication::ActivateWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 61 · prototype

```
void FNullApplication::ActivateWindow(const TSharedPtr<FNullWindow> & Window)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171250)

<a id="sym-1173365"></a>

## FNullApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 64 · prototype

```
void FNullApplication::SetMessageHandler(const TSharedRef<class FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171251)

<a id="sym-1173366"></a>

## FNullApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 66 · prototype

```
void FNullApplication::PollGameDeviceState(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171256)

<a id="sym-1173367"></a>

## FNullApplication::PumpMessages

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 68 · prototype

```
void FNullApplication::PumpMessages(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171252)

<a id="sym-1173368"></a>

## FNullApplication::ProcessDeferredEvents

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 70 · prototype

```
void FNullApplication::ProcessDeferredEvents(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171255)

<a id="sym-1173369"></a>

## FNullApplication::MakeWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 72 · prototype

```
TSharedRef<FGenericWindow> FNullApplication::MakeWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171246)

<a id="sym-1173370"></a>

## FNullApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 74 · prototype

```
void FNullApplication::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171247)

<a id="sym-1173371"></a>

## FNullApplication::DestroyWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 76 · prototype

```
void FNullApplication::DestroyWindow(TSharedRef<FNullWindow> WindowToRemove)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171248)

<a id="sym-1173372"></a>

## FNullApplication::SetCapture

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 78 · prototype

```
void FNullApplication::SetCapture(const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171258)

<a id="sym-1173373"></a>

## FNullApplication::GetCapture

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 80 · prototype

```
void * FNullApplication::GetCapture(void) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171259)

<a id="sym-1173374"></a>

## FNullApplication::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 82 · prototype

```
void FNullApplication::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171261)

<a id="sym-1173375"></a>

## FNullApplication::IsUsingHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 84 · function

```
bool FNullApplication::IsUsingHighPrecisionMouseMode() const
```

AST · строки 84–84

```
84 Возвращает bUsingHighPrecisionMouseInput
```

<a id="sym-1173376"></a>

## FNullApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 86 · prototype

```
bool FNullApplication::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171260)

<a id="sym-1173377"></a>

## FNullApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 88 · prototype

```
FModifierKeysState FNullApplication::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171257)

<a id="sym-1173378"></a>

## FNullApplication::GetWorkArea

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 90 · prototype

```
FPlatformRect FNullApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171262)

<a id="sym-1173379"></a>

## FNullApplication::SetWorkArea

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 92 · prototype

```
void FNullApplication::SetWorkArea(const FPlatformRect & NewWorkArea)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171263)

<a id="sym-1173380"></a>

## FNullApplication::GetWindowTransparencySupport

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 94 · function

```
EWindowTransparency FNullApplication::GetWindowTransparencySupport() const
```

AST · строки 94–97

```
96 Возвращает EWindowTransparency::PerWindow
```

<a id="sym-1173381"></a>

## FNullApplication::IsCursorDirectlyOverSlateWindow

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 99 · prototype

```
bool FNullApplication::IsCursorDirectlyOverSlateWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171253)

<a id="sym-1173382"></a>

## FNullApplication::GetWindowUnderCursor

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 101 · prototype

```
TSharedPtr<FGenericWindow> FNullApplication::GetWindowUnderCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171254)

<a id="sym-1173383"></a>

## FNullApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 103 · function

```
bool FNullApplication::IsMouseAttached() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-1173384"></a>

## FNullApplication::FNullApplication

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 106 · prototype

```
FNullApplication::FNullApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171242)

<a id="sym-1173385"></a>

## FNullApplication::HandleCursorCommand

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 109 · prototype

```
bool FNullApplication::HandleCursorCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171265)

Комментарий исходника

```
Handles "Cursor" exec commands"
```

<a id="sym-1173386"></a>

## FNullApplication::HandleWindowCommand

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 112 · prototype

```
bool FNullApplication::HandleWindowCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171266)

Комментарий исходника

```
Handles "Window" exec commands"
```

<a id="sym-1173387"></a>

## FNullApplication::ParseResolution

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 115 · prototype

```
bool FNullApplication::ParseResolution(const TCHAR * InResolution,uint32 & OutX,uint32 & OutY)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171270)

Комментарий исходника

```
Handles parsing the work area resolution from the command line
```

<a id="sym-1173388"></a>

## FNullApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 117 · prototype

```
void FNullApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171271)

<a id="sym-1173389"></a>

## FNullApplication::GetInputInterface

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 120 · function

```
IInputInterface * FNullApplication::GetInputInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 120–123

```
122 Возвращает this
```

<a id="sym-1173390"></a>

## FNullApplication::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 126 · prototype

```
void FNullApplication::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171267)

Комментарий исходника

```
IInputInterface overrides
```

<a id="sym-1173391"></a>

## FNullApplication::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 127 · prototype

```
void FNullApplication::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171268)

<a id="sym-1173392"></a>

## FNullApplication::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 128 · prototype

```
void FNullApplication::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171269)

<a id="sym-1173393"></a>

## FNullApplication::SetLightColor

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 129 · function

```
void FNullApplication::SetLightColor(int32 ControllerId,FColor Color)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1173394"></a>

## FNullApplication::ResetLightColor

Source/Runtime/ApplicationCore/Public/Null/NullApplication.h, строка 130 · function

```
void FNullApplication::ResetLightColor(int32 ControllerId)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1173395"></a>

## FNullCursor::FNullCursor

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 16 · prototype

```
FNullCursor::FNullCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171273)

<a id="sym-1173396"></a>

## FNullCursor::~FNullCursor

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 18 · prototype

```
FNullCursor::~FNullCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171274)

<a id="sym-1173397"></a>

## FNullCursor::GetPosition

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 21 · prototype

```
FVector2D FNullCursor::GetPosition() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171275)

Комментарий исходника

```
The position of the cursor
```

<a id="sym-1173398"></a>

## FNullCursor::SetPosition

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 24 · prototype

```
void FNullCursor::SetPosition(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171276)

Комментарий исходника

```
Sets the position of the cursor
```

<a id="sym-1173399"></a>

## FNullCursor::SetType

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 27 · prototype

```
void FNullCursor::SetType(const EMouseCursor::Type InNewCursor)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171277)

Комментарий исходника

```
Sets the cursor
```

<a id="sym-1173400"></a>

## FNullCursor::GetType

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 30 · prototype

```
EMouseCursor::Type FNullCursor::GetType() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171278)

Комментарий исходника

```
Gets the current type of the cursor
```

<a id="sym-1173401"></a>

## FNullCursor::GetSize

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 33 · prototype

```
void FNullCursor::GetSize(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171279)

Комментарий исходника

```
Gets the size of the cursor
```

<a id="sym-1173402"></a>

## FNullCursor::Show

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 40 · prototype

```
void FNullCursor::Show(bool bShow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171280)

Комментарий исходника

```
Shows or hides the cursor

@param bShow	true to show the mouse cursor, false to hide it
```

<a id="sym-1173403"></a>

## FNullCursor::Lock

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 47 · prototype

```
void FNullCursor::Lock(const RECT * const Bounds)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171281)

Комментарий исходника

```
Locks the cursor to the passed in bounds

@param Bounds	The bounds to lock the cursor to.  Pass NULL to unlock.
```

<a id="sym-1173404"></a>

## FNullCursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/Null/NullCursor.h, строка 52 · prototype

```
void FNullCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171282)

Комментарий исходника

```
Allows overriding the shape of a particular cursor.
```

<a id="sym-1173405"></a>

## FNullPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/Null/NullPlatformApplicationMisc.h, строка 9 · prototype

```
class:GenericApplication * FNullPlatformApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171283)

<a id="sym-1173406"></a>

## FNullPlatformApplicationMisc::IsUsingNullApplication

Source/Runtime/ApplicationCore/Public/Null/NullPlatformApplicationMisc.h, строка 11 · prototype

```
bool FNullPlatformApplicationMisc::IsUsingNullApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171284)

<a id="sym-1173407"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNullWindow,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173408"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNullWindowType,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173409"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNullWindowEvent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173410"></a>

## FNullWindow::Make

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 25 · prototype

```
TSharedRef<FNullWindow> FNullWindow::Make()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171286)

<a id="sym-1173411"></a>

## FNullWindow::~FNullWindow

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 27 · prototype

```
FNullWindow::~FNullWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171288)

<a id="sym-1173412"></a>

## FNullWindow::Initialize

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 29 · prototype

```
void FNullWindow::Initialize(class FNullApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FNullWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171289)

<a id="sym-1173413"></a>

## FNullWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 32 · prototype

```
void FNullWindow::ReshapeWindow(int32 X,int32 Y,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171290)

Комментарий исходника

```
Native windows should implement ReshapeWindow by changing the platform-specific window to be located at (X,Y) and be the dimensions Width x Height.
```

<a id="sym-1173414"></a>

## FNullWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 35 · prototype

```
bool FNullWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171291)

Комментарий исходника

```
Returns the rectangle of the screen the window is associated with
```

<a id="sym-1173415"></a>

## FNullWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 38 · prototype

```
void FNullWindow::MoveWindowTo(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171292)

Комментарий исходника

```
Native windows should implement MoveWindowTo by relocating the platform-specific window to (X,Y).
```

<a id="sym-1173416"></a>

## FNullWindow::BringToFront

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 41 · prototype

```
void FNullWindow::BringToFront(bool bForce=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171293)

Комментарий исходника

```
Native windows should implement BringToFront by making this window the top-most window (i.e. focused).
```

<a id="sym-1173417"></a>

## FNullWindow::HACK_ForceToFront

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 44 · prototype

```
void FNullWindow::HACK_ForceToFront()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171294)

Комментарий исходника

```
@hack Force a window to front even if a different application is in front.
```

<a id="sym-1173418"></a>

## FNullWindow::Destroy

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 47 · prototype

```
void FNullWindow::Destroy()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171295)

Комментарий исходника

```
Native windows should implement this function by asking the OS to destroy OS-specific resource associated with the window (e.g. Win32 window handle)
```

<a id="sym-1173419"></a>

## FNullWindow::Minimize

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 50 · prototype

```
void FNullWindow::Minimize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171296)

Комментарий исходника

```
Native window should implement this function by performing the equivalent of the Win32 minimize-to-taskbar operation
```

<a id="sym-1173420"></a>

## FNullWindow::Maximize

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 53 · prototype

```
void FNullWindow::Maximize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171297)

Комментарий исходника

```
Native window should implement this function by performing the equivalent of the Win32 maximize operation
```

<a id="sym-1173421"></a>

## FNullWindow::Restore

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 56 · prototype

```
void FNullWindow::Restore()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171298)

Комментарий исходника

```
Native window should implement this function by performing the equivalent of the Win32 restore operation
```

<a id="sym-1173422"></a>

## FNullWindow::Show

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 59 · prototype

```
void FNullWindow::Show()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171299)

Комментарий исходника

```
Native window should make itself visible
```

<a id="sym-1173423"></a>

## FNullWindow::Hide

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 62 · prototype

```
void FNullWindow::Hide()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171300)

Комментарий исходника

```
Native window should hide itself
```

<a id="sym-1173424"></a>

## FNullWindow::SetWindowMode

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 65 · prototype

```
void FNullWindow::SetWindowMode(EWindowMode::Type InNewWindowMode)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171301)

Комментарий исходника

```
Toggle native window between fullscreen and normal mode
```

<a id="sym-1173425"></a>

## FNullWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 68 · prototype

```
EWindowMode::Type FNullWindow::GetWindowMode() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171302)

Комментарий исходника

```
@return true if the native window is currently in fullscreen mode, false otherwise
```

<a id="sym-1173426"></a>

## FNullWindow::IsMaximized

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 71 · prototype

```
bool FNullWindow::IsMaximized() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171303)

Комментарий исходника

```
@return true if the native window is maximized, false otherwise
```

<a id="sym-1173427"></a>

## FNullWindow::IsMinimized

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 74 · prototype

```
bool FNullWindow::IsMinimized() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171304)

Комментарий исходника

```
@return true if the native window is minimized, false otherwise
```

<a id="sym-1173428"></a>

## FNullWindow::IsVisible

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 77 · prototype

```
bool FNullWindow::IsVisible() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171305)

Комментарий исходника

```
@return true if the native window is visible, false otherwise
```

<a id="sym-1173429"></a>

## FNullWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 85 · prototype

```
bool FNullWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171306)

Комментарий исходника

```
Populates the size and location of the window when it is restored.
If the function fails, false is returned and X,Y,Width,Height will be undefined.

@return true when the size and location and successfully retrieved; false otherwise.
```

<a id="sym-1173430"></a>

## FNullWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 91 · prototype

```
void FNullWindow::SetWindowFocus()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171307)

Комментарий исходника

```
Native windows should implement SetWindowFocus to let the OS know that a window has taken focus.
Slate handles focus on a per widget basis internally but the OS still needs to know what window has focus for proper message routing
```

<a id="sym-1173431"></a>

## FNullWindow::SetOpacity

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 98 · prototype

```
void FNullWindow::SetOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171308)

Комментарий исходника

```
Sets the opacity of this window

@param	InOpacity	The new window opacity represented as a floating point scalar
```

<a id="sym-1173432"></a>

## FNullWindow::Enable

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 105 · prototype

```
void FNullWindow::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171309)

Комментарий исходника

```
Enables or disables the window.  If disabled the window receives no input

@param bEnable	true to enable the window, false to disable it.
```

<a id="sym-1173433"></a>

## FNullWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 108 · prototype

```
bool FNullWindow::IsPointInWindow(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171310)

Комментарий исходника

```
@return true if native window exists underneath the coordinates
```

<a id="sym-1173434"></a>

## FNullWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 111 · prototype

```
int32 FNullWindow::GetWindowBorderSize() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171311)

Комментарий исходника

```
Gets OS specific window border size. This is necessary because Win32 does not give control over this size.
```

<a id="sym-1173435"></a>

## FNullWindow::GetWindowTitleBarSize

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 114 · prototype

```
int32 FNullWindow::GetWindowTitleBarSize() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171312)

Комментарий исходника

```
Gets OS specific window title bar size
```

<a id="sym-1173436"></a>

## FNullWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 117 · prototype

```
void * FNullWindow::GetOSWindowHandle() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171313)

Комментарий исходника

```
Gets the OS Window handle in the form of a void pointer for other API's
```

<a id="sym-1173437"></a>

## FNullWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 120 · prototype

```
bool FNullWindow::IsForegroundWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171314)

Комментарий исходника

```
@return true if the window is in the foreground
```

<a id="sym-1173438"></a>

## FNullWindow::IsFullscreenSupported

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 123 · prototype

```
bool FNullWindow::IsFullscreenSupported() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171315)

Комментарий исходника

```
@return true if the window is in the foreground
```

<a id="sym-1173439"></a>

## FNullWindow::SetText

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 130 · prototype

```
void FNullWindow::SetText(const TCHAR * const Text)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171316)

Комментарий исходника

```
Sets the window text - usually the title but can also be text content for things like controls

@param Text	The window's title or content text
```

<a id="sym-1173440"></a>

## FNullWindow::GetDefinition

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 133 · prototype

```
const FGenericWindowDefinition & FNullWindow::GetDefinition() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171317)

Комментарий исходника

```
@return	The definition describing properties of the window
```

<a id="sym-1173441"></a>

## FNullWindow::IsDefinitionValid

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 136 · prototype

```
bool FNullWindow::IsDefinitionValid() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171318)

Комментарий исходника

```
@return	Returns true if the window definition is valid
```

<a id="sym-1173442"></a>

## FNullWindow::AdjustCachedSize

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 139 · prototype

```
void FNullWindow::AdjustCachedSize(FVector2D & Size) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171319)

Комментарий исходника

```
@return	Gives the native window a chance to adjust our stored window size before we cache it off
```

<a id="sym-1173443"></a>

## FNullWindow::GetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 141 · function

```
float FNullWindow::GetDPIScaleFactor() const
```

AST · строки 141–144

```
143 Возвращает DPIScaleFactor
```

<a id="sym-1173444"></a>

## FNullWindow::SetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 146 · function

```
void FNullWindow::SetDPIScaleFactor(float Value)
```

Выполняет присваивание DPIScaleFactor из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в DPIScaleFactor значение Value
```

<a id="sym-1173445"></a>

## FNullWindow::IsManualManageDPIChanges

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 152 · prototype

```
bool FNullWindow::IsManualManageDPIChanges() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171320)

Комментарий исходника

```
determines whether or not this window does its own DPI management
```

<a id="sym-1173446"></a>

## FNullWindow::SetManualManageDPIChanges

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 155 · prototype

```
void FNullWindow::SetManualManageDPIChanges(const bool bAutoHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171321)

Комментарий исходника

```
call with a true argument if this window need to do its custom size management in response to DPI variations
```

<a id="sym-1173447"></a>

## FNullWindow::DrawAttention

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 165 · prototype

```
void FNullWindow::DrawAttention(const FWindowDrawAttentionParameters & Parameters)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171322)

Комментарий исходника

```
Attempts to draw the user's attention to this window in whatever way is
appropriate for the platform if this window is not the current active
window.

@param Parameters The parameters for drawing attention. Depending on
       the platform, not all parameters may be supported.
```

<a id="sym-1173448"></a>

## FNullWindow::SetNativeWindowButtonsVisibility

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 168 · prototype

```
void FNullWindow::SetNativeWindowButtonsVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171323)

Комментарий исходника

```
Shows or hides native window buttons on platforms that use them
```

<a id="sym-1173449"></a>

## FNullWindow::IsRenderingOffScreen

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 171 · prototype

```
bool FNullWindow::IsRenderingOffScreen() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171324)

Комментарий исходника

```
Always returns true, since null windows won't present frames to a display.
```

<a id="sym-1173450"></a>

## FNullWindow::FNullWindow

Source/Runtime/ApplicationCore/Public/Null/NullWindow.h, строка 177 · prototype

```
FNullWindow::FNullWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171287)

Комментарий исходника

```
Protect the constructor; only TSharedRefs of this class can be made.
```

<a id="sym-1173451"></a>

## FUnixApplicationErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/ApplicationCore/Public/Unix/UnixApplicationErrorOutputDevice.h, строка 11 · prototype

```
void FUnixApplicationErrorOutputDevice::HandleErrorRestoreUI()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171325)

<a id="sym-1173452"></a>

## FUnixFeedbackContext::FUnixFeedbackContext

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 29 · function

```
FUnixFeedbackContext::FUnixFeedbackContext()
```

AST · строки 29–33

```
30 Инициализирует — : FFeedbackContext() , Context( NULL ) , SlowTaskCount( 0 )
33 Пустое тело функции.
```

<a id="sym-1173453"></a>

## FUnixFeedbackContext::Serialize

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 35 · prototype

```
void FUnixFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171326)

<a id="sym-1173454"></a>

## FUnixFeedbackContext::Serialize

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 36 · prototype

```
void FUnixFeedbackContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171327)

<a id="sym-1173455"></a>

## FUnixFeedbackContext::SerializeRecord

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 37 · prototype

```
void FUnixFeedbackContext::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171328)

<a id="sym-1173456"></a>

## FUnixFeedbackContext::YesNof

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 40 · prototype

```
bool FUnixFeedbackContext::YesNof(const FText & Question)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171329)

Комментарий исходника

```
Ask the user a binary question, returning their answer
```

<a id="sym-1173457"></a>

## FUnixFeedbackContext::BeginSlowTask

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 42 · function

```
void FUnixFeedbackContext::BeginSlowTask(const FText & Task,bool ShowProgressDialog,bool bShowCancelButton=false)
```

AST · строки 42–45

```
44 Записывает в GIsSlowTask значение ++SlowTaskCount>0
```

<a id="sym-1173458"></a>

## FUnixFeedbackContext::EndSlowTask

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 47 · function

```
void FUnixFeedbackContext::EndSlowTask()
```

AST · строки 47–51

```
49 Вызывает check(SlowTaskCount>0)
50 Записывает в GIsSlowTask значение --SlowTaskCount>0
```

<a id="sym-1173459"></a>

## FUnixFeedbackContext::StatusUpdate

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 53 · function

```
bool FUnixFeedbackContext::StatusUpdate(int32 Numerator,int32 Denominator,const FText & StatusText)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-1173460"></a>

## FUnixFeedbackContext::GetContext

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 58 · function

```
FContextSupplier * FUnixFeedbackContext::GetContext() const
```

AST · строки 58–61

```
60 Возвращает Context
```

<a id="sym-1173461"></a>

## FUnixFeedbackContext::SetContext

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 63 · function

```
void FUnixFeedbackContext::SetContext(FContextSupplier * InSupplier)
```

Выполняет присваивание Context из InSupplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в Context значение InSupplier
```

<a id="sym-1173462"></a>

## FUnixFeedbackContext::LogErrorToSysLog

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 69 · prototype

```
void FUnixFeedbackContext::LogErrorToSysLog(const TCHAR * V,const FName & Category,double Time) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 17](symbols-1172.md#sym-1171327)

<a id="sym-1173463"></a>

## FUnixFeedbackContext::LogErrorRecordToSysLog

Source/Runtime/ApplicationCore/Public/Unix/UnixFeedbackContext.h, строка 70 · prototype

```
void FUnixFeedbackContext::LogErrorRecordToSysLog(const UE::FLogRecord & Record) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 29](symbols-1172.md#sym-1171328)

<a id="sym-1173464"></a>

## FUnixPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Public/Unix/UnixPlatformSurvey.h, строка 18 · prototype

```
bool FUnixPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171332)

Комментарий исходника

```
Start, or check on, the hardware survey
```

<a id="sym-1173465"></a>

## FUnixPlatformSurvey::WriteFStringToResults

Source/Runtime/ApplicationCore/Public/Unix/UnixPlatformSurvey.h, строка 25 · prototype

```
void FUnixPlatformSurvey::WriteFStringToResults(TCHAR * OutBuffer,const FString & InString)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171333)

Комментарий исходника

```
Safely write strings into the fixed length TCHAR buffers of a FHardwareSurveyResults member
```

<a id="sym-1173466"></a>

## FWindowsUIABaseProvider::OnUIAManagerDestroyed

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIABaseProvider.h, строка 25 · prototype

```
void FWindowsUIABaseProvider::OnUIAManagerDestroyed()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171336)

Комментарий исходника

```
Notify the Provider that the backing application no longer exists.
```

<a id="sym-1173467"></a>

## FWindowsUIABaseProvider::FWindowsUIABaseProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIABaseProvider.h, строка 28 · prototype

```
FWindowsUIABaseProvider::FWindowsUIABaseProvider(FWindowsUIAManager & InManager,TSharedRef<IAccessibleWidget> InWidget)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171334)

<a id="sym-1173468"></a>

## FWindowsUIABaseProvider::~FWindowsUIABaseProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIABaseProvider.h, строка 29 · prototype

```
FWindowsUIABaseProvider::~FWindowsUIABaseProvider()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171335)

<a id="sym-1173469"></a>

## FWindowsUIABaseProvider::IsValid

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIABaseProvider.h, строка 35 · prototype

```
bool FWindowsUIABaseProvider::IsValid() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171339)

Комментарий исходника

```
Check whether this Provider can have operations called on it. This might return false if the
application is being destroyed, or if the underlying accessible widget is no longer valid.
```

<a id="sym-1173470"></a>

## FWindowsUIABaseProvider::IncrementRef

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIABaseProvider.h, строка 38 · prototype

```
uint32 FWindowsUIABaseProvider::IncrementRef()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171337)

Комментарий исходника

```
Add one to RefCount, and return the new RefCount
```

<a id="sym-1173471"></a>

## FWindowsUIABaseProvider::DecrementRef

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIABaseProvider.h, строка 40 · prototype

```
uint32 FWindowsUIABaseProvider::DecrementRef()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171338)

Комментарий исходника

```
Subtract one from RefCount, and return the new RefCount. If RefCount is 0, deletes the Provider and returns 0.
```

<a id="sym-1173472"></a>

## FWindowsUIATextRangeProvider::FWindowsUIATextRangeProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 22 · prototype

```
FWindowsUIATextRangeProvider::FWindowsUIATextRangeProvider(FWindowsUIAManager & InManager,TSharedRef<IAccessibleWidget> InWidget,FTextRange InRange)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171340)

<a id="sym-1173473"></a>

## FWindowsUIATextRangeProvider::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 25 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::QueryInterface(REFIID riid,void ** ppInterface)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171342)

Комментарий исходника

```
IUnknown
```

<a id="sym-1173474"></a>

## FWindowsUIATextRangeProvider::AddRef

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 26 · prototype

```
ULONG STDCALL FWindowsUIATextRangeProvider::AddRef()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171345)

<a id="sym-1173475"></a>

## FWindowsUIATextRangeProvider::Release

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 27 · prototype

```
ULONG STDCALL FWindowsUIATextRangeProvider::Release()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171346)

<a id="sym-1173476"></a>

## FWindowsUIATextRangeProvider::Clone

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 31 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::Clone(ITextRangeProvider ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171347)

Комментарий исходника

```
ITextRangeProvider
```

<a id="sym-1173477"></a>

## FWindowsUIATextRangeProvider::Compare

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 32 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::Compare(ITextRangeProvider * range,BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171349)

<a id="sym-1173478"></a>

## FWindowsUIATextRangeProvider::CompareEndpoints

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 33 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::CompareEndpoints(TextPatternRangeEndpoint endpoint,ITextRangeProvider * targetRange,TextPatternRangeEndpoint targetEndpoint,int * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171351)

<a id="sym-1173479"></a>

## FWindowsUIATextRangeProvider::ExpandToEnclosingUnit

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 34 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::ExpandToEnclosingUnit(TextUnit unit)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171352)

<a id="sym-1173480"></a>

## FWindowsUIATextRangeProvider::FindAttribute

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 35 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::FindAttribute(TEXTATTRIBUTEID attributeId,VARIANT val,BOOL backward,ITextRangeProvider ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171354)

<a id="sym-1173481"></a>

## FWindowsUIATextRangeProvider::FindText

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 36 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::FindText(BSTR text,BOOL backward,BOOL ignoreCase,ITextRangeProvider ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171355)

<a id="sym-1173482"></a>

## FWindowsUIATextRangeProvider::GetAttributeValue

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 37 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::GetAttributeValue(TEXTATTRIBUTEID attributeId,VARIANT * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171357)

<a id="sym-1173483"></a>

## FWindowsUIATextRangeProvider::GetBoundingRectangles

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 38 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::GetBoundingRectangles(SAFEARRAY ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171358)

<a id="sym-1173484"></a>

## FWindowsUIATextRangeProvider::GetEnclosingElement

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 39 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::GetEnclosingElement(IRawElementProviderSimple ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171359)

<a id="sym-1173485"></a>

## FWindowsUIATextRangeProvider::GetText

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 40 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::GetText(int maxLength,BSTR * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171361)

<a id="sym-1173486"></a>

## FWindowsUIATextRangeProvider::Move

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 41 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::Move(TextUnit unit,int count,int * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171363)

<a id="sym-1173487"></a>

## FWindowsUIATextRangeProvider::MoveEndpointByUnit

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 42 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::MoveEndpointByUnit(TextPatternRangeEndpoint endpoint,TextUnit unit,int count,int * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171364)

<a id="sym-1173488"></a>

## FWindowsUIATextRangeProvider::MoveEndpointByRange

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 43 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::MoveEndpointByRange(TextPatternRangeEndpoint endpoint,ITextRangeProvider * targetRange,TextPatternRangeEndpoint targetEndpoint)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171365)

<a id="sym-1173489"></a>

## FWindowsUIATextRangeProvider::Select

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 44 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::Select()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171367)

<a id="sym-1173490"></a>

## FWindowsUIATextRangeProvider::AddToSelection

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 45 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::AddToSelection()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171368)

<a id="sym-1173491"></a>

## FWindowsUIATextRangeProvider::RemoveFromSelection

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 46 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::RemoveFromSelection()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171369)

<a id="sym-1173492"></a>

## FWindowsUIATextRangeProvider::ScrollIntoView

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 47 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::ScrollIntoView(BOOL alignToTop)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171370)

<a id="sym-1173493"></a>

## FWindowsUIATextRangeProvider::GetChildren

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 48 · prototype

```
HRESULT STDCALL FWindowsUIATextRangeProvider::GetChildren(SAFEARRAY ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171371)

<a id="sym-1173494"></a>

## FWindowsUIATextRangeProvider::TextFromTextRange

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 57 · prototype

```
FString FWindowsUIATextRangeProvider::TextFromTextRange()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171343)

Комментарий исходника

```
Gets the substring that this text range Provider represents.

@return A substring of the underlying widget's text from TextRange's begin/end indices.
```

<a id="sym-1173495"></a>

## FWindowsUIATextRangeProvider::TextFromTextRange

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 58 · prototype

```
FString FWindowsUIATextRangeProvider::TextFromTextRange(const FString & InString,const FTextRange & InRange)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171344)

<a id="sym-1173496"></a>

## FWindowsUIATextRangeProvider::~FWindowsUIATextRangeProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 64 · prototype

```
FWindowsUIATextRangeProvider::~FWindowsUIATextRangeProvider()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171341)

<a id="sym-1173497"></a>

## FWindowsUIAControlProvider::FWindowsUIAControlProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 87 · prototype

```
FWindowsUIAControlProvider::FWindowsUIAControlProvider(FWindowsUIAManager & Manager,TSharedRef<IAccessibleWidget> InWidget)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171372)

<a id="sym-1173498"></a>

## FWindowsUIAControlProvider::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 90 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::QueryInterface(REFIID riid,void ** ppInterface)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171374)

Комментарий исходника

```
IUnknown
```

<a id="sym-1173499"></a>

## FWindowsUIAControlProvider::AddRef

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 91 · prototype

```
ULONG STDCALL FWindowsUIAControlProvider::AddRef()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171375)

<a id="sym-1173500"></a>

## FWindowsUIAControlProvider::Release

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 92 · prototype

```
ULONG STDCALL FWindowsUIAControlProvider::Release()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171376)

<a id="sym-1173501"></a>

## FWindowsUIAControlProvider::Invoke

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 96 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::Invoke()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171377)

Комментарий исходника

```
IInvokeProvider
```

<a id="sym-1173502"></a>

## FWindowsUIAControlProvider::SetValue

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 100 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::SetValue(double val)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171379)

Комментарий исходника

```
IRangeValueProvider
```

<a id="sym-1173503"></a>

## FWindowsUIAControlProvider::get_Value

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 101 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_Value(double * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171381)

<a id="sym-1173504"></a>

## FWindowsUIAControlProvider::get_IsReadOnly

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 102 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_IsReadOnly(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171383)

<a id="sym-1173505"></a>

## FWindowsUIAControlProvider::get_Maximum

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 103 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_Maximum(double * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171385)

<a id="sym-1173506"></a>

## FWindowsUIAControlProvider::get_Minimum

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 104 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_Minimum(double * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171387)

<a id="sym-1173507"></a>

## FWindowsUIAControlProvider::get_LargeChange

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 105 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_LargeChange(double * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171389)

<a id="sym-1173508"></a>

## FWindowsUIAControlProvider::get_SmallChange

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 106 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_SmallChange(double * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171391)

<a id="sym-1173509"></a>

## FWindowsUIAControlProvider::get_DocumentRange

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 110 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_DocumentRange(ITextRangeProvider ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171393)

Комментарий исходника

```
ITextProvider
```

<a id="sym-1173510"></a>

## FWindowsUIAControlProvider::get_SupportedTextSelection

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 111 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_SupportedTextSelection(SupportedTextSelection * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171395)

<a id="sym-1173511"></a>

## FWindowsUIAControlProvider::GetSelection

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 112 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::GetSelection(SAFEARRAY ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171396)

<a id="sym-1173512"></a>

## FWindowsUIAControlProvider::GetVisibleRanges

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 113 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::GetVisibleRanges(SAFEARRAY ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171398)

<a id="sym-1173513"></a>

## FWindowsUIAControlProvider::RangeFromChild

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 114 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::RangeFromChild(IRawElementProviderSimple * childElement,ITextRangeProvider ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171399)

<a id="sym-1173514"></a>

## FWindowsUIAControlProvider::RangeFromPoint

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 115 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::RangeFromPoint(UiaPoint point,ITextRangeProvider ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171400)

<a id="sym-1173515"></a>

## FWindowsUIAControlProvider::get_ToggleState

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 119 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_ToggleState(ToggleState * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171401)

Комментарий исходника

```
IToggleState
```

<a id="sym-1173516"></a>

## FWindowsUIAControlProvider::Toggle

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 120 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::Toggle()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171403)

<a id="sym-1173517"></a>

## FWindowsUIAControlProvider::get_CanMove

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 124 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_CanMove(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171405)

Комментарий исходника

```
ITransformProvider
```

<a id="sym-1173518"></a>

## FWindowsUIAControlProvider::get_CanResize

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 125 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_CanResize(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171407)

<a id="sym-1173519"></a>

## FWindowsUIAControlProvider::get_CanRotate

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 126 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_CanRotate(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171409)

<a id="sym-1173520"></a>

## FWindowsUIAControlProvider::Move

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 127 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::Move(double x,double y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171411)

<a id="sym-1173521"></a>

## FWindowsUIAControlProvider::Resize

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 128 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::Resize(double width,double height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171412)

<a id="sym-1173522"></a>

## FWindowsUIAControlProvider::Rotate

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 129 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::Rotate(double degrees)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171413)

<a id="sym-1173523"></a>

## FWindowsUIAControlProvider::SetValue

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 133 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::SetValue(LPCWSTR val)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171414)

Комментарий исходника

```
IValueProvider
```

<a id="sym-1173524"></a>

## FWindowsUIAControlProvider::get_Value

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 134 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_Value(BSTR * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171416)

<a id="sym-1173525"></a>

## FWindowsUIAControlProvider::Close

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 139 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::Close()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171418)

Комментарий исходника

```
IWindowProvider
```

<a id="sym-1173526"></a>

## FWindowsUIAControlProvider::get_CanMaximize

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 140 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_CanMaximize(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171420)

<a id="sym-1173527"></a>

## FWindowsUIAControlProvider::get_CanMinimize

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 141 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_CanMinimize(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171422)

<a id="sym-1173528"></a>

## FWindowsUIAControlProvider::get_IsModal

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 142 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_IsModal(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171424)

<a id="sym-1173529"></a>

## FWindowsUIAControlProvider::get_IsTopmost

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 143 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_IsTopmost(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171426)

<a id="sym-1173530"></a>

## FWindowsUIAControlProvider::get_WindowInteractionState

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 144 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_WindowInteractionState(WindowInteractionState * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171428)

<a id="sym-1173531"></a>

## FWindowsUIAControlProvider::get_WindowVisualState

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 145 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::get_WindowVisualState(WindowVisualState * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171430)

<a id="sym-1173532"></a>

## FWindowsUIAControlProvider::SetVisualState

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 146 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::SetVisualState(WindowVisualState state)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171432)

<a id="sym-1173533"></a>

## FWindowsUIAControlProvider::WaitForInputIdle

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 147 · prototype

```
HRESULT STDCALL FWindowsUIAControlProvider::WaitForInputIdle(int milliseconds,BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171434)

<a id="sym-1173534"></a>

## FWindowsUIAControlProvider::get_CanSelectMultiple

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 152 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::get_CanSelectMultiple(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171435)

Комментарий исходника

```
ISelectionProvider
HRESULT STDMETHODCALLTYPE GetSelection(SAFEARRAY** pRetVal) override; // duplicate from ITextProvider. Implementation also there
```

<a id="sym-1173535"></a>

## FWindowsUIAControlProvider::get_IsSelectionRequired

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 153 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::get_IsSelectionRequired(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171437)

<a id="sym-1173536"></a>

## FWindowsUIAControlProvider::Select

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 157 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::Select()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171439)

Комментарий исходника

```
ISelectionItemProvider
```

<a id="sym-1173537"></a>

## FWindowsUIAControlProvider::AddToSelection

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 158 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::AddToSelection()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171441)

<a id="sym-1173538"></a>

## FWindowsUIAControlProvider::RemoveFromSelection

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 159 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::RemoveFromSelection()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171442)

<a id="sym-1173539"></a>

## FWindowsUIAControlProvider::get_IsSelected

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 160 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::get_IsSelected(BOOL * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171443)

<a id="sym-1173540"></a>

## FWindowsUIAControlProvider::get_SelectionContainer

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 161 · prototype

```
HRESULT STDMETHODCALLTYPE FWindowsUIAControlProvider::get_SelectionContainer(IRawElementProviderSimple ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171445)

<a id="sym-1173541"></a>

## FWindowsUIAControlProvider::~FWindowsUIAControlProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAControlProvider.h, строка 164 · prototype

```
FWindowsUIAControlProvider::~FWindowsUIAControlProvider()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171373)

<a id="sym-1173542"></a>

## FWindowsUIAManager::FWindowsUIAManager

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 29 · prototype

```
FWindowsUIAManager::FWindowsUIAManager(const FWindowsApplication & InApplication)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171448)

<a id="sym-1173543"></a>

## FWindowsUIAManager::~FWindowsUIAManager

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 30 · prototype

```
FWindowsUIAManager::~FWindowsUIAManager()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171450)

<a id="sym-1173544"></a>

## FWindowsUIAManager::GetWidgetProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 42 · prototype

```
FWindowsUIAWidgetProvider & FWindowsUIAManager::GetWidgetProvider(TSharedRef<IAccessibleWidget> InWidget)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171451)

Комментарий исходника

```
Create a Windows UIA IRawElementProviderSimple from a given accessible widget. Providers are stored in a local cache,
and this function will allocate a new Provider if one does not already exist for the given widget. Using this function
will always increase the RefCount of the Provider by one.

If InWidget->IsWindow() returns true, a FWindowsUIAWindowProvider will be created instead of a FWindowsUIAWidgetProvider.

@param InWidget A non-null reference to an accessible widget
@return A reference to the cached Provider
```

<a id="sym-1173545"></a>

## FWindowsUIAManager::GetWindowProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 54 · prototype

```
FWindowsUIAWindowProvider & FWindowsUIAManager::GetWindowProvider(TSharedRef<FWindowsWindow> InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171452)

Комментарий исходника

```
Create a Windows UIA IRawElementProviderSimple from a given native window handle. Providers are stored in a local cache,
and this function will allocate a new Provider if one does not already exist for the given widget. Using this function
will always increase the RefCount of the Provider by one.

If the Provider cache is empty upon calling this function, it will activate accessibility in the entire application.

@param InWindow A non-null reference to a native window
@return A reference to the cached Provider
```

<a id="sym-1173546"></a>

## FWindowsUIAManager::OnWidgetProviderRemoved

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 63 · prototype

```
void FWindowsUIAManager::OnWidgetProviderRemoved(TSharedRef<IAccessibleWidget> InWidget)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171454)

Комментарий исходника

```
Notify the Manager that the RefCount for a Provider has reached 0, which will cause it to be removed from the cache.

If the Provider cache is empty after removing the Provider, accessibility will be disabled through the entire application.

@param InWidget The accessible widget backing the Provider that was removed
```

<a id="sym-1173547"></a>

## FWindowsUIAManager::OnAccessibleMessageHandlerChanged

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 68 · prototype

```
void FWindowsUIAManager::OnAccessibleMessageHandlerChanged()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171449)

Комментарий исходника

```
Notify the Manager that the accessible message handler for the application has changed, in order to relink to the accessible event delegate.
```

<a id="sym-1173548"></a>

## FWindowsUIAManager::GetCachedCurrentLocaleLCID

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 70 · function

```
uint32 FWindowsUIAManager::GetCachedCurrentLocaleLCID() const
```

AST · строки 70–70

```
70 Возвращает CachedCurrentLocaleLCID
```

<a id="sym-1173549"></a>

## FWindowsUIAManager::RunInGameThreadBlocking

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 78 · prototype

```
void FWindowsUIAManager::RunInGameThreadBlocking(const TFunction<void ()> & Function) const
```

Комментарий исходника

```
Runs the passed in function in the game thread. 
Blocks until the function completes execution in the game thread.

@param Function The function to run in the game thread
```

<a id="sym-1173550"></a>

## FWindowsUIAManager::DumpAccessibilityStats

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 84 · prototype

```
void FWindowsUIAManager::DumpAccessibilityStats() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171459)

<a id="sym-1173551"></a>

## FWindowsUIAManager::OnEventRaised

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 89 · prototype

```
void FWindowsUIAManager::OnEventRaised(const FAccessibleEventArgs & Args)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171456)

Комментарий исходника

```
Callback function for processing events raised from the AccessibleMessageHandler
```

<a id="sym-1173552"></a>

## FWindowsUIAManager::OnAccessibilityEnabled

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 92 · prototype

```
void FWindowsUIAManager::OnAccessibilityEnabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171453)

Комментарий исходника

```
Called when the first window widget provider is requested.
```

<a id="sym-1173553"></a>

## FWindowsUIAManager::OnAccessibilityDisabled

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 95 · prototype

```
void FWindowsUIAManager::OnAccessibilityDisabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171455)

Комментарий исходника

```
Called when the last widget provider is removed.
```

<a id="sym-1173554"></a>

## FWindowsUIAManager::UpdateCachedCurrentLocaleLCID

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAManager.h, строка 98 · prototype

```
void FWindowsUIAManager::UpdateCachedCurrentLocaleLCID()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171457)

Комментарий исходника

```
Updates the cached current locale LCID to match the current locale LCID in FInternationalization
```

<a id="sym-1173555"></a>

## WindowsUIAPropertyGetters::GetPropertyValueWindows

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAPropertyGetters.h, строка 19 · prototype

```
VARIANT WindowsUIAPropertyGetters::GetPropertyValueWindows(TSharedRef<IAccessibleWidget> AccessibleWidget,PROPERTYID WindowsPropertyId)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171460)

<a id="sym-1173556"></a>

## WindowsUIAPropertyGetters::GetPropertyValue

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAPropertyGetters.h, строка 20 · prototype

```
FVariant WindowsUIAPropertyGetters::GetPropertyValue(TSharedRef<IAccessibleWidget> AccessibleWidget,PROPERTYID WindowsPropertyId)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171461)

<a id="sym-1173557"></a>

## WindowsUIAPropertyGetters::FVariantToWindowsVariant

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAPropertyGetters.h, строка 26 · prototype

```
VARIANT WindowsUIAPropertyGetters::FVariantToWindowsVariant(const FVariant & Value)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171462)

Комментарий исходника

```
Convert an FVariant to a Windows VARIANT.
Only necessary conversions are implemented.
```

<a id="sym-1173558"></a>

## FWindowsUIAWidgetProvider::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 28 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::QueryInterface(REFIID riid,void ** ppInterface)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171468)

Комментарий исходника

```
IUnknown
```

<a id="sym-1173559"></a>

## FWindowsUIAWidgetProvider::AddRef

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 29 · prototype

```
ULONG STDCALL FWindowsUIAWidgetProvider::AddRef()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171469)

<a id="sym-1173560"></a>

## FWindowsUIAWidgetProvider::Release

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 30 · prototype

```
ULONG STDCALL FWindowsUIAWidgetProvider::Release()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171470)

<a id="sym-1173561"></a>

## FWindowsUIAWidgetProvider::get_ProviderOptions

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 34 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::get_ProviderOptions(ProviderOptions * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171473)

Комментарий исходника

```
IRawElementProviderSimple
```

<a id="sym-1173562"></a>

## FWindowsUIAWidgetProvider::GetPatternProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 35 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::GetPatternProvider(PATTERNID patternId,IUnknown ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171474)

<a id="sym-1173563"></a>

## FWindowsUIAWidgetProvider::GetPropertyValue

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 36 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::GetPropertyValue(PROPERTYID propertyId,VARIANT * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171476)

<a id="sym-1173564"></a>

## FWindowsUIAWidgetProvider::get_HostRawElementProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 37 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::get_HostRawElementProvider(IRawElementProviderSimple ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171478)

<a id="sym-1173565"></a>

## FWindowsUIAWidgetProvider::Navigate

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 41 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::Navigate(NavigateDirection direction,IRawElementProviderFragment ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171479)

Комментарий исходника

```
IRawElementProviderFragment
```

<a id="sym-1173566"></a>

## FWindowsUIAWidgetProvider::GetRuntimeId

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 42 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::GetRuntimeId(SAFEARRAY ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171481)

<a id="sym-1173567"></a>

## FWindowsUIAWidgetProvider::get_BoundingRectangle

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 43 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::get_BoundingRectangle(UiaRect * pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171483)

<a id="sym-1173568"></a>

## FWindowsUIAWidgetProvider::GetEmbeddedFragmentRoots

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 44 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::GetEmbeddedFragmentRoots(SAFEARRAY ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171485)

<a id="sym-1173569"></a>

## FWindowsUIAWidgetProvider::SetFocus

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 45 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::SetFocus()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171486)

<a id="sym-1173570"></a>

## FWindowsUIAWidgetProvider::get_FragmentRoot

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 46 · prototype

```
HRESULT STDCALL FWindowsUIAWidgetProvider::get_FragmentRoot(IRawElementProviderFragmentRoot ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171488)

<a id="sym-1173571"></a>

## FWindowsUIAWidgetProvider::SupportsInterface

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 57 · prototype

```
bool FWindowsUIAWidgetProvider::SupportsInterface(PATTERNID PatternId) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171471)

Комментарий исходника

```
Check if this Provider implements a specific control pattern. A FWindowsUIAControlProvider can
then be created of the pattern is supported. Since this is a helper function, the caller should
separately ensure IsValid() before doing anything with the result.

@param PatternId The control pattern to check for
@return true if a control Provider can be created for this Provider for this control pattern
```

<a id="sym-1173572"></a>

## FWindowsUIAWidgetProvider::FWindowsUIAWidgetProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 60 · prototype

```
FWindowsUIAWidgetProvider::FWindowsUIAWidgetProvider(FWindowsUIAManager & InManager,TSharedRef<IAccessibleWidget> InWidget)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171466)

<a id="sym-1173573"></a>

## FWindowsUIAWidgetProvider::~FWindowsUIAWidgetProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 61 · prototype

```
FWindowsUIAWidgetProvider::~FWindowsUIAWidgetProvider()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171467)

<a id="sym-1173574"></a>

## FWindowsUIAWindowProvider::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 79 · prototype

```
HRESULT STDCALL FWindowsUIAWindowProvider::QueryInterface(REFIID riid,void ** ppInterface)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171492)

Комментарий исходника

```
IUnknown
```

<a id="sym-1173575"></a>

## FWindowsUIAWindowProvider::AddRef

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 80 · prototype

```
ULONG STDCALL FWindowsUIAWindowProvider::AddRef()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171493)

<a id="sym-1173576"></a>

## FWindowsUIAWindowProvider::Release

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 81 · prototype

```
ULONG STDCALL FWindowsUIAWindowProvider::Release()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171494)

<a id="sym-1173577"></a>

## FWindowsUIAWindowProvider::get_HostRawElementProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 85 · prototype

```
HRESULT STDCALL FWindowsUIAWindowProvider::get_HostRawElementProvider(IRawElementProviderSimple ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171495)

Комментарий исходника

```
IRawElementProviderSimple
```

<a id="sym-1173578"></a>

## FWindowsUIAWindowProvider::GetPatternProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 86 · prototype

```
HRESULT STDCALL FWindowsUIAWindowProvider::GetPatternProvider(PATTERNID patternId,IUnknown ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171497)

<a id="sym-1173579"></a>

## FWindowsUIAWindowProvider::ElementProviderFromPoint

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 90 · prototype

```
HRESULT STDCALL FWindowsUIAWindowProvider::ElementProviderFromPoint(double x,double y,IRawElementProviderFragment ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171499)

Комментарий исходника

```
IRawElementProviderFragmentRoot
```

<a id="sym-1173580"></a>

## FWindowsUIAWindowProvider::GetFocus

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 91 · prototype

```
HRESULT STDCALL FWindowsUIAWindowProvider::GetFocus(IRawElementProviderFragment ** pRetVal)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171501)

<a id="sym-1173581"></a>

## FWindowsUIAWindowProvider::FWindowsUIAWindowProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 96 · prototype

```
FWindowsUIAWindowProvider::FWindowsUIAWindowProvider(FWindowsUIAManager & InManager,TSharedRef<IAccessibleWidget> InWidget)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171490)

Комментарий исходника

```
Note: InWidget must also be an IAccessibleWindow
```

<a id="sym-1173582"></a>

## FWindowsUIAWindowProvider::~FWindowsUIAWindowProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 97 · prototype

```
FWindowsUIAWindowProvider::~FWindowsUIAWindowProvider()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171491)

<a id="sym-1173583"></a>

## FScopedWidgetProvider::FScopedWidgetProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 108 · function

```
FScopedWidgetProvider::FScopedWidgetProvider(FWindowsUIAWidgetProvider & InProvider)
```

AST · строки 108–111

```
109 Инициализирует — : Provider(InProvider)
110 Пустое тело функции.
```

<a id="sym-1173584"></a>

## FScopedWidgetProvider::~FScopedWidgetProvider

Source/Runtime/ApplicationCore/Public/Windows/Accessibility/WindowsUIAWidgetProvider.h, строка 112 · function

```
FScopedWidgetProvider::~FScopedWidgetProvider()
```

Передаёт управление Provider.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Provider.Release()
```

<a id="sym-1173585"></a>

## FTextStoreACP::FTextStoreACP

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 20 · prototype

```
FTextStoreACP::FTextStoreACP(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171506)

<a id="sym-1173586"></a>

## FTextStoreACP::~FTextStoreACP

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 21 · prototype

```
FTextStoreACP::~FTextStoreACP()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1173587"></a>

## FTextStoreACP::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 24 · prototype

```
STDMETHODIMP FTextStoreACP::QueryInterface(REFIID riid,void ** ppvObj)
```

Комментарий исходника

```
IUnknown Interface Begin
```

<a id="sym-1173588"></a>

## FTextStoreACP::AddRef

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 25 · prototype

```
ULONG FTextStoreACP::AddRef(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 55](symbols-1172.md#sym-1171507)

<a id="sym-1173589"></a>

## FTextStoreACP::Release

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 26 · prototype

```
ULONG FTextStoreACP::Release(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173590"></a>

## FTextStoreACP::AdviseSink

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 30 · prototype

```
STDMETHODIMP FTextStoreACP::AdviseSink(__RPC__in REFIID riid,__RPC__in_opt IUnknown * punk,DWORD dwMask)
```

Комментарий исходника

```
ITextStoreACP Interface Begin
```

<a id="sym-1173591"></a>

## FTextStoreACP::UnadviseSink

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 31 · prototype

```
STDMETHODIMP FTextStoreACP::UnadviseSink(__RPC__in_opt IUnknown * punk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173592"></a>

## FTextStoreACP::RequestLock

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 32 · prototype

```
STDMETHODIMP FTextStoreACP::RequestLock(DWORD dwLockFlags,HRESULT * phrSession)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173593"></a>

## FTextStoreACP::GetStatus

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 34 · prototype

```
STDMETHODIMP FTextStoreACP::GetStatus(__RPC__out TS_STATUS * pdcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173594"></a>

## FTextStoreACP::GetEndACP

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 35 · prototype

```
STDMETHODIMP FTextStoreACP::GetEndACP(__RPC__out LONG * pacp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173595"></a>

## FTextStoreACP::GetSelection

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 38 · prototype

```
STDMETHODIMP FTextStoreACP::GetSelection(ULONG ulIndex,ULONG ulCount,__RPC__out_ecount_part (ulCount,* pcFetched)TS_SELECTION_ACP * pSelection,__RPC__out ULONG * pcFetched)
```

Комментарий исходника

```
Selection Methods
```

<a id="sym-1173596"></a>

## FTextStoreACP::SetSelection

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 39 · prototype

```
STDMETHODIMP FTextStoreACP::SetSelection(ULONG ulCount,__RPC__in_ecount_full (ulCount)const TS_SELECTION_ACP * pSelection)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 700](symbols-1172.md#sym-1171532)

<a id="sym-1173597"></a>

## FTextStoreACP::RequestSupportedAttrs

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 42 · prototype

```
STDMETHODIMP FTextStoreACP::RequestSupportedAttrs(DWORD dwFlags,ULONG cFilterAttrs,__RPC__in_ecount_full_opt (cFilterAttrs)const TS_ATTRID * paFilterAttrs)
```

Комментарий исходника

```
Attributes Methods
```

<a id="sym-1173598"></a>

## FTextStoreACP::RequestAttrsAtPosition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 43 · prototype

```
STDMETHODIMP FTextStoreACP::RequestAttrsAtPosition(LONG acpPos,ULONG cFilterAttrs,__RPC__in_ecount_full_opt (cFilterAttrs)const TS_ATTRID * paFilterAttrs,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173599"></a>

## FTextStoreACP::RequestAttrsTransitioningAtPosition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 44 · prototype

```
STDMETHODIMP FTextStoreACP::RequestAttrsTransitioningAtPosition(LONG acpPos,ULONG cFilterAttrs,__RPC__in_ecount_full_opt (cFilterAttrs)const TS_ATTRID * paFilterAttrs,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173600"></a>

## FTextStoreACP::FindNextAttrTransition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 45 · prototype

```
STDMETHODIMP FTextStoreACP::FindNextAttrTransition(LONG acpStart,LONG acpHalt,ULONG cFilterAttrs,__RPC__in_ecount_full_opt (cFilterAttrs)const TS_ATTRID * paFilterAttrs,DWORD dwFlags,__RPC__out LONG * pacpNext,__RPC__out BOOL * pfFound,__RPC__out LONG * plFoundOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173601"></a>

## FTextStoreACP::RetrieveRequestedAttrs

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 46 · prototype

```
STDMETHODIMP FTextStoreACP::RetrieveRequestedAttrs(ULONG ulCount,__RPC__out_ecount_part (ulCount,* pcFetched)TS_ATTRVAL * paAttrVals,__RPC__out ULONG * pcFetched)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173602"></a>

## FTextStoreACP::GetActiveView

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 49 · prototype

```
STDMETHODIMP FTextStoreACP::GetActiveView(__RPC__out TsViewCookie * pvcView)
```

Комментарий исходника

```
View Methods
```

<a id="sym-1173603"></a>

## FTextStoreACP::GetACPFromPoint

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 50 · prototype

```
STDMETHODIMP FTextStoreACP::GetACPFromPoint(TsViewCookie vcView,__RPC__in const POINT * pt,DWORD dwFlags,__RPC__out LONG * pacp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173604"></a>

## FTextStoreACP::GetTextExt

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 51 · prototype

```
STDMETHODIMP FTextStoreACP::GetTextExt(TsViewCookie vcView,LONG acpStart,LONG acpEnd,__RPC__out RECT * prc,__RPC__out BOOL * pfClipped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173605"></a>

## FTextStoreACP::GetScreenExt

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 52 · prototype

```
STDMETHODIMP FTextStoreACP::GetScreenExt(TsViewCookie vcView,__RPC__out RECT * prc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173606"></a>

## FTextStoreACP::GetWnd

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 53 · prototype

```
STDMETHODIMP FTextStoreACP::GetWnd(TsViewCookie vcView,__RPC__deref_out_opt HWND * phwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173607"></a>

## FTextStoreACP::GetText

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 56 · prototype

```
STDMETHODIMP FTextStoreACP::GetText(LONG acpStart,LONG acpEnd,__RPC__out_ecount_part (cchPlainReq,* pcchPlainOut)WCHAR * pchPlain,ULONG cchPlainReq,__RPC__out ULONG * pcchPlainOut,__RPC__out_ecount_part (ulRunInfoReq,* pulRunInfoOut)TS_RUNINFO * prgRunInfo,ULONG ulRunInfoReq,__RPC__out ULONG * pulRunInfoOut,__RPC__out LONG * pacpNext)
```

Комментарий исходника

```
Plain Character Methods
```

<a id="sym-1173608"></a>

## FTextStoreACP::QueryInsert

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 57 · prototype

```
STDMETHODIMP FTextStoreACP::QueryInsert(LONG acpInsertStart,LONG acpInsertEnd,ULONG cch,__RPC__out LONG * pacpResultStart,__RPC__out LONG * pacpResultEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173609"></a>

## FTextStoreACP::InsertTextAtSelection

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 58 · prototype

```
STDMETHODIMP FTextStoreACP::InsertTextAtSelection(DWORD dwFlags,__RPC__in_ecount_full (cch)const WCHAR * pchText,ULONG cch,__RPC__out LONG * pacpStart,__RPC__out LONG * pacpEnd,__RPC__out TS_TEXTCHANGE * pChange)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 704](symbols-1172.md#sym-1171532)

<a id="sym-1173610"></a>

## FTextStoreACP::SetText

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 59 · prototype

```
STDMETHODIMP FTextStoreACP::SetText(DWORD dwFlags,LONG acpStart,LONG acpEnd,__RPC__in_ecount_full (cch)const WCHAR * pchText,ULONG cch,__RPC__out TS_TEXTCHANGE * pChange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173611"></a>

## FTextStoreACP::GetEmbedded

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 62 · prototype

```
STDMETHODIMP FTextStoreACP::GetEmbedded(LONG acpPos,__RPC__in REFGUID rguidService,__RPC__in REFIID riid,__RPC__deref_out_opt IUnknown ** ppunk)
```

Комментарий исходника

```
Embedded Character Methods
```

<a id="sym-1173612"></a>

## FTextStoreACP::GetFormattedText

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 63 · prototype

```
STDMETHODIMP FTextStoreACP::GetFormattedText(LONG acpStart,LONG acpEnd,__RPC__deref_out_opt IDataObject ** ppDataObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173613"></a>

## FTextStoreACP::QueryInsertEmbedded

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 64 · prototype

```
STDMETHODIMP FTextStoreACP::QueryInsertEmbedded(__RPC__in const GUID * pguidService,__RPC__in const FORMATETC * pFormatEtc,__RPC__out BOOL * pfInsertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173614"></a>

## FTextStoreACP::InsertEmbedded

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 65 · prototype

```
STDMETHODIMP FTextStoreACP::InsertEmbedded(DWORD dwFlags,LONG acpStart,LONG acpEnd,__RPC__in_opt IDataObject * pDataObject,__RPC__out TS_TEXTCHANGE * pChange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173615"></a>

## FTextStoreACP::InsertEmbeddedAtSelection

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 66 · prototype

```
STDMETHODIMP FTextStoreACP::InsertEmbeddedAtSelection(DWORD dwFlags,__RPC__in_opt IDataObject * pDataObject,__RPC__out LONG * pacpStart,__RPC__out LONG * pacpEnd,__RPC__out TS_TEXTCHANGE * pChange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173616"></a>

## FTextStoreACP::OnStartComposition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 70 · prototype

```
STDMETHODIMP FTextStoreACP::OnStartComposition(__RPC__in_opt ITfCompositionView * pComposition,__RPC__out BOOL * pfOk)
```

Комментарий исходника

```
ITfContextOwnerCompositionSink Interface Begin
```

<a id="sym-1173617"></a>

## FTextStoreACP::OnUpdateComposition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 71 · prototype

```
STDMETHODIMP FTextStoreACP::OnUpdateComposition(__RPC__in_opt ITfCompositionView * pComposition,__RPC__in_opt ITfRange * pRangeNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173618"></a>

## FTextStoreACP::OnEndComposition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 72 · prototype

```
STDMETHODIMP FTextStoreACP::OnEndComposition(__RPC__in_opt ITfCompositionView * pComposition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1173619"></a>

## FTextStoreACP::FSupportedAttribute::FSupportedAttribute

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 84 · function

```
FTextStoreACP::FSupportedAttribute::FSupportedAttribute(const TS_ATTRID * const InId)
```

AST · строки 84–87

```
84 Инициализирует — : WantsDefault(false), Id(InId)
86 Вызывает VariantInit(&(DefaultValue))
```

<a id="sym-1173620"></a>

## FTextStoreACP::FLockManager::FLockManager

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 98 · function

```
FTextStoreACP::FLockManager::FLockManager()
```

AST · строки 98–99

```
98 Инициализирует — : LockType(0), IsPendingLockUpgrade(false)
99 Пустое тело функции.
```

<a id="sym-1173621"></a>

## FTextStoreACP::FAdviseSinkObject::FAdviseSinkObject

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 108 · function

```
FTextStoreACP::FAdviseSinkObject::FAdviseSinkObject()
```

AST · строки 108–108

```
108 Инициализирует — : TextStoreACPSink(nullptr), SinkFlags(0)
108 Пустое тело функции.
```

<a id="sym-1173622"></a>

## FTextStoreACP::FComposition::FComposition

Source/Runtime/ApplicationCore/Public/Windows/TextStoreACP.h, строка 121 · function

```
FTextStoreACP::FComposition::FComposition()
```

AST · строки 121–122

```
121 Инициализирует — : TSFCompositionView(nullptr)
122 Пустое тело функции.
```

<a id="sym-1173623"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWindowsDesktop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173624"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWindowsApplication_OnWindowCreated,HWND)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FWindowsApplication_OnWindowCreated,HWND). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1173625"></a>

## FTaskbarList::Create

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 82 · prototype

```
TSharedRef<FTaskbarList> FTaskbarList::Create()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171681)

Комментарий исходника

```
Create and initialize a new task bar list.

@return The new task bar list.
```

<a id="sym-1173626"></a>

## FTaskbarList::SetOverlayIcon

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 91 · prototype

```
void FTaskbarList::SetOverlayIcon(HWND WindowHandle,HICON Icon,FText Description)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171678)

Комментарий исходника

```
Sets the overlay icon of a task bar entry.

@param WindowHandle The window handle to change the overlay icon for.
@param Icon The overlay icon to set.
@param Description The overlay icon's description text.
```

<a id="sym-1173627"></a>

## FTaskbarList::SetProgressState

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 99 · prototype

```
void FTaskbarList::SetProgressState(HWND WindowHandle,ETaskbarProgressState::Type State)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171680)

Комментарий исходника

```
Sets the progress state of a task bar entry.

@param WindowHandle The window handle to change the progress state for.
@param State The new progress state.
```

<a id="sym-1173628"></a>

## FTaskbarList::SetProgressValue

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 108 · prototype

```
void FTaskbarList::SetProgressValue(HWND WindowHandle,uint64 Current,uint64 Total)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171679)

Комментарий исходника

```
Sets the progress value of a task bar entry.

@param WindowHandle The window handle to change the progress value for.
@param Current The current progress value.
@param Total The total progress value.
```

<a id="sym-1173629"></a>

## FTaskbarList::~FTaskbarList

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 111 · prototype

```
FTaskbarList::~FTaskbarList()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171677)

Комментарий исходника

```
Destructor.
```

<a id="sym-1173630"></a>

## FTaskbarList::FTaskbarList

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 116 · prototype

```
FTaskbarList::FTaskbarList()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171676)

Комментарий исходника

```
Hidden constructor (use FTaskbarList::Create).
```

<a id="sym-1173631"></a>

## FTaskbarList::Initialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 119 · prototype

```
void FTaskbarList::Initialize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171675)

Комментарий исходника

```
Initializes the task bar list instance.
```

<a id="sym-1173632"></a>

## FDeferredWindowsMessage::FDeferredWindowsMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 130 · function

```
FDeferredWindowsMessage::FDeferredWindowsMessage(const TSharedPtr<FWindowsWindow> & InNativeWindow,HWND InHWnd,uint32 InMessage,WPARAM InWParam,LPARAM InLParam,int32 InX=0,int32 InY=0,uint32 InRawInputFlags=0)
```

AST · строки 130–139

```
131 Инициализирует — : NativeWindow( InNativeWindow ) , hWND( InHWnd ) , Message( InMessage ) , wParam( InWParam ) , lParam( InLParam ) , X( InX ) , Y( InY ) , RawInputFlags( InRawInputFlags )
139 Пустое тело функции.
```

<a id="sym-1173633"></a>

## FDragDropOLEData::FDragDropOLEData

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 182 · function

```
FDragDropOLEData::FDragDropOLEData()
```

AST · строки 182–184

```
183 Инициализирует — : Type(None)
184 Пустое тело функции.
```

<a id="sym-1173634"></a>

## FDeferredWindowsDragDropOperation::FDeferredWindowsDragDropOperation

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 197 · function

```
FDeferredWindowsDragDropOperation::FDeferredWindowsDragDropOperation()
```

AST · строки 197–203

```
198 Инициализирует — : HWnd(NULL) , KeyState(0)
201 Записывает в CursorPosition.x значение 0
202 Записывает в CursorPosition.y значение 0
```

<a id="sym-1173635"></a>

## FDeferredWindowsDragDropOperation::MakeDragEnter

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 207 · function

```
FDeferredWindowsDragDropOperation FDeferredWindowsDragDropOperation::MakeDragEnter(HWND InHwnd,const FDragDropOLEData & InOLEData,::DWORD InKeyState,POINTL InCursorPosition)
```

AST · строки 207–216

```
209 Объявляет — FDeferredWindowsDragDropOperation NewOperation;
210 Записывает в NewOperation.OperationType значение EWindowsDragDropOperationType::DragEnter
211 Записывает в NewOperation.HWnd значение InHwnd
212 Записывает в NewOperation.OLEData значение InOLEData
213 Записывает в NewOperation.KeyState значение InKeyState
214 Записывает в NewOperation.CursorPosition значение InCursorPosition
215 Возвращает NewOperation
```

<a id="sym-1173636"></a>

## FDeferredWindowsDragDropOperation::MakeDragOver

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 218 · function

```
FDeferredWindowsDragDropOperation FDeferredWindowsDragDropOperation::MakeDragOver(HWND InHwnd,::DWORD InKeyState,POINTL InCursorPosition)
```

AST · строки 218–226

```
220 Объявляет — FDeferredWindowsDragDropOperation NewOperation;
221 Записывает в NewOperation.OperationType значение EWindowsDragDropOperationType::DragOver
222 Записывает в NewOperation.HWnd значение InHwnd
223 Записывает в NewOperation.KeyState значение InKeyState
224 Записывает в NewOperation.CursorPosition значение InCursorPosition
225 Возвращает NewOperation
```

<a id="sym-1173637"></a>

## FDeferredWindowsDragDropOperation::MakeDragLeave

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 228 · function

```
FDeferredWindowsDragDropOperation FDeferredWindowsDragDropOperation::MakeDragLeave(HWND InHwnd)
```

AST · строки 228–234

```
230 Объявляет — FDeferredWindowsDragDropOperation NewOperation;
231 Записывает в NewOperation.OperationType значение EWindowsDragDropOperationType::DragLeave
232 Записывает в NewOperation.HWnd значение InHwnd
233 Возвращает NewOperation
```

<a id="sym-1173638"></a>

## FDeferredWindowsDragDropOperation::MakeDrop

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 236 · function

```
FDeferredWindowsDragDropOperation FDeferredWindowsDragDropOperation::MakeDrop(HWND InHwnd,const FDragDropOLEData & InOLEData,::DWORD InKeyState,POINTL InCursorPosition)
```

AST · строки 236–245

```
238 Объявляет — FDeferredWindowsDragDropOperation NewOperation;
239 Записывает в NewOperation.OperationType значение EWindowsDragDropOperationType::Drop
240 Записывает в NewOperation.HWnd значение InHwnd
241 Записывает в NewOperation.OLEData значение InOLEData
242 Записывает в NewOperation.KeyState значение InKeyState
243 Записывает в NewOperation.CursorPosition значение InCursorPosition
244 Возвращает NewOperation
```

<a id="sym-1173639"></a>

## IWindowsMessageHandler::ProcessMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 276 · prototype

```
bool IWindowsMessageHandler::ProcessMessage(HWND hwnd,uint32 msg,WPARAM wParam,LPARAM lParam,int32 & OutResult)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1173640"></a>

## FWindowsApplication::CreateWindowsApplication

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 296 · prototype

```
FWindowsApplication * FWindowsApplication::CreateWindowsApplication(const HINSTANCE InstanceHandle,const HICON IconHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171595)

Комментарий исходника

```
Static: Creates a new Win32 application

@param InstanceHandle Win32 instance handle.
@param IconHandle Win32 application icon handle.
@return New application object.
```

<a id="sym-1173641"></a>

## FWindowsApplication::StaticPostPumpMessages

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 299 · prototype

```
void FWindowsApplication::StaticPostPumpMessages()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171682)

Комментарий исходника

```
Perform operations after pumping messages on global application.
```

<a id="sym-1173642"></a>

## FWindowsApplication::PostPumpMessages

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 302 · prototype

```
void FWindowsApplication::PostPumpMessages()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171683)

Комментарий исходника

```
Perform operations after pumping messages.
```

<a id="sym-1173643"></a>

## FWindowsApplication::ProcessRawMouseInput

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 313 · prototype

```
void FWindowsApplication::ProcessRawMouseInput(const RAWMOUSE & Mouse,RawMouseInputResult & OutResult)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171684)

Комментарий исходника

```
Process raw mouse input.
```

<a id="sym-1173644"></a>

## FWindowsApplication::ProcessWorkerInputs

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 316 · prototype

```
void FWindowsApplication::ProcessWorkerInputs()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171685)

Комментарий исходника

```
Process raw mouse inputs gathered from a helper thread/window.
```

<a id="sym-1173645"></a>

## FWindowsApplication::~FWindowsApplication

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 319 · prototype

```
FWindowsApplication::~FWindowsApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171607)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1173646"></a>

## FWindowsApplication::DeferDragDropOperation

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 324 · prototype

```
void FWindowsApplication::DeferDragDropOperation(const FDeferredWindowsDragDropOperation & DeferredDragDropOperation)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171665)

Комментарий исходника

```
Called by a window when an OLE Drag and Drop operation occurred on a non-game thread
```

<a id="sym-1173647"></a>

## FWindowsApplication::GetTaskbarList

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 326 · prototype

```
TSharedPtr<FTaskbarList> FWindowsApplication::GetTaskbarList()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171664)

<a id="sym-1173648"></a>

## FWindowsApplication::OnOLEDragEnter

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 329 · prototype

```
HRESULT FWindowsApplication::OnOLEDragEnter(const HWND HWnd,const FDragDropOLEData & OLEData,::DWORD KeyState,POINTL CursorPosition,::DWORD * CursorEffect)
```

Комментарий исходника

```
Invoked by a window when an OLE Drag and Drop first enters it.
```

<a id="sym-1173649"></a>

## FWindowsApplication::OnOLEDragOver

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 332 · prototype

```
HRESULT FWindowsApplication::OnOLEDragOver(const HWND HWnd,::DWORD KeyState,POINTL CursorPosition,::DWORD * CursorEffect)
```

Комментарий исходника

```
Invoked by a window when an OLE Drag and Drop moves over the window.
```

<a id="sym-1173650"></a>

## FWindowsApplication::OnOLEDragOut

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 335 · prototype

```
HRESULT FWindowsApplication::OnOLEDragOut(const HWND HWnd)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171668)

Комментарий исходника

```
Invoked by a window when an OLE Drag and Drop exits the window.
```

<a id="sym-1173651"></a>

## FWindowsApplication::OnOLEDrop

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 338 · prototype

```
HRESULT FWindowsApplication::OnOLEDrop(const HWND HWnd,const FDragDropOLEData & OLEData,::DWORD KeyState,POINTL CursorPosition,::DWORD * CursorEffect)
```

Комментарий исходника

```
Invoked by a window when an OLE Drag and Drop is dropped onto the window.
```

<a id="sym-1173652"></a>

## FWindowsApplication::AddMessageHandler

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 346 · prototype

```
void FWindowsApplication::AddMessageHandler(IWindowsMessageHandler & InMessageHandler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171670)

Комментарий исходника

```
Adds a Windows message handler with the application instance.

@param MessageHandler The message handler to register.
@see RemoveMessageHandler
```

<a id="sym-1173653"></a>

## FWindowsApplication::RemoveMessageHandler

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 354 · prototype

```
void FWindowsApplication::RemoveMessageHandler(IWindowsMessageHandler & InMessageHandler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171671)

Комментарий исходника

```
Removes a Windows message handler with the application instance.

@param MessageHandler The message handler to register.
@see AddMessageHandler
```

<a id="sym-1173654"></a>

## FWindowsApplication::SetMessageHandler

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 360 · prototype

```
void FWindowsApplication::SetMessageHandler(const TSharedRef<class FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171611)

<a id="sym-1173655"></a>

## FWindowsApplication::SetAccessibleMessageHandler

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 362 · prototype

```
void FWindowsApplication::SetAccessibleMessageHandler(const TSharedRef<FGenericAccessibleMessageHandler> & InAccessibleMessageHandler)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171612)

<a id="sym-1173656"></a>

## FWindowsApplication::PollGameDeviceState

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 364 · prototype

```
void FWindowsApplication::PollGameDeviceState(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171655)

<a id="sym-1173657"></a>

## FWindowsApplication::PumpMessages

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 365 · prototype

```
void FWindowsApplication::PumpMessages(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171653)

<a id="sym-1173658"></a>

## FWindowsApplication::ProcessDeferredEvents

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 366 · prototype

```
void FWindowsApplication::ProcessDeferredEvents(const float TimeDelta)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171654)

<a id="sym-1173659"></a>

## FWindowsApplication::MakeWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 367 · prototype

```
TSharedRef<FGenericWindow> FWindowsApplication::MakeWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171608)

<a id="sym-1173660"></a>

## FWindowsApplication::InitializeWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 368 · prototype

```
void FWindowsApplication::InitializeWindow(const TSharedRef<FGenericWindow> & Window,const TSharedRef<FGenericWindowDefinition> & InDefinition,const TSharedPtr<FGenericWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171609)

<a id="sym-1173661"></a>

## FWindowsApplication::SetCapture

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 369 · prototype

```
void FWindowsApplication::SetCapture(const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171618)

<a id="sym-1173662"></a>

## FWindowsApplication::GetCapture

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 370 · prototype

```
void * FWindowsApplication::GetCapture(void) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171619)

<a id="sym-1173663"></a>

## FWindowsApplication::IsMinimized

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 371 · function

```
bool FWindowsApplication::IsMinimized() const
```

AST · строки 371–371

```
371 Возвращает bMinimized
```

<a id="sym-1173664"></a>

## FWindowsApplication::SetHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 372 · prototype

```
void FWindowsApplication::SetHighPrecisionMouseMode(const bool Enable,const TSharedPtr<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171620)

<a id="sym-1173665"></a>

## FWindowsApplication::UpdateHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 373 · prototype

```
void FWindowsApplication::UpdateHighPrecisionMouseMode()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171623)

<a id="sym-1173666"></a>

## FWindowsApplication::IsUsingHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 374 · function

```
bool FWindowsApplication::IsUsingHighPrecisionMouseMode() const
```

AST · строки 374–374

```
374 Возвращает bUsingHighPrecisionMouseInput
```

<a id="sym-1173667"></a>

## FWindowsApplication::IsMouseAttached

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 375 · function

```
bool FWindowsApplication::IsMouseAttached() const
```

AST · строки 375–375

```
375 Возвращает bIsMouseAttached
```

<a id="sym-1173668"></a>

## FWindowsApplication::IsGamepadAttached

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 376 · prototype

```
bool FWindowsApplication::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171613)

<a id="sym-1173669"></a>

## FWindowsApplication::GetModifierKeys

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 377 · prototype

```
FModifierKeysState FWindowsApplication::GetModifierKeys() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171614)

<a id="sym-1173670"></a>

## FWindowsApplication::IsCursorDirectlyOverSlateWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 378 · prototype

```
bool FWindowsApplication::IsCursorDirectlyOverSlateWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171617)

<a id="sym-1173671"></a>

## FWindowsApplication::GetWorkArea

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 379 · prototype

```
FPlatformRect FWindowsApplication::GetWorkArea(const FPlatformRect & CurrentWindow) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171624)

<a id="sym-1173672"></a>

## FWindowsApplication::GetInitialDisplayMetrics

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 380 · prototype

```
void FWindowsApplication::GetInitialDisplayMetrics(FDisplayMetrics & OutDisplayMetrics) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171634)

<a id="sym-1173673"></a>

## FWindowsApplication::GetWindowTitleAlignment

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 381 · prototype

```
EWindowTitleAlignment::Type FWindowsApplication::GetWindowTitleAlignment() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171635)

<a id="sym-1173674"></a>

## FWindowsApplication::GetWindowTransparencySupport

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 382 · prototype

```
EWindowTransparency FWindowsApplication::GetWindowTransparencySupport() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171636)

<a id="sym-1173675"></a>

## FWindowsApplication::DestroyApplication

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 383 · prototype

```
void FWindowsApplication::DestroyApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171604)

<a id="sym-1173676"></a>

## FWindowsApplication::GetInputInterface

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 385 · function

```
IInputInterface * FWindowsApplication::GetInputInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 385–388

```
387 Возвращает this
```

<a id="sym-1173677"></a>

## FWindowsApplication::GetTextInputMethodSystem

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 390 · function

```
ITextInputMethodSystem * FWindowsApplication::GetTextInputMethodSystem()
```

Возвращает результат TextInputMethodSystem.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает TextInputMethodSystem.Get()
```

<a id="sym-1173678"></a>

## FWindowsApplication::AddExternalInputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 395 · prototype

```
void FWindowsApplication::AddExternalInputDevice(TSharedPtr<class IInputDevice> InputDevice)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171662)

<a id="sym-1173679"></a>

## FWindowsApplication::FinishedInputThisFrame

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 397 · prototype

```
void FWindowsApplication::FinishedInputThisFrame()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171663)

<a id="sym-1173680"></a>

## FWindowsApplication::SetForceFeedbackChannelValue

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 402 · prototype

```
void FWindowsApplication::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171656)

<a id="sym-1173681"></a>

## FWindowsApplication::SetForceFeedbackChannelValues

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 403 · prototype

```
void FWindowsApplication::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171657)

<a id="sym-1173682"></a>

## FWindowsApplication::SetHapticFeedbackValues

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 404 · prototype

```
void FWindowsApplication::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171658)

<a id="sym-1173683"></a>

## FWindowsApplication::SetLightColor

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 405 · prototype

```
void FWindowsApplication::SetLightColor(int32 ControllerId,FColor Color)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171659)

<a id="sym-1173684"></a>

## FWindowsApplication::ResetLightColor

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 406 · prototype

```
void FWindowsApplication::ResetLightColor(int32 ControllerId)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171660)

<a id="sym-1173685"></a>

## FWindowsApplication::SetDeviceProperty

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 407 · prototype

```
void FWindowsApplication::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171661)

<a id="sym-1173686"></a>

## FWindowsApplication::SupportsForceMaxTouchpadSensitivity

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 423 · prototype

```
bool FWindowsApplication::SupportsForceMaxTouchpadSensitivity()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171597)

<a id="sym-1173687"></a>

## FWindowsApplication::ApplyForceMaxTouchpadSensitivity

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 424 · prototype

```
void FWindowsApplication::ApplyForceMaxTouchpadSensitivity()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171598)

<a id="sym-1173688"></a>

## FWindowsApplication::RemoveForceMaxTouchpadSensitivity

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 425 · prototype

```
void FWindowsApplication::RemoveForceMaxTouchpadSensitivity()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171599)

<a id="sym-1173689"></a>

## FWindowsApplication::GetForceMaxTouchpadSensitivityRestorationValue

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 442 · prototype

```
EForceMaxTouchpadSensitivityRestorationValues FWindowsApplication::GetForceMaxTouchpadSensitivityRestorationValue()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171600)

<a id="sym-1173690"></a>

## FWindowsApplication::AppWndProc

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 448 · prototype

```
LRESULT CALLBACK FWindowsApplication::AppWndProc(HWND hwnd,uint32 msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171638)

Комментарий исходника

```
Windows callback for message processing (forwards messages to the FWindowsApplication instance).
```

<a id="sym-1173691"></a>

## FWindowsApplication::ProcessMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 451 · prototype

```
int32 FWindowsApplication::ProcessMessage(HWND hwnd,uint32 msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171639)

Комментарий исходника

```
Processes a single Windows message.
```

<a id="sym-1173692"></a>

## FWindowsApplication::ProcessMouseButton

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 454 · prototype

```
void FWindowsApplication::ProcessMouseButton(double CurrentTime,const TSharedPtr<FGenericWindow> & Window,USHORT ButtonFlags,USHORT DownFlag,USHORT UpFlag,EMouseButtons::Type MouseButton,FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171687)

Комментарий исходника

```
Processes mouse button.
```

<a id="sym-1173693"></a>

## FWindowsApplication::ProcessDeferredMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 457 · prototype

```
int32 FWindowsApplication::ProcessDeferredMessage(const FDeferredWindowsMessage & DeferredMessage)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171644)

Комментарий исходника

```
Processes a deferred Windows message.
```

<a id="sym-1173694"></a>

## FWindowsApplication::ProcessDeferredDragDropOperation

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 460 · prototype

```
void FWindowsApplication::ProcessDeferredDragDropOperation(const FDeferredWindowsDragDropOperation & Op)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171645)

Комментарий исходника

```
Processes deferred drag and drop operations.
```

<a id="sym-1173695"></a>

## FWindowsApplication::FWindowsApplication

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 463 · prototype

```
FWindowsApplication::FWindowsApplication(const HINSTANCE HInstance,const HICON IconHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171596)

Комментарий исходника

```
Hidden constructor.
```

<a id="sym-1173696"></a>

## FWindowsApplication::ApplyLowLevelMouseFilter

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 465 · prototype

```
void FWindowsApplication::ApplyLowLevelMouseFilter()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171601)

<a id="sym-1173697"></a>

## FWindowsApplication::RemoveLowLevelMouseFilter

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 466 · prototype

```
void FWindowsApplication::RemoveLowLevelMouseFilter()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171602)

<a id="sym-1173698"></a>

## FWindowsApplication::HandleLowLevelMouseFilterHook

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 468 · prototype

```
LRESULT CALLBACK FWindowsApplication::HandleLowLevelMouseFilterHook(int nCode,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171650)

<a id="sym-1173699"></a>

## FWindowsApplication::RegisterClass

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 476 · prototype

```
bool FWindowsApplication::RegisterClass(const HINSTANCE HInstance,const HICON HIcon)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171606)

Комментарий исходника

```
Registers the Windows class for windows and assigns the application instance and icon
```

<a id="sym-1173700"></a>

## FWindowsApplication::IsKeyboardInputMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 479 · prototype

```
bool FWindowsApplication::IsKeyboardInputMessage(uint32 msg)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171646)

Комментарий исходника

```
@return  True if a windows message is related to user input from the keyboard
```

<a id="sym-1173701"></a>

## FWindowsApplication::IsMouseInputMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 482 · prototype

```
bool FWindowsApplication::IsMouseInputMessage(uint32 msg)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171647)

Комментарий исходника

```
@return  True if a windows message is related to user input from the mouse
```

<a id="sym-1173702"></a>

## FWindowsApplication::IsFakeMouseInputMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 485 · prototype

```
bool FWindowsApplication::IsFakeMouseInputMessage(uint32 msg)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171649)

Комментарий исходника

```
@return  True if a windows message is a fake mouse input message generated after a WM_TOUCH event
```

<a id="sym-1173703"></a>

## FWindowsApplication::IsInputMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 488 · prototype

```
bool FWindowsApplication::IsInputMessage(uint32 msg)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171648)

Комментарий исходника

```
@return  True if a windows message is related to user input (mouse, keyboard)
```

<a id="sym-1173704"></a>

## FWindowsApplication::DeferMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 491 · prototype

```
void FWindowsApplication::DeferMessage(TSharedPtr<FWindowsWindow> & NativeWindow,HWND InHWnd,uint32 InMessage,WPARAM InWParam,LPARAM InLParam,int32 MouseX=0,int32 MouseY=0,uint32 RawInputFlags=0)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171652)

Комментарий исходника

```
Defers a Windows message for later processing.
```

<a id="sym-1173705"></a>

## FWindowsApplication::CheckForShiftUpEvents

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 494 · prototype

```
void FWindowsApplication::CheckForShiftUpEvents(const int32 KeyCode)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171643)

Комментарий исходника

```
Checks a key code for release of the Shift key.
```

<a id="sym-1173706"></a>

## FWindowsApplication::ShutDownAfterError

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 497 · prototype

```
void FWindowsApplication::ShutDownAfterError()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171605)

Комментарий исходника

```
Shuts down the application (called after an unrecoverable error occurred).
```

<a id="sym-1173707"></a>

## FWindowsApplication::AllowAccessibilityShortcutKeys

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 500 · prototype

```
void FWindowsApplication::AllowAccessibilityShortcutKeys(const bool bAllowKeys)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171603)

Комментарий исходника

```
Enables or disables Windows accessibility features, such as sticky keys.
```

<a id="sym-1173708"></a>

## FWindowsApplication::QueryConnectedMice

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 503 · prototype

```
void FWindowsApplication::QueryConnectedMice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171672)

Комментарий исходника

```
Queries and caches the number of connected mouse devices.
```

<a id="sym-1173709"></a>

## FWindowsApplication::GetTouchIndexForID

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 506 · prototype

```
uint32 FWindowsApplication::GetTouchIndexForID(int32 TouchID)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171673)

Комментарий исходника

```
Gets the touch index for a given windows touch ID.
```

<a id="sym-1173710"></a>

## FWindowsApplication::GetFirstFreeTouchIndex

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 509 · prototype

```
uint32 FWindowsApplication::GetFirstFreeTouchIndex()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171674)

Комментарий исходника

```
Searches for a free touch index.
```

<a id="sym-1173711"></a>

## FWindowsApplication::UpdateAllModifierKeyStates

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 512 · prototype

```
void FWindowsApplication::UpdateAllModifierKeyStates()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171615)

Комментарий исходника

```
Helper function to update the cached states of all modifier keys
```

<a id="sym-1173712"></a>

## FWindowsApplication::GetWorkAreaFromOS

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 514 · prototype

```
FPlatformRect FWindowsApplication::GetWorkAreaFromOS(const FPlatformRect & CurrentWindow) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171625)

<a id="sym-1173713"></a>

## FWindowsApplication::RegisterHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 517 · prototype

```
void FWindowsApplication::RegisterHighPrecisionMouseMode()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171621)

Комментарий исходника

```
Registers for raw input
```

<a id="sym-1173714"></a>

## FWindowsApplication::UnregisterHighPrecisionMouseMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 520 · prototype

```
void FWindowsApplication::UnregisterHighPrecisionMouseMode()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171622)

Комментарий исходника

```
Unregisters for raw input
```

<a id="sym-1173715"></a>

## FWindowsApplication::OnInputDeviceModuleRegistered

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 522 · prototype

```
void FWindowsApplication::OnInputDeviceModuleRegistered(const FName & Type,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171651)

<a id="sym-1173716"></a>

## FWindowsApplication::TouchInfo::TouchInfo

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplication.h, строка 601 · function

```
FWindowsApplication::TouchInfo::TouchInfo()
```

AST · строки 601–604

```
602 Инициализирует — : HasMoved(false) , PreviousLocation(0.f, 0.f)
604 Пустое тело функции.
```

<a id="sym-1173717"></a>

## FWindowsApplicationErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/ApplicationCore/Public/Windows/WindowsApplicationErrorOutputDevice.h, строка 14 · prototype

```
void FWindowsApplicationErrorOutputDevice::HandleErrorRestoreUI()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171688)

<a id="sym-1173718"></a>

## FWindowsConfigRules::Init

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 23 · prototype

```
void FWindowsConfigRules::Init()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171697)

Комментарий исходника

```
Finds the best config rules file and loads it for parsing
```

<a id="sym-1173719"></a>

## FWindowsConfigRules::Parse

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 34 · prototype

```
void FWindowsConfigRules::Parse()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171698)

Комментарий исходника

```
Parse the loaded config rules file and updates the variable map.

A concrete use case for Reparsing is when some data in PredefinedVars is not available during the first parse and
we'd like to update the RulesMap with new data. E.g. RHI might not be initialized during first Parse but we'd still
like to apply other values before RHIInit. Then during RHIInit call Parse() again to get updated data.

Can be reparsed until EndOfEngineInit or Release()
```

<a id="sym-1173720"></a>

## FWindowsConfigRules::SetStandardPredefinedVars

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 37 · prototype

```
void FWindowsConfigRules::SetStandardPredefinedVars()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171699)

Комментарий исходника

```
Sets a number of standard predefined variables such as build version, CPU information, etc.
```

<a id="sym-1173721"></a>

## FWindowsConfigRules::SetRHIPredefinedVars

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 43 · prototype

```
void FWindowsConfigRules::SetRHIPredefinedVars(const FString & DynamicRHIModuleName,const FString & RequestedFeatureLevel)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171700)

Комментарий исходника

```
Sets a number of RHI-specific predefined variables such as adapter name, driver version, etc.
Requires the global GRHIAdapterName to be set by the time this is called.
```

<a id="sym-1173722"></a>

## FWindowsConfigRules::SetAdditionalPredefinedVars

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 45 · prototype

```
void FWindowsConfigRules::SetAdditionalPredefinedVars(TMap<FString,FString> && AdditionalPredefinedVars)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171701)

<a id="sym-1173723"></a>

## FWindowsConfigRules::Release

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 48 · prototype

```
void FWindowsConfigRules::Release()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171707)

Комментарий исходника

```
Frees resources used to parse config rules
```

<a id="sym-1173724"></a>

## FWindowsConfigRules::GetConfigRulesMap

Source/Runtime/ApplicationCore/Public/Windows/WindowsConfigRules.h, строка 50 · function

```
const TMap<FString,FString> & FWindowsConfigRules::GetConfigRulesMap()
```

Границы Ctags · строки 50–50

```
50 Возвращает ConfigRuleVariablesMap
```

<a id="sym-1173725"></a>

## FWindowsConsoleOutputDevice::FLogHighlight::operator ==

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 37 · function

```
bool FWindowsConsoleOutputDevice::FLogHighlight::operator ==(FName InCategory) const
```

Результат определяет оператор == для левого операнда Category и правого операнда InCategory.

AST · строки 37–40

```
39 Возвращает Category == InCategory
```

<a id="sym-1173726"></a>

## FWindowsConsoleOutputDevice::SaveToINI

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 63 · prototype

```
void FWindowsConsoleOutputDevice::SaveToINI()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171712)

Комментарий исходника

```
Saves the console window's position and size to the game .ini
```

<a id="sym-1173727"></a>

## FWindowsConsoleOutputDevice::FWindowsConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 70 · prototype

```
FWindowsConsoleOutputDevice::FWindowsConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171709)

Комментарий исходника

```
Constructor, setting console control handler.
```

<a id="sym-1173728"></a>

## FWindowsConsoleOutputDevice::~FWindowsConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 71 · prototype

```
FWindowsConsoleOutputDevice::~FWindowsConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171711)

<a id="sym-1173729"></a>

## FWindowsConsoleOutputDevice::Show

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 78 · prototype

```
void FWindowsConsoleOutputDevice::Show(bool ShowWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171713)

Комментарий исходника

```
Shows or hides the console window. 

@param ShowWindow	Whether to show (true) or hide (false) the console window.
```

<a id="sym-1173730"></a>

## FWindowsConsoleOutputDevice::IsShown

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 85 · prototype

```
bool FWindowsConsoleOutputDevice::IsShown()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171714)

Комментарий исходника

```
Returns whether console is currently shown or not

@return true if console is shown, false otherwise
```

<a id="sym-1173731"></a>

## FWindowsConsoleOutputDevice::IsAttached

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 87 · prototype

```
bool FWindowsConsoleOutputDevice::IsAttached()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171718)

<a id="sym-1173732"></a>

## FWindowsConsoleOutputDevice::CanBeUsedOnAnyThread

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 89 · prototype

```
bool FWindowsConsoleOutputDevice::CanBeUsedOnAnyThread() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171719)

<a id="sym-1173733"></a>

## FWindowsConsoleOutputDevice::CanBeUsedOnPanicThread

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 90 · prototype

```
bool FWindowsConsoleOutputDevice::CanBeUsedOnPanicThread() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171720)

<a id="sym-1173734"></a>

## FWindowsConsoleOutputDevice::Serialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 98 · prototype

```
void FWindowsConsoleOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171715)

Комментарий исходника

```
Displays text on the console and scrolls if necessary.

@param Data	Text to display
@param Event	Event type, used for filtering/ suppression
```

<a id="sym-1173735"></a>

## FWindowsConsoleOutputDevice::Serialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 99 · prototype

```
void FWindowsConsoleOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171716)

<a id="sym-1173736"></a>

## FWindowsConsoleOutputDevice::SetColor

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice.h, строка 101 · prototype

```
void FWindowsConsoleOutputDevice::SetColor(const TCHAR * Color)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171717)

<a id="sym-1173737"></a>

## FWindowsConsoleOutputDevice2::FLogHighlight::operator ==

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 39 · function

```
bool FWindowsConsoleOutputDevice2::FLogHighlight::operator ==(FName InCategory) const
```

Результат определяет оператор == для левого операнда Category и правого операнда InCategory.

AST · строки 39–42

```
41 Возвращает Category == InCategory
```

<a id="sym-1173738"></a>

## FWindowsConsoleOutputDevice2::SaveToINI

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 65 · prototype

```
void FWindowsConsoleOutputDevice2::SaveToINI()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171802)

Комментарий исходника

```
Saves the console window's position and size to the game .ini
```

<a id="sym-1173739"></a>

## FWindowsConsoleOutputDevice2::GetConfigFilename

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 67 · prototype

```
const FString & FWindowsConsoleOutputDevice2::GetConfigFilename()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171803)

<a id="sym-1173740"></a>

## FWindowsConsoleOutputDevice2::FWindowsConsoleOutputDevice2

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 74 · prototype

```
FWindowsConsoleOutputDevice2::FWindowsConsoleOutputDevice2()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171799)

Комментарий исходника

```
Constructor, setting console control handler.
```

<a id="sym-1173741"></a>

## FWindowsConsoleOutputDevice2::~FWindowsConsoleOutputDevice2

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 75 · prototype

```
FWindowsConsoleOutputDevice2::~FWindowsConsoleOutputDevice2()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171801)

<a id="sym-1173742"></a>

## FWindowsConsoleOutputDevice2::Show

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 82 · prototype

```
void FWindowsConsoleOutputDevice2::Show(bool ShowWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171804)

Комментарий исходника

```
Shows or hides the console window. 

@param ShowWindow	Whether to show (true) or hide (false) the console window.
```

<a id="sym-1173743"></a>

## FWindowsConsoleOutputDevice2::IsShown

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 89 · prototype

```
bool FWindowsConsoleOutputDevice2::IsShown()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171805)

Комментарий исходника

```
Returns whether console is currently shown or not

@return true if console is shown, false otherwise
```

<a id="sym-1173744"></a>

## FWindowsConsoleOutputDevice2::IsAttached

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 91 · prototype

```
bool FWindowsConsoleOutputDevice2::IsAttached()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171809)

<a id="sym-1173745"></a>

## FWindowsConsoleOutputDevice2::CanBeUsedOnAnyThread

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 93 · prototype

```
bool FWindowsConsoleOutputDevice2::CanBeUsedOnAnyThread() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171810)

<a id="sym-1173746"></a>

## FWindowsConsoleOutputDevice2::Serialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 101 · prototype

```
void FWindowsConsoleOutputDevice2::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171806)

Комментарий исходника

```
Displays text on the console and scrolls if necessary.

@param Data	Text to display
@param Event	Event type, used for filtering/ suppression
```

<a id="sym-1173747"></a>

## FWindowsConsoleOutputDevice2::Serialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 102 · prototype

```
void FWindowsConsoleOutputDevice2::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171807)

<a id="sym-1173748"></a>

## FWindowsConsoleOutputDevice2::SetColor

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 104 · prototype

```
void FWindowsConsoleOutputDevice2::SetColor(const TCHAR * Color)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171808)

<a id="sym-1173749"></a>

## FWindowsConsoleOutputDevice2::GetPreviousCommand

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 106 · prototype

```
bool FWindowsConsoleOutputDevice2::GetPreviousCommand(FString & OutCommand)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171811)

<a id="sym-1173750"></a>

## FWindowsConsoleOutputDevice2::GetNextCommand

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 107 · prototype

```
bool FWindowsConsoleOutputDevice2::GetNextCommand(FString & OutCommand)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171812)

<a id="sym-1173751"></a>

## FWindowsConsoleOutputDevice2::GetLastCommand

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 108 · prototype

```
bool FWindowsConsoleOutputDevice2::GetLastCommand(FString & OutCommand)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171814)

<a id="sym-1173752"></a>

## FWindowsConsoleOutputDevice2::AddCommand

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 109 · prototype

```
void FWindowsConsoleOutputDevice2::AddCommand(const FString & InCommand)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171813)

<a id="sym-1173753"></a>

## FWindowsConsoleOutputDevice2::FWindowsConsoleOutputDevice2

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 111 · prototype

```
FWindowsConsoleOutputDevice2::FWindowsConsoleOutputDevice2(const FWindowsConsoleOutputDevice2 &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1173754"></a>

## FWindowsConsoleOutputDevice2::operator =

Source/Runtime/ApplicationCore/Public/Windows/WindowsConsoleOutputDevice2.h, строка 112 · prototype

```
FWindowsConsoleOutputDevice2 & FWindowsConsoleOutputDevice2::operator =(const FWindowsConsoleOutputDevice2 &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1173755"></a>

## FWindowsCursor::FWindowsCursor

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 14 · prototype

```
FWindowsCursor::FWindowsCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171815)

<a id="sym-1173756"></a>

## FWindowsCursor::~FWindowsCursor

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 16 · prototype

```
FWindowsCursor::~FWindowsCursor()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171816)

<a id="sym-1173757"></a>

## FWindowsCursor::CreateCursorFromFile

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 18 · prototype

```
void * FWindowsCursor::CreateCursorFromFile(const FString & InPathToCursorWithoutExtension,FVector2D HotSpot)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171817)

<a id="sym-1173758"></a>

## FWindowsCursor::IsCreateCursorFromRGBABufferSupported

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 20 · function

```
bool FWindowsCursor::IsCreateCursorFromRGBABufferSupported() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1173759"></a>

## FWindowsCursor::CreateCursorFromRGBABuffer

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 25 · prototype

```
void * FWindowsCursor::CreateCursorFromRGBABuffer(const FColor * Pixels,int32 Width,int32 Height,FVector2D InHotSpot)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171818)

<a id="sym-1173760"></a>

## FWindowsCursor::GetPosition

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 27 · prototype

```
FVector2D FWindowsCursor::GetPosition() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171819)

<a id="sym-1173761"></a>

## FWindowsCursor::SetPosition

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 29 · prototype

```
void FWindowsCursor::SetPosition(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171820)

<a id="sym-1173762"></a>

## FWindowsCursor::SetType

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 31 · prototype

```
void FWindowsCursor::SetType(const EMouseCursor::Type InNewCursor)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171821)

<a id="sym-1173763"></a>

## FWindowsCursor::GetType

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 33 · function

```
EMouseCursor::Type FWindowsCursor::GetType() const
```

AST · строки 33–36

```
35 Возвращает CurrentType
```

<a id="sym-1173764"></a>

## FWindowsCursor::GetSize

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 38 · prototype

```
void FWindowsCursor::GetSize(int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171822)

<a id="sym-1173765"></a>

## FWindowsCursor::Show

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 40 · prototype

```
void FWindowsCursor::Show(bool bShow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171823)

<a id="sym-1173766"></a>

## FWindowsCursor::Tick

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 42 · prototype

```
void FWindowsCursor::Tick()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171827)

<a id="sym-1173767"></a>

## FWindowsCursor::Lock

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 43 · prototype

```
void FWindowsCursor::Lock(const RECT * const Bounds)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171828)

<a id="sym-1173768"></a>

## FWindowsCursor::SetTypeShape

Source/Runtime/ApplicationCore/Public/Windows/WindowsCursor.h, строка 45 · prototype

```
void FWindowsCursor::SetTypeShape(EMouseCursor::Type InCursorType,void * CursorHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171829)

<a id="sym-1173769"></a>

## FWindowsFeedbackContext::YesNof

Source/Runtime/ApplicationCore/Public/Windows/WindowsFeedbackContext.h, строка 21 · prototype

```
bool FWindowsFeedbackContext::YesNof(const FText & Question)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171830)

<a id="sym-1173770"></a>

## FWindowsFeedbackContext::GetContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsFeedbackContext.h, строка 23 · function

```
FContextSupplier * FWindowsFeedbackContext::GetContext() const
```

AST · строки 23–23

```
23 Возвращает Context
```

<a id="sym-1173771"></a>

## FWindowsFeedbackContext::SetContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsFeedbackContext.h, строка 24 · function

```
void FWindowsFeedbackContext::SetContext(FContextSupplier * InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в Context значение InContext
```

<a id="sym-1173772"></a>

## FWindowsPlatformApplicationMisc::PreInit

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 9 · prototype

```
void FWindowsPlatformApplicationMisc::PreInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173773"></a>

## FWindowsPlatformApplicationMisc::LoadStartupModules

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 10 · prototype

```
void FWindowsPlatformApplicationMisc::LoadStartupModules()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171833)

<a id="sym-1173774"></a>

## FWindowsPlatformApplicationMisc::CreateConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 11 · prototype

```
class:FOutputDeviceConsole * FWindowsPlatformApplicationMisc::CreateConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171834)

<a id="sym-1173775"></a>

## FWindowsPlatformApplicationMisc::GetErrorOutputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 12 · prototype

```
class:FOutputDeviceError * FWindowsPlatformApplicationMisc::GetErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171835)

<a id="sym-1173776"></a>

## FWindowsPlatformApplicationMisc::GetFeedbackContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 13 · prototype

```
class:FFeedbackContext * FWindowsPlatformApplicationMisc::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171836)

<a id="sym-1173777"></a>

## FWindowsPlatformApplicationMisc::CreateApplication

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 14 · prototype

```
class:GenericApplication * FWindowsPlatformApplicationMisc::CreateApplication()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171837)

<a id="sym-1173778"></a>

## FWindowsPlatformApplicationMisc::RequestMinimize

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 15 · prototype

```
void FWindowsPlatformApplicationMisc::RequestMinimize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171838)

<a id="sym-1173779"></a>

## FWindowsPlatformApplicationMisc::IsThisApplicationForeground

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 16 · prototype

```
bool FWindowsPlatformApplicationMisc::IsThisApplicationForeground()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171839)

<a id="sym-1173780"></a>

## FWindowsPlatformApplicationMisc::GetAppIcon

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 17 · prototype

```
int32 FWindowsPlatformApplicationMisc::GetAppIcon()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171840)

<a id="sym-1173781"></a>

## FWindowsPlatformApplicationMisc::PumpMessages

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 18 · prototype

```
void FWindowsPlatformApplicationMisc::PumpMessages(bool bFromMainLoop)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171842)

<a id="sym-1173782"></a>

## FWindowsPlatformApplicationMisc::PreventScreenSaver

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 19 · prototype

```
void FWindowsPlatformApplicationMisc::PreventScreenSaver()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171843)

<a id="sym-1173783"></a>

## FWindowsPlatformApplicationMisc::GetScreenPixelColor

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 20 · prototype

```
struct:FLinearColor FWindowsPlatformApplicationMisc::GetScreenPixelColor(const FVector2D & InScreenPos,float InGamma=1.0f)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171844)

<a id="sym-1173784"></a>

## FWindowsPlatformApplicationMisc::SetHighDPIMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 21 · prototype

```
void FWindowsPlatformApplicationMisc::SetHighDPIMode()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171845)

<a id="sym-1173785"></a>

## FWindowsPlatformApplicationMisc::GetWindowTitleMatchingText

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 22 · prototype

```
bool FWindowsPlatformApplicationMisc::GetWindowTitleMatchingText(const TCHAR * TitleStartsWith,FString & OutTitle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171846)

<a id="sym-1173786"></a>

## FWindowsPlatformApplicationMisc::GetDPIScaleFactorAtPoint

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 23 · prototype

```
float FWindowsPlatformApplicationMisc::GetDPIScaleFactorAtPoint(float X,float Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171850)

<a id="sym-1173787"></a>

## FWindowsPlatformApplicationMisc::ClipboardCopy

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 24 · prototype

```
void FWindowsPlatformApplicationMisc::ClipboardCopy(const TCHAR * Str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1291](symbols-1172.md#sym-1171769) · [строка 1497](symbols-1172.md#sym-1171772) · [строка 2433](symbols-1172.md#sym-1171794)

<a id="sym-1173788"></a>

## FWindowsPlatformApplicationMisc::ClipboardPaste

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 25 · prototype

```
void FWindowsPlatformApplicationMisc::ClipboardPaste(class FString & Dest)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171852)

<a id="sym-1173789"></a>

## FWindowsPlatformApplicationMisc::GetMonitorDPI

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 29 · prototype

```
int32 FWindowsPlatformApplicationMisc::GetMonitorDPI(const FMonitorInfo & MonitorInfo)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171847)

Комментарий исходника

```
Function should retrieve the DPI value for the provided monitor information structure
```

<a id="sym-1173790"></a>

## FWindowsPlatformApplicationMisc::GetMonitorDPI

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 30 · prototype

```
int32 FWindowsPlatformApplicationMisc::GetMonitorDPI(void * NativeHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171848)

<a id="sym-1173791"></a>

## FWindowsPlatformApplicationMisc::GetBestGPUInfo

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformApplicationMisc.h, строка 39 · prototype

```
FGPUInfo FWindowsPlatformApplicationMisc::GetBestGPUInfo()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171849)

<a id="sym-1173792"></a>

## FWindowsPlatformSplash::Show

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 15 · prototype

```
void FWindowsPlatformSplash::Show()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171857)

Комментарий исходника

```
Show the splash screen.
```

<a id="sym-1173793"></a>

## FWindowsPlatformSplash::Hide

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 18 · prototype

```
void FWindowsPlatformSplash::Hide()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171858)

Комментарий исходника

```
Hide the splash screen.
```

<a id="sym-1173794"></a>

## FWindowsPlatformSplash::SetProgress

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 25 · prototype

```
void FWindowsPlatformSplash::SetProgress(int ProgressPercent)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171862)

Комментарий исходника

```
Sets the progress displayed on the application icon (for startup/loading progress).

@param ProgressPercent Progress value in percent.
```

<a id="sym-1173795"></a>

## FWindowsPlatformSplash::SetSplashText

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 34 · prototype

```
void FWindowsPlatformSplash::SetSplashText(const SplashTextType::Type InType,const FText & InText)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171863)

<a id="sym-1173796"></a>

## FWindowsPlatformSplash::SetSplashImage

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 37 · prototype

```
void FWindowsPlatformSplash::SetSplashImage(const SplashImageType::Type InType,const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171864)

Комментарий исходника

```
Sets the image to be assigned to the specific slot
```

<a id="sym-1173797"></a>

## FWindowsPlatformSplash::RegisterUserSplashText

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 40 · prototype

```
void FWindowsPlatformSplash::RegisterUserSplashText(const SplashTextType::Type InType,const FPlatformRect & InRect,ESplashTextSizeType InSize,ESplashTextBrightnessType InBrightness,ESplashTextFlags InFlags=ESplashTextFlags::None)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171860)

Комментарий исходника

```
Registers a new licensee text. Only User types are allowed, and only before the splash screen is initialized!
```

<a id="sym-1173798"></a>

## FWindowsPlatformSplash::RegisterUserSplashImage

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 43 · prototype

```
void FWindowsPlatformSplash::RegisterUserSplashImage(const SplashImageType::Type InType,const FIntPoint & InPos,const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171861)

Комментарий исходника

```
Registers a new licensee image. Only User types are allowed, and only before the splash screen is initialized!
```

<a id="sym-1173799"></a>

## FWindowsPlatformSplash::IsShown

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSplash.h, строка 48 · prototype

```
bool FWindowsPlatformSplash::IsShown()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171859)

Комментарий исходника

```
Return whether the splash screen is being shown or not
```

<a id="sym-1173800"></a>

## FWindowsPlatformSurvey::GetSurveyResults

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSurvey.h, строка 16 · prototype

```
bool FWindowsPlatformSurvey::GetSurveyResults(FHardwareSurveyResults & OutResults,bool bWait=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171868)

Комментарий исходника

```
Start, or check on, the hardware survey
```

<a id="sym-1173801"></a>

## FWindowsPlatformSurvey::GetSubComponentIndex

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSurvey.h, строка 23 · prototype

```
bool FWindowsPlatformSurvey::GetSubComponentIndex(struct IProvideWinSATResultsInfo * WinSATResults,FHardwareSurveyResults & OutSurveyResults,int32 SubComponent,float & OutSubComponentIndex)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171869)

Комментарий исходника

```
Helper used by SurveyHardware to get the Windows Experience Index score for individual sub-components
@return True if successful
```

<a id="sym-1173802"></a>

## FWindowsPlatformSurvey::GetLineFollowing

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSurvey.h, строка 29 · prototype

```
bool FWindowsPlatformSurvey::GetLineFollowing(const FString & Token,const TArray<FString> & Lines,FString & OutString,int32 NthHit=0)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171871)

Комментарий исходника

```
Find the line that contains Token and return the contents of the line after the token
@return True if the line is found and the function has written the following string to OutString
```

<a id="sym-1173803"></a>

## FWindowsPlatformSurvey::GetNamedSection

Source/Runtime/ApplicationCore/Public/Windows/WindowsPlatformSurvey.h, строка 34 · prototype

```
bool FWindowsPlatformSurvey::GetNamedSection(FString SectionName,const TArray<FString> & InLines,TArray<FString> & OutSectionLines)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171873)

Комментарий исходника

```
Look for a section of a file beginning with SectionName
```

<a id="sym-1173804"></a>

## FPlaceholder_WindowsRemoteConsoleOutputDevice::FPlaceholder_WindowsRemoteConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsRemoteConsoleOutputDevice.h, строка 29 · prototype

```
FPlaceholder_WindowsRemoteConsoleOutputDevice::FPlaceholder_WindowsRemoteConsoleOutputDevice(const FString & RemoteConsoleHost)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171881)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1173805"></a>

## FPlaceholder_WindowsRemoteConsoleOutputDevice::~FPlaceholder_WindowsRemoteConsoleOutputDevice

Source/Runtime/ApplicationCore/Public/Windows/WindowsRemoteConsoleOutputDevice.h, строка 32 · prototype

```
FPlaceholder_WindowsRemoteConsoleOutputDevice::~FPlaceholder_WindowsRemoteConsoleOutputDevice()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171882)

Комментарий исходника

```
Destructor.
```

<a id="sym-1173806"></a>

## FPlaceholder_WindowsRemoteConsoleOutputDevice::Serialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsRemoteConsoleOutputDevice.h, строка 35 · prototype

```
void FPlaceholder_WindowsRemoteConsoleOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171883)

Комментарий исходника

```
Sends the string to the remote logging host
```

<a id="sym-1173807"></a>

## FPlaceholder_WindowsRemoteConsoleOutputDevice::Show

Source/Runtime/ApplicationCore/Public/Windows/WindowsRemoteConsoleOutputDevice.h, строка 38 · function

```
void FPlaceholder_WindowsRemoteConsoleOutputDevice::Show(bool ShowWindow)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1173808"></a>

## FPlaceholder_WindowsRemoteConsoleOutputDevice::IsShown

Source/Runtime/ApplicationCore/Public/Windows/WindowsRemoteConsoleOutputDevice.h, строка 39 · function

```
bool FPlaceholder_WindowsRemoteConsoleOutputDevice::IsShown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1173809"></a>

## FTSFActivationProxy::FTSFActivationProxy

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 25 · function

```
FTSFActivationProxy::FTSFActivationProxy(FWindowsTextInputMethodSystem * InOwner)
```

AST · строки 25–30

```
26 Инициализирует — : TSFProfileCookie(TF_INVALID_COOKIE) , TSFLanguageCookie(TF_INVALID_COOKIE) , Owner(InOwner) , ReferenceCount(1)
30 Пустое тело функции.
```

<a id="sym-1173810"></a>

## FTSFActivationProxy::~FTSFActivationProxy

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 32 · prototype

```
FTSFActivationProxy::~FTSFActivationProxy()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1173811"></a>

## FTSFActivationProxy::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 35 · prototype

```
STDMETHODIMP FTSFActivationProxy::QueryInterface(REFIID riid,void ** ppvObj)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171899)

Комментарий исходника

```
IUnknown Interface Begin
```

<a id="sym-1173812"></a>

## FTSFActivationProxy::AddRef

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 36 · prototype

```
ULONG FTSFActivationProxy::AddRef()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 208](symbols-1172.md#sym-1171899)

<a id="sym-1173813"></a>

## FTSFActivationProxy::Release

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 37 · prototype

```
ULONG FTSFActivationProxy::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173814"></a>

## FTSFActivationProxy::OnActivated

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 41 · prototype

```
STDMETHODIMP FTSFActivationProxy::OnActivated(DWORD dwProfileType,LANGID langid,__RPC__in REFCLSID clsid,__RPC__in REFGUID catid,__RPC__in REFGUID guidProfile,HKL hkl,DWORD dwFlags)
```

Комментарий исходника

```
ITfInputProcessorProfileActivationSink Interface Begin
```

<a id="sym-1173815"></a>

## FTSFActivationProxy::OnActivated

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 45 · prototype

```
STDMETHODIMP FTSFActivationProxy::OnActivated(REFCLSID clsid,REFGUID guidProfile,BOOL fActivated)
```

Комментарий исходника

```
ITfActiveLanguageProfileNotifySink Interface Begin
```

<a id="sym-1173816"></a>

## FWindowsTextInputMethodSystem::~FWindowsTextInputMethodSystem

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 69 · prototype

```
FWindowsTextInputMethodSystem::~FWindowsTextInputMethodSystem()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1173817"></a>

## FWindowsTextInputMethodSystem::Initialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 71 · prototype

```
bool FWindowsTextInputMethodSystem::Initialize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171904)

<a id="sym-1173818"></a>

## FWindowsTextInputMethodSystem::Terminate

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 72 · prototype

```
void FWindowsTextInputMethodSystem::Terminate()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171914)

<a id="sym-1173819"></a>

## FWindowsTextInputMethodSystem::ProcessMessage

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 74 · prototype

```
int32 FWindowsTextInputMethodSystem::ProcessMessage(HWND hwnd,uint32 msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171923)

<a id="sym-1173820"></a>

## FWindowsTextInputMethodSystem::ApplyDefaults

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 80 · prototype

```
void FWindowsTextInputMethodSystem::ApplyDefaults(const TSharedRef<FGenericWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171916)

<a id="sym-1173821"></a>

## FWindowsTextInputMethodSystem::RegisterContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 81 · prototype

```
TSharedPtr<ITextInputMethodChangeNotifier> FWindowsTextInputMethodSystem::RegisterContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171917)

<a id="sym-1173822"></a>

## FWindowsTextInputMethodSystem::UnregisterContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 82 · prototype

```
void FWindowsTextInputMethodSystem::UnregisterContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171918)

<a id="sym-1173823"></a>

## FWindowsTextInputMethodSystem::ActivateContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 83 · prototype

```
void FWindowsTextInputMethodSystem::ActivateContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171919)

<a id="sym-1173824"></a>

## FWindowsTextInputMethodSystem::DeactivateContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 84 · prototype

```
void FWindowsTextInputMethodSystem::DeactivateContext(const TSharedRef<ITextInputMethodContext> & Context)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171920)

<a id="sym-1173825"></a>

## FWindowsTextInputMethodSystem::IsActiveContext

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 85 · prototype

```
bool FWindowsTextInputMethodSystem::IsActiveContext(const TSharedRef<ITextInputMethodContext> & Context) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171921)

<a id="sym-1173826"></a>

## FWindowsTextInputMethodSystem::LogActiveInputMethod

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 89 · prototype

```
void FWindowsTextInputMethodSystem::LogActiveInputMethod()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171905)

<a id="sym-1173827"></a>

## FWindowsTextInputMethodSystem::InitializeIMM

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 93 · prototype

```
bool FWindowsTextInputMethodSystem::InitializeIMM()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171906)

<a id="sym-1173828"></a>

## FWindowsTextInputMethodSystem::UpdateIMMProperty

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 94 · prototype

```
void FWindowsTextInputMethodSystem::UpdateIMMProperty(HKL KeyboardLatoutHandle)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171907)

<a id="sym-1173829"></a>

## FWindowsTextInputMethodSystem::ShouldDrawIMMCompositionString

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 95 · prototype

```
bool FWindowsTextInputMethodSystem::ShouldDrawIMMCompositionString() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171908)

<a id="sym-1173830"></a>

## FWindowsTextInputMethodSystem::UpdateIMMWindowPositions

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 96 · prototype

```
void FWindowsTextInputMethodSystem::UpdateIMMWindowPositions(HIMC IMMContext)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171909)

<a id="sym-1173831"></a>

## FWindowsTextInputMethodSystem::BeginIMMComposition

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 97 · prototype

```
void FWindowsTextInputMethodSystem::BeginIMMComposition()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171910)

<a id="sym-1173832"></a>

## FWindowsTextInputMethodSystem::EndIMMComposition

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 98 · prototype

```
void FWindowsTextInputMethodSystem::EndIMMComposition()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171911)

<a id="sym-1173833"></a>

## FWindowsTextInputMethodSystem::CancelIMMComposition

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 99 · prototype

```
void FWindowsTextInputMethodSystem::CancelIMMComposition()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171912)

<a id="sym-1173834"></a>

## FWindowsTextInputMethodSystem::InitializeTSF

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 103 · prototype

```
bool FWindowsTextInputMethodSystem::InitializeTSF()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171913)

<a id="sym-1173835"></a>

## FWindowsTextInputMethodSystem::OnIMEActivationStateChanged

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 104 · prototype

```
void FWindowsTextInputMethodSystem::OnIMEActivationStateChanged(const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171922)

<a id="sym-1173836"></a>

## FWindowsTextInputMethodSystem::ClearStaleWindowHandles

Source/Runtime/ApplicationCore/Public/Windows/WindowsTextInputMethodSystem.h, строка 105 · prototype

```
void FWindowsTextInputMethodSystem::ClearStaleWindowHandles()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171915)

<a id="sym-1173837"></a>

## FWindowsWindow::~FWindowsWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 35 · prototype

```
FWindowsWindow::~FWindowsWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171924)

Комментарий исходника

```
Destructor.
```

<a id="sym-1173838"></a>

## FWindowsWindow::Make

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 38 · prototype

```
TSharedRef<FWindowsWindow> FWindowsWindow::Make()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171925)

Комментарий исходника

```
Create a new FWin32Window.
```

<a id="sym-1173839"></a>

## FWindowsWindow::GetHWnd

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 45 · prototype

```
HWND FWindowsWindow::GetHWnd() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171928)

Комментарий исходника

```
Gets the Window's handle.

@return The window's HWND handle.
```

<a id="sym-1173840"></a>

## FWindowsWindow::Initialize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 47 · prototype

```
void FWindowsWindow::Initialize(class FWindowsApplication * const Application,const TSharedRef<FGenericWindowDefinition> & InDefinition,HINSTANCE InHInstance,const TSharedPtr<FWindowsWindow> & InParent,const bool bShowImmediately)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171926)

<a id="sym-1173841"></a>

## FWindowsWindow::IsRegularWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 54 · prototype

```
bool FWindowsWindow::IsRegularWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171969)

Комментарий исходника

```
Sets the window text (usually the title but can also be text content for things like controls).

@param Text The window's title or content text
```

<a id="sym-1173842"></a>

## FWindowsWindow::AdjustWindowRegion

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 62 · prototype

```
void FWindowsWindow::AdjustWindowRegion(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171932)

Комментарий исходника

```
Sets the window region to specified dimensions.

@param Width The width of the window region (in pixels).
@param Height The height of the window region (in pixels).
```

<a id="sym-1173843"></a>

## FWindowsWindow::AdjustCachedSize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 65 · prototype

```
void FWindowsWindow::AdjustCachedSize(FVector2D & Size) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171951)

Комментарий исходника

```
@return	Gives the native window a chance to adjust our stored window size before we cache it off.
```

<a id="sym-1173844"></a>

## FWindowsWindow::GetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 67 · function

```
float FWindowsWindow::GetDPIScaleFactor() const
```

AST · строки 67–70

```
69 Возвращает DPIScaleFactor
```

<a id="sym-1173845"></a>

## FWindowsWindow::SetDPIScaleFactor

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 72 · function

```
void FWindowsWindow::SetDPIScaleFactor(float Value)
```

Выполняет присваивание DPIScaleFactor из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в DPIScaleFactor значение Value
```

<a id="sym-1173846"></a>

## FWindowsWindow::IsManualManageDPIChanges

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 78 · prototype

```
bool FWindowsWindow::IsManualManageDPIChanges() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171949)

Комментарий исходника

```
determines whether or not this window does its own DPI management
```

<a id="sym-1173847"></a>

## FWindowsWindow::SetManualManageDPIChanges

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 81 · prototype

```
void FWindowsWindow::SetManualManageDPIChanges(const bool bManualDPIChanges)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171950)

Комментарий исходника

```
call with a true argument if this window need to do its custom size management in response to DPI variations
```

<a id="sym-1173848"></a>

## FWindowsWindow::IsInModalSizeLoop

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 83 · function

```
bool FWindowsWindow::IsInModalSizeLoop() const
```

AST · строки 83–83

```
83 Возвращает bInModalSizeLoop
```

<a id="sym-1173849"></a>

## FWindowsWindow::EnterModalSizeLoop

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 84 · function

```
void FWindowsWindow::EnterModalSizeLoop()
```

Выполняет присваивание bInModalSizeLoop из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в bInModalSizeLoop значение true
```

<a id="sym-1173850"></a>

## FWindowsWindow::ExitModalSizeLoop

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 85 · function

```
void FWindowsWindow::ExitModalSizeLoop()
```

Выполняет присваивание bInModalSizeLoop из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в bInModalSizeLoop значение false
```

<a id="sym-1173851"></a>

## FWindowsWindow::OnParentWindowMinimized

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 88 · prototype

```
void FWindowsWindow::OnParentWindowMinimized()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171952)

Комментарий исходника

```
Called when our parent window is minimized (which will in turn cause us to become minimized).
```

<a id="sym-1173852"></a>

## FWindowsWindow::OnParentWindowRestored

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 91 · prototype

```
void FWindowsWindow::OnParentWindowRestored()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171953)

Комментарий исходника

```
Called when our parent window is restored (which will in turn cause us to become restored).
```

<a id="sym-1173853"></a>

## FWindowsWindow::OnTransparencySupportChanged

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 94 · prototype

```
void FWindowsWindow::OnTransparencySupportChanged(EWindowTransparency NewTransparency)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171929)

Комментарий исходника

```
Called by the owning application when the level of transparency support has changed
```

<a id="sym-1173854"></a>

## FWindowsWindow::GetAspectRatio

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 96 · function

```
float FWindowsWindow::GetAspectRatio() const
```

AST · строки 96–96

```
96 Возвращает AspectRatio
```

<a id="sym-1173855"></a>

## FWindowsWindow::IsEnabled

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 99 · prototype

```
bool FWindowsWindow::IsEnabled()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171957)

Комментарий исходника

```
@return True if the window is enabled
```

<a id="sym-1173856"></a>

## FWindowsWindow::GetWindowPixels

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 103 · prototype

```
TArray<FColor> FWindowsWindow::GetWindowPixels(uint32 & OutWidth,uint32 & OutHeight)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171958)

Комментарий исходника

```
Attempts to retrieve the window's pixels using PrintWindow (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-printwindow).
Only the client area's pixels are retrieved, which excludes the title bar, border, etc.
```

<a id="sym-1173857"></a>

## FWindowsWindow::ReshapeWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 109 · prototype

```
void FWindowsWindow::ReshapeWindow(int32 X,int32 Y,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171933)

<a id="sym-1173858"></a>

## FWindowsWindow::GetFullScreenInfo

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 110 · prototype

```
bool FWindowsWindow::GetFullScreenInfo(int32 & X,int32 & Y,int32 & Width,int32 & Height) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171934)

<a id="sym-1173859"></a>

## FWindowsWindow::MoveWindowTo

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 111 · prototype

```
void FWindowsWindow::MoveWindowTo(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171935)

<a id="sym-1173860"></a>

## FWindowsWindow::BringToFront

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 112 · prototype

```
void FWindowsWindow::BringToFront(bool bForce=false)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171936)

<a id="sym-1173861"></a>

## FWindowsWindow::HACK_ForceToFront

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 113 · prototype

```
void FWindowsWindow::HACK_ForceToFront()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171937)

<a id="sym-1173862"></a>

## FWindowsWindow::Destroy

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 114 · prototype

```
void FWindowsWindow::Destroy()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171938)

<a id="sym-1173863"></a>

## FWindowsWindow::Minimize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 115 · prototype

```
void FWindowsWindow::Minimize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171939)

<a id="sym-1173864"></a>

## FWindowsWindow::Maximize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 116 · prototype

```
void FWindowsWindow::Maximize()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171940)

<a id="sym-1173865"></a>

## FWindowsWindow::Restore

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 117 · prototype

```
void FWindowsWindow::Restore()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171941)

<a id="sym-1173866"></a>

## FWindowsWindow::Show

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 118 · prototype

```
void FWindowsWindow::Show()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171942)

<a id="sym-1173867"></a>

## FWindowsWindow::Hide

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 119 · prototype

```
void FWindowsWindow::Hide()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171943)

<a id="sym-1173868"></a>

## FWindowsWindow::SetWindowMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 120 · prototype

```
void FWindowsWindow::SetWindowMode(EWindowMode::Type NewWindowMode)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171944)

<a id="sym-1173869"></a>

## FWindowsWindow::GetWindowMode

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 121 · function

```
EWindowMode::Type FWindowsWindow::GetWindowMode() const
```

AST · строки 121–121

```
121 Возвращает WindowMode
```

<a id="sym-1173870"></a>

## FWindowsWindow::IsMaximized

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 122 · prototype

```
bool FWindowsWindow::IsMaximized() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171945)

<a id="sym-1173871"></a>

## FWindowsWindow::IsMinimized

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 123 · prototype

```
bool FWindowsWindow::IsMinimized() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171946)

<a id="sym-1173872"></a>

## FWindowsWindow::IsVisible

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 124 · prototype

```
bool FWindowsWindow::IsVisible() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171947)

<a id="sym-1173873"></a>

## FWindowsWindow::GetRestoredDimensions

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 125 · prototype

```
bool FWindowsWindow::GetRestoredDimensions(int32 & X,int32 & Y,int32 & Width,int32 & Height)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171948)

<a id="sym-1173874"></a>

## FWindowsWindow::SetWindowFocus

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 126 · prototype

```
void FWindowsWindow::SetWindowFocus()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171954)

<a id="sym-1173875"></a>

## FWindowsWindow::SetOpacity

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 127 · prototype

```
void FWindowsWindow::SetOpacity(const float InOpacity)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171955)

<a id="sym-1173876"></a>

## FWindowsWindow::Enable

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 128 · prototype

```
void FWindowsWindow::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171956)

<a id="sym-1173877"></a>

## FWindowsWindow::IsPointInWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 129 · prototype

```
bool FWindowsWindow::IsPointInWindow(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171960)

<a id="sym-1173878"></a>

## FWindowsWindow::GetWindowBorderSize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 130 · prototype

```
int32 FWindowsWindow::GetWindowBorderSize() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171961)

<a id="sym-1173879"></a>

## FWindowsWindow::GetWindowTitleBarSize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 131 · prototype

```
int32 FWindowsWindow::GetWindowTitleBarSize() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171963)

<a id="sym-1173880"></a>

## FWindowsWindow::GetOSWindowHandle

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 132 · function

```
void * FWindowsWindow::GetOSWindowHandle() const
```

AST · строки 132–132

```
132 Возвращает HWnd
```

<a id="sym-1173881"></a>

## FWindowsWindow::IsForegroundWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 133 · prototype

```
bool FWindowsWindow::IsForegroundWindow() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171964)

<a id="sym-1173882"></a>

## FWindowsWindow::SupportsDynamicCursorLock

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 134 · prototype

```
bool FWindowsWindow::SupportsDynamicCursorLock() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171965)

<a id="sym-1173883"></a>

## FWindowsWindow::IsFullscreenSupported

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 135 · prototype

```
bool FWindowsWindow::IsFullscreenSupported() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171966)

<a id="sym-1173884"></a>

## FWindowsWindow::SetText

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 136 · prototype

```
void FWindowsWindow::SetText(const TCHAR * const Text)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171967)

<a id="sym-1173885"></a>

## FWindowsWindow::DrawAttention

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 137 · prototype

```
void FWindowsWindow::DrawAttention(const FWindowDrawAttentionParameters & Parameters)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171968)

<a id="sym-1173886"></a>

## FWindowsWindow::QueryInterface

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 143 · prototype

```
HRESULT STDCALL FWindowsWindow::QueryInterface(REFIID iid,void ** ppvObject)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171970)

<a id="sym-1173887"></a>

## FWindowsWindow::AddRef

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 144 · prototype

```
ULONG STDCALL FWindowsWindow::AddRef(void)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171971)

<a id="sym-1173888"></a>

## FWindowsWindow::Release

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 145 · prototype

```
ULONG STDCALL FWindowsWindow::Release(void)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171972)

<a id="sym-1173889"></a>

## FWindowsWindow::DragEnter

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 151 · prototype

```
HRESULT STDCALL FWindowsWindow::DragEnter(__RPC__in_opt IDataObject * DataObjectPointer,::DWORD KeyState,POINTL CursorPosition,__RPC__inout::DWORD * CursorEffect)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171976)

<a id="sym-1173890"></a>

## FWindowsWindow::DragOver

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 152 · prototype

```
HRESULT STDCALL FWindowsWindow::DragOver(::DWORD KeyState,POINTL CursorPosition,__RPC__inout::DWORD * CursorEffect)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171977)

<a id="sym-1173891"></a>

## FWindowsWindow::DragLeave

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 153 · prototype

```
HRESULT STDCALL FWindowsWindow::DragLeave(void)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171978)

<a id="sym-1173892"></a>

## FWindowsWindow::Drop

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 154 · prototype

```
HRESULT STDCALL FWindowsWindow::Drop(__RPC__in_opt IDataObject * DataObjectPointer,::DWORD KeyState,POINTL CursorPosition,__RPC__inout::DWORD * CursorEffect)
```

[Разбор связанной реализации](symbols-1172.md#sym-1171979)

<a id="sym-1173893"></a>

## FWindowsWindow::FWindowsWindow

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 159 · prototype

```
FWindowsWindow::FWindowsWindow()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171927)

Комментарий исходника

```
Protect the constructor; only TSharedRefs of this class can be made.
```

<a id="sym-1173894"></a>

## FWindowsWindow::UpdateVisibility

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 161 · prototype

```
void FWindowsWindow::UpdateVisibility()
```

Реализация для этой записи пока не установлена.

<a id="sym-1173895"></a>

## FWindowsWindow::MakeWindowRegionObject

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 170 · prototype

```
HRGN FWindowsWindow::MakeWindowRegionObject(bool bForQuery) const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171930)

Комментарий исходника

```
Creates an HRGN for the window's current region.  Remember to delete the returned handle when you're done with it using ::DeleteObject, unless
you're passing it to SetWindowRgn(), which will absorb the reference itself.

@param bForQuery Bypasses situational behavior compensation, so that the same compensation does not also need to be applied to the queried
    location.
```

<a id="sym-1173896"></a>

## FWindowsWindow::DisableTouchFeedback

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 172 · prototype

```
void FWindowsWindow::DisableTouchFeedback()
```

[Разбор связанной реализации](symbols-1172.md#sym-1171931)

<a id="sym-1173897"></a>

## FWindowsWindow::GetWin32BorderSize

Source/Runtime/ApplicationCore/Public/Windows/WindowsWindow.h, строка 174 · prototype

```
int32 FWindowsWindow::GetWin32BorderSize() const
```

[Разбор связанной реализации](symbols-1172.md#sym-1171962)

<a id="sym-1173898"></a>

## FPackageReader::FPackageReader

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 27 · prototype

```
FPackageReader::FPackageReader()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176615)

<a id="sym-1173899"></a>

## FPackageReader::~FPackageReader

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 28 · prototype

```
FPackageReader::~FPackageReader()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176616)

<a id="sym-1173900"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 59 · prototype

```
bool FPackageReader::OpenPackageFile(FStringView PackageFilename,EOpenPackageResult * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176617)

Комментарий исходника

```
Creates a loader for the filename
```

<a id="sym-1173901"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 60 · prototype

```
bool FPackageReader::OpenPackageFile(FStringView LongPackageName,FStringView PackageFilename,EOpenPackageResult * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176618)

<a id="sym-1173902"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 62 · prototype

```
bool FPackageReader::OpenPackageFile(FArchive * Loader,FStringView LongPackageName=FStringView (),EOpenPackageResult * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176619)

<a id="sym-1173903"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 64 · prototype

```
bool FPackageReader::OpenPackageFile(TUniquePtr<FArchive> Loader,EOpenPackageResult * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176620)

<a id="sym-1173904"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 65 · prototype

```
bool FPackageReader::OpenPackageFile(EOpenPackageResult & OutErrorCode)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176621)

<a id="sym-1173905"></a>

## FPackageReader::TryGetLongPackageName

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 71 · prototype

```
bool FPackageReader::TryGetLongPackageName(FString & OutLongPackageName) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176622)

Комментарий исходника

```
Returns the LongPackageName from constructor if provided, otherwise calculates it from
FPackageName::TryConvertFilenameToLongPackageName.
```

<a id="sym-1173906"></a>

## FPackageReader::GetLongPackageName

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 73 · prototype

```
FString FPackageReader::GetLongPackageName() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176623)

Комментарий исходника

```
Returns the LongPackageName as in TryGetPackageName; asserts if not found.
```

<a id="sym-1173907"></a>

## FPackageReader::GetPackageFileSummary

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 76 · prototype

```
const FPackageFileSummary & FPackageReader::GetPackageFileSummary() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176625)

Комментарий исходника

```
Returns the Summary that was ready by OpenPackageFile.
```

<a id="sym-1173908"></a>

## FPackageReader::GetNames

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 78 · prototype

```
bool FPackageReader::GetNames(TArray<FName> & OutNames)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176626)

Комментарий исходника

```
Reads Names if not already read and returns a copy.
```

<a id="sym-1173909"></a>

## FPackageReader::GetImports

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 80 · prototype

```
bool FPackageReader::GetImports(TArray<FObjectImport> & OutImportMap)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176627)

Комментарий исходника

```
Reads Imports if not already read and returns a copy.
```

<a id="sym-1173910"></a>

## FPackageReader::GetExports

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 82 · prototype

```
bool FPackageReader::GetExports(TArray<FObjectExport> & OutExportMap)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176628)

Комментарий исходника

```
Reads Exports if not already read and returns a copy.
```

<a id="sym-1173911"></a>

## FPackageReader::GetDependsMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 84 · prototype

```
bool FPackageReader::GetDependsMap(TArray<TArray<FPackageIndex>> & OutDependsMap)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176629)

Комментарий исходника

```
Reads DependsMap if not already read and returns a copy.
```

<a id="sym-1173912"></a>

## FPackageReader::GetSoftPackageReferenceList

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 86 · prototype

```
bool FPackageReader::GetSoftPackageReferenceList(TArray<FName> & OutSoftPackageReferenceList)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176630)

Комментарий исходника

```
Reads the list of SoftPackageDependencies if not already read and returns a copy.
```

<a id="sym-1173913"></a>

## FPackageReader::GetSoftObjectPaths

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 88 · prototype

```
bool FPackageReader::GetSoftObjectPaths(TArray<FSoftObjectPath> & OutSoftObjectPaths)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176631)

Комментарий исходника

```
Reads the list of SoftObjectPaths if not already read and returns a copy.
```

<a id="sym-1173914"></a>

## FPackageReader::ReadEditorOnlyFlags

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 90 · prototype

```
bool FPackageReader::ReadEditorOnlyFlags(TBitArray<> & OutImportUsedInGame,TBitArray<> & OutSoftPackageUsedInGame)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176634)

Комментарий исходника

```
Reads the EditorOnly flags for Imports and Exports and returns them. not cached, reparsed each call.
```

<a id="sym-1173915"></a>

## FPackageReader::GetGatherableTextData

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 92 · prototype

```
bool FPackageReader::GetGatherableTextData(TArray<FGatherableTextData> & OutText)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176632)

Комментарий исходника

```
Reads the list of GatherableTextData if not already read and returns a copy.
```

<a id="sym-1173916"></a>

## FPackageReader::GetThumbnails

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 94 · prototype

```
bool FPackageReader::GetThumbnails(TArray<FObjectFullNameAndThumbnail> & OutThumbnails)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176633)

Комментарий исходника

```
Reads the list of thumbnails if not already read and returns a copy.
```

<a id="sym-1173917"></a>

## FPackageReader::ReadSearchableNames

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 97 · prototype

```
bool FPackageReader::ReadSearchableNames(TMap<FTopLevelAssetPath,TArray<FName>> & OutSearchableNames)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176639)

Комментарий исходника

```
Reads the searchable names and returns them. Not cached, reparsed each call.
```

<a id="sym-1173918"></a>

## FPackageReader::ReadAssetRegistryData

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 99 · prototype

```
bool FPackageReader::ReadAssetRegistryData(TArray<FAssetData * > & AssetDataList,bool & bOutIsCookedWithoutAssetData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176642)

Комментарий исходника

```
Reads information from the AR section and converts it to FAssetData. Not cached, reparsed each call.
```

<a id="sym-1173919"></a>

## FPackageReader::ReadMetaData

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 106 · prototype

```
bool FPackageReader::ReadMetaData(FMetaData & OutMetaData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176643)

Комментарий исходника

```
Reads information from the metadata section. Not cached, reparsed each call. 
Note that metadata redirects are not applied here, what's in the file is returned as-is.
```

<a id="sym-1173920"></a>

## FPackageReader::ReadImportedClasses

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 110 · prototype

```
bool FPackageReader::ReadImportedClasses(TArray<FName> & OutClassNames)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176635)

Комментарий исходника

```
Reads Imports if not already read and parses the names of imported classes out of the Imports.
```

<a id="sym-1173921"></a>

## FPackageReader::ReadImportTypeHierarchies

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 113 · prototype

```
bool FPackageReader::ReadImportTypeHierarchies(TMap<FSoftObjectPath,UE::Serialization::Private::FImportTypeHierarchy> & OutTypeHierarchies)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176636)

Комментарий исходника

```
Reads import type hierarchy information. Not cached, reparsed each call.
```

<a id="sym-1173922"></a>

## FPackageReader::ReadCellExports

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 116 · prototype

```
bool FPackageReader::ReadCellExports(TArray<FCellExport> & OutExports)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176637)

Комментарий исходника

```
Reads VCell exports. Not cached, reparsed each call.
```

<a id="sym-1173923"></a>

## FPackageReader::ReadCellImports

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 119 · prototype

```
bool FPackageReader::ReadCellImports(TArray<FCellImport> & OutImports)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176638)

Комментарий исходника

```
Reads VCell imports. Not cached, reparsed each call.
```

<a id="sym-1173924"></a>

## FPackageReader::ReadWorldTileInfo

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 122 · prototype

```
bool FPackageReader::ReadWorldTileInfo(FWorldTileInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176640)

Комментарий исходника

```
Reads FWorldTileInfo. Not cached, reparsed each call.
```

<a id="sym-1173925"></a>

## FPackageReader::ReadPackageTrailer

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 125 · prototype

```
bool FPackageReader::ReadPackageTrailer(UE::FPackageTrailer & OutTrailer)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176648)

Комментарий исходника

```
Reads the package trailer. Not cached, reparsed each call.
```

<a id="sym-1173926"></a>

## FPackageReader::ReadDataResourceMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 128 · prototype

```
bool FPackageReader::ReadDataResourceMap(TArray<TTuple<FSoftObjectPath,FObjectDataResource>> & OutDataResources)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176641)

Комментарий исходника

```
Reads the data resource map. Parses export indices in FObjectDataResource into FSoftObjectPath. Not cached, reparsed each call.
```

<a id="sym-1173927"></a>

## FPackageReader::ReadLinkerObjects

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 137 · prototype

```
bool FPackageReader::ReadLinkerObjects(TMap<FSoftObjectPath,FObjectData> & OutExports,TMap<FSoftObjectPath,FObjectData> & OutImports,TMap<FName,bool> & OutSoftPackageReferences)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176644)

Комментарий исходника

```
Reads LinkerTables if not already read, reads the Editor-Only flags (not cached, reparsed each call), 
And constructs a Map from ObjectPath -> ObjectData for each import, export, and SoftPackageReference.
@param OutExports[SoftObjectPath].Value == FObjectData
@param OutImports[SoftObjectPath].Value == FObjectData
@param OutSoftPackageReferences[PackageName].Value == bUsedInGame
```

<a id="sym-1173928"></a>

## FPackageReader::ReadDependencyData

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 149 · prototype

```
bool FPackageReader::ReadDependencyData(FPackageDependencyData & OutDependencyData,EReadOptions Options)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176653)

Комментарий исходника

```
Reads information used by the dependency graph. Not cached, reparsed each call.
```

<a id="sym-1173929"></a>

## FPackageReader::Serialize

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 152 · prototype

```
void FPackageReader::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176665)

Комментарий исходника

```
Farchive implementation to redirect requests to the Loader
```

<a id="sym-1173930"></a>

## FPackageReader::Precache

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 153 · prototype

```
bool FPackageReader::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176666)

<a id="sym-1173931"></a>

## FPackageReader::Seek

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 154 · prototype

```
void FPackageReader::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176667)

<a id="sym-1173932"></a>

## FPackageReader::Tell

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 155 · prototype

```
int64 FPackageReader::Tell()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176668)

<a id="sym-1173933"></a>

## FPackageReader::TotalSize

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 156 · prototype

```
int64 FPackageReader::TotalSize()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176669)

<a id="sym-1173934"></a>

## FPackageReader::operator <<

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 157 · prototype

```
FArchive & FPackageReader::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176671)

<a id="sym-1173935"></a>

## FPackageReader::operator <<

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 158 · prototype

```
FArchive & FPackageReader::operator <<(FSoftObjectPath & Name)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176672)

<a id="sym-1173936"></a>

## FPackageReader::GetArchiveName

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 159 · function

```
FString FPackageReader::GetArchiveName() const
```

AST · строки 159–162

```
161 Возвращает PackageFilename
```

<a id="sym-1173937"></a>

## FPackageReader::ReadAssetDataFromThumbnailCache

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 166 · prototype

```
bool FPackageReader::ReadAssetDataFromThumbnailCache(TArray<FAssetData * > & AssetDataList)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176651)

Комментарий исходника

```
Attempts to get object class name from the thumbnail cache for packages older than VER_UE4_ASSET_REGISTRY_TAGS
```

<a id="sym-1173938"></a>

## FPackageReader::ReadAssetRegistryDataFromCookedPackage

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 168 · prototype

```
bool FPackageReader::ReadAssetRegistryDataFromCookedPackage(TArray<FAssetData * > & AssetDataList,bool & bOutIsCookedWithoutAssetData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176652)

Комментарий исходника

```
Creates asset data reconstructing all the required data from cooked package info
```

<a id="sym-1173939"></a>

## FPackageReader::StartSerializeSection

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 169 · prototype

```
bool FPackageReader::StartSerializeSection(int64 Offset)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176624)

<a id="sym-1173940"></a>

## FPackageReader::SerializeNameMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 172 · prototype

```
bool FPackageReader::SerializeNameMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176654)

Комментарий исходника

```
Serializers for different package maps
```

<a id="sym-1173941"></a>

## FPackageReader::SerializeImportMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 173 · prototype

```
bool FPackageReader::SerializeImportMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176655)

<a id="sym-1173942"></a>

## FPackageReader::SerializeExportMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 174 · prototype

```
bool FPackageReader::SerializeExportMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176657)

<a id="sym-1173943"></a>

## FPackageReader::SerializeDependsMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 175 · prototype

```
bool FPackageReader::SerializeDependsMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176658)

<a id="sym-1173944"></a>

## FPackageReader::SerializeImportedClasses

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 176 · prototype

```
bool FPackageReader::SerializeImportedClasses(const TArray<FObjectImport> & InImportMap,TArray<FName> & OutClassNames)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176656)

<a id="sym-1173945"></a>

## FPackageReader::SerializeSoftPackageReferenceList

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 177 · prototype

```
bool FPackageReader::SerializeSoftPackageReferenceList()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176659)

<a id="sym-1173946"></a>

## FPackageReader::SerializeSoftObjectPathMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 178 · prototype

```
bool FPackageReader::SerializeSoftObjectPathMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176660)

<a id="sym-1173947"></a>

## FPackageReader::SerializeGatherableTextDataMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 179 · prototype

```
bool FPackageReader::SerializeGatherableTextDataMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176661)

<a id="sym-1173948"></a>

## FPackageReader::SerializeThumbnailMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 180 · prototype

```
bool FPackageReader::SerializeThumbnailMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176662)

<a id="sym-1173949"></a>

## FPackageReader::SerializeEditorOnlyFlags

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 181 · prototype

```
bool FPackageReader::SerializeEditorOnlyFlags(TBitArray<> & OutImportUsedInGame,TBitArray<> & OutSoftPackageUsedInGame)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176663)

<a id="sym-1173950"></a>

## FPackageReader::SerializeSearchableNamesMap

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 182 · prototype

```
bool FPackageReader::SerializeSearchableNamesMap(FLinkerTables & OutSearchableNames)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176664)

<a id="sym-1173951"></a>

## FPackageReader::SerializeAssetRegistryDependencyData

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 183 · prototype

```
bool FPackageReader::SerializeAssetRegistryDependencyData(TBitArray<> & OutImportUsedInGame,TBitArray<> & OutSoftPackageUsedInGame,TArray<TPair<FName,UE::AssetRegistry::EExtraDependencyFlags>> & OutExtraPackageDependencies)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176647)

<a id="sym-1173952"></a>

## FPackageReader::SerializePackageTrailer

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 185 · prototype

```
bool FPackageReader::SerializePackageTrailer(FAssetPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176649)

<a id="sym-1173953"></a>

## FPackageReader::LinkerIndexToSoftObjectPath

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 191 · prototype

```
TOptional<FSoftObjectPath> FPackageReader::LinkerIndexToSoftObjectPath(FPackageIndex Index)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176684)

Комментарий исходника

```
Convert an index into the linker tables to a full object path. Requires ImportMap and ExportMap to have been serialized.
Less efficient than ConvertLinkerTableToPaths.
```

<a id="sym-1173954"></a>

## FPackageReader::ApplyRelocationToImportMapAndSoftPackageReferenceList

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 193 · prototype

```
void FPackageReader::ApplyRelocationToImportMapAndSoftPackageReferenceList(FStringView LoadedPackageName,TArray<FName> & InOutSoftPackageReferenceList,TArray<TPair<FName,UE::AssetRegistry::EExtraDependencyFlags>> & InOutExtraPackageDependencies)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176650)

<a id="sym-1173955"></a>

## FPackageReader::ConvertLinkerTableToPaths

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 196 · prototype

```
void FPackageReader::ConvertLinkerTableToPaths(FName PackageName,TArray<FObjectExport> & ExportMap,TArray<FObjectImport> & ImportMap,TArray<FSoftObjectPath> & OutExports,TArray<FSoftObjectPath> & OutImports)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176673)

<a id="sym-1173956"></a>

## FPackageReader::GetPackageFlags

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 200 · prototype

```
uint32 FPackageReader::GetPackageFlags() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176670)

Комментарий исходника

```
Returns flags the asset package was saved with
```

<a id="sym-1173957"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 224 · prototype

```
ENUM_CLASS_FLAGS(FPackageReader::EReadOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1173958"></a>

## LexToString

Source/Runtime/AssetRegistry/Internal/AssetRegistry/PackageReader.h, строка 226 · prototype

```
const TCHAR * LexToString(FPackageReader::EOpenPackageResult Result)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176613)

<a id="sym-1173959"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 27 · prototype

```
void Algo::ParallelSort(RangeType && Range,PredicateType Predicate)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173966)

Комментарий исходника

```
Sort a range of elements using a user-defined predicate class.  The sort is stable.
The sort operation will be distributed to task threads using UE::Tasks::Launch, and the Predicate
will be called on elements in the input range in parallel (possibly even the same element being
read from multiple threads at the same time); the Predicate must be thread safe.

bool Predicate(const T& A, const T& B) -> true if A < B.

@param  Range      The range to sort.
@param  Predicate  A binary predicate object used to specify if one element should precede another.
```

<a id="sym-1173960"></a>

## Algo::ParallelSortForceSingleThreaded

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 31 · prototype

```
void Algo::ParallelSortForceSingleThreaded(RangeType && Range,PredicateType Predicate)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173968)

Комментарий исходника

```
Debug version of ParallelSort that shares implementation but is single threaded.
```

<a id="sym-1173961"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 53 · prototype

```
void Algo::MergeSort::ParallelMergeSortPointerAndNum(T * First,IndexType Num,PredicateType Predicate)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173970)

<a id="sym-1173962"></a>

## Algo::MergeSort::MergeSortPointerAndNum

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 55 · prototype

```
void Algo::MergeSort::MergeSortPointerAndNum(T * First,IndexType Num,PredicateType Predicate)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173976)

<a id="sym-1173963"></a>

## Algo::MergeSort::MergeSortRecursive

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 57 · prototype

```
void Algo::MergeSort::MergeSortRecursive(T * First,IndexType Num,PredicateType Predicate,TMergeBuffer<T> & MergeBuffer)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173977)

<a id="sym-1173964"></a>

## Algo::MergeSort::Merge

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 59 · prototype

```
void Algo::MergeSort::Merge(T * First,IndexType Num,IndexType FloorMidIndex,PredicateType Predicate,TMergeBuffer<T> & MergeBuffer)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173978)

<a id="sym-1173965"></a>

## Algo::MergeSort::SmallSort

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 61 · prototype

```
void Algo::MergeSort::SmallSort(T * First,IndexType Num,PredicateType Predicate)
```

[Разбор связанной реализации](symbols-1174.md#sym-1173979)

<a id="sym-1173966"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 75 · function

```
void Algo::ParallelSort(RangeType && Range,PredicateType Predicate)
```

AST · строки 75–78

```
77 Вызывает Algo::MergeSort::ParallelMergeSortPointerAndNum(GetData(Range), GetNum(Range), MoveTemp(Predicate))
```

<a id="sym-1173967"></a>

## Algo::ParallelSort

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 81 · function

```
void Algo::ParallelSort(RangeType && Range)
```

AST · строки 81–84

```
83 Вызывает Algo::MergeSort::ParallelMergeSortPointerAndNum(GetData(Range), GetNum(Range), TLess<>())
```

<a id="sym-1173968"></a>

## Algo::ParallelSortForceSingleThreaded

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 87 · function

```
void Algo::ParallelSortForceSingleThreaded(RangeType && Range,PredicateType Predicate)
```

AST · строки 87–90

```
89 Вызывает Algo::MergeSort::MergeSortPointerAndNum(GetData(Range), GetNum(Range), MoveTemp(Predicate))
```

<a id="sym-1173969"></a>

## Algo::ParallelSortForceSingleThreaded

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 93 · function

```
void Algo::ParallelSortForceSingleThreaded(RangeType && Range)
```

AST · строки 93–96

```
95 Вызывает Algo::MergeSort::MergeSortPointerAndNum(GetData(Range), GetNum(Range), TLess<>())
```

<a id="sym-1173970"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 104 · function

```
void Algo::MergeSort::ParallelMergeSortPointerAndNum(T * First,IndexType Num,PredicateType Predicate)
```

AST · строки 104–219

```
106 Объявляет — using namespace UE::Tasks;
124 Объявляет — constexpr int32 MinBatchSize = 16;
125 Объявляет — constexpr int32 MaxAsymptoticTaskCount = 16;
130 Объявляет — int32 MaxTaskCount = (Num - 1) / (MinBatchSize - 1);
131 Если (MaxTaskCount < 2)
133   Возвращает Algo::MergeSort::MergeSortPointerAndNum(First, Num, Predicate)
135 Записывает в MaxTaskCount значение FMath::Min(MaxTaskCount, MaxAsymptoticTaskCount)
136 Объявляет — int32 TaskCount = 1 << FPlatformMath::FloorLog2(MaxTaskCount);
137 Объявляет — IndexType BatchSize = (Num + TaskCount - 1) / TaskCount;
141 Объявляет — const int32 NumRounds = FPlatformMath::FloorLog2(TaskCount) + 1;
153 Объявляет — auto GetMergeBufferForRound = [BatchSize, Num](int32 Round, int32 ConstructorSite) { // BatchSize << Round is the size of the segment produced for the round, we only need half that (plus one). const IndexType BufferSize = ((BatchSize << Round) + 1) / 2 + 1; TMergeBuffer<T> MergeBuffer; MergeBuffer.Buffer.Reserve(BufferSize); MergeBuffer.AllocatedSize = BufferSize; MergeBuffer.ConstructorSite = ConstructorSite; MergeBuffer.InputNum = Num; MergeBuffer.Round = Round; MergeBuffer.BatchSize = BatchSize; return MergeBuffer; };
168 Объявляет — auto MergeRoundAndIndex = [TaskCount, Num, BatchSize, &Predicate, First](int32 Round, int32 IndexInRound, TMergeBuffer<T>& MergeBuffer) { const int32 NumMergesForRound = TaskCount >> Round; const IndexType CurrentLevelBatchSize = BatchSize << Round; const IndexType PreviousRoundBatchSize = BatchSize << (Round - 1); const IndexType LowerStart = IndexInRound * CurrentLevelBatchSize; const IndexType UpperStart = IndexInRound * CurrentLevelBatchSize + PreviousRoundBatchSize; const IndexType MergeNum = IndexInRound < NumMergesForRound - 1 ? CurrentLevelBatchSize : Num - LowerStart; Merge(First + LowerStart, MergeNum, UpperStart - LowerStart, Predicate, MergeBuffer); };
181 Объявляет — auto RecursiveMergeRound0 = [TaskCount, Num, BatchSize, &Predicate, First](int32 IndexInRound, TMergeBuffer<T>& MergeBuffer) { const IndexType StartIndex = IndexInRound * BatchSize; const IndexType MergeNum = IndexInRound < TaskCount - 1 ? BatchSize : Num - StartIndex; MergeSortRecursive(First + StartIndex, MergeNum, Predicate, MergeBuffer); };
191 Объявляет — TFunction<void(int32, int32, TMergeBuffer<T>&)> RecursiveMergeRoundAndIndexPtr;
192 Объявляет — auto RecursiveMergeRoundAndIndex = [&MergeRoundAndIndex, &RecursiveMergeRoundAndIndexPtr, &RecursiveMergeRound0, &GetMergeBufferForRound] (int32 Round, int32 IndexInRound, TMergeBuffer<T>& MergeBuffer) { if (Round > 0) { FTask Upper = Launch(TEXT("ParallelMergeSort"), [&RecursiveMergeRoundAndIndexPtr, &GetMergeBufferForRound, Round, IndexInRound]() { TMergeBuffer<T> MergeBuffer = GetMergeBufferForRound(Round - 1, 100); RecursiveMergeRoundAndIndexPtr(Round - 1, 2 * IndexInRound + 1, MergeBuffer); }); RecursiveMergeRoundAndIndexPtr(Round - 1, 2 * IndexInRound, MergeBuffer); Upper.Wait(); MergeRoundAndIndex(Round, IndexInRound, MergeBuffer); } else { RecursiveMergeRound0(IndexInRound, MergeBuffer); } };
214 Записывает в RecursiveMergeRoundAndIndexPtr значение RecursiveMergeRoundAndIndex
217 Объявляет — TMergeBuffer<T> MergeBuffer = GetMergeBufferForRound(NumRounds - 1, 200);
218 Вызывает RecursiveMergeRoundAndIndexPtr(NumRounds - 1, 0, MergeBuffer)
```

<a id="sym-1173971"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0102

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 154 · function

```
Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0102(int32 Round, int32 ConstructorSite)
```

Лямбда AST · строки 154–165

```
153 Захват лямбды — [BatchSize, Num]
156 Объявляет — const IndexType BufferSize = ((BatchSize << Round) + 1) / 2 + 1;
157 Объявляет — TMergeBuffer<T> MergeBuffer;
158 Вызывает MergeBuffer.Buffer.Reserve(BufferSize)
159 Записывает в MergeBuffer.AllocatedSize значение BufferSize
160 Записывает в MergeBuffer.ConstructorSite значение ConstructorSite
161 Записывает в MergeBuffer.InputNum значение Num
162 Записывает в MergeBuffer.Round значение Round
163 Записывает в MergeBuffer.BatchSize значение BatchSize
164 Возвращает MergeBuffer
```

<a id="sym-1173972"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0202

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 169 · function

```
Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0202(int32 Round, int32 IndexInRound, TMergeBuffer<T>& MergeBuffer)
```

Лямбда AST · строки 169–177

```
168 Захват лямбды — [TaskCount, Num, BatchSize, &Predicate, First]
170 Объявляет — const int32 NumMergesForRound = TaskCount >> Round;
171 Объявляет — const IndexType CurrentLevelBatchSize = BatchSize << Round;
172 Объявляет — const IndexType PreviousRoundBatchSize = BatchSize << (Round - 1);
173 Объявляет — const IndexType LowerStart = IndexInRound * CurrentLevelBatchSize;
174 Объявляет — const IndexType UpperStart = IndexInRound * CurrentLevelBatchSize + PreviousRoundBatchSize;
175 Объявляет — const IndexType MergeNum = IndexInRound < NumMergesForRound - 1 ? CurrentLevelBatchSize : Num - LowerStart;
176 Вызывает Merge(First + LowerStart, MergeNum, UpperStart - LowerStart, Predicate, MergeBuffer)
```

<a id="sym-1173973"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0302

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 182 · function

```
Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0302(int32 IndexInRound, TMergeBuffer<T>& MergeBuffer)
```

Лямбда AST · строки 182–186

```
181 Захват лямбды — [TaskCount, Num, BatchSize, &Predicate, First]
183 Объявляет — const IndexType StartIndex = IndexInRound * BatchSize;
184 Объявляет — const IndexType MergeNum = IndexInRound < TaskCount - 1 ? BatchSize : Num - StartIndex;
185 Вызывает MergeSortRecursive(First + StartIndex, MergeNum, Predicate, MergeBuffer)
```

<a id="sym-1173974"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0402

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 195 · function

```
Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0402(int32 Round, int32 IndexInRound, TMergeBuffer<T>& MergeBuffer)
```

Лямбда AST · строки 195–213

```
193 Захват лямбды — [&MergeRoundAndIndex, &RecursiveMergeRoundAndIndexPtr, &RecursiveMergeRound0, &GetMergeBufferForRound]
196 Если (Round > 0)
198   Объявляет — FTask Upper = Launch(TEXT("ParallelMergeSort"), [&RecursiveMergeRoundAndIndexPtr, &GetMergeBufferForRound, Round, IndexInRound]() { TMergeBuffer<T> MergeBuffer = GetMergeBufferForRound(Round - 1, 100); RecursiveMergeRoundAndIndexPtr(Round - 1, 2 * IndexInRound + 1, MergeBuffer); });
205   Вызывает RecursiveMergeRoundAndIndexPtr(Round - 1, 2 * IndexInRound, MergeBuffer)
206   Вызывает Upper.Wait()
207   Вызывает MergeRoundAndIndex(Round, IndexInRound, MergeBuffer)
209 Иначе
211   Вызывает RecursiveMergeRound0(IndexInRound, MergeBuffer)
```

<a id="sym-1173975"></a>

## Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0402::__anon8998881f0502

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 200 · function

```
Algo::MergeSort::ParallelMergeSortPointerAndNum::__anon8998881f0402::__anon8998881f0502()
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [&RecursiveMergeRoundAndIndexPtr, &GetMergeBufferForRound, Round, IndexInRound]
201 Объявляет — TMergeBuffer<T> MergeBuffer = GetMergeBufferForRound(Round - 1, 100);
202 Вызывает RecursiveMergeRoundAndIndexPtr(Round - 1, 2 * IndexInRound + 1, MergeBuffer)
```

<a id="sym-1173976"></a>

## Algo::MergeSort::MergeSortPointerAndNum

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 222 · function

```
void Algo::MergeSort::MergeSortPointerAndNum(T * First,IndexType Num,PredicateType Predicate)
```

AST · строки 222–233

```
224 Объявляет — TMergeBuffer<T> MergeBuffer;
225 Объявляет — IndexType BufferSize = (Num + 1) / 2 + 1;
226 Вызывает MergeBuffer.Buffer.Reserve(BufferSize)
227 Записывает в MergeBuffer.AllocatedSize значение BufferSize
228 Записывает в MergeBuffer.ConstructorSite значение 300
229 Записывает в MergeBuffer.InputNum значение Num
230 Записывает в MergeBuffer.Round значение -1
231 Записывает в MergeBuffer.BatchSize значение -1
232 Вызывает MergeSortRecursive(First, Num, Predicate, MergeBuffer)
```

<a id="sym-1173977"></a>

## Algo::MergeSort::MergeSortRecursive

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 236 · function

```
void Algo::MergeSort::MergeSortRecursive(T * First,IndexType Num,PredicateType Predicate,TMergeBuffer<T> & MergeBuffer)
```

AST · строки 236–249

```
238 Если (Num <= 3)
240   Вызывает SmallSort(First, Num, Predicate)
241   Завершает вызов без значения
244 Объявляет — const IndexType FloorMidIndex = (Num + 1) / 2;
245 Вызывает MergeSortRecursive(First, FloorMidIndex, Predicate, MergeBuffer)
246 Вызывает MergeSortRecursive(First + FloorMidIndex, Num - FloorMidIndex, Predicate, MergeBuffer)
248 Вызывает Merge(First, Num, FloorMidIndex, Predicate, MergeBuffer)
```

<a id="sym-1173978"></a>

## Algo::MergeSort::Merge

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 252 · function

```
void Algo::MergeSort::Merge(T * First,IndexType Num,IndexType FloorMidIndex,PredicateType Predicate,TMergeBuffer<T> & InMergeBuffer)
```

AST с фрагментами · строки 252–340

```
254 Объявляет — IndexType WriteHead = 0;
255 Объявляет — IndexType UpperReadHead = FloorMidIndex;
258 Цикл с условием — while (WriteHead < FloorMidIndex)
260   Если (!Predicate(First[UpperReadHead], First[WriteHead]))
262     Операция — ++WriteHead
264   Иначе
266     Выходит из ближайшего цикла или switch — break;
270 Если (WriteHead == FloorMidIndex)
273   Завершает вызов без значения
276 Объявляет — TRingBuffer<T>& MergeBuffer = InMergeBuffer.Buffer;
277 Вызывает MergeBuffer.Reset()
281 Вызывает checkf(MergeBuffer.Max() >= Num - FloorMidIndex + 1, TEXT("ParallelSort bug: MergeBuffer not preallocated large enough. %d < %d. ") TEXT("AllocatedSize=%d, ConstructorSite=%d, InputNum=%d, Round=%d, BatchSize=%d."), MergeBuffer.Max(), Num - FloorMidIndex + 1, InMergeBuffer.AllocatedSize, InMergeBuffer.ConstructorSite, InMergeBuffer.InputNum, InMergeBuffer.Round, InMergeBuffer.BatchSize)
288 Вызывает MergeBuffer.Add(MoveTemp(First[WriteHead]))
289 Записывает в First[WriteHead] значение MoveTemp(First[UpperReadHead])
290 Операция — ++UpperReadHead
291 Операция — ++WriteHead
293 Цикл с условием — while (UpperReadHead < Num && WriteHead < FloorMidIndex)
295   Вызывает check(WriteHead < UpperReadHead)
296   Вызывает MergeBuffer.Add(MoveTemp(First[WriteHead]))
297   Если (!Predicate(First[UpperReadHead], MergeBuffer[0]))
299     Записывает в First[WriteHead] значение MergeBuffer.PopFrontValue()
301   Иначе
303     Записывает в First[WriteHead] значение MoveTemp(First[UpperReadHead])
304     Операция — ++UpperReadHead
306   Операция — ++WriteHead
308 Цикл с условием — while (UpperReadHead < Num && !MergeBuffer.IsEmpty())
310   Вызывает check(WriteHead < UpperReadHead)
311   Если (!Predicate(First[UpperReadHead], MergeBuffer[0]))
313     Записывает в First[WriteHead] значение MergeBuffer.PopFrontValue()
315   Иначе
317     Записывает в First[WriteHead] значение MoveTemp(First[UpperReadHead])
318     Операция — ++UpperReadHead
320   Операция — ++WriteHead
322 Цикл с условием — while (WriteHead < FloorMidIndex)
324   Вызывает MergeBuffer.Add(MoveTemp(First[WriteHead]))
325   Записывает в First[WriteHead] значение MergeBuffer.PopFrontValue()
326   Операция — ++WriteHead
328 Цикл с условием — while (!MergeBuffer.IsEmpty())
330   Вызывает check(WriteHead < UpperReadHead)
331   Записывает в First[WriteHead] значение MergeBuffer.PopFrontValue()
332   Операция — ++WriteHead
339 Вызывает check(WriteHead == UpperReadHead)
```

<a id="sym-1173979"></a>

## Algo::MergeSort::SmallSort

Source/Runtime/AssetRegistry/Internal/AssetRegistry/ParallelSort.h, строка 343 · function

```
void Algo::MergeSort::SmallSort(T * First,IndexType Num,PredicateType Predicate)
```

AST · строки 343–411

```
345 Выбор ветви — switch (Num)
347   Ветка 0
348     Завершает вызов без значения
349   Ветка 1
350     Завершает вызов без значения
351   Ветка 2
352     Если (Predicate(First[1], First[0]))
354       Вызывает Swap(First[1], First[0])
356     Завершает вызов без значения
357   Ветка 3
358     Если (!Predicate(First[1], First[0]))
361       Если (Predicate(First[2], First[1]))
364         Если (Predicate(First[2], First[0]))
367           Объявляет — T Temp = MoveTemp(First[0]);
368           Записывает в First[0] значение MoveTemp(First[2])
369           Записывает в First[2] значение MoveTemp(First[1])
370           Записывает в First[1] значение MoveTemp(Temp)
372         Иначе
375           Вызывает Swap(First[2], First[1])
380     Иначе
383       Если (Predicate(First[2], First[0]))
386         Если (Predicate(First[2], First[1]))
389           Вызывает Swap(First[2], First[0])
391         Иначе
394           Объявляет — T Temp = MoveTemp(First[0]);
395           Записывает в First[0] значение MoveTemp(First[1])
396           Записывает в First[1] значение MoveTemp(First[2])
397           Записывает в First[2] значение MoveTemp(Temp)
400       Иначе
403         Вызывает Swap(First[1], First[0])
406     Завершает вызов без значения
407   Ветка default
408     Вызывает checkf(false, TEXT("ParallelSort bug: SmallSort was passed Num > 3"))
409     Завершает вызов без значения
```

<a id="sym-1173980"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVersePathRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1173981"></a>

## UE::VersePathRegistry::LexToString

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 40 · prototype

```
const TCHAR * UE::VersePathRegistry::LexToString(EAccess Access)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176868)

<a id="sym-1173982"></a>

## UE::VersePathRegistry::LexToString

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 54 · prototype

```
const TCHAR * UE::VersePathRegistry::LexToString(EPathKind Kind)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176869)

<a id="sym-1173983"></a>

## UE::VersePathRegistry::ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 64 · prototype

```
UE::VersePathRegistry::ENUM_CLASS_FLAGS(EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1173984"></a>

## UE::VersePathRegistry::LexToString

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 65 · prototype

```
const TCHAR * UE::VersePathRegistry::LexToString(EFlags Flags)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176870)

<a id="sym-1173985"></a>

## UE::VersePathRegistry::FPathHandle::UEOpEquals

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 77 · function

```
bool UE::VersePathRegistry::FPathHandle::UEOpEquals(const FPathHandle & Rhs) const
```

AST · строки 77–80

```
79 Возвращает Index == Rhs.Index && Generation == Rhs.Generation
```

<a id="sym-1173986"></a>

## UE::VersePathRegistry::FPathHandle::UEOpLessThan

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 81 · function

```
bool UE::VersePathRegistry::FPathHandle::UEOpLessThan(const FPathHandle & Rhs) const
```

AST · строки 81–84

```
83 Возвращает (Index != Rhs.Index) ? Index < Rhs.Index : Generation < Rhs.Generation
```

<a id="sym-1173987"></a>

## UE::VersePathRegistry::GetTypeHash

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 86 · function

```
uint32 UE::VersePathRegistry::GetTypeHash(FPathHandle Handle)
```

AST · строки 86–89

```
88 Возвращает HashCombine(GetTypeHash(Handle.Index), GetTypeHash(Handle.Generation))
```

<a id="sym-1173988"></a>

## UE::VersePathRegistry::FPathHandle::IsNull

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 91 · prototype

```
bool UE::VersePathRegistry::FPathHandle::IsNull() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174062)

<a id="sym-1173989"></a>

## UE::VersePathRegistry::FPathData::IsVar

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 116 · prototype

```
bool UE::VersePathRegistry::FPathData::IsVar() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174063)

<a id="sym-1173990"></a>

## UE::VersePathRegistry::FPathData::IsAbstract

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 117 · prototype

```
bool UE::VersePathRegistry::FPathData::IsAbstract() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174064)

<a id="sym-1173991"></a>

## UE::VersePathRegistry::FRegistryEvents::Num

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 138 · prototype

```
int32 UE::VersePathRegistry::FRegistryEvents::Num() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176913)

<a id="sym-1173992"></a>

## UE::VersePathRegistry::FRegistryEvents::Reset

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 139 · prototype

```
void UE::VersePathRegistry::FRegistryEvents::Reset()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176914)

<a id="sym-1173993"></a>

## UE::VersePathRegistry::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 141 · prototype

```
UE::VersePathRegistry::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVersePathRegistryUpdated,const FRegistryEvents &)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVersePathRegistryUpdated,const FRegistryEvents &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1173994"></a>

## UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 160 · prototype

```
UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176872)

<a id="sym-1173995"></a>

## UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 163 · prototype

```
UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry(const FVersePathRegistry &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1173996"></a>

## UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 164 · prototype

```
UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry(FVersePathRegistry &&)
```

Явное объявление · строки 164–164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1173997"></a>

## UE::VersePathRegistry::FVersePathRegistry::operator =

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 165 · prototype

```
FVersePathRegistry & UE::VersePathRegistry::FVersePathRegistry::operator =(const FVersePathRegistry &)
```

Явное объявление · строки 165–165

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1173998"></a>

## UE::VersePathRegistry::FVersePathRegistry::operator =

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 166 · prototype

```
FVersePathRegistry & UE::VersePathRegistry::FVersePathRegistry::operator =(FVersePathRegistry &&)
```

Явное объявление · строки 166–166

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1173999"></a>

## UE::VersePathRegistry::FVersePathRegistry::Get

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 169 · prototype

```
FVersePathRegistry & UE::VersePathRegistry::FVersePathRegistry::Get()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176871)

Комментарий исходника

```
Returns singleton instance to the global registry.
```

<a id="sym-1174000"></a>

## UE::VersePathRegistry::FVersePathRegistry::~FVersePathRegistry

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 170 · prototype

```
UE::VersePathRegistry::FVersePathRegistry::~FVersePathRegistry()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176873)

