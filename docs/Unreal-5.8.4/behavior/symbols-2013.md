# Записи 2012001–2013000

[По модулям](README.md) · [Предыдущий том](symbols-2012.md) · [Следующий том](symbols-2014.md)

<a id="sym-2012001"></a>

## webrtc::DxgiDuplicatorController::DoInitialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 169 · prototype

```
bool webrtc::DxgiDuplicatorController::DoInitialize()
```

Комментарий исходника

```
Does the real initialization work, this function should only be called in
Initialize().
```

<a id="sym-2012002"></a>

## webrtc::DxgiDuplicatorController::Deinitialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 173 · prototype

```
void webrtc::DxgiDuplicatorController::Deinitialize()
```

Комментарий исходника

```
Clears all COM components referred by this instance. So next Duplicate()
call will eventually initialize this instance again.
```

<a id="sym-2012003"></a>

## webrtc::DxgiDuplicatorController::ContextExpired

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 176 · prototype

```
bool webrtc::DxgiDuplicatorController::ContextExpired(const Context * const context) const
```

Комментарий исходника

```
A helper function to check whether a Context has been expired.
```

<a id="sym-2012004"></a>

## webrtc::DxgiDuplicatorController::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 180 · prototype

```
void webrtc::DxgiDuplicatorController::Setup(Context * context)
```

Комментарий исходника

```
Updates Context if needed.
```

<a id="sym-2012005"></a>

## webrtc::DxgiDuplicatorController::DoDuplicateUnlocked

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 182 · prototype

```
bool webrtc::DxgiDuplicatorController::DoDuplicateUnlocked(Context * context,int monitor_id,SharedDesktopFrame * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012006"></a>

## webrtc::DxgiDuplicatorController::DoDuplicateAll

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 188 · prototype

```
bool webrtc::DxgiDuplicatorController::DoDuplicateAll(Context * context,SharedDesktopFrame * target)
```

Комментарий исходника

```
Captures all monitors.
```

<a id="sym-2012007"></a>

## webrtc::DxgiDuplicatorController::DoDuplicateOne

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 192 · prototype

```
bool webrtc::DxgiDuplicatorController::DoDuplicateOne(Context * context,int monitor_id,SharedDesktopFrame * target)
```

Комментарий исходника

```
Captures one monitor.
```

<a id="sym-2012008"></a>

## webrtc::DxgiDuplicatorController::GetNumFramesCaptured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 198 · prototype

```
int64_t webrtc::DxgiDuplicatorController::GetNumFramesCaptured() const
```

Комментарий исходника

```
The minimum GetNumFramesCaptured() returned by `duplicators_`.
```

<a id="sym-2012009"></a>

## webrtc::DxgiDuplicatorController::desktop_size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 201 · prototype

```
DesktopSize webrtc::DxgiDuplicatorController::desktop_size() const
```

Комментарий исходника

```
Returns a DesktopSize to cover entire `desktop_rect_`.
```

<a id="sym-2012010"></a>

## webrtc::DxgiDuplicatorController::ScreenRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 206 · prototype

```
DesktopRect webrtc::DxgiDuplicatorController::ScreenRect(int id) const
```

Комментарий исходника

```
Returns the size of one screen. `id` should be >= 0. If system does not
support DXGI based capturer, or `id` is greater than the total screen count
of all the Duplicators, this function returns an empty DesktopRect.
```

<a id="sym-2012011"></a>

## webrtc::DxgiDuplicatorController::ScreenCountUnlocked

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 208 · prototype

```
int webrtc::DxgiDuplicatorController::ScreenCountUnlocked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012012"></a>

## webrtc::DxgiDuplicatorController::GetDeviceNamesUnlocked

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 210 · prototype

```
void webrtc::DxgiDuplicatorController::GetDeviceNamesUnlocked(std::vector<std::string> * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012013"></a>

## webrtc::DxgiDuplicatorController::SelectedDesktopSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 215 · prototype

```
DesktopSize webrtc::DxgiDuplicatorController::SelectedDesktopSize(int monitor_id) const
```

Комментарий исходника

```
Returns the desktop size of the selected screen `monitor_id`. Setting
`monitor_id` < 0 to return the entire screen size.
```

<a id="sym-2012014"></a>

## webrtc::DxgiDuplicatorController::EnsureFrameCaptured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 223 · prototype

```
bool webrtc::DxgiDuplicatorController::EnsureFrameCaptured(Context * context,SharedDesktopFrame * target)
```

Комментарий исходника

```
Retries DoDuplicateAll() for several times until GetNumFramesCaptured() is
large enough. Returns false if DoDuplicateAll() returns false, or
GetNumFramesCaptured() has never reached the requirement.
According to http://crbug.com/682112, dxgi capturer returns a black frame
during first several capture attempts.
```

<a id="sym-2012015"></a>

## webrtc::DxgiDuplicatorController::TranslateRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 230 · prototype

```
void webrtc::DxgiDuplicatorController::TranslateRect()
```

Комментарий исходника

```
Moves `desktop_rect_` and all underlying `duplicators_`, putting top left
corner of the desktop at (0, 0). This is necessary because DXGI_OUTPUT_DESC
may return negative coordinates. Called from DoInitialize() after all
DxgiAdapterDuplicator and DxgiOutputDuplicator instances are initialized.
```

<a id="sym-2012016"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 240 · prototype

```
int identity_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012017"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 241 · prototype

```
DesktopRect desktop_rect_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012018"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 242 · prototype

```
DesktopVector dpi_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012019"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 243 · prototype

```
std::vector<DxgiAdapterDuplicator> duplicators_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012020"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 244 · prototype

```
D3dInfo d3d_info_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012021"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 246 · prototype

```
DisplayConfigurationMonitor display_configuration_monitor_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012022"></a>

## webrtc::DxgiDuplicatorController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_duplicator_controller.h, строка 248 · prototype

```
uint32_t succeeded_duplications_ webrtc::DxgiDuplicatorController::RTC_GUARDED_BY(mutex_)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012023"></a>

## webrtc::DxgiFrame::DxgiFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_frame.h, строка 37 · prototype

```
webrtc::DxgiFrame::DxgiFrame(SharedMemoryFactory * factory)
```

Комментарий исходника

```
DxgiFrame does not take ownership of `factory`, consumers should ensure it
outlives this instance. nullptr is acceptable.
```

<a id="sym-2012024"></a>

## webrtc::DxgiFrame::~DxgiFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_frame.h, строка 38 · prototype

```
webrtc::DxgiFrame::~DxgiFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012025"></a>

## webrtc::DxgiFrame::frame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_frame.h, строка 41 · prototype

```
SharedDesktopFrame * webrtc::DxgiFrame::frame() const
```

Комментарий исходника

```
Should not be called if Prepare() is not executed or returns false.
```

<a id="sym-2012026"></a>

## webrtc::DxgiFrame::Prepare

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_frame.h, строка 49 · prototype

```
bool webrtc::DxgiFrame::Prepare(DesktopSize size,DesktopCapturer::SourceId source_id)
```

Комментарий исходника

```
Prepares current instance with desktop size and source id.
```

<a id="sym-2012027"></a>

## webrtc::DxgiFrame::context

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_frame.h, строка 52 · prototype

```
Context * webrtc::DxgiFrame::context()
```

Комментарий исходника

```
Should not be called if Prepare() is not executed or returns false.
```

<a id="sym-2012028"></a>

## webrtc::DxgiOutputDuplicator::DxgiOutputDuplicator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 43 · prototype

```
webrtc::DxgiOutputDuplicator::DxgiOutputDuplicator(const D3dDevice & device,const Microsoft::WRL::ComPtr<IDXGIOutput1> & output,const DXGI_OUTPUT_DESC & desc)
```

Комментарий исходника

```
Creates an instance of DxgiOutputDuplicator from a D3dDevice and one of its
IDXGIOutput1. Caller must maintain the lifetime of device, to make sure it
outlives this instance. Only DxgiAdapterDuplicator can create an instance.
```

<a id="sym-2012029"></a>

## webrtc::DxgiOutputDuplicator::DxgiOutputDuplicator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 48 · prototype

```
webrtc::DxgiOutputDuplicator::DxgiOutputDuplicator(DxgiOutputDuplicator && other)
```

Комментарий исходника

```
To allow this class to work with vector.
```

<a id="sym-2012030"></a>

## webrtc::DxgiOutputDuplicator::~DxgiOutputDuplicator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 52 · prototype

```
webrtc::DxgiOutputDuplicator::~DxgiOutputDuplicator()
```

Комментарий исходника

```
Destructs this instance. We need to make sure texture_ has been released
before duplication_.
```

<a id="sym-2012031"></a>

## webrtc::DxgiOutputDuplicator::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 55 · prototype

```
bool webrtc::DxgiOutputDuplicator::Initialize()
```

Комментарий исходника

```
Initializes duplication_ object.
```

<a id="sym-2012032"></a>

## webrtc::DxgiOutputDuplicator::Duplicate

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 69 · prototype

```
bool webrtc::DxgiOutputDuplicator::Duplicate(Context * context,DesktopVector offset,SharedDesktopFrame * target)
```

Комментарий исходника

```
Copies the content of current IDXGIOutput to the `target`. To improve the
performance, this function copies only regions merged from
`context`->updated_region and DetectUpdatedRegion(). The `offset` decides
the offset in the `target` where the content should be copied to. i.e. this
function copies the content to the rectangle of (offset.x(), offset.y()) to
(offset.x() + desktop_rect_.width(), offset.y() + desktop_rect_.height()).
Returns false in case of a failure.
May retain a reference to `target` so that a "captured" frame can be
returned in the event that a new frame is not ready to be captured yet.
(Or in other words, if the call to IDXGIOutputDuplication::AcquireNextFrame
indicates that there is not yet a new frame, this is usually because no
updates have occurred to the frame).
```

<a id="sym-2012033"></a>

## webrtc::DxgiOutputDuplicator::desktop_rect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 74 · function

```
DesktopRect webrtc::DxgiOutputDuplicator::desktop_rect() const
```

AST · строки 74–74

```
74 Возвращает desktop_rect_
```

<a id="sym-2012034"></a>

## webrtc::DxgiOutputDuplicator::device_name

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 77 · function

```
const std::string & webrtc::DxgiOutputDuplicator::device_name() const
```

Границы Ctags · строки 77–77

```
77 Возвращает device_name_
```

<a id="sym-2012035"></a>

## webrtc::DxgiOutputDuplicator::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 79 · prototype

```
void webrtc::DxgiOutputDuplicator::Setup(Context * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012036"></a>

## webrtc::DxgiOutputDuplicator::Unregister

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 81 · prototype

```
void webrtc::DxgiOutputDuplicator::Unregister(const Context * const context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012037"></a>

## webrtc::DxgiOutputDuplicator::num_frames_captured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 84 · prototype

```
int64_t webrtc::DxgiOutputDuplicator::num_frames_captured() const
```

Комментарий исходника

```
How many frames have been captured by this DxigOutputDuplicator.
```

<a id="sym-2012038"></a>

## webrtc::DxgiOutputDuplicator::TranslateRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 87 · prototype

```
void webrtc::DxgiOutputDuplicator::TranslateRect(const DesktopVector & position)
```

Комментарий исходника

```
Moves `desktop_rect_`. See DxgiDuplicatorController::TranslateRect().
```

<a id="sym-2012039"></a>

## webrtc::DxgiOutputDuplicator::DetectUpdatedRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 92 · prototype

```
void webrtc::DxgiOutputDuplicator::DetectUpdatedRegion(const DXGI_OUTDUPL_FRAME_INFO & frame_info,DesktopRegion * updated_region)
```

Комментарий исходника

```
Calls DoDetectUpdatedRegion(). If it fails, this function sets the
`updated_region` as entire UntranslatedDesktopRect().
```

<a id="sym-2012040"></a>

## webrtc::DxgiOutputDuplicator::DoDetectUpdatedRegion

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 97 · prototype

```
bool webrtc::DxgiOutputDuplicator::DoDetectUpdatedRegion(const DXGI_OUTDUPL_FRAME_INFO & frame_info,DesktopRegion * updated_region)
```

Комментарий исходника

```
Returns untranslated updated region, which are directly returned by Windows
APIs. Returns false in case of a failure.
```

<a id="sym-2012041"></a>

## webrtc::DxgiOutputDuplicator::ReleaseFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 100 · prototype

```
bool webrtc::DxgiOutputDuplicator::ReleaseFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012042"></a>

## webrtc::DxgiOutputDuplicator::DuplicateOutput

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 104 · prototype

```
bool webrtc::DxgiOutputDuplicator::DuplicateOutput()
```

Комментарий исходника

```
Initializes duplication_ instance. Expects duplication_ is in empty status.
Returns false if system does not support IDXGIOutputDuplication.
```

<a id="sym-2012043"></a>

## webrtc::DxgiOutputDuplicator::GetTranslatedDesktopRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 108 · prototype

```
DesktopRect webrtc::DxgiOutputDuplicator::GetTranslatedDesktopRect(DesktopVector offset) const
```

Комментарий исходника

```
Returns a DesktopRect with the same size of desktop_size(), but translated
by offset.
```

<a id="sym-2012044"></a>

## webrtc::DxgiOutputDuplicator::GetUntranslatedDesktopRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 112 · prototype

```
DesktopRect webrtc::DxgiOutputDuplicator::GetUntranslatedDesktopRect() const
```

Комментарий исходника

```
Returns a DesktopRect with the same size of desktop_size(), but starts from
(0, 0).
```

<a id="sym-2012045"></a>

## webrtc::DxgiOutputDuplicator::SpreadContextChange

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 116 · prototype

```
void webrtc::DxgiOutputDuplicator::SpreadContextChange(const Context * const context)
```

Комментарий исходника

```
Spreads changes from `context` to other registered Context(s) in
contexts_.
```

<a id="sym-2012046"></a>

## webrtc::DxgiOutputDuplicator::desktop_size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_output_duplicator.h, строка 119 · prototype

```
DesktopSize webrtc::DxgiOutputDuplicator::desktop_size() const
```

Комментарий исходника

```
Returns the size of desktop rectangle current instance representing.
```

<a id="sym-2012047"></a>

## webrtc::DxgiTexture::DxgiTexture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 31 · prototype

```
webrtc::DxgiTexture::DxgiTexture()
```

Комментарий исходника

```
Creates a DxgiTexture instance, which represents the `desktop_size` area of
entire screen -- usually a monitor on the system.
```

<a id="sym-2012048"></a>

## webrtc::DxgiTexture::~DxgiTexture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 33 · prototype

```
webrtc::DxgiTexture::~DxgiTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012049"></a>

## webrtc::DxgiTexture::CopyFrom

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 37 · prototype

```
bool webrtc::DxgiTexture::CopyFrom(const DXGI_OUTDUPL_FRAME_INFO & frame_info,IDXGIResource * resource)
```

Комментарий исходника

```
Copies selected regions of a frame represented by frame_info and resource.
Returns false if anything wrong.
```

<a id="sym-2012050"></a>

## webrtc::DxgiTexture::desktop_size

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 40 · function

```
const DesktopSize & webrtc::DxgiTexture::desktop_size() const
```

Границы Ctags · строки 40–40

```
40 Возвращает desktop_size_
```

<a id="sym-2012051"></a>

## webrtc::DxgiTexture::bits

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 42 · function

```
uint8_t * webrtc::DxgiTexture::bits() const
```

AST · строки 42–42

```
42 Возвращает static_cast<uint8_t*>(rect_.pBits)
```

<a id="sym-2012052"></a>

## webrtc::DxgiTexture::pitch

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 44 · function

```
int webrtc::DxgiTexture::pitch() const
```

AST · строки 44–44

```
44 Возвращает static_cast<int>(rect_.Pitch)
```

<a id="sym-2012053"></a>

## webrtc::DxgiTexture::Release

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 50 · prototype

```
bool webrtc::DxgiTexture::Release()
```

Комментарий исходника

```
Releases the resource currently holds by this instance. Returns false if
anything wrong, and this instance should be deprecated in this state. bits,
pitch and AsDesktopFrame are only valid after a success CopyFrom() call,
but before Release() call.
```

<a id="sym-2012054"></a>

## webrtc::DxgiTexture::AsDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 55 · prototype

```
const DesktopFrame & webrtc::DxgiTexture::AsDesktopFrame()
```

Комментарий исходника

```
Returns a DesktopFrame snapshot of a DxgiTexture instance. This
DesktopFrame is used to copy a DxgiTexture content to another DesktopFrame
only. And it should not outlive its DxgiTexture instance.
```

<a id="sym-2012055"></a>

## webrtc::DxgiTexture::rect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 58 · prototype

```
DXGI_MAPPED_RECT * webrtc::DxgiTexture::rect()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012056"></a>

## webrtc::DxgiTexture::CopyFromTexture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 60 · prototype

```
bool webrtc::DxgiTexture::CopyFromTexture(const DXGI_OUTDUPL_FRAME_INFO & frame_info,ID3D11Texture2D * texture)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012057"></a>

## webrtc::DxgiTexture::DoRelease

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture.h, строка 63 · prototype

```
bool webrtc::DxgiTexture::DoRelease()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012058"></a>

## webrtc::DxgiTextureMapping::DxgiTextureMapping

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_mapping.h, строка 31 · prototype

```
webrtc::DxgiTextureMapping::DxgiTextureMapping(IDXGIOutputDuplication * duplication)
```

Комментарий исходника

```
Creates a DxgiTextureMapping instance. Caller must maintain the lifetime
of input `duplication` to make sure it outlives this instance.
```

<a id="sym-2012059"></a>

## webrtc::DxgiTextureMapping::CopyFromTexture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_mapping.h, строка 36 · prototype

```
bool webrtc::DxgiTextureMapping::CopyFromTexture(const DXGI_OUTDUPL_FRAME_INFO & frame_info,ID3D11Texture2D * texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012060"></a>

## webrtc::DxgiTextureMapping::DoRelease

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_mapping.h, строка 39 · prototype

```
bool webrtc::DxgiTextureMapping::DoRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012061"></a>

## webrtc::DxgiTextureStaging::DxgiTextureStaging

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_staging.h, строка 36 · prototype

```
webrtc::DxgiTextureStaging::DxgiTextureStaging(const D3dDevice & device)
```

Комментарий исходника

```
Creates a DxgiTextureStaging instance. Caller must maintain the lifetime
of input device to make sure it outlives this instance.
```

<a id="sym-2012062"></a>

## webrtc::DxgiTextureStaging::CopyFromTexture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_staging.h, строка 43 · prototype

```
bool webrtc::DxgiTextureStaging::CopyFromTexture(const DXGI_OUTDUPL_FRAME_INFO & frame_info,ID3D11Texture2D * texture)
```

Комментарий исходника

```
Copies selected regions of a frame represented by frame_info and texture.
Returns false if anything wrong.
```

<a id="sym-2012063"></a>

## webrtc::DxgiTextureStaging::DoRelease

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_staging.h, строка 46 · prototype

```
bool webrtc::DxgiTextureStaging::DoRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012064"></a>

## webrtc::DxgiTextureStaging::InitializeStage

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_staging.h, строка 52 · prototype

```
bool webrtc::DxgiTextureStaging::InitializeStage(ID3D11Texture2D * texture)
```

Комментарий исходника

```
Initializes stage_ from a CPU inaccessible IDXGIResource. Returns false if
it failed to execute Windows APIs, or the size of the texture is not
consistent with desktop_rect.
```

<a id="sym-2012065"></a>

## webrtc::DxgiTextureStaging::AssertStageAndSurfaceAreSameObject

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/dxgi_texture_staging.h, строка 58 · prototype

```
void webrtc::DxgiTextureStaging::AssertStageAndSurfaceAreSameObject()
```

Комментарий исходника

```
Makes sure stage_ and surface_ are always pointing to a same object.
We need an ID3D11Texture2D instance for
ID3D11DeviceContext::CopySubresourceRegion, but an IDXGISurface for
IDXGISurface::Map.
```

<a id="sym-2012066"></a>

## webrtc::CreateFullScreenWinApplicationHandler

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/full_screen_win_application_handler.h, строка 20 · prototype

```
std::unique_ptr<FullScreenApplicationHandler> webrtc::CreateFullScreenWinApplicationHandler(DesktopCapturer::SourceId sourceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012067"></a>

## webrtc::win::ScopedGDIObject::ScopedGDIObject

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 23 · function

```
webrtc::win::ScopedGDIObject::ScopedGDIObject()
```

AST · строки 23–23

```
23 Инициализирует — : handle_(NULL)
23 Пустое тело функции.
```

<a id="sym-2012068"></a>

## webrtc::win::ScopedGDIObject::ScopedGDIObject

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 24 · function

```
webrtc::win::ScopedGDIObject::ScopedGDIObject(T object)
```

AST · строки 24–24

```
24 Инициализирует — : handle_(object)
24 Пустое тело функции.
```

<a id="sym-2012069"></a>

## webrtc::win::ScopedGDIObject::~ScopedGDIObject

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 26 · function

```
webrtc::win::ScopedGDIObject::~ScopedGDIObject()
```

Передаёт управление Traits::Close с аргументами handle_. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Traits::Close(handle_)
```

<a id="sym-2012070"></a>

## webrtc::win::ScopedGDIObject::ScopedGDIObject

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 28 · prototype

```
webrtc::win::ScopedGDIObject::ScopedGDIObject(const ScopedGDIObject &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012071"></a>

## webrtc::win::ScopedGDIObject::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 29 · prototype

```
ScopedGDIObject & webrtc::win::ScopedGDIObject::operator =(const ScopedGDIObject &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012072"></a>

## webrtc::win::ScopedGDIObject::Get

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 31 · function

```
T webrtc::win::ScopedGDIObject::Get()
```

AST · строки 31–31

```
31 Возвращает handle_
```

<a id="sym-2012073"></a>

## webrtc::win::ScopedGDIObject::Set

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 33 · function

```
void webrtc::win::ScopedGDIObject::Set(T object)
```

AST · строки 33–37

```
34 Если (handle_ && object != handle_)
35   Вызывает Traits::Close(handle_)
36 Записывает в handle_ значение object
```

<a id="sym-2012074"></a>

## webrtc::win::ScopedGDIObject::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 39 · function

```
ScopedGDIObject & webrtc::win::ScopedGDIObject::operator =(T object)
```

Границы Ctags · строки 39–42

```
40 Вызывает Set(object)
41 Возвращает *this
```

<a id="sym-2012075"></a>

## webrtc::win::ScopedGDIObject::release

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 44 · function

```
T webrtc::win::ScopedGDIObject::release()
```

AST · строки 44–48

```
45 Объявляет — T object = handle_;
46 Записывает в handle_ значение NULL
47 Возвращает object
```

<a id="sym-2012076"></a>

## webrtc::win::ScopedGDIObject::operator T

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 50 · function

```
webrtc::win::ScopedGDIObject::operator T()
```

Границы Ctags · строки 50–50

```
50 Возвращает handle_
```

<a id="sym-2012077"></a>

## webrtc::win::DeleteObjectTraits::DeleteObjectTraits

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 60 · prototype

```
webrtc::win::DeleteObjectTraits::DeleteObjectTraits()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012078"></a>

## webrtc::win::DeleteObjectTraits::DeleteObjectTraits

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 61 · prototype

```
webrtc::win::DeleteObjectTraits::DeleteObjectTraits(const DeleteObjectTraits &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012079"></a>

## webrtc::win::DeleteObjectTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 62 · prototype

```
DeleteObjectTraits & webrtc::win::DeleteObjectTraits::operator =(const DeleteObjectTraits &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012080"></a>

## webrtc::win::DeleteObjectTraits::Close

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 65 · function

```
void webrtc::win::DeleteObjectTraits::Close(T handle)
```

AST · строки 65–68

```
66 Если (handle)
67   Вызывает DeleteObject(handle)
```

<a id="sym-2012081"></a>

## webrtc::win::DestroyCursorTraits::DestroyCursorTraits

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 74 · prototype

```
webrtc::win::DestroyCursorTraits::DestroyCursorTraits()
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012082"></a>

## webrtc::win::DestroyCursorTraits::DestroyCursorTraits

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 75 · prototype

```
webrtc::win::DestroyCursorTraits::DestroyCursorTraits(const DestroyCursorTraits &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012083"></a>

## webrtc::win::DestroyCursorTraits::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 76 · prototype

```
DestroyCursorTraits & webrtc::win::DestroyCursorTraits::operator =(const DestroyCursorTraits &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012084"></a>

## webrtc::win::DestroyCursorTraits::Close

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_gdi_object.h, строка 79 · function

```
void webrtc::win::DestroyCursorTraits::Close(HCURSOR handle)
```

AST · строки 79–82

```
80 Если (handle)
81   Вызывает DestroyCursor(handle)
```

<a id="sym-2012085"></a>

## webrtc::ScopedThreadDesktop::ScopedThreadDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 26 · prototype

```
webrtc::ScopedThreadDesktop::ScopedThreadDesktop()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается ScopedThreadDesktop(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2012086"></a>

## webrtc::ScopedThreadDesktop::~ScopedThreadDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 27 · prototype

```
webrtc::ScopedThreadDesktop::~ScopedThreadDesktop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012087"></a>

## webrtc::ScopedThreadDesktop::ScopedThreadDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 29 · prototype

```
webrtc::ScopedThreadDesktop::ScopedThreadDesktop(const ScopedThreadDesktop &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012088"></a>

## webrtc::ScopedThreadDesktop::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 30 · prototype

```
ScopedThreadDesktop & webrtc::ScopedThreadDesktop::operator =(const ScopedThreadDesktop &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012089"></a>

## webrtc::ScopedThreadDesktop::IsSame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 36 · prototype

```
bool webrtc::ScopedThreadDesktop::IsSame(const Desktop & desktop)
```

Комментарий исходника

```
Returns true if `desktop` has the same desktop name as the currently
assigned desktop (if assigned) or as the initial desktop (if not assigned).
Returns false in any other case including failing Win32 APIs and
uninitialized desktop handles.
```

<a id="sym-2012090"></a>

## webrtc::ScopedThreadDesktop::Revert

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 39 · prototype

```
void webrtc::ScopedThreadDesktop::Revert()
```

Комментарий исходника

```
Reverts the calling thread to use the initial desktop.
```

<a id="sym-2012091"></a>

## webrtc::ScopedThreadDesktop::SetThreadDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/scoped_thread_desktop.h, строка 43 · prototype

```
bool webrtc::ScopedThreadDesktop::SetThreadDesktop(Desktop * desktop)
```

Комментарий исходника

```
Assigns `desktop` to be the calling thread. Returns true if the thread has
been switched to `desktop` successfully. Takes ownership of `desktop`.
```

<a id="sym-2012092"></a>

## WEBRTC_DECLARE_HANDLE

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 20 · prototype

```
WEBRTC_DECLARE_HANDLE(HMONITOR)
```

[Одноимённые определения макроса](macros.md#macro-2032)

<a id="sym-2012093"></a>

## webrtc::HasActiveDisplay

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 33 · prototype

```
bool webrtc::HasActiveDisplay()
```

Комментарий исходника

```
Returns true if the system has at least one active display.
```

<a id="sym-2012094"></a>

## webrtc::GetScreenList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 40 · prototype

```
bool webrtc::GetScreenList(DesktopCapturer::SourceList * screens,std::vector<std::string> * device_names=nullptr)
```

Комментарий исходника

```
Output the list of active screens into `screens`. Returns true if succeeded,
or false if it fails to enumerate the display devices. If the `device_names`
is provided, it will be filled with the DISPLAY_DEVICE.DeviceName in UTF-8
encoding. If this function returns true, consumers can always assume that
`screens`[i] and `device_names`[i] indicate the same monitor on the system.
```

<a id="sym-2012095"></a>

## webrtc::GetHmonitorFromDeviceIndex

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 45 · prototype

```
bool webrtc::GetHmonitorFromDeviceIndex(DesktopCapturer::SourceId device_index,HMONITOR * hmonitor)
```

Комментарий исходника

```
Converts a device index (which are returned by `GetScreenList`) into an
HMONITOR.
```

<a id="sym-2012096"></a>

## webrtc::IsMonitorValid

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 51 · prototype

```
bool webrtc::IsMonitorValid(HMONITOR monitor)
```

Комментарий исходника

```
Returns true if `monitor` represents a valid display
monitor. Consumers should recheck the validity of HMONITORs before use if a
WM_DISPLAYCHANGE message has been received.
```

<a id="sym-2012097"></a>

## webrtc::GetMonitorRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 55 · prototype

```
DesktopRect webrtc::GetMonitorRect(HMONITOR monitor)
```

Комментарий исходника

```
Returns the rect of the monitor identified by `monitor`, relative to the
primary display's top-left. On failure, returns an empty rect.
```

<a id="sym-2012098"></a>

## webrtc::IsScreenValid

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 61 · prototype

```
bool webrtc::IsScreenValid(DesktopCapturer::SourceId screen,std::wstring * device_key)
```

Комментарий исходника

```
Returns true if `screen` is a valid screen. The screen device key is
returned through `device_key` if the screen is valid. The device key can be
used in GetScreenRect to verify the screen matches the previously obtained
id.
```

<a id="sym-2012099"></a>

## webrtc::GetFullscreenRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 65 · prototype

```
DesktopRect webrtc::GetFullscreenRect()
```

Комментарий исходника

```
Get the rect of the entire system in system coordinate system. I.e. the
primary monitor always starts from (0, 0).
```

<a id="sym-2012100"></a>

## webrtc::GetScreenRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capture_utils.h, строка 70 · prototype

```
RTC_EXPORT DesktopRect webrtc::GetScreenRect(DesktopCapturer::SourceId screen,const std::wstring & device_key)
```

Комментарий исходника

```
Get the rect of the screen identified by `screen`, relative to the primary
display's top-left. If the screen device key does not match `device_key`, or
the screen does not exist, or any error happens, an empty rect is returned.
```

<a id="sym-2012101"></a>

## webrtc::ScreenCapturerWinDirectx::IsSupported

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 37 · prototype

```
bool webrtc::ScreenCapturerWinDirectx::IsSupported()
```

Комментарий исходника

```
Whether the system supports DirectX based capturing.
```

<a id="sym-2012102"></a>

## webrtc::ScreenCapturerWinDirectx::RetrieveD3dInfo

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 47 · prototype

```
bool webrtc::ScreenCapturerWinDirectx::RetrieveD3dInfo(D3dInfo * info)
```

Комментарий исходника

```
Returns a most recent D3dInfo composed by
DxgiDuplicatorController::Initialize() function. This function implicitly
calls DxgiDuplicatorController::Initialize() if it has not been
initialized. This function returns false and output parameter is kept
unchanged if DxgiDuplicatorController::Initialize() failed.
The D3dInfo may change based on hardware configuration even without
restarting the hardware and software. Refer to https://goo.gl/OOCppq. So
consumers should not cache the result returned by this function.
```

<a id="sym-2012103"></a>

## webrtc::ScreenCapturerWinDirectx::IsCurrentSessionSupported

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 54 · prototype

```
bool webrtc::ScreenCapturerWinDirectx::IsCurrentSessionSupported()
```

Комментарий исходника

```
Whether current process is running in a Windows session which is supported
by ScreenCapturerWinDirectx.
Usually using ScreenCapturerWinDirectx in unsupported sessions will fail.
But this behavior may vary on different Windows version. So consumers can
always try IsSupported() function.
```

<a id="sym-2012104"></a>

## webrtc::ScreenCapturerWinDirectx::GetScreenListFromDeviceNames

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 62 · prototype

```
bool webrtc::ScreenCapturerWinDirectx::GetScreenListFromDeviceNames(const std::vector<std::string> & device_names,DesktopCapturer::SourceList * screens)
```

Комментарий исходника

```
Maps `device_names` with the result from GetScreenList() and creates a new
SourceList to include only the ones in `device_names`. If this function
returns true, consumers can always assume `device_names`.size() equals to
`screens`->size(), meanwhile `device_names`[i] and `screens`[i] indicate
the same monitor on the system.
Public for test only.
```

<a id="sym-2012105"></a>

## webrtc::ScreenCapturerWinDirectx::GetIndexFromScreenId

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 70 · prototype

```
int webrtc::ScreenCapturerWinDirectx::GetIndexFromScreenId(ScreenId id,const std::vector<std::string> & device_names)
```

Комментарий исходника

```
Maps `id` with the result from GetScreenListFromDeviceNames() and returns
the index of the entity in `device_names`. This function returns -1 if `id`
cannot be found.
Public for test only.
```

<a id="sym-2012106"></a>

## webrtc::ScreenCapturerWinDirectx::ScreenCapturerWinDirectx

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 73 · prototype

```
webrtc::ScreenCapturerWinDirectx::ScreenCapturerWinDirectx()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012107"></a>

## webrtc::ScreenCapturerWinDirectx::ScreenCapturerWinDirectx

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 77 · prototype

```
webrtc::ScreenCapturerWinDirectx::ScreenCapturerWinDirectx(const ScreenCapturerWinDirectx &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012108"></a>

## webrtc::ScreenCapturerWinDirectx::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 78 · prototype

```
ScreenCapturerWinDirectx & webrtc::ScreenCapturerWinDirectx::operator =(const ScreenCapturerWinDirectx &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012109"></a>

## webrtc::ScreenCapturerWinDirectx::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 81 · prototype

```
void webrtc::ScreenCapturerWinDirectx::Start(Callback * callback)
```

Комментарий исходника

```
DesktopCapturer implementation.
```

<a id="sym-2012110"></a>

## webrtc::ScreenCapturerWinDirectx::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 82 · prototype

```
void webrtc::ScreenCapturerWinDirectx::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012111"></a>

## webrtc::ScreenCapturerWinDirectx::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 84 · prototype

```
void webrtc::ScreenCapturerWinDirectx::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012112"></a>

## webrtc::ScreenCapturerWinDirectx::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 85 · prototype

```
bool webrtc::ScreenCapturerWinDirectx::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012113"></a>

## webrtc::ScreenCapturerWinDirectx::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_directx.h, строка 86 · prototype

```
bool webrtc::ScreenCapturerWinDirectx::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012114"></a>

## webrtc::ScreenCapturerWinGdi::ScreenCapturerWinGdi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 34 · prototype

```
webrtc::ScreenCapturerWinGdi::ScreenCapturerWinGdi(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012115"></a>

## webrtc::ScreenCapturerWinGdi::ScreenCapturerWinGdi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 37 · prototype

```
webrtc::ScreenCapturerWinGdi::ScreenCapturerWinGdi(const ScreenCapturerWinGdi &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012116"></a>

## webrtc::ScreenCapturerWinGdi::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 38 · prototype

```
ScreenCapturerWinGdi & webrtc::ScreenCapturerWinGdi::operator =(const ScreenCapturerWinGdi &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012117"></a>

## webrtc::ScreenCapturerWinGdi::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 41 · prototype

```
void webrtc::ScreenCapturerWinGdi::Start(Callback * callback)
```

Комментарий исходника

```
Overridden from ScreenCapturer:
```

<a id="sym-2012118"></a>

## webrtc::ScreenCapturerWinGdi::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 42 · prototype

```
void webrtc::ScreenCapturerWinGdi::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012119"></a>

## webrtc::ScreenCapturerWinGdi::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 44 · prototype

```
void webrtc::ScreenCapturerWinGdi::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012120"></a>

## webrtc::ScreenCapturerWinGdi::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 45 · prototype

```
bool webrtc::ScreenCapturerWinGdi::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012121"></a>

## webrtc::ScreenCapturerWinGdi::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 46 · prototype

```
bool webrtc::ScreenCapturerWinGdi::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012122"></a>

## webrtc::ScreenCapturerWinGdi::PrepareCaptureResources

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 52 · prototype

```
void webrtc::ScreenCapturerWinGdi::PrepareCaptureResources()
```

Комментарий исходника

```
Make sure that the device contexts match the screen configuration.
```

<a id="sym-2012123"></a>

## webrtc::ScreenCapturerWinGdi::CaptureImage

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 56 · prototype

```
bool webrtc::ScreenCapturerWinGdi::CaptureImage()
```

Комментарий исходника

```
Captures the current screen contents into the current buffer. Returns true
if succeeded.
```

<a id="sym-2012124"></a>

## webrtc::ScreenCapturerWinGdi::CaptureCursor

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_gdi.h, строка 59 · prototype

```
void webrtc::ScreenCapturerWinGdi::CaptureCursor()
```

Комментарий исходника

```
Capture the current cursor shape.
```

<a id="sym-2012125"></a>

## webrtc::ScreenCapturerWinMagnifier::ScreenCapturerWinMagnifier

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 41 · prototype

```
webrtc::ScreenCapturerWinMagnifier::ScreenCapturerWinMagnifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012126"></a>

## webrtc::ScreenCapturerWinMagnifier::ScreenCapturerWinMagnifier

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 44 · prototype

```
webrtc::ScreenCapturerWinMagnifier::ScreenCapturerWinMagnifier(const ScreenCapturerWinMagnifier &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012127"></a>

## webrtc::ScreenCapturerWinMagnifier::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 45 · prototype

```
ScreenCapturerWinMagnifier & webrtc::ScreenCapturerWinMagnifier::operator =(const ScreenCapturerWinMagnifier &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012128"></a>

## webrtc::ScreenCapturerWinMagnifier::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 49 · prototype

```
void webrtc::ScreenCapturerWinMagnifier::Start(Callback * callback)
```

Комментарий исходника

```
Overridden from ScreenCapturer:
```

<a id="sym-2012129"></a>

## webrtc::ScreenCapturerWinMagnifier::SetSharedMemoryFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 50 · prototype

```
void webrtc::ScreenCapturerWinMagnifier::SetSharedMemoryFactory(std::unique_ptr<SharedMemoryFactory> shared_memory_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012130"></a>

## webrtc::ScreenCapturerWinMagnifier::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 52 · prototype

```
void webrtc::ScreenCapturerWinMagnifier::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012131"></a>

## webrtc::ScreenCapturerWinMagnifier::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 53 · prototype

```
bool webrtc::ScreenCapturerWinMagnifier::GetSourceList(SourceList * screens)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012132"></a>

## webrtc::ScreenCapturerWinMagnifier::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 54 · prototype

```
bool webrtc::ScreenCapturerWinMagnifier::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012133"></a>

## webrtc::ScreenCapturerWinMagnifier::SetExcludedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 55 · prototype

```
void webrtc::ScreenCapturerWinMagnifier::SetExcludedWindow(WindowId window)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012134"></a>

## webrtc::ScreenCapturerWinMagnifier::OnMagImageScalingCallback

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 77 · prototype

```
BOOL WINAPI webrtc::ScreenCapturerWinMagnifier::OnMagImageScalingCallback(HWND hwnd,void * srcdata,MAGIMAGEHEADER srcheader,void * destdata,MAGIMAGEHEADER destheader,RECT unclipped,RECT clipped,HRGN dirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012135"></a>

## webrtc::ScreenCapturerWinMagnifier::CaptureImage

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 92 · prototype

```
bool webrtc::ScreenCapturerWinMagnifier::CaptureImage(const DesktopRect & rect)
```

Комментарий исходника

```
Captures the screen within `rect` in the desktop coordinates. Returns true
if succeeded.
It can only capture the primary screen for now. The magnification library
crashes under some screen configurations (e.g. secondary screen on top of
primary screen) if it tries to capture a non-primary screen. The caller
must make sure not calling it on non-primary screens.
```

<a id="sym-2012136"></a>

## webrtc::ScreenCapturerWinMagnifier::InitializeMagnifier

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 96 · prototype

```
bool webrtc::ScreenCapturerWinMagnifier::InitializeMagnifier()
```

Комментарий исходника

```
Helper method for setting up the magnifier control. Returns true if
succeeded.
```

<a id="sym-2012137"></a>

## webrtc::ScreenCapturerWinMagnifier::OnCaptured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 99 · prototype

```
void webrtc::ScreenCapturerWinMagnifier::OnCaptured(void * data,const MAGIMAGEHEADER & header)
```

Комментарий исходника

```
Called by OnMagImageScalingCallback to output captured data.
```

<a id="sym-2012138"></a>

## webrtc::ScreenCapturerWinMagnifier::CreateCurrentFrameIfNecessary

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/screen_capturer_win_magnifier.h, строка 102 · prototype

```
void webrtc::ScreenCapturerWinMagnifier::CreateCurrentFrameIfNecessary(const DesktopSize & size)
```

Комментарий исходника

```
Makes sure the current frame exists and matches `size`.
```

<a id="sym-2012139"></a>

## webrtc::SelectedWindowContext::SelectedWindowContext

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/selected_window_context.h, строка 23 · prototype

```
webrtc::SelectedWindowContext::SelectedWindowContext(HWND selected_window,DesktopRect selected_window_rect,WindowCaptureHelperWin * window_capture_helper)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012140"></a>

## webrtc::SelectedWindowContext::IsSelectedWindowValid

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/selected_window_context.h, строка 27 · prototype

```
bool webrtc::SelectedWindowContext::IsSelectedWindowValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012141"></a>

## webrtc::SelectedWindowContext::IsWindowOwnedBySelectedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/selected_window_context.h, строка 29 · prototype

```
bool webrtc::SelectedWindowContext::IsWindowOwnedBySelectedWindow(HWND hwnd) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012142"></a>

## webrtc::SelectedWindowContext::IsWindowOverlappingSelectedWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/selected_window_context.h, строка 30 · prototype

```
bool webrtc::SelectedWindowContext::IsWindowOverlappingSelectedWindow(HWND hwnd) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012143"></a>

## webrtc::SelectedWindowContext::selected_window

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/selected_window_context.h, строка 32 · prototype

```
HWND webrtc::SelectedWindowContext::selected_window() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012144"></a>

## webrtc::SelectedWindowContext::window_capture_helper

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/selected_window_context.h, строка 33 · prototype

```
WindowCaptureHelperWin * webrtc::SelectedWindowContext::window_capture_helper() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012145"></a>

## webrtc::CreateTestWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/test_support/test_window.h, строка 34 · prototype

```
WindowInfo webrtc::CreateTestWindow(const WCHAR * window_title,int height=0,int width=0,LONG extended_styles=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012146"></a>

## webrtc::ResizeTestWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/test_support/test_window.h, строка 39 · prototype

```
void webrtc::ResizeTestWindow(HWND hwnd,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012147"></a>

## webrtc::MoveTestWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/test_support/test_window.h, строка 41 · prototype

```
void webrtc::MoveTestWindow(HWND hwnd,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012148"></a>

## webrtc::MinimizeTestWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/test_support/test_window.h, строка 43 · prototype

```
void webrtc::MinimizeTestWindow(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012149"></a>

## webrtc::UnminimizeTestWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/test_support/test_window.h, строка 45 · prototype

```
void webrtc::UnminimizeTestWindow(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012150"></a>

## webrtc::DestroyTestWindow

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/test_support/test_window.h, строка 47 · prototype

```
void webrtc::DestroyTestWindow(WindowInfo info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012151"></a>

## webrtc::WgcCaptureSession::WgcCaptureSession

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 30 · prototype

```
webrtc::WgcCaptureSession::WgcCaptureSession(Microsoft::WRL::ComPtr<ID3D11Device> d3d11_device,Microsoft::WRL::ComPtr<ABI::Windows::Graphics::Capture::IGraphicsCaptureItem> item,ABI::Windows::Graphics::SizeInt32 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012152"></a>

## webrtc::WgcCaptureSession::WgcCaptureSession

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 37 · prototype

```
webrtc::WgcCaptureSession::WgcCaptureSession(const WgcCaptureSession &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012153"></a>

## webrtc::WgcCaptureSession::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 38 · prototype

```
WgcCaptureSession & webrtc::WgcCaptureSession::operator =(const WgcCaptureSession &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012154"></a>

## webrtc::WgcCaptureSession::~WgcCaptureSession

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 40 · prototype

```
webrtc::WgcCaptureSession::~WgcCaptureSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012155"></a>

## webrtc::WgcCaptureSession::StartCapture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 42 · prototype

```
HRESULT webrtc::WgcCaptureSession::StartCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012156"></a>

## webrtc::WgcCaptureSession::GetFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 45 · prototype

```
HRESULT webrtc::WgcCaptureSession::GetFrame(std::unique_ptr<DesktopFrame> * output_frame)
```

Комментарий исходника

```
Returns a frame from the frame pool, if any are present.
```

<a id="sym-2012157"></a>

## webrtc::WgcCaptureSession::IsCaptureStarted

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 47 · function

```
bool webrtc::WgcCaptureSession::IsCaptureStarted() const
```

AST · строки 47–50

```
48 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
49 Возвращает is_capture_started_
```

<a id="sym-2012158"></a>

## webrtc::WgcCaptureSession::CreateMappedTexture

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 64 · prototype

```
HRESULT webrtc::WgcCaptureSession::CreateMappedTexture(Microsoft::WRL::ComPtr<ID3D11Texture2D> src_texture,UINT width=0,UINT height=0)
```

Комментарий исходника

```
Initializes `mapped_texture_` with the properties of the `src_texture`,
overrides the values of some necessary properties like the
D3D11_CPU_ACCESS_READ flag. Also has optional parameters for what size
`mapped_texture_` should be, if they aren't provided we will use the size
of `src_texture`.
```

<a id="sym-2012159"></a>

## webrtc::WgcCaptureSession::OnItemClosed

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 70 · prototype

```
HRESULT webrtc::WgcCaptureSession::OnItemClosed(ABI::Windows::Graphics::Capture::IGraphicsCaptureItem * sender,IInspectable * event_args)
```

Комментарий исходника

```
Event handler for `item_`'s Closed event.
```

<a id="sym-2012160"></a>

## webrtc::WgcCaptureSession::OnFrameArrived

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 75 · prototype

```
HRESULT webrtc::WgcCaptureSession::OnFrameArrived(ABI::Windows::Graphics::Capture::IDirect3D11CaptureFramePool * sender,IInspectable * event_args)
```

Комментарий исходника

```
Event handler for `frame_pool_`'s FrameArrived event.
```

<a id="sym-2012161"></a>

## webrtc::WgcCaptureSession::RemoveEventHandlers

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_session.h, строка 79 · prototype

```
void webrtc::WgcCaptureSession::RemoveEventHandlers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012162"></a>

## webrtc::WgcCaptureSource::WgcCaptureSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 32 · prototype

```
webrtc::WgcCaptureSource::WgcCaptureSource(DesktopCapturer::SourceId source_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012163"></a>

## webrtc::WgcCaptureSource::~WgcCaptureSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 33 · prototype

```
webrtc::WgcCaptureSource::~WgcCaptureSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012164"></a>

## webrtc::WgcCaptureSource::GetTopLeft

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 35 · prototype

```
DesktopVector webrtc::WgcCaptureSource::GetTopLeft()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012165"></a>

## webrtc::WgcCaptureSource::IsCapturable

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 36 · prototype

```
bool webrtc::WgcCaptureSource::IsCapturable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012166"></a>

## webrtc::WgcCaptureSource::FocusOnSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 37 · prototype

```
bool webrtc::WgcCaptureSource::FocusOnSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012167"></a>

## webrtc::WgcCaptureSource::GetSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 38 · prototype

```
ABI::Windows::Graphics::SizeInt32 webrtc::WgcCaptureSource::GetSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012168"></a>

## webrtc::WgcCaptureSource::GetCaptureItem

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 39 · prototype

```
HRESULT webrtc::WgcCaptureSource::GetCaptureItem(Microsoft::WRL::ComPtr<ABI::Windows::Graphics::Capture::IGraphicsCaptureItem> * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012169"></a>

## webrtc::WgcCaptureSource::GetSourceId

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 42 · function

```
DesktopCapturer::SourceId webrtc::WgcCaptureSource::GetSourceId()
```

AST · строки 42–42

```
42 Возвращает source_id_
```

<a id="sym-2012170"></a>

## webrtc::WgcCaptureSource::CreateCaptureItem

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 45 · prototype

```
HRESULT webrtc::WgcCaptureSource::CreateCaptureItem(Microsoft::WRL::ComPtr<ABI::Windows::Graphics::Capture::IGraphicsCaptureItem> * result)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012171"></a>

## webrtc::WgcCaptureSourceFactory::~WgcCaptureSourceFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 57 · prototype

```
webrtc::WgcCaptureSourceFactory::~WgcCaptureSourceFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012172"></a>

## webrtc::WgcCaptureSourceFactory::CreateCaptureSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 59 · prototype

```
std::unique_ptr<WgcCaptureSource> webrtc::WgcCaptureSourceFactory::CreateCaptureSource(DesktopCapturer::SourceId)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012173"></a>

## webrtc::WgcWindowSourceFactory::WgcWindowSourceFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 65 · prototype

```
webrtc::WgcWindowSourceFactory::WgcWindowSourceFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012174"></a>

## webrtc::WgcWindowSourceFactory::WgcWindowSourceFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 68 · prototype

```
webrtc::WgcWindowSourceFactory::WgcWindowSourceFactory(const WgcWindowSourceFactory &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012175"></a>

## webrtc::WgcWindowSourceFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 69 · prototype

```
WgcWindowSourceFactory & webrtc::WgcWindowSourceFactory::operator =(const WgcWindowSourceFactory &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012176"></a>

## webrtc::WgcWindowSourceFactory::CreateCaptureSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 73 · prototype

```
std::unique_ptr<WgcCaptureSource> webrtc::WgcWindowSourceFactory::CreateCaptureSource(DesktopCapturer::SourceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012177"></a>

## webrtc::WgcScreenSourceFactory::WgcScreenSourceFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 79 · prototype

```
webrtc::WgcScreenSourceFactory::WgcScreenSourceFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012178"></a>

## webrtc::WgcScreenSourceFactory::WgcScreenSourceFactory

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 81 · prototype

```
webrtc::WgcScreenSourceFactory::WgcScreenSourceFactory(const WgcScreenSourceFactory &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012179"></a>

## webrtc::WgcScreenSourceFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 82 · prototype

```
WgcScreenSourceFactory & webrtc::WgcScreenSourceFactory::operator =(const WgcScreenSourceFactory &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012180"></a>

## webrtc::WgcScreenSourceFactory::CreateCaptureSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 86 · prototype

```
std::unique_ptr<WgcCaptureSource> webrtc::WgcScreenSourceFactory::CreateCaptureSource(DesktopCapturer::SourceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012181"></a>

## webrtc::WgcWindowSource::WgcWindowSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 93 · prototype

```
webrtc::WgcWindowSource::WgcWindowSource(DesktopCapturer::SourceId source_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012182"></a>

## webrtc::WgcWindowSource::WgcWindowSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 95 · prototype

```
webrtc::WgcWindowSource::WgcWindowSource(const WgcWindowSource &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012183"></a>

## webrtc::WgcWindowSource::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 96 · prototype

```
WgcWindowSource & webrtc::WgcWindowSource::operator =(const WgcWindowSource &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012184"></a>

## webrtc::WgcWindowSource::GetTopLeft

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 100 · prototype

```
DesktopVector webrtc::WgcWindowSource::GetTopLeft()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012185"></a>

## webrtc::WgcWindowSource::GetSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 101 · prototype

```
ABI::Windows::Graphics::SizeInt32 webrtc::WgcWindowSource::GetSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012186"></a>

## webrtc::WgcWindowSource::IsCapturable

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 102 · prototype

```
bool webrtc::WgcWindowSource::IsCapturable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012187"></a>

## webrtc::WgcWindowSource::FocusOnSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 103 · prototype

```
bool webrtc::WgcWindowSource::FocusOnSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012188"></a>

## webrtc::WgcWindowSource::CreateCaptureItem

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 106 · prototype

```
HRESULT webrtc::WgcWindowSource::CreateCaptureItem(Microsoft::WRL::ComPtr<ABI::Windows::Graphics::Capture::IGraphicsCaptureItem> * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012189"></a>

## webrtc::WgcScreenSource::WgcScreenSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 115 · prototype

```
webrtc::WgcScreenSource::WgcScreenSource(DesktopCapturer::SourceId source_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012190"></a>

## webrtc::WgcScreenSource::WgcScreenSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 117 · prototype

```
webrtc::WgcScreenSource::WgcScreenSource(const WgcScreenSource &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012191"></a>

## webrtc::WgcScreenSource::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 118 · prototype

```
WgcScreenSource & webrtc::WgcScreenSource::operator =(const WgcScreenSource &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012192"></a>

## webrtc::WgcScreenSource::GetTopLeft

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 122 · prototype

```
DesktopVector webrtc::WgcScreenSource::GetTopLeft()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012193"></a>

## webrtc::WgcScreenSource::GetSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 123 · prototype

```
ABI::Windows::Graphics::SizeInt32 webrtc::WgcScreenSource::GetSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012194"></a>

## webrtc::WgcScreenSource::IsCapturable

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 124 · prototype

```
bool webrtc::WgcScreenSource::IsCapturable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012195"></a>

## webrtc::WgcScreenSource::CreateCaptureItem

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capture_source.h, строка 127 · prototype

```
HRESULT webrtc::WgcScreenSource::CreateCaptureItem(Microsoft::WRL::ComPtr<ABI::Windows::Graphics::Capture::IGraphicsCaptureItem> * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012196"></a>

## webrtc::IsWgcSupported

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 31 · prototype

```
bool webrtc::IsWgcSupported(CaptureType capture_type)
```

Комментарий исходника

```
Checks if the WGC API is present and supported on the system.
```

<a id="sym-2012197"></a>

## webrtc::SourceEnumerator::~SourceEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 38 · prototype

```
webrtc::SourceEnumerator::~SourceEnumerator()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012198"></a>

## webrtc::SourceEnumerator::FindAllSources

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 40 · prototype

```
bool webrtc::SourceEnumerator::FindAllSources(DesktopCapturer::SourceList * sources)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012199"></a>

## webrtc::WindowEnumerator::WindowEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 45 · function

```
webrtc::WindowEnumerator::WindowEnumerator(bool enumerate_current_process_windows)
```

AST · строки 45–46

```
46 Инициализирует — : enumerate_current_process_windows_(enumerate_current_process_windows)
46 Пустое тело функции.
```

<a id="sym-2012200"></a>

## webrtc::WindowEnumerator::WindowEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 48 · prototype

```
webrtc::WindowEnumerator::WindowEnumerator(const WindowEnumerator &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012201"></a>

## webrtc::WindowEnumerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 49 · prototype

```
WindowEnumerator & webrtc::WindowEnumerator::operator =(const WindowEnumerator &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012202"></a>

## webrtc::WindowEnumerator::~WindowEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 51 · prototype

```
webrtc::WindowEnumerator::~WindowEnumerator()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012203"></a>

## webrtc::WindowEnumerator::FindAllSources

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 53 · function

```
bool webrtc::WindowEnumerator::FindAllSources(DesktopCapturer::SourceList * sources)
```

Возвращает результат window_capture_helper_.EnumerateCapturableWindows с аргументами  sources, enumerate_current_process_windows_, WS_EX_TOOLWINDOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–58

```
56 Возвращает window_capture_helper_.EnumerateCapturableWindows( sources, enumerate_current_process_windows_, WS_EX_TOOLWINDOW)
```

<a id="sym-2012204"></a>

## webrtc::ScreenEnumerator::ScreenEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 67 · prototype

```
webrtc::ScreenEnumerator::ScreenEnumerator()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012205"></a>

## webrtc::ScreenEnumerator::ScreenEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 69 · prototype

```
webrtc::ScreenEnumerator::ScreenEnumerator(const ScreenEnumerator &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012206"></a>

## webrtc::ScreenEnumerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 70 · prototype

```
ScreenEnumerator & webrtc::ScreenEnumerator::operator =(const ScreenEnumerator &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012207"></a>

## webrtc::ScreenEnumerator::~ScreenEnumerator

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 72 · prototype

```
webrtc::ScreenEnumerator::~ScreenEnumerator()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012208"></a>

## webrtc::ScreenEnumerator::FindAllSources

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 74 · function

```
bool webrtc::ScreenEnumerator::FindAllSources(DesktopCapturer::SourceList * sources)
```

Возвращает результат webrtc::GetScreenList с аргументами sources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает webrtc::GetScreenList(sources)
```

<a id="sym-2012209"></a>

## webrtc::WgcCapturerWin::WgcCapturerWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 86 · prototype

```
webrtc::WgcCapturerWin::WgcCapturerWin(std::unique_ptr<WgcCaptureSourceFactory> source_factory,std::unique_ptr<SourceEnumerator> source_enumerator,bool allow_delayed_capturable_check)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012210"></a>

## webrtc::WgcCapturerWin::WgcCapturerWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 90 · prototype

```
webrtc::WgcCapturerWin::WgcCapturerWin(const WgcCapturerWin &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012211"></a>

## webrtc::WgcCapturerWin::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 91 · prototype

```
WgcCapturerWin & webrtc::WgcCapturerWin::operator =(const WgcCapturerWin &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012212"></a>

## webrtc::WgcCapturerWin::CreateRawWindowCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 95 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::WgcCapturerWin::CreateRawWindowCapturer(const DesktopCaptureOptions & options,bool allow_delayed_capturable_check=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012213"></a>

## webrtc::WgcCapturerWin::CreateRawScreenCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 99 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::WgcCapturerWin::CreateRawScreenCapturer(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012214"></a>

## webrtc::WgcCapturerWin::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 103 · prototype

```
bool webrtc::WgcCapturerWin::GetSourceList(SourceList * sources)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2012215"></a>

## webrtc::WgcCapturerWin::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 104 · prototype

```
bool webrtc::WgcCapturerWin::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012216"></a>

## webrtc::WgcCapturerWin::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 105 · prototype

```
bool webrtc::WgcCapturerWin::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012217"></a>

## webrtc::WgcCapturerWin::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 106 · prototype

```
void webrtc::WgcCapturerWin::Start(Callback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012218"></a>

## webrtc::WgcCapturerWin::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 107 · prototype

```
void webrtc::WgcCapturerWin::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012219"></a>

## webrtc::WgcCapturerWin::IsSourceBeingCaptured

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_capturer_win.h, строка 110 · prototype

```
bool webrtc::WgcCapturerWin::IsSourceBeingCaptured(SourceId id)
```

Комментарий исходника

```
Used in WgcCapturerTests.
```

<a id="sym-2012220"></a>

## webrtc::WgcDesktopFrame::WgcDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_desktop_frame.h, строка 31 · prototype

```
webrtc::WgcDesktopFrame::WgcDesktopFrame(DesktopSize size,int stride,std::vector<uint8_t> && image_data)
```

Комментарий исходника

```
WgcDesktopFrame receives an rvalue reference to the `image_data` vector
so that it can take ownership of it (and avoid a copy).
```

<a id="sym-2012221"></a>

## webrtc::WgcDesktopFrame::WgcDesktopFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_desktop_frame.h, строка 35 · prototype

```
webrtc::WgcDesktopFrame::WgcDesktopFrame(const WgcDesktopFrame &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012222"></a>

## webrtc::WgcDesktopFrame::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/wgc_desktop_frame.h, строка 36 · prototype

```
WgcDesktopFrame & webrtc::WgcDesktopFrame::operator =(const WgcDesktopFrame &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012223"></a>

## webrtc::GetWindowRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 26 · prototype

```
bool webrtc::GetWindowRect(HWND window,DesktopRect * result)
```

Комментарий исходника

```
Outputs the window rect. The returned DesktopRect is in system coordinates,
i.e. the primary monitor on the system always starts from (0, 0). This
function returns false if native APIs fail.
```

<a id="sym-2012224"></a>

## webrtc::GetCroppedWindowRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 45 · prototype

```
bool webrtc::GetCroppedWindowRect(HWND window,bool avoid_cropping_border,DesktopRect * cropped_rect,DesktopRect * original_rect)
```

Комментарий исходника

```
Outputs the window rect, with the left/right/bottom frame border cropped if
the window is maximized or has a transparent resize border.
`avoid_cropping_border` may be set to true to avoid cropping the visible
border when cropping any resize border.
`cropped_rect` is the cropped rect relative to the
desktop. `original_rect` is the original rect returned from GetWindowRect.
Returns true if all API calls succeeded. The returned DesktopRect is in
system coordinates, i.e. the primary monitor on the system always starts from
(0, 0). `original_rect` can be nullptr.

TODO(zijiehe): Move this function to CroppingWindowCapturerWin after it has
been removed from MouseCursorMonitorWin.
This function should only be used by CroppingWindowCapturerWin. Instead a
DesktopRect CropWindowRect(const DesktopRect& rect)
should be added as a utility function to help CroppingWindowCapturerWin and
WindowCapturerWinGdi to crop out the borders or shadow according to their
scenarios. But this function is too generic and easy to be misused.
```

<a id="sym-2012225"></a>

## webrtc::GetWindowContentRect

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 55 · prototype

```
bool webrtc::GetWindowContentRect(HWND window,DesktopRect * result)
```

Комментарий исходника

```
Retrieves the rectangle of the content area of `window`. Usually it contains
title bar and window client area, but borders or shadow are excluded. The
returned DesktopRect is in system coordinates, i.e. the primary monitor on
the system always starts from (0, 0). This function returns false if native
APIs fail.
```

<a id="sym-2012226"></a>

## webrtc::GetWindowRegionTypeWithBoundary

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 59 · prototype

```
int webrtc::GetWindowRegionTypeWithBoundary(HWND window,DesktopRect * result)
```

Комментарий исходника

```
Returns the region type of the `window` and fill `rect` with the region of
`window` if region type is SIMPLEREGION.
```

<a id="sym-2012227"></a>

## webrtc::GetDcSize

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 63 · prototype

```
bool webrtc::GetDcSize(HDC hdc,DesktopSize * size)
```

Комментарий исходника

```
Retrieves the size of the `hdc`. This function returns false if native APIs
fail.
```

<a id="sym-2012228"></a>

## webrtc::IsWindowMaximized

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 67 · prototype

```
bool webrtc::IsWindowMaximized(HWND window,bool * result)
```

Комментарий исходника

```
Retrieves whether the `window` is maximized and stores in `result`. This
function returns false if native APIs fail.
```

<a id="sym-2012229"></a>

## webrtc::IsWindowValidAndVisible

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 71 · prototype

```
bool webrtc::IsWindowValidAndVisible(HWND window)
```

Комментарий исходника

```
Checks that the HWND is for a valid window, that window's visibility state is
visible, and that it is not minimized.
```

<a id="sym-2012230"></a>

## webrtc::IsWindowResponding

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 74 · prototype

```
bool webrtc::IsWindowResponding(HWND window)
```

Комментарий исходника

```
Checks if a window responds to a message within 50ms.
```

<a id="sym-2012231"></a>

## webrtc::GetWindowList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 92 · prototype

```
bool webrtc::GetWindowList(int flags,DesktopCapturer::SourceList * windows,LONG ex_style_filters=0)
```

Комментарий исходника

```
Retrieves the list of top-level windows on the screen.
Some windows will be ignored:
- Those that are invisible or minimized.
- Program Manager & Start menu.
- [with kIgnoreUntitled] windows with no title.
- [with kIgnoreUnresponsive] windows that are unresponsive.
- [with kIgnoreCurrentProcessWindows] windows owned by the current process.
- Any windows with extended styles that match `ex_style_filters`.
Returns false if native APIs failed.
```

<a id="sym-2012232"></a>

## webrtc::WindowCaptureHelperWin::WindowCaptureHelperWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 103 · prototype

```
webrtc::WindowCaptureHelperWin::WindowCaptureHelperWin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012233"></a>

## webrtc::WindowCaptureHelperWin::~WindowCaptureHelperWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 104 · prototype

```
webrtc::WindowCaptureHelperWin::~WindowCaptureHelperWin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012234"></a>

## webrtc::WindowCaptureHelperWin::WindowCaptureHelperWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 106 · prototype

```
webrtc::WindowCaptureHelperWin::WindowCaptureHelperWin(const WindowCaptureHelperWin &)
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012235"></a>

## webrtc::WindowCaptureHelperWin::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 107 · prototype

```
WindowCaptureHelperWin & webrtc::WindowCaptureHelperWin::operator =(const WindowCaptureHelperWin &)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012236"></a>

## webrtc::WindowCaptureHelperWin::IsAeroEnabled

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 109 · prototype

```
bool webrtc::WindowCaptureHelperWin::IsAeroEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012237"></a>

## webrtc::WindowCaptureHelperWin::IsWindowChromeNotification

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 110 · prototype

```
bool webrtc::WindowCaptureHelperWin::IsWindowChromeNotification(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012238"></a>

## webrtc::WindowCaptureHelperWin::AreWindowsOverlapping

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 111 · prototype

```
bool webrtc::WindowCaptureHelperWin::AreWindowsOverlapping(HWND hwnd,HWND selected_hwnd,const DesktopRect & selected_window_rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012239"></a>

## webrtc::WindowCaptureHelperWin::IsWindowOnCurrentDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 114 · prototype

```
bool webrtc::WindowCaptureHelperWin::IsWindowOnCurrentDesktop(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012240"></a>

## webrtc::WindowCaptureHelperWin::IsWindowVisibleOnCurrentDesktop

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 115 · prototype

```
bool webrtc::WindowCaptureHelperWin::IsWindowVisibleOnCurrentDesktop(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012241"></a>

## webrtc::WindowCaptureHelperWin::IsWindowCloaked

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 116 · prototype

```
bool webrtc::WindowCaptureHelperWin::IsWindowCloaked(HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012242"></a>

## webrtc::WindowCaptureHelperWin::EnumerateCapturableWindows

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capture_utils.h, строка 121 · prototype

```
bool webrtc::WindowCaptureHelperWin::EnumerateCapturableWindows(DesktopCapturer::SourceList * results,bool enumerate_current_process_windows,LONG ex_style_filters=0)
```

Комментарий исходника

```
The optional `ex_style_filters` parameter allows callers to provide
extended window styles (e.g. WS_EX_TOOLWINDOW) and prevent windows that
match from being included in `results`.
```

<a id="sym-2012243"></a>

## webrtc::WindowCapturerWinGdi::WindowCapturerWinGdi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 27 · prototype

```
webrtc::WindowCapturerWinGdi::WindowCapturerWinGdi(bool enumerate_current_process_windows)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012244"></a>

## webrtc::WindowCapturerWinGdi::WindowCapturerWinGdi

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 30 · prototype

```
webrtc::WindowCapturerWinGdi::WindowCapturerWinGdi(const WindowCapturerWinGdi &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012245"></a>

## webrtc::WindowCapturerWinGdi::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 31 · prototype

```
WindowCapturerWinGdi & webrtc::WindowCapturerWinGdi::operator =(const WindowCapturerWinGdi &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012246"></a>

## webrtc::WindowCapturerWinGdi::CreateRawWindowCapturer

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 35 · prototype

```
std::unique_ptr<DesktopCapturer> webrtc::WindowCapturerWinGdi::CreateRawWindowCapturer(const DesktopCaptureOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012247"></a>

## webrtc::WindowCapturerWinGdi::Start

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 39 · prototype

```
void webrtc::WindowCapturerWinGdi::Start(Callback * callback)
```

Комментарий исходника

```
DesktopCapturer interface.
```

<a id="sym-2012248"></a>

## webrtc::WindowCapturerWinGdi::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 40 · prototype

```
void webrtc::WindowCapturerWinGdi::CaptureFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012249"></a>

## webrtc::WindowCapturerWinGdi::GetSourceList

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 41 · prototype

```
bool webrtc::WindowCapturerWinGdi::GetSourceList(SourceList * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012250"></a>

## webrtc::WindowCapturerWinGdi::SelectSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 42 · prototype

```
bool webrtc::WindowCapturerWinGdi::SelectSource(SourceId id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012251"></a>

## webrtc::WindowCapturerWinGdi::FocusOnSelectedSource

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 43 · prototype

```
bool webrtc::WindowCapturerWinGdi::FocusOnSelectedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012252"></a>

## webrtc::WindowCapturerWinGdi::IsOccluded

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 44 · prototype

```
bool webrtc::WindowCapturerWinGdi::IsOccluded(const DesktopVector & pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012253"></a>

## webrtc::WindowCapturerWinGdi::CaptureFrame

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/win/window_capturer_win_gdi.h, строка 52 · prototype

```
CaptureResults webrtc::WindowCapturerWinGdi::CaptureFrame(bool capture_owned_windows)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012254"></a>

## webrtc::WindowFinder::WindowFinder

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 33 · prototype

```
webrtc::WindowFinder::WindowFinder()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012255"></a>

## webrtc::WindowFinder::~WindowFinder

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 34 · prototype

```
webrtc::WindowFinder::~WindowFinder()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012256"></a>

## webrtc::WindowFinder::GetWindowUnderPoint

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 41 · prototype

```
WindowId webrtc::WindowFinder::GetWindowUnderPoint(DesktopVector point)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012257"></a>

## webrtc::WindowFinder::Options::Options

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 44 · prototype

```
webrtc::WindowFinder::Options::Options()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012258"></a>

## webrtc::WindowFinder::Options::~Options

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 45 · prototype

```
webrtc::WindowFinder::Options::~Options()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012259"></a>

## webrtc::WindowFinder::Options::Options

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 46 · prototype

```
webrtc::WindowFinder::Options::Options(const Options & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012260"></a>

## webrtc::WindowFinder::Options::Options

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 47 · prototype

```
webrtc::WindowFinder::Options::Options(Options && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012261"></a>

## webrtc::WindowFinder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder.h, строка 60 · prototype

```
std::unique_ptr<WindowFinder> webrtc::WindowFinder::Create(const Options & options)
```

Комментарий исходника

```
Creates a platform-independent WindowFinder implementation. This function
returns nullptr if `options` does not contain enough information or
WindowFinder does not support current platform.
```

<a id="sym-2012262"></a>

## webrtc::WindowFinderMac::WindowFinderMac

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder_mac.h, строка 24 · prototype

```
webrtc::WindowFinderMac::WindowFinderMac(rtc::scoped_refptr<DesktopConfigurationMonitor> configuration_monitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012263"></a>

## webrtc::WindowFinderMac::GetWindowUnderPoint

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder_mac.h, строка 29 · prototype

```
WindowId webrtc::WindowFinderMac::GetWindowUnderPoint(DesktopVector point)
```

Комментарий исходника

```
WindowFinder implementation.
```

<a id="sym-2012264"></a>

## webrtc::WindowFinderWin::WindowFinderWin

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder_win.h, строка 21 · prototype

```
webrtc::WindowFinderWin::WindowFinderWin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012265"></a>

## webrtc::WindowFinderWin::GetWindowUnderPoint

Source/ThirdParty/WebRTC/5414/Include/modules/desktop_capture/window_finder_win.h, строка 25 · prototype

```
WindowId webrtc::WindowFinderWin::GetWindowUnderPoint(DesktopVector point)
```

Комментарий исходника

```
WindowFinder implementation.
```

<a id="sym-2012266"></a>

## webrtc::CallStatsObserver::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 25 · prototype

```
void webrtc::CallStatsObserver::OnRttUpdate(int64_t avg_rtt_ms,int64_t max_rtt_ms)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012267"></a>

## webrtc::CallStatsObserver::~CallStatsObserver

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 27 · function

```
webrtc::CallStatsObserver::~CallStatsObserver()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2012268"></a>

## webrtc::NackSender::SendNack

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 37 · prototype

```
void webrtc::NackSender::SendNack(const std::vector<uint16_t> & sequence_numbers,bool buffering_allowed)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012269"></a>

## webrtc::NackSender::~NackSender

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 41 · function

```
webrtc::NackSender::~NackSender()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-2012270"></a>

## webrtc::KeyFrameRequestSender::RequestKeyFrame

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 47 · prototype

```
void webrtc::KeyFrameRequestSender::RequestKeyFrame()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012271"></a>

## webrtc::KeyFrameRequestSender::~KeyFrameRequestSender

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 50 · function

```
webrtc::KeyFrameRequestSender::~KeyFrameRequestSender()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-2012272"></a>

## webrtc::LossNotificationSender::~LossNotificationSender

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 56 · function

```
webrtc::LossNotificationSender::~LossNotificationSender()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-2012273"></a>

## webrtc::LossNotificationSender::SendLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types.h, строка 58 · prototype

```
void webrtc::LossNotificationSender::SendLossNotification(uint16_t last_decoded_seq_num,uint16_t last_received_seq_num,bool decodability_flag,bool buffering_allowed)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012274"></a>

## webrtc::IsNewer

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 21 · function

```
bool webrtc::IsNewer(U value,U prev_value)
```

AST · строки 21–35

```
22 Операция — static_assert(!std::numeric_limits<U>::is_signed, "U must be unsigned");
25 Объявляет — constexpr U kBreakpoint = (std::numeric_limits<U>::max() >> 1) + 1;
30 Если (value - prev_value == kBreakpoint)
31   Возвращает value > prev_value
33 Возвращает value != prev_value && static_cast<U>(value - prev_value) < kBreakpoint
```

<a id="sym-2012275"></a>

## webrtc::Unwrapper::UnwrapWithoutUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 48 · function

```
int64_t webrtc::Unwrapper::UnwrapWithoutUpdate(U value) const
```

AST · строки 48–67

```
49 Если (!last_value_)
50   Возвращает value
52 Объявляет — constexpr int64_t kMaxPlusOne = static_cast<int64_t>(std::numeric_limits<U>::max()) + 1;
55 Объявляет — U cropped_last = static_cast<U>(*last_value_);
56 Объявляет — int64_t delta = value - cropped_last;
57 Если (IsNewer(value, cropped_last))
58   Если (delta < 0)
59     Обновляет delta операцией += с kMaxPlusOne
60 Иначе
60   Если (delta > 0 && (*last_value_ + delta - kMaxPlusOne) >= 0)
63     Обновляет delta операцией -= с kMaxPlusOne
66 Возвращает *last_value_ + delta
```

<a id="sym-2012276"></a>

## webrtc::Unwrapper::UpdateLast

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 70 · function

```
void webrtc::Unwrapper::UpdateLast(int64_t last_value)
```

Выполняет присваивание last_value_ из last_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в last_value_ значение last_value
```

<a id="sym-2012277"></a>

## webrtc::Unwrapper::Unwrap

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 73 · function

```
int64_t webrtc::Unwrapper::Unwrap(U value)
```

AST · строки 73–77

```
74 Объявляет — int64_t unwrapped = UnwrapWithoutUpdate(value);
75 Вызывает UpdateLast(unwrapped)
76 Возвращает unwrapped
```

<a id="sym-2012278"></a>

## webrtc::IsNewerSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 88 · function

```
bool webrtc::IsNewerSequenceNumber(uint16_t sequence_number,uint16_t prev_sequence_number)
```

Возвращает результат IsNewer с аргументами sequence_number, prev_sequence_number. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает IsNewer(sequence_number, prev_sequence_number)
```

<a id="sym-2012279"></a>

## webrtc::IsNewerTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 95 · function

```
bool webrtc::IsNewerTimestamp(uint32_t timestamp,uint32_t prev_timestamp)
```

Возвращает результат IsNewer с аргументами timestamp, prev_timestamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–97

```
96 Возвращает IsNewer(timestamp, prev_timestamp)
```

<a id="sym-2012280"></a>

## webrtc::LatestSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 99 · function

```
uint16_t webrtc::LatestSequenceNumber(uint16_t sequence_number1,uint16_t sequence_number2)
```

AST · строки 99–104

```
101 Возвращает IsNewerSequenceNumber(sequence_number1, sequence_number2) ? sequence_number1 : sequence_number2
```

<a id="sym-2012281"></a>

## webrtc::LatestTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/include/module_common_types_public.h, строка 106 · function

```
uint32_t webrtc::LatestTimestamp(uint32_t timestamp1,uint32_t timestamp2)
```

AST · строки 106–108

```
107 Возвращает IsNewerTimestamp(timestamp1, timestamp2) ? timestamp1 : timestamp2
```

<a id="sym-2012282"></a>

## webrtc::BitrateProberConfig::BitrateProberConfig

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 27 · prototype

```
webrtc::BitrateProberConfig::BitrateProberConfig(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012283"></a>

## webrtc::BitrateProberConfig::BitrateProberConfig

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 28 · prototype

```
webrtc::BitrateProberConfig::BitrateProberConfig(const BitrateProberConfig &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012284"></a>

## webrtc::BitrateProberConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 29 · prototype

```
BitrateProberConfig & webrtc::BitrateProberConfig::operator =(const BitrateProberConfig &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2012285"></a>

## webrtc::BitrateProberConfig::~BitrateProberConfig

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 30 · prototype

```
webrtc::BitrateProberConfig::~BitrateProberConfig()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012286"></a>

## webrtc::BitrateProber::BitrateProber

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 47 · prototype

```
webrtc::BitrateProber::BitrateProber(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012287"></a>

## webrtc::BitrateProber::~BitrateProber

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 48 · prototype

```
webrtc::BitrateProber::~BitrateProber()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012288"></a>

## webrtc::BitrateProber::SetEnabled

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 50 · prototype

```
void webrtc::BitrateProber::SetEnabled(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012289"></a>

## webrtc::BitrateProber::is_probing

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 55 · function

```
bool webrtc::BitrateProber::is_probing() const
```

Результат определяет оператор == для левого операнда probing_state_ и правого операнда ProbingState::kActive.

AST · строки 55–55

```
55 Возвращает probing_state_ == ProbingState::kActive
```

<a id="sym-2012290"></a>

## webrtc::BitrateProber::OnIncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 60 · prototype

```
void webrtc::BitrateProber::OnIncomingPacket(DataSize packet_size)
```

Комментарий исходника

```
Initializes a new probing session if the prober is allowed to probe. Does
not initialize the prober unless the packet size is large enough to probe
with.
```

<a id="sym-2012291"></a>

## webrtc::BitrateProber::CreateProbeCluster

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 63 · prototype

```
void webrtc::BitrateProber::CreateProbeCluster(const ProbeClusterConfig & cluster_config)
```

Комментарий исходника

```
Create a cluster used to probe.
```

<a id="sym-2012292"></a>

## webrtc::BitrateProber::NextProbeTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 68 · prototype

```
Timestamp webrtc::BitrateProber::NextProbeTime(Timestamp now) const
```

Комментарий исходника

```
Returns the time at which the next probe should be sent to get accurate
probing. If probing is not desired at this time, Timestamp::PlusInfinity()
will be returned.
TODO(bugs.webrtc.org/11780): Remove `now` argument when old mode is gone.
```

<a id="sym-2012293"></a>

## webrtc::BitrateProber::CurrentCluster

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 71 · prototype

```
absl::optional<PacedPacketInfo> webrtc::BitrateProber::CurrentCluster(Timestamp now)
```

Комментарий исходника

```
Information about the current probing cluster.
```

<a id="sym-2012294"></a>

## webrtc::BitrateProber::RecommendedMinProbeSize

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 76 · prototype

```
DataSize webrtc::BitrateProber::RecommendedMinProbeSize() const
```

Комментарий исходника

```
Returns the minimum number of bytes that the prober recommends for
the next probe, or zero if not probing. A probe can consist of multiple
packets that are sent back to back.
```

<a id="sym-2012295"></a>

## webrtc::BitrateProber::ProbeSent

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 81 · prototype

```
void webrtc::BitrateProber::ProbeSent(Timestamp now,DataSize size)
```

Комментарий исходника

```
Called to report to the prober that a probe has been sent. In case of
multiple packets per probe, this call would be made at the end of sending
the last packet in probe. `size` is the total size of all packets in probe.
```

<a id="sym-2012296"></a>

## webrtc::BitrateProber::CalculateNextProbeTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/bitrate_prober.h, строка 109 · prototype

```
Timestamp webrtc::BitrateProber::CalculateNextProbeTime(const ProbeCluster & cluster) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012297"></a>

## webrtc::IntervalBudget::IntervalBudget

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 23 · prototype

```
webrtc::IntervalBudget::IntervalBudget(int initial_target_rate_kbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012298"></a>

## webrtc::IntervalBudget::IntervalBudget

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 24 · prototype

```
webrtc::IntervalBudget::IntervalBudget(int initial_target_rate_kbps,bool can_build_up_underuse)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012299"></a>

## webrtc::IntervalBudget::set_target_rate_kbps

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 25 · prototype

```
void webrtc::IntervalBudget::set_target_rate_kbps(int target_rate_kbps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012300"></a>

## webrtc::IntervalBudget::IncreaseBudget

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 28 · prototype

```
void webrtc::IntervalBudget::IncreaseBudget(int64_t delta_time_ms)
```

Комментарий исходника

```
TODO(tschumim): Unify IncreaseBudget and UseBudget to one function.
```

<a id="sym-2012301"></a>

## webrtc::IntervalBudget::UseBudget

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 29 · prototype

```
void webrtc::IntervalBudget::UseBudget(size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012302"></a>

## webrtc::IntervalBudget::bytes_remaining

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 31 · prototype

```
size_t webrtc::IntervalBudget::bytes_remaining() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012303"></a>

## webrtc::IntervalBudget::budget_ratio

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 32 · prototype

```
double webrtc::IntervalBudget::budget_ratio() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012304"></a>

## webrtc::IntervalBudget::target_rate_kbps

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/interval_budget.h, строка 33 · prototype

```
int webrtc::IntervalBudget::target_rate_kbps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012305"></a>

## webrtc::PacingController::PacketSender::~PacketSender

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 48 · prototype

```
webrtc::PacingController::PacketSender::~PacketSender()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012306"></a>

## webrtc::PacingController::PacketSender::SendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 49 · prototype

```
void webrtc::PacingController::PacketSender::SendPacket(std::unique_ptr<RtpPacketToSend> packet,const PacedPacketInfo & cluster_info)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012307"></a>

## webrtc::PacingController::PacketSender::FetchFec

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 52 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::PacingController::PacketSender::FetchFec()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012308"></a>

## webrtc::PacingController::PacketSender::GeneratePadding

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 53 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::PacingController::PacketSender::GeneratePadding(DataSize size)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012309"></a>

## webrtc::PacingController::PacketSender::OnAbortedRetransmissions

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 58 · function

```
void webrtc::PacingController::PacketSender::OnAbortedRetransmissions(uint32_t ssrc,rtc::ArrayView<const uint16_t> sequence_numbers)
```

AST · строки 58–60

```
60 Пустое тело функции.
```

<a id="sym-2012310"></a>

## webrtc::PacingController::PacketSender::GetRtxSsrcForMedia

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 61 · function

```
absl::optional<uint32_t> webrtc::PacingController::PacketSender::GetRtxSsrcForMedia(uint32_t ssrc) const
```

AST · строки 61–63

```
62 Возвращает absl::nullopt
```

<a id="sym-2012311"></a>

## webrtc::PacingController::PacingController

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 83 · prototype

```
webrtc::PacingController::PacingController(Clock * clock,PacketSender * packet_sender,const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012312"></a>

## webrtc::PacingController::~PacingController

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 87 · prototype

```
webrtc::PacingController::~PacingController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012313"></a>

## webrtc::PacingController::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 91 · prototype

```
void webrtc::PacingController::EnqueuePacket(std::unique_ptr<RtpPacketToSend> packet)
```

Комментарий исходника

```
Adds the packet to the queue and calls PacketRouter::SendPacket() when
it's time to send.
```

<a id="sym-2012314"></a>

## webrtc::PacingController::CreateProbeCluster

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 94 · prototype

```
void webrtc::PacingController::CreateProbeCluster(DataRate bitrate,int cluster_id)
```

Комментарий исходника

```
ABSL_DEPRECATED("Use CreateProbeClusters instead")
```

<a id="sym-2012315"></a>

## webrtc::PacingController::CreateProbeClusters

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 95 · prototype

```
void webrtc::PacingController::CreateProbeClusters(rtc::ArrayView<const ProbeClusterConfig> probe_cluster_configs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012316"></a>

## webrtc::PacingController::Pause

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 98 · prototype

```
void webrtc::PacingController::Pause()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012317"></a>

## webrtc::PacingController::Resume

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 99 · prototype

```
void webrtc::PacingController::Resume()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012318"></a>

## webrtc::PacingController::IsPaused

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 100 · prototype

```
bool webrtc::PacingController::IsPaused() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012319"></a>

## webrtc::PacingController::SetCongested

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 102 · prototype

```
void webrtc::PacingController::SetCongested(bool congested)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012320"></a>

## webrtc::PacingController::SetPacingRates

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 105 · prototype

```
void webrtc::PacingController::SetPacingRates(DataRate pacing_rate,DataRate padding_rate)
```

Комментарий исходника

```
Sets the pacing rates. Must be called once before packets can be sent.
```

<a id="sym-2012321"></a>

## webrtc::PacingController::pacing_rate

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 106 · function

```
DataRate webrtc::PacingController::pacing_rate() const
```

AST · строки 106–106

```
106 Возвращает adjusted_media_rate_
```

<a id="sym-2012322"></a>

## webrtc::PacingController::SetAccountForAudioPackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 112 · prototype

```
void webrtc::PacingController::SetAccountForAudioPackets(bool account_for_audio)
```

Комментарий исходника

```
Currently audio traffic is not accounted by pacer and passed through.
With the introduction of audio BWE audio traffic will be accounted for
the pacer budget calculation. The audio traffic still will be injected
at high priority.
```

<a id="sym-2012323"></a>

## webrtc::PacingController::SetIncludeOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 113 · prototype

```
void webrtc::PacingController::SetIncludeOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012324"></a>

## webrtc::PacingController::SetTransportOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 115 · prototype

```
void webrtc::PacingController::SetTransportOverhead(DataSize overhead_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012325"></a>

## webrtc::PacingController::SetSendBurstInterval

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 119 · prototype

```
void webrtc::PacingController::SetSendBurstInterval(TimeDelta burst_interval)
```

Комментарий исходника

```
The pacer is allowed to send enqued packets in bursts and can build up a
packet "debt" that correspond to approximately the send rate during
'burst_interval'.
```

<a id="sym-2012326"></a>

## webrtc::PacingController::OldestPacketEnqueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 122 · prototype

```
Timestamp webrtc::PacingController::OldestPacketEnqueueTime() const
```

Комментарий исходника

```
Returns the time when the oldest packet was queued.
```

<a id="sym-2012327"></a>

## webrtc::PacingController::QueueSizePackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 125 · prototype

```
size_t webrtc::PacingController::QueueSizePackets() const
```

Комментарий исходника

```
Number of packets in the pacer queue.
```

<a id="sym-2012328"></a>

## webrtc::PacingController::SizeInPacketsPerRtpPacketMediaType

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 128 · prototype

```
const std::array<int,kNumMediaTypes> & webrtc::PacingController::SizeInPacketsPerRtpPacketMediaType() const
```

Комментарий исходника

```
Number of packets in the pacer queue per media type (RtpPacketMediaType
values are used as lookup index).
```

<a id="sym-2012329"></a>

## webrtc::PacingController::QueueSizeData

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 131 · prototype

```
DataSize webrtc::PacingController::QueueSizeData() const
```

Комментарий исходника

```
Totals size of packets in the pacer queue.
```

<a id="sym-2012330"></a>

## webrtc::PacingController::CurrentBufferLevel

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 134 · prototype

```
DataSize webrtc::PacingController::CurrentBufferLevel() const
```

Комментарий исходника

```
Current buffer level, i.e. max of media and padding debt.
```

<a id="sym-2012331"></a>

## webrtc::PacingController::FirstSentPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 137 · prototype

```
absl::optional<Timestamp> webrtc::PacingController::FirstSentPacketTime() const
```

Комментарий исходника

```
Returns the time when the first packet was sent.
```

<a id="sym-2012332"></a>

## webrtc::PacingController::ExpectedQueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 141 · prototype

```
TimeDelta webrtc::PacingController::ExpectedQueueTime() const
```

Комментарий исходника

```
Returns the number of milliseconds it will take to send the current
packets in the queue, given the current size and bitrate, ignoring prio.
```

<a id="sym-2012333"></a>

## webrtc::PacingController::SetQueueTimeLimit

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 143 · prototype

```
void webrtc::PacingController::SetQueueTimeLimit(TimeDelta limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012334"></a>

## webrtc::PacingController::SetProbingEnabled

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 148 · prototype

```
void webrtc::PacingController::SetProbingEnabled(bool enabled)
```

Комментарий исходника

```
Enable bitrate probing. Enabled by default, mostly here to simplify
testing. Must be called before any packets are being sent to have an
effect.
```

<a id="sym-2012335"></a>

## webrtc::PacingController::NextSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 151 · prototype

```
Timestamp webrtc::PacingController::NextSendTime() const
```

Комментарий исходника

```
Returns the next time we expect ProcessPackets() to be called.
```

<a id="sym-2012336"></a>

## webrtc::PacingController::ProcessPackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 155 · prototype

```
void webrtc::PacingController::ProcessPackets()
```

Комментарий исходника

```
Check queue of pending packets and send them or padding packets, if budget
is available.
```

<a id="sym-2012337"></a>

## webrtc::PacingController::IsProbing

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 157 · prototype

```
bool webrtc::PacingController::IsProbing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012338"></a>

## webrtc::PacingController::UpdateTimeAndGetElapsed

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 160 · prototype

```
TimeDelta webrtc::PacingController::UpdateTimeAndGetElapsed(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012339"></a>

## webrtc::PacingController::ShouldSendKeepalive

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 161 · prototype

```
bool webrtc::PacingController::ShouldSendKeepalive(Timestamp now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012340"></a>

## webrtc::PacingController::UpdateBudgetWithElapsedTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 164 · prototype

```
void webrtc::PacingController::UpdateBudgetWithElapsedTime(TimeDelta delta)
```

Комментарий исходника

```
Updates the number of bytes that can be sent for the next time interval.
```

<a id="sym-2012341"></a>

## webrtc::PacingController::UpdateBudgetWithSentData

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 165 · prototype

```
void webrtc::PacingController::UpdateBudgetWithSentData(DataSize size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012342"></a>

## webrtc::PacingController::UpdatePaddingBudgetWithSentData

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 166 · prototype

```
void webrtc::PacingController::UpdatePaddingBudgetWithSentData(DataSize size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012343"></a>

## webrtc::PacingController::PaddingToAdd

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 168 · prototype

```
DataSize webrtc::PacingController::PaddingToAdd(DataSize recommended_probe_size,DataSize data_sent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012344"></a>

## webrtc::PacingController::GetPendingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 171 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::PacingController::GetPendingPacket(const PacedPacketInfo & pacing_info,Timestamp target_send_time,Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012345"></a>

## webrtc::PacingController::OnPacketSent

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 175 · prototype

```
void webrtc::PacingController::OnPacketSent(RtpPacketMediaType packet_type,DataSize packet_size,Timestamp send_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012346"></a>

## webrtc::PacingController::MaybeUpdateMediaRateDueToLongQueue

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 178 · prototype

```
void webrtc::PacingController::MaybeUpdateMediaRateDueToLongQueue(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012347"></a>

## webrtc::PacingController::CurrentTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 180 · prototype

```
Timestamp webrtc::PacingController::CurrentTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012348"></a>

## webrtc::PacingController::NextUnpacedSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/pacing_controller.h, строка 186 · prototype

```
Timestamp webrtc::PacingController::NextUnpacedSendTime() const
```

Комментарий исходника

```
Helper methods for packet that may not be paced. Returns a finite Timestamp
if a packet type is configured to not be paced and the packet queue has at
least one packet of that type. Otherwise returns
Timestamp::MinusInfinity().
```

<a id="sym-2012349"></a>

## webrtc::PacketRouter::PacketRouter

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 42 · prototype

```
webrtc::PacketRouter::PacketRouter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012350"></a>

## webrtc::PacketRouter::PacketRouter

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 43 · prototype

```
webrtc::PacketRouter::PacketRouter(uint16_t start_transport_seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012351"></a>

## webrtc::PacketRouter::PacketRouter

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 46 · prototype

```
webrtc::PacketRouter::PacketRouter(const PacketRouter &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012352"></a>

## webrtc::PacketRouter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 47 · prototype

```
PacketRouter & webrtc::PacketRouter::operator =(const PacketRouter &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012353"></a>

## webrtc::PacketRouter::AddSendRtpModule

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 49 · prototype

```
void webrtc::PacketRouter::AddSendRtpModule(RtpRtcpInterface * rtp_module,bool remb_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012354"></a>

## webrtc::PacketRouter::RemoveSendRtpModule

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 50 · prototype

```
void webrtc::PacketRouter::RemoveSendRtpModule(RtpRtcpInterface * rtp_module)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012355"></a>

## webrtc::PacketRouter::AddReceiveRtpModule

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 52 · prototype

```
void webrtc::PacketRouter::AddReceiveRtpModule(RtcpFeedbackSenderInterface * rtcp_sender,bool remb_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012356"></a>

## webrtc::PacketRouter::RemoveReceiveRtpModule

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 54 · prototype

```
void webrtc::PacketRouter::RemoveReceiveRtpModule(RtcpFeedbackSenderInterface * rtcp_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012357"></a>

## webrtc::PacketRouter::SendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 56 · prototype

```
void webrtc::PacketRouter::SendPacket(std::unique_ptr<RtpPacketToSend> packet,const PacedPacketInfo & cluster_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012358"></a>

## webrtc::PacketRouter::FetchFec

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 58 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::PacketRouter::FetchFec()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012359"></a>

## webrtc::PacketRouter::GeneratePadding

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 59 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::PacketRouter::GeneratePadding(DataSize size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012360"></a>

## webrtc::PacketRouter::OnAbortedRetransmissions

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 61 · prototype

```
void webrtc::PacketRouter::OnAbortedRetransmissions(uint32_t ssrc,rtc::ArrayView<const uint16_t> sequence_numbers)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012361"></a>

## webrtc::PacketRouter::GetRtxSsrcForMedia

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 64 · prototype

```
absl::optional<uint32_t> webrtc::PacketRouter::GetRtxSsrcForMedia(uint32_t ssrc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012362"></a>

## webrtc::PacketRouter::CurrentTransportSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 66 · prototype

```
uint16_t webrtc::PacketRouter::CurrentTransportSequenceNumber() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012363"></a>

## webrtc::PacketRouter::SendRemb

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 69 · prototype

```
void webrtc::PacketRouter::SendRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Комментарий исходника

```
Send REMB feedback.
```

<a id="sym-2012364"></a>

## webrtc::PacketRouter::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 72 · prototype

```
void webrtc::PacketRouter::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> packets)
```

Комментарий исходника

```
Sends `packets` in one or more IP packets.
```

<a id="sym-2012365"></a>

## webrtc::PacketRouter::AddRembModuleCandidate

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 76 · prototype

```
void webrtc::PacketRouter::AddRembModuleCandidate(RtcpFeedbackSenderInterface * candidate_module,bool media_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012366"></a>

## webrtc::PacketRouter::MaybeRemoveRembModuleCandidate

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 79 · prototype

```
void webrtc::PacketRouter::MaybeRemoveRembModuleCandidate(RtcpFeedbackSenderInterface * candidate_module,bool media_sender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012367"></a>

## webrtc::PacketRouter::UnsetActiveRembModule

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 82 · prototype

```
void webrtc::PacketRouter::UnsetActiveRembModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012368"></a>

## webrtc::PacketRouter::DetermineActiveRembModule

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 83 · prototype

```
void webrtc::PacketRouter::DetermineActiveRembModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012369"></a>

## webrtc::PacketRouter::AddSendRtpModuleToMap

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 84 · prototype

```
void webrtc::PacketRouter::AddSendRtpModuleToMap(RtpRtcpInterface * rtp_module,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012370"></a>

## webrtc::PacketRouter::RemoveSendRtpModuleFromMap

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 86 · prototype

```
void webrtc::PacketRouter::RemoveSendRtpModuleFromMap(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012371"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 92 · prototype

```
std::unordered_map<uint32_t,RtpRtcpInterface * > send_modules_map_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012372"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 94 · prototype

```
std::list<RtpRtcpInterface * > send_modules_list_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012373"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 96 · prototype

```
RtpRtcpInterface * last_send_module_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The last module used to send media.
```

<a id="sym-2012374"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 99 · prototype

```
std::vector<RtcpFeedbackSenderInterface * > rtcp_feedback_senders_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012375"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 104 · prototype

```
std::vector<RtcpFeedbackSenderInterface * > sender_remb_candidates_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012376"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 106 · prototype

```
std::vector<RtcpFeedbackSenderInterface * > receiver_remb_candidates_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012377"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 108 · prototype

```
RtcpFeedbackSenderInterface * active_remb_module_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012378"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 110 · prototype

```
uint64_t transport_seq_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012379"></a>

## webrtc::PacketRouter::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/packet_router.h, строка 115 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> pending_fec_packets_ webrtc::PacketRouter::RTC_GUARDED_BY(modules_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012380"></a>

## webrtc::PrioritizedPacketQueue::PrioritizedPacketQueue

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 30 · prototype

```
webrtc::PrioritizedPacketQueue::PrioritizedPacketQueue(Timestamp creation_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012381"></a>

## webrtc::PrioritizedPacketQueue::PrioritizedPacketQueue

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 31 · prototype

```
webrtc::PrioritizedPacketQueue::PrioritizedPacketQueue(const PrioritizedPacketQueue &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012382"></a>

## webrtc::PrioritizedPacketQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 32 · prototype

```
PrioritizedPacketQueue & webrtc::PrioritizedPacketQueue::operator =(const PrioritizedPacketQueue &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012383"></a>

## webrtc::PrioritizedPacketQueue::Push

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 36 · prototype

```
void webrtc::PrioritizedPacketQueue::Push(Timestamp enqueue_time,std::unique_ptr<RtpPacketToSend> packet)
```

Комментарий исходника

```
Add a packet to the queue. The enqueue time is used for queue time stats
and to report the leading packet enqueue time per packet type.
```

<a id="sym-2012384"></a>

## webrtc::PrioritizedPacketQueue::Pop

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 43 · prototype

```
std::unique_ptr<RtpPacketToSend> webrtc::PrioritizedPacketQueue::Pop()
```

Комментарий исходника

```
Remove the next packet from the queue. Packets a prioritized first
according to packet type, in the following order:
- audio, retransmissions, video / fec, padding
For each packet type, we use one FIFO-queue per SSRC and emit from
those queues in a round-robin fashion.
```

<a id="sym-2012385"></a>

## webrtc::PrioritizedPacketQueue::SizeInPackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 46 · prototype

```
int webrtc::PrioritizedPacketQueue::SizeInPackets() const
```

Комментарий исходника

```
Number of packets in the queue.
```

<a id="sym-2012386"></a>

## webrtc::PrioritizedPacketQueue::SizeInPayloadBytes

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 50 · prototype

```
DataSize webrtc::PrioritizedPacketQueue::SizeInPayloadBytes() const
```

Комментарий исходника

```
Sum of all payload bytes in the queue, where the payload is calculated
as `packet->payload_size() + packet->padding_size()`.
```

<a id="sym-2012387"></a>

## webrtc::PrioritizedPacketQueue::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 53 · prototype

```
bool webrtc::PrioritizedPacketQueue::Empty() const
```

Комментарий исходника

```
Convenience method for `SizeInPackets() == 0`.
```

<a id="sym-2012388"></a>

## webrtc::PrioritizedPacketQueue::SizeInPacketsPerRtpPacketMediaType

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 57 · prototype

```
const std::array<int,kNumMediaTypes> & webrtc::PrioritizedPacketQueue::SizeInPacketsPerRtpPacketMediaType() const
```

Комментарий исходника

```
Total packets in the queue per media type (RtpPacketMediaType values are
used as lookup index).
```

<a id="sym-2012389"></a>

## webrtc::PrioritizedPacketQueue::LeadingPacketEnqueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 63 · prototype

```
Timestamp webrtc::PrioritizedPacketQueue::LeadingPacketEnqueueTime(RtpPacketMediaType type) const
```

Комментарий исходника

```
The enqueue time of the next packet this queue will return via the Pop()
method, for the given packet type. If queue has no packets, of that type,
returns Timestamp::MinusInfinity().
```

<a id="sym-2012390"></a>

## webrtc::PrioritizedPacketQueue::OldestEnqueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 67 · prototype

```
Timestamp webrtc::PrioritizedPacketQueue::OldestEnqueueTime() const
```

Комментарий исходника

```
Enqueue time of the oldest packet in the queue,
Timestamp::MinusInfinity() if queue is empty.
```

<a id="sym-2012391"></a>

## webrtc::PrioritizedPacketQueue::AverageQueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 73 · prototype

```
TimeDelta webrtc::PrioritizedPacketQueue::AverageQueueTime() const
```

Комментарий исходника

```
Average queue time for the packets currently in the queue.
The queuing time is calculated from Push() to the last UpdateQueueTime()
call - with any time spent in a paused state subtracted.
Returns TimeDelta::Zero() for an empty queue.
```

<a id="sym-2012392"></a>

## webrtc::PrioritizedPacketQueue::UpdateAverageQueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 78 · prototype

```
void webrtc::PrioritizedPacketQueue::UpdateAverageQueueTime(Timestamp now)
```

Комментарий исходника

```
Called during packet processing or when pause stats changes. Since the
AverageQueueTime() method does not look at the wall time, this method
needs to be called before querying queue time.
```

<a id="sym-2012393"></a>

## webrtc::PrioritizedPacketQueue::SetPauseState

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 81 · prototype

```
void webrtc::PrioritizedPacketQueue::SetPauseState(bool paused,Timestamp now)
```

Комментарий исходника

```
Set the pause state, while `paused` is true queuing time is not counted.
```

<a id="sym-2012394"></a>

## webrtc::PrioritizedPacketQueue::QueuedPacket::PacketSize

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 88 · prototype

```
DataSize webrtc::PrioritizedPacketQueue::QueuedPacket::PacketSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012395"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::StreamQueue

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 99 · prototype

```
webrtc::PrioritizedPacketQueue::StreamQueue::StreamQueue(Timestamp creation_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012396"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::StreamQueue

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 100 · prototype

```
webrtc::PrioritizedPacketQueue::StreamQueue::StreamQueue(StreamQueue &&)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012397"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 101 · prototype

```
StreamQueue & webrtc::PrioritizedPacketQueue::StreamQueue::operator =(StreamQueue &&)
```

Явное объявление · строки 101–101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2012398"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::StreamQueue

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 103 · prototype

```
webrtc::PrioritizedPacketQueue::StreamQueue::StreamQueue(const StreamQueue &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012399"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 104 · prototype

```
StreamQueue & webrtc::PrioritizedPacketQueue::StreamQueue::operator =(const StreamQueue &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012400"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::EnqueuePacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 108 · prototype

```
bool webrtc::PrioritizedPacketQueue::StreamQueue::EnqueuePacket(QueuedPacket packet,int priority_level)
```

Комментарий исходника

```
Enqueue packet at the given priority level. Returns true if the packet
count for that priority level went from zero to non-zero.
```

<a id="sym-2012401"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::DequePacket

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 110 · prototype

```
QueuedPacket webrtc::PrioritizedPacketQueue::StreamQueue::DequePacket(int priority_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012402"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::HasPacketsAtPrio

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 112 · prototype

```
bool webrtc::PrioritizedPacketQueue::StreamQueue::HasPacketsAtPrio(int priority_level) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012403"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 113 · prototype

```
bool webrtc::PrioritizedPacketQueue::StreamQueue::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012404"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::LeadingPacketEnqueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 114 · prototype

```
Timestamp webrtc::PrioritizedPacketQueue::StreamQueue::LeadingPacketEnqueueTime(int priority_level) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012405"></a>

## webrtc::PrioritizedPacketQueue::StreamQueue::LastEnqueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/prioritized_packet_queue.h, строка 115 · prototype

```
Timestamp webrtc::PrioritizedPacketQueue::StreamQueue::LastEnqueueTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012406"></a>

## webrtc::RtpPacketPacer::~RtpPacketPacer

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 29 · prototype

```
webrtc::RtpPacketPacer::~RtpPacketPacer()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012407"></a>

## webrtc::RtpPacketPacer::CreateProbeClusters

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 31 · prototype

```
void webrtc::RtpPacketPacer::CreateProbeClusters(std::vector<ProbeClusterConfig> probe_cluster_configs)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012408"></a>

## webrtc::RtpPacketPacer::Pause

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 35 · prototype

```
void webrtc::RtpPacketPacer::Pause()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012409"></a>

## webrtc::RtpPacketPacer::Resume

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 38 · prototype

```
void webrtc::RtpPacketPacer::Resume()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012410"></a>

## webrtc::RtpPacketPacer::SetCongested

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 40 · prototype

```
void webrtc::RtpPacketPacer::SetCongested(bool congested)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012411"></a>

## webrtc::RtpPacketPacer::SetPacingRates

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 43 · prototype

```
void webrtc::RtpPacketPacer::SetPacingRates(DataRate pacing_rate,DataRate padding_rate)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012412"></a>

## webrtc::RtpPacketPacer::OldestPacketWaitTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 46 · prototype

```
TimeDelta webrtc::RtpPacketPacer::OldestPacketWaitTime() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012413"></a>

## webrtc::RtpPacketPacer::QueueSizeData

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 49 · prototype

```
DataSize webrtc::RtpPacketPacer::QueueSizeData() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012414"></a>

## webrtc::RtpPacketPacer::FirstSentPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 52 · prototype

```
absl::optional<Timestamp> webrtc::RtpPacketPacer::FirstSentPacketTime() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012415"></a>

## webrtc::RtpPacketPacer::ExpectedQueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 57 · prototype

```
TimeDelta webrtc::RtpPacketPacer::ExpectedQueueTime() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012416"></a>

## webrtc::RtpPacketPacer::SetQueueTimeLimit

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 62 · prototype

```
void webrtc::RtpPacketPacer::SetQueueTimeLimit(TimeDelta limit)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012417"></a>

## webrtc::RtpPacketPacer::SetAccountForAudioPackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 68 · prototype

```
void webrtc::RtpPacketPacer::SetAccountForAudioPackets(bool account_for_audio)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012418"></a>

## webrtc::RtpPacketPacer::SetIncludeOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 69 · prototype

```
void webrtc::RtpPacketPacer::SetIncludeOverhead()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012419"></a>

## webrtc::RtpPacketPacer::SetTransportOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/rtp_packet_pacer.h, строка 70 · prototype

```
void webrtc::RtpPacketPacer::SetTransportOverhead(DataSize overhead_per_packet)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012420"></a>

## webrtc::TaskQueuePacedSender::TaskQueuePacedSender

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 46 · prototype

```
webrtc::TaskQueuePacedSender::TaskQueuePacedSender(Clock * clock,PacingController::PacketSender * packet_sender,const FieldTrialsView & field_trials,TaskQueueFactory * task_queue_factory,TimeDelta max_hold_back_window,int max_hold_back_window_in_packets)
```

Комментарий исходника

```
The `hold_back_window` parameter sets a lower bound on time to sleep if
there is currently a pacer queue and packets can't immediately be
processed. Increasing this reduces thread wakeups at the expense of higher
latency.
```

<a id="sym-2012421"></a>

## webrtc::TaskQueuePacedSender::EnsureStarted

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 56 · prototype

```
void webrtc::TaskQueuePacedSender::EnsureStarted()
```

Комментарий исходника

```
Ensure that necessary delayed tasks are scheduled.
```

<a id="sym-2012422"></a>

## webrtc::TaskQueuePacedSender::EnqueuePackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 62 · prototype

```
void webrtc::TaskQueuePacedSender::EnqueuePackets(std::vector<std::unique_ptr<RtpPacketToSend>> packets)
```

Комментарий исходника

```
Adds the packet to the queue and calls
PacingController::PacketSender::SendPacket() when it's time to send.
```

<a id="sym-2012423"></a>

## webrtc::TaskQueuePacedSender::CreateProbeClusters

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 67 · prototype

```
void webrtc::TaskQueuePacedSender::CreateProbeClusters(std::vector<ProbeClusterConfig> probe_cluster_configs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012424"></a>

## webrtc::TaskQueuePacedSender::Pause

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 71 · prototype

```
void webrtc::TaskQueuePacedSender::Pause()
```

Комментарий исходника

```
Temporarily pause all sending.
```

<a id="sym-2012425"></a>

## webrtc::TaskQueuePacedSender::Resume

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 74 · prototype

```
void webrtc::TaskQueuePacedSender::Resume()
```

Комментарий исходника

```
Resume sending packets.
```

<a id="sym-2012426"></a>

## webrtc::TaskQueuePacedSender::SetCongested

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 76 · prototype

```
void webrtc::TaskQueuePacedSender::SetCongested(bool congested)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012427"></a>

## webrtc::TaskQueuePacedSender::SetPacingRates

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 79 · prototype

```
void webrtc::TaskQueuePacedSender::SetPacingRates(DataRate pacing_rate,DataRate padding_rate)
```

Комментарий исходника

```
Sets the pacing rates. Must be called once before packets can be sent.
```

<a id="sym-2012428"></a>

## webrtc::TaskQueuePacedSender::SetAccountForAudioPackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 85 · prototype

```
void webrtc::TaskQueuePacedSender::SetAccountForAudioPackets(bool account_for_audio)
```

Комментарий исходника

```
Currently audio traffic is not accounted for by pacer and passed through.
With the introduction of audio BWE, audio traffic will be accounted for
in the pacer budget calculation. The audio traffic will still be injected
at high priority.
```

<a id="sym-2012429"></a>

## webrtc::TaskQueuePacedSender::SetIncludeOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 87 · prototype

```
void webrtc::TaskQueuePacedSender::SetIncludeOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012430"></a>

## webrtc::TaskQueuePacedSender::SetTransportOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 88 · prototype

```
void webrtc::TaskQueuePacedSender::SetTransportOverhead(DataSize overhead_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012431"></a>

## webrtc::TaskQueuePacedSender::OldestPacketWaitTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 91 · prototype

```
TimeDelta webrtc::TaskQueuePacedSender::OldestPacketWaitTime() const
```

Комментарий исходника

```
Returns the time since the oldest queued packet was enqueued.
```

<a id="sym-2012432"></a>

## webrtc::TaskQueuePacedSender::QueueSizeData

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 94 · prototype

```
DataSize webrtc::TaskQueuePacedSender::QueueSizeData() const
```

Комментарий исходника

```
Returns total size of all packets in the pacer queue.
```

<a id="sym-2012433"></a>

## webrtc::TaskQueuePacedSender::FirstSentPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 97 · prototype

```
absl::optional<Timestamp> webrtc::TaskQueuePacedSender::FirstSentPacketTime() const
```

Комментарий исходника

```
Returns the time when the first packet was sent;
```

<a id="sym-2012434"></a>

## webrtc::TaskQueuePacedSender::ExpectedQueueTime

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 101 · prototype

```
TimeDelta webrtc::TaskQueuePacedSender::ExpectedQueueTime() const
```

Комментарий исходника

```
Returns the number of milliseconds it will take to send the current
packets in the queue, given the current size and bitrate, ignoring prio.
```

<a id="sym-2012435"></a>

## webrtc::TaskQueuePacedSender::SetQueueTimeLimit

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 105 · prototype

```
void webrtc::TaskQueuePacedSender::SetQueueTimeLimit(TimeDelta limit)
```

Комментарий исходника

```
Set the max desired queuing delay, pacer will override the pacing rate
specified by SetPacingRates() if needed to achieve this goal.
```

<a id="sym-2012436"></a>

## webrtc::TaskQueuePacedSender::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 110 · function

```
webrtc::TaskQueuePacedSender::Stats::Stats()
```

AST · строки 110–113

```
111 Инициализирует — : oldest_packet_enqueue_time(Timestamp::MinusInfinity()), queue_size(DataSize::Zero()), expected_queue_time(TimeDelta::Zero())
113 Пустое тело функции.
```

<a id="sym-2012437"></a>

## webrtc::TaskQueuePacedSender::OnStatsUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 119 · prototype

```
void webrtc::TaskQueuePacedSender::OnStatsUpdated(const Stats & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012438"></a>

## webrtc::TaskQueuePacedSender::MaybeProcessPackets

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 127 · prototype

```
void webrtc::TaskQueuePacedSender::MaybeProcessPackets(Timestamp scheduled_process_time)
```

Комментарий исходника

```
Check if it is time to send packets, or schedule a delayed task if not.
Use Timestamp::MinusInfinity() to indicate that this call has _not_
been scheduled by the pacing controller. If this is the case, check if
can execute immediately otherwise schedule a delay task that calls this
method again with desired (finite) scheduled process time.
```

<a id="sym-2012439"></a>

## webrtc::TaskQueuePacedSender::UpdateStats

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 129 · prototype

```
void webrtc::TaskQueuePacedSender::UpdateStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012440"></a>

## webrtc::TaskQueuePacedSender::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 130 · prototype

```
Stats webrtc::TaskQueuePacedSender::GetStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012441"></a>

## webrtc::TaskQueuePacedSender::BurstyPacerFlags::BurstyPacerFlags

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 136 · prototype

```
webrtc::TaskQueuePacedSender::BurstyPacerFlags::BurstyPacerFlags(const FieldTrialsView & field_trials)
```

Комментарий исходника

```
Parses `kBurstyPacerFieldTrial`. Example:
--force-fieldtrials=WebRTC-BurstyPacer/burst:20ms/
```

<a id="sym-2012442"></a>

## webrtc::TaskQueuePacedSender::SlackedPacerFlags::SlackedPacerFlags

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 145 · prototype

```
webrtc::TaskQueuePacedSender::SlackedPacerFlags::SlackedPacerFlags(const FieldTrialsView & field_trials)
```

Комментарий исходника

```
Parses `kSlackedTaskQueuePacedSenderFieldTrial`. Example:
--force-fieldtrials=WebRTC-SlackedTaskQueuePacedSender/Enabled,max_queue_time:75ms/
```

<a id="sym-2012443"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 167 · prototype

```
PacingController pacing_controller_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012444"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 174 · prototype

```
Timestamp next_process_time_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
We want only one (valid) delayed process task in flight at a time.
If the value of `next_process_time_` is finite, it is an id for a
delayed task that will call MaybeProcessPackets() with that time
as parameter.
Timestamp::MinusInfinity() indicates no valid pending task.
```

<a id="sym-2012445"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 178 · prototype

```
bool is_started_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Indicates if this task queue is started. If not, don't allow
posting delayed tasks yet.
```

<a id="sym-2012446"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 183 · prototype

```
bool is_shutdown_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Indicates if this task queue is shutting down. If so, don't allow
posting any more delayed tasks as that can cause the task queue to
never drain.
```

<a id="sym-2012447"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 186 · prototype

```
rtc::ExpFilter packet_size_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Filtered size of enqueued packets, in bytes.
```

<a id="sym-2012448"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 187 · prototype

```
bool include_overhead_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(task_queue_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012449"></a>

## webrtc::TaskQueuePacedSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/pacing/task_queue_paced_sender.h, строка 192 · prototype

```
Stats current_stats_ webrtc::TaskQueuePacedSender::RTC_GUARDED_BY(stats_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012450"></a>

## webrtc::AimdRateControl::AimdRateControl

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 33 · prototype

```
webrtc::AimdRateControl::AimdRateControl(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012451"></a>

## webrtc::AimdRateControl::AimdRateControl

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 34 · prototype

```
webrtc::AimdRateControl::AimdRateControl(const FieldTrialsView * key_value_config,bool send_side)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012452"></a>

## webrtc::AimdRateControl::~AimdRateControl

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 35 · prototype

```
webrtc::AimdRateControl::~AimdRateControl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012453"></a>

## webrtc::AimdRateControl::ValidEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 40 · prototype

```
bool webrtc::AimdRateControl::ValidEstimate() const
```

Комментарий исходника

```
Returns true if the target bitrate has been initialized. This happens
either if it has been explicitly set via SetStartBitrate/SetEstimate, or if
we have measured a throughput.
```

<a id="sym-2012454"></a>

## webrtc::AimdRateControl::SetStartBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 41 · prototype

```
void webrtc::AimdRateControl::SetStartBitrate(DataRate start_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012455"></a>

## webrtc::AimdRateControl::SetMinBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 42 · prototype

```
void webrtc::AimdRateControl::SetMinBitrate(DataRate min_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012456"></a>

## webrtc::AimdRateControl::GetFeedbackInterval

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 43 · prototype

```
TimeDelta webrtc::AimdRateControl::GetFeedbackInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012457"></a>

## webrtc::AimdRateControl::TimeToReduceFurther

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 49 · prototype

```
bool webrtc::AimdRateControl::TimeToReduceFurther(Timestamp at_time,DataRate estimated_throughput) const
```

Комментарий исходника

```
Returns true if the bitrate estimate hasn't been changed for more than
an RTT, or if the estimated_throughput is less than half of the current
estimate. Should be used to decide if we should reduce the rate further
when over-using.
```

<a id="sym-2012458"></a>

## webrtc::AimdRateControl::InitialTimeToReduceFurther

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 52 · prototype

```
bool webrtc::AimdRateControl::InitialTimeToReduceFurther(Timestamp at_time) const
```

Комментарий исходника

```
As above. To be used if overusing before we have measured a throughput.
```

<a id="sym-2012459"></a>

## webrtc::AimdRateControl::LatestEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 54 · prototype

```
DataRate webrtc::AimdRateControl::LatestEstimate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012460"></a>

## webrtc::AimdRateControl::SetRtt

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 55 · prototype

```
void webrtc::AimdRateControl::SetRtt(TimeDelta rtt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012461"></a>

## webrtc::AimdRateControl::Update

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 56 · prototype

```
DataRate webrtc::AimdRateControl::Update(const RateControlInput * input,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012462"></a>

## webrtc::AimdRateControl::SetInApplicationLimitedRegion

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 57 · prototype

```
void webrtc::AimdRateControl::SetInApplicationLimitedRegion(bool in_alr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012463"></a>

## webrtc::AimdRateControl::SetEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 58 · prototype

```
void webrtc::AimdRateControl::SetEstimate(DataRate bitrate,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012464"></a>

## webrtc::AimdRateControl::SetNetworkStateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 59 · prototype

```
void webrtc::AimdRateControl::SetNetworkStateEstimate(const absl::optional<NetworkStateEstimate> & estimate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012465"></a>

## webrtc::AimdRateControl::GetNearMaxIncreaseRateBpsPerSecond

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 63 · prototype

```
double webrtc::AimdRateControl::GetNearMaxIncreaseRateBpsPerSecond() const
```

Комментарий исходника

```
Returns the increase rate when used bandwidth is near the link capacity.
```

<a id="sym-2012466"></a>

## webrtc::AimdRateControl::GetExpectedBandwidthPeriod

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 65 · prototype

```
TimeDelta webrtc::AimdRateControl::GetExpectedBandwidthPeriod() const
```

Комментарий исходника

```
Returns the expected time between overuse signals (assuming steady state).
```

<a id="sym-2012467"></a>

## webrtc::AimdRateControl::ChangeBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 78 · prototype

```
void webrtc::AimdRateControl::ChangeBitrate(const RateControlInput & input,Timestamp at_time)
```

Комментарий исходника

```
Update the target bitrate based on, among other things, the current rate
control state, the current target bitrate and the estimated throughput.
When in the "increase" state the bitrate will be increased either
additively or multiplicatively depending on the rate control region. When
in the "decrease" state the bitrate will be decreased to slightly below the
current throughput. When in the "hold" state the bitrate will be kept
constant to allow built up queues to drain.
```

<a id="sym-2012468"></a>

## webrtc::AimdRateControl::ClampBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 80 · prototype

```
DataRate webrtc::AimdRateControl::ClampBitrate(DataRate new_bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012469"></a>

## webrtc::AimdRateControl::MultiplicativeRateIncrease

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 81 · prototype

```
DataRate webrtc::AimdRateControl::MultiplicativeRateIncrease(Timestamp at_time,Timestamp last_ms,DataRate current_bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012470"></a>

## webrtc::AimdRateControl::AdditiveRateIncrease

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 84 · prototype

```
DataRate webrtc::AimdRateControl::AdditiveRateIncrease(Timestamp at_time,Timestamp last_time) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012471"></a>

## webrtc::AimdRateControl::UpdateChangePeriod

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 85 · prototype

```
void webrtc::AimdRateControl::UpdateChangePeriod(Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012472"></a>

## webrtc::AimdRateControl::ChangeState

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/aimd_rate_control.h, строка 86 · prototype

```
void webrtc::AimdRateControl::ChangeState(const RateControlInput & input,Timestamp at_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012473"></a>

## webrtc::RateControlInput::RateControlInput

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/bwe_defines.h, строка 37 · prototype

```
webrtc::RateControlInput::RateControlInput(BandwidthUsage bw_state,const absl::optional<DataRate> & estimated_throughput)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012474"></a>

## webrtc::RateControlInput::~RateControlInput

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/bwe_defines.h, строка 39 · prototype

```
webrtc::RateControlInput::~RateControlInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012475"></a>

## webrtc::RemoteBitrateObserver::OnReceiveBitrateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 36 · prototype

```
void webrtc::RemoteBitrateObserver::OnReceiveBitrateChanged(const std::vector<uint32_t> & ssrcs,uint32_t bitrate)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012476"></a>

## webrtc::RemoteBitrateObserver::~RemoteBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 39 · function

```
webrtc::RemoteBitrateObserver::~RemoteBitrateObserver()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-2012477"></a>

## webrtc::RemoteBitrateEstimator::~RemoteBitrateEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 44 · function

```
webrtc::RemoteBitrateEstimator::~RemoteBitrateEstimator()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-2012478"></a>

## webrtc::RemoteBitrateEstimator::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 51 · prototype

```
void webrtc::RemoteBitrateEstimator::IncomingPacket(int64_t arrival_time_ms,size_t payload_size,const RTPHeader & header)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012479"></a>

## webrtc::RemoteBitrateEstimator::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 56 · prototype

```
void webrtc::RemoteBitrateEstimator::RemoveStream(uint32_t ssrc)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012480"></a>

## webrtc::RemoteBitrateEstimator::LatestEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 59 · prototype

```
DataRate webrtc::RemoteBitrateEstimator::LatestEstimate() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012481"></a>

## webrtc::RemoteBitrateEstimator::Process

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/include/remote_bitrate_estimator.h, строка 61 · prototype

```
TimeDelta webrtc::RemoteBitrateEstimator::Process()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012482"></a>

## webrtc::InterArrival::InterArrival

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 32 · prototype

```
webrtc::InterArrival::InterArrival(uint32_t timestamp_group_length_ticks,double timestamp_to_ms_coeff,bool enable_burst_grouping)
```

Комментарий исходника

```
A timestamp group is defined as all packets with a timestamp which are at
most timestamp_group_length_ticks older than the first timestamp in that
group.
```

<a id="sym-2012483"></a>

## webrtc::InterArrival::InterArrival

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 36 · prototype

```
webrtc::InterArrival::InterArrival()
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012484"></a>

## webrtc::InterArrival::InterArrival

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 37 · prototype

```
webrtc::InterArrival::InterArrival(const InterArrival &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012485"></a>

## webrtc::InterArrival::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 38 · prototype

```
InterArrival & webrtc::InterArrival::operator =(const InterArrival &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012486"></a>

## webrtc::InterArrival::ComputeDeltas

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 48 · prototype

```
bool webrtc::InterArrival::ComputeDeltas(uint32_t timestamp,int64_t arrival_time_ms,int64_t system_time_ms,size_t packet_size,uint32_t * timestamp_delta,int64_t * arrival_time_delta_ms,int * packet_size_delta)
```

Комментарий исходника

```
This function returns true if a delta was computed, or false if the current
group is still incomplete or if only one group has been completed.
`timestamp` is the timestamp.
`arrival_time_ms` is the local time at which the packet arrived.
`packet_size` is the size of the packet.
`timestamp_delta` (output) is the computed timestamp delta.
`arrival_time_delta_ms` (output) is the computed arrival-time delta.
`packet_size_delta` (output) is the computed size delta.
```

<a id="sym-2012487"></a>

## webrtc::InterArrival::TimestampGroup::TimestampGroup

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 58 · function

```
webrtc::InterArrival::TimestampGroup::TimestampGroup()
```

AST · строки 58–63

```
59 Инициализирует — : size(0), first_timestamp(0), timestamp(0), first_arrival_ms(-1), complete_time_ms(-1)
63 Пустое тело функции.
```

<a id="sym-2012488"></a>

## webrtc::InterArrival::TimestampGroup::IsFirstPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 65 · function

```
bool webrtc::InterArrival::TimestampGroup::IsFirstPacket() const
```

Результат определяет оператор == для левого операнда complete_time_ms и правого операнда -1.

AST · строки 65–65

```
65 Возвращает complete_time_ms == -1
```

<a id="sym-2012489"></a>

## webrtc::InterArrival::PacketInOrder

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 76 · prototype

```
bool webrtc::InterArrival::PacketInOrder(uint32_t timestamp)
```

Комментарий исходника

```
Returns true if the packet with timestamp `timestamp` arrived in order.
```

<a id="sym-2012490"></a>

## webrtc::InterArrival::NewTimestampGroup

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 80 · prototype

```
bool webrtc::InterArrival::NewTimestampGroup(int64_t arrival_time_ms,uint32_t timestamp) const
```

Комментарий исходника

```
Returns true if the last packet was the end of the current batch and the
packet with `timestamp` is the first of a new batch.
```

<a id="sym-2012491"></a>

## webrtc::InterArrival::BelongsToBurst

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 82 · prototype

```
bool webrtc::InterArrival::BelongsToBurst(int64_t arrival_time_ms,uint32_t timestamp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012492"></a>

## webrtc::InterArrival::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/inter_arrival.h, строка 84 · prototype

```
void webrtc::InterArrival::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012493"></a>

## webrtc::AdaptiveThresholdExperimentIsDisabled

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 20 · prototype

```
bool webrtc::AdaptiveThresholdExperimentIsDisabled(const FieldTrialsView & key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012494"></a>

## webrtc::OveruseDetector::OveruseDetector

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 25 · prototype

```
webrtc::OveruseDetector::OveruseDetector(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012495"></a>

## webrtc::OveruseDetector::~OveruseDetector

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 26 · prototype

```
webrtc::OveruseDetector::~OveruseDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012496"></a>

## webrtc::OveruseDetector::OveruseDetector

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 28 · prototype

```
webrtc::OveruseDetector::OveruseDetector(const OveruseDetector &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012497"></a>

## webrtc::OveruseDetector::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 29 · prototype

```
OveruseDetector & webrtc::OveruseDetector::operator =(const OveruseDetector &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012498"></a>

## webrtc::OveruseDetector::Detect

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 37 · prototype

```
BandwidthUsage webrtc::OveruseDetector::Detect(double offset,double timestamp_delta,int num_of_deltas,int64_t now_ms)
```

Комментарий исходника

```
Update the detection state based on the estimated inter-arrival time delta
offset. `timestamp_delta` is the delta between the last timestamp which the
estimated offset is based on and the last timestamp on which the last
offset was based on, representing the time between detector updates.
`num_of_deltas` is the number of deltas the offset estimate is based on.
Returns the state after the detection update.
```

<a id="sym-2012499"></a>

## webrtc::OveruseDetector::State

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 43 · prototype

```
BandwidthUsage webrtc::OveruseDetector::State() const
```

Комментарий исходника

```
Returns the current detector state.
```

<a id="sym-2012500"></a>

## webrtc::OveruseDetector::UpdateThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 46 · prototype

```
void webrtc::OveruseDetector::UpdateThreshold(double modified_offset,int64_t now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012501"></a>

## webrtc::OveruseDetector::InitializeExperiment

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_detector.h, строка 47 · prototype

```
void webrtc::OveruseDetector::InitializeExperiment(const FieldTrialsView & key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012502"></a>

## webrtc::OverUseDetectorOptions::OverUseDetectorOptions

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 27 · prototype

```
webrtc::OverUseDetectorOptions::OverUseDetectorOptions()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012503"></a>

## webrtc::OveruseEstimator::OveruseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 38 · prototype

```
webrtc::OveruseEstimator::OveruseEstimator(const OverUseDetectorOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012504"></a>

## webrtc::OveruseEstimator::~OveruseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 39 · prototype

```
webrtc::OveruseEstimator::~OveruseEstimator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012505"></a>

## webrtc::OveruseEstimator::OveruseEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 41 · prototype

```
webrtc::OveruseEstimator::OveruseEstimator(const OveruseEstimator &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012506"></a>

## webrtc::OveruseEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 42 · prototype

```
OveruseEstimator & webrtc::OveruseEstimator::operator =(const OveruseEstimator &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012507"></a>

## webrtc::OveruseEstimator::Update

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 48 · prototype

```
void webrtc::OveruseEstimator::Update(int64_t t_delta,double ts_delta,int size_delta,BandwidthUsage current_hypothesis,int64_t now_ms)
```

Комментарий исходника

```
Update the estimator with a new sample. The deltas should represent deltas
between timestamp groups as defined by the InterArrival class.
`current_hypothesis` should be the hypothesis of the over-use detector at
this time.
```

<a id="sym-2012508"></a>

## webrtc::OveruseEstimator::var_noise

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 55 · function

```
double webrtc::OveruseEstimator::var_noise() const
```

AST · строки 55–55

```
55 Возвращает var_noise_
```

<a id="sym-2012509"></a>

## webrtc::OveruseEstimator::offset

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 58 · function

```
double webrtc::OveruseEstimator::offset() const
```

AST · строки 58–58

```
58 Возвращает offset_
```

<a id="sym-2012510"></a>

## webrtc::OveruseEstimator::num_of_deltas

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 62 · function

```
unsigned int webrtc::OveruseEstimator::num_of_deltas() const
```

AST · строки 62–62

```
62 Возвращает num_of_deltas_
```

<a id="sym-2012511"></a>

## webrtc::OveruseEstimator::UpdateMinFramePeriod

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 65 · prototype

```
double webrtc::OveruseEstimator::UpdateMinFramePeriod(double ts_delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012512"></a>

## webrtc::OveruseEstimator::UpdateNoiseEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/overuse_estimator.h, строка 66 · prototype

```
void webrtc::OveruseEstimator::UpdateNoiseEstimate(double residual,double ts_delta,bool stable_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012513"></a>

## webrtc::PacketArrivalTimeMap::PacketArrivalTimeMap

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 42 · prototype

```
webrtc::PacketArrivalTimeMap::PacketArrivalTimeMap()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012514"></a>

## webrtc::PacketArrivalTimeMap::PacketArrivalTimeMap

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 43 · prototype

```
webrtc::PacketArrivalTimeMap::PacketArrivalTimeMap(const PacketArrivalTimeMap &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012515"></a>

## webrtc::PacketArrivalTimeMap::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 44 · prototype

```
PacketArrivalTimeMap & webrtc::PacketArrivalTimeMap::operator =(const PacketArrivalTimeMap &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012516"></a>

## webrtc::PacketArrivalTimeMap::~PacketArrivalTimeMap

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 45 · prototype

```
webrtc::PacketArrivalTimeMap::~PacketArrivalTimeMap()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012517"></a>

## webrtc::PacketArrivalTimeMap::has_received

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 48 · function

```
bool webrtc::PacketArrivalTimeMap::has_received(int64_t sequence_number) const
```

AST · строки 48–52

```
49 Возвращает sequence_number >= begin_sequence_number() && sequence_number < end_sequence_number() && arrival_times_[Index(sequence_number)] >= Timestamp::Zero()
```

<a id="sym-2012518"></a>

## webrtc::PacketArrivalTimeMap::begin_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 56 · function

```
int64_t webrtc::PacketArrivalTimeMap::begin_sequence_number() const
```

AST · строки 56–56

```
56 Возвращает begin_sequence_number_
```

<a id="sym-2012519"></a>

## webrtc::PacketArrivalTimeMap::end_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 60 · function

```
int64_t webrtc::PacketArrivalTimeMap::end_sequence_number() const
```

AST · строки 60–60

```
60 Возвращает end_sequence_number_
```

<a id="sym-2012520"></a>

## webrtc::PacketArrivalTimeMap::get

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 64 · function

```
Timestamp webrtc::PacketArrivalTimeMap::get(int64_t sequence_number)
```

AST · строки 64–68

```
65 Вызывает RTC_DCHECK_GE(sequence_number, begin_sequence_number())
66 Вызывает RTC_DCHECK_LT(sequence_number, end_sequence_number())
67 Возвращает arrival_times_[Index(sequence_number)]
```

<a id="sym-2012521"></a>

## webrtc::PacketArrivalTimeMap::FindNextAtOrAfter

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 73 · function

```
PacketArrivalTime webrtc::PacketArrivalTimeMap::FindNextAtOrAfter(int64_t sequence_number) const
```

AST · строки 73–83

```
74 Вызывает RTC_DCHECK_GE(sequence_number, begin_sequence_number())
75 Вызывает RTC_DCHECK_LT(sequence_number, end_sequence_number())
76 Цикл с условием — while (true)
77   Объявляет — Timestamp t = arrival_times_[Index(sequence_number)];
78   Если (t >= Timestamp::Zero())
79     Возвращает {.arrival_time = t, .sequence_number = sequence_number}
81   Операция — ++sequence_number
```

<a id="sym-2012522"></a>

## webrtc::PacketArrivalTimeMap::clamp

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 87 · function

```
int64_t webrtc::PacketArrivalTimeMap::clamp(int64_t sequence_number) const
```

AST · строки 87–90

```
88 Возвращает std::clamp(sequence_number, begin_sequence_number(), end_sequence_number())
```

<a id="sym-2012523"></a>

## webrtc::PacketArrivalTimeMap::EraseTo

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 93 · prototype

```
void webrtc::PacketArrivalTimeMap::EraseTo(int64_t sequence_number)
```

Комментарий исходника

```
Erases all elements from the beginning of the map until `sequence_number`.
```

<a id="sym-2012524"></a>

## webrtc::PacketArrivalTimeMap::AddPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 97 · prototype

```
void webrtc::PacketArrivalTimeMap::AddPacket(int64_t sequence_number,Timestamp arrival_time)
```

Комментарий исходника

```
Records the fact that a packet with `sequence_number` arrived at
`arrival_time_ms`.
```

<a id="sym-2012525"></a>

## webrtc::PacketArrivalTimeMap::RemoveOldPackets

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 101 · prototype

```
void webrtc::PacketArrivalTimeMap::RemoveOldPackets(int64_t sequence_number,Timestamp arrival_time_limit)
```

Комментарий исходника

```
Removes packets from the beginning of the map as long as they are received
before `sequence_number` and with an age older than `arrival_time_limit`
```

<a id="sym-2012526"></a>

## webrtc::PacketArrivalTimeMap::Index

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 107 · function

```
int webrtc::PacketArrivalTimeMap::Index(int64_t sequence_number) const
```

AST · строки 107–112

```
111 Возвращает sequence_number & capacity_minus_1_
```

<a id="sym-2012527"></a>

## webrtc::PacketArrivalTimeMap::SetNotReceived

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 114 · prototype

```
void webrtc::PacketArrivalTimeMap::SetNotReceived(int64_t begin_sequence_number_inclusive,int64_t end_sequence_number_exclusive)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012528"></a>

## webrtc::PacketArrivalTimeMap::TrimLeadingNotReceivedEntries

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 117 · prototype

```
void webrtc::PacketArrivalTimeMap::TrimLeadingNotReceivedEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012529"></a>

## webrtc::PacketArrivalTimeMap::AdjustToSize

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 121 · prototype

```
void webrtc::PacketArrivalTimeMap::AdjustToSize(int new_size)
```

Комментарий исходника

```
Adjust capacity to match new_size, may reduce capacity.
On return guarantees capacity >= new_size.
```

<a id="sym-2012530"></a>

## webrtc::PacketArrivalTimeMap::Reallocate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 122 · prototype

```
void webrtc::PacketArrivalTimeMap::Reallocate(int new_capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012531"></a>

## webrtc::PacketArrivalTimeMap::capacity

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 124 · function

```
int webrtc::PacketArrivalTimeMap::capacity() const
```

AST · строки 124–124

```
124 Возвращает capacity_minus_1_ + 1
```

<a id="sym-2012532"></a>

## webrtc::PacketArrivalTimeMap::has_seen_packet

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/packet_arrival_map.h, строка 125 · function

```
bool webrtc::PacketArrivalTimeMap::has_seen_packet() const
```

Результат определяет оператор != для левого операнда arrival_times_ и правого операнда nullptr.

AST · строки 125–125

```
125 Возвращает arrival_times_ != nullptr
```

<a id="sym-2012533"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::RemoteBitrateEstimatorAbsSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 44 · prototype

```
webrtc::RemoteBitrateEstimatorAbsSendTime::RemoteBitrateEstimatorAbsSendTime(RemoteBitrateObserver * observer,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012534"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::RemoteBitrateEstimatorAbsSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 47 · prototype

```
webrtc::RemoteBitrateEstimatorAbsSendTime::RemoteBitrateEstimatorAbsSendTime()
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012535"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::RemoteBitrateEstimatorAbsSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 48 · prototype

```
webrtc::RemoteBitrateEstimatorAbsSendTime::RemoteBitrateEstimatorAbsSendTime(const RemoteBitrateEstimatorAbsSendTime &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012536"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 50 · prototype

```
RemoteBitrateEstimatorAbsSendTime & webrtc::RemoteBitrateEstimatorAbsSendTime::operator =(const RemoteBitrateEstimatorAbsSendTime &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012537"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 55 · prototype

```
void webrtc::RemoteBitrateEstimatorAbsSendTime::IncomingPacket(int64_t arrival_time_ms,size_t payload_size,const RTPHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012538"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::Process

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 58 · prototype

```
TimeDelta webrtc::RemoteBitrateEstimatorAbsSendTime::Process()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012539"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 59 · prototype

```
void webrtc::RemoteBitrateEstimatorAbsSendTime::OnRttUpdate(int64_t avg_rtt_ms,int64_t max_rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012540"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 60 · prototype

```
void webrtc::RemoteBitrateEstimatorAbsSendTime::RemoveStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012541"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::LatestEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 61 · prototype

```
DataRate webrtc::RemoteBitrateEstimatorAbsSendTime::LatestEstimate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012542"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::Probe::Probe

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 65 · function

```
webrtc::RemoteBitrateEstimatorAbsSendTime::Probe::Probe(Timestamp send_time,Timestamp recv_time,DataSize payload_size)
```

AST · строки 65–68

```
66 Инициализирует — : send_time(send_time), recv_time(recv_time), payload_size(payload_size)
68 Пустое тело функции.
```

<a id="sym-2012543"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::Cluster::SendBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 76 · function

```
DataRate webrtc::RemoteBitrateEstimatorAbsSendTime::Cluster::SendBitrate() const
```

AST · строки 76–76

```
76 Возвращает mean_size / send_mean
```

<a id="sym-2012544"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::Cluster::RecvBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 77 · function

```
DataRate webrtc::RemoteBitrateEstimatorAbsSendTime::Cluster::RecvBitrate() const
```

AST · строки 77–77

```
77 Возвращает mean_size / recv_mean
```

<a id="sym-2012545"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::IsWithinClusterBounds

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 89 · prototype

```
bool webrtc::RemoteBitrateEstimatorAbsSendTime::IsWithinClusterBounds(TimeDelta send_delta,const Cluster & cluster_aggregate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012546"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::MaybeAddCluster

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 92 · prototype

```
void webrtc::RemoteBitrateEstimatorAbsSendTime::MaybeAddCluster(const Cluster & cluster_aggregate,std::list<Cluster> & clusters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012547"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::IncomingPacketInfo

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 95 · prototype

```
void webrtc::RemoteBitrateEstimatorAbsSendTime::IncomingPacketInfo(Timestamp arrival_time,uint32_t send_time_24bits,DataSize payload_size,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012548"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::ComputeClusters

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 100 · prototype

```
std::list<Cluster> webrtc::RemoteBitrateEstimatorAbsSendTime::ComputeClusters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012549"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::FindBestProbe

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 102 · prototype

```
const Cluster * webrtc::RemoteBitrateEstimatorAbsSendTime::FindBestProbe(const std::list<Cluster> & clusters) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012550"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::ProcessClusters

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 105 · prototype

```
ProbeResult webrtc::RemoteBitrateEstimatorAbsSendTime::ProcessClusters(Timestamp now)
```

Комментарий исходника

```
Returns true if a probe which changed the estimate was detected.
```

<a id="sym-2012551"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::IsBitrateImproving

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 108 · prototype

```
bool webrtc::RemoteBitrateEstimatorAbsSendTime::IsBitrateImproving(DataRate probe_bitrate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012552"></a>

## webrtc::RemoteBitrateEstimatorAbsSendTime::TimeoutStreams

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_abs_send_time.h, строка 111 · prototype

```
void webrtc::RemoteBitrateEstimatorAbsSendTime::TimeoutStreams(Timestamp now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012553"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RemoteBitrateEstimatorSingleStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 38 · prototype

```
webrtc::RemoteBitrateEstimatorSingleStream::RemoteBitrateEstimatorSingleStream(RemoteBitrateObserver * observer,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012554"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RemoteBitrateEstimatorSingleStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 41 · prototype

```
webrtc::RemoteBitrateEstimatorSingleStream::RemoteBitrateEstimatorSingleStream()
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012555"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RemoteBitrateEstimatorSingleStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 42 · prototype

```
webrtc::RemoteBitrateEstimatorSingleStream::RemoteBitrateEstimatorSingleStream(const RemoteBitrateEstimatorSingleStream &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012556"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 44 · prototype

```
RemoteBitrateEstimatorSingleStream & webrtc::RemoteBitrateEstimatorSingleStream::operator =(const RemoteBitrateEstimatorSingleStream &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012557"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 49 · prototype

```
void webrtc::RemoteBitrateEstimatorSingleStream::IncomingPacket(int64_t arrival_time_ms,size_t payload_size,const RTPHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012558"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::Process

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 52 · prototype

```
TimeDelta webrtc::RemoteBitrateEstimatorSingleStream::Process()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012559"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 53 · prototype

```
void webrtc::RemoteBitrateEstimatorSingleStream::OnRttUpdate(int64_t avg_rtt_ms,int64_t max_rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012560"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RemoveStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 54 · prototype

```
void webrtc::RemoteBitrateEstimatorSingleStream::RemoveStream(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012561"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::LatestEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 55 · prototype

```
DataRate webrtc::RemoteBitrateEstimatorSingleStream::LatestEstimate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012562"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::UpdateEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 63 · prototype

```
void webrtc::RemoteBitrateEstimatorSingleStream::UpdateEstimate(int64_t time_now)
```

Комментарий исходника

```
Triggers a new estimate calculation.
```

<a id="sym-2012563"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::GetSsrcs

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 65 · prototype

```
void webrtc::RemoteBitrateEstimatorSingleStream::GetSsrcs(std::vector<uint32_t> * ssrcs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012564"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::GetRemoteRate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 70 · prototype

```
AimdRateControl * webrtc::RemoteBitrateEstimatorSingleStream::GetRemoteRate()
```

Комментарий исходника

```
Returns `remote_rate_` if the pointed to object exists,
otherwise creates it.
```

<a id="sym-2012565"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 74 · prototype

```
SsrcOveruseEstimatorMap overuse_detectors_ webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012566"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 75 · prototype

```
RateStatistics incoming_bitrate_ webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012567"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 76 · prototype

```
uint32_t last_valid_incoming_bitrate_ webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012568"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 77 · prototype

```
std::unique_ptr<AimdRateControl> remote_rate_ webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012569"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 78 · prototype

```
RemoteBitrateObserver * const observer_ webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012570"></a>

## webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_single_stream.h, строка 81 · prototype

```
int64_t process_interval_ms_ webrtc::RemoteBitrateEstimatorSingleStream::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012571"></a>

## webrtc::testing::TestBitrateObserver::TestBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 29 · function

```
webrtc::testing::TestBitrateObserver::TestBitrateObserver()
```

AST · строки 29–29

```
29 Инициализирует — : updated_(false), latest_bitrate_(0)
29 Пустое тело функции.
```

<a id="sym-2012572"></a>

## webrtc::testing::TestBitrateObserver::~TestBitrateObserver

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 30 · function

```
webrtc::testing::TestBitrateObserver::~TestBitrateObserver()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2012573"></a>

## webrtc::testing::TestBitrateObserver::OnReceiveBitrateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 32 · prototype

```
void webrtc::testing::TestBitrateObserver::OnReceiveBitrateChanged(const std::vector<uint32_t> & ssrcs,uint32_t bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012574"></a>

## webrtc::testing::TestBitrateObserver::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 35 · function

```
void webrtc::testing::TestBitrateObserver::Reset()
```

Выполняет присваивание updated_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в updated_ значение false
```

<a id="sym-2012575"></a>

## webrtc::testing::TestBitrateObserver::updated

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 37 · function

```
bool webrtc::testing::TestBitrateObserver::updated() const
```

AST · строки 37–37

```
37 Возвращает updated_
```

<a id="sym-2012576"></a>

## webrtc::testing::TestBitrateObserver::latest_bitrate

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 39 · function

```
uint32_t webrtc::testing::TestBitrateObserver::latest_bitrate() const
```

AST · строки 39–39

```
39 Возвращает latest_bitrate_
```

<a id="sym-2012577"></a>

## webrtc::testing::RtpStream::RtpStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 67 · prototype

```
webrtc::testing::RtpStream::RtpStream(int fps,int bitrate_bps,uint32_t ssrc,uint32_t frequency,uint32_t timestamp_offset,int64_t rtcp_receive_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012578"></a>

## webrtc::testing::RtpStream::RtpStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 74 · prototype

```
webrtc::testing::RtpStream::RtpStream(const RtpStream &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012579"></a>

## webrtc::testing::RtpStream::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 75 · prototype

```
RtpStream & webrtc::testing::RtpStream::operator =(const RtpStream &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012580"></a>

## webrtc::testing::RtpStream::set_rtp_timestamp_offset

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 77 · prototype

```
void webrtc::testing::RtpStream::set_rtp_timestamp_offset(uint32_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012581"></a>

## webrtc::testing::RtpStream::GenerateFrame

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 82 · prototype

```
int64_t webrtc::testing::RtpStream::GenerateFrame(int64_t time_now_us,PacketList * packets)
```

Комментарий исходника

```
Generates a new frame for this stream. If called too soon after the
previous frame, no frame will be generated. The frame is split into
packets.
```

<a id="sym-2012582"></a>

## webrtc::testing::RtpStream::next_rtp_time

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 85 · prototype

```
int64_t webrtc::testing::RtpStream::next_rtp_time() const
```

Комментарий исходника

```
The send-side time when the next frame can be generated.
```

<a id="sym-2012583"></a>

## webrtc::testing::RtpStream::Rtcp

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 88 · prototype

```
RtcpPacket * webrtc::testing::RtpStream::Rtcp(int64_t time_now_us)
```

Комментарий исходника

```
Generates an RTCP packet.
```

<a id="sym-2012584"></a>

## webrtc::testing::RtpStream::set_bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 90 · prototype

```
void webrtc::testing::RtpStream::set_bitrate_bps(int bitrate_bps)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012585"></a>

## webrtc::testing::RtpStream::bitrate_bps

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 92 · prototype

```
int webrtc::testing::RtpStream::bitrate_bps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012586"></a>

## webrtc::testing::RtpStream::ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 94 · prototype

```
uint32_t webrtc::testing::RtpStream::ssrc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012587"></a>

## webrtc::testing::RtpStream::Compare

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 96 · prototype

```
bool webrtc::testing::RtpStream::Compare(const std::pair<uint32_t,RtpStream * > & left,const std::pair<uint32_t,RtpStream * > & right)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012588"></a>

## webrtc::testing::StreamGenerator::StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 116 · prototype

```
webrtc::testing::StreamGenerator::StreamGenerator(int capacity,int64_t time_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012589"></a>

## webrtc::testing::StreamGenerator::~StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 118 · prototype

```
webrtc::testing::StreamGenerator::~StreamGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012590"></a>

## webrtc::testing::StreamGenerator::StreamGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 120 · prototype

```
webrtc::testing::StreamGenerator::StreamGenerator(const StreamGenerator &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012591"></a>

## webrtc::testing::StreamGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 121 · prototype

```
StreamGenerator & webrtc::testing::StreamGenerator::operator =(const StreamGenerator &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012592"></a>

## webrtc::testing::StreamGenerator::AddStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 124 · prototype

```
void webrtc::testing::StreamGenerator::AddStream(RtpStream * stream)
```

Комментарий исходника

```
Add a new stream.
```

<a id="sym-2012593"></a>

## webrtc::testing::StreamGenerator::set_capacity_bps

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 127 · prototype

```
void webrtc::testing::StreamGenerator::set_capacity_bps(int capacity_bps)
```

Комментарий исходника

```
Set the link capacity.
```

<a id="sym-2012594"></a>

## webrtc::testing::StreamGenerator::SetBitrateBps

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 131 · prototype

```
void webrtc::testing::StreamGenerator::SetBitrateBps(int bitrate_bps)
```

Комментарий исходника

```
Divides `bitrate_bps` among all streams. The allocated bitrate per stream
is decided by the initial allocation ratios.
```

<a id="sym-2012595"></a>

## webrtc::testing::StreamGenerator::set_rtp_timestamp_offset

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 134 · prototype

```
void webrtc::testing::StreamGenerator::set_rtp_timestamp_offset(uint32_t ssrc,uint32_t offset)
```

Комментарий исходника

```
Set the RTP timestamp offset for the stream identified by `ssrc`.
```

<a id="sym-2012596"></a>

## webrtc::testing::StreamGenerator::GenerateFrame

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 138 · prototype

```
int64_t webrtc::testing::StreamGenerator::GenerateFrame(RtpStream::PacketList * packets,int64_t time_now_us)
```

Комментарий исходника

```
TODO(holmer): Break out the channel simulation part from this class to make
it possible to simulate different types of channels.
```

<a id="sym-2012597"></a>

## webrtc::RemoteBitrateEstimatorTest::RemoteBitrateEstimatorTest

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 154 · prototype

```
webrtc::RemoteBitrateEstimatorTest::RemoteBitrateEstimatorTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012598"></a>

## webrtc::RemoteBitrateEstimatorTest::~RemoteBitrateEstimatorTest

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 155 · prototype

```
webrtc::RemoteBitrateEstimatorTest::~RemoteBitrateEstimatorTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012599"></a>

## webrtc::RemoteBitrateEstimatorTest::RemoteBitrateEstimatorTest

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 157 · prototype

```
webrtc::RemoteBitrateEstimatorTest::RemoteBitrateEstimatorTest(const RemoteBitrateEstimatorTest &)
```

Явное объявление · строки 157–157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012600"></a>

## webrtc::RemoteBitrateEstimatorTest::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 158 · prototype

```
RemoteBitrateEstimatorTest & webrtc::RemoteBitrateEstimatorTest::operator =(const RemoteBitrateEstimatorTest &)
```

Явное объявление · строки 158–158

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012601"></a>

## webrtc::RemoteBitrateEstimatorTest::SetUp

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 162 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::SetUp()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012602"></a>

## webrtc::RemoteBitrateEstimatorTest::AddDefaultStream

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 164 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::AddDefaultStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012603"></a>

## webrtc::RemoteBitrateEstimatorTest::AbsSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 170 · prototype

```
uint32_t webrtc::RemoteBitrateEstimatorTest::AbsSendTime(int64_t t,int64_t denom)
```

Комментарий исходника

```
Helper to convert some time format to resolution used in absolute send time
header extension, rounded upwards. `t` is the time to convert, in some
resolution. `denom` is the value to divide `t` by to get whole seconds,
e.g. `denom` = 1000 if `t` is in milliseconds.
```

<a id="sym-2012604"></a>

## webrtc::RemoteBitrateEstimatorTest::AddAbsSendTime

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 173 · prototype

```
uint32_t webrtc::RemoteBitrateEstimatorTest::AddAbsSendTime(uint32_t t1,uint32_t t2)
```

Комментарий исходника

```
Helper to add two absolute send time values and keep it less than 1<<24.
```

<a id="sym-2012605"></a>

## webrtc::RemoteBitrateEstimatorTest::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 178 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::IncomingPacket(uint32_t ssrc,size_t payload_size,int64_t arrival_time,uint32_t rtp_timestamp,uint32_t absolute_send_time)
```

Комментарий исходника

```
Helper to create an RTPHeader containing the relevant data for the
estimator (all other fields are cleared) and call IncomingPacket on the
estimator.
```

<a id="sym-2012606"></a>

## webrtc::RemoteBitrateEstimatorTest::GenerateAndProcessFrame

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 190 · prototype

```
bool webrtc::RemoteBitrateEstimatorTest::GenerateAndProcessFrame(uint32_t ssrc,uint32_t bitrate_bps)
```

Комментарий исходника

```
Generates a frame of packets belonging to a stream at a given bitrate and
with a given ssrc. The stream is pushed through a very simple simulated
network, and is then given to the receive-side bandwidth estimator.
Returns true if an over-use was seen, false otherwise.
The StreamGenerator::updated() should be used to check for any changes in
target bitrate after the call to this function.
```

<a id="sym-2012607"></a>

## webrtc::RemoteBitrateEstimatorTest::SteadyStateRun

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 196 · prototype

```
uint32_t webrtc::RemoteBitrateEstimatorTest::SteadyStateRun(uint32_t ssrc,int number_of_frames,uint32_t start_bitrate,uint32_t min_bitrate,uint32_t max_bitrate,uint32_t target_bitrate)
```

Комментарий исходника

```
Run the bandwidth estimator with a stream of `number_of_frames` frames, or
until it reaches `target_bitrate`.
Can for instance be used to run the estimator for some time to get it
into a steady state.
```

<a id="sym-2012608"></a>

## webrtc::RemoteBitrateEstimatorTest::TestTimestampGroupingTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 203 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::TestTimestampGroupingTestHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012609"></a>

## webrtc::RemoteBitrateEstimatorTest::TestWrappingHelper

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 205 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::TestWrappingHelper(int silence_time_s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012610"></a>

## webrtc::RemoteBitrateEstimatorTest::InitialBehaviorTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 207 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::InitialBehaviorTestHelper(uint32_t expected_converge_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012611"></a>

## webrtc::RemoteBitrateEstimatorTest::RateIncreaseReorderingTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 208 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::RateIncreaseReorderingTestHelper(uint32_t expected_bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012612"></a>

## webrtc::RemoteBitrateEstimatorTest::RateIncreaseRtpTimestampsTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 209 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::RateIncreaseRtpTimestampsTestHelper(int expected_iterations)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012613"></a>

## webrtc::RemoteBitrateEstimatorTest::CapacityDropTestHelper

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_bitrate_estimator_unittest_helper.h, строка 210 · prototype

```
void webrtc::RemoteBitrateEstimatorTest::CapacityDropTestHelper(int number_of_streams,bool wrap_time_stamp,uint32_t expected_bitrate_drop_delta,int64_t receiver_clock_offset_change_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012614"></a>

## webrtc::RemoteEstimatorProxy::RemoteEstimatorProxy

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 44 · prototype

```
webrtc::RemoteEstimatorProxy::RemoteEstimatorProxy(TransportFeedbackSender feedback_sender,const FieldTrialsView * key_value_config,NetworkStateEstimator * network_state_estimator)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012615"></a>

## webrtc::RemoteEstimatorProxy::~RemoteEstimatorProxy

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 47 · prototype

```
webrtc::RemoteEstimatorProxy::~RemoteEstimatorProxy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012616"></a>

## webrtc::RemoteEstimatorProxy::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 57 · prototype

```
void webrtc::RemoteEstimatorProxy::IncomingPacket(Packet packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012617"></a>

## webrtc::RemoteEstimatorProxy::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 59 · prototype

```
void webrtc::RemoteEstimatorProxy::IncomingPacket(int64_t arrival_time_ms,size_t payload_size,const RTPHeader & header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012618"></a>

## webrtc::RemoteEstimatorProxy::Process

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 65 · prototype

```
TimeDelta webrtc::RemoteEstimatorProxy::Process(Timestamp now)
```

Комментарий исходника

```
Sends periodic feedback if it is time to send it.
Returns time until next call to Process should be made.
```

<a id="sym-2012619"></a>

## webrtc::RemoteEstimatorProxy::OnBitrateChanged

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 67 · prototype

```
void webrtc::RemoteEstimatorProxy::OnBitrateChanged(int bitrate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012620"></a>

## webrtc::RemoteEstimatorProxy::SetSendPeriodicFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 68 · prototype

```
void webrtc::RemoteEstimatorProxy::SetSendPeriodicFeedback(bool send_periodic_feedback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012621"></a>

## webrtc::RemoteEstimatorProxy::SetTransportOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 69 · prototype

```
void webrtc::RemoteEstimatorProxy::SetTransportOverhead(DataSize overhead_per_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012622"></a>

## webrtc::RemoteEstimatorProxy::TransportWideFeedbackConfig::TransportWideFeedbackConfig

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 79 · function

```
webrtc::RemoteEstimatorProxy::TransportWideFeedbackConfig::TransportWideFeedbackConfig(const FieldTrialsView * key_value_config)
```

AST · строки 79–85

```
81 Вызывает ParseFieldTrial({&back_window, &min_interval, &max_interval, &default_interval, &bandwidth_fraction}, key_value_config->Lookup( "WebRTC-Bwe-TransportWideFeedbackIntervals"))
```

<a id="sym-2012623"></a>

## webrtc::RemoteEstimatorProxy::MaybeCullOldPackets

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 88 · prototype

```
void webrtc::RemoteEstimatorProxy::MaybeCullOldPackets(int64_t sequence_number,Timestamp arrival_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012624"></a>

## webrtc::RemoteEstimatorProxy::SendPeriodicFeedbacks

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 90 · prototype

```
void webrtc::RemoteEstimatorProxy::SendPeriodicFeedbacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012625"></a>

## webrtc::RemoteEstimatorProxy::SendFeedbackOnRequest

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 91 · prototype

```
void webrtc::RemoteEstimatorProxy::SendFeedbackOnRequest(int64_t sequence_number,const FeedbackRequest & feedback_request)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012626"></a>

## webrtc::RemoteEstimatorProxy::MaybeBuildFeedbackPacket

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/remote_estimator_proxy.h, строка 107 · prototype

```
std::unique_ptr<rtcp::TransportFeedback> webrtc::RemoteEstimatorProxy::MaybeBuildFeedbackPacket(bool include_timestamps,int64_t begin_sequence_number_inclusive,int64_t end_sequence_number_exclusive,bool is_periodic_update)
```

Комментарий исходника

```
Returns a Transport Feedback packet with information about as many packets
that has been received between [`begin_sequence_number_incl`,
`end_sequence_number_excl`) that can fit in it. If `is_periodic_update`,
this represents sending a periodic feedback message, which will make it
update the `periodic_window_start_seq_` variable with the first packet that
was not included in the feedback packet, so that the next update can
continue from that sequence number.

If no incoming packets were added, nullptr is returned.

`include_timestamps` decide if the returned TransportFeedback should
include timestamps.
```

<a id="sym-2012627"></a>

## webrtc::testing::bwe::Logging::Context::Context

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 262 · prototype

```
webrtc::testing::bwe::Logging::Context::Context(uint32_t name,int64_t timestamp_ms,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012628"></a>

## webrtc::testing::bwe::Logging::Context::Context

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 263 · prototype

```
webrtc::testing::bwe::Logging::Context::Context(const std::string & name,int64_t timestamp_ms,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012629"></a>

## webrtc::testing::bwe::Logging::Context::Context

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 264 · prototype

```
webrtc::testing::bwe::Logging::Context::Context(const char * name,int64_t timestamp_ms,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012630"></a>

## webrtc::testing::bwe::Logging::Context::Context

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 266 · prototype

```
webrtc::testing::bwe::Logging::Context::Context()
```

Явное объявление · строки 266–266

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012631"></a>

## webrtc::testing::bwe::Logging::Context::Context

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 267 · prototype

```
webrtc::testing::bwe::Logging::Context::Context(const Context &)
```

Явное объявление · строки 267–267

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012632"></a>

## webrtc::testing::bwe::Logging::Context::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 268 · prototype

```
Context & webrtc::testing::bwe::Logging::Context::operator =(const Context &)
```

Явное объявление · строки 268–268

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012633"></a>

## webrtc::testing::bwe::Logging::Context::~Context

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 269 · prototype

```
webrtc::testing::bwe::Logging::Context::~Context()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012634"></a>

## webrtc::testing::bwe::Logging::GetInstance

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 272 · prototype

```
Logging * webrtc::testing::bwe::Logging::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012635"></a>

## webrtc::testing::bwe::Logging::SetGlobalContext

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 274 · prototype

```
void webrtc::testing::bwe::Logging::SetGlobalContext(uint32_t name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012636"></a>

## webrtc::testing::bwe::Logging::SetGlobalContext

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 275 · prototype

```
void webrtc::testing::bwe::Logging::SetGlobalContext(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012637"></a>

## webrtc::testing::bwe::Logging::SetGlobalContext

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 276 · prototype

```
void webrtc::testing::bwe::Logging::SetGlobalContext(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012638"></a>

## webrtc::testing::bwe::Logging::SetGlobalEnable

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 277 · prototype

```
void webrtc::testing::bwe::Logging::SetGlobalEnable(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012639"></a>

## webrtc::testing::bwe::Logging::Log

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 284 · prototype

```
void webrtc::testing::bwe::Logging::Log(const char format[],...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012640"></a>

## webrtc::testing::bwe::Logging::Plot

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 285 · prototype

```
void webrtc::testing::bwe::Logging::Plot(int figure,const std::string & name,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012641"></a>

## webrtc::testing::bwe::Logging::Plot

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 286 · prototype

```
void webrtc::testing::bwe::Logging::Plot(int figure,const std::string & name,double value,const std::string & alg_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012642"></a>

## webrtc::testing::bwe::Logging::Plot

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 290 · prototype

```
void webrtc::testing::bwe::Logging::Plot(int figure,const std::string & name,double value,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012643"></a>

## webrtc::testing::bwe::Logging::Plot

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 291 · prototype

```
void webrtc::testing::bwe::Logging::Plot(int figure,const std::string & name,double value,uint32_t ssrc,const std::string & alg_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012644"></a>

## webrtc::testing::bwe::Logging::PlotBar

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 296 · prototype

```
void webrtc::testing::bwe::Logging::PlotBar(int figure,const std::string & name,double value,int flow_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012645"></a>

## webrtc::testing::bwe::Logging::PlotBaselineBar

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 297 · prototype

```
void webrtc::testing::bwe::Logging::PlotBaselineBar(int figure,const std::string & name,double value,int flow_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012646"></a>

## webrtc::testing::bwe::Logging::PlotErrorBar

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 301 · prototype

```
void webrtc::testing::bwe::Logging::PlotErrorBar(int figure,const std::string & name,double value,double ylow,double yhigh,const std::string & error_title,int flow_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012647"></a>

## webrtc::testing::bwe::Logging::PlotLimitErrorBar

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 309 · prototype

```
void webrtc::testing::bwe::Logging::PlotLimitErrorBar(int figure,const std::string & name,double value,double ylow,double yhigh,const std::string & error_title,double ymax,const std::string & limit_title,int flow_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012648"></a>

## webrtc::testing::bwe::Logging::PlotLabel

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 318 · prototype

```
void webrtc::testing::bwe::Logging::PlotLabel(int figure,const std::string & title,const std::string & y_label,int num_flows)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012649"></a>

## webrtc::testing::bwe::Logging::State::State

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 325 · prototype

```
webrtc::testing::bwe::Logging::State::State()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012650"></a>

## webrtc::testing::bwe::Logging::State::State

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 326 · prototype

```
webrtc::testing::bwe::Logging::State::State(const std::string & new_tag,int64_t timestamp_ms,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012651"></a>

## webrtc::testing::bwe::Logging::State::MergePrevious

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 327 · prototype

```
void webrtc::testing::bwe::Logging::State::MergePrevious(const State & previous)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012652"></a>

## webrtc::testing::bwe::Logging::ThreadState::ThreadState

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 334 · prototype

```
webrtc::testing::bwe::Logging::ThreadState::ThreadState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012653"></a>

## webrtc::testing::bwe::Logging::ThreadState::~ThreadState

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 335 · prototype

```
webrtc::testing::bwe::Logging::ThreadState::~ThreadState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012654"></a>

## webrtc::testing::bwe::Logging::Logging

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 341 · prototype

```
webrtc::testing::bwe::Logging::Logging()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012655"></a>

## webrtc::testing::bwe::Logging::~Logging

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 342 · prototype

```
webrtc::testing::bwe::Logging::~Logging()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012656"></a>

## webrtc::testing::bwe::Logging::Logging

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 344 · prototype

```
webrtc::testing::bwe::Logging::Logging(const Logging &)
```

Явное объявление · строки 344–344

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012657"></a>

## webrtc::testing::bwe::Logging::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 345 · prototype

```
Logging & webrtc::testing::bwe::Logging::operator =(const Logging &)
```

Явное объявление · строки 345–345

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012658"></a>

## webrtc::testing::bwe::Logging::PushState

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 347 · prototype

```
void webrtc::testing::bwe::Logging::PushState(const std::string & append_to_tag,int64_t timestamp_ms,bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012659"></a>

## webrtc::testing::bwe::Logging::PopState

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/test/bwe_test_logging.h, строка 350 · prototype

```
void webrtc::testing::bwe::Logging::PopState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012660"></a>

## ParseArgsAndSetupRtpReader

Source/ThirdParty/WebRTC/5414/Include/modules/remote_bitrate_estimator/tools/bwe_rtp.h, строка 19 · prototype

```
bool ParseArgsAndSetupRtpReader(int argc,char ** argv,std::unique_ptr<webrtc::test::RtpFileReader> & rtp_reader,webrtc::RtpHeaderExtensionMap & rtp_header_extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012661"></a>

## webrtc::FlexfecReceiver::FlexfecReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 32 · prototype

```
webrtc::FlexfecReceiver::FlexfecReceiver(uint32_t ssrc,uint32_t protected_media_ssrc,RecoveredPacketReceiver * recovered_packet_receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012662"></a>

## webrtc::FlexfecReceiver::FlexfecReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 35 · prototype

```
webrtc::FlexfecReceiver::FlexfecReceiver(Clock * clock,uint32_t ssrc,uint32_t protected_media_ssrc,RecoveredPacketReceiver * recovered_packet_receiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012663"></a>

## webrtc::FlexfecReceiver::~FlexfecReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 39 · prototype

```
webrtc::FlexfecReceiver::~FlexfecReceiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012664"></a>

## webrtc::FlexfecReceiver::OnRtpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 44 · prototype

```
void webrtc::FlexfecReceiver::OnRtpPacket(const RtpPacketReceived & packet)
```

Комментарий исходника

```
Inserts a received packet (can be either media or FlexFEC) into the
internal buffer, and sends the received packets to the erasure code.
All newly recovered packets are sent back through the callback.
```

<a id="sym-2012665"></a>

## webrtc::FlexfecReceiver::GetPacketCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 47 · prototype

```
FecPacketCounter webrtc::FlexfecReceiver::GetPacketCounter() const
```

Комментарий исходника

```
Returns a counter describing the added and recovered packets.
```

<a id="sym-2012666"></a>

## webrtc::FlexfecReceiver::AddReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 51 · prototype

```
std::unique_ptr<ForwardErrorCorrection::ReceivedPacket> webrtc::FlexfecReceiver::AddReceivedPacket(const RtpPacketReceived & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012667"></a>

## webrtc::FlexfecReceiver::ProcessReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 53 · prototype

```
void webrtc::FlexfecReceiver::ProcessReceivedPacket(const ForwardErrorCorrection::ReceivedPacket & received_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012668"></a>

## webrtc::FlexfecReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 63 · prototype

```
std::unique_ptr<ForwardErrorCorrection> erasure_code_ webrtc::FlexfecReceiver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012669"></a>

## webrtc::FlexfecReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 65 · prototype

```
ForwardErrorCorrection::RecoveredPacketList recovered_packets_ webrtc::FlexfecReceiver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012670"></a>

## webrtc::FlexfecReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 70 · prototype

```
int64_t last_recovered_packet_ms_ webrtc::FlexfecReceiver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012671"></a>

## webrtc::FlexfecReceiver::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_receiver.h, строка 71 · prototype

```
FecPacketCounter packet_counter_ webrtc::FlexfecReceiver::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012672"></a>

## webrtc::FlexfecSender::FlexfecSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 40 · prototype

```
webrtc::FlexfecSender::FlexfecSender(int payload_type,uint32_t ssrc,uint32_t protected_media_ssrc,absl::string_view mid,const std::vector<RtpExtension> & rtp_header_extensions,rtc::ArrayView<const RtpExtensionSize> extension_sizes,const RtpState * rtp_state,Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012673"></a>

## webrtc::FlexfecSender::~FlexfecSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 48 · prototype

```
webrtc::FlexfecSender::~FlexfecSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012674"></a>

## webrtc::FlexfecSender::GetFecType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 50 · function

```
FecType webrtc::FlexfecSender::GetFecType() const
```

AST · строки 50–52

```
51 Возвращает VideoFecGenerator::FecType::kFlexFec
```

<a id="sym-2012675"></a>

## webrtc::FlexfecSender::FecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 53 · function

```
absl::optional<uint32_t> webrtc::FlexfecSender::FecSsrc()
```

AST · строки 53–53

```
53 Возвращает ssrc_
```

<a id="sym-2012676"></a>

## webrtc::FlexfecSender::SetProtectionParameters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 57 · prototype

```
void webrtc::FlexfecSender::SetProtectionParameters(const FecProtectionParams & delta_params,const FecProtectionParams & key_params)
```

Комментарий исходника

```
Sets the FEC rate, max frames sent before FEC packets are sent,
and what type of generator matrices are used.
```

<a id="sym-2012677"></a>

## webrtc::FlexfecSender::AddPacketAndGenerateFec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 63 · prototype

```
void webrtc::FlexfecSender::AddPacketAndGenerateFec(const RtpPacketToSend & packet)
```

Комментарий исходника

```
Adds a media packet to the internal buffer. When enough media packets
have been added, the FEC packets are generated and stored internally.
These FEC packets are then obtained by calling GetFecPackets().
```

<a id="sym-2012678"></a>

## webrtc::FlexfecSender::GetFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 66 · prototype

```
std::vector<std::unique_ptr<RtpPacketToSend>> webrtc::FlexfecSender::GetFecPackets()
```

Комментарий исходника

```
Returns generated FlexFEC packets.
```

<a id="sym-2012679"></a>

## webrtc::FlexfecSender::MaxPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 69 · prototype

```
size_t webrtc::FlexfecSender::MaxPacketOverhead() const
```

Комментарий исходника

```
Returns the overhead, per packet, for FlexFEC.
```

<a id="sym-2012680"></a>

## webrtc::FlexfecSender::CurrentFecRate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 71 · prototype

```
DataRate webrtc::FlexfecSender::CurrentFecRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012681"></a>

## webrtc::FlexfecSender::GetRtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 74 · prototype

```
absl::optional<RtpState> webrtc::FlexfecSender::GetRtpState()
```

Комментарий исходника

```
Only called on the VideoSendStream queue, after operation has shut down.
```

<a id="sym-2012682"></a>

## webrtc::FlexfecSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/flexfec_sender.h, строка 98 · prototype

```
RateStatistics fec_bitrate_ webrtc::FlexfecSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012683"></a>

## webrtc::ReceiveStatisticsProvider::~ReceiveStatisticsProvider

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 30 · prototype

```
webrtc::ReceiveStatisticsProvider::~ReceiveStatisticsProvider()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012684"></a>

## webrtc::ReceiveStatisticsProvider::RtcpReportBlocks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 33 · prototype

```
std::vector<rtcp::ReportBlock> webrtc::ReceiveStatisticsProvider::RtcpReportBlocks(size_t max_blocks)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012685"></a>

## webrtc::StreamStatistician::~StreamStatistician

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 39 · prototype

```
webrtc::StreamStatistician::~StreamStatistician()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012686"></a>

## webrtc::StreamStatistician::GetStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 41 · prototype

```
RtpReceiveStats webrtc::StreamStatistician::GetStats() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012687"></a>

## webrtc::StreamStatistician::GetFractionLostInPercent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 44 · prototype

```
absl::optional<int> webrtc::StreamStatistician::GetFractionLostInPercent() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012688"></a>

## webrtc::StreamStatistician::GetReceiveStreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 49 · prototype

```
StreamDataCounters webrtc::StreamStatistician::GetReceiveStreamDataCounters() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012689"></a>

## webrtc::StreamStatistician::BitrateReceived

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 51 · prototype

```
uint32_t webrtc::StreamStatistician::BitrateReceived() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012690"></a>

## webrtc::ReceiveStatistics::~ReceiveStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 57 · prototype

```
webrtc::ReceiveStatistics::~ReceiveStatistics()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012691"></a>

## webrtc::ReceiveStatistics::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 61 · prototype

```
std::unique_ptr<ReceiveStatistics> webrtc::ReceiveStatistics::Create(Clock * clock)
```

Комментарий исходника

```
Returns a thread-safe instance of ReceiveStatistics.
https://chromium.googlesource.com/chromium/src/+/lkgr/docs/threading_and_tasks.md#threading-lexicon
```

<a id="sym-2012692"></a>

## webrtc::ReceiveStatistics::CreateThreadCompatible

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 63 · prototype

```
std::unique_ptr<ReceiveStatistics> webrtc::ReceiveStatistics::CreateThreadCompatible(Clock * clock)
```

Комментарий исходника

```
Returns a thread-compatible instance of ReceiveStatistics.
```

<a id="sym-2012693"></a>

## webrtc::ReceiveStatistics::GetStatistician

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 67 · prototype

```
StreamStatistician * webrtc::ReceiveStatistics::GetStatistician(uint32_t ssrc) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012694"></a>

## webrtc::ReceiveStatistics::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 72 · prototype

```
void webrtc::ReceiveStatistics::SetMaxReorderingThreshold(int max_reordering_threshold)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012695"></a>

## webrtc::ReceiveStatistics::SetMaxReorderingThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 75 · prototype

```
void webrtc::ReceiveStatistics::SetMaxReorderingThreshold(uint32_t ssrc,int max_reordering_threshold)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012696"></a>

## webrtc::ReceiveStatistics::EnableRetransmitDetection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/receive_statistics.h, строка 79 · prototype

```
void webrtc::ReceiveStatistics::EnableRetransmitDetection(uint32_t ssrc,bool enable)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012697"></a>

## webrtc::RemoteNtpTimeEstimator::RemoteNtpTimeEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 32 · prototype

```
webrtc::RemoteNtpTimeEstimator::RemoteNtpTimeEstimator(Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012698"></a>

## webrtc::RemoteNtpTimeEstimator::RemoteNtpTimeEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 33 · prototype

```
webrtc::RemoteNtpTimeEstimator::RemoteNtpTimeEstimator(const RemoteNtpTimeEstimator &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012699"></a>

## webrtc::RemoteNtpTimeEstimator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 34 · prototype

```
RemoteNtpTimeEstimator & webrtc::RemoteNtpTimeEstimator::operator =(const RemoteNtpTimeEstimator &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012700"></a>

## webrtc::RemoteNtpTimeEstimator::~RemoteNtpTimeEstimator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 35 · prototype

```
webrtc::RemoteNtpTimeEstimator::~RemoteNtpTimeEstimator()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012701"></a>

## webrtc::RemoteNtpTimeEstimator::UpdateRtcpTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 39 · prototype

```
bool webrtc::RemoteNtpTimeEstimator::UpdateRtcpTimestamp(TimeDelta rtt,NtpTime sender_send_time,uint32_t rtp_timestamp)
```

Комментарий исходника

```
Updates the estimator with round trip time `rtt` and
new NTP time <-> RTP timestamp mapping from an RTCP sender report.
```

<a id="sym-2012702"></a>

## webrtc::RemoteNtpTimeEstimator::Estimate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 45 · function

```
int64_t webrtc::RemoteNtpTimeEstimator::Estimate(uint32_t rtp_timestamp)
```

AST · строки 45–51

```
46 Объявляет — NtpTime ntp_time = EstimateNtp(rtp_timestamp);
47 Если (!ntp_time.Valid())
48   Возвращает -1
50 Возвращает ntp_time.ToMs()
```

<a id="sym-2012703"></a>

## webrtc::RemoteNtpTimeEstimator::EstimateNtp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 55 · prototype

```
NtpTime webrtc::RemoteNtpTimeEstimator::EstimateNtp(uint32_t rtp_timestamp)
```

Комментарий исходника

```
Estimates the NTP timestamp in local timebase from `rtp_timestamp`.
Returns invalid NtpTime (i.e. NtpTime(0)) on failure.
```

<a id="sym-2012704"></a>

## webrtc::RemoteNtpTimeEstimator::EstimateRemoteToLocalClockOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/remote_ntp_time_estimator.h, строка 61 · prototype

```
absl::optional<int64_t> webrtc::RemoteNtpTimeEstimator::EstimateRemoteToLocalClockOffset()
```

Комментарий исходника

```
Estimates the offset between the remote clock and the
local one. This is equal to local NTP clock - remote NTP clock.
The offset is returned in ntp time resolution, i.e. 1/2^32 sec ~= 0.2 ns.
Returns nullopt on failure.
```

<a id="sym-2012705"></a>

## webrtc::ReportBlockData::ReportBlockData

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 20 · prototype

```
webrtc::ReportBlockData::ReportBlockData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012706"></a>

## webrtc::ReportBlockData::report_block

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 22 · function

```
const RTCPReportBlock & webrtc::ReportBlockData::report_block() const
```

Границы Ctags · строки 22–22

```
22 Возвращает report_block_
```

<a id="sym-2012707"></a>

## webrtc::ReportBlockData::report_block_timestamp_utc_us

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 23 · function

```
int64_t webrtc::ReportBlockData::report_block_timestamp_utc_us() const
```

AST · строки 23–25

```
24 Возвращает report_block_timestamp_utc_us_
```

<a id="sym-2012708"></a>

## webrtc::ReportBlockData::last_rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 26 · function

```
int64_t webrtc::ReportBlockData::last_rtt_ms() const
```

AST · строки 26–26

```
26 Возвращает last_rtt_ms_
```

<a id="sym-2012709"></a>

## webrtc::ReportBlockData::min_rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 27 · function

```
int64_t webrtc::ReportBlockData::min_rtt_ms() const
```

AST · строки 27–27

```
27 Возвращает min_rtt_ms_
```

<a id="sym-2012710"></a>

## webrtc::ReportBlockData::max_rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 28 · function

```
int64_t webrtc::ReportBlockData::max_rtt_ms() const
```

AST · строки 28–28

```
28 Возвращает max_rtt_ms_
```

<a id="sym-2012711"></a>

## webrtc::ReportBlockData::sum_rtt_ms

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 29 · function

```
int64_t webrtc::ReportBlockData::sum_rtt_ms() const
```

AST · строки 29–29

```
29 Возвращает sum_rtt_ms_
```

<a id="sym-2012712"></a>

## webrtc::ReportBlockData::num_rtts

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 30 · function

```
size_t webrtc::ReportBlockData::num_rtts() const
```

AST · строки 30–30

```
30 Возвращает num_rtts_
```

<a id="sym-2012713"></a>

## webrtc::ReportBlockData::has_rtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 31 · function

```
bool webrtc::ReportBlockData::has_rtt() const
```

Результат определяет оператор != для левого операнда num_rtts_ и правого операнда 0.

AST · строки 31–31

```
31 Возвращает num_rtts_ != 0
```

<a id="sym-2012714"></a>

## webrtc::ReportBlockData::AvgRttMs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 33 · prototype

```
double webrtc::ReportBlockData::AvgRttMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012715"></a>

## webrtc::ReportBlockData::SetReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 35 · prototype

```
void webrtc::ReportBlockData::SetReportBlock(RTCPReportBlock report_block,int64_t report_block_timestamp_utc_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012716"></a>

## webrtc::ReportBlockData::AddRoundTripTimeSample

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 37 · prototype

```
void webrtc::ReportBlockData::AddRoundTripTimeSample(int64_t rtt_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012717"></a>

## webrtc::ReportBlockDataObserver::~ReportBlockDataObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 52 · prototype

```
webrtc::ReportBlockDataObserver::~ReportBlockDataObserver()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012718"></a>

## webrtc::ReportBlockDataObserver::OnReportBlockDataUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/report_block_data.h, строка 54 · prototype

```
void webrtc::ReportBlockDataObserver::OnReportBlockDataUpdated(ReportBlockData report_block_data)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012719"></a>

## webrtc::RtcpPacketTypeCounter::RtcpPacketTypeCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 22 · function

```
webrtc::RtcpPacketTypeCounter::RtcpPacketTypeCounter()
```

AST · строки 22–27

```
23 Инициализирует — : nack_packets(0), fir_packets(0), pli_packets(0), nack_requests(0), unique_nack_requests(0)
27 Пустое тело функции.
```

<a id="sym-2012720"></a>

## webrtc::RtcpPacketTypeCounter::Add

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 29 · function

```
void webrtc::RtcpPacketTypeCounter::Add(const RtcpPacketTypeCounter & other)
```

AST · строки 29–35

```
30 Обновляет nack_packets операцией += с other.nack_packets
31 Обновляет fir_packets операцией += с other.fir_packets
32 Обновляет pli_packets операцией += с other.pli_packets
33 Обновляет nack_requests операцией += с other.nack_requests
34 Обновляет unique_nack_requests операцией += с other.unique_nack_requests
```

<a id="sym-2012721"></a>

## webrtc::RtcpPacketTypeCounter::Subtract

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 37 · function

```
void webrtc::RtcpPacketTypeCounter::Subtract(const RtcpPacketTypeCounter & other)
```

AST · строки 37–43

```
38 Обновляет nack_packets операцией -= с other.nack_packets
39 Обновляет fir_packets операцией -= с other.fir_packets
40 Обновляет pli_packets операцией -= с other.pli_packets
41 Обновляет nack_requests операцией -= с other.nack_requests
42 Обновляет unique_nack_requests операцией -= с other.unique_nack_requests
```

<a id="sym-2012722"></a>

## webrtc::RtcpPacketTypeCounter::UniqueNackRequestsInPercent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 45 · function

```
int webrtc::RtcpPacketTypeCounter::UniqueNackRequestsInPercent() const
```

AST · строки 45–51

```
46 Если (nack_requests == 0)
47   Возвращает 0
49 Возвращает static_cast<int>((unique_nack_requests * 100.0f / nack_requests) + 0.5f)
```

<a id="sym-2012723"></a>

## webrtc::RtcpPacketTypeCounterObserver::~RtcpPacketTypeCounterObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 62 · function

```
webrtc::RtcpPacketTypeCounterObserver::~RtcpPacketTypeCounterObserver()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-2012724"></a>

## webrtc::RtcpPacketTypeCounterObserver::RtcpPacketTypesCounterUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 63 · prototype

```
void webrtc::RtcpPacketTypeCounterObserver::RtcpPacketTypesCounterUpdated(uint32_t ssrc,const RtcpPacketTypeCounter & packet_counter)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012725"></a>

## webrtc::RtcpCnameCallback::~RtcpCnameCallback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 71 · prototype

```
webrtc::RtcpCnameCallback::~RtcpCnameCallback()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012726"></a>

## webrtc::RtcpCnameCallback::OnCname

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtcp_statistics.h, строка 73 · prototype

```
void webrtc::RtcpCnameCallback::OnCname(uint32_t ssrc,absl::string_view cname)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012727"></a>

## webrtc::ConvertVideoRotationToCVOByte

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_cvo.h, строка 22 · function

```
uint8_t webrtc::ConvertVideoRotationToCVOByte(VideoRotation rotation)
```

AST · строки 22–35

```
23 Выбор ветви — switch (rotation)
24   Ветка kVideoRotation_0
25     Возвращает 0
26   Ветка kVideoRotation_90
27     Возвращает 1
28   Ветка kVideoRotation_180
29     Возвращает 2
30   Ветка kVideoRotation_270
31     Возвращает 3
33 Вызывает RTC_DCHECK_NOTREACHED()
34 Возвращает 0
```

<a id="sym-2012728"></a>

## webrtc::ConvertCVOByteToVideoRotation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_cvo.h, строка 37 · function

```
VideoRotation webrtc::ConvertCVOByteToVideoRotation(uint8_t cvo_byte)
```

AST · строки 37–53

```
39 Объявляет — const uint8_t rotation_bits = cvo_byte & 0x3;
40 Выбор ветви — switch (rotation_bits)
41   Ветка 0
42     Возвращает kVideoRotation_0
43   Ветка 1
44     Возвращает kVideoRotation_90
45   Ветка 2
46     Возвращает kVideoRotation_180
47   Ветка 3
48     Возвращает kVideoRotation_270
49   Ветка default
50     Вызывает RTC_DCHECK_NOTREACHED()
51     Возвращает kVideoRotation_0
```

<a id="sym-2012729"></a>

## webrtc::RtpHeaderExtensionMap::RtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 31 · prototype

```
webrtc::RtpHeaderExtensionMap::RtpHeaderExtensionMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012730"></a>

## webrtc::RtpHeaderExtensionMap::RtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 32 · prototype

```
webrtc::RtpHeaderExtensionMap::RtpHeaderExtensionMap(bool extmap_allow_mixed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012731"></a>

## webrtc::RtpHeaderExtensionMap::RtpHeaderExtensionMap

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 33 · prototype

```
webrtc::RtpHeaderExtensionMap::RtpHeaderExtensionMap(rtc::ArrayView<const RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012732"></a>

## webrtc::RtpHeaderExtensionMap::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 35 · prototype

```
void webrtc::RtpHeaderExtensionMap::Reset(rtc::ArrayView<const RtpExtension> extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012733"></a>

## webrtc::RtpHeaderExtensionMap::Register

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 38 · function

```
bool webrtc::RtpHeaderExtensionMap::Register(int id)
```

AST · строки 38–40

```
39 Возвращает Register(id, Extension::kId, Extension::Uri())
```

<a id="sym-2012734"></a>

## webrtc::RtpHeaderExtensionMap::RegisterByType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 41 · prototype

```
bool webrtc::RtpHeaderExtensionMap::RegisterByType(int id,RTPExtensionType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012735"></a>

## webrtc::RtpHeaderExtensionMap::RegisterByUri

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 42 · prototype

```
bool webrtc::RtpHeaderExtensionMap::RegisterByUri(int id,absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012736"></a>

## webrtc::RtpHeaderExtensionMap::IsRegistered

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 44 · function

```
bool webrtc::RtpHeaderExtensionMap::IsRegistered(RTPExtensionType type) const
```

AST · строки 44–46

```
45 Возвращает GetId(type) != kInvalidId
```

<a id="sym-2012737"></a>

## webrtc::RtpHeaderExtensionMap::GetType

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 48 · prototype

```
RTPExtensionType webrtc::RtpHeaderExtensionMap::GetType(int id) const
```

Комментарий исходника

```
Return kInvalidType if not found.
```

<a id="sym-2012738"></a>

## webrtc::RtpHeaderExtensionMap::GetId

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 50 · function

```
uint8_t webrtc::RtpHeaderExtensionMap::GetId(RTPExtensionType type) const
```

AST · строки 50–54

```
51 Вызывает RTC_DCHECK_GT(type, kRtpExtensionNone)
52 Вызывает RTC_DCHECK_LT(type, kRtpExtensionNumberOfExtensions)
53 Возвращает ids_[type]
```

<a id="sym-2012739"></a>

## webrtc::RtpHeaderExtensionMap::Deregister

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 56 · prototype

```
void webrtc::RtpHeaderExtensionMap::Deregister(absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012740"></a>

## webrtc::RtpHeaderExtensionMap::ExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 61 · function

```
bool webrtc::RtpHeaderExtensionMap::ExtmapAllowMixed() const
```

AST · строки 61–61

```
61 Возвращает extmap_allow_mixed_
```

<a id="sym-2012741"></a>

## webrtc::RtpHeaderExtensionMap::SetExtmapAllowMixed

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 62 · function

```
void webrtc::RtpHeaderExtensionMap::SetExtmapAllowMixed(bool extmap_allow_mixed)
```

Выполняет присваивание extmap_allow_mixed_ из extmap_allow_mixed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–64

```
63 Записывает в extmap_allow_mixed_ значение extmap_allow_mixed
```

<a id="sym-2012742"></a>

## webrtc::RtpHeaderExtensionMap::Register

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_header_extension_map.h, строка 67 · prototype

```
bool webrtc::RtpHeaderExtensionMap::Register(int id,RTPExtensionType type,absl::string_view uri)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012743"></a>

## webrtc::RtpPacketSender::~RtpPacketSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_packet_sender.h, строка 24 · prototype

```
webrtc::RtpPacketSender::~RtpPacketSender()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012744"></a>

## webrtc::RtpPacketSender::EnqueuePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_packet_sender.h, строка 29 · prototype

```
void webrtc::RtpPacketSender::EnqueuePackets(std::vector<std::unique_ptr<RtpPacketToSend>> packets)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012745"></a>

## webrtc::RtpRtcp::Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp.h, строка 25 · function

```
std::unique_ptr<RtpRtcp> ABSL_DEPRECATED ("") webrtc::RtpRtcp::Create(const Configuration & configuration)
```

Возвращает результат DEPRECATED_Create с аргументами configuration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает DEPRECATED_Create(configuration)
```

<a id="sym-2012746"></a>

## webrtc::RtpRtcp::DEPRECATED_Create

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp.h, строка 29 · prototype

```
std::unique_ptr<RtpRtcp> webrtc::RtpRtcp::DEPRECATED_Create(const Configuration & configuration)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 26](symbols-2013.md#sym-2012745)

<a id="sym-2012747"></a>

## webrtc::RtpRtcp::Process

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp.h, строка 33 · prototype

```
void webrtc::RtpRtcp::Process()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012748"></a>

## webrtc::IsLegalMidName

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 51 · prototype

```
bool webrtc::IsLegalMidName(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012749"></a>

## webrtc::IsLegalRsidName

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 52 · prototype

```
bool webrtc::IsLegalRsidName(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012750"></a>

## webrtc::RTCPReportBlock::RTCPReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 123 · function

```
webrtc::RTCPReportBlock::RTCPReportBlock()
```

AST · строки 123–131

```
124 Инициализирует — : sender_ssrc(0), source_ssrc(0), fraction_lost(0), packets_lost(0), extended_highest_sequence_number(0), jitter(0), last_sender_report_timestamp(0), delay_since_last_sender_report(0)
131 Пустое тело функции.
```

<a id="sym-2012751"></a>

## webrtc::RTCPReportBlock::RTCPReportBlock

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 133 · function

```
webrtc::RTCPReportBlock::RTCPReportBlock(uint32_t sender_ssrc,uint32_t source_ssrc,uint8_t fraction_lost,int32_t packets_lost,uint32_t extended_highest_sequence_number,uint32_t jitter,uint32_t last_sender_report_timestamp,uint32_t delay_since_last_sender_report)
```

AST · строки 133–148

```
141 Инициализирует — : sender_ssrc(sender_ssrc), source_ssrc(source_ssrc), fraction_lost(fraction_lost), packets_lost(packets_lost), extended_highest_sequence_number(extended_highest_sequence_number), jitter(jitter), last_sender_report_timestamp(last_sender_report_timestamp), delay_since_last_sender_report(delay_since_last_sender_report)
148 Пустое тело функции.
```

<a id="sym-2012752"></a>

## webrtc::RtpState::RtpState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 164 · function

```
webrtc::RtpState::RtpState()
```

AST · строки 164–170

```
165 Инициализирует — : sequence_number(0), start_timestamp(0), timestamp(0), capture_time_ms(-1), last_timestamp_time_ms(-1), ssrc_has_acked(false)
170 Пустое тело функции.
```

<a id="sym-2012753"></a>

## webrtc::RecoveredPacketReceiver::OnRecoveredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 184 · prototype

```
void webrtc::RecoveredPacketReceiver::OnRecoveredPacket(const uint8_t * packet,size_t length)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012754"></a>

## webrtc::RecoveredPacketReceiver::~RecoveredPacketReceiver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 187 · prototype

```
webrtc::RecoveredPacketReceiver::~RecoveredPacketReceiver()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012755"></a>

## webrtc::RtcpIntraFrameObserver::~RtcpIntraFrameObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 192 · function

```
webrtc::RtcpIntraFrameObserver::~RtcpIntraFrameObserver()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-2012756"></a>

## webrtc::RtcpIntraFrameObserver::OnReceivedIntraFrameRequest

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 194 · prototype

```
void webrtc::RtcpIntraFrameObserver::OnReceivedIntraFrameRequest(uint32_t ssrc)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012757"></a>

## webrtc::RtcpLossNotificationObserver::~RtcpLossNotificationObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 201 · prototype

```
webrtc::RtcpLossNotificationObserver::~RtcpLossNotificationObserver()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012758"></a>

## webrtc::RtcpLossNotificationObserver::OnReceivedLossNotification

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 203 · prototype

```
void webrtc::RtcpLossNotificationObserver::OnReceivedLossNotification(uint32_t ssrc,uint16_t seq_num_of_last_decodable,uint16_t seq_num_of_last_received,bool decodability_flag)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012759"></a>

## webrtc::RtcpBandwidthObserver::OnReceivedEstimatedBitrate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 212 · prototype

```
void webrtc::RtcpBandwidthObserver::OnReceivedEstimatedBitrate(uint32_t bitrate)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012760"></a>

## webrtc::RtcpBandwidthObserver::OnReceivedRtcpReceiverReport

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 214 · prototype

```
void webrtc::RtcpBandwidthObserver::OnReceivedRtcpReceiverReport(const ReportBlockList & report_blocks,int64_t rtt,int64_t now_ms)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012761"></a>

## webrtc::RtcpBandwidthObserver::~RtcpBandwidthObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 219 · function

```
webrtc::RtcpBandwidthObserver::~RtcpBandwidthObserver()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-2012762"></a>

## webrtc::NetworkStateEstimateObserver::OnRemoteNetworkEstimate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 245 · prototype

```
void webrtc::NetworkStateEstimateObserver::OnRemoteNetworkEstimate(NetworkStateEstimate estimate)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012763"></a>

## webrtc::NetworkStateEstimateObserver::~NetworkStateEstimateObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 246 · prototype

```
webrtc::NetworkStateEstimateObserver::~NetworkStateEstimateObserver()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012764"></a>

## webrtc::TransportFeedbackObserver::TransportFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 251 · function

```
webrtc::TransportFeedbackObserver::TransportFeedbackObserver()
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-2012765"></a>

## webrtc::TransportFeedbackObserver::~TransportFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 252 · function

```
webrtc::TransportFeedbackObserver::~TransportFeedbackObserver()
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-2012766"></a>

## webrtc::TransportFeedbackObserver::OnAddPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 254 · prototype

```
void webrtc::TransportFeedbackObserver::OnAddPacket(const RtpPacketSendInfo & packet_info)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012767"></a>

## webrtc::TransportFeedbackObserver::OnTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 255 · prototype

```
void webrtc::TransportFeedbackObserver::OnTransportFeedback(const rtcp::TransportFeedback & feedback)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012768"></a>

## webrtc::RtcpFeedbackSenderInterface::~RtcpFeedbackSenderInterface

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 264 · prototype

```
webrtc::RtcpFeedbackSenderInterface::~RtcpFeedbackSenderInterface()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012769"></a>

## webrtc::RtcpFeedbackSenderInterface::SendCombinedRtcpPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 265 · prototype

```
void webrtc::RtcpFeedbackSenderInterface::SendCombinedRtcpPacket(std::vector<std::unique_ptr<rtcp::RtcpPacket>> rtcp_packets)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012770"></a>

## webrtc::RtcpFeedbackSenderInterface::SetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 267 · prototype

```
void webrtc::RtcpFeedbackSenderInterface::SetRemb(int64_t bitrate_bps,std::vector<uint32_t> ssrcs)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012771"></a>

## webrtc::RtcpFeedbackSenderInterface::UnsetRemb

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 268 · prototype

```
void webrtc::RtcpFeedbackSenderInterface::UnsetRemb()
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012772"></a>

## webrtc::StreamFeedbackObserver::~StreamFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 282 · prototype

```
webrtc::StreamFeedbackObserver::~StreamFeedbackObserver()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012773"></a>

## webrtc::StreamFeedbackObserver::OnPacketFeedbackVector

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 284 · prototype

```
void webrtc::StreamFeedbackObserver::OnPacketFeedbackVector(std::vector<StreamPacketInfo> packet_feedback_vector)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012774"></a>

## webrtc::StreamFeedbackProvider::RegisterStreamFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 290 · prototype

```
void webrtc::StreamFeedbackProvider::RegisterStreamFeedbackObserver(std::vector<uint32_t> ssrcs,StreamFeedbackObserver * observer)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012775"></a>

## webrtc::StreamFeedbackProvider::DeRegisterStreamFeedbackObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 293 · prototype

```
void webrtc::StreamFeedbackProvider::DeRegisterStreamFeedbackObserver(StreamFeedbackObserver * observer)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012776"></a>

## webrtc::StreamFeedbackProvider::~StreamFeedbackProvider

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 295 · prototype

```
webrtc::StreamFeedbackProvider::~StreamFeedbackProvider()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012777"></a>

## webrtc::RtcpRttStats::OnRttUpdate

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 300 · prototype

```
void webrtc::RtcpRttStats::OnRttUpdate(int64_t rtt)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012778"></a>

## webrtc::RtcpRttStats::LastProcessedRtt

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 302 · prototype

```
int64_t webrtc::RtcpRttStats::LastProcessedRtt() const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012779"></a>

## webrtc::RtcpRttStats::~RtcpRttStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 304 · function

```
webrtc::RtcpRttStats::~RtcpRttStats()
```

AST · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-2012780"></a>

## webrtc::RtpPacketCounter::RtpPacketCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 308 · function

```
webrtc::RtpPacketCounter::RtpPacketCounter()
```

AST · строки 308–309

```
309 Инициализирует — : header_bytes(0), payload_bytes(0), padding_bytes(0), packets(0)
309 Пустое тело функции.
```

<a id="sym-2012781"></a>

## webrtc::RtpPacketCounter::RtpPacketCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 311 · prototype

```
webrtc::RtpPacketCounter::RtpPacketCounter(const RtpPacket & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012782"></a>

## webrtc::RtpPacketCounter::RtpPacketCounter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 312 · prototype

```
webrtc::RtpPacketCounter::RtpPacketCounter(const RtpPacketToSend & packet_to_send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012783"></a>

## webrtc::RtpPacketCounter::Add

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 314 · function

```
void webrtc::RtpPacketCounter::Add(const RtpPacketCounter & other)
```

AST · строки 314–320

```
315 Обновляет header_bytes операцией += с other.header_bytes
316 Обновляет payload_bytes операцией += с other.payload_bytes
317 Обновляет padding_bytes операцией += с other.padding_bytes
318 Обновляет packets операцией += с other.packets
319 Обновляет total_packet_delay операцией += с other.total_packet_delay
```

<a id="sym-2012784"></a>

## webrtc::RtpPacketCounter::Subtract

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 322 · function

```
void webrtc::RtpPacketCounter::Subtract(const RtpPacketCounter & other)
```

AST · строки 322–333

```
323 Вызывает RTC_DCHECK_GE(header_bytes, other.header_bytes)
324 Обновляет header_bytes операцией -= с other.header_bytes
325 Вызывает RTC_DCHECK_GE(payload_bytes, other.payload_bytes)
326 Обновляет payload_bytes операцией -= с other.payload_bytes
327 Вызывает RTC_DCHECK_GE(padding_bytes, other.padding_bytes)
328 Обновляет padding_bytes операцией -= с other.padding_bytes
329 Вызывает RTC_DCHECK_GE(packets, other.packets)
330 Обновляет packets операцией -= с other.packets
331 Вызывает RTC_DCHECK_GE(total_packet_delay, other.total_packet_delay)
332 Обновляет total_packet_delay операцией -= с other.total_packet_delay
```

<a id="sym-2012785"></a>

## webrtc::RtpPacketCounter::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 335 · function

```
bool webrtc::RtpPacketCounter::operator ==(const RtpPacketCounter & other) const
```

AST · строки 335–340

```
336 Возвращает header_bytes == other.header_bytes && payload_bytes == other.payload_bytes && padding_bytes == other.padding_bytes && packets == other.packets && total_packet_delay == other.total_packet_delay
```

<a id="sym-2012786"></a>

## webrtc::RtpPacketCounter::AddPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 343 · prototype

```
void webrtc::RtpPacketCounter::AddPacket(const RtpPacket & packet)
```

Комментарий исходника

```
Not inlined, since use of RtpPacket would result in circular includes.
```

<a id="sym-2012787"></a>

## webrtc::RtpPacketCounter::AddPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 344 · prototype

```
void webrtc::RtpPacketCounter::AddPacket(const RtpPacketToSend & packet_to_send)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012788"></a>

## webrtc::RtpPacketCounter::TotalBytes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 346 · function

```
size_t webrtc::RtpPacketCounter::TotalBytes() const
```

AST · строки 346–348

```
347 Возвращает header_bytes + payload_bytes + padding_bytes
```

<a id="sym-2012789"></a>

## webrtc::StreamDataCounters::StreamDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 361 · prototype

```
webrtc::StreamDataCounters::StreamDataCounters()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012790"></a>

## webrtc::StreamDataCounters::Add

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 363 · function

```
void webrtc::StreamDataCounters::Add(const StreamDataCounters & other)
```

AST · строки 363–373

```
364 Вызывает transmitted.Add(other.transmitted)
365 Вызывает retransmitted.Add(other.retransmitted)
366 Вызывает fec.Add(other.fec)
367 Если (other.first_packet_time_ms != -1 && (other.first_packet_time_ms < first_packet_time_ms || first_packet_time_ms == -1))
371   Записывает в first_packet_time_ms значение other.first_packet_time_ms
```

<a id="sym-2012791"></a>

## webrtc::StreamDataCounters::Subtract

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 375 · function

```
void webrtc::StreamDataCounters::Subtract(const StreamDataCounters & other)
```

AST · строки 375–385

```
376 Вызывает transmitted.Subtract(other.transmitted)
377 Вызывает retransmitted.Subtract(other.retransmitted)
378 Вызывает fec.Subtract(other.fec)
379 Если (other.first_packet_time_ms != -1 && (other.first_packet_time_ms > first_packet_time_ms || first_packet_time_ms == -1))
383   Записывает в first_packet_time_ms значение other.first_packet_time_ms
```

<a id="sym-2012792"></a>

## webrtc::StreamDataCounters::TimeSinceFirstPacketInMs

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 387 · function

```
int64_t webrtc::StreamDataCounters::TimeSinceFirstPacketInMs(int64_t now_ms) const
```

AST · строки 387–389

```
388 Возвращает (first_packet_time_ms == -1) ? -1 : (now_ms - first_packet_time_ms)
```

<a id="sym-2012793"></a>

## webrtc::StreamDataCounters::MediaPayloadBytes

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 394 · function

```
size_t webrtc::StreamDataCounters::MediaPayloadBytes() const
```

AST · строки 394–397

```
395 Возвращает transmitted.payload_bytes - retransmitted.payload_bytes - fec.payload_bytes
```

<a id="sym-2012794"></a>

## webrtc::RtpSendRates::make_zero_array

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 411 · function

```
std::array<DataRate,sizeof...(Is)> webrtc::RtpSendRates::make_zero_array(std::index_sequence<Is...>)
```

AST · строки 411–414

```
413 Возвращает {{(static_cast<void>(Is), DataRate::Zero())...}}
```

<a id="sym-2012795"></a>

## webrtc::RtpSendRates::RtpSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 417 · function

```
webrtc::RtpSendRates::RtpSendRates()
```

AST · строки 417–419

```
418 Инициализирует — : send_rates_( make_zero_array(std::make_index_sequence<kNumMediaTypes>()))
419 Пустое тело функции.
```

<a id="sym-2012796"></a>

## webrtc::RtpSendRates::RtpSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 420 · prototype

```
webrtc::RtpSendRates::RtpSendRates(const RtpSendRates & rhs)
```

Явное объявление · строки 420–420

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012797"></a>

## webrtc::RtpSendRates::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 421 · prototype

```
RtpSendRates & webrtc::RtpSendRates::operator =(const RtpSendRates &)
```

Явное объявление · строки 421–421

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2012798"></a>

## webrtc::RtpSendRates::operator []

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 423 · function

```
DataRate & webrtc::RtpSendRates::operator [](RtpPacketMediaType type)
```

Границы Ctags · строки 423–425

```
424 Возвращает send_rates_[static_cast<size_t>(type)]
```

<a id="sym-2012799"></a>

## webrtc::RtpSendRates::operator []

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 426 · function

```
const DataRate & webrtc::RtpSendRates::operator [](RtpPacketMediaType type) const
```

Границы Ctags · строки 426–428

```
427 Возвращает send_rates_[static_cast<size_t>(type)]
```

<a id="sym-2012800"></a>

## webrtc::RtpSendRates::Sum

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 429 · function

```
DataRate webrtc::RtpSendRates::Sum() const
```

AST · строки 429–431

```
430 Возвращает absl::c_accumulate(send_rates_, DataRate::Zero())
```

<a id="sym-2012801"></a>

## webrtc::StreamDataCountersCallback::~StreamDataCountersCallback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 440 · function

```
webrtc::StreamDataCountersCallback::~StreamDataCountersCallback()
```

AST · строки 440–440

```
440 Пустое тело функции.
```

<a id="sym-2012802"></a>

## webrtc::StreamDataCountersCallback::DataCountersUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 442 · prototype

```
void webrtc::StreamDataCountersCallback::DataCountersUpdated(const StreamDataCounters & counters,uint32_t ssrc)
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012803"></a>

## webrtc::BitrateStatisticsObserver::~BitrateStatisticsObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 466 · function

```
webrtc::BitrateStatisticsObserver::~BitrateStatisticsObserver()
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-2012804"></a>

## webrtc::BitrateStatisticsObserver::Notify

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 468 · prototype

```
void webrtc::BitrateStatisticsObserver::Notify(uint32_t total_bitrate_bps,uint32_t retransmit_bitrate_bps,uint32_t ssrc)
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012805"></a>

## webrtc::SendSideDelayObserver::~SendSideDelayObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 476 · function

```
webrtc::SendSideDelayObserver::~SendSideDelayObserver()
```

AST · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-2012806"></a>

## webrtc::SendSideDelayObserver::SendSideDelayUpdated

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 477 · prototype

```
void webrtc::SendSideDelayObserver::SendSideDelayUpdated(int avg_delay_ms,int max_delay_ms,uint32_t ssrc)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012807"></a>

## webrtc::SendPacketObserver::~SendPacketObserver

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 488 · function

```
webrtc::SendPacketObserver::~SendPacketObserver()
```

AST · строки 488–488

```
488 Пустое тело функции.
```

<a id="sym-2012808"></a>

## webrtc::SendPacketObserver::OnSendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/include/rtp_rtcp_defines.h, строка 489 · prototype

```
void webrtc::SendPacketObserver::OnSendPacket(uint16_t packet_id,int64_t capture_time_ms,uint32_t ssrc)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012809"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::AbsoluteCaptureTimeInterpolator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 41 · prototype

```
webrtc::AbsoluteCaptureTimeInterpolator::AbsoluteCaptureTimeInterpolator(Clock * clock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012810"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::GetSource

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 44 · prototype

```
uint32_t webrtc::AbsoluteCaptureTimeInterpolator::GetSource(uint32_t ssrc,rtc::ArrayView<const uint32_t> csrcs)
```

Комментарий исходника

```
Returns the source (i.e. SSRC or CSRC) of the capture system.
```

<a id="sym-2012811"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::OnReceivePacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 49 · prototype

```
absl::optional<AbsoluteCaptureTime> webrtc::AbsoluteCaptureTimeInterpolator::OnReceivePacket(uint32_t source,uint32_t rtp_timestamp,uint32_t rtp_clock_frequency,const absl::optional<AbsoluteCaptureTime> & received_extension)
```

Комментарий исходника

```
Returns a received header extension, an interpolated header extension, or
`absl::nullopt` if it's not possible to interpolate a header extension.
```

<a id="sym-2012812"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::InterpolateAbsoluteCaptureTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 58 · prototype

```
uint64_t webrtc::AbsoluteCaptureTimeInterpolator::InterpolateAbsoluteCaptureTimestamp(uint32_t rtp_timestamp,uint32_t rtp_clock_frequency,uint32_t last_rtp_timestamp,uint64_t last_absolute_capture_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012813"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::ShouldInterpolateExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 64 · prototype

```
bool webrtc::AbsoluteCaptureTimeInterpolator::ShouldInterpolateExtension(Timestamp receive_time,uint32_t source,uint32_t rtp_timestamp,uint32_t rtp_clock_frequency) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012814"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 74 · prototype

```
Timestamp last_receive_time_ webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012815"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 76 · prototype

```
uint32_t last_source_ webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012816"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 77 · prototype

```
uint32_t last_rtp_timestamp_ webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012817"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 78 · prototype

```
uint32_t last_rtp_clock_frequency_ webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012818"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 79 · prototype

```
uint64_t last_absolute_capture_timestamp_ webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012819"></a>

## webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_interpolator.h, строка 81 · prototype

```
absl::optional<int64_t> last_estimated_capture_clock_offset_ webrtc::AbsoluteCaptureTimeInterpolator::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012820"></a>

## webrtc::AbsoluteCaptureTimeSender::AbsoluteCaptureTimeSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 47 · prototype

```
webrtc::AbsoluteCaptureTimeSender::AbsoluteCaptureTimeSender(Clock * clock,bool always_send_extension=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012821"></a>

## webrtc::AbsoluteCaptureTimeSender::GetSource

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 50 · prototype

```
uint32_t webrtc::AbsoluteCaptureTimeSender::GetSource(uint32_t ssrc,rtc::ArrayView<const uint32_t> csrcs)
```

Комментарий исходника

```
Returns the source (i.e. SSRC or CSRC) of the capture system.
```

<a id="sym-2012822"></a>

## webrtc::AbsoluteCaptureTimeSender::OnSendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 55 · prototype

```
absl::optional<AbsoluteCaptureTime> webrtc::AbsoluteCaptureTimeSender::OnSendPacket(uint32_t source,uint32_t rtp_timestamp,uint32_t rtp_clock_frequency,uint64_t absolute_capture_timestamp,absl::optional<int64_t> estimated_capture_clock_offset)
```

Комментарий исходника

```
Returns a header extension to be sent, or `absl::nullopt` if the header
extension shouldn't be sent.
```

<a id="sym-2012823"></a>

## webrtc::AbsoluteCaptureTimeSender::ShouldSendExtension

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 63 · prototype

```
bool webrtc::AbsoluteCaptureTimeSender::ShouldSendExtension(Timestamp send_time,uint32_t source,uint32_t rtp_timestamp,uint32_t rtp_clock_frequency,uint64_t absolute_capture_timestamp,absl::optional<int64_t> estimated_capture_clock_offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012824"></a>

## webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 77 · prototype

```
Timestamp last_send_time_ webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012825"></a>

## webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 79 · prototype

```
uint32_t last_source_ webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012826"></a>

## webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 80 · prototype

```
uint32_t last_rtp_timestamp_ webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012827"></a>

## webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 81 · prototype

```
uint32_t last_rtp_clock_frequency_ webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012828"></a>

## webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 82 · prototype

```
uint64_t last_absolute_capture_timestamp_ webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012829"></a>

## webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/absolute_capture_time_sender.h, строка 84 · prototype

```
absl::optional<int64_t> last_estimated_capture_clock_offset_ webrtc::AbsoluteCaptureTimeSender::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012830"></a>

## webrtc::ActiveDecodeTargetsHelper::ActiveDecodeTargetsHelper

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 29 · prototype

```
webrtc::ActiveDecodeTargetsHelper::ActiveDecodeTargetsHelper()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012831"></a>

## webrtc::ActiveDecodeTargetsHelper::ActiveDecodeTargetsHelper

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 30 · prototype

```
webrtc::ActiveDecodeTargetsHelper::ActiveDecodeTargetsHelper(const ActiveDecodeTargetsHelper &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2012832"></a>

## webrtc::ActiveDecodeTargetsHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 31 · prototype

```
ActiveDecodeTargetsHelper & webrtc::ActiveDecodeTargetsHelper::operator =(const ActiveDecodeTargetsHelper &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2012833"></a>

## webrtc::ActiveDecodeTargetsHelper::~ActiveDecodeTargetsHelper

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 33 · prototype

```
webrtc::ActiveDecodeTargetsHelper::~ActiveDecodeTargetsHelper()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012834"></a>

## webrtc::ActiveDecodeTargetsHelper::OnFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 37 · prototype

```
void webrtc::ActiveDecodeTargetsHelper::OnFrame(rtc::ArrayView<const int> decode_target_protected_by_chain,std::bitset<32> active_decode_targets,bool is_keyframe,int64_t frame_id,rtc::ArrayView<const int> chain_diffs)
```

Комментарий исходника

```
Decides if active decode target bitmask should be attached to the frame
that is about to be sent.
```

<a id="sym-2012835"></a>

## webrtc::ActiveDecodeTargetsHelper::ActiveDecodeTargetsBitmask

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 44 · function

```
absl::optional<uint32_t> webrtc::ActiveDecodeTargetsHelper::ActiveDecodeTargetsBitmask() const
```

AST · строки 44–48

```
45 Если (unsent_on_chain_.none())
46   Возвращает absl::nullopt
47 Возвращает last_active_decode_targets_.to_ulong()
```

<a id="sym-2012836"></a>

## webrtc::ActiveDecodeTargetsHelper::ActiveChainsBitmask

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/active_decode_targets_helper.h, строка 50 · function

```
std::bitset<32> webrtc::ActiveDecodeTargetsHelper::ActiveChainsBitmask() const
```

AST · строки 50–50

```
50 Возвращает last_active_chains_
```

<a id="sym-2012837"></a>

## webrtc::ByteReader::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 77 · function

```
T webrtc::ByteReader::ReadBigEndian(const uint8_t * data)
```

AST с фрагментами · строки 77–80

```
78 Операция — static_assert(B <= sizeof(T), kSizeErrorMsg);
79 Возвращает InternalReadBigEndian(data)
```

<a id="sym-2012838"></a>

## webrtc::ByteReader::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 82 · function

```
T webrtc::ByteReader::ReadLittleEndian(const uint8_t * data)
```

AST с фрагментами · строки 82–85

```
83 Операция — static_assert(B <= sizeof(T), kSizeErrorMsg);
84 Возвращает InternalReadLittleEndian(data)
```

<a id="sym-2012839"></a>

## webrtc::ByteReader::InternalReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 88 · function

```
T webrtc::ByteReader::InternalReadBigEndian(const uint8_t * data)
```

AST · строки 88–93

```
89 Объявляет — T val(0);
90 Цикл — for (unsigned int i = 0; i < B; ++i)
91   Обновляет val операцией |= с static_cast<T>(data[i]) << ((B - 1 - i) * 8)
92 Возвращает val
```

<a id="sym-2012840"></a>

## webrtc::ByteReader::InternalReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 95 · function

```
T webrtc::ByteReader::InternalReadLittleEndian(const uint8_t * data)
```

AST · строки 95–100

```
96 Объявляет — T val(0);
97 Цикл — for (unsigned int i = 0; i < B; ++i)
98   Обновляет val операцией |= с static_cast<T>(data[i]) << (i * 8)
99 Возвращает val
```

<a id="sym-2012841"></a>

## webrtc::ByteReader::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 109 · function

```
T webrtc::ByteReader::ReadBigEndian(const uint8_t * data)
```

AST · строки 109–114

```
110 Объявляет — U unsigned_val = ByteReader<T, B, false>::ReadBigEndian(data);
111 Если (B < sizeof(T))
112   Записывает в unsigned_val значение SignExtend(unsigned_val)
113 Возвращает ReinterpretAsSigned(unsigned_val)
```

<a id="sym-2012842"></a>

## webrtc::ByteReader::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 116 · function

```
T webrtc::ByteReader::ReadLittleEndian(const uint8_t * data)
```

AST · строки 116–121

```
117 Объявляет — U unsigned_val = ByteReader<T, B, false>::ReadLittleEndian(data);
118 Если (B < sizeof(T))
119   Записывает в unsigned_val значение SignExtend(unsigned_val)
120 Возвращает ReinterpretAsSigned(unsigned_val)
```

<a id="sym-2012843"></a>

## webrtc::ByteReader::ReinterpretAsSigned

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 128 · function

```
T webrtc::ByteReader::ReinterpretAsSigned(U unsigned_val)
```

AST · строки 128–146

```
130 Объявляет — const U kUnsignedHighestBitMask = static_cast<U>(1) << ((sizeof(U) * 8) - 1);
134 Объявляет — const T kSignedHighestBitMask = std::numeric_limits<T>::min();
136 Объявляет — T val;
137 Если ((unsigned_val & kUnsignedHighestBitMask) != 0)
140   Записывает в val значение static_cast<T>(unsigned_val & ~kUnsignedHighestBitMask)
141   Обновляет val операцией |= с kSignedHighestBitMask
142 Иначе
143   Записывает в val значение static_cast<T>(unsigned_val)
145 Возвращает val
```

<a id="sym-2012844"></a>

## webrtc::ByteReader::SignExtend

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 153 · function

```
U webrtc::ByteReader::SignExtend(const U val)
```

AST · строки 153–165

```
154 Объявляет — const uint8_t kMsb = static_cast<uint8_t>(val >> ((B - 1) * 8));
155 Если ((kMsb & 0x80) != 0)
161   Объявляет — const U kUsedBitsMask = (1 << ((B % sizeof(T)) * 8)) - 1;
162   Возвращает ~kUsedBitsMask | val
164 Возвращает val
```

<a id="sym-2012845"></a>

## webrtc::ByteWriter::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 179 · function

```
void webrtc::ByteWriter::WriteBigEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 179–184

```
180 Операция — static_assert(B <= sizeof(T), kSizeErrorMsg);
181 Цикл — for (unsigned int i = 0; i < B; ++i)
182   Записывает в data[i] значение val >> ((B - 1 - i) * 8)
```

<a id="sym-2012846"></a>

## webrtc::ByteWriter::WriteLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 186 · function

```
void webrtc::ByteWriter::WriteLittleEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 186–191

```
187 Операция — static_assert(B <= sizeof(T), kSizeErrorMsg);
188 Цикл — for (unsigned int i = 0; i < B; ++i)
189   Записывает в data[i] значение val >> (i * 8)
```

<a id="sym-2012847"></a>

## webrtc::ByteWriter::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 200 · function

```
void webrtc::ByteWriter::WriteBigEndian(uint8_t * data,T val)
```

AST · строки 200–202

```
201 Вызывает ByteWriter<U, B, false>::WriteBigEndian(data, ReinterpretAsUnsigned(val))
```

<a id="sym-2012848"></a>

## webrtc::ByteWriter::WriteLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 204 · function

```
void webrtc::ByteWriter::WriteLittleEndian(uint8_t * data,T val)
```

AST · строки 204–207

```
205 Вызывает ByteWriter<U, B, false>::WriteLittleEndian(data, ReinterpretAsUnsigned(val))
```

<a id="sym-2012849"></a>

## webrtc::ByteWriter::ReinterpretAsUnsigned

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 210 · function

```
U webrtc::ByteWriter::ReinterpretAsUnsigned(T val)
```

AST · строки 210–218

```
217 Возвращает static_cast<U>(val)
```

<a id="sym-2012850"></a>

## webrtc::ByteReader::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 249 · function

```
T webrtc::ByteReader::ReadBigEndian(const uint8_t * data)
```

AST с фрагментами · строки 249–252

```
250 Операция — static_assert(sizeof(T) == 1, kSizeErrorMsg);
251 Возвращает data[0]
```

<a id="sym-2012851"></a>

## webrtc::ByteReader::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 254 · function

```
T webrtc::ByteReader::ReadLittleEndian(const uint8_t * data)
```

AST с фрагментами · строки 254–257

```
255 Операция — static_assert(sizeof(T) == 1, kSizeErrorMsg);
256 Возвращает data[0]
```

<a id="sym-2012852"></a>

## webrtc::ByteWriter::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 263 · function

```
void webrtc::ByteWriter::WriteBigEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 263–266

```
264 Операция — static_assert(sizeof(T) == 1, kSizeErrorMsg);
265 Записывает в data[0] значение val
```

<a id="sym-2012853"></a>

## webrtc::ByteWriter::WriteLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 268 · function

```
void webrtc::ByteWriter::WriteLittleEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 268–271

```
269 Операция — static_assert(sizeof(T) == 1, kSizeErrorMsg);
270 Записывает в data[0] значение val
```

<a id="sym-2012854"></a>

## webrtc::ByteReader::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 278 · function

```
T webrtc::ByteReader::ReadBigEndian(const uint8_t * data)
```

AST с фрагментами · строки 278–281

```
279 Операция — static_assert(sizeof(T) >= 2, kSizeErrorMsg);
280 Возвращает (data[0] << 8) | data[1]
```

<a id="sym-2012855"></a>

## webrtc::ByteReader::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 283 · function

```
T webrtc::ByteReader::ReadLittleEndian(const uint8_t * data)
```

AST с фрагментами · строки 283–286

```
284 Операция — static_assert(sizeof(T) >= 2, kSizeErrorMsg);
285 Возвращает data[0] | (data[1] << 8)
```

<a id="sym-2012856"></a>

## webrtc::ByteWriter::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 292 · function

```
void webrtc::ByteWriter::WriteBigEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 292–296

```
293 Операция — static_assert(sizeof(T) >= 2, kSizeErrorMsg);
294 Записывает в data[0] значение val >> 8
295 Записывает в data[1] значение val
```

<a id="sym-2012857"></a>

## webrtc::ByteWriter::WriteLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 298 · function

```
void webrtc::ByteWriter::WriteLittleEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 298–302

```
299 Операция — static_assert(sizeof(T) >= 2, kSizeErrorMsg);
300 Записывает в data[0] значение val
301 Записывает в data[1] значение val >> 8
```

<a id="sym-2012858"></a>

## webrtc::ByteReader::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 309 · function

```
T webrtc::ByteReader::ReadBigEndian(const uint8_t * data)
```

AST с фрагментами · строки 309–313

```
310 Операция — static_assert(sizeof(T) >= 4, kSizeErrorMsg);
311 Возвращает (Get(data, 0) << 24) | (Get(data, 1) << 16) | (Get(data, 2) << 8) | Get(data, 3)
```

<a id="sym-2012859"></a>

## webrtc::ByteReader::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 315 · function

```
T webrtc::ByteReader::ReadLittleEndian(const uint8_t * data)
```

AST с фрагментами · строки 315–319

```
316 Операция — static_assert(sizeof(T) >= 4, kSizeErrorMsg);
317 Возвращает Get(data, 0) | (Get(data, 1) << 8) | (Get(data, 2) << 16) | (Get(data, 3) << 24)
```

<a id="sym-2012860"></a>

## webrtc::ByteReader::Get

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 322 · function

```
T webrtc::ByteReader::Get(const uint8_t * data,unsigned int index)
```

AST · строки 322–324

```
323 Возвращает static_cast<T>(data[index])
```

<a id="sym-2012861"></a>

## webrtc::ByteWriter::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 331 · function

```
void webrtc::ByteWriter::WriteBigEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 331–337

```
332 Операция — static_assert(sizeof(T) >= 4, kSizeErrorMsg);
333 Записывает в data[0] значение val >> 24
334 Записывает в data[1] значение val >> 16
335 Записывает в data[2] значение val >> 8
336 Записывает в data[3] значение val
```

<a id="sym-2012862"></a>

## webrtc::ByteWriter::WriteLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 339 · function

```
void webrtc::ByteWriter::WriteLittleEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 339–345

```
340 Операция — static_assert(sizeof(T) >= 4, kSizeErrorMsg);
341 Записывает в data[0] значение val
342 Записывает в data[1] значение val >> 8
343 Записывает в data[2] значение val >> 16
344 Записывает в data[3] значение val >> 24
```

<a id="sym-2012863"></a>

## webrtc::ByteReader::ReadBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 352 · function

```
T webrtc::ByteReader::ReadBigEndian(const uint8_t * data)
```

AST с фрагментами · строки 352–357

```
353 Операция — static_assert(sizeof(T) >= 8, kSizeErrorMsg);
354 Возвращает (Get(data, 0) << 56) | (Get(data, 1) << 48) | (Get(data, 2) << 40) | (Get(data, 3) << 32) | (Get(data, 4) << 24) | (Get(data, 5) << 16) | (Get(data, 6) << 8) | Get(data, 7)
```

<a id="sym-2012864"></a>

## webrtc::ByteReader::ReadLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 359 · function

```
T webrtc::ByteReader::ReadLittleEndian(const uint8_t * data)
```

AST с фрагментами · строки 359–364

```
360 Операция — static_assert(sizeof(T) >= 8, kSizeErrorMsg);
361 Возвращает Get(data, 0) | (Get(data, 1) << 8) | (Get(data, 2) << 16) | (Get(data, 3) << 24) | (Get(data, 4) << 32) | (Get(data, 5) << 40) | (Get(data, 6) << 48) | (Get(data, 7) << 56)
```

<a id="sym-2012865"></a>

## webrtc::ByteReader::Get

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 367 · function

```
T webrtc::ByteReader::Get(const uint8_t * data,unsigned int index)
```

AST · строки 367–369

```
368 Возвращает static_cast<T>(data[index])
```

<a id="sym-2012866"></a>

## webrtc::ByteWriter::WriteBigEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 375 · function

```
void webrtc::ByteWriter::WriteBigEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 375–385

```
376 Операция — static_assert(sizeof(T) >= 8, kSizeErrorMsg);
377 Записывает в data[0] значение val >> 56
378 Записывает в data[1] значение val >> 48
379 Записывает в data[2] значение val >> 40
380 Записывает в data[3] значение val >> 32
381 Записывает в data[4] значение val >> 24
382 Записывает в data[5] значение val >> 16
383 Записывает в data[6] значение val >> 8
384 Записывает в data[7] значение val
```

<a id="sym-2012867"></a>

## webrtc::ByteWriter::WriteLittleEndian

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/byte_io.h, строка 387 · function

```
void webrtc::ByteWriter::WriteLittleEndian(uint8_t * data,T val)
```

AST с фрагментами · строки 387–397

```
388 Операция — static_assert(sizeof(T) >= 8, kSizeErrorMsg);
389 Записывает в data[0] значение val
390 Записывает в data[1] значение val >> 8
391 Записывает в data[2] значение val >> 16
392 Записывает в data[3] значение val >> 24
393 Записывает в data[4] значение val >> 32
394 Записывает в data[5] значение val >> 40
395 Записывает в data[6] значение val >> 48
396 Записывает в data[7] значение val >> 56
```

<a id="sym-2012868"></a>

## webrtc::CaptureClockOffsetUpdater::AdjustEstimatedCaptureClockOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/capture_clock_offset_updater.h, строка 34 · prototype

```
absl::optional<int64_t> webrtc::CaptureClockOffsetUpdater::AdjustEstimatedCaptureClockOffset(absl::optional<int64_t> remote_capture_clock_offset) const
```

Комментарий исходника

```
Adjusts remote_capture_clock_offset, which originates from Absolute Capture
Time RTP header extension, to get the local clock offset against the
capturer's clock.
```

<a id="sym-2012869"></a>

## webrtc::CaptureClockOffsetUpdater::SetRemoteToLocalClockOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/capture_clock_offset_updater.h, строка 43 · prototype

```
void webrtc::CaptureClockOffsetUpdater::SetRemoteToLocalClockOffset(absl::optional<int64_t> offset_q32x32)
```

Комментарий исходника

```
Sets the NTP clock offset between the sender system (which may be different
from the capture system) and the local system. This information is normally
provided by passing half the value of the Round-Trip Time estimation given
by RTCP sender reports (see DLSR/DLRR).

Note that the value must be in Q32.32-formatted fixed-point seconds.
```

<a id="sym-2012870"></a>

## webrtc::CreateVideoRtpDepacketizer

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/create_video_rtp_depacketizer.h, строка 21 · prototype

```
std::unique_ptr<VideoRtpDepacketizer> webrtc::CreateVideoRtpDepacketizer(VideoCodecType codec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012871"></a>

## webrtc::DEPRECATED_RtpSenderEgress::NonPacedPacketSender::NonPacedPacketSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 40 · prototype

```
webrtc::DEPRECATED_RtpSenderEgress::NonPacedPacketSender::NonPacedPacketSender(DEPRECATED_RtpSenderEgress * sender,PacketSequencer * sequence_number_assigner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012872"></a>

## webrtc::DEPRECATED_RtpSenderEgress::NonPacedPacketSender::~NonPacedPacketSender

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 42 · prototype

```
webrtc::DEPRECATED_RtpSenderEgress::NonPacedPacketSender::~NonPacedPacketSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012873"></a>

## webrtc::DEPRECATED_RtpSenderEgress::NonPacedPacketSender::EnqueuePackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 44 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::NonPacedPacketSender::EnqueuePackets(std::vector<std::unique_ptr<RtpPacketToSend>> packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012874"></a>

## webrtc::DEPRECATED_RtpSenderEgress::DEPRECATED_RtpSenderEgress

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 53 · prototype

```
webrtc::DEPRECATED_RtpSenderEgress::DEPRECATED_RtpSenderEgress(const RtpRtcpInterface::Configuration & config,RtpPacketHistory * packet_history)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012875"></a>

## webrtc::DEPRECATED_RtpSenderEgress::~DEPRECATED_RtpSenderEgress

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 55 · prototype

```
webrtc::DEPRECATED_RtpSenderEgress::~DEPRECATED_RtpSenderEgress()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2012876"></a>

## webrtc::DEPRECATED_RtpSenderEgress::SendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 57 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::SendPacket(RtpPacketToSend * packet,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012877"></a>

## webrtc::DEPRECATED_RtpSenderEgress::Ssrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 59 · function

```
uint32_t webrtc::DEPRECATED_RtpSenderEgress::Ssrc() const
```

AST · строки 59–59

```
59 Возвращает ssrc_
```

<a id="sym-2012878"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RtxSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 60 · function

```
absl::optional<uint32_t> webrtc::DEPRECATED_RtpSenderEgress::RtxSsrc() const
```

AST · строки 60–60

```
60 Возвращает rtx_ssrc_
```

<a id="sym-2012879"></a>

## webrtc::DEPRECATED_RtpSenderEgress::FlexFecSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 61 · function

```
absl::optional<uint32_t> webrtc::DEPRECATED_RtpSenderEgress::FlexFecSsrc() const
```

AST · строки 61–61

```
61 Возвращает flexfec_ssrc_
```

<a id="sym-2012880"></a>

## webrtc::DEPRECATED_RtpSenderEgress::ProcessBitrateAndNotifyObservers

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 63 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::ProcessBitrateAndNotifyObservers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012881"></a>

## webrtc::DEPRECATED_RtpSenderEgress::GetSendRates

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 64 · prototype

```
RtpSendRates webrtc::DEPRECATED_RtpSenderEgress::GetSendRates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012882"></a>

## webrtc::DEPRECATED_RtpSenderEgress::GetDataCounters

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 65 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::GetDataCounters(StreamDataCounters * rtp_stats,StreamDataCounters * rtx_stats) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012883"></a>

## webrtc::DEPRECATED_RtpSenderEgress::ForceIncludeSendPacketsInAllocation

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 69 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::ForceIncludeSendPacketsInAllocation(bool part_of_allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012884"></a>

## webrtc::DEPRECATED_RtpSenderEgress::MediaHasBeenSent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 71 · prototype

```
bool webrtc::DEPRECATED_RtpSenderEgress::MediaHasBeenSent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012885"></a>

## webrtc::DEPRECATED_RtpSenderEgress::SetMediaHasBeenSent

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 72 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::SetMediaHasBeenSent(bool media_sent)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012886"></a>

## webrtc::DEPRECATED_RtpSenderEgress::SetTimestampOffset

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 73 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::SetTimestampOffset(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012887"></a>

## webrtc::DEPRECATED_RtpSenderEgress::GetSentRtpPacketInfos

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 80 · prototype

```
std::vector<RtpSequenceNumberMap::Info> webrtc::DEPRECATED_RtpSenderEgress::GetSentRtpPacketInfos(rtc::ArrayView<const uint16_t> sequence_numbers) const
```

Комментарий исходника

```
For each sequence number in `sequence_number`, recall the last RTP packet
which bore it - its timestamp and whether it was the first and/or last
packet in that frame. If all of the given sequence numbers could be
recalled, return a vector with all of them (in corresponding order).
If any could not be recalled, return an empty vector.
```

<a id="sym-2012888"></a>

## webrtc::DEPRECATED_RtpSenderEgress::GetSendRatesLocked

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 90 · prototype

```
RtpSendRates webrtc::DEPRECATED_RtpSenderEgress::GetSendRatesLocked() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012889"></a>

## webrtc::DEPRECATED_RtpSenderEgress::HasCorrectSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 91 · prototype

```
bool webrtc::DEPRECATED_RtpSenderEgress::HasCorrectSsrc(const RtpPacketToSend & packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012890"></a>

## webrtc::DEPRECATED_RtpSenderEgress::AddPacketToTransportFeedback

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 92 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::AddPacketToTransportFeedback(uint16_t packet_id,const RtpPacketToSend & packet,const PacedPacketInfo & pacing_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012891"></a>

## webrtc::DEPRECATED_RtpSenderEgress::UpdateDelayStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 95 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::UpdateDelayStatistics(int64_t capture_time_ms,int64_t now_ms,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012892"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RecomputeMaxSendDelay

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 98 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::RecomputeMaxSendDelay()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012893"></a>

## webrtc::DEPRECATED_RtpSenderEgress::UpdateOnSendPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 99 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::UpdateOnSendPacket(int packet_id,int64_t capture_time_ms,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012894"></a>

## webrtc::DEPRECATED_RtpSenderEgress::SendPacketToNetwork

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 103 · prototype

```
bool webrtc::DEPRECATED_RtpSenderEgress::SendPacketToNetwork(const RtpPacketToSend & packet,const PacketOptions & options,const PacedPacketInfo & pacing_info)
```

Комментарий исходника

```
Sends packet on to `transport_`, leaving the RTP module.
```

<a id="sym-2012895"></a>

## webrtc::DEPRECATED_RtpSenderEgress::UpdateRtpStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 106 · prototype

```
void webrtc::DEPRECATED_RtpSenderEgress::UpdateRtpStats(const RtpPacketToSend & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012896"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 128 · prototype

```
bool media_has_been_sent_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012897"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 129 · prototype

```
bool force_part_of_allocation_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012898"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 130 · prototype

```
uint32_t timestamp_offset_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012899"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 132 · prototype

```
SendDelayMap send_delays_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012900"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 133 · prototype

```
SendDelayMap::const_iterator max_delay_it_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012901"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 135 · prototype

```
int64_t sum_delays_ms_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The sum of delays over a kSendSideDelayWindowMs sliding window.
```

<a id="sym-2012902"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 136 · prototype

```
StreamDataCounters rtp_stats_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012903"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 137 · prototype

```
StreamDataCounters rtx_rtp_stats_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012904"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 139 · prototype

```
std::vector<RateStatistics> send_rates_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
One element per value in RtpPacketMediaType, with index matching value.
```

<a id="sym-2012905"></a>

## webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/deprecated/deprecated_rtp_sender_egress.h, строка 146 · prototype

```
const std::unique_ptr<RtpSequenceNumberMap> rtp_sequence_number_map_ webrtc::DEPRECATED_RtpSenderEgress::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2012906"></a>

## webrtc::DtmfQueue::DtmfQueue

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/dtmf_queue.h, строка 30 · prototype

```
webrtc::DtmfQueue::DtmfQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012907"></a>

## webrtc::DtmfQueue::~DtmfQueue

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/dtmf_queue.h, строка 31 · prototype

```
webrtc::DtmfQueue::~DtmfQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012908"></a>

## webrtc::DtmfQueue::AddDtmf

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/dtmf_queue.h, строка 33 · prototype

```
bool webrtc::DtmfQueue::AddDtmf(const Event & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012909"></a>

## webrtc::DtmfQueue::NextDtmf

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/dtmf_queue.h, строка 34 · prototype

```
bool webrtc::DtmfQueue::NextDtmf(Event * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012910"></a>

## webrtc::DtmfQueue::PendingDtmf

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/dtmf_queue.h, строка 35 · prototype

```
bool webrtc::DtmfQueue::PendingDtmf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012911"></a>

## webrtc::test::fec::MediaPacketGenerator::MediaPacketGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 35 · prototype

```
webrtc::test::fec::MediaPacketGenerator::MediaPacketGenerator(uint32_t min_packet_size,uint32_t max_packet_size,uint32_t ssrc,Random * random)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012912"></a>

## webrtc::test::fec::MediaPacketGenerator::~MediaPacketGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 39 · prototype

```
webrtc::test::fec::MediaPacketGenerator::~MediaPacketGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012913"></a>

## webrtc::test::fec::MediaPacketGenerator::ConstructMediaPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 42 · prototype

```
ForwardErrorCorrection::PacketList webrtc::test::fec::MediaPacketGenerator::ConstructMediaPackets(int num_media_packets,uint16_t start_seq_num)
```

Комментарий исходника

```
Construct the media packets, up to `num_media_packets` packets.
```

<a id="sym-2012914"></a>

## webrtc::test::fec::MediaPacketGenerator::ConstructMediaPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 45 · prototype

```
ForwardErrorCorrection::PacketList webrtc::test::fec::MediaPacketGenerator::ConstructMediaPackets(int num_media_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012915"></a>

## webrtc::test::fec::MediaPacketGenerator::GetNextSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 48 · prototype

```
uint16_t webrtc::test::fec::MediaPacketGenerator::GetNextSeqNum()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012916"></a>

## webrtc::test::fec::AugmentedPacketGenerator::AugmentedPacketGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 63 · prototype

```
webrtc::test::fec::AugmentedPacketGenerator::AugmentedPacketGenerator(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012917"></a>

## webrtc::test::fec::AugmentedPacketGenerator::NewFrame

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 66 · prototype

```
void webrtc::test::fec::AugmentedPacketGenerator::NewFrame(size_t num_packets)
```

Комментарий исходника

```
Prepare for generating a new set of packets, corresponding to a frame.
```

<a id="sym-2012918"></a>

## webrtc::test::fec::AugmentedPacketGenerator::NextPacketSeqNum

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 69 · prototype

```
uint16_t webrtc::test::fec::AugmentedPacketGenerator::NextPacketSeqNum()
```

Комментарий исходника

```
Increment and return the newly incremented sequence number.
```

<a id="sym-2012919"></a>

## webrtc::test::fec::AugmentedPacketGenerator::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 72 · prototype

```
std::unique_ptr<AugmentedPacket> webrtc::test::fec::AugmentedPacketGenerator::NextPacket(size_t offset,size_t length)
```

Комментарий исходника

```
Return the next packet in the current frame.
```

<a id="sym-2012920"></a>

## webrtc::test::fec::AugmentedPacketGenerator::WriteRtpHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 76 · prototype

```
void webrtc::test::fec::AugmentedPacketGenerator::WriteRtpHeader(const RTPHeader & header,uint8_t * data)
```

Комментарий исходника

```
Given `header`, writes the appropriate RTP header fields in `data`.
```

<a id="sym-2012921"></a>

## webrtc::test::fec::FlexfecPacketGenerator::FlexfecPacketGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 90 · prototype

```
webrtc::test::fec::FlexfecPacketGenerator::FlexfecPacketGenerator(uint32_t media_ssrc,uint32_t flexfec_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012922"></a>

## webrtc::test::fec::FlexfecPacketGenerator::BuildFlexfecPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 94 · prototype

```
std::unique_ptr<AugmentedPacket> webrtc::test::fec::FlexfecPacketGenerator::BuildFlexfecPacket(const ForwardErrorCorrection::Packet & packet)
```

Комментарий исходника

```
Creates a new AugmentedPacket (with RTP headers) from a
FlexFEC packet (without RTP headers).
```

<a id="sym-2012923"></a>

## webrtc::test::fec::UlpfecPacketGenerator::UlpfecPacketGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 107 · prototype

```
webrtc::test::fec::UlpfecPacketGenerator::UlpfecPacketGenerator(uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012924"></a>

## webrtc::test::fec::UlpfecPacketGenerator::BuildMediaRedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 110 · prototype

```
RtpPacketReceived webrtc::test::fec::UlpfecPacketGenerator::BuildMediaRedPacket(const AugmentedPacket & packet,bool is_recovered)
```

Комментарий исходника

```
Creates a new RtpPacket with the RED header added to the packet.
```

<a id="sym-2012925"></a>

## webrtc::test::fec::UlpfecPacketGenerator::BuildUlpfecRedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/fec_test_helper.h, строка 117 · prototype

```
RtpPacketReceived webrtc::test::fec::UlpfecPacketGenerator::BuildUlpfecRedPacket(const ForwardErrorCorrection::Packet & packet)
```

Комментарий исходника

```
Creates a new RtpPacket with FEC payload and RED header. Does this by
creating a new fake media AugmentedPacket, clears the marker bit and adds a
RED header. Finally replaces the payload with the content of
`packet->data`.
```

<a id="sym-2012926"></a>

## webrtc::FlexfecHeaderReader::FlexfecHeaderReader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/flexfec_header_reader_writer.h, строка 61 · prototype

```
webrtc::FlexfecHeaderReader::FlexfecHeaderReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012927"></a>

## webrtc::FlexfecHeaderReader::ReadFecHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/flexfec_header_reader_writer.h, строка 64 · prototype

```
bool webrtc::FlexfecHeaderReader::ReadFecHeader(ForwardErrorCorrection::ReceivedFecPacket * fec_packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012928"></a>

## webrtc::FlexfecHeaderWriter::FlexfecHeaderWriter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/flexfec_header_reader_writer.h, строка 70 · prototype

```
webrtc::FlexfecHeaderWriter::FlexfecHeaderWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012929"></a>

## webrtc::FlexfecHeaderWriter::MinPacketMaskSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/flexfec_header_reader_writer.h, строка 73 · prototype

```
size_t webrtc::FlexfecHeaderWriter::MinPacketMaskSize(const uint8_t * packet_mask,size_t packet_mask_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012930"></a>

## webrtc::FlexfecHeaderWriter::FecHeaderSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/flexfec_header_reader_writer.h, строка 76 · prototype

```
size_t webrtc::FlexfecHeaderWriter::FecHeaderSize(size_t packet_mask_row_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012931"></a>

## webrtc::FlexfecHeaderWriter::FinalizeFecHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/flexfec_header_reader_writer.h, строка 78 · prototype

```
void webrtc::FlexfecHeaderWriter::FinalizeFecHeader(uint32_t media_ssrc,uint16_t seq_num_base,const uint8_t * packet_mask,size_t packet_mask_size,ForwardErrorCorrection::Packet * fec_packet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2012932"></a>

## webrtc::ForwardErrorCorrection::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 46 · prototype

```
webrtc::ForwardErrorCorrection::Packet::Packet()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012933"></a>

## webrtc::ForwardErrorCorrection::Packet::~Packet

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 47 · prototype

```
webrtc::ForwardErrorCorrection::Packet::~Packet()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012934"></a>

## webrtc::ForwardErrorCorrection::Packet::AddRef

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 50 · prototype

```
int32_t webrtc::ForwardErrorCorrection::Packet::AddRef()
```

Комментарий исходника

```
Add a reference.
```

<a id="sym-2012935"></a>

## webrtc::ForwardErrorCorrection::Packet::Release

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 54 · prototype

```
int32_t webrtc::ForwardErrorCorrection::Packet::Release()
```

Комментарий исходника

```
Release a reference. Will delete the object if the reference count
reaches zero.
```

<a id="sym-2012936"></a>

## webrtc::ForwardErrorCorrection::SortablePacket::LessThan::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 70 · prototype

```
bool webrtc::ForwardErrorCorrection::SortablePacket::LessThan::operator ()(const S & first,const T & second)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012937"></a>

## webrtc::ForwardErrorCorrection::ReceivedPacket::ReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 80 · prototype

```
webrtc::ForwardErrorCorrection::ReceivedPacket::ReceivedPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012938"></a>

## webrtc::ForwardErrorCorrection::ReceivedPacket::~ReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 81 · prototype

```
webrtc::ForwardErrorCorrection::ReceivedPacket::~ReceivedPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012939"></a>

## webrtc::ForwardErrorCorrection::RecoveredPacket::RecoveredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 94 · prototype

```
webrtc::ForwardErrorCorrection::RecoveredPacket::RecoveredPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012940"></a>

## webrtc::ForwardErrorCorrection::RecoveredPacket::~RecoveredPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 95 · prototype

```
webrtc::ForwardErrorCorrection::RecoveredPacket::~RecoveredPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012941"></a>

## webrtc::ForwardErrorCorrection::ProtectedPacket::ProtectedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 110 · prototype

```
webrtc::ForwardErrorCorrection::ProtectedPacket::ProtectedPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012942"></a>

## webrtc::ForwardErrorCorrection::ProtectedPacket::~ProtectedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 111 · prototype

```
webrtc::ForwardErrorCorrection::ProtectedPacket::~ProtectedPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012943"></a>

## webrtc::ForwardErrorCorrection::ReceivedFecPacket::ReceivedFecPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 123 · prototype

```
webrtc::ForwardErrorCorrection::ReceivedFecPacket::ReceivedFecPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012944"></a>

## webrtc::ForwardErrorCorrection::ReceivedFecPacket::~ReceivedFecPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 124 · prototype

```
webrtc::ForwardErrorCorrection::ReceivedFecPacket::~ReceivedFecPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012945"></a>

## webrtc::ForwardErrorCorrection::~ForwardErrorCorrection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 145 · prototype

```
webrtc::ForwardErrorCorrection::~ForwardErrorCorrection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012946"></a>

## webrtc::ForwardErrorCorrection::CreateUlpfec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 148 · prototype

```
std::unique_ptr<ForwardErrorCorrection> webrtc::ForwardErrorCorrection::CreateUlpfec(uint32_t ssrc)
```

Комментарий исходника

```
Creates a ForwardErrorCorrection tailored for a specific FEC scheme.
```

<a id="sym-2012947"></a>

## webrtc::ForwardErrorCorrection::CreateFlexfec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 149 · prototype

```
std::unique_ptr<ForwardErrorCorrection> webrtc::ForwardErrorCorrection::CreateFlexfec(uint32_t ssrc,uint32_t protected_media_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012948"></a>

## webrtc::ForwardErrorCorrection::EncodeFec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 189 · prototype

```
int webrtc::ForwardErrorCorrection::EncodeFec(const PacketList & media_packets,uint8_t protection_factor,int num_important_packets,bool use_unequal_protection,FecMaskType fec_mask_type,std::list<Packet * > * fec_packets)
```

Комментарий исходника

```
Generates a list of FEC packets from supplied media packets.

Input:  media_packets          List of media packets to protect, of type
Packet. All packets must belong to the
same frame and the list must not be empty.
Input:  protection_factor      FEC protection overhead in the [0, 255]
domain. To obtain 100% overhead, or an
equal number of FEC packets as
media packets, use 255.
Input:  num_important_packets  The number of "important" packets in the
frame. These packets may receive greater
protection than the remaining packets.
The important packets must be located at the
start of the media packet list. For codecs
with data partitioning, the important
packets may correspond to first partition
packets.
Input:  use_unequal_protection Parameter to enable/disable unequal
protection (UEP) across packets. Enabling
UEP will allocate more protection to the
num_important_packets from the start of the
media_packets.
Input:  fec_mask_type          The type of packet mask used in the FEC.
Random or bursty type may be selected. The
bursty type is only defined up to 12 media
packets. If the number of media packets is
above 12, the packet masks from the random
table will be selected.
Output: fec_packets            List of pointers to generated FEC packets,
of type Packet. Must be empty on entry.
The memory available through the list will
be valid until the next call to
EncodeFec().

Returns 0 on success, -1 on failure.
```

<a id="sym-2012949"></a>

## webrtc::ForwardErrorCorrection::DecodeFec

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 218 · prototype

```
void webrtc::ForwardErrorCorrection::DecodeFec(const ReceivedPacket & received_packet,RecoveredPacketList * recovered_packets)
```

Комментарий исходника

```
Decodes a list of received media and FEC packets. It will parse the
`received_packets`, storing FEC packets internally, and move
media packets to `recovered_packets`. The recovered list will be
sorted by ascending sequence number and have duplicates removed.
The function should be called as new packets arrive, and
`recovered_packets` will be progressively assembled with each call.
When the function returns, `received_packets` will be empty.

The caller will allocate packets submitted through `received_packets`.
The function will handle allocation of recovered packets.

Input:  received_packets   List of new received packets, of type
ReceivedPacket, belonging to a single
frame. At output the list will be empty,
with packets either stored internally,
or accessible through the recovered list.
Output: recovered_packets  List of recovered media packets, of type
RecoveredPacket, belonging to a single
frame. The memory available through the
list will be valid until the next call to
DecodeFec().
```

<a id="sym-2012950"></a>

## webrtc::ForwardErrorCorrection::NumFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 223 · prototype

```
int webrtc::ForwardErrorCorrection::NumFecPackets(int num_media_packets,int protection_factor)
```

Комментарий исходника

```
Get the number of generated FEC packets, given the number of media packets
and the protection factor.
```

<a id="sym-2012951"></a>

## webrtc::ForwardErrorCorrection::MaxPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 227 · prototype

```
size_t webrtc::ForwardErrorCorrection::MaxPacketOverhead() const
```

Комментарий исходника

```
Gets the maximum size of the FEC headers in bytes, which must be
accounted for as packet overhead.
```

<a id="sym-2012952"></a>

## webrtc::ForwardErrorCorrection::ResetState

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 231 · prototype

```
void webrtc::ForwardErrorCorrection::ResetState(RecoveredPacketList * recovered_packets)
```

Комментарий исходника

```
Reset internal states from last frame and clear `recovered_packets`.
Frees all memory allocated by this class.
```

<a id="sym-2012953"></a>

## webrtc::ForwardErrorCorrection::ParseSequenceNumber

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 235 · prototype

```
uint16_t webrtc::ForwardErrorCorrection::ParseSequenceNumber(const uint8_t * packet)
```

Комментарий исходника

```
TODO(brandtr): Remove these functions when the Packet classes
have been refactored.
```

<a id="sym-2012954"></a>

## webrtc::ForwardErrorCorrection::ParseSsrc

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 236 · prototype

```
uint32_t webrtc::ForwardErrorCorrection::ParseSsrc(const uint8_t * packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012955"></a>

## webrtc::ForwardErrorCorrection::ForwardErrorCorrection

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 239 · prototype

```
webrtc::ForwardErrorCorrection::ForwardErrorCorrection(std::unique_ptr<FecHeaderReader> fec_header_reader,std::unique_ptr<FecHeaderWriter> fec_header_writer,uint32_t ssrc,uint32_t protected_media_ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012956"></a>

## webrtc::ForwardErrorCorrection::InsertZerosInPacketMasks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 251 · prototype

```
int webrtc::ForwardErrorCorrection::InsertZerosInPacketMasks(const PacketList & media_packets,size_t num_fec_packets)
```

Комментарий исходника

```
Analyzes `media_packets` for holes in the sequence and inserts zero columns
into the `packet_mask` where those holes are found. Zero columns means that
those packets will have no protection.
Returns the number of bits used for one row of the new packet mask.
Requires that `packet_mask` has at least 6 * `num_fec_packets` bytes
allocated.
```

<a id="sym-2012957"></a>

## webrtc::ForwardErrorCorrection::GenerateFecPayloads

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 255 · prototype

```
void webrtc::ForwardErrorCorrection::GenerateFecPayloads(const PacketList & media_packets,size_t num_fec_packets)
```

Комментарий исходника

```
Writes FEC payloads and some recovery fields in the FEC headers.
```

<a id="sym-2012958"></a>

## webrtc::ForwardErrorCorrection::FinalizeFecHeaders

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 260 · prototype

```
void webrtc::ForwardErrorCorrection::FinalizeFecHeaders(size_t num_fec_packets,uint32_t media_ssrc,uint16_t seq_num_base)
```

Комментарий исходника

```
Writes the FEC header fields that are not written by GenerateFecPayloads.
This includes writing the packet masks.
```

<a id="sym-2012959"></a>

## webrtc::ForwardErrorCorrection::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 266 · prototype

```
void webrtc::ForwardErrorCorrection::InsertPacket(const ReceivedPacket & received_packet,RecoveredPacketList * recovered_packets)
```

Комментарий исходника

```
Inserts the `received_packet` into the internal received FEC packet list
or into `recovered_packets`.
```

<a id="sym-2012960"></a>

## webrtc::ForwardErrorCorrection::InsertMediaPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 270 · prototype

```
void webrtc::ForwardErrorCorrection::InsertMediaPacket(RecoveredPacketList * recovered_packets,const ReceivedPacket & received_packet)
```

Комментарий исходника

```
Inserts the `received_packet` into `recovered_packets`. Deletes duplicates.
```

<a id="sym-2012961"></a>

## webrtc::ForwardErrorCorrection::UpdateCoveringFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 278 · prototype

```
void webrtc::ForwardErrorCorrection::UpdateCoveringFecPackets(const RecoveredPacket & packet)
```

Комментарий исходника

```
Assigns pointers to the recovered packet from all FEC packets which cover
it.
Note: This reduces the complexity when we want to try to recover a packet
since we don't have to find the intersection between recovered packets and
packets covered by the FEC packet.
```

<a id="sym-2012962"></a>

## webrtc::ForwardErrorCorrection::InsertFecPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 281 · prototype

```
void webrtc::ForwardErrorCorrection::InsertFecPacket(const RecoveredPacketList & recovered_packets,const ReceivedPacket & received_packet)
```

Комментарий исходника

```
Insert `received_packet` into internal FEC list. Deletes duplicates.
```

<a id="sym-2012963"></a>

## webrtc::ForwardErrorCorrection::AssignRecoveredPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 285 · prototype

```
void webrtc::ForwardErrorCorrection::AssignRecoveredPackets(const RecoveredPacketList & recovered_packets,ReceivedFecPacket * fec_packet)
```

Комментарий исходника

```
Assigns pointers to already recovered packets covered by `fec_packet`.
```

<a id="sym-2012964"></a>

## webrtc::ForwardErrorCorrection::AttemptRecovery

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 291 · prototype

```
void webrtc::ForwardErrorCorrection::AttemptRecovery(RecoveredPacketList * recovered_packets)
```

Комментарий исходника

```
Attempt to recover missing packets, using the internally stored
received FEC packets.
```

<a id="sym-2012965"></a>

## webrtc::ForwardErrorCorrection::StartPacketRecovery

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 295 · prototype

```
bool webrtc::ForwardErrorCorrection::StartPacketRecovery(const ReceivedFecPacket & fec_packet,RecoveredPacket * recovered_packet)
```

Комментарий исходника

```
Initializes headers and payload before the XOR operation
that recovers a packet.
```

<a id="sym-2012966"></a>

## webrtc::ForwardErrorCorrection::XorHeaders

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 301 · prototype

```
void webrtc::ForwardErrorCorrection::XorHeaders(const Packet & src,Packet * dst)
```

Комментарий исходника

```
Performs XOR between the first 8 bytes of `src` and `dst` and stores
the result in `dst`. The 3rd and 4th bytes are used for storing
the length recovery field.
```

<a id="sym-2012967"></a>

## webrtc::ForwardErrorCorrection::XorPayloads

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 306 · prototype

```
void webrtc::ForwardErrorCorrection::XorPayloads(const Packet & src,size_t payload_length,size_t dst_offset,Packet * dst)
```

Комментарий исходника

```
Performs XOR between the payloads of `src` and `dst` and stores the result
in `dst`. The parameter `dst_offset` determines at  what byte the
XOR operation starts in `dst`. In total, `payload_length` bytes are XORed.
```

<a id="sym-2012968"></a>

## webrtc::ForwardErrorCorrection::FinishPacketRecovery

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 313 · prototype

```
bool webrtc::ForwardErrorCorrection::FinishPacketRecovery(const ReceivedFecPacket & fec_packet,RecoveredPacket * recovered_packet)
```

Комментарий исходника

```
Finalizes recovery of packet by setting RTP header fields.
This is not specific to the FEC scheme used.
```

<a id="sym-2012969"></a>

## webrtc::ForwardErrorCorrection::RecoverPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 317 · prototype

```
bool webrtc::ForwardErrorCorrection::RecoverPacket(const ReceivedFecPacket & fec_packet,RecoveredPacket * recovered_packet)
```

Комментарий исходника

```
Recover a missing packet.
```

<a id="sym-2012970"></a>

## webrtc::ForwardErrorCorrection::NumCoveredPacketsMissing

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 324 · prototype

```
int webrtc::ForwardErrorCorrection::NumCoveredPacketsMissing(const ReceivedFecPacket & fec_packet)
```

Комментарий исходника

```
Get the number of missing media packets which are covered by `fec_packet`.
An FEC packet can recover at most one packet, and if zero packets are
missing the FEC packet can be discarded. This function returns 2 when two
or more packets are missing.
```

<a id="sym-2012971"></a>

## webrtc::ForwardErrorCorrection::DiscardOldRecoveredPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 328 · prototype

```
void webrtc::ForwardErrorCorrection::DiscardOldRecoveredPackets(RecoveredPacketList * recovered_packets)
```

Комментарий исходника

```
Discards old packets in `recovered_packets`, which are no longer relevant
for recovering lost packets.
```

<a id="sym-2012972"></a>

## webrtc::ForwardErrorCorrection::IsOldFecPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 332 · prototype

```
bool webrtc::ForwardErrorCorrection::IsOldFecPacket(const ReceivedFecPacket & fec_packet,const RecoveredPacketList * recovered_packets)
```

Комментарий исходника

```
Checks if the FEC packet is old enough and no longer relevant for
recovering lost media packets.
```

<a id="sym-2012973"></a>

## webrtc::FecHeaderReader::~FecHeaderReader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 358 · prototype

```
webrtc::FecHeaderReader::~FecHeaderReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012974"></a>

## webrtc::FecHeaderReader::MaxMediaPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 361 · prototype

```
size_t webrtc::FecHeaderReader::MaxMediaPackets() const
```

Комментарий исходника

```
The maximum number of media packets that can be covered by one FEC packet.
```

<a id="sym-2012975"></a>

## webrtc::FecHeaderReader::MaxFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 365 · prototype

```
size_t webrtc::FecHeaderReader::MaxFecPackets() const
```

Комментарий исходника

```
The maximum number of FEC packets that is supported, per call
to ForwardErrorCorrection::EncodeFec().
```

<a id="sym-2012976"></a>

## webrtc::FecHeaderReader::ReadFecHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 368 · prototype

```
bool webrtc::FecHeaderReader::ReadFecHeader(ForwardErrorCorrection::ReceivedFecPacket * fec_packet) const
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012977"></a>

## webrtc::FecHeaderReader::FecHeaderReader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 372 · prototype

```
webrtc::FecHeaderReader::FecHeaderReader(size_t max_media_packets,size_t max_fec_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012978"></a>

## webrtc::FecHeaderWriter::~FecHeaderWriter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 380 · prototype

```
webrtc::FecHeaderWriter::~FecHeaderWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012979"></a>

## webrtc::FecHeaderWriter::MaxMediaPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 383 · prototype

```
size_t webrtc::FecHeaderWriter::MaxMediaPackets() const
```

Комментарий исходника

```
The maximum number of media packets that can be covered by one FEC packet.
```

<a id="sym-2012980"></a>

## webrtc::FecHeaderWriter::MaxFecPackets

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 387 · prototype

```
size_t webrtc::FecHeaderWriter::MaxFecPackets() const
```

Комментарий исходника

```
The maximum number of FEC packets that is supported, per call
to ForwardErrorCorrection::EncodeFec().
```

<a id="sym-2012981"></a>

## webrtc::FecHeaderWriter::MaxPacketOverhead

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 390 · prototype

```
size_t webrtc::FecHeaderWriter::MaxPacketOverhead() const
```

Комментарий исходника

```
The maximum overhead (in bytes) per packet, due to FEC headers.
```

<a id="sym-2012982"></a>

## webrtc::FecHeaderWriter::MinPacketMaskSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 395 · prototype

```
size_t webrtc::FecHeaderWriter::MinPacketMaskSize(const uint8_t * packet_mask,size_t packet_mask_size) const
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012983"></a>

## webrtc::FecHeaderWriter::FecHeaderSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 399 · prototype

```
size_t webrtc::FecHeaderWriter::FecHeaderSize(size_t packet_mask_size) const
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012984"></a>

## webrtc::FecHeaderWriter::FinalizeFecHeader

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 402 · prototype

```
void webrtc::FecHeaderWriter::FinalizeFecHeader(uint32_t media_ssrc,uint16_t seq_num_base,const uint8_t * packet_mask,size_t packet_mask_size,ForwardErrorCorrection::Packet * fec_packet) const
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2012985"></a>

## webrtc::FecHeaderWriter::FecHeaderWriter

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction.h, строка 410 · prototype

```
webrtc::FecHeaderWriter::FecHeaderWriter(size_t max_media_packets,size_t max_fec_packets,size_t max_packet_overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012986"></a>

## webrtc::internal::PacketMaskTable::PacketMaskTable

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 43 · prototype

```
webrtc::internal::PacketMaskTable::PacketMaskTable(FecMaskType fec_mask_type,int num_media_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012987"></a>

## webrtc::internal::PacketMaskTable::~PacketMaskTable

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 44 · prototype

```
webrtc::internal::PacketMaskTable::~PacketMaskTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012988"></a>

## webrtc::internal::PacketMaskTable::LookUp

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 46 · prototype

```
rtc::ArrayView<const uint8_t> webrtc::internal::PacketMaskTable::LookUp(int num_media_packets,int num_fec_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012989"></a>

## webrtc::internal::PacketMaskTable::PickTable

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 50 · prototype

```
const uint8_t * webrtc::internal::PacketMaskTable::PickTable(FecMaskType fec_mask_type,int num_media_packets)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012990"></a>

## webrtc::internal::LookUpInFecTable

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 56 · prototype

```
rtc::ArrayView<const uint8_t> webrtc::internal::LookUpInFecTable(const uint8_t * table,int media_packet_index,int fec_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2012991"></a>

## webrtc::internal::GeneratePacketMasks

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 81 · prototype

```
void webrtc::internal::GeneratePacketMasks(int num_media_packets,int num_fec_packets,int num_imp_packets,bool use_unequal_protection,PacketMaskTable * mask_table,uint8_t * packet_mask)
```

Комментарий исходника

```
\param[in]  num_media_packets       The number of media packets to protect.
[1, max_media_packets].
\param[in]  num_fec_packets         The number of FEC packets which will
be generated. [1, num_media_packets].
\param[in]  num_imp_packets         The number of important packets.
[0, num_media_packets].
num_imp_packets = 0 is the equal
protection scenario.
\param[in]  use_unequal_protection  Enables unequal protection: allocates
more protection to the num_imp_packets.
\param[in]  mask_table              An instance of the `PacketMaskTable`
class, which contains the type of FEC
packet mask used, and a pointer to the
corresponding packet masks.
\param[out] packet_mask             A pointer to hold the packet mask array,
of size: num_fec_packets *
"number of mask bytes".
```

<a id="sym-2012992"></a>

## webrtc::internal::PacketMaskSize

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 90 · prototype

```
size_t webrtc::internal::PacketMaskSize(size_t num_sequence_numbers)
```

Комментарий исходника

```
Returns the required packet mask size, given the number of sequence numbers
that will be covered.
```

<a id="sym-2012993"></a>

## webrtc::internal::InsertZeroColumns

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 96 · prototype

```
void webrtc::internal::InsertZeroColumns(int num_zeros,uint8_t * new_mask,int new_mask_bytes,int num_fec_packets,int new_bit_index)
```

Комментарий исходника

```
Inserts `num_zeros` zero columns into `new_mask` at position
`new_bit_index`. If the current byte of `new_mask` can't fit all zeros, the
byte will be filled with zeros from `new_bit_index`, but the next byte will
be untouched.
```

<a id="sym-2012994"></a>

## webrtc::internal::CopyColumn

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/forward_error_correction_internal.h, строка 110 · prototype

```
void webrtc::internal::CopyColumn(uint8_t * new_mask,int new_mask_bytes,uint8_t * old_mask,int old_mask_bytes,int num_fec_packets,int new_bit_index,int old_bit_index)
```

Комментарий исходника

```
Copies the left most bit column from the byte pointed to by
`old_bit_index` in `old_mask` to the right most column of the byte pointed
to by `new_bit_index` in `new_mask`. `old_mask_bytes` and `new_mask_bytes`
represent the number of bytes used per row for each mask. `num_fec_packets`
represent the number of rows of the masks.
The copied bit is shifted out from `old_mask` and is shifted one step to
the left in `new_mask`. `new_mask` will contain "xxxx xxn0" after this
operation, where x are previously inserted bits and n is the new bit.
```

<a id="sym-2012995"></a>

## webrtc::PacketLossStats::PacketLossStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 24 · prototype

```
webrtc::PacketLossStats::PacketLossStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012996"></a>

## webrtc::PacketLossStats::~PacketLossStats

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 25 · prototype

```
webrtc::PacketLossStats::~PacketLossStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2012997"></a>

## webrtc::PacketLossStats::AddLostPacket

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 28 · prototype

```
void webrtc::PacketLossStats::AddLostPacket(uint16_t sequence_number)
```

Комментарий исходника

```
Adds a lost packet to the stats by sequence number.
```

<a id="sym-2012998"></a>

## webrtc::PacketLossStats::GetSingleLossCount

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 32 · prototype

```
int webrtc::PacketLossStats::GetSingleLossCount() const
```

Комментарий исходника

```
Queries the number of packets that were lost by themselves, no neighboring
packets were lost.
```

<a id="sym-2012999"></a>

## webrtc::PacketLossStats::GetMultipleLossEventCount

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 37 · prototype

```
int webrtc::PacketLossStats::GetMultipleLossEventCount() const
```

Комментарий исходника

```
Queries the number of times that multiple packets with sequential numbers
were lost. This is the number of events with more than one packet lost,
regardless of the size of the event;
```

<a id="sym-2013000"></a>

## webrtc::PacketLossStats::GetMultipleLossPacketCount

Source/ThirdParty/WebRTC/5414/Include/modules/rtp_rtcp/source/packet_loss_stats.h, строка 41 · prototype

```
int webrtc::PacketLossStats::GetMultipleLossPacketCount() const
```

Комментарий исходника

```
Queries the number of packets lost in multiple packet loss events. Combined
with the event count, this can be used to determine the average event size.
```

