# Записи 1387001–1388000

[По модулям](README.md) · [Предыдущий том](symbols-1387.md) · [Следующий том](symbols-1389.md)

<a id="sym-1387001"></a>

## FSceneViewport::UpdateViewportRHI

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 246 · prototype

```
void FSceneViewport::UpdateViewportRHI(bool bDestroyed,uint32 NewSizeX,uint32 NewSizeY,EWindowMode::Type NewWindowMode,EPixelFormat PreferredPixelFormat)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352221)

Комментарий исходника

```
Updates the viewport RHI with a new size and fullscreen flag
```

<a id="sym-1387002"></a>

## FSceneViewport::IsCameraCut

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 249 · prototype

```
bool FSceneViewport::IsCameraCut() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352198)

Комментарий исходника

```
ISlateViewport interface
```

<a id="sym-1387003"></a>

## FSceneViewport::GetViewportRenderTargetTexture

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 250 · prototype

```
FSlateShaderResource * FSceneViewport::GetViewportRenderTargetTexture() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352199)

<a id="sym-1387004"></a>

## FSceneViewport::Paint

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 251 · prototype

```
TUniquePtr<UE::Slate::FPaintScope> FSceneViewport::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352154)

<a id="sym-1387005"></a>

## FSceneViewport::OnCursorQuery

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 252 · prototype

```
FCursorReply FSceneViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352156)

<a id="sym-1387006"></a>

## FSceneViewport::OnMapCursor

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 253 · prototype

```
TOptional<TSharedRef<SWidget>> FSceneViewport::OnMapCursor(const FCursorReply & CursorReply)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352157)

<a id="sym-1387007"></a>

## FSceneViewport::OnMouseButtonDown

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 254 · prototype

```
FReply FSceneViewport::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352158)

<a id="sym-1387008"></a>

## FSceneViewport::OnMouseButtonUp

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 255 · prototype

```
FReply FSceneViewport::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352161)

<a id="sym-1387009"></a>

## FSceneViewport::OnMouseEnter

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 256 · prototype

```
void FSceneViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352162)

<a id="sym-1387010"></a>

## FSceneViewport::OnMouseLeave

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 257 · prototype

```
void FSceneViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352163)

<a id="sym-1387011"></a>

## FSceneViewport::OnMouseMove

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 258 · prototype

```
FReply FSceneViewport::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352164)

<a id="sym-1387012"></a>

## FSceneViewport::OnMouseWheel

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 259 · prototype

```
FReply FSceneViewport::OnMouseWheel(const FGeometry & InGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352165)

<a id="sym-1387013"></a>

## FSceneViewport::OnMouseButtonDoubleClick

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 260 · prototype

```
FReply FSceneViewport::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352166)

<a id="sym-1387014"></a>

## FSceneViewport::OnTouchStarted

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 261 · prototype

```
FReply FSceneViewport::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352167)

<a id="sym-1387015"></a>

## FSceneViewport::OnTouchMoved

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 262 · prototype

```
FReply FSceneViewport::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352168)

<a id="sym-1387016"></a>

## FSceneViewport::OnTouchEnded

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 263 · prototype

```
FReply FSceneViewport::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352169)

<a id="sym-1387017"></a>

## FSceneViewport::OnTouchForceChanged

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 264 · prototype

```
FReply FSceneViewport::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352170)

<a id="sym-1387018"></a>

## FSceneViewport::OnTouchFirstMove

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 265 · prototype

```
FReply FSceneViewport::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & TouchEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352171)

<a id="sym-1387019"></a>

## FSceneViewport::OnTouchGesture

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 266 · prototype

```
FReply FSceneViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & InGestureEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352172)

<a id="sym-1387020"></a>

## FSceneViewport::OnMotionDetected

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 267 · prototype

```
FReply FSceneViewport::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352173)

<a id="sym-1387021"></a>

## FSceneViewport::OnQueryPopupMethod

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 268 · prototype

```
FPopupMethodReply FSceneViewport::OnQueryPopupMethod() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352174)

<a id="sym-1387022"></a>

## FSceneViewport::HandleNavigation

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 269 · prototype

```
bool FSceneViewport::HandleNavigation(const uint32 InUserIndex,TSharedPtr<SWidget> InDestination)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352175)

<a id="sym-1387023"></a>

## FSceneViewport::OnQueryShowFocus

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 270 · prototype

```
TOptional<bool> FSceneViewport::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352176)

<a id="sym-1387024"></a>

## FSceneViewport::OnFinishedPointerInput

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 271 · prototype

```
void FSceneViewport::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352177)

<a id="sym-1387025"></a>

## FSceneViewport::OnKeyDown

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 272 · prototype

```
FReply FSceneViewport::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352178)

<a id="sym-1387026"></a>

## FSceneViewport::OnKeyUp

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 273 · prototype

```
FReply FSceneViewport::OnKeyUp(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352179)

<a id="sym-1387027"></a>

## FSceneViewport::OnAnalogValueChanged

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 274 · prototype

```
FReply FSceneViewport::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352180)

<a id="sym-1387028"></a>

## FSceneViewport::OnKeyChar

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 275 · prototype

```
FReply FSceneViewport::OnKeyChar(const FGeometry & InGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352181)

<a id="sym-1387029"></a>

## FSceneViewport::OnFocusReceived

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 276 · prototype

```
FReply FSceneViewport::OnFocusReceived(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352182)

<a id="sym-1387030"></a>

## FSceneViewport::OnFocusLost

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 277 · prototype

```
void FSceneViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352183)

<a id="sym-1387031"></a>

## FSceneViewport::OnViewportClosed

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 278 · prototype

```
void FSceneViewport::OnViewportClosed()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352184)

<a id="sym-1387032"></a>

## FSceneViewport::OnRequestWindowClose

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 279 · prototype

```
FReply FSceneViewport::OnRequestWindowClose()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352185)

<a id="sym-1387033"></a>

## FSceneViewport::GetWidget

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 280 · prototype

```
TWeakPtr<SWidget> FSceneViewport::GetWidget()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352186)

<a id="sym-1387034"></a>

## FSceneViewport::OnViewportActivated

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 281 · prototype

```
FReply FSceneViewport::OnViewportActivated(const FWindowActivateEvent & InActivateEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352187)

<a id="sym-1387035"></a>

## FSceneViewport::OnViewportDeactivated

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 282 · prototype

```
void FSceneViewport::OnViewportDeactivated(const FWindowActivateEvent & InActivateEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352197)

<a id="sym-1387036"></a>

## FSceneViewport::GetSize

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 283 · function

```
FIntPoint FSceneViewport::GetSize() const
```

Возвращает результат GetSizeXY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает GetSizeXY()
```

<a id="sym-1387037"></a>

## FSceneViewport::GetDisplayColorGamut

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 284 · prototype

```
EDisplayColorGamut FSceneViewport::GetDisplayColorGamut() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352188)

<a id="sym-1387038"></a>

## FSceneViewport::GetDisplayOutputFormat

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 285 · prototype

```
EDisplayOutputFormat FSceneViewport::GetDisplayOutputFormat() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352189)

<a id="sym-1387039"></a>

## FSceneViewport::GetSceneHDREnabled

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 286 · prototype

```
bool FSceneViewport::GetSceneHDREnabled() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352190)

<a id="sym-1387040"></a>

## FSceneViewport::GetMinimumLuminanceInNits

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 287 · prototype

```
float FSceneViewport::GetMinimumLuminanceInNits() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352191)

<a id="sym-1387041"></a>

## FSceneViewport::GetMaximumLuminanceInNits

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 288 · prototype

```
float FSceneViewport::GetMaximumLuminanceInNits() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352192)

<a id="sym-1387042"></a>

## FSceneViewport::GetMaximumFullFrameLuminanceInNits

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 289 · prototype

```
float FSceneViewport::GetMaximumFullFrameLuminanceInNits() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352193)

<a id="sym-1387043"></a>

## FSceneViewport::GetHDRPaperWhiteInNits

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 290 · prototype

```
float FSceneViewport::GetHDRPaperWhiteInNits() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352194)

<a id="sym-1387044"></a>

## FSceneViewport::GetLimitingColorSpace

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 291 · prototype

```
const UE::Color::FColorSpace & FSceneViewport::GetLimitingColorSpace() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352195)

<a id="sym-1387045"></a>

## FSceneViewport::GetViewportDynamicRange

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 292 · prototype

```
ESlateViewportDynamicRange FSceneViewport::GetViewportDynamicRange() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352196)

<a id="sym-1387046"></a>

## FSceneViewport::SetViewportSize

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 294 · prototype

```
void FSceneViewport::SetViewportSize(uint32 NewSizeX,uint32 NewSizeY)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352207)

<a id="sym-1387047"></a>

## FSceneViewport::SetFixedViewportSize

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 295 · prototype

```
void FSceneViewport::SetFixedViewportSize(uint32 NewSizeX,uint32 NewSizeY)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352206)

<a id="sym-1387048"></a>

## FSceneViewport::HasFixedSize

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 298 · prototype

```
bool FSceneViewport::HasFixedSize() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352205)

Комментарий исходника

```
Does the viewport has a fixed size
```

<a id="sym-1387049"></a>

## FSceneViewport::FindWindow

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 300 · prototype

```
TSharedPtr<SWindow> FSceneViewport::FindWindow() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352208)

<a id="sym-1387050"></a>

## FSceneViewport::IsStereoRenderingAllowed

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 303 · prototype

```
bool FSceneViewport::IsStereoRenderingAllowed() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352209)

Комментарий исходника

```
Should return true, if stereo rendering is allowed in this viewport
```

<a id="sym-1387051"></a>

## FSceneViewport::GetRenderTargetTextureSizeXY

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 306 · function

```
FIntPoint FSceneViewport::GetRenderTargetTextureSizeXY() const
```

AST · строки 306–306

```
306 Возвращает (RTTSize.X != 0) ? RTTSize : GetSizeXY()
```

<a id="sym-1387052"></a>

## FSceneViewport::GetSceneTargetFormat

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 309 · function

```
EPixelFormat FSceneViewport::GetSceneTargetFormat() const
```

AST · строки 309–309

```
309 Возвращает SceneTargetFormat
```

<a id="sym-1387053"></a>

## FSceneViewport::GetCachedGeometry

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 312 · function

```
const FGeometry & FSceneViewport::GetCachedGeometry() const
```

Границы Ctags · строки 312–312

```
312 Возвращает CachedGeometry
```

<a id="sym-1387054"></a>

## FSceneViewport::SetGammaOverride

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 315 · function

```
void FSceneViewport::SetGammaOverride(const float InGammaOverride)
```

Выполняет присваивание ViewportGammaOverride из InGammaOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в ViewportGammaOverride значение InGammaOverride
```

<a id="sym-1387055"></a>

## FSceneViewport::SetDebugCanvas

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 321 · prototype

```
void FSceneViewport::SetDebugCanvas(TSharedPtr<SDebugCanvas> InDebugCanvas)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352201)

Комментарий исходника

```
Sets the debug canvas used to display FCanvas on top of this viewport
```

<a id="sym-1387056"></a>

## FSceneViewport::PaintDebugCanvas

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 324 · prototype

```
void FSceneViewport::PaintDebugCanvas(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352202)

Комментарий исходника

```
Adds a draw element for the debug canvas.  Called externally by a widget that manages where the debug canvas draws
```

<a id="sym-1387057"></a>

## FSceneViewport::Destroy

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 330 · prototype

```
void FSceneViewport::Destroy()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352136)

Комментарий исходника

```
Called when this viewport is destroyed
```

<a id="sym-1387058"></a>

## FSceneViewport::InitRHI

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 333 · prototype

```
void FSceneViewport::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352230)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1387059"></a>

## FSceneViewport::ReleaseRHI

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 334 · prototype

```
void FSceneViewport::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352231)

<a id="sym-1387060"></a>

## FSceneViewport::GetFriendlyName

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 336 · function

```
FString FSceneViewport::GetFriendlyName() const
```

Возвращает результат FString с аргументами "FSlateSceneViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает FString("FSlateSceneViewport")
```

<a id="sym-1387061"></a>

## FSceneViewport::ResizeViewport

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 345 · prototype

```
void FSceneViewport::ResizeViewport(uint32 NewSizeX,uint32 NewSizeY,EWindowMode::Type NewWindowMode)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352210)

Комментарий исходника

```
Called from Slate when the viewport should be resized

@param NewSizeX		 The new width of the viewport
@param NewSizeY		 The new height of the viewport
@param NewWindowMode	 What window mode should the viewport be resized to
```

<a id="sym-1387062"></a>

## FSceneViewport::ProcessAccumulatedPointerInput

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 350 · prototype

```
void FSceneViewport::ProcessAccumulatedPointerInput()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352147)

Комментарий исходника

```
Called from slate when input is finished for this frame, and we should process any accumulated mouse data.
```

<a id="sym-1387063"></a>

## FSceneViewport::UpdateCachedCursorPos

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 358 · prototype

```
void FSceneViewport::UpdateCachedCursorPos(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,bool bIsMoveEvent=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352143)

Комментарий исходника

```
Updates the cached mouse position from a mouse event

@param InGeometry	The geometry of the viewport to convert to local space
@param InMouseEvent	The mouse event containing the position of the mouse in absolute space
```

<a id="sym-1387064"></a>

## FSceneViewport::UpdateCachedGeometry

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 366 · prototype

```
void FSceneViewport::UpdateCachedGeometry(const FGeometry & InGeometry)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352144)

Комментарий исходника

```
Updates the cached viewport geometry

@param InGeometry	The geometry of the viewport to convert to local space
@param InMouseEvent	The mouse event containing the position of the mouse in absolute space
```

<a id="sym-1387065"></a>

## FSceneViewport::UpdateModifierKeys

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 374 · prototype

```
void FSceneViewport::UpdateModifierKeys(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352145)

Комментарий исходника

```
Updates the KeyStateMap via the modifier keys from a mouse event.
This ensures that the key state is correct after focus changes.

@param InMouseEvent	The mouse event containing the current state of modifier keys.
```

<a id="sym-1387066"></a>

## FSceneViewport::ApplyModifierKeys

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 382 · prototype

```
void FSceneViewport::ApplyModifierKeys(const FModifierKeysState & InKeysState,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352146)

Комментарий исходника

```
Calls InputKey on the ViewportClient via the modifier keys.
This ensures that the key state is correct just prior to focus change

@param InKeysState	The key state containing the states of the modifier keys
```

<a id="sym-1387067"></a>

## FSceneViewport::AcquireFocusAndCapture

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 385 · prototype

```
FReply FSceneViewport::AcquireFocusAndCapture(FIntPoint MousePosition,EFocusCause FocusCause=EFocusCause::SetDirectly)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352159)

Комментарий исходника

```
Utility function to create an FReply that properly gets Focus and capture based on the settings
```

<a id="sym-1387068"></a>

## FSceneViewport::IsCurrentlyGameViewport

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 388 · prototype

```
bool FSceneViewport::IsCurrentlyGameViewport()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352160)

Комментарий исходника

```
Utility function to figure out if we are currently a game viewport
```

<a id="sym-1387069"></a>

## FSceneViewport::UseSeparateRenderTarget

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 392 · function

```
bool FSceneViewport::UseSeparateRenderTarget() const
```

AST · строки 392–395

```
394 Возвращает bUseSeparateRenderTarget || bForceSeparateRenderTarget
```

<a id="sym-1387070"></a>

## FSceneViewport::IsStereoscopic3D

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 397 · prototype

```
bool FSceneViewport::IsStereoscopic3D() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352200)

<a id="sym-1387071"></a>

## FSceneViewport::IsInPermanentCapture

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 400 · prototype

```
bool FSceneViewport::IsInPermanentCapture()
```

Комментарий исходника

```
@return Returns true if the viewport needs permanent capture.
```

<a id="sym-1387072"></a>

## FSceneViewport::FFrameData::FFrameData

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 474 · prototype

```
FSceneViewport::FFrameData::FFrameData()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387073"></a>

## FSceneViewport::FFrameData::FFrameData

Source/Runtime/Engine/Public/Slate/SceneViewport.h, строка 475 · function

```
FSceneViewport::FFrameData::FFrameData(FSlateRenderTargetRHI * InSlateHandle)
```

AST · строки 475–478

```
476 Инициализирует — : SlateHandle(InSlateHandle)
477 Пустое тело функции.
```

<a id="sym-1387074"></a>

## FSlateGameResources::New

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 27 · prototype

```
TSharedRef<FSlateGameResources> FSlateGameResources::New(const FName & InStyleSetName,const FString & ScopeToDirectory,const FString & InBasePath=FString ())
```

[Разбор связанной реализации](symbols-1353.md#sym-1352235)

Комментарий исходника

```
Create a new Slate resource set that is scoped to the ScopeToDirectory.

All paths will be formed as InBasePath + "/" + AssetPath. Lookups will be restricted to ScopeToDirectory.
e.g. Resources.Initialize( "/Game/Widgets/SFortChest", "/Game/Widgets" )
     Resources.GetBrush( "SFortChest/SomeBrush" );         // Will look up "/Game/Widgets" + "/" + "SFortChest/SomeBrush" = "/Game/Widgets/SFortChest/SomeBrush"
     Resources.GetBrush( "SSomeOtherWidget/SomeBrush" );   // Will fail because "/Game/Widgets/SSomeOtherWidget/SomeBrush" is outside directory to which we scoped.
```

<a id="sym-1387075"></a>

## FSlateGameResources::FSlateGameResources

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 33 · prototype

```
FSlateGameResources::FSlateGameResources(const FName & InStyleSetName)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352236)

Комментарий исходника

```
Construct a style chunk.
@param InStyleSetName The name used to identity this style set
```

<a id="sym-1387076"></a>

## FSlateGameResources::~FSlateGameResources

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 35 · prototype

```
FSlateGameResources::~FSlateGameResources()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352237)

<a id="sym-1387077"></a>

## FSlateGameResources::Initialize

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 38 · prototype

```
void FSlateGameResources::Initialize(const FString & ScopeToDirectory,const FString & InBasePath)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352249)

Комментарий исходника

```
@See New()
```

<a id="sym-1387078"></a>

## FSlateGameResources::GetResources

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 44 · prototype

```
void FSlateGameResources::GetResources(TArray<const FSlateBrush * > & OutResources) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352244)

Комментарий исходника

```
Populate an array of FSlateBrush with resources consumed by this style chunk.
@param OutResources - the array to populate.
```

<a id="sym-1387079"></a>

## FSlateGameResources::SetContentRoot

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 46 · prototype

```
void FSlateGameResources::SetContentRoot(const FString & InContentRootDir)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352238)

<a id="sym-1387080"></a>

## FSlateGameResources::GetBrush

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 48 · prototype

```
const FSlateBrush * FSlateGameResources::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=NULL,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352239)

<a id="sym-1387081"></a>

## FSlateGameResources::GetOptionalBrush

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 49 · prototype

```
const FSlateBrush * FSlateGameResources::GetOptionalBrush(const FName PropertyName,const ANSICHAR * Specifier=NULL,const FSlateBrush * const DefaultBrush=FStyleDefaults::GetNoBrush ()) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352240)

<a id="sym-1387082"></a>

## FSlateGameResources::GetCurveFloat

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 51 · prototype

```
UCurveFloat * FSlateGameResources::GetCurveFloat(const FName AssetName) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352241)

<a id="sym-1387083"></a>

## FSlateGameResources::GetCurveVector

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 52 · prototype

```
UCurveVector * FSlateGameResources::GetCurveVector(const FName AssetName) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352242)

<a id="sym-1387084"></a>

## FSlateGameResources::GetCurveLinearColor

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 53 · prototype

```
UCurveLinearColor * FSlateGameResources::GetCurveLinearColor(const FName AssetName) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352243)

<a id="sym-1387085"></a>

## FSlateGameResources::GetWidgetStyleInternal

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 57 · prototype

```
const FSlateWidgetStyle * FSlateGameResources::GetWidgetStyleInternal(const FName DesiredTypeName,const FName StyleName,const FSlateWidgetStyle * DefaultStyle,bool bWarnIfNotFound) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352245)

<a id="sym-1387086"></a>

## FSlateGameResources::Log

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 59 · prototype

```
void FSlateGameResources::Log(ISlateStyle::EStyleMessageSeverity Severity,const FText & Message) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352246)

<a id="sym-1387087"></a>

## FSlateGameResources::Log

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 61 · prototype

```
void FSlateGameResources::Log(const TSharedRef<class FTokenizedMessage> & Message) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352248)

<a id="sym-1387088"></a>

## FSlateGameResources::AddAsset

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 64 · prototype

```
void FSlateGameResources::AddAsset(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352250)

Комментарий исходника

```
Callback registered to the Asset Registry to be notified when an asset is added.
```

<a id="sym-1387089"></a>

## FSlateGameResources::RemoveAsset

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 67 · prototype

```
void FSlateGameResources::RemoveAsset(const FAssetData & InRemovedAssetData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352251)

Комментарий исходника

```
Callback registered to the Asset Registry to be notified when an asset is removed.
```

<a id="sym-1387090"></a>

## FSlateGameResources::ShouldCache

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 69 · prototype

```
bool FSlateGameResources::ShouldCache(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352252)

<a id="sym-1387091"></a>

## FSlateGameResources::AddAssetToCache

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 71 · prototype

```
void FSlateGameResources::AddAssetToCache(UObject * InStyleObject,bool bEnsureUniqueness)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352253)

<a id="sym-1387092"></a>

## FSlateGameResources::RemoveAssetFromCache

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 73 · prototype

```
void FSlateGameResources::RemoveAssetFromCache(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352254)

<a id="sym-1387093"></a>

## FSlateGameResources::GenerateMapName

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 75 · prototype

```
FName FSlateGameResources::GenerateMapName(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352255)

<a id="sym-1387094"></a>

## FSlateGameResources::GenerateMapName

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 77 · prototype

```
FName FSlateGameResources::GenerateMapName(UObject * StyleObject)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352256)

<a id="sym-1387095"></a>

## FSlateGameResources::GetCleanName

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 86 · prototype

```
FName FSlateGameResources::GetCleanName(const FName & AssetName) const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352257)

Комментарий исходника

```
Takes paths from the Editor's "Copy Reference" button and turns them into paths accepted by this object.

  Example: 
  This: "SlateBrushAsset'/Game/UI/STeamAndHeroSelection/CS_Port_Brush.CS_Port_Brush'"
 into
 This: "/Game/UI/STeamAndHeroSelection/CS_Port_Brush"
```

<a id="sym-1387096"></a>

## FSlateGameResources::AddReferencedObjects

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 88 · prototype

```
void FSlateGameResources::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352258)

<a id="sym-1387097"></a>

## FSlateGameResources::GetReferencerName

Source/Runtime/Engine/Public/Slate/SlateGameResources.h, строка 89 · prototype

```
FString FSlateGameResources::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352259)

<a id="sym-1387098"></a>

## FSlateAtlasData::FSlateAtlasData

Source/Runtime/Engine/Public/Slate/SlateTextureAtlasInterface.h, строка 17 · function

```
FSlateAtlasData::FSlateAtlasData(UTexture * InAtlasTexture,FVector2D InStartUV,FVector2D InSizeUV)
```

AST · строки 17–22

```
18 Инициализирует — : AtlasTexture(InAtlasTexture) , StartUV(InStartUV) , SizeUV(InSizeUV)
21 Пустое тело функции.
```

<a id="sym-1387099"></a>

## FSlateAtlasData::GetSourceDimensions

Source/Runtime/Engine/Public/Slate/SlateTextureAtlasInterface.h, строка 37 · function

```
FVector2D FSlateAtlasData::GetSourceDimensions() const
```

AST · строки 37–47

```
39 Если ( AtlasTexture )
41   Возвращает FVector2D(AtlasTexture->GetSurfaceWidth() * SizeUV.X, AtlasTexture->GetSurfaceHeight() * SizeUV.Y)
43 Иначе
45   Возвращает FVector2D(0, 0)
```

<a id="sym-1387100"></a>

## ISlateTextureAtlasInterface::GetSlateAtlasData

Source/Runtime/Engine/Public/Slate/SlateTextureAtlasInterface.h, строка 70 · prototype

```
FSlateAtlasData ISlateTextureAtlasInterface::GetSlateAtlasData() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387101"></a>

## FSlateTexture2DRHIRef::FSlateTexture2DRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 20 · prototype

```
FSlateTexture2DRHIRef::FSlateTexture2DRHIRef(FTextureRHIRef InRef,uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352267)

<a id="sym-1387102"></a>

## FSlateTexture2DRHIRef::FSlateTexture2DRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 21 · prototype

```
FSlateTexture2DRHIRef::FSlateTexture2DRHIRef(uint32 InWidth,uint32 InHeight,EPixelFormat InPixelFormat,TSharedPtr<FSlateTextureData,ESPMode::ThreadSafe> InTextureData,ETextureCreateFlags InTexCreateFlags=TexCreate_None,bool bCreateEmptyTexture=false)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352268)

<a id="sym-1387103"></a>

## FSlateTexture2DRHIRef::~FSlateTexture2DRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 23 · prototype

```
FSlateTexture2DRHIRef::~FSlateTexture2DRHIRef()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352269)

<a id="sym-1387104"></a>

## FSlateTexture2DRHIRef::Cleanup

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 25 · prototype

```
void FSlateTexture2DRHIRef::Cleanup()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352270)

<a id="sym-1387105"></a>

## FSlateTexture2DRHIRef::GetWidth

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 27 · function

```
uint32 FSlateTexture2DRHIRef::GetWidth() const
```

AST · строки 27–27

```
27 Возвращает Width
```

<a id="sym-1387106"></a>

## FSlateTexture2DRHIRef::GetHeight

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 28 · function

```
uint32 FSlateTexture2DRHIRef::GetHeight() const
```

AST · строки 28–28

```
28 Возвращает Height
```

<a id="sym-1387107"></a>

## FSlateTexture2DRHIRef::InitRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 31 · prototype

```
void FSlateTexture2DRHIRef::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352271)

Комментарий исходника

```
FRenderResource Interface.  Called when render resources need to be initialized
```

<a id="sym-1387108"></a>

## FSlateTexture2DRHIRef::ReleaseRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 34 · prototype

```
void FSlateTexture2DRHIRef::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352272)

Комментарий исходника

```
FRenderResource Interface.  Called when render resources need to be released
```

<a id="sym-1387109"></a>

## FSlateTexture2DRHIRef::Resize

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 39 · prototype

```
void FSlateTexture2DRHIRef::Resize(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352273)

Комментарий исходника

```
Resize the texture.  Can only be called on the render thread
```

<a id="sym-1387110"></a>

## FSlateTexture2DRHIRef::IsValid

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 44 · function

```
bool FSlateTexture2DRHIRef::IsValid() const
```

Возвращает результат IsValidRef с аргументами  ShaderResource . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает IsValidRef( ShaderResource )
```

<a id="sym-1387111"></a>

## FSlateTexture2DRHIRef::SetRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 49 · prototype

```
void FSlateTexture2DRHIRef::SetRHIRef(FTextureRHIRef InRenderTargetTexture,uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352274)

Комментарий исходника

```
Sets the RHI Ref to use.
```

<a id="sym-1387112"></a>

## FSlateTexture2DRHIRef::GetRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 51 · function

```
FTextureRHIRef FSlateTexture2DRHIRef::GetRHIRef() const
```

AST · строки 51–51

```
51 Возвращает ShaderResource
```

<a id="sym-1387113"></a>

## FSlateTexture2DRHIRef::SetTextureData

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 58 · prototype

```
void FSlateTexture2DRHIRef::SetTextureData(FSlateTextureDataPtr NewTextureData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352275)

Комментарий исходника

```
Sets the bulk data for this texture.  Note: Does not reinitialize the resource,  Can only be used on the render thread

@param NewTextureData	The new bulk data
```

<a id="sym-1387114"></a>

## FSlateTexture2DRHIRef::SetTextureData

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 68 · prototype

```
void FSlateTexture2DRHIRef::SetTextureData(FSlateTextureDataPtr NewTextureData,EPixelFormat InPixelFormat,ETextureCreateFlags InTexCreateFlags)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352276)

Комментарий исходника

```
Sets the bulk data for this texture and the format of the rendering resource
Note: Does not reinitialize the resource.  Can only be used on the render thread

@param NewTextureData	The new texture data
@param InPixelFormat		The format of the texture data
@param InTexCreateFlags	Flags for creating the rendering resource
```

<a id="sym-1387115"></a>

## FSlateTexture2DRHIRef::ClearTextureData

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 73 · prototype

```
void FSlateTexture2DRHIRef::ClearTextureData()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352277)

Комментарий исходника

```
Clears texture data being used.  Can only be accessed on the render thread
```

<a id="sym-1387116"></a>

## FSlateTexture2DRHIRef::GetPixelFormat

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 78 · function

```
EPixelFormat FSlateTexture2DRHIRef::GetPixelFormat() const
```

AST · строки 78–78

```
78 Возвращает PixelFormat
```

<a id="sym-1387117"></a>

## FSlateTexture2DRHIRef::GetSlateResource

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 81 · function

```
FSlateShaderResource * FSlateTexture2DRHIRef::GetSlateResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 81–81

```
81 Возвращает this
```

<a id="sym-1387118"></a>

## FSlateTexture2DRHIRef::GetRenderResource

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 82 · function

```
FRenderResource * FSlateTexture2DRHIRef::GetRenderResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 82–82

```
82 Возвращает this
```

<a id="sym-1387119"></a>

## FSlateTexture2DRHIRef::ResizeTexture

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 83 · prototype

```
void FSlateTexture2DRHIRef::ResizeTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352278)

<a id="sym-1387120"></a>

## FSlateTexture2DRHIRef::UpdateTexture

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 84 · prototype

```
void FSlateTexture2DRHIRef::UpdateTexture(const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352281)

<a id="sym-1387121"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafe

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 85 · prototype

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafe(const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352283)

<a id="sym-1387122"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafeRaw

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 86 · prototype

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafeRaw(uint32 Width,uint32 Height,const void * Buffer,const FIntRect & Dirty)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352285)

<a id="sym-1387123"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithTextureData

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 87 · prototype

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * BulkData)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352286)

<a id="sym-1387124"></a>

## FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 88 · function

```
void FSlateTexture2DRHIRef::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & Dirty=FIntRect ())
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1387125"></a>

## FSlateTexture2DRHIRef::SetTextureData

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 95 · prototype

```
void FSlateTexture2DRHIRef::SetTextureData(FRHICommandListImmediate & RHICmdList,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352280)

<a id="sym-1387126"></a>

## FSlateRenderTargetRHI::FSlateRenderTargetRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 113 · function

```
FSlateRenderTargetRHI::FSlateRenderTargetRHI(FTextureRHIRef InRenderTargetTexture,uint32 InWidth,uint32 InHeight)
```

AST · строки 113–118

```
114 Инициализирует — : TSlateTexture( InRenderTargetTexture ) , Width( InWidth ) , Height( InHeight )
117 Пустое тело функции.
```

<a id="sym-1387127"></a>

## FSlateRenderTargetRHI::InitRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 120 · function

```
void FSlateRenderTargetRHI::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1387128"></a>

## FSlateRenderTargetRHI::ReleaseRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 125 · function

```
void FSlateRenderTargetRHI::ReleaseRHI()
```

Передаёт управление ShaderResource.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает ShaderResource.SafeRelease()
```

<a id="sym-1387129"></a>

## FSlateRenderTargetRHI::GetWidth

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 130 · function

```
uint32 FSlateRenderTargetRHI::GetWidth() const
```

AST · строки 130–130

```
130 Возвращает Width
```

<a id="sym-1387130"></a>

## FSlateRenderTargetRHI::GetHeight

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 131 · function

```
uint32 FSlateRenderTargetRHI::GetHeight() const
```

AST · строки 131–131

```
131 Возвращает Height
```

<a id="sym-1387131"></a>

## FSlateRenderTargetRHI::SetRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 136 · prototype

```
void FSlateRenderTargetRHI::SetRHIRef(FTextureRHIRef InRenderTargetTexture,uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352288)

Комментарий исходника

```
Sets the RHI Ref to use.  Useful for reusing this class for multiple render targets
```

<a id="sym-1387132"></a>

## FSlateRenderTargetRHI::GetRHIRef

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 138 · function

```
FTextureRHIRef FSlateRenderTargetRHI::GetRHIRef() const
```

AST · строки 138–138

```
138 Возвращает ShaderResource
```

<a id="sym-1387133"></a>

## FSlateTextureRenderTarget2DResource::FSlateTextureRenderTarget2DResource

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 151 · prototype

```
FSlateTextureRenderTarget2DResource::FSlateTextureRenderTarget2DResource(const FLinearColor & InClearColor,int32 InTargetSizeX,int32 InTargetSizeY,uint8 InFormat,ESamplerFilter InFilter,TextureAddress InAddressX,TextureAddress InAddressY,float InTargetGamma)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352289)

Комментарий исходника

```
Constructor
```

<a id="sym-1387134"></a>

## FSlateTextureRenderTarget2DResource::SetSize

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 154 · prototype

```
void FSlateTextureRenderTarget2DResource::SetSize(int32 InSizeX,int32 InSizeY)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352290)

Комментарий исходника

```
Resizes the render target
```

<a id="sym-1387135"></a>

## FSlateTextureRenderTarget2DResource::ClampSize

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 158 · prototype

```
void FSlateTextureRenderTarget2DResource::ClampSize(int32 SizeX,int32 SizeY)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352291)

Комментарий исходника

```
FTextureRenderTargetResource implementation
```

<a id="sym-1387136"></a>

## FSlateTextureRenderTarget2DResource::InitRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 161 · prototype

```
void FSlateTextureRenderTarget2DResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352292)

Комментарий исходника

```
FRenderResource implementation
```

<a id="sym-1387137"></a>

## FSlateTextureRenderTarget2DResource::ReleaseRHI

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 162 · prototype

```
void FSlateTextureRenderTarget2DResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1353.md#sym-1352293)

<a id="sym-1387138"></a>

## FSlateTextureRenderTarget2DResource::GetSizeX

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 165 · prototype

```
uint32 FSlateTextureRenderTarget2DResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352295)

Комментарий исходника

```
FRenderTarget interface
```

<a id="sym-1387139"></a>

## FSlateTextureRenderTarget2DResource::GetSizeY

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 166 · prototype

```
uint32 FSlateTextureRenderTarget2DResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352296)

<a id="sym-1387140"></a>

## FSlateTextureRenderTarget2DResource::GetSizeXY

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 167 · prototype

```
FIntPoint FSlateTextureRenderTarget2DResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352297)

<a id="sym-1387141"></a>

## FSlateTextureRenderTarget2DResource::GetDisplayGamma

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 168 · prototype

```
float FSlateTextureRenderTarget2DResource::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1353.md#sym-1352298)

<a id="sym-1387142"></a>

## FSlateTextureRenderTarget2DResource::UpdateDeferredResource

Source/Runtime/Engine/Public/Slate/SlateTextures.h, строка 173 · prototype

```
void FSlateTextureRenderTarget2DResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1353.md#sym-1352294)

Комментарий исходника

```
FDeferredUpdateResource implementation
```

<a id="sym-1387143"></a>

## ISlateViewportProvider::~ISlateViewportProvider

Source/Runtime/Engine/Public/Slate/SlateViewportProvider.h, строка 12 · prototype

```
ISlateViewportProvider::~ISlateViewportProvider()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387144"></a>

## ISlateViewportProvider::GetBackBufferResource

Source/Runtime/Engine/Public/Slate/SlateViewportProvider.h, строка 16 · prototype

```
class:FRHITexture * ISlateViewportProvider::GetBackBufferResource() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387145"></a>

## ISlateViewportProvider::SetCustomPresent

Source/Runtime/Engine/Public/Slate/SlateViewportProvider.h, строка 19 · prototype

```
void ISlateViewportProvider::SetCustomPresent(class FRHICustomPresent * CustomPresent)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387146"></a>

## ISlateViewportProvider::SetWindowCropSize

Source/Runtime/Engine/Public/Slate/SlateViewportProvider.h, строка 22 · prototype

```
void ISlateViewportProvider::SetWindowCropSize(FIntRect & NewCropWindow)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387147"></a>

## FSoundWaveCompilingManager::Get

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 18 · prototype

```
FSoundWaveCompilingManager & FSoundWaveCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353124)

<a id="sym-1387148"></a>

## FSoundWaveCompilingManager::IsAsyncSoundWaveCompilationEnabled

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 23 · prototype

```
bool FSoundWaveCompilingManager::IsAsyncSoundWaveCompilationEnabled() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353120)

Комментарий исходника

```
Returns true if the feature is currently activated.
```

<a id="sym-1387149"></a>

## FSoundWaveCompilingManager::GetNumRemainingSoundWaves

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 28 · prototype

```
int32 FSoundWaveCompilingManager::GetNumRemainingSoundWaves() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353125)

Комментарий исходника

```
Returns the number of outstanding sound wave compilations.
```

<a id="sym-1387150"></a>

## FSoundWaveCompilingManager::AddSoundWaves

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 33 · prototype

```
void FSoundWaveCompilingManager::AddSoundWaves(TArrayView<USoundWave * const> InSoundWaves)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353127)

Комментарий исходника

```
Adds sound waves compiled asynchronously so they are monitored.
```

<a id="sym-1387151"></a>

## FSoundWaveCompilingManager::FinishCompilation

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 38 · prototype

```
void FSoundWaveCompilingManager::FinishCompilation(TArrayView<USoundWave * const> InSoundWaves)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353128)

Комментарий исходника

```
Blocks until completion of the requested sound waves.
```

<a id="sym-1387152"></a>

## FSoundWaveCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 43 · prototype

```
void FSoundWaveCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353137)

Комментарий исходника

```
Blocks until completion of all async texture compilation.
```

<a id="sym-1387153"></a>

## FSoundWaveCompilingManager::IsAsyncCompilationAllowed

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 48 · prototype

```
bool FSoundWaveCompilingManager::IsAsyncCompilationAllowed(USoundWave * InSoundWave) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353123)

Комментарий исходника

```
Returns if asynchronous compilation is allowed for this sound wave.
```

<a id="sym-1387154"></a>

## FSoundWaveCompilingManager::GetBasePriority

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 53 · prototype

```
EQueuedWorkPriority FSoundWaveCompilingManager::GetBasePriority(USoundWave * InSoundWave) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353116)

Комментарий исходника

```
Returns the priority at which the given sound waves should be scheduled.
```

<a id="sym-1387155"></a>

## FSoundWaveCompilingManager::GetThreadPool

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 58 · prototype

```
FQueuedThreadPool * FSoundWaveCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353117)

Комментарий исходника

```
Returns the threadpool where sound waves compilation should be scheduled.
```

<a id="sym-1387156"></a>

## FSoundWaveCompilingManager::Shutdown

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 63 · prototype

```
void FSoundWaveCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353119)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1387157"></a>

## FSoundWaveCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 68 · prototype

```
void FSoundWaveCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353140)

Комментарий исходника

```
Called once per frame, fetches completed tasks and actives them in the world.
```

<a id="sym-1387158"></a>

## FSoundWaveCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 73 · prototype

```
FName FSoundWaveCompilingManager::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353112)

Комментарий исходника

```
Get the name of the asset type this compiler handles
```

<a id="sym-1387159"></a>

## FSoundWaveCompilingManager::FSoundWaveCompilingManager

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 78 · prototype

```
FSoundWaveCompilingManager::FSoundWaveCompilingManager()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353111)

<a id="sym-1387160"></a>

## FSoundWaveCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 84 · prototype

```
FName FSoundWaveCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353113)

<a id="sym-1387161"></a>

## FSoundWaveCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 85 · prototype

```
FTextFormat FSoundWaveCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353115)

<a id="sym-1387162"></a>

## FSoundWaveCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 86 · prototype

```
TArrayView<FName> FSoundWaveCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353114)

<a id="sym-1387163"></a>

## FSoundWaveCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 87 · prototype

```
int32 FSoundWaveCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353126)

<a id="sym-1387164"></a>

## FSoundWaveCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 90 · prototype

```
void FSoundWaveCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353138)

Комментарий исходника

```
Handle generic finish compilation
```

<a id="sym-1387165"></a>

## FSoundWaveCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 92 · prototype

```
void FSoundWaveCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353121)

<a id="sym-1387166"></a>

## FSoundWaveCompilingManager::PostCompilation

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 93 · prototype

```
void FSoundWaveCompilingManager::PostCompilation(TArrayView<USoundWave * const> InCompiledSoundWaves)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353135)

<a id="sym-1387167"></a>

## FSoundWaveCompilingManager::PostCompilation

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 94 · prototype

```
void FSoundWaveCompilingManager::PostCompilation(USoundWave * SoundWave)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353122)

<a id="sym-1387168"></a>

## FSoundWaveCompilingManager::ProcessSoundWaves

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 95 · prototype

```
void FSoundWaveCompilingManager::ProcessSoundWaves(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353139)

<a id="sym-1387169"></a>

## FSoundWaveCompilingManager::GatherPendingSoundWaves

Source/Runtime/Engine/Public/SoundWaveCompiler.h, строка 96 · prototype

```
TArray<USoundWave * > FSoundWaveCompilingManager::GatherPendingSoundWaves()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353136)

<a id="sym-1387170"></a>

## FSpanAllocator::FSpanAllocator

Source/Runtime/Engine/Public/SpanAllocator.h, строка 20 · prototype

```
FSpanAllocator::FSpanAllocator(bool bInGrowOnly=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353272)

Комментарий исходника

```
If bInGrowOnly is true the size reported by GetMaxSize() will never decrease except when for when Reset() or Empty() is called.
```

<a id="sym-1387171"></a>

## FSpanAllocator::Allocate

Source/Runtime/Engine/Public/SpanAllocator.h, строка 23 · function

```
int32 FSpanAllocator::Allocate(int32 Num=1)
```

AST · строки 23–60

```
25 Объявляет — int32 FoundIndex = SearchFreeList(Num, FirstNonEmptySpan);
27 Если (FoundIndex == INDEX_NONE && !PendingFreeSpans.IsEmpty())
29   Вызывает Consolidate()
30   Записывает в FoundIndex значение SearchFreeList(Num, FirstNonEmptySpan)
33 Обновляет CurrentSize операцией += с Num
36 Если (FoundIndex != INDEX_NONE)
38   Объявляет — FLinearAllocation FreeSpan = FreeSpans[FoundIndex];
42   Записывает в FreeSpans[FoundIndex] значение FLinearAllocation{ FreeSpan.StartOffset + Num, FreeSpan.Num - Num }
45   Если (FreeSpan.Num == Num && FirstNonEmptySpan == FoundIndex)
47     Записывает в FirstNonEmptySpan значение FoundIndex + 1
50   Возвращает FreeSpan.StartOffset
54 Объявляет — int32 StartOffset = CurrentMaxSize;
55 Записывает в CurrentMaxSize значение CurrentMaxSize + Num
57 Записывает в PeakMaxSize значение FMath::Max(PeakMaxSize, CurrentMaxSize)
59 Возвращает StartOffset
```

<a id="sym-1387172"></a>

## FSpanAllocator::Free

Source/Runtime/Engine/Public/SpanAllocator.h, строка 63 · function

```
void FSpanAllocator::Free(int32 BaseOffset,int32 Num=1)
```

AST · строки 63–69

```
65 Вызывает checkSlow(BaseOffset + Num <= CurrentMaxSize)
66 Вызывает checkSlow(Num <= CurrentSize)
67 Вызывает PendingFreeSpans.Add(FLinearAllocation{ BaseOffset, Num })
68 Обновляет CurrentSize операцией -= с Num
```

<a id="sym-1387173"></a>

## FSpanAllocator::Reset

Source/Runtime/Engine/Public/SpanAllocator.h, строка 71 · prototype

```
void FSpanAllocator::Reset()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353273)

<a id="sym-1387174"></a>

## FSpanAllocator::Empty

Source/Runtime/Engine/Public/SpanAllocator.h, строка 73 · prototype

```
void FSpanAllocator::Empty()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353274)

<a id="sym-1387175"></a>

## FSpanAllocator::GetSparselyAllocatedSize

Source/Runtime/Engine/Public/SpanAllocator.h, строка 75 · function

```
int32 FSpanAllocator::GetSparselyAllocatedSize() const
```

AST · строки 75–78

```
77 Возвращает CurrentSize
```

<a id="sym-1387176"></a>

## FSpanAllocator::GetMaxSize

Source/Runtime/Engine/Public/SpanAllocator.h, строка 80 · function

```
int32 FSpanAllocator::GetMaxSize() const
```

Выбирает возвращаемое выражение по условию bGrowOnly. При истинном условии вычисляется PeakMaxSize, при ложном — CurrentMaxSize.

AST · строки 80–83

```
82 Возвращает bGrowOnly ? PeakMaxSize : CurrentMaxSize
```

<a id="sym-1387177"></a>

## FSpanAllocator::GetNumFreeSpans

Source/Runtime/Engine/Public/SpanAllocator.h, строка 85 · function

```
int32 FSpanAllocator::GetNumFreeSpans() const
```

AST · строки 85–88

```
87 Возвращает FreeSpans.Num() + PendingFreeSpans.Num()
```

<a id="sym-1387178"></a>

## FSpanAllocator::GetNumPendingFreeSpans

Source/Runtime/Engine/Public/SpanAllocator.h, строка 90 · function

```
int32 FSpanAllocator::GetNumPendingFreeSpans() const
```

Возвращает результат PendingFreeSpans.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает PendingFreeSpans.Num()
```

<a id="sym-1387179"></a>

## FSpanAllocator::GetAllocatedSize

Source/Runtime/Engine/Public/SpanAllocator.h, строка 95 · function

```
SIZE_T FSpanAllocator::GetAllocatedSize() const
```

AST · строки 95–98

```
97 Возвращает FreeSpans.GetAllocatedSize() + PendingFreeSpans.GetAllocatedSize()
```

<a id="sym-1387180"></a>

## FSpanAllocator::IsFree

Source/Runtime/Engine/Public/SpanAllocator.h, строка 105 · prototype

```
bool FSpanAllocator::IsFree(int32 Index) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353275)

Комментарий исходника

```
Loop over all free spans and check if Index is in any of them.
Note: Very costly, only intended for debugging use, and probably best if under a toggle even then.
```

<a id="sym-1387181"></a>

## FSpanAllocator::Consolidate

Source/Runtime/Engine/Public/SpanAllocator.h, строка 112 · prototype

```
void FSpanAllocator::Consolidate()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353276)

Комментарий исходника

```
Between these calls to Free just appends the allocation to the free list, rather than trying to merge with existing allocations.
At EndDeferMerges the free list is consolidated by sorting and merging all spans. This amortises the cost of the merge over many calls.
```

<a id="sym-1387182"></a>

## FSpanAllocator::FLinearAllocation::operator <

Source/Runtime/Engine/Public/SpanAllocator.h, строка 121 · function

```
bool FSpanAllocator::FLinearAllocation::operator <(const FLinearAllocation & Other) const
```

Результат определяет оператор < для левого операнда StartOffset и правого операнда Other.StartOffset.

AST · строки 121–124

```
123 Возвращает StartOffset < Other.StartOffset
```

<a id="sym-1387183"></a>

## FSpanAllocator::SearchFreeList

Source/Runtime/Engine/Public/SpanAllocator.h, строка 141 · prototype

```
int32 FSpanAllocator::SearchFreeList(int32 Num,int32 SearchStartIndex=0)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353277)

<a id="sym-1387184"></a>

## UE::SVT::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 52 · prototype

```
UE::SVT::ENUM_CLASS_FLAGS(EStreamingRequestFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1387185"></a>

## UE::SVT::IStreamingManager::Add_GameThread

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 59 · prototype

```
void UE::SVT::IStreamingManager::Add_GameThread(UStreamableSparseVolumeTexture * SparseVolumeTexture)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387186"></a>

## UE::SVT::IStreamingManager::Remove_GameThread

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 60 · prototype

```
void UE::SVT::IStreamingManager::Remove_GameThread(UStreamableSparseVolumeTexture * SparseVolumeTexture)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387187"></a>

## UE::SVT::IStreamingManager::Request_GameThread

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 67 · prototype

```
void UE::SVT::IStreamingManager::Request_GameThread(UStreamableSparseVolumeTexture * SparseVolumeTexture,uint32 StreamingInstanceKey,float FrameRate,float FrameIndex,float MipLevel,EStreamingRequestFlags Flags)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387188"></a>

## UE::SVT::IStreamingManager::Update_GameThread

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 71 · prototype

```
void UE::SVT::IStreamingManager::Update_GameThread()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387189"></a>

## UE::SVT::IStreamingManager::Request

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 75 · prototype

```
void UE::SVT::IStreamingManager::Request(UStreamableSparseVolumeTexture * SparseVolumeTexture,uint32 StreamingInstanceKey,float FrameRate,float FrameIndex,float MipLevel,EStreamingRequestFlags Flags)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387190"></a>

## UE::SVT::IStreamingManager::BeginAsyncUpdate

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 77 · prototype

```
void UE::SVT::IStreamingManager::BeginAsyncUpdate(FRDGBuilder & GraphBuilder,bool bUseAsyncThread=true)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387191"></a>

## UE::SVT::IStreamingManager::EndAsyncUpdate

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 79 · prototype

```
void UE::SVT::IStreamingManager::EndAsyncUpdate(FRDGBuilder & GraphBuilder)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387192"></a>

## UE::SVT::IStreamingManager::GetStreamingDebugInfo

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 81 · prototype

```
const FStreamingDebugInfo * UE::SVT::IStreamingManager::GetStreamingDebugInfo(FRDGBuilder & GraphBuilder) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387193"></a>

## UE::SVT::IStreamingManager::~IStreamingManager

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 84 · prototype

```
UE::SVT::IStreamingManager::~IStreamingManager()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387194"></a>

## UE::SVT::GetStreamingManager

Source/Runtime/Engine/Public/SparseVolumeTexture/ISparseVolumeTextureStreamingManager.h, строка 87 · prototype

```
IStreamingManager & UE::SVT::GetStreamingManager()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353433)

<a id="sym-1387195"></a>

## UE::SVT::ITextureDataProvider::GetCreateInfo

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 24 · prototype

```
FTextureDataCreateInfo UE::SVT::ITextureDataProvider::GetCreateInfo() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387196"></a>

## UE::SVT::ITextureDataProvider::IteratePhysicalSource

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 25 · prototype

```
void UE::SVT::ITextureDataProvider::IteratePhysicalSource(TFunctionRef<void (const FIntVector3 & Coord,int32 AttributesIdx,int32 ComponentIdx,float VoxelValue)> OnVisit) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387197"></a>

## UE::SVT::ITextureDataProvider::~ITextureDataProvider

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 26 · prototype

```
UE::SVT::ITextureDataProvider::~ITextureDataProvider()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387198"></a>

## UE::SVT::FTextureData::Create

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 54 · prototype

```
bool UE::SVT::FTextureData::Create(const ITextureDataProvider & DataProvider)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353374)

<a id="sym-1387199"></a>

## UE::SVT::FTextureData::CreateFromDense

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 55 · prototype

```
bool UE::SVT::FTextureData::CreateFromDense(const FTextureDataCreateInfo & CreateInfo,const TArrayView64<uint8> & VoxelDataA,const TArrayView64<uint8> & VoxelDataB)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353378)

<a id="sym-1387200"></a>

## UE::SVT::FTextureData::CreateDefault

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 56 · prototype

```
void UE::SVT::FTextureData::CreateDefault()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353383)

<a id="sym-1387201"></a>

## UE::SVT::FTextureData::Load

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 57 · prototype

```
FVector4f UE::SVT::FTextureData::Load(const FIntVector3 & VolumeCoord,int32 MipLevel,int32 AttributesIdx,const FTextureDataAddressingInfo & AddressingInfo) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353386)

<a id="sym-1387202"></a>

## UE::SVT::FTextureData::BuildDerivedData

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 58 · prototype

```
bool UE::SVT::FTextureData::BuildDerivedData(const FTextureDataAddressingInfo & AddressingInfo,int32 NumMipLevelsGlobal,bool bMoveMip0FromThis,struct FDerivedTextureData & OutDerivedData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353393)

<a id="sym-1387203"></a>

## UE::SVT::FTextureData::GenerateMipMaps

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 62 · prototype

```
bool UE::SVT::FTextureData::GenerateMipMaps(const FTextureDataAddressingInfo & AddressingInfo,int32 NumMipLevels=-1)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353389)

<a id="sym-1387204"></a>

## UE::SVT::FTextureData::GenerateBorderVoxels

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 63 · prototype

```
bool UE::SVT::FTextureData::GenerateBorderVoxels(const FTextureDataAddressingInfo & AddressingInfo,int32 MipLevel,const TArray<FIntVector3> & PageCoords)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353391)

<a id="sym-1387205"></a>

## UE::SVT::FTextureData::ReadPageTable

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 65 · prototype

```
uint32 UE::SVT::FTextureData::ReadPageTable(const FIntVector3 & PageTableCoord,int32 MipLevel) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353384)

<a id="sym-1387206"></a>

## UE::SVT::FTextureData::ReadTileDataVoxel

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 66 · prototype

```
FVector4f UE::SVT::FTextureData::ReadTileDataVoxel(int32 TileIndex,const FIntVector3 & TileDataCoord,int32 MipLevel,int32 AttributesIdx) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353385)

<a id="sym-1387207"></a>

## UE::SVT::FTextureData::WriteTileDataVoxel

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 67 · prototype

```
void UE::SVT::FTextureData::WriteTileDataVoxel(int32 TileIndex,const FIntVector3 & TileDataCoord,int32 MipLevel,int32 AttributesIdx,const FVector4f & Value,int32 DstComponent=-1)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353388)

<a id="sym-1387208"></a>

## UE::SVT::FDerivedTextureData::Reset

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 92 · prototype

```
void UE::SVT::FDerivedTextureData::Reset()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353394)

<a id="sym-1387209"></a>

## UE::SVT::FDerivedTextureData::Build

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 93 · prototype

```
void UE::SVT::FDerivedTextureData::Build(const FTextureData & MippedTextureData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353395)

<a id="sym-1387210"></a>

## operator <<

Source/Runtime/Engine/Public/SparseVolumeTexture/SparseVolumeTextureData.h, строка 99 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::SVT::FTextureData & TextureData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353373)

<a id="sym-1387211"></a>

## FSpeedTreeWind::SBranchWindLevel::SBranchWindLevel

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 158 · prototype

```
FSpeedTreeWind::SBranchWindLevel::SBranchWindLevel()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353624)

<a id="sym-1387212"></a>

## FSpeedTreeWind::SWindGroup::SWindGroup

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 170 · prototype

```
FSpeedTreeWind::SWindGroup::SWindGroup()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353625)

<a id="sym-1387213"></a>

## FSpeedTreeWind::SParams::SParams

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 187 · prototype

```
FSpeedTreeWind::SParams::SParams()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353626)

<a id="sym-1387214"></a>

## FSpeedTreeWind::FSpeedTreeWind

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 239 · prototype

```
FSpeedTreeWind::FSpeedTreeWind()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353627)

<a id="sym-1387215"></a>

## FSpeedTreeWind::SetParams

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 242 · prototype

```
void FSpeedTreeWind::SetParams(const FSpeedTreeWind::SParams & sParams)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353640)

Комментарий исходника

```
settings
```

<a id="sym-1387216"></a>

## FSpeedTreeWind::GetParams

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 243 · prototype

```
const FSpeedTreeWind::SParams & FSpeedTreeWind::GetParams(void) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353641)

<a id="sym-1387217"></a>

## FSpeedTreeWind::SetStrength

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 244 · prototype

```
void FSpeedTreeWind::SetStrength(float fStrength)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353629)

<a id="sym-1387218"></a>

## FSpeedTreeWind::SetDirection

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 245 · prototype

```
void FSpeedTreeWind::SetDirection(const FVector & vDir)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353632)

<a id="sym-1387219"></a>

## FSpeedTreeWind::SetGustMin

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 248 · prototype

```
void FSpeedTreeWind::SetGustMin(float InGustMin)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353633)

Комментарий исходника

```
instantly set gust min/max.   Trees will pop if visible.  Don't call during gameplay while trees are visible.
```

<a id="sym-1387220"></a>

## FSpeedTreeWind::SetGustMax

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 249 · prototype

```
void FSpeedTreeWind::SetGustMax(float InGustMax)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353634)

<a id="sym-1387221"></a>

## FSpeedTreeWind::SetInitDirection

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 251 · prototype

```
void FSpeedTreeWind::SetInitDirection(const FVector & vDir)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353635)

<a id="sym-1387222"></a>

## FSpeedTreeWind::EnableGusting

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 252 · prototype

```
void FSpeedTreeWind::EnableGusting(bool bEnabled)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353642)

<a id="sym-1387223"></a>

## FSpeedTreeWind::SetGustFrequency

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 253 · prototype

```
void FSpeedTreeWind::SetGustFrequency(float fGustFreq)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353643)

<a id="sym-1387224"></a>

## FSpeedTreeWind::Scale

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 254 · prototype

```
void FSpeedTreeWind::Scale(float fScalar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353631)

<a id="sym-1387225"></a>

## FSpeedTreeWind::SetTreeValues

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 257 · prototype

```
void FSpeedTreeWind::SetTreeValues(const FVector & vBranchAnchor,float fMaxBranchLength)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353644)

Комментарий исходника

```
tree-specific values
```

<a id="sym-1387226"></a>

## FSpeedTreeWind::GetBranchAnchor

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 258 · prototype

```
const float * FSpeedTreeWind::GetBranchAnchor(void) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353645)

<a id="sym-1387227"></a>

## FSpeedTreeWind::GetMaxBranchLength

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 259 · prototype

```
float FSpeedTreeWind::GetMaxBranchLength(void) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353646)

<a id="sym-1387228"></a>

## FSpeedTreeWind::SetOption

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 262 · prototype

```
void FSpeedTreeWind::SetOption(EOptions eOption,bool bState)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353649)

Комментарий исходника

```
shader options
```

<a id="sym-1387229"></a>

## FSpeedTreeWind::IsOptionEnabled

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 263 · prototype

```
bool FSpeedTreeWind::IsOptionEnabled(EOptions eOption) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353650)

<a id="sym-1387230"></a>

## FSpeedTreeWind::Advance

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 266 · prototype

```
void FSpeedTreeWind::Advance(bool bEnabled,double fTime)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353628)

Комментарий исходника

```
animation
```

<a id="sym-1387231"></a>

## FSpeedTreeWind::GetShaderTable

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 267 · prototype

```
const float * FSpeedTreeWind::GetShaderTable(void) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353651)

<a id="sym-1387232"></a>

## FSpeedTreeWind::SetNeedsReload

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 271 · function

```
void FSpeedTreeWind::SetNeedsReload(bool bReload=true)
```

Выполняет присваивание m_bNeedsReload из bReload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–271

```
271 Записывает в m_bNeedsReload значение bReload
```

<a id="sym-1387233"></a>

## FSpeedTreeWind::NeedsReload

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 272 · function

```
bool FSpeedTreeWind::NeedsReload(void)
```

AST · строки 272–272

```
272 Возвращает m_bNeedsReload
```

<a id="sym-1387234"></a>

## FSpeedTreeWind::Gust

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 276 · prototype

```
void FSpeedTreeWind::Gust(double fTime)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353636)

<a id="sym-1387235"></a>

## FSpeedTreeWind::RandomFloat

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 277 · prototype

```
float FSpeedTreeWind::RandomFloat(float fMin,float fMax) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353638)

<a id="sym-1387236"></a>

## FSpeedTreeWind::LinearSigmoid

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 278 · prototype

```
float FSpeedTreeWind::LinearSigmoid(float fInput,float fLinearness)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353639)

<a id="sym-1387237"></a>

## FSpeedTreeWind::Interpolate

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 279 · prototype

```
float FSpeedTreeWind::Interpolate(float fA,float fB,float fAmt)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353648)

<a id="sym-1387238"></a>

## FSpeedTreeWind::Normalize

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 280 · prototype

```
void FSpeedTreeWind::Normalize(float * pVector)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353647)

<a id="sym-1387239"></a>

## FSpeedTreeWind::ComputeWindAnchor

Source/Runtime/Engine/Public/SpeedTreeWind.h, строка 281 · prototype

```
void FSpeedTreeWind::ComputeWindAnchor(float * pPos)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353637)

<a id="sym-1387240"></a>

## FSplineMeshVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 31 · prototype

```
FSplineMeshVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FSplineMeshVertexFactory)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1387241"></a>

## FSplineMeshVertexFactory::FSplineMeshVertexFactory

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 33 · function

```
FSplineMeshVertexFactory::FSplineMeshVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 33–36

```
34 Инициализирует — : FLocalVertexFactory(InFeatureLevel, "FSplineMeshVertexFactory")
35 Пустое тело функции.
```

<a id="sym-1387242"></a>

## FSplineMeshVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 39 · prototype

```
bool FSplineMeshVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353695)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1387243"></a>

## FSplineMeshVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 42 · prototype

```
void FSplineMeshVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353696)

Комментарий исходника

```
Modify compile environment to enable spline deformation
```

<a id="sym-1387244"></a>

## FSplineMeshVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 45 · prototype

```
void FSplineMeshVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353697)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1387245"></a>

## FSplineMeshVertexFactory::Copy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 48 · function

```
void FSplineMeshVertexFactory::Copy(const FSplineMeshVertexFactory & Other)
```

AST · строки 48–58

```
50 Объявляет — FSplineMeshVertexFactory* VertexFactory = this;
51 Объявляет — const FDataType* DataCopy = &Other.Data;
52 Вызывает ENQUEUE_RENDER_COMMAND(FSplineMeshVertexFactoryCopyData)( [VertexFactory, DataCopy](FRHICommandListImmediate& RHICmdList) { VertexFactory->Data = *DataCopy; })
57 Вызывает BeginUpdateResourceRHI(this)
```

<a id="sym-1387246"></a>

## FSplineMeshVertexFactory::Copy::__anona51036e90102

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 54 · function

```
FSplineMeshVertexFactory::Copy::__anona51036e90102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [VertexFactory, DataCopy]
55 Записывает в VertexFactory->Data значение *DataCopy
```

<a id="sym-1387247"></a>

## FSplineMeshVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 67 · prototype

```
FSplineMeshVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FSplineMeshVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1387248"></a>

## FSplineMeshVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 69 · prototype

```
void FSplineMeshVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323224)

<a id="sym-1387249"></a>

## FSplineMeshSceneInstanceDataBuffers::Setup

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 86 · prototype

```
void FSplineMeshSceneInstanceDataBuffers::Setup(const FSplineMeshShaderParams & InSplineMeshShaderParams)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353715)

<a id="sym-1387250"></a>

## FSplineMeshSceneInstanceDataBuffers::Update

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 87 · prototype

```
bool FSplineMeshSceneInstanceDataBuffers::Update(const FSplineMeshShaderParams & InSplineMeshShaderParams)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353716)

<a id="sym-1387251"></a>

## FSplineMeshSceneProxyCommon::FSplineMeshSceneProxyCommon

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 100 · function

```
FSplineMeshSceneProxyCommon::FSplineMeshSceneProxyCommon()
```

AST · строки 100–104

```
102 Вызывает FMemory::Memzero(&SplineParams, sizeof(SplineParams))
103 Записывает в SplineParams.TextureCoord значение FUintVector2(INDEX_NONE, INDEX_NONE)
```

<a id="sym-1387252"></a>

## FSplineMeshSceneProxyCommon::~FSplineMeshSceneProxyCommon

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 105 · prototype

```
FSplineMeshSceneProxyCommon::~FSplineMeshSceneProxyCommon()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387253"></a>

## FSplineMeshSceneProxyCommon::GetSplineMeshParams

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 107 · function

```
const FSplineMeshShaderParams & FSplineMeshSceneProxyCommon::GetSplineMeshParams() const
```

Границы Ctags · строки 107–107

```
107 Возвращает SplineParams
```

<a id="sym-1387254"></a>

## FSplineMeshSceneProxyCommon::SetSplineTextureCoord_RenderThread

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 109 · prototype

```
void FSplineMeshSceneProxyCommon::SetSplineTextureCoord_RenderThread(uint32 SplineIndex,FUintVector2 TexCoord)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353700)

<a id="sym-1387255"></a>

## FSplineMeshSceneProxyCommon::UpdateSplineMeshParams_RenderThread

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 111 · prototype

```
void FSplineMeshSceneProxyCommon::UpdateSplineMeshParams_RenderThread(const FSplineMeshShaderParams & Params)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353701)

<a id="sym-1387256"></a>

## FSplineMeshSceneProxyCommon::RepackSplineMeshParamsInternal

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 114 · prototype

```
void FSplineMeshSceneProxyCommon::RepackSplineMeshParamsInternal()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353702)

<a id="sym-1387257"></a>

## FSplineMeshSceneProxyCommon::OnMeshCardsTransformChanged

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 116 · prototype

```
bool FSplineMeshSceneProxyCommon::OnMeshCardsTransformChanged(const FVector & LocalToWorldScale)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353698)

<a id="sym-1387258"></a>

## FSplineMeshSceneProxyCommon::GetMeshCardsToWorld

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 118 · prototype

```
FMatrix FSplineMeshSceneProxyCommon::GetMeshCardsToWorld(const FMatrix & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353699)

<a id="sym-1387259"></a>

## FSplineMeshSceneProxyCommon::GetProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 137 · prototype

```
FPrimitiveSceneProxy & FSplineMeshSceneProxyCommon::GetProxy()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387260"></a>

## FSplineMeshSceneProxy::GetProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 144 · function

```
FPrimitiveSceneProxy & FSplineMeshSceneProxy::GetProxy()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 144–144

```
144 Возвращает *this
```

<a id="sym-1387261"></a>

## FSplineMeshSceneProxy::FSplineMeshSceneProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 146 · prototype

```
FSplineMeshSceneProxy::FSplineMeshSceneProxy(USplineMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353703)

<a id="sym-1387262"></a>

## FSplineMeshSceneProxy::FSplineMeshSceneProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 148 · prototype

```
FSplineMeshSceneProxy::FSplineMeshSceneProxy(const FStaticMeshSceneProxyDesc & InMeshDesc,const FSplineMeshSceneProxyDesc & InSplineDesc)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353704)

<a id="sym-1387263"></a>

## FSplineMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 150 · prototype

```
SIZE_T FSplineMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353705)

Комментарий исходника

```
FPrimitiveSceneProxy interface
```

<a id="sym-1387264"></a>

## FSplineMeshSceneProxy::GetShadowMeshElement

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 151 · prototype

```
bool FSplineMeshSceneProxy::GetShadowMeshElement(int32 LODIndex,int32 BatchIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch,bool bDitheredLODTransition) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353708)

<a id="sym-1387265"></a>

## FSplineMeshSceneProxy::GetMeshElement

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 152 · prototype

```
bool FSplineMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353709)

<a id="sym-1387266"></a>

## FSplineMeshSceneProxy::GetWireframeMeshElement

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 153 · prototype

```
bool FSplineMeshSceneProxy::GetWireframeMeshElement(int32 LODIndex,int32 BatchIndex,const FMaterialRenderProxy * WireframeRenderProxy,uint8 InDepthPriorityGroup,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353710)

<a id="sym-1387267"></a>

## FSplineMeshSceneProxy::GetCollisionMeshElement

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 154 · prototype

```
bool FSplineMeshSceneProxy::GetCollisionMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,const FMaterialRenderProxy * RenderProxy,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353711)

<a id="sym-1387268"></a>

## FSplineMeshSceneProxy::GetRayTracingMeshElement

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 155 · prototype

```
bool FSplineMeshSceneProxy::GetRayTracingMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353712)

<a id="sym-1387269"></a>

## FSplineMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 157 · prototype

```
void FSplineMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353713)

<a id="sym-1387270"></a>

## FSplineMeshSceneProxy::OnTransformChanged

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 159 · prototype

```
void FSplineMeshSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353714)

<a id="sym-1387271"></a>

## FSplineMeshSceneProxy::FLODResources::FLODResources

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 167 · function

```
FSplineMeshSceneProxy::FLODResources::FLODResources(FSplineMeshVertexFactory * InVertexFactory)
```

AST · строки 167–170

```
167 Инициализирует — : VertexFactory(InVertexFactory)
169 Пустое тело функции.
```

<a id="sym-1387272"></a>

## FSplineMeshSceneProxy::SetupMeshBatchForSpline

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 173 · prototype

```
void FSplineMeshSceneProxy::SetupMeshBatchForSpline(int32 InLODIndex,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353706)

<a id="sym-1387273"></a>

## FSplineMeshSceneProxy::SetupRayTracingMeshBatchForSpline

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 174 · prototype

```
void FSplineMeshSceneProxy::SetupRayTracingMeshBatchForSpline(int32 InLODIndex,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353707)

<a id="sym-1387274"></a>

## FNaniteSplineMeshSceneProxy::GetProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 184 · function

```
FPrimitiveSceneProxy & FNaniteSplineMeshSceneProxy::GetProxy()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 184–184

```
184 Возвращает *this
```

<a id="sym-1387275"></a>

## FNaniteSplineMeshSceneProxy::FNaniteSplineMeshSceneProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 186 · prototype

```
FNaniteSplineMeshSceneProxy::FNaniteSplineMeshSceneProxy(const Nanite::FMaterialAudit & MaterialAudit,USplineMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353717)

<a id="sym-1387276"></a>

## FNaniteSplineMeshSceneProxy::FNaniteSplineMeshSceneProxy

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 187 · prototype

```
FNaniteSplineMeshSceneProxy::FNaniteSplineMeshSceneProxy(const Nanite::FMaterialAudit & MaterialAudit,const FStaticMeshSceneProxyDesc & InMeshDesc,const FSplineMeshSceneProxyDesc & InSplineDesc)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353718)

<a id="sym-1387277"></a>

## FNaniteSplineMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 190 · prototype

```
SIZE_T FNaniteSplineMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353719)

Комментарий исходника

```
FPrimitiveSceneProxy interface
```

<a id="sym-1387278"></a>

## FNaniteSplineMeshSceneProxy::OnTransformChanged

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 191 · prototype

```
void FNaniteSplineMeshSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353720)

<a id="sym-1387279"></a>

## FNaniteSplineMeshSceneProxy::GetMeshCardsToWorld

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 192 · prototype

```
FMatrix FNaniteSplineMeshSceneProxy::GetMeshCardsToWorld(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353722)

<a id="sym-1387280"></a>

## FNaniteSplineMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 194 · prototype

```
void FNaniteSplineMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353723)

<a id="sym-1387281"></a>

## FNaniteSplineMeshSceneProxy::SetupFallbackRayTracingMaterials

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 195 · prototype

```
void FNaniteSplineMeshSceneProxy::SetupFallbackRayTracingMaterials(int32 LODIndex,TArray<FMeshBatch> & OutMaterials) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353724)

<a id="sym-1387282"></a>

## UpdateSplineMeshParams_RenderThread

Source/Runtime/Engine/Public/SplineMeshSceneProxy.h, строка 200 · prototype

```
void UpdateSplineMeshParams_RenderThread(FPrimitiveSceneProxy * SceneProxy,const FSplineMeshShaderParams & Params)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353725)

Комментарий исходника

```
Helper to update the parameters of the specified spline mesh scene proxy
```

<a id="sym-1387283"></a>

## FSplineMeshSceneProxyDesc::FSplineMeshSceneProxyDesc

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 12 · prototype

```
FSplineMeshSceneProxyDesc::FSplineMeshSceneProxyDesc()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387284"></a>

## FSplineMeshSceneProxyDesc::FSplineMeshSceneProxyDesc

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 13 · prototype

```
FSplineMeshSceneProxyDesc::FSplineMeshSceneProxyDesc(const USplineMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353734)

<a id="sym-1387285"></a>

## FSplineMeshSceneProxyDesc::InitializeFrom

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 15 · prototype

```
void FSplineMeshSceneProxyDesc::InitializeFrom(const USplineMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353735)

<a id="sym-1387286"></a>

## FSplineMeshSceneProxyDesc::InitializeFrom

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 17 · prototype

```
void FSplineMeshSceneProxyDesc::InitializeFrom(const FSplineMeshShaderParams & ShaderParams,const UStaticMesh * StaticMesh,const FStaticMeshRenderData * RenderData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353736)

<a id="sym-1387287"></a>

## FSplineMeshSceneProxyDesc::GetSplineParams

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 28 · function

```
FSplineMeshParams FSplineMeshSceneProxyDesc::GetSplineParams() const
```

AST · строки 28–28

```
28 Возвращает SplineParams
```

<a id="sym-1387288"></a>

## FSplineMeshSceneProxyDesc::CalculateShaderParams

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 30 · prototype

```
FSplineMeshShaderParams FSplineMeshSceneProxyDesc::CalculateShaderParams() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353737)

<a id="sym-1387289"></a>

## FSplineMeshSceneProxyDesc::ComputeRatioAlongSpline

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 31 · prototype

```
float FSplineMeshSceneProxyDesc::ComputeRatioAlongSpline(float DistanceAlong) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353752)

<a id="sym-1387290"></a>

## FSplineMeshSceneProxyDesc::ComputeVisualMeshSplineTRange

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 32 · prototype

```
void FSplineMeshSceneProxyDesc::ComputeVisualMeshSplineTRange(float & MinT,float & MaxT) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353753)

<a id="sym-1387291"></a>

## FSplineMeshSceneProxyDesc::ComputeDistortedBounds

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 33 · prototype

```
FBox FSplineMeshSceneProxyDesc::ComputeDistortedBounds(const FTransform & InLocalToWorld,const FBoxSphereBounds & InMeshBounds,const FBoxSphereBounds * InBoundsToDistort=nullptr) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353749)

<a id="sym-1387292"></a>

## FSplineMeshSceneProxyDesc::CalcSliceTransform

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 34 · prototype

```
FTransform FSplineMeshSceneProxyDesc::CalcSliceTransform(const float DistanceAlong) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353750)

<a id="sym-1387293"></a>

## FSplineMeshSceneProxyDesc::CalcSliceTransformAtSplineOffset

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 35 · prototype

```
FTransform FSplineMeshSceneProxyDesc::CalcSliceTransformAtSplineOffset(const float Alpha,const float MinT,const float MaxT) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353751)

<a id="sym-1387294"></a>

## FSplineMeshSceneProxyDesc::ComputeDistortedBoundsForLumenCardCapture

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 40 · prototype

```
bool FSplineMeshSceneProxyDesc::ComputeDistortedBoundsForLumenCardCapture(const FVector & LocalToWorldScale,FBox & OutMeshCardsBounds,FTransform & OutMeshCardsToLocal) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353748)

Комментарий исходника

```
Lumen mesh cards bounds are built in mesh space so we need to compute a new one after the mesh is distorted.
The bounds is an AABB. To get a tighter bounds, we build a new coordinate frame instead of using the component space frame.
@return Whether the resulting box and transform already have local to world scale applied
```

<a id="sym-1387295"></a>

## FSplineMeshSceneProxyDesc::InitVertexFactory

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 42 · prototype

```
void FSplineMeshSceneProxyDesc::InitVertexFactory(UStaticMesh * Mesh,const ERHIFeatureLevel::Type FeatureLevel,int32 InLODIndex,FColorVertexBuffer * InOverrideColorVertexBuffer)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353742)

<a id="sym-1387296"></a>

## FSplineMeshSceneProxyDesc::InitRayTracingProxyVertexFactory

Source/Runtime/Engine/Public/SplineMeshSceneProxyDesc.h, строка 43 · prototype

```
void FSplineMeshSceneProxyDesc::InitRayTracingProxyVertexFactory(UStaticMesh * Mesh,const ERHIFeatureLevel::Type FeatureLevel,int32 InLODIndex,FColorVertexBuffer * InOverrideColorVertexBuffer)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353743)

<a id="sym-1387297"></a>

## FSpotLightSceneProxy::FSpotLightSceneProxy

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 20 · prototype

```
FSpotLightSceneProxy::FSpotLightSceneProxy(const USpotLightComponent * Component)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353762)

Комментарий исходника

```
Initialization constructors.
```

<a id="sym-1387298"></a>

## FSpotLightSceneProxy::FSpotLightSceneProxy

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 21 · prototype

```
FSpotLightSceneProxy::FSpotLightSceneProxy(const FSpotLightSceneProxyDesc & LightDesc)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353763)

<a id="sym-1387299"></a>

## FSpotLightSceneProxy::AffectsBounds

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 24 · prototype

```
bool FSpotLightSceneProxy::AffectsBounds(const FBoxSphereBounds & Bounds) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353765)

Комментарий исходника

```
~Begin FLightSceneProxy Interface
```

<a id="sym-1387300"></a>

## FSpotLightSceneProxy::GetWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 25 · prototype

```
bool FSpotLightSceneProxy::GetWholeSceneProjectedShadowInitializer(const FSceneViewFamily & ViewFamily,TArray<FWholeSceneProjectedShadowInitializer,TInlineAllocator<6>> & OutInitializers) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353766)

<a id="sym-1387301"></a>

## FSpotLightSceneProxy::GetOuterConeAngle

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 26 · prototype

```
float FSpotLightSceneProxy::GetOuterConeAngle() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353767)

<a id="sym-1387302"></a>

## FSpotLightSceneProxy::GetBoundingSphere

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 27 · prototype

```
FSphere FSpotLightSceneProxy::GetBoundingSphere() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353768)

<a id="sym-1387303"></a>

## FSpotLightSceneProxy::GetEffectiveScreenRadius

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 28 · prototype

```
float FSpotLightSceneProxy::GetEffectiveScreenRadius(const FViewMatrices & ShadowViewMatrices,const FIntPoint & CameraViewRectSize) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353769)

<a id="sym-1387304"></a>

## FSpotLightSceneProxy::GetLightShaderParameters

Source/Runtime/Engine/Public/SpotLightSceneProxy.h, строка 29 · prototype

```
void FSpotLightSceneProxy::GetLightShaderParameters(FLightRenderParameters & LightParameters,uint32 Flags=0) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353764)

<a id="sym-1387305"></a>

## FSpotLightSceneProxyDesc::FSpotLightSceneProxyDesc

Source/Runtime/Engine/Public/SpotLightSceneProxyDesc.h, строка 11 · prototype

```
FSpotLightSceneProxyDesc::FSpotLightSceneProxyDesc()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387306"></a>

## FSpotLightSceneProxyDesc::~FSpotLightSceneProxyDesc

Source/Runtime/Engine/Public/SpotLightSceneProxyDesc.h, строка 12 · prototype

```
FSpotLightSceneProxyDesc::~FSpotLightSceneProxyDesc()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387307"></a>

## FSpotLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Public/SpotLightSceneProxyDesc.h, строка 13 · prototype

```
void FSpotLightSceneProxyDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353770)

<a id="sym-1387308"></a>

## StateStreamEquals

Source/Runtime/Engine/Public/StateStream/ExponentialHeightFogStateStream.h, строка 14 · prototype

```
bool StateStreamEquals(const FExponentialHeightFogData & A,const FExponentialHeightFogData & B)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387312)

<a id="sym-1387309"></a>

## StateStreamInterpolate

Source/Runtime/Engine/Public/StateStream/ExponentialHeightFogStateStream.h, строка 15 · prototype

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,FExponentialHeightFogData & Out,const FExponentialHeightFogData & From,const FExponentialHeightFogData & To)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387313)

<a id="sym-1387310"></a>

## FExponentialHeightFogDynamicState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/ExponentialHeightFogStateStream.h, строка 31 · prototype

```
FExponentialHeightFogDynamicState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387311"></a>

## IExponentialHeightFogStateStream::DECLARE_STATESTREAM

Source/Runtime/Engine/Public/StateStream/ExponentialHeightFogStateStream.h, строка 125 · prototype

```
IExponentialHeightFogStateStream::DECLARE_STATESTREAM(ExponentialHeightFog)
```

[Одноимённые определения макроса](macros.md#macro-366)

<a id="sym-1387312"></a>

## StateStreamEquals

Source/Runtime/Engine/Public/StateStream/ExponentialHeightFogStateStream.h, строка 131 · function

```
bool StateStreamEquals(const FExponentialHeightFogData & A,const FExponentialHeightFogData & B)
```

AST · строки 131–134

```
133 Возвращает A.FogDensity == B.FogDensity && A.FogHeightFalloff == B.FogHeightFalloff && A.FogHeightOffset == B.FogHeightOffset
```

<a id="sym-1387313"></a>

## StateStreamInterpolate

Source/Runtime/Engine/Public/StateStream/ExponentialHeightFogStateStream.h, строка 136 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,FExponentialHeightFogData & Out,const FExponentialHeightFogData & From,const FExponentialHeightFogData & To)
```

AST · строки 136–141

```
138 Вызывает StateStreamInterpolate(Context, Out.FogDensity, From.FogDensity, To.FogDensity)
139 Вызывает StateStreamInterpolate(Context, Out.FogHeightFalloff, From.FogHeightFalloff, To.FogHeightFalloff)
140 Вызывает StateStreamInterpolate(Context, Out.FogHeightOffset, From.FogHeightOffset, To.FogHeightOffset)
```

<a id="sym-1387314"></a>

## FParticleSystemDynamicState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/ParticleSystemStateStream.h, строка 28 · prototype

```
FParticleSystemDynamicState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387315"></a>

## IParticleSystemStateStream::DECLARE_STATESTREAM

Source/Runtime/Engine/Public/StateStream/ParticleSystemStateStream.h, строка 52 · prototype

```
IParticleSystemStateStream::DECLARE_STATESTREAM(ParticleSystem)
```

[Одноимённые определения макроса](macros.md#macro-366)

<a id="sym-1387316"></a>

## IParticleSystemStateStream::SetOtherBackend

Source/Runtime/Engine/Public/StateStream/ParticleSystemStateStream.h, строка 55 · function

```
void IParticleSystemStateStream::SetOtherBackend(IParticleSystemStateStream * Other)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1387317"></a>

## FSkinnedMeshStaticState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/SkinnedMeshStateStream.h, строка 20 · prototype

```
FSkinnedMeshStaticState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387318"></a>

## FSkinnedMeshDynamicState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/SkinnedMeshStateStream.h, строка 33 · prototype

```
FSkinnedMeshDynamicState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387319"></a>

## ISkinnedMeshStateStream::DECLARE_STATESTREAM

Source/Runtime/Engine/Public/StateStream/SkinnedMeshStateStream.h, строка 60 · prototype

```
ISkinnedMeshStateStream::DECLARE_STATESTREAM(SkinnedMesh)
```

[Одноимённые определения макроса](macros.md#macro-366)

<a id="sym-1387320"></a>

## FOverrideAtmosphericLight::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/SkyAtmosphereStateStream.h, строка 30 · prototype

```
FOverrideAtmosphericLight::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387321"></a>

## FOverrideAtmosphericLight::FOverrideAtmosphericLight

Source/Runtime/Engine/Public/StateStream/SkyAtmosphereStateStream.h, строка 38 · function

```
FOverrideAtmosphericLight::FOverrideAtmosphericLight()
```

AST · строки 38–38

```
38 Вызывает memset(this, 0, sizeof(FOverrideAtmosphericLight))
```

<a id="sym-1387322"></a>

## FOverrideAtmosphericLight::operator ==

Source/Runtime/Engine/Public/StateStream/SkyAtmosphereStateStream.h, строка 39 · function

```
bool FOverrideAtmosphericLight::operator ==(const FOverrideAtmosphericLight & O) const
```

AST · строки 39–39

```
39 Возвращает memcmp(this, &O, sizeof(FOverrideAtmosphericLight)) == 0
```

<a id="sym-1387323"></a>

## FSkyAtmosphereDynamicState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/SkyAtmosphereStateStream.h, строка 45 · prototype

```
FSkyAtmosphereDynamicState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387324"></a>

## ISkyAtmosphereStateStream::DECLARE_STATESTREAM

Source/Runtime/Engine/Public/StateStream/SkyAtmosphereStateStream.h, строка 134 · prototype

```
ISkyAtmosphereStateStream::DECLARE_STATESTREAM(SkyAtmosphere)
```

[Одноимённые определения макроса](macros.md#macro-366)

<a id="sym-1387325"></a>

## FStaticMeshDynamicState::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StateStream/StaticMeshStateStream.h, строка 29 · prototype

```
FStaticMeshDynamicState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387326"></a>

## IStaticMeshStateStream::DECLARE_STATESTREAM

Source/Runtime/Engine/Public/StateStream/StaticMeshStateStream.h, строка 65 · prototype

```
IStaticMeshStateStream::DECLARE_STATESTREAM(StaticMesh)
```

[Одноимённые определения макроса](macros.md#macro-366)

<a id="sym-1387327"></a>

## operator +

Source/Runtime/Engine/Public/StaticLighting.h, строка 32 · function

```
FStaticLightingVertex operator +(const FStaticLightingVertex & A,const FStaticLightingVertex & B)
```

AST · строки 32–44

```
34 Объявляет — FStaticLightingVertex Result;
35 Записывает в Result.WorldPosition значение A.WorldPosition + B.WorldPosition
36 Записывает в Result.WorldTangentX значение A.WorldTangentX + B.WorldTangentX
37 Записывает в Result.WorldTangentY значение A.WorldTangentY + B.WorldTangentY
38 Записывает в Result.WorldTangentZ значение A.WorldTangentZ + B.WorldTangentZ
39 Цикл — for(int32 CoordinateIndex = 0;CoordinateIndex < MAX_STATIC_TEXCOORDS;CoordinateIndex++)
41   Записывает в Result.TextureCoordinates[CoordinateIndex] значение A.TextureCoordinates[CoordinateIndex] + B.TextureCoordinates[CoordinateIndex]
43 Возвращает Result
```

<a id="sym-1387328"></a>

## operator -

Source/Runtime/Engine/Public/StaticLighting.h, строка 46 · function

```
FStaticLightingVertex operator -(const FStaticLightingVertex & A,const FStaticLightingVertex & B)
```

AST · строки 46–58

```
48 Объявляет — FStaticLightingVertex Result;
49 Записывает в Result.WorldPosition значение A.WorldPosition - B.WorldPosition
50 Записывает в Result.WorldTangentX значение A.WorldTangentX - B.WorldTangentX
51 Записывает в Result.WorldTangentY значение A.WorldTangentY - B.WorldTangentY
52 Записывает в Result.WorldTangentZ значение A.WorldTangentZ - B.WorldTangentZ
53 Цикл — for(int32 CoordinateIndex = 0;CoordinateIndex < MAX_STATIC_TEXCOORDS;CoordinateIndex++)
55   Записывает в Result.TextureCoordinates[CoordinateIndex] значение A.TextureCoordinates[CoordinateIndex] - B.TextureCoordinates[CoordinateIndex]
57 Возвращает Result
```

<a id="sym-1387329"></a>

## operator *

Source/Runtime/Engine/Public/StaticLighting.h, строка 60 · function

```
FStaticLightingVertex operator *(const FStaticLightingVertex & A,float B)
```

AST · строки 60–72

```
62 Объявляет — FStaticLightingVertex Result;
63 Записывает в Result.WorldPosition значение A.WorldPosition * B
64 Записывает в Result.WorldTangentX значение A.WorldTangentX * B
65 Записывает в Result.WorldTangentY значение A.WorldTangentY * B
66 Записывает в Result.WorldTangentZ значение A.WorldTangentZ * B
67 Цикл — for(int32 CoordinateIndex = 0;CoordinateIndex < MAX_STATIC_TEXCOORDS;CoordinateIndex++)
69   Записывает в Result.TextureCoordinates[CoordinateIndex] значение A.TextureCoordinates[CoordinateIndex] * B
71 Возвращает Result
```

<a id="sym-1387330"></a>

## operator /

Source/Runtime/Engine/Public/StaticLighting.h, строка 74 · function

```
FStaticLightingVertex operator /(const FStaticLightingVertex & A,float B)
```

AST · строки 74–88

```
76 Объявляет — const float InvB = 1.0f / B;
78 Объявляет — FStaticLightingVertex Result;
79 Записывает в Result.WorldPosition значение A.WorldPosition * InvB
80 Записывает в Result.WorldTangentX значение A.WorldTangentX * InvB
81 Записывает в Result.WorldTangentY значение A.WorldTangentY * InvB
82 Записывает в Result.WorldTangentZ значение A.WorldTangentZ * InvB
83 Цикл — for(int32 CoordinateIndex = 0;CoordinateIndex < MAX_STATIC_TEXCOORDS;CoordinateIndex++)
85   Записывает в Result.TextureCoordinates[CoordinateIndex] значение A.TextureCoordinates[CoordinateIndex] * InvB
87 Возвращает Result
```

<a id="sym-1387331"></a>

## FLightRayIntersection::FLightRayIntersection

Source/Runtime/Engine/Public/StaticLighting.h, строка 103 · function

```
FLightRayIntersection::FLightRayIntersection(bool bInIntersects,const FStaticLightingVertex & InIntersectionVertex)
```

AST · строки 103–106

```
103 Инициализирует — : bIntersects(bInIntersects), IntersectionVertex(InIntersectionVertex)
106 Пустое тело функции.
```

<a id="sym-1387332"></a>

## FLightRayIntersection::None

Source/Runtime/Engine/Public/StaticLighting.h, строка 109 · function

```
FLightRayIntersection FLightRayIntersection::None()
```

AST · строки 109–109

```
109 Возвращает FLightRayIntersection(false,FStaticLightingVertex())
```

<a id="sym-1387333"></a>

## FStaticLightingMesh::FStaticLightingMesh

Source/Runtime/Engine/Public/StaticLighting.h, строка 170 · prototype

```
FStaticLightingMesh::FStaticLightingMesh(int32 InNumTriangles,int32 InNumShadingTriangles,int32 InNumVertices,int32 InNumShadingVertices,int32 InTextureCoordinateIndex,bool bInCastShadow,bool bInTwoSidedMaterial,const TArray<ULightComponent * > & InRelevantLights,const UPrimitiveComponent * const InComponent,const FBox & InBoundingBox,const FGuid & InSourceMeshGuid,const FGuid & InComponentGuid)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332218)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387334"></a>

## FStaticLightingMesh::FStaticLightingMesh

Source/Runtime/Engine/Public/StaticLighting.h, строка 185 · prototype

```
FStaticLightingMesh::FStaticLightingMesh()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332219)

<a id="sym-1387335"></a>

## FStaticLightingMesh::Serialize

Source/Runtime/Engine/Public/StaticLighting.h, строка 187 · prototype

```
void FStaticLightingMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332220)

<a id="sym-1387336"></a>

## FStaticLightingMesh::~FStaticLightingMesh

Source/Runtime/Engine/Public/StaticLighting.h, строка 190 · prototype

```
FStaticLightingMesh::~FStaticLightingMesh()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387337"></a>

## FStaticLightingMesh::GetTriangle

Source/Runtime/Engine/Public/StaticLighting.h, строка 199 · prototype

```
void FStaticLightingMesh::GetTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387338"></a>

## FStaticLightingMesh::GetShadingTriangle

Source/Runtime/Engine/Public/StaticLighting.h, строка 209 · function

```
void FStaticLightingMesh::GetShadingTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

AST · строки 209–214

```
211 Вызывает checkSlow(NumTriangles == NumShadingTriangles)
213 Вызывает GetTriangle(TriangleIndex, OutV0, OutV1, OutV2)
```

<a id="sym-1387339"></a>

## FStaticLightingMesh::GetTriangleIndices

Source/Runtime/Engine/Public/StaticLighting.h, строка 223 · prototype

```
void FStaticLightingMesh::GetTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387340"></a>

## FStaticLightingMesh::GetShadingTriangleIndices

Source/Runtime/Engine/Public/StaticLighting.h, строка 232 · function

```
void FStaticLightingMesh::GetShadingTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

AST · строки 232–237

```
234 Вызывает checkSlow(NumTriangles == NumShadingTriangles)
236 Вызывает GetTriangleIndices(TriangleIndex, OutI0, OutI1, OutI2)
```

<a id="sym-1387341"></a>

## FStaticLightingMesh::ShouldCastShadow

Source/Runtime/Engine/Public/StaticLighting.h, строка 246 · prototype

```
bool FStaticLightingMesh::ShouldCastShadow(ULightComponent * Light,const FStaticLightingMapping * Receiver) const
```

[Разбор связанной реализации](symbols-1388.md#sym-1387362)

Комментарий исходника

```
Determines whether the mesh should cast a shadow from a specific light on a specific mapping.
This doesn't determine if the mesh actually shadows the receiver, just whether it should be allowed to.
@param Light - The light source.
@param Receiver - The mapping which is receiving the light.
@return true if the mesh should shadow the receiver from the light.
```

<a id="sym-1387342"></a>

## FStaticLightingMesh::IsTriangleCastingShadow

Source/Runtime/Engine/Public/StaticLighting.h, строка 249 · function

```
bool FStaticLightingMesh::IsTriangleCastingShadow(uint32 TriangleIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–252

```
251 Возвращает true
```

<a id="sym-1387343"></a>

## FStaticLightingMesh::IsControllingShadowPerElement

Source/Runtime/Engine/Public/StaticLighting.h, строка 255 · function

```
bool FStaticLightingMesh::IsControllingShadowPerElement() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–258

```
257 Возвращает false
```

<a id="sym-1387344"></a>

## FStaticLightingMesh::IsUniformShadowCaster

Source/Runtime/Engine/Public/StaticLighting.h, строка 264 · function

```
bool FStaticLightingMesh::IsUniformShadowCaster() const
```

AST · строки 264–267

```
266 Возвращает bCastShadow
```

<a id="sym-1387345"></a>

## FStaticLightingMesh::IntersectLightRay

Source/Runtime/Engine/Public/StaticLighting.h, строка 276 · prototype

```
FLightRayIntersection FStaticLightingMesh::IntersectLightRay(const FVector & Start,const FVector & End,bool bFindNearestIntersection) const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387346"></a>

## FStaticLightingMesh::ExportMeshInstance

Source/Runtime/Engine/Public/StaticLighting.h, строка 283 · function

```
void FStaticLightingMesh::ExportMeshInstance(class FLightmassExporter * Exporter) const
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1387347"></a>

## FStaticLightingMesh::GetLightingGuid

Source/Runtime/Engine/Public/StaticLighting.h, строка 290 · function

```
const FGuid & FStaticLightingMesh::GetLightingGuid() const
```

Границы Ctags · строки 290–293

```
292 Возвращает Guid
```

<a id="sym-1387348"></a>

## FStaticLightingMesh::IsInstancedMesh

Source/Runtime/Engine/Public/StaticLighting.h, строка 298 · prototype

```
bool FStaticLightingMesh::IsInstancedMesh() const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387349"></a>

## FStaticLightingMapping::FStaticLightingMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 319 · function

```
FStaticLightingMapping::FStaticLightingMapping(FStaticLightingMesh * InMesh,UObject * InOwner)
```

AST · строки 319–324

```
319 Инициализирует — : Mesh(InMesh), Owner(InOwner), bProcessMapping(false), bIsDeferred(false)
324 Пустое тело функции.
```

<a id="sym-1387350"></a>

## FStaticLightingMapping::~FStaticLightingMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 327 · prototype

```
FStaticLightingMapping::~FStaticLightingMapping()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387351"></a>

## FStaticLightingMapping::GetTextureMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 330 · function

```
FStaticLightingTextureMapping * FStaticLightingMapping::GetTextureMapping()
```

AST · строки 330–333

```
332 Возвращает NULL
```

<a id="sym-1387352"></a>

## FStaticLightingMapping::IsTextureMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 336 · function

```
bool FStaticLightingMapping::IsTextureMapping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 336–339

```
338 Возвращает false
```

<a id="sym-1387353"></a>

## FStaticLightingMapping::DebugThisMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 342 · prototype

```
bool FStaticLightingMapping::DebugThisMapping() const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387354"></a>

## FStaticLightingMapping::ExportMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 348 · function

```
void FStaticLightingMapping::ExportMapping(class FLightmassExporter * Exporter)
```

Границы Ctags · строки 348–348

```
348 Пустое тело функции.
```

<a id="sym-1387355"></a>

## FStaticLightingMapping::GetLightingGuid

Source/Runtime/Engine/Public/StaticLighting.h, строка 355 · function

```
const FGuid & FStaticLightingMapping::GetLightingGuid() const
```

Границы Ctags · строки 355–358

```
357 Возвращает Mesh->Guid
```

<a id="sym-1387356"></a>

## FStaticLightingMapping::GetDescription

Source/Runtime/Engine/Public/StaticLighting.h, строка 360 · function

```
FString FStaticLightingMapping::GetDescription() const
```

Возвращает результат FString с аргументами "Mapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает FString("Mapping")
```

<a id="sym-1387357"></a>

## FStaticLightingMapping::GetTexelCount

Source/Runtime/Engine/Public/StaticLighting.h, строка 365 · function

```
int32 FStaticLightingMapping::GetTexelCount() const
```

AST · строки 365–368

```
367 Возвращает 0
```

<a id="sym-1387358"></a>

## FStaticLightingMapping::IsDeferred

Source/Runtime/Engine/Public/StaticLighting.h, строка 370 · function

```
bool FStaticLightingMapping::IsDeferred() const
```

AST · строки 370–373

```
372 Возвращает !!bIsDeferred
```

<a id="sym-1387359"></a>

## FStaticLightingMapping::FStaticLightingMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 375 · function

```
FStaticLightingMapping::FStaticLightingMapping(const FArchive &)
```

AST · строки 375–375

```
375 Инициализирует — : Mesh(nullptr), Owner(nullptr), bProcessMapping(false), bIsDeferred(false)
375 Пустое тело функции.
```

<a id="sym-1387360"></a>

## FStaticLightingMapping::Serialize

Source/Runtime/Engine/Public/StaticLighting.h, строка 379 · prototype

```
void FStaticLightingMapping::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332223)

<a id="sym-1387361"></a>

## FStaticLightingMapping::GetMappedObject

Source/Runtime/Engine/Public/StaticLighting.h, строка 384 · function

```
UObject * FStaticLightingMapping::GetMappedObject() const
```

AST · строки 384–387

```
386 Возвращает Owner
```

<a id="sym-1387362"></a>

## FStaticLightingMesh::ShouldCastShadow

Source/Runtime/Engine/Public/StaticLighting.h, строка 398 · function

```
bool FStaticLightingMesh::ShouldCastShadow(ULightComponent * Light,const FStaticLightingMapping * Receiver) const
```

AST · строки 398–402

```
401 Возвращает bCastShadow
```

<a id="sym-1387363"></a>

## FStaticLightingTextureMapping::FStaticLightingTextureMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 422 · prototype

```
FStaticLightingTextureMapping::FStaticLightingTextureMapping(FStaticLightingMesh * InMesh,UObject * InOwner,int32 InSizeX,int32 InSizeY,int32 InLightmapTextureCoordinateIndex,bool bInBilinearFilter=true)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332221)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387364"></a>

## FStaticLightingTextureMapping::Apply

Source/Runtime/Engine/Public/StaticLighting.h, строка 429 · prototype

```
void FStaticLightingTextureMapping::Apply(struct FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,class FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387365"></a>

## FStaticLightingTextureMapping::GetTextureMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 432 · function

```
FStaticLightingTextureMapping * FStaticLightingTextureMapping::GetTextureMapping()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 432–435

```
434 Возвращает this
```

<a id="sym-1387366"></a>

## FStaticLightingTextureMapping::IsTextureMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 438 · function

```
bool FStaticLightingTextureMapping::IsTextureMapping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 438–441

```
440 Возвращает true
```

<a id="sym-1387367"></a>

## FStaticLightingTextureMapping::IsValidMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 444 · function

```
bool FStaticLightingTextureMapping::IsValidMapping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 444–444

```
444 Возвращает true
```

<a id="sym-1387368"></a>

## FStaticLightingTextureMapping::DebugThisMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 447 · prototype

```
bool FStaticLightingTextureMapping::DebugThisMapping() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1387369"></a>

## FStaticLightingTextureMapping::Serialize

Source/Runtime/Engine/Public/StaticLighting.h, строка 448 · prototype

```
void FStaticLightingTextureMapping::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332224)

<a id="sym-1387370"></a>

## FStaticLightingTextureMapping::GetDescription

Source/Runtime/Engine/Public/StaticLighting.h, строка 451 · function

```
FString FStaticLightingTextureMapping::GetDescription() const
```

Возвращает результат FString с аргументами "TextureMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает FString("TextureMapping")
```

<a id="sym-1387371"></a>

## FStaticLightingTextureMapping::GetTexelCount

Source/Runtime/Engine/Public/StaticLighting.h, строка 456 · function

```
int32 FStaticLightingTextureMapping::GetTexelCount() const
```

AST · строки 456–459

```
458 Возвращает (SizeX * SizeY)
```

<a id="sym-1387372"></a>

## FStaticLightingTextureMapping::FStaticLightingTextureMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 462 · function

```
FStaticLightingTextureMapping::FStaticLightingTextureMapping(const FArchive & Ar)
```

AST · строки 462–462

```
462 Инициализирует — : FStaticLightingMapping(Ar)
462 Пустое тело функции.
```

<a id="sym-1387373"></a>

## FStaticLightingGlobalVolumeMapping::FStaticLightingGlobalVolumeMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 474 · prototype

```
FStaticLightingGlobalVolumeMapping::FStaticLightingGlobalVolumeMapping(FStaticLightingMesh * InMesh,UObject * InOwner,int32 InSizeX,int32 InSizeY,int32 InLightmapTextureCoordinateIndex)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332222)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387374"></a>

## FStaticLightingGlobalVolumeMapping::Apply

Source/Runtime/Engine/Public/StaticLighting.h, строка 476 · function

```
void FStaticLightingGlobalVolumeMapping::Apply(struct FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,class FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 476–480

```
479 Вызывает check(false)
```

<a id="sym-1387375"></a>

## FStaticLightingGlobalVolumeMapping::DebugThisMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 483 · function

```
bool FStaticLightingGlobalVolumeMapping::DebugThisMapping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 483–486

```
485 Возвращает false
```

<a id="sym-1387376"></a>

## FStaticLightingGlobalVolumeMapping::ExportMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 492 · prototype

```
void FStaticLightingGlobalVolumeMapping::ExportMapping(class FLightmassExporter * Exporter)
```

Комментарий исходника

```
Export static lighting mapping instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1387377"></a>

## FStaticLightingGlobalVolumeMapping::IsValidMapping

Source/Runtime/Engine/Public/StaticLighting.h, строка 496 · function

```
bool FStaticLightingGlobalVolumeMapping::IsValidMapping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 496–496

```
496 Возвращает true
```

<a id="sym-1387378"></a>

## FStaticLightingGlobalVolumeMapping::GetDescription

Source/Runtime/Engine/Public/StaticLighting.h, строка 498 · function

```
FString FStaticLightingGlobalVolumeMapping::GetDescription() const
```

Возвращает результат FString с аргументами "VolumeMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает FString("VolumeMapping")
```

<a id="sym-1387379"></a>

## FStaticLightingPrimitiveInfo::FStaticLightingPrimitiveInfo

Source/Runtime/Engine/Public/StaticLighting.h, строка 507 · function

```
FStaticLightingPrimitiveInfo::FStaticLightingPrimitiveInfo()
```

AST · строки 507–509

```
507 Инициализирует — : VisibilityId(INDEX_NONE)
509 Пустое тело функции.
```

<a id="sym-1387380"></a>

## FStaticLightingBuildContext::FStaticLightingBuildContext

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 37 · prototype

```
FStaticLightingBuildContext::FStaticLightingBuildContext(UWorld * InWorld,ULevel * InLightingScenario)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353771)

<a id="sym-1387381"></a>

## FStaticLightingBuildContext::FStaticLightingBuildContext

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 38 · prototype

```
FStaticLightingBuildContext::FStaticLightingBuildContext(FStaticLightingBuildContext && InFrom)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353772)

<a id="sym-1387382"></a>

## FStaticLightingBuildContext::~FStaticLightingBuildContext

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 39 · prototype

```
FStaticLightingBuildContext::~FStaticLightingBuildContext()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353773)

<a id="sym-1387383"></a>

## FStaticLightingBuildContext::SetImportanceBounds

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 41 · prototype

```
void FStaticLightingBuildContext::SetImportanceBounds(const FBox & Bounds)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353774)

<a id="sym-1387384"></a>

## FStaticLightingBuildContext::GetLightingStorageLevel

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 43 · prototype

```
ULevel * FStaticLightingBuildContext::GetLightingStorageLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353778)

<a id="sym-1387385"></a>

## FStaticLightingBuildContext::ShouldIncludeActor

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 45 · prototype

```
bool FStaticLightingBuildContext::ShouldIncludeActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353775)

<a id="sym-1387386"></a>

## FStaticLightingBuildContext::ShouldIncludeLevel

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 46 · prototype

```
bool FStaticLightingBuildContext::ShouldIncludeLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353776)

<a id="sym-1387387"></a>

## FStaticLightingBuildContext::GetOrCreateGlobalRegistry

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 48 · prototype

```
UMapBuildDataRegistry * FStaticLightingBuildContext::GetOrCreateGlobalRegistry() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353777)

<a id="sym-1387388"></a>

## FStaticLightingBuildContext::GetOrCreateRegistryForLevelGuid

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 50 · prototype

```
UMapBuildDataRegistry * FStaticLightingBuildContext::GetOrCreateRegistryForLevelGuid(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353784)

<a id="sym-1387389"></a>

## FStaticLightingBuildContext::GetLevelGuidForActor

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 51 · prototype

```
FGuid FStaticLightingBuildContext::GetLevelGuidForActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353783)

<a id="sym-1387390"></a>

## FStaticLightingBuildContext::GetPersistentLevelGuid

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 52 · prototype

```
FGuid FStaticLightingBuildContext::GetPersistentLevelGuid() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353779)

<a id="sym-1387391"></a>

## FStaticLightingBuildContext::GetLevelGuidForLevel

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 53 · prototype

```
FGuid FStaticLightingBuildContext::GetLevelGuidForLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353780)

<a id="sym-1387392"></a>

## FStaticLightingBuildContext::GetLevelGuidForVLMBrick

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 54 · prototype

```
FGuid FStaticLightingBuildContext::GetLevelGuidForVLMBrick(const FIntVector & BrickCoordinates) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353782)

<a id="sym-1387393"></a>

## FStaticLightingBuildContext::GetLevelForGuid

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 55 · prototype

```
const TWeakObjectPtr<ULevel> FStaticLightingBuildContext::GetLevelForGuid(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353785)

<a id="sym-1387394"></a>

## FStaticLightingBuildContext::GetLevelBuildDataID

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 56 · prototype

```
FGuid FStaticLightingBuildContext::GetLevelBuildDataID(const FGuid & LevelGuid) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353786)

<a id="sym-1387395"></a>

## FStaticLightingBuildContext::GetOrCreateLevelPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 58 · prototype

```
FPrecomputedVolumetricLightmapData & FStaticLightingBuildContext::GetOrCreateLevelPrecomputedVolumetricLightmapBuildData(const FGuid & LevelId) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353781)

<a id="sym-1387396"></a>

## FStaticLightingBuildContext::GetVolumetricLightMapGridDesc

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 60 · function

```
FVolumetricLightMapGridDesc * FStaticLightingBuildContext::GetVolumetricLightMapGridDesc() const
```

AST · строки 60–60

```
60 Возвращает VolumetricLightMapGridDesc
```

<a id="sym-1387397"></a>

## FStaticLightingBuildContext::ReleaseVolumetricLightMapGridDesc

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 61 · function

```
void FStaticLightingBuildContext::ReleaseVolumetricLightMapGridDesc()
```

Выполняет присваивание VolumetricLightMapGridDesc из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в VolumetricLightMapGridDesc значение nullptr
```

<a id="sym-1387398"></a>

## FStaticLightingBuildContext::GetRegistryForLevel

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 63 · prototype

```
UMapBuildDataRegistry * FStaticLightingBuildContext::GetRegistryForLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353788)

<a id="sym-1387399"></a>

## FStaticLightingBuildContext::GetOrCreateRegistryForActor

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 64 · prototype

```
UMapBuildDataRegistry * FStaticLightingBuildContext::GetOrCreateRegistryForActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353787)

<a id="sym-1387400"></a>

## FStaticLightingBuildContext::GetOrCreateRegistryForLevel

Source/Runtime/Engine/Public/StaticLightingBuildContext.h, строка 65 · prototype

```
UMapBuildDataRegistry * FStaticLightingBuildContext::GetOrCreateRegistryForLevel(ULevel * Level) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353789)

<a id="sym-1387401"></a>

## FStaticMeshCompilingManager::FFinishCompilationOptions::FFinishCompilationOptions

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 31 · function

```
FStaticMeshCompilingManager::FFinishCompilationOptions::FFinishCompilationOptions()
```

AST · строки 31–31

```
31 Инициализирует — : bIncludeDependentMeshes(false)
31 Пустое тело функции.
```

<a id="sym-1387402"></a>

## FStaticMeshCompilingManager::Get

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 34 · prototype

```
FStaticMeshCompilingManager & FStaticMeshCompilingManager::Get()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354221)

<a id="sym-1387403"></a>

## FStaticMeshCompilingManager::IsAsyncStaticMeshCompilationEnabled

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 39 · prototype

```
bool FStaticMeshCompilingManager::IsAsyncStaticMeshCompilationEnabled() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354215)

Комментарий исходника

```
Returns true if the feature is currently activated.
```

<a id="sym-1387404"></a>

## FStaticMeshCompilingManager::IsAsyncCompilationCancelable

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 44 · prototype

```
bool FStaticMeshCompilingManager::IsAsyncCompilationCancelable() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354201)

Комментарий исходника

```
Returns true if the cancelation feature is currently activated.
```

<a id="sym-1387405"></a>

## FStaticMeshCompilingManager::GetNumRemainingMeshes

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 49 · prototype

```
int32 FStaticMeshCompilingManager::GetNumRemainingMeshes() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354222)

Комментарий исходника

```
Returns the number of outstanding texture compilations.
```

<a id="sym-1387406"></a>

## FStaticMeshCompilingManager::AddStaticMeshes

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 54 · prototype

```
void FStaticMeshCompilingManager::AddStaticMeshes(TArrayView<UStaticMesh * const> InStaticMeshes)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354224)

Комментарий исходника

```
Adds static meshes compiled asynchronously so they are monitored.
```

<a id="sym-1387407"></a>

## FStaticMeshCompilingManager::AddStaticMeshesWithDependencies

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 59 · prototype

```
void FStaticMeshCompilingManager::AddStaticMeshesWithDependencies(TArrayView<UStaticMesh * const> InStaticMeshes)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354225)

Комментарий исходника

```
Adds static meshes (with dependencies that are still compiling) compiled asynchronously so they are monitored.
```

<a id="sym-1387408"></a>

## FStaticMeshCompilingManager::FinishCompilation

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 64 · prototype

```
void FStaticMeshCompilingManager::FinishCompilation(TArrayView<UStaticMesh * const> InStaticMeshes,const FFinishCompilationOptions & Options=FFinishCompilationOptions ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354226)

Комментарий исходника

```
Blocks until completion of the requested static meshes.
```

<a id="sym-1387409"></a>

## FStaticMeshCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 69 · prototype

```
void FStaticMeshCompilingManager::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354234)

Комментарий исходника

```
Blocks until completion of all async static mesh compilation.
```

<a id="sym-1387410"></a>

## FStaticMeshCompilingManager::IsAsyncCompilationAllowed

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 74 · prototype

```
bool FStaticMeshCompilingManager::IsAsyncCompilationAllowed(UStaticMesh * InStaticMesh) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354220)

Комментарий исходника

```
Returns if asynchronous compilation is allowed for this static mesh.
```

<a id="sym-1387411"></a>

## FStaticMeshCompilingManager::GetBasePriority

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 79 · prototype

```
EQueuedWorkPriority FStaticMeshCompilingManager::GetBasePriority(UStaticMesh * InStaticMesh) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354210)

Комментарий исходника

```
Returns the priority at which the given static mesh should be scheduled.
```

<a id="sym-1387412"></a>

## FStaticMeshCompilingManager::GetThreadPool

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 84 · prototype

```
FQueuedThreadPool * FStaticMeshCompilingManager::GetThreadPool() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354211)

Комментарий исходника

```
Returns the threadpool where static mesh compilation should be scheduled.
```

<a id="sym-1387413"></a>

## FStaticMeshCompilingManager::Shutdown

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 89 · prototype

```
void FStaticMeshCompilingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354213)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1387414"></a>

## FStaticMeshCompilingManager::GetStaticAssetTypeName

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 92 · prototype

```
FName FStaticMeshCompilingManager::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354206)

Комментарий исходника

```
Get the name of the asset type this compiler handles
```

<a id="sym-1387415"></a>

## FStaticMeshCompilingManager::FStaticMeshCompilingManager

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 97 · prototype

```
FStaticMeshCompilingManager::FStaticMeshCompilingManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354200)

<a id="sym-1387416"></a>

## FStaticMeshCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 99 · prototype

```
FName FStaticMeshCompilingManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354207)

<a id="sym-1387417"></a>

## FStaticMeshCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 100 · prototype

```
FTextFormat FStaticMeshCompilingManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354208)

<a id="sym-1387418"></a>

## FStaticMeshCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 101 · prototype

```
TArrayView<FName> FStaticMeshCompilingManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354209)

<a id="sym-1387419"></a>

## FStaticMeshCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 102 · prototype

```
int32 FStaticMeshCompilingManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354223)

<a id="sym-1387420"></a>

## FStaticMeshCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 105 · prototype

```
void FStaticMeshCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354240)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-1387421"></a>

## FStaticMeshCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 108 · prototype

```
void FStaticMeshCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354236)

Комментарий исходника

```
Handle generic finish compilation
```

<a id="sym-1387422"></a>

## FStaticMeshCompilingManager::MarkCompilationAsCanceled

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 111 · prototype

```
void FStaticMeshCompilingManager::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354202)

Комментарий исходника

```
Mark compilation of the provided static meshes as canceled.
```

<a id="sym-1387423"></a>

## FStaticMeshCompilingManager::FinishCompilationsForGame

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 119 · prototype

```
void FStaticMeshCompilingManager::FinishCompilationsForGame()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354233)

<a id="sym-1387424"></a>

## FStaticMeshCompilingManager::Reschedule

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 120 · prototype

```
void FStaticMeshCompilingManager::Reschedule()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354237)

<a id="sym-1387425"></a>

## FStaticMeshCompilingManager::ProcessStaticMeshes

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 121 · prototype

```
void FStaticMeshCompilingManager::ProcessStaticMeshes(bool bLimitExecutionTime,int32 MinBatchSize=1)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354239)

<a id="sym-1387426"></a>

## FStaticMeshCompilingManager::UpdateCompilationNotification

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 122 · prototype

```
void FStaticMeshCompilingManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354216)

<a id="sym-1387427"></a>

## FStaticMeshCompilingManager::PostCompilation

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 124 · prototype

```
void FStaticMeshCompilingManager::PostCompilation(TArrayView<UStaticMesh * const> InStaticMeshes)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354217)

<a id="sym-1387428"></a>

## FStaticMeshCompilingManager::PostCompilation

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 125 · prototype

```
void FStaticMeshCompilingManager::PostCompilation(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354218)

<a id="sym-1387429"></a>

## FStaticMeshCompilingManager::SchedulePendingCompilations

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 126 · prototype

```
void FStaticMeshCompilingManager::SchedulePendingCompilations()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354219)

<a id="sym-1387430"></a>

## FStaticMeshCompilingManager::OnPostReachabilityAnalysis

Source/Runtime/Engine/Public/StaticMeshCompiler.h, строка 128 · prototype

```
void FStaticMeshCompilingManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354204)

<a id="sym-1387431"></a>

## FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 43 · prototype

```
void FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials(const T & Component,TArray<UMaterialInterface * > & OutMaterials)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387442)

<a id="sym-1387432"></a>

## FStaticMeshComponentHelper::GetMaterial

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 46 · prototype

```
UMaterialInterface * FStaticMeshComponentHelper::GetMaterial(const T & Component,int32 MaterialIndex,bool bDoingNaniteMaterialAudit=false,bool bIgnoreNaniteOverrideMaterials=false)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387445)

<a id="sym-1387433"></a>

## FStaticMeshComponentHelper::GetUsedMaterials

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 49 · prototype

```
void FStaticMeshComponentHelper::GetUsedMaterials(const T & Component,TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387446)

<a id="sym-1387434"></a>

## FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 52 · prototype

```
void FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(const T & Component,const FVertexFactoryType * VFType,const FPSOPrecacheParams & BasePrecachePSOParams,GetPSOVertexElementsFn GetVertexElements,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1694](symbols-1324.md#sym-1323390) · [строка 80](symbols-1372.md#sym-1371392) · [строка 322](symbols-1388.md#sym-1387450)

<a id="sym-1387435"></a>

## FStaticMeshComponentHelper::CollectPSOPrecacheData

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 55 · prototype

```
void FStaticMeshComponentHelper::CollectPSOPrecacheData(const T & Component,const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387450)

<a id="sym-1387436"></a>

## FStaticMeshComponentHelper::IsNavigationRelevant

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 58 · prototype

```
bool FStaticMeshComponentHelper::IsNavigationRelevant(const T & Component)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387452)

<a id="sym-1387437"></a>

## FStaticMeshComponentHelper::GetNavigationBounds

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 61 · prototype

```
FBox FStaticMeshComponentHelper::GetNavigationBounds(const T & Component)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387453)

<a id="sym-1387438"></a>

## FStaticMeshComponentHelper::GetNavigationData

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 64 · prototype

```
void FStaticMeshComponentHelper::GetNavigationData(const T & Component,FNavigationRelevantData & Data)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387454)

<a id="sym-1387439"></a>

## FStaticMeshComponentHelper::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 67 · prototype

```
bool FStaticMeshComponentHelper::DoCustomNavigableGeometryExport(const T & Component,FNavigableGeometryExport & GeomExport)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387456)

<a id="sym-1387440"></a>

## FStaticMeshComponentHelper::CreateSceneProxy

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 70 · prototype

```
FPrimitiveSceneProxy * FStaticMeshComponentHelper::CreateSceneProxy(T & Component,FStaticMeshComponentHelper::ESceneProxyCreationError * OutError=nullptr)
```

[Разбор связанной реализации](symbols-1388.md#sym-1387457)

<a id="sym-1387441"></a>

## FStaticMeshComponentHelper::GetOverrideMaterials

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 73 · function

```
TConstArrayView<TObjectPtr<UMaterialInterface>> FStaticMeshComponentHelper::GetOverrideMaterials(const T & Component)
```

AST · строки 73–83

```
75 Если (HasOverridesMaterialsMember<std::remove_reference_t<T>>)
77   Возвращает Component.OverrideMaterials
79 Иначе
81   Возвращает Component.GetOverrideMaterials()
```

<a id="sym-1387442"></a>

## FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 87 · function

```
void FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials(const T & Component,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 87–130

```
89 Объявляет — TArray<UMaterialInterface*> RayTracingMaterials;
91 Объявляет — const auto& OverrideMaterials = GetOverrideMaterials(Component);
93 Если (UStaticMesh* StaticMesh = Component.GetStaticMesh())
95   Вызывает StaticMesh->GetUsedMaterials(RayTracingMaterials, [&Component, &OverrideMaterials](int32 MaterialIndex) { UMaterialInterface* OutMaterial = nullptr; // If we have a base materials array, use that if (OverrideMaterials.IsValidIndex(MaterialIndex) && OverrideMaterials[MaterialIndex]) { OutMaterial = OverrideMaterials[MaterialIndex]; } // Otherwise get from static mesh else if (Component.GetStaticMesh()) { OutMaterial = Component.GetStaticMesh()->GetMaterial(MaterialIndex); } if (OutMaterial) { //@note FH: temporary preemptive PostLoad until zenloader load ordering improvements OutMaterial->ConditionalPostLoad(); if (UMaterialInterface* NaniteOverride = OutMaterial->GetNaniteOverride()) { return OutMaterial; } } return (UMaterialInterface*)nullptr; })
125 Если (!RayTracingMaterials.IsEmpty())
127   Вызывает RayTracingMaterials.RemoveAll([](UMaterialInterface* Material) { return Material == nullptr; })
128   Вызывает OutMaterials.Append(RayTracingMaterials)
```

<a id="sym-1387443"></a>

## FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials::__anon650dde490102

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 96 · function

```
FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials::__anon650dde490102(int32 MaterialIndex)
```

Лямбда AST · строки 96–122

```
95 Захват лямбды — [&Component, &OverrideMaterials]
97 Объявляет — UMaterialInterface* OutMaterial = nullptr;
100 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && OverrideMaterials[MaterialIndex])
102   Записывает в OutMaterial значение OverrideMaterials[MaterialIndex]
105 Иначе
105   Если (Component.GetStaticMesh())
107     Записывает в OutMaterial значение Component.GetStaticMesh()->GetMaterial(MaterialIndex)
110 Если (OutMaterial)
113   Вызывает OutMaterial->ConditionalPostLoad()
115   Если (UMaterialInterface* NaniteOverride = OutMaterial->GetNaniteOverride())
117     Возвращает OutMaterial
121 Возвращает (UMaterialInterface*)nullptr
```

<a id="sym-1387444"></a>

## FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials::__anon650dde490202

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 127 · function

```
FStaticMeshComponentHelper::GetUsedRayTracingOnlyMaterials::__anon650dde490202(UMaterialInterface* Material)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает Material == nullptr
```

<a id="sym-1387445"></a>

## FStaticMeshComponentHelper::GetMaterial

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 133 · function

```
UMaterialInterface * FStaticMeshComponentHelper::GetMaterial(const T & Component,int32 MaterialIndex,bool bDoingNaniteMaterialAudit,bool bIgnoreNaniteOverrideMaterials)
```

AST · строки 133–164

```
135 Объявляет — UMaterialInterface* OutMaterial = nullptr;
137 Объявляет — const auto& OverrideMaterials = GetOverrideMaterials(Component);
140 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && OverrideMaterials[MaterialIndex])
142   Записывает в OutMaterial значение OverrideMaterials[MaterialIndex]
145 Иначе
145   Если (Component.GetStaticMesh())
147     Записывает в OutMaterial значение Component.GetStaticMesh()->GetMaterial(MaterialIndex)
151 Если (OutMaterial)
154   Вызывает OutMaterial->ConditionalPostLoad()
156   Если (!bIgnoreNaniteOverrideMaterials && Component.UseNaniteOverrideMaterials(bDoingNaniteMaterialAudit))
158     Объявляет — UMaterialInterface* NaniteOverride = OutMaterial->GetNaniteOverride();
159     Записывает в OutMaterial значение NaniteOverride != nullptr ? NaniteOverride : OutMaterial
163 Возвращает OutMaterial
```

<a id="sym-1387446"></a>

## FStaticMeshComponentHelper::GetUsedMaterials

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 167 · function

```
void FStaticMeshComponentHelper::GetUsedMaterials(const T & Component,TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials)
```

AST · строки 167–196

```
169 Если (Component.GetStaticMesh())
171   Вызывает Component.GetStaticMesh()->GetUsedMaterials(OutMaterials, [&Component](int32 Index) { return Component.GetMaterial(Index); })
174   Если (IsRayTracingAllowed() && Component.GetStaticMesh()->bSupportRayTracing && Component.UseNaniteOverrideMaterials(false))
176     Вызывает GetUsedRayTracingOnlyMaterials(Component, OutMaterials)
179   Если (OutMaterials.Num() > 0)
181     Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetAndComponentMaterialSlotsOverlayMaterial;
182     Вызывает Component.GetMaterialSlotsOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial)
183     Объявляет — bool bUseGlobalMeshOverlayMaterial = false;
184     Вызывает FMaterialOverlayHelper::AppendAllOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial, OutMaterials, bUseGlobalMeshOverlayMaterial)
186     Если (bUseGlobalMeshOverlayMaterial)
188       Объявляет — UMaterialInterface* OverlayMaterialInterface = Component.GetOverlayMaterial();
189       Если (OverlayMaterialInterface != nullptr)
191         Вызывает OutMaterials.Add(OverlayMaterialInterface)
```

<a id="sym-1387447"></a>

## FStaticMeshComponentHelper::GetUsedMaterials::__anon650dde490302

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 171 · function

```
FStaticMeshComponentHelper::GetUsedMaterials::__anon650dde490302(int32 Index)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&Component]
171 Возвращает Component.GetMaterial(Index)
```

<a id="sym-1387448"></a>

## FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 199 · function

```
void FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(const T & Component,const FVertexFactoryType * VFType,const FPSOPrecacheParams & BasePrecachePSOParams,FStaticMeshComponentHelper::GetPSOVertexElementsFn GetVertexElements,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 199–297

```
201 Вызывает check(Component.GetStaticMesh() != nullptr && Component.GetStaticMesh()->GetRenderData() != nullptr)
203 Объявляет — bool bSupportsManualVertexFetch = VFType->SupportsManualVertexFetch(GMaxRHIFeatureLevel);
204 Объявляет — bool bAnySectionCastsShadows = false;
205 Объявляет — int32 MeshMinLOD = Component.GetStaticMesh()->GetMinLODIdx();
207 Объявляет — FPSOPrecacheVertexFactoryDataPerMaterialIndexList VFTypesPerMaterialIndex;
208 Объявляет — FStaticMeshLODResourcesArray& LODResources = Component.GetStaticMesh()->GetRenderData()->LODResources;
209 Цикл — for (int32 LODIndex = MeshMinLOD; LODIndex < LODResources.Num(); ++LODIndex)
211   Объявляет — FStaticMeshLODResources& LODRenderData = LODResources[LODIndex];
212   Объявляет — FVertexDeclarationElementList VertexElements;
213   Если (!bSupportsManualVertexFetch)
215     Вызывает GetVertexElements(LODRenderData, LODIndex, bSupportsManualVertexFetch, VertexElements)
218   Перебор — for (FStaticMeshSection& RenderSection : LODRenderData.Sections)
220     Обновляет bAnySectionCastsShadows операцией |= с RenderSection.bCastShadow
222     Объявляет — int16 MaterialIndex = (int16)RenderSection.MaterialIndex;
223     Объявляет — FPSOPrecacheVertexFactoryDataPerMaterialIndex* VFsPerMaterial = VFTypesPerMaterialIndex.FindByPredicate( [MaterialIndex](const FPSOPrecacheVertexFactoryDataPerMaterialIndex& Other) { return Other.MaterialIndex == MaterialIndex; });
225     Если (VFsPerMaterial == nullptr)
227       Записывает в VFsPerMaterial значение &VFTypesPerMaterialIndex.AddDefaulted_GetRef()
228       Записывает в VFsPerMaterial->MaterialIndex значение (int16)RenderSection.MaterialIndex
231     Если (bSupportsManualVertexFetch)
233       Вызывает VFsPerMaterial->VertexFactoryDataList.AddUnique(FPSOPrecacheVertexFactoryData(VFType))
235     Иначе
237       Вызывает VFsPerMaterial->VertexFactoryDataList.AddUnique(FPSOPrecacheVertexFactoryData(VFType, VertexElements))
242 Объявляет — bool bIsLocalToWorldDeterminantNegative = Component.GetRenderMatrix().Determinant() < 0;
244 Объявляет — FPSOPrecacheParams PrecachePSOParams = BasePrecachePSOParams;
245 Записывает в PrecachePSOParams.bCastShadow значение bAnySectionCastsShadows
246 Записывает в PrecachePSOParams.bReverseCulling значение PrecachePSOParams.bReverseCulling || Component.IsReverseCulling() != bIsLocalToWorldDeterminantNegative
247 Записывает в PrecachePSOParams.bForceLODModel значение Component.GetForcedLodModel() > 0
248 Записывает в PrecachePSOParams.bHasWPODistance значение Component.GetWorldPositionOffsetDisableDistance() > 0
249 Записывает в PrecachePSOParams.bHasPixelDistance значение Component.GetNanitePixelProgrammableDistance() > 0
250 Записывает в PrecachePSOParams.bRequireRTDynamicGeometryUpdate значение Component.EvaluateWorldPositionOffsetInRayTracing()
252 Перебор — for (FPSOPrecacheVertexFactoryDataPerMaterialIndex& VFsPerMaterial : VFTypesPerMaterialIndex)
254   Объявляет — UMaterialInterface* MaterialInterface = Component.GetMaterial(VFsPerMaterial.MaterialIndex);
255   Если (MaterialInterface == nullptr)
257     Записывает в MaterialInterface значение UMaterial::GetDefaultMaterial(MD_Surface)
260   Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
261   Записывает в ComponentParams.MaterialInterface значение MaterialInterface
262   Записывает в ComponentParams.VertexFactoryDataList значение VFsPerMaterial.VertexFactoryDataList
263   Записывает в ComponentParams.PSOPrecacheParams значение PrecachePSOParams
267 Если (VFTypesPerMaterialIndex.Num() != 0)
270   Объявляет — TArray<UMaterialInterface*> OverlayMaterials;
272   Объявляет — TArray<TObjectPtr<UMaterialInterface>> AssetAndComponentMaterialSlotsOverlayMaterial;
273   Вызывает Component.GetMaterialSlotsOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial)
274   Объявляет — bool bUseGlobalMeshOverlayMaterial = false;
275   Вызывает FMaterialOverlayHelper::AppendAllOverlayMaterial(AssetAndComponentMaterialSlotsOverlayMaterial, OverlayMaterials, bUseGlobalMeshOverlayMaterial)
276   Если (bUseGlobalMeshOverlayMaterial)
278     Объявляет — UMaterialInterface* OverlayMaterialInterface = Component.GetOverlayMaterial();
279     Если (OverlayMaterialInterface)
281       Вызывает OverlayMaterials.Add(OverlayMaterialInterface)
284   Перебор — for (UMaterialInterface* OverlayMaterialToPreCache : OverlayMaterials)
286     Если (OverlayMaterialToPreCache)
289       Объявляет — FMaterialInterfacePSOPrecacheParams& ComponentParams = OutParams[OutParams.AddDefaulted()];
290       Записывает в ComponentParams.MaterialInterface значение OverlayMaterialToPreCache
291       Записывает в ComponentParams.VertexFactoryDataList значение VFTypesPerMaterialIndex[0].VertexFactoryDataList
292       Записывает в ComponentParams.PSOPrecacheParams значение PrecachePSOParams
293       Записывает в ComponentParams.PSOPrecacheParams.bCastShadow значение false
```

<a id="sym-1387449"></a>

## FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl::__anon650dde490402

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 224 · function

```
FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl::__anon650dde490402(const FPSOPrecacheVertexFactoryDataPerMaterialIndex& Other)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [MaterialIndex]
224 Возвращает Other.MaterialIndex == MaterialIndex
```

<a id="sym-1387450"></a>

## FStaticMeshComponentHelper::CollectPSOPrecacheData

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 300 · function

```
void FStaticMeshComponentHelper::CollectPSOPrecacheData(const T & Component,const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 300–350

```
302 Если (Component.GetStaticMesh() == nullptr || Component.GetStaticMesh()->GetRenderData() == nullptr)
304   Завершает вызов без значения
307 Объявляет — int32 LightMapCoordinateIndex = Component.GetStaticMesh()->GetLightMapCoordinateIndex();
309 Объявляет — auto SMC_GetElements = [LightMapCoordinateIndex, &LODData = Component.LODData](const FStaticMeshLODResources& LODRenderData, int32 LODIndex, bool bSupportsManualVertexFetch, FVertexDeclarationElementList& Elements) { int32 NumTexCoords = (int32)LODRenderData.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords(); int32 LODLightMapCoordinateIndex = LightMapCoordinateIndex < NumTexCoords ? LightMapCoordinateIndex : NumTexCoords - 1; bool bOverrideColorVertexBuffer = LODIndex < LODData.Num() && LODData[LODIndex].OverrideVertexColors != nullptr; FLocalVertexFactory::FDataType Data; LODRenderData.VertexBuffers.InitComponentVF(nullptr /*VertexFactory*/, LODLightMapCoordinateIndex, bOverrideColorVertexBuffer, Data); FLocalVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, Elements); };
319 Объявляет — Nanite::FMaterialAudit NaniteMaterials{};
320 Если (Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(Component, &NaniteMaterials))
322   Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(Component, &FNaniteVertexFactory::StaticType, BasePrecachePSOParams, SMC_GetElements, OutParams)
325   Объявляет — FMaterialInterfacePSOPrecacheParamsList RTDynamicGeometryUpdateParams;
326   Перебор — for (FMaterialInterfacePSOPrecacheParams& Params : OutParams)
328     Если (Params.PSOPrecacheParams.bRequireRTDynamicGeometryUpdate)
331       Объявляет — FMaterialInterfacePSOPrecacheParams NewEntry = Params;
332       Вызывает NewEntry.VertexFactoryDataList.Empty(1)
333       Вызывает NewEntry.VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
334       Записывает в NewEntry.PSOPrecacheParams.bRenderInMainPass значение false
335       Записывает в NewEntry.PSOPrecacheParams.bRenderInDepthPass значение false
336       Записывает в NewEntry.PSOPrecacheParams.bCastShadow значение false
337       Записывает в NewEntry.PSOPrecacheParams.bRenderCustomDepth значение false
338       Вызывает RTDynamicGeometryUpdateParams.Add(NewEntry)
341       Записывает в Params.PSOPrecacheParams.bRequireRTDynamicGeometryUpdate значение false
344   Вызывает OutParams.Append(RTDynamicGeometryUpdateParams)
346 Иначе
348   Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(Component, &FLocalVertexFactory::StaticType, BasePrecachePSOParams, SMC_GetElements, OutParams)
```

<a id="sym-1387451"></a>

## FStaticMeshComponentHelper::CollectPSOPrecacheData::__anon650dde490502

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 310 · function

```
FStaticMeshComponentHelper::CollectPSOPrecacheData::__anon650dde490502(const FStaticMeshLODResources& LODRenderData, int32 LODIndex, bool bSupportsManualVertexFetch, FVertexDeclarationElementList& Elements)
```

Лямбда AST · строки 310–317

```
309 Захват лямбды — [LightMapCoordinateIndex, &LODData = Component.LODData]
311 Объявляет — int32 NumTexCoords = (int32)LODRenderData.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
312 Объявляет — int32 LODLightMapCoordinateIndex = LightMapCoordinateIndex < NumTexCoords ? LightMapCoordinateIndex : NumTexCoords - 1;
313 Объявляет — bool bOverrideColorVertexBuffer = LODIndex < LODData.Num() && LODData[LODIndex].OverrideVertexColors != nullptr;
314 Объявляет — FLocalVertexFactory::FDataType Data;
315 Вызывает LODRenderData.VertexBuffers.InitComponentVF(nullptr /*VertexFactory*/, LODLightMapCoordinateIndex, bOverrideColorVertexBuffer, Data)
316 Вызывает FLocalVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, Elements)
```

<a id="sym-1387452"></a>

## FStaticMeshComponentHelper::IsNavigationRelevant

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 353 · function

```
bool FStaticMeshComponentHelper::IsNavigationRelevant(const T & Component)
```

AST · строки 353–361

```
355 Если (const UStaticMesh* Mesh = Component.GetStaticMesh())
358   Возвращает !Mesh->IsCompiling() && Mesh->IsNavigationRelevant() && Component.Super::IsNavigationRelevant()
360 Возвращает false
```

<a id="sym-1387453"></a>

## FStaticMeshComponentHelper::GetNavigationBounds

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 364 · function

```
FBox FStaticMeshComponentHelper::GetNavigationBounds(const T & Component)
```

AST с фрагментами · строки 364–378

```
366 Если (const UStaticMesh* Mesh = Component.GetStaticMesh())
368   Ветка препроцессора — #if WITH_EDITOR
370     Если (!Mesh->IsCompiling())
370       Операция — 
373   Возвращает Mesh->GetNavigationBounds(Component.GetComponentTransform())
377 Возвращает Component.Super::GetNavigationBounds()
```

<a id="sym-1387454"></a>

## FStaticMeshComponentHelper::GetNavigationData

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 381 · function

```
void FStaticMeshComponentHelper::GetNavigationData(const T & Component,FNavigationRelevantData & Data)
```

AST с фрагментами · строки 381–410

```
383 Вызывает Component.Super::GetNavigationData(Data)
385 Объявляет — const FVector Scale3D = Component.GetComponentTransform().GetScale3D();
386 Если (!Scale3D.IsZero())
388   Если (const UStaticMesh* Mesh = Component.GetStaticMesh())
390     Ветка препроцессора — #if WITH_EDITOR
396       Если (!Mesh->IsCompiling())
396         Операция — 
399     Если (UNavCollisionBase* NavCollision = Mesh->GetNavCollision())
402       Если (Component.ShouldExportAsObstacle(*NavCollision) || NavCollision->HasSurfaceAreaClass())
404         Вызывает NavCollision->GetNavigationModifier(Data.Modifiers, Component.GetComponentTransform())
```

<a id="sym-1387455"></a>

## UObjectHelper::GetFullNameIfAvailable

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 422 · function

```
FString UObjectHelper::GetFullNameIfAvailable(T & Object)
```

AST · строки 422–432

```
424 Если (THasGetFullName<T>::value)
426   Возвращает Object.GetFullName()
428 Иначе
430   Возвращает FString("None")
```

<a id="sym-1387456"></a>

## FStaticMeshComponentHelper::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 436 · function

```
bool FStaticMeshComponentHelper::DoCustomNavigableGeometryExport(const T & Component,FNavigableGeometryExport & GeomExport)
```

AST · строки 436–466

```
438 Объявляет — const FVector Scale3D = Component.GetComponentTransform().GetScale3D();
440 Если (!Scale3D.IsZero())
442   Если (const UStaticMesh* Mesh = Component.GetStaticMesh())
444     Если (ensureMsgf(!Mesh->IsCompiling(), TEXT("Component %s is not considered relevant to navigation until associated mesh is compiled."), *UObjectHelper::GetFullNameIfAvailable(Component)))
446       Если (const UNavCollisionBase* NavCollision = Mesh->GetNavCollision())
448         Если (Component.ShouldExportAsObstacle(*NavCollision))
451           Возвращает false
454         Объявляет — const bool bHasData = NavCollision->ExportGeometry(Component.GetComponentTransform(), GeomExport);
455         Если (bHasData)
458           Возвращает false
465 Возвращает true
```

<a id="sym-1387457"></a>

## FStaticMeshComponentHelper::CreateSceneProxy

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 469 · function

```
FPrimitiveSceneProxy * FStaticMeshComponentHelper::CreateSceneProxy(T & Component,FStaticMeshComponentHelper::ESceneProxyCreationError * OutError)
```

AST с фрагментами · строки 469–591

```
471 Объявляет — UStaticMesh* StaticMesh = Component.GetStaticMesh();
473 Объявляет — auto SetError = [OutError](FStaticMeshComponentHelper::ESceneProxyCreationError InError) { if (OutError) { *OutError = InError; } };
481 Если (!bAssumeRenderDataIsReady)
483   Если (StaticMesh == nullptr)
485     Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (StaticMesh is null)", *UObjectHelper::GetFullNameIfAvailable(Component))
486     Вызывает SetError(ESceneProxyCreationError::InvalidMesh)
487     Возвращает nullptr
491   Если (StaticMesh->IsCompiling())
493     Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (StaticMesh is not ready)", *UObjectHelper::GetFullNameIfAvailable(Component))
494     Вызывает SetError(ESceneProxyCreationError::MeshCompiling)
495     Возвращает nullptr
498   Если (StaticMesh->GetRenderData() == nullptr)
500     Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (RenderData is null)", *UObjectHelper::GetFullNameIfAvailable(Component))
501     Вызывает SetError(ESceneProxyCreationError::InvalidMesh)
502     Возвращает nullptr
505   Если (!StaticMesh->GetRenderData()->IsInitialized())
507     Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (RenderData is not initialized)", *UObjectHelper::GetFullNameIfAvailable(Component))
508     Вызывает SetError(ESceneProxyCreationError::InvalidMesh)
509     Возвращает nullptr
512 Иначе
514   Вызывает check(StaticMesh)
515   Вызывает check(!StaticMesh->IsCompiling())
516   Вызывает check(StaticMesh->GetRenderData())
517   Вызывает check(StaticMesh->GetRenderData()->IsInitialized())
520 Объявляет — EPSOPrecachePriority PSOPrecachePriority = GetStaticMeshComponentBoostPSOPrecachePriority();
521 Если (Component.CheckPSOPrecachingAndBoostPriority(PSOPrecachePriority) && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
523   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (Static mesh component PSOs are still compiling)", *UObjectHelper::GetFullNameIfAvailable(Component))
524   Вызывает SetError(ESceneProxyCreationError::WaitingPSOs)
525   Возвращает nullptr
528 Объявляет — const bool bIsMaskingAllowed = Nanite::IsMaskingAllowed(Component.GetWorld(), Component.GetForceNaniteForMasked());
530 Объявляет — Nanite::FMaterialAudit NaniteMaterials{};
533 Объявляет — const bool bUseNanite = Component.ShouldCreateNaniteProxy(&NaniteMaterials);
535 Если (bUseNanite)
538   Возвращает Component.CreateStaticMeshSceneProxy(NaniteMaterials, true)
542 Если (Component.HasValidNaniteData())
544   Если (NaniteMaterials.IsValid(bIsMaskingAllowed))
546     Объявляет — const bool bAllowProxyRender = Nanite::GetProxyRenderMode() == Nanite::EProxyRenderMode::Allow
547     Ветка препроцессора — #if WITH_EDITORONLY_DATA
548       Операция — || (Component.IsDisplayNaniteFallbackMesh() && Nanite::GetProxyRenderMode() == Nanite::EProxyRenderMode::AllowForDebugging)
551     Операция — ;
553     Если (!bAllowProxyRender)
556       Возвращает nullptr
562   Объявляет — FSceneInterface* Scene = Component.GetScene();
563   Объявляет — const EShaderPlatform ShaderPlatform = Scene ? Scene->GetShaderPlatform() : GMaxRHIShaderPlatform;
567   Объявляет — const bool bFallbackGenerated = !StaticMesh->HasValidNaniteData() || StaticMesh->HasNaniteFallbackMesh(ShaderPlatform);
569   Если (!bFallbackGenerated)
573     Вызывает UE_LOGF(LogStaticMesh, Warning, "Unable to create a proxy for StaticMeshComponent [%ls] because it doesn't have a fallback mesh.", *UObjectHelper::GetFullNameIfAvailable(Component))
574     Вызывает SetError(ESceneProxyCreationError::InvalidMesh)
575     Возвращает nullptr
580 Объявляет — const FStaticMeshLODResourcesArray& LODResources = StaticMesh->GetRenderData()->LODResources;
581 Объявляет — const int32 SMCurrentMinLOD = StaticMesh->GetMinLODIdx();
582 Объявляет — const int32 EffectiveMinLOD = Component.GetOverrideMinLOD() ? FMath::Max(Component.GetMinLOD(), SMCurrentMinLOD) : SMCurrentMinLOD;
583 Если (LODResources.Num() == 0 || LODResources[FMath::Clamp<int32>(EffectiveMinLOD, 0, LODResources.Num() - 1)].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices() == 0)
585   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (LOD problems)", *UObjectHelper::GetFullNameIfAvailable(Component))
586   Вызывает SetError(ESceneProxyCreationError::InvalidMesh)
587   Возвращает nullptr
590 Возвращает Component.CreateStaticMeshSceneProxy(NaniteMaterials, false)
```

<a id="sym-1387458"></a>

## FStaticMeshComponentHelper::CreateSceneProxy::__anon650dde490602

Source/Runtime/Engine/Public/StaticMeshComponentHelper.h, строка 474 · function

```
FStaticMeshComponentHelper::CreateSceneProxy::__anon650dde490602(FStaticMeshComponentHelper::ESceneProxyCreationError InError)
```

Лямбда AST · строки 474–479

```
473 Захват лямбды — [OutError]
475 Если (OutError)
477   Записывает в *OutError значение InError
```

<a id="sym-1387459"></a>

## FStaticMeshComponentLODInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 15 · prototype

```
FStaticMeshComponentLODInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387460"></a>

## FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 46 · prototype

```
FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323489)

Комментарий исходника

```
Default constructor
```

<a id="sym-1387461"></a>

## FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 47 · prototype

```
FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo(UStaticMeshComponent * InOwningComponent)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323490)

<a id="sym-1387462"></a>

## FStaticMeshComponentLODInfo::~FStaticMeshComponentLODInfo

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 49 · prototype

```
FStaticMeshComponentLODInfo::~FStaticMeshComponentLODInfo()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323492)

Комментарий исходника

```
Destructor
```

<a id="sym-1387463"></a>

## FStaticMeshComponentLODInfo::CleanUp

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 52 · prototype

```
void FStaticMeshComponentLODInfo::CleanUp()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323493)

Комментарий исходника

```
Delete existing resources
```

<a id="sym-1387464"></a>

## FStaticMeshComponentLODInfo::CreateMapBuildDataId

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 59 · prototype

```
bool FStaticMeshComponentLODInfo::CreateMapBuildDataId(int32 LodIndex)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323491)

Комментарий исходника

```
Ensure this LODInfo has a valid OriginalMapBuildDataId GUID.
@param LodIndex Index of the LOD this LODInfo represents.
@return true if a new GUID was created, false otherwise.
```

<a id="sym-1387465"></a>

## FStaticMeshComponentLODInfo::BeginReleaseOverrideVertexColors

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 65 · prototype

```
void FStaticMeshComponentLODInfo::BeginReleaseOverrideVertexColors()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323495)

Комментарий исходника

```
Enqueues a rendering command to release the vertex colors.
The game thread must block until the rendering thread has processed the command before deleting OverrideVertexColors.
```

<a id="sym-1387466"></a>

## FStaticMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 67 · prototype

```
void FStaticMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323496)

<a id="sym-1387467"></a>

## FStaticMeshComponentLODInfo::ReleaseResources

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 69 · prototype

```
void FStaticMeshComponentLODInfo::ReleaseResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-1387468"></a>

## FStaticMeshComponentLODInfo::ExportText

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 72 · prototype

```
void FStaticMeshComponentLODInfo::ExportText(FString & ValueStr)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323497)

Комментарий исходника

```
Methods for importing and exporting the painted vertex array to text
```

<a id="sym-1387469"></a>

## FStaticMeshComponentLODInfo::ImportText

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 73 · prototype

```
void FStaticMeshComponentLODInfo::ImportText(const TCHAR ** SourceText)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323498)

<a id="sym-1387470"></a>

## FStaticMeshComponentLODInfo::operator =

Source/Runtime/Engine/Public/StaticMeshComponentLODInfo.h, строка 84 · function

```
FStaticMeshComponentLODInfo & FStaticMeshComponentLODInfo::operator =(const FStaticMeshComponentLODInfo & rhs)
```

Границы Ctags · строки 84–84

```
84 Вызывает check(0)
84 Возвращает *this
```

<a id="sym-1387471"></a>

## FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 31 · prototype

```
FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh(const UStaticMeshComponent * InPrimitive,int32 InLODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354242)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387472"></a>

## FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 33 · prototype

```
FStaticMeshStaticLightingMesh::FStaticMeshStaticLightingMesh()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354243)

<a id="sym-1387473"></a>

## FStaticMeshStaticLightingMesh::GetTriangle

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 37 · prototype

```
void FStaticMeshStaticLightingMesh::GetTriangle(int32 TriangleIndex,FStaticLightingVertex & OutV0,FStaticLightingVertex & OutV1,FStaticLightingVertex & OutV2) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354245)

<a id="sym-1387474"></a>

## FStaticMeshStaticLightingMesh::GetTriangleIndices

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 39 · prototype

```
void FStaticMeshStaticLightingMesh::GetTriangleIndices(int32 TriangleIndex,int32 & OutI0,int32 & OutI1,int32 & OutI2) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354246)

<a id="sym-1387475"></a>

## FStaticMeshStaticLightingMesh::ShouldCastShadow

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 41 · prototype

```
bool FStaticMeshStaticLightingMesh::ShouldCastShadow(ULightComponent * Light,const FStaticLightingMapping * Receiver) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354247)

<a id="sym-1387476"></a>

## FStaticMeshStaticLightingMesh::IsTriangleCastingShadow

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 44 · prototype

```
bool FStaticMeshStaticLightingMesh::IsTriangleCastingShadow(uint32 TriangleIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354248)

Комментарий исходника

```
@return		true if the specified triangle casts a shadow.
```

<a id="sym-1387477"></a>

## FStaticMeshStaticLightingMesh::IsControllingShadowPerElement

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 47 · prototype

```
bool FStaticMeshStaticLightingMesh::IsControllingShadowPerElement() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354249)

Комментарий исходника

```
@return		true if the mesh wants to control shadow casting per element rather than per mesh.
```

<a id="sym-1387478"></a>

## FStaticMeshStaticLightingMesh::IsUniformShadowCaster

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 49 · prototype

```
bool FStaticMeshStaticLightingMesh::IsUniformShadowCaster() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354250)

<a id="sym-1387479"></a>

## FStaticMeshStaticLightingMesh::IntersectLightRay

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 51 · prototype

```
FLightRayIntersection FStaticMeshStaticLightingMesh::IntersectLightRay(const FVector & Start,const FVector & End,bool bFindNearestIntersection) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354251)

<a id="sym-1387480"></a>

## FStaticMeshStaticLightingMesh::IsInstancedMesh

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 53 · function

```
bool FStaticMeshStaticLightingMesh::IsInstancedMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1387481"></a>

## FStaticMeshStaticLightingMesh::ExportMeshInstance

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 60 · prototype

```
void FStaticMeshStaticLightingMesh::ExportMeshInstance(class FLightmassExporter * Exporter) const
```

Комментарий исходника

```
Export static lighting mesh instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1387482"></a>

## FStaticMeshStaticLightingMesh::GetSplineParameters

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 62 · function

```
const struct FSplineMeshParams * FStaticMeshStaticLightingMesh::GetSplineParameters() const
```

AST · строки 62–62

```
62 Возвращает NULL
```

<a id="sym-1387483"></a>

## FStaticMeshStaticLightingMesh::SetLocalToWorld

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 76 · prototype

```
void FStaticMeshStaticLightingMesh::SetLocalToWorld(const FMatrix & InLocalToWorld)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354244)

Комментарий исходника

```
Sets the local to world matrix for this mesh, will also update LocalToWorldInverseTranspose

@param InLocalToWorld Local to world matrix to apply
```

<a id="sym-1387484"></a>

## FStaticMeshStaticLightingTextureMapping::FStaticMeshStaticLightingTextureMapping

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 113 · prototype

```
FStaticMeshStaticLightingTextureMapping::FStaticMeshStaticLightingTextureMapping(UStaticMeshComponent * InPrimitive,int32 InLODIndex,FStaticLightingMesh * InMesh,int32 InSizeX,int32 InSizeY,int32 InTextureCoordinateIndex,bool bPerformFullQualityRebuild)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354252)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387485"></a>

## FStaticMeshStaticLightingTextureMapping::FStaticMeshStaticLightingTextureMapping

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 118 · function

```
FStaticMeshStaticLightingTextureMapping::FStaticMeshStaticLightingTextureMapping(const FArchive & Ar)
```

AST · строки 118–118

```
118 Инициализирует — : FStaticLightingTextureMapping(Ar)
118 Пустое тело функции.
```

<a id="sym-1387486"></a>

## FStaticMeshStaticLightingTextureMapping::Apply

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 121 · prototype

```
void FStaticMeshStaticLightingTextureMapping::Apply(FQuantizedLightmapData * QuantizedData,const TMap<ULightComponent *,FShadowMapData2D * > & ShadowMapData,const FStaticLightingBuildContext * LightingContext)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354254)

Комментарий исходника

```
FStaticLightingTextureMapping interface
```

<a id="sym-1387487"></a>

## FStaticMeshStaticLightingTextureMapping::ExportMapping

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 127 · prototype

```
void FStaticMeshStaticLightingTextureMapping::ExportMapping(class FLightmassExporter * Exporter)
```

Комментарий исходника

```
Export static lighting mapping instance data to an exporter 
@param Exporter - export interface to process static lighting data
```

<a id="sym-1387488"></a>

## FStaticMeshStaticLightingTextureMapping::Serialize

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 129 · prototype

```
void FStaticMeshStaticLightingTextureMapping::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354253)

<a id="sym-1387489"></a>

## FStaticMeshStaticLightingTextureMapping::GetDescription

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 132 · function

```
FString FStaticMeshStaticLightingTextureMapping::GetDescription() const
```

Возвращает результат FString с аргументами "SMTextureMapping". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FString("SMTextureMapping")
```

<a id="sym-1387490"></a>

## FStaticMeshStaticLightingTextureMapping::IsValidMapping

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 138 · function

```
bool FStaticMeshStaticLightingTextureMapping::IsValidMapping() const
```

Возвращает результат Primitive.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает Primitive.IsValid()
```

<a id="sym-1387491"></a>

## FStaticMeshStaticLightingTextureMapping::GetLODIndex

Source/Runtime/Engine/Public/StaticMeshLight.h, строка 140 · function

```
int32 FStaticMeshStaticLightingTextureMapping::GetLODIndex()
```

AST · строки 140–140

```
140 Возвращает LODIndex
```

<a id="sym-1387492"></a>

## FStaticMeshLODGroup::FStaticMeshLODGroup

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 62 · function

```
FStaticMeshLODGroup::FStaticMeshLODGroup()
```

AST · строки 62–75

```
63 Инициализирует — : DefaultNumLODs(1) , DefaultMaxNumStreamedLODs(0) , DefaultMaxNumOptionalLODs(0) , DefaultLightMapResolution(64) , BasePercentTrianglesMult(1.0f) , BasePercentVerticesMult(1.0f) , bSupportLODStreaming(false) , DisplayName( NSLOCTEXT( "UnrealEd", "None", "None" ) )
72 Вызывает FMemory::Memzero(SettingsBias)
73 Записывает в SettingsBias.PercentTriangles значение 1.0f
74 Записывает в SettingsBias.PercentVertices значение 1.0f
```

<a id="sym-1387493"></a>

## FStaticMeshLODGroup::GetDefaultNumLODs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 78 · function

```
int32 FStaticMeshLODGroup::GetDefaultNumLODs() const
```

AST · строки 78–81

```
80 Возвращает DefaultNumLODs
```

<a id="sym-1387494"></a>

## FStaticMeshLODGroup::GetDefaultMaxNumStreamedLODs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 84 · function

```
int32 FStaticMeshLODGroup::GetDefaultMaxNumStreamedLODs() const
```

AST · строки 84–87

```
86 Возвращает DefaultMaxNumStreamedLODs
```

<a id="sym-1387495"></a>

## FStaticMeshLODGroup::GetDefaultMaxNumOptionalLODs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 90 · function

```
int32 FStaticMeshLODGroup::GetDefaultMaxNumOptionalLODs() const
```

AST · строки 90–93

```
92 Возвращает DefaultMaxNumOptionalLODs
```

<a id="sym-1387496"></a>

## FStaticMeshLODGroup::GetDefaultLightMapResolution

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 96 · function

```
int32 FStaticMeshLODGroup::GetDefaultLightMapResolution() const
```

AST · строки 96–99

```
98 Возвращает DefaultLightMapResolution
```

<a id="sym-1387497"></a>

## FStaticMeshLODGroup::IsLODStreamingSupported

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 102 · function

```
bool FStaticMeshLODGroup::IsLODStreamingSupported() const
```

AST · строки 102–105

```
104 Возвращает bSupportLODStreaming
```

<a id="sym-1387498"></a>

## FStaticMeshLODGroup::GetDefaultSettings

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 108 · function

```
FMeshReductionSettings FStaticMeshLODGroup::GetDefaultSettings(int32 LODIndex) const
```

AST · строки 108–112

```
110 Вызывает check(LODIndex >= 0 && LODIndex < MAX_STATIC_MESH_LODS)
111 Возвращает DefaultSettings[LODIndex]
```

<a id="sym-1387499"></a>

## FStaticMeshLODGroup::GetSettings

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 115 · prototype

```
FMeshReductionSettings FStaticMeshLODGroup::GetSettings(const FMeshReductionSettings & InSettings,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353911)

Комментарий исходника

```
Applies global settings tweaks for the specified LOD.
```

<a id="sym-1387500"></a>

## FStaticMeshLODSettings::Initialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 153 · prototype

```
void FStaticMeshLODSettings::Initialize(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353906)

Комментарий исходника

```
Initializes LOD settings by reading them from the passed in config file section.
@param IniFile Preloaded ini file object to load from
```

<a id="sym-1387501"></a>

## FStaticMeshLODSettings::Initialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 154 · prototype

```
void FStaticMeshLODSettings::Initialize(const class ITargetPlatformSettings * TargetPlatform)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353905)

<a id="sym-1387502"></a>

## FStaticMeshLODSettings::GetLODGroup

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 157 · function

```
const FStaticMeshLODGroup & FStaticMeshLODSettings::GetLODGroup(FName LODGroup) const
```

Границы Ctags · строки 157–166

```
159 Объявляет — const FStaticMeshLODGroup* Group = Groups.Find(LODGroup);
160 Если (Group == NULL)
162   Записывает в Group значение Groups.Find(NAME_None)
164 Вызывает check(Group)
165 Возвращает *Group
```

<a id="sym-1387503"></a>

## FStaticMeshLODSettings::GetLODGroupIdx

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 168 · function

```
int32 FStaticMeshLODSettings::GetLODGroupIdx(FName GroupName) const
```

AST · строки 168–172

```
170 Объявляет — const int32* IdxPtr = GroupName2Index.Find(GroupName);
171 Возвращает IdxPtr ? *IdxPtr : INDEX_NONE
```

<a id="sym-1387504"></a>

## FStaticMeshLODSettings::GetLODGroupNames

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 175 · prototype

```
void FStaticMeshLODSettings::GetLODGroupNames(TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353909)

Комментарий исходника

```
Retrieve the names of all defined LOD groups.
```

<a id="sym-1387505"></a>

## FStaticMeshLODSettings::GetLODGroupDisplayNames

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 178 · prototype

```
void FStaticMeshLODSettings::GetLODGroupDisplayNames(TArray<FText> & OutDisplayNames) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353910)

Комментарий исходника

```
Retrieves the localized display names of all LOD groups.
```

<a id="sym-1387506"></a>

## FStaticMeshLODSettings::ReadEntry

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 182 · prototype

```
void FStaticMeshLODSettings::ReadEntry(FStaticMeshLODGroup & Group,FString Entry)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353907)

Комментарий исходника

```
Reads an entry from the INI to initialize settings for an LOD group.
```

<a id="sym-1387507"></a>

## FStaticMeshSection::FStaticMeshSection

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 224 · function

```
FStaticMeshSection::FStaticMeshSection()
```

AST · строки 224–240

```
225 Инициализирует — : MaterialIndex(0) , FirstIndex(0) , NumTriangles(0) , MinVertexIndex(0) , MaxVertexIndex(0) , bEnableCollision(false) , bCastShadow(true) , bVisibleInRayTracing(true) , bAffectDistanceFieldLighting(true) , bForceOpaque(false)
236 Ветка препроцессора — #if WITH_EDITORONLY_DATA
237   Вызывает FMemory::Memzero(UVDensities)
238   Вызывает FMemory::Memzero(Weights)
```

<a id="sym-1387508"></a>

## FStaticMeshSectionAreaWeightedTriangleSampler::FStaticMeshSectionAreaWeightedTriangleSampler

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 252 · prototype

```
FStaticMeshSectionAreaWeightedTriangleSampler::FStaticMeshSectionAreaWeightedTriangleSampler()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353829)

<a id="sym-1387509"></a>

## FStaticMeshSectionAreaWeightedTriangleSampler::Init

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 253 · prototype

```
void FStaticMeshSectionAreaWeightedTriangleSampler::Init(FStaticMeshLODResources * InOwner,int32 InSectionIdx)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353830)

<a id="sym-1387510"></a>

## FStaticMeshSectionAreaWeightedTriangleSampler::GetWeights

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 254 · prototype

```
float FStaticMeshSectionAreaWeightedTriangleSampler::GetWeights(TArray<float> & OutWeights)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353831)

<a id="sym-1387511"></a>

## FStaticMeshAreaWeightedSectionSampler::FStaticMeshAreaWeightedSectionSampler

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 264 · prototype

```
FStaticMeshAreaWeightedSectionSampler::FStaticMeshAreaWeightedSectionSampler()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353832)

<a id="sym-1387512"></a>

## FStaticMeshAreaWeightedSectionSampler::Init

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 265 · prototype

```
void FStaticMeshAreaWeightedSectionSampler::Init(const FStaticMeshLODResources * InOwner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353833)

<a id="sym-1387513"></a>

## FStaticMeshAreaWeightedSectionSampler::GetWeights

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 269 · prototype

```
float FStaticMeshAreaWeightedSectionSampler::GetWeights(TArray<float> & OutWeights)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353834)

<a id="sym-1387514"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::FStaticMeshSectionAreaWeightedTriangleSamplerBuffer

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 281 · prototype

```
FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::FStaticMeshSectionAreaWeightedTriangleSamplerBuffer()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353801)

<a id="sym-1387515"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::~FStaticMeshSectionAreaWeightedTriangleSamplerBuffer

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 282 · prototype

```
FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::~FStaticMeshSectionAreaWeightedTriangleSamplerBuffer()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353802)

<a id="sym-1387516"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::Init

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 284 · function

```
void FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::Init(FStaticMeshSectionAreaWeightedTriangleSamplerArray * SamplerToUpload)
```

Выполняет присваивание Samplers из SamplerToUpload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–284

```
284 Записывает в Samplers значение SamplerToUpload
```

<a id="sym-1387517"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::InitRHI

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 287 · prototype

```
void FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353803)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1387518"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::ReleaseRHI

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 288 · prototype

```
void FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353804)

<a id="sym-1387519"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::GetFriendlyName

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 289 · function

```
FString FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FStaticMeshSectionAreaWeightedTriangleSamplerBuffer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает TEXT("FStaticMeshSectionAreaWeightedTriangleSamplerBuffer")
```

<a id="sym-1387520"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::GetBufferRHI

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 291 · function

```
const FBufferRHIRef & FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::GetBufferRHI() const
```

Границы Ctags · строки 291–291

```
291 Возвращает BufferSectionTriangleRHI
```

<a id="sym-1387521"></a>

## FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::GetBufferSRV

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 292 · function

```
const FShaderResourceViewRHIRef & FStaticMeshSectionAreaWeightedTriangleSamplerBuffer::GetBufferSRV() const
```

Границы Ctags · строки 292–292

```
292 Возвращает BufferSectionTriangleSRV
```

<a id="sym-1387522"></a>

## FStaticMeshVertexBuffers::InitWithDummyData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 322 · function

```
void FStaticMeshVertexBuffers::InitWithDummyData(FRHICommandListBase & RHICmdList,FLocalVertexFactory * VertexFactory,uint32 NumVertices,uint32 NumTexCoords=1,uint32 LightMapIndex=0)
```

Передаёт управление InitWithDummyData с аргументами &RHICmdList, nullptr, VertexFactory, NumVertices, NumTexCoords, LightMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает InitWithDummyData(&RHICmdList, nullptr, VertexFactory, NumVertices, NumTexCoords, LightMapIndex)
```

<a id="sym-1387523"></a>

## FStaticMeshVertexBuffers::InitWithDummyData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 327 · function

```
void FStaticMeshVertexBuffers::InitWithDummyData(FRenderCommandPipe * RenderCommandPipe,FLocalVertexFactory * VertexFactory,uint32 NumVertices,uint32 NumTexCoords=1,uint32 LightMapIndex=0)
```

Передаёт управление InitWithDummyData с аргументами nullptr, RenderCommandPipe, VertexFactory, NumVertices, NumTexCoords, LightMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает InitWithDummyData(nullptr, RenderCommandPipe, VertexFactory, NumVertices, NumTexCoords, LightMapIndex)
```

<a id="sym-1387524"></a>

## FStaticMeshVertexBuffers::InitWithDummyData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 332 · function

```
void FStaticMeshVertexBuffers::InitWithDummyData(FLocalVertexFactory * VertexFactory,uint32 NumVertices,uint32 NumTexCoords=1,uint32 LightMapIndex=0)
```

Передаёт управление InitWithDummyData с аргументами nullptr, nullptr, VertexFactory, NumVertices, NumTexCoords, LightMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает InitWithDummyData(nullptr, nullptr, VertexFactory, NumVertices, NumTexCoords, LightMapIndex)
```

<a id="sym-1387525"></a>

## FStaticMeshVertexBuffers::InitFromDynamicVertex

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 337 · function

```
void FStaticMeshVertexBuffers::InitFromDynamicVertex(FRHICommandListBase & RHICmdList,FLocalVertexFactory * VertexFactory,TArray<FDynamicMeshVertex> & Vertices,uint32 NumTexCoords=1,uint32 LightMapIndex=0)
```

Передаёт управление InitFromDynamicVertex с аргументами &RHICmdList, nullptr, VertexFactory, Vertices, NumTexCoords, LightMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает InitFromDynamicVertex(&RHICmdList, nullptr, VertexFactory, Vertices, NumTexCoords, LightMapIndex)
```

<a id="sym-1387526"></a>

## FStaticMeshVertexBuffers::InitFromDynamicVertex

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 342 · function

```
void FStaticMeshVertexBuffers::InitFromDynamicVertex(FRenderCommandPipe * RenderCommandPipe,FLocalVertexFactory * VertexFactory,TArray<FDynamicMeshVertex> & Vertices,uint32 NumTexCoords=1,uint32 LightMapIndex=0)
```

Передаёт управление InitFromDynamicVertex с аргументами nullptr, RenderCommandPipe, VertexFactory, Vertices, NumTexCoords, LightMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает InitFromDynamicVertex(nullptr, RenderCommandPipe, VertexFactory, Vertices, NumTexCoords, LightMapIndex)
```

<a id="sym-1387527"></a>

## FStaticMeshVertexBuffers::InitFromDynamicVertex

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 347 · function

```
void FStaticMeshVertexBuffers::InitFromDynamicVertex(FLocalVertexFactory * VertexFactory,TArray<FDynamicMeshVertex> & Vertices,uint32 NumTexCoords=1,uint32 LightMapIndex=0)
```

Передаёт управление InitFromDynamicVertex с аргументами nullptr, nullptr, VertexFactory, Vertices, NumTexCoords, LightMapIndex. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает InitFromDynamicVertex(nullptr, nullptr, VertexFactory, Vertices, NumTexCoords, LightMapIndex)
```

<a id="sym-1387528"></a>

## FStaticMeshVertexBuffers::InitModelBuffers

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 352 · prototype

```
void FStaticMeshVertexBuffers::InitModelBuffers(TArray<FModelVertex> & Vertices)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353837)

<a id="sym-1387529"></a>

## FStaticMeshVertexBuffers::InitComponentVF

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 353 · prototype

```
void FStaticMeshVertexBuffers::InitComponentVF(FLocalVertexFactory * VertexFactory,int32 LightMapCoordinateIndex,bool bOverrideColorVertexBuffer,FLocalVertexFactory::FDataType & OutDat) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353836)

<a id="sym-1387530"></a>

## FStaticMeshVertexBuffers::InitModelVF

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 355 · function

```
void FStaticMeshVertexBuffers::InitModelVF(FRHICommandListBase & RHICmdList,FLocalVertexFactory * VertexFactory)
```

Передаёт управление InitModelVF с аргументами &RHICmdList, nullptr, VertexFactory. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает InitModelVF(&RHICmdList, nullptr, VertexFactory)
```

<a id="sym-1387531"></a>

## FStaticMeshVertexBuffers::InitModelVF

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 360 · function

```
void FStaticMeshVertexBuffers::InitModelVF(FRenderCommandPipe * RenderCommandPipe,FLocalVertexFactory * VertexFactory)
```

Передаёт управление InitModelVF с аргументами nullptr, RenderCommandPipe, VertexFactory. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает InitModelVF(nullptr, RenderCommandPipe, VertexFactory)
```

<a id="sym-1387532"></a>

## FStaticMeshVertexBuffers::InitModelVF

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 365 · function

```
void FStaticMeshVertexBuffers::InitModelVF(FLocalVertexFactory * VertexFactory)
```

Передаёт управление InitModelVF с аргументами nullptr, nullptr, VertexFactory. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает InitModelVF(nullptr, nullptr, VertexFactory)
```

<a id="sym-1387533"></a>

## FStaticMeshVertexBuffers::SetOwnerName

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 370 · function

```
void FStaticMeshVertexBuffers::SetOwnerName(FName OwnerName)
```

AST · строки 370–377

```
372 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
373   Вызывает PositionVertexBuffer.SetOwnerName(OwnerName)
374   Вызывает StaticMeshVertexBuffer.SetOwnerName(OwnerName)
375   Вызывает ColorVertexBuffer.SetOwnerName(OwnerName)
```

<a id="sym-1387534"></a>

## FStaticMeshVertexBuffers::InitWithDummyData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 380 · prototype

```
void FStaticMeshVertexBuffers::InitWithDummyData(FRHICommandListBase * RHICmdList,FRenderCommandPipe * RenderCommandPipe,FLocalVertexFactory * VertexFactory,uint32 NumVertices,uint32 NumTexCoords,uint32 LightMapIndex)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353840)

<a id="sym-1387535"></a>

## FStaticMeshVertexBuffers::InitFromDynamicVertex

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 381 · prototype

```
void FStaticMeshVertexBuffers::InitFromDynamicVertex(FRHICommandListBase * RHICmdList,FRenderCommandPipe * RenderCommandPipe,FLocalVertexFactory * VertexFactory,TArray<FDynamicMeshVertex> & Vertices,uint32 NumTexCoords,uint32 LightMapIndex)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353842)

<a id="sym-1387536"></a>

## FStaticMeshVertexBuffers::InitModelVF

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 382 · prototype

```
void FStaticMeshVertexBuffers::InitModelVF(FRHICommandListBase * RHICmdList,FRenderCommandPipe * RenderCommandPipe,FLocalVertexFactory * VertexFactory)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353838)

<a id="sym-1387537"></a>

## FStaticMeshLODResources::FStaticMeshLODResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 496 · prototype

```
FStaticMeshLODResources::FStaticMeshLODResources(bool bAddRef=true)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353844)

Комментарий исходника

```
Default constructor. Add a reference if not stored with a TRefCountPtr
```

<a id="sym-1387538"></a>

## FStaticMeshLODResources::~FStaticMeshLODResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 498 · prototype

```
FStaticMeshLODResources::~FStaticMeshLODResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353845)

<a id="sym-1387539"></a>

## FStaticMeshLODResources::ReleaseRHIForStreaming

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 501 · function

```
void FStaticMeshLODResources::ReleaseRHIForStreaming(TBatcher & Batcher)
```

AST · строки 501–516

```
503 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseRHIForStreaming(Batcher)
504 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseRHIForStreaming(Batcher)
505 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseRHIForStreaming(Batcher)
507 Вызывает IndexBuffer.ReleaseRHIForStreaming(Batcher)
508 Вызывает DepthOnlyIndexBuffer.ReleaseRHIForStreaming(Batcher)
510 Если (AdditionalIndexBuffers)
512   Вызывает AdditionalIndexBuffers->ReversedIndexBuffer.ReleaseRHIForStreaming(Batcher)
513   Вызывает AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer.ReleaseRHIForStreaming(Batcher)
514   Вызывает AdditionalIndexBuffers->WireframeIndexBuffer.ReleaseRHIForStreaming(Batcher)
```

<a id="sym-1387540"></a>

## FStaticMeshLODResources::InitResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 519 · prototype

```
void FStaticMeshLODResources::InitResources(UStaticMesh * Parent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353848)

Комментарий исходника

```
Initializes all rendering resources.
```

<a id="sym-1387541"></a>

## FStaticMeshLODResources::ReleaseResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 522 · prototype

```
void FStaticMeshLODResources::ReleaseResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353854)

Комментарий исходника

```
Releases all rendering resources.
```

<a id="sym-1387542"></a>

## FStaticMeshLODResources::Serialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 525 · prototype

```
void FStaticMeshLODResources::Serialize(FArchive & Ar,UObject * Owner,int32 Idx)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353818)

Комментарий исходника

```
Serialize.
```

<a id="sym-1387543"></a>

## FStaticMeshLODResources::GetResourceSizeEx

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 527 · prototype

```
void FStaticMeshLODResources::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353819)

<a id="sym-1387544"></a>

## FStaticMeshLODResources::SetupRayTracingGeometryInitializer

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 530 · prototype

```
void FStaticMeshLODResources::SetupRayTracingGeometryInitializer(FRayTracingGeometryInitializer & Initializer,const FDebugName & DebugName,const FName & OwnerName) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353853)

<a id="sym-1387545"></a>

## FStaticMeshLODResources::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 534 · prototype

```
SIZE_T FStaticMeshLODResources::GetCPUAccessMemoryOverhead() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353820)

Комментарий исходника

```
Get the estimated memory overhead of buffers marked as NeedsCPUAccess.
```

<a id="sym-1387546"></a>

## FStaticMeshLODResources::GetNumTriangles

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 537 · prototype

```
int32 FStaticMeshLODResources::GetNumTriangles() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353821)

Комментарий исходника

```
Return the triangle count of this LOD.
```

<a id="sym-1387547"></a>

## FStaticMeshLODResources::GetNumVertices

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 540 · prototype

```
int32 FStaticMeshLODResources::GetNumVertices() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353822)

Комментарий исходника

```
Return the number of vertices in this LOD.
```

<a id="sym-1387548"></a>

## FStaticMeshLODResources::GetNumTexCoords

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 542 · prototype

```
int32 FStaticMeshLODResources::GetNumTexCoords() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353823)

<a id="sym-1387549"></a>

## FStaticMeshLODResources::FStaticMeshBuffersSize::Clear

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 564 · function

```
void FStaticMeshLODResources::FStaticMeshBuffersSize::Clear()
```

AST · строки 564–569

```
566 Записывает в SerializedBuffersSize значение 0
567 Записывает в DepthOnlyIBSize значение 0
568 Записывает в ReversedIBsSize значение 0
```

<a id="sym-1387550"></a>

## FStaticMeshLODResources::FStaticMeshBuffersSize::CalcBuffersSize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 571 · prototype

```
uint32 FStaticMeshLODResources::FStaticMeshBuffersSize::CalcBuffersSize() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353814)

<a id="sym-1387551"></a>

## FStaticMeshLODResources::operator <<

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 573 · function

```
FArchive & FStaticMeshLODResources::operator <<(FArchive & Ar,FStaticMeshBuffersSize & Info)
```

Границы Ctags · строки 573–579

```
575 Операция — Ar << Info.SerializedBuffersSize
576 Операция — Ar << Info.DepthOnlyIBSize
577 Операция — Ar << Info.ReversedIBsSize
578 Возвращает Ar
```

<a id="sym-1387552"></a>

## FStaticMeshLODResources::GetPlatformMinLODIdx

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 582 · prototype

```
int32 FStaticMeshLODResources::GetPlatformMinLODIdx(const ITargetPlatform * TargetPlatform,UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353806)

<a id="sym-1387553"></a>

## FStaticMeshLODResources::GenerateClassStripFlags

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 584 · prototype

```
uint8 FStaticMeshLODResources::GenerateClassStripFlags(FArchive & Ar,UStaticMesh * OwnerStaticMesh,int32 Index)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353807)

<a id="sym-1387554"></a>

## FStaticMeshLODResources::IsLODCookedOut

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 586 · prototype

```
bool FStaticMeshLODResources::IsLODCookedOut(const ITargetPlatform * TargetPlatform,UStaticMesh * StaticMesh,bool bIsBelowMinLOD)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353808)

<a id="sym-1387555"></a>

## FStaticMeshLODResources::IsLODInlined

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 588 · prototype

```
bool FStaticMeshLODResources::IsLODInlined(const ITargetPlatform * TargetPlatform,UStaticMesh * StaticMesh,int32 LODIdx,bool bIsBelowMinLOD)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353809)

<a id="sym-1387556"></a>

## FStaticMeshLODResources::GetNumOptionalLODsAllowed

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 590 · prototype

```
int32 FStaticMeshLODResources::GetNumOptionalLODsAllowed(const ITargetPlatform * TargetPlatform,UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353810)

<a id="sym-1387557"></a>

## FStaticMeshLODResources::AccumVertexBuffersSize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 593 · prototype

```
void FStaticMeshLODResources::AccumVertexBuffersSize(const FStaticMeshVertexBuffers & VertexBuffers,uint32 & OutSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353811)

Комментарий исходника

```
Compute the size of VertexBuffers and add the result to OutSize
```

<a id="sym-1387558"></a>

## FStaticMeshLODResources::AccumIndexBufferSize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 596 · prototype

```
void FStaticMeshLODResources::AccumIndexBufferSize(const FRawStaticIndexBuffer & IndexBuffer,uint32 & OutSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353812)

Комментарий исходника

```
Compute the size of IndexBuffer and add the result to OutSize
```

<a id="sym-1387559"></a>

## FStaticMeshLODResources::AccumRayTracingGeometrySize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 599 · prototype

```
void FStaticMeshLODResources::AccumRayTracingGeometrySize(const FRayTracingGeometry & RayTracingGeometry,uint32 & OutSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353813)

Комментарий исходника

```
Compute the size of RayTracingGeometry and add the result to OutSize
```

<a id="sym-1387560"></a>

## FStaticMeshLODResources::SerializeBuffers

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 605 · prototype

```
void FStaticMeshLODResources::SerializeBuffers(FArchive & Ar,UStaticMesh * OwnerStaticMesh,uint8 InStripFlags,FStaticMeshBuffersSize & OutBuffersSize)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353815)

Комментарий исходника

```
Serialize vertex and index buffer data for this LOD
OutBuffersSize - Size of all serialized data in bytes
```

<a id="sym-1387561"></a>

## FStaticMeshLODResources::SerializeAvailabilityInfo

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 611 · prototype

```
void FStaticMeshLODResources::SerializeAvailabilityInfo(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353816)

Комментарий исходника

```
Serialize availability information such as bHasDepthOnlyIndices and size of buffers so it
can be retrieved without loading in actual vertex or index data
```

<a id="sym-1387562"></a>

## FStaticMeshLODResources::ClearAvailabilityInfo

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 613 · prototype

```
void FStaticMeshLODResources::ClearAvailabilityInfo()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353817)

<a id="sym-1387563"></a>

## FStaticMeshLODResources::UpdateIndexMemoryStats

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 616 · prototype

```
void FStaticMeshLODResources::UpdateIndexMemoryStats()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353846)

<a id="sym-1387564"></a>

## FStaticMeshLODResources::UpdateVertexMemoryStats

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 619 · prototype

```
void FStaticMeshLODResources::UpdateVertexMemoryStats() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353847)

<a id="sym-1387565"></a>

## FStaticMeshLODResources::IncrementMemoryStats

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 621 · prototype

```
void FStaticMeshLODResources::IncrementMemoryStats()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353855)

<a id="sym-1387566"></a>

## FStaticMeshLODResources::DecrementMemoryStats

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 623 · prototype

```
void FStaticMeshLODResources::DecrementMemoryStats()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353856)

<a id="sym-1387567"></a>

## FStaticMeshLODResources::DiscardCPUData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 626 · prototype

```
void FStaticMeshLODResources::DiscardCPUData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353857)

Комментарий исходника

```
Discard loaded vertex and index data. Used when a streaming request is cancelled
```

<a id="sym-1387568"></a>

## FStaticMeshVertexFactories::FStaticMeshVertexFactories

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 636 · function

```
FStaticMeshVertexFactories::FStaticMeshVertexFactories(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 636–644

```
637 Инициализирует — : VertexFactory(InFeatureLevel, "FStaticMeshVertexFactories") , VertexFactoryOverrideColorVertexBuffer(InFeatureLevel, "FStaticMeshVertexFactories_Override") , SplineVertexFactory(nullptr) , SplineVertexFactoryOverrideColorVertexBuffer(nullptr)
643 Вызывает check(InFeatureLevel < ERHIFeatureLevel::Num)
```

<a id="sym-1387569"></a>

## FStaticMeshVertexFactories::~FStaticMeshVertexFactories

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 646 · prototype

```
FStaticMeshVertexFactories::~FStaticMeshVertexFactories()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353828)

<a id="sym-1387570"></a>

## FStaticMeshVertexFactories::InitVertexFactory

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 665 · prototype

```
void FStaticMeshVertexFactories::InitVertexFactory(const FStaticMeshVertexBuffers & VertexBuffers,FLocalVertexFactory & InOutVertexFactory,uint32 LODIndex,const UStaticMesh * InParentMesh,bool bInOverrideColorVertexBuffer)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353824)

Комментарий исходника

```
Initializes a vertex factory for rendering this static mesh

@param	InOutVertexFactory				The vertex factory to configure
@param	InParentMesh					Parent static mesh
@param	bInOverrideColorVertexBuffer	If true, make a vertex factory ready for per-instance colors
```

<a id="sym-1387571"></a>

## FStaticMeshVertexFactories::InitVertexFactory

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 668 · function

```
void FStaticMeshVertexFactories::InitVertexFactory(const FStaticMeshLODResources & LodResources,FLocalVertexFactory & InOutVertexFactory,uint32 LODIndex,const UStaticMesh * InParentMesh,bool bInOverrideColorVertexBuffer)
```

Передаёт управление InitVertexFactory с аргументами LodResources.VertexBuffers, InOutVertexFactory, LODIndex, InParentMesh, bInOverrideColorVertexBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает InitVertexFactory(LodResources.VertexBuffers, InOutVertexFactory, LODIndex, InParentMesh, bInOverrideColorVertexBuffer)
```

<a id="sym-1387572"></a>

## FStaticMeshVertexFactories::InitResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 674 · prototype

```
void FStaticMeshVertexFactories::InitResources(const FStaticMeshVertexBuffers & VertexBuffers,uint32 LODIndex,const UStaticMesh * Parent)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353826)

Комментарий исходника

```
Initializes all rendering resources.
```

<a id="sym-1387573"></a>

## FStaticMeshVertexFactories::InitResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 677 · function

```
void FStaticMeshVertexFactories::InitResources(const FStaticMeshLODResources & LodResources,uint32 LODIndex,const UStaticMesh * Parent)
```

Передаёт управление InitResources с аргументами LodResources.VertexBuffers, LODIndex, Parent. Сам вызов записан как отдельная инструкция.

AST · строки 677–680

```
679 Вызывает InitResources(LodResources.VertexBuffers, LODIndex, Parent)
```

<a id="sym-1387574"></a>

## FStaticMeshVertexFactories::ReleaseResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 683 · prototype

```
void FStaticMeshVertexFactories::ReleaseResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353827)

Комментарий исходника

```
Releases all rendering resources.
```

<a id="sym-1387575"></a>

## FStaticMeshRayTracingProxyLOD::~FStaticMeshRayTracingProxyLOD

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 710 · prototype

```
FStaticMeshRayTracingProxyLOD::~FStaticMeshRayTracingProxyLOD()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353859)

<a id="sym-1387576"></a>

## FStaticMeshRayTracingProxyLOD::InitResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 712 · prototype

```
void FStaticMeshRayTracingProxyLOD::InitResources(UStaticMesh * Owner,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353860)

<a id="sym-1387577"></a>

## FStaticMeshRayTracingProxyLOD::ReleaseResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 713 · prototype

```
void FStaticMeshRayTracingProxyLOD::ReleaseResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353862)

<a id="sym-1387578"></a>

## FStaticMeshRayTracingProxyLOD::Serialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 715 · prototype

```
void FStaticMeshRayTracingProxyLOD::Serialize(FArchive & Ar,UObject * Owner,int32 Index)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353864)

<a id="sym-1387579"></a>

## FStaticMeshRayTracingProxyLOD::SerializeBuffers

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 717 · prototype

```
void FStaticMeshRayTracingProxyLOD::SerializeBuffers(FArchive & Ar,UStaticMesh * OwnerStaticMesh,uint8 InStripFlags)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353865)

<a id="sym-1387580"></a>

## FStaticMeshRayTracingProxyLOD::SerializeRayTracingGeometry

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 718 · prototype

```
void FStaticMeshRayTracingProxyLOD::SerializeRayTracingGeometry(FArchive & Ar,UStaticMesh * OwnerStaticMesh,uint8 InStripFlags)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353866)

<a id="sym-1387581"></a>

## FStaticMeshRayTracingProxyLOD::SerializeMetaData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 719 · prototype

```
void FStaticMeshRayTracingProxyLOD::SerializeMetaData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353867)

<a id="sym-1387582"></a>

## FStaticMeshRayTracingProxyLOD::DiscardCPUData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 722 · prototype

```
void FStaticMeshRayTracingProxyLOD::DiscardCPUData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353863)

Комментарий исходника

```
Discard loaded data. Used when a streaming request is cancelled
```

<a id="sym-1387583"></a>

## FStaticMeshRayTracingProxyLOD::SetupRayTracingGeometryInitializer

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 725 · prototype

```
void FStaticMeshRayTracingProxyLOD::SetupRayTracingGeometryInitializer(FRayTracingGeometryInitializer & Initializer,const FDebugName & DebugName,const FName & OwnerName) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353858)

<a id="sym-1387584"></a>

## FStaticMeshRayTracingProxyLOD::GetRequestSize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 729 · prototype

```
uint32 FStaticMeshRayTracingProxyLOD::GetRequestSize() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353868)

Комментарий исходника

```
FRayTracingStreamableAsset
```

<a id="sym-1387585"></a>

## FStaticMeshRayTracingProxyLOD::GetRequestSizeBVH

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 730 · prototype

```
uint32 FStaticMeshRayTracingProxyLOD::GetRequestSizeBVH() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353869)

<a id="sym-1387586"></a>

## FStaticMeshRayTracingProxyLOD::GetRequestSizeBuffers

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 731 · prototype

```
uint32 FStaticMeshRayTracingProxyLOD::GetRequestSizeBuffers() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353870)

<a id="sym-1387587"></a>

## FStaticMeshRayTracingProxyLOD::AreBuffersStreamedIn

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 732 · prototype

```
bool FStaticMeshRayTracingProxyLOD::AreBuffersStreamedIn() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353871)

<a id="sym-1387588"></a>

## FStaticMeshRayTracingProxyLOD::IsBVHStreamedIn

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 733 · prototype

```
bool FStaticMeshRayTracingProxyLOD::IsBVHStreamedIn() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353872)

<a id="sym-1387589"></a>

## FStaticMeshRayTracingProxyLOD::IssueRequest

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 734 · prototype

```
void FStaticMeshRayTracingProxyLOD::IssueRequest(FBulkDataBatchRequest & Request,FIoBuffer & RequestBuffer,EAsyncIOPriorityAndFlags Priority,bool bBuffersOnly=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353873)

<a id="sym-1387590"></a>

## FStaticMeshRayTracingProxyLOD::InitWithStreamedData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 735 · prototype

```
void FStaticMeshRayTracingProxyLOD::InitWithStreamedData(FRHICommandListBase & RHICmdList,FMemoryView StreamedData,bool bBuffersOnly=false)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353875)

<a id="sym-1387591"></a>

## FStaticMeshRayTracingProxyLOD::ReleaseForStreaming

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 736 · prototype

```
void FStaticMeshRayTracingProxyLOD::ReleaseForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353876)

<a id="sym-1387592"></a>

## FStaticMeshRayTracingProxyLOD::ReleaseBVHForStreaming

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 737 · prototype

```
void FStaticMeshRayTracingProxyLOD::ReleaseBVHForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353877)

<a id="sym-1387593"></a>

## FStaticMeshRayTracingProxyLOD::ReleaseBuffersForStreaming

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 738 · prototype

```
void FStaticMeshRayTracingProxyLOD::ReleaseBuffersForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353878)

<a id="sym-1387594"></a>

## FStaticMeshRayTracingProxyLOD::IssueRequest

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 741 · function

```
void FStaticMeshRayTracingProxyLOD::IssueRequest(FBulkDataBatchRequest & Request,FIoBuffer & RequestBuffer,bool bBuffersOnly=false)
```

Передаёт управление IssueRequest с аргументами Request, RequestBuffer, AIOP_Low, bBuffersOnly. Сам вызов записан как отдельная инструкция.

AST · строки 741–744

```
743 Вызывает IssueRequest(Request, RequestBuffer, AIOP_Low, bBuffersOnly)
```

<a id="sym-1387595"></a>

## FStaticMeshRayTracingProxy::~FStaticMeshRayTracingProxy

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 760 · prototype

```
FStaticMeshRayTracingProxy::~FStaticMeshRayTracingProxy()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353879)

<a id="sym-1387596"></a>

## FStaticMeshRayTracingProxy::InitResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 762 · prototype

```
void FStaticMeshRayTracingProxy::InitResources(UStaticMesh * Owner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353880)

<a id="sym-1387597"></a>

## FStaticMeshRayTracingProxy::ReleaseResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 763 · prototype

```
void FStaticMeshRayTracingProxy::ReleaseResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353881)

<a id="sym-1387598"></a>

## FStaticMeshRayTracingProxy::Serialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 765 · prototype

```
void FStaticMeshRayTracingProxy::Serialize(FArchive & Ar,UObject * Owner,FStaticMeshRenderData * RenderData,bool bCooked)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353882)

<a id="sym-1387599"></a>

## FStaticMeshRenderData::FStaticMeshRenderData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 776 · prototype

```
FStaticMeshRenderData::FStaticMeshRenderData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353883)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1387600"></a>

## FStaticMeshRenderData::~FStaticMeshRenderData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 777 · prototype

```
FStaticMeshRenderData::~FStaticMeshRenderData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353884)

<a id="sym-1387601"></a>

## FStaticMeshRenderData::IsInitialized

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 801 · function

```
bool FStaticMeshRenderData::IsInitialized() const
```

AST · строки 801–804

```
803 Возвращает bIsInitialized
```

<a id="sym-1387602"></a>

## FStaticMeshRenderData::HasValidNaniteData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 806 · prototype

```
bool FStaticMeshRenderData::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353899)

<a id="sym-1387603"></a>

## FStaticMeshRenderData::HasNaniteFallbackMesh

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 808 · prototype

```
bool FStaticMeshRenderData::HasNaniteFallbackMesh(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353900)

<a id="sym-1387604"></a>

## FStaticMeshRenderData::SyncUVChannelData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 864 · prototype

```
void FStaticMeshRenderData::SyncUVChannelData(const TArray<FStaticMaterial> & ObjectData)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353903)

<a id="sym-1387605"></a>

## FStaticMeshRenderData::Cache

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 870 · prototype

```
void FStaticMeshRenderData::Cache(const ITargetPlatform * TargetPlatform,UStaticMesh * Owner,const FStaticMeshLODSettings & LODSettings)
```

Комментарий исходника

```
Cache derived renderable data for the static mesh with the provided
level of detail settings.
```

<a id="sym-1387606"></a>

## FStaticMeshRenderData::CopyCacheRetryData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 875 · prototype

```
void FStaticMeshRenderData::CopyCacheRetryData(FStaticMeshRenderData & Other)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354025)

Комментарий исходника

```
Copies data from an earlier FStaticMeshRenderData for the same platform which should persist across
retries; the persistent data is used to track repeated failures and error exit.
```

<a id="sym-1387607"></a>

## FStaticMeshRenderData::GetNumNonStreamingLODs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 879 · prototype

```
int32 FStaticMeshRenderData::GetNumNonStreamingLODs() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353886)

Комментарий исходника

```
Count the number of LODs that are inlined and not streamable. Starting from the last LOD and stopping at the first non inlined LOD.
```

<a id="sym-1387608"></a>

## FStaticMeshRenderData::GetNumNonOptionalLODs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 881 · prototype

```
int32 FStaticMeshRenderData::GetNumNonOptionalLODs() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353887)

Комментарий исходника

```
Count the number of LODs that not optional and guarantied to be installed. Starting from the last LOD and stopping at the first optional LOD.
```

<a id="sym-1387609"></a>

## FStaticMeshRenderData::Serialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 884 · prototype

```
void FStaticMeshRenderData::Serialize(FArchive & Ar,UStaticMesh * Owner,bool bCooked)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353889)

Комментарий исходника

```
Serialization.
```

<a id="sym-1387610"></a>

## FStaticMeshRenderData::SerializeInlineDataRepresentations

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 887 · prototype

```
void FStaticMeshRenderData::SerializeInlineDataRepresentations(FArchive & Ar,UStaticMesh * Owner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353888)

Комментарий исходника

```
Serialize mesh build data which is inlined.
```

<a id="sym-1387611"></a>

## FStaticMeshRenderData::InitResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 890 · prototype

```
void FStaticMeshRenderData::InitResources(ERHIFeatureLevel::Type InFeatureLevel,UStaticMesh * Owner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353890)

Комментарий исходника

```
Initialize the render resources.
```

<a id="sym-1387612"></a>

## FStaticMeshRenderData::ReleaseResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 893 · prototype

```
void FStaticMeshRenderData::ReleaseResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353893)

Комментарий исходника

```
Releases the render resources.
```

<a id="sym-1387613"></a>

## FStaticMeshRenderData::GetResourceSizeEx

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 896 · prototype

```
void FStaticMeshRenderData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353950)

Комментарий исходника

```
Compute the size of this resource.
```

<a id="sym-1387614"></a>

## FStaticMeshRenderData::GetCPUAccessMemoryOverhead

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 899 · prototype

```
SIZE_T FStaticMeshRenderData::GetCPUAccessMemoryOverhead() const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353951)

Комментарий исходника

```
Get the estimated memory overhead of buffers marked as NeedsCPUAccess.
```

<a id="sym-1387615"></a>

## FStaticMeshRenderData::AllocateLODResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 902 · prototype

```
void FStaticMeshRenderData::AllocateLODResources(int32 NumLODs)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353895)

Комментарий исходника

```
Allocate LOD resources.
```

<a id="sym-1387616"></a>

## FStaticMeshRenderData::ComputeUVDensities

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 905 · prototype

```
void FStaticMeshRenderData::ComputeUVDensities(UStaticMesh * Mesh)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353927)

Комментарий исходника

```
Update LOD-SECTION uv densities.
```

<a id="sym-1387617"></a>

## FStaticMeshRenderData::BuildAreaWeighedSamplingData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 907 · prototype

```
void FStaticMeshRenderData::BuildAreaWeighedSamplingData()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353928)

<a id="sym-1387618"></a>

## FStaticMeshRenderData::InitializeRayTracingRepresentationFromRenderingLODs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 909 · prototype

```
void FStaticMeshRenderData::InitializeRayTracingRepresentationFromRenderingLODs()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353896)

<a id="sym-1387619"></a>

## FStaticMeshRenderData::ResolveSectionInfo

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 913 · prototype

```
void FStaticMeshRenderData::ResolveSectionInfo(UStaticMesh * Owner)
```

[Разбор связанной реализации](symbols-1354.md#sym-1353902)

Комментарий исходника

```
Resolve all per-section settings.
```

<a id="sym-1387620"></a>

## FStaticMeshRenderData::GetFirstValidLODIdx

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 917 · prototype

```
int32 FStaticMeshRenderData::GetFirstValidLODIdx(int32 MinLODIdx) const
```

[Разбор связанной реализации](symbols-1354.md#sym-1353897)

Комментарий исходника

```
Return first valid LOD index starting at MinLODIdx.
```

<a id="sym-1387621"></a>

## FStaticMeshRenderData::GetCurrentFirstLODIdx

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 920 · function

```
int32 FStaticMeshRenderData::GetCurrentFirstLODIdx(int32 MinLODIdx) const
```

AST · строки 920–923

```
922 Возвращает GetFirstValidLODIdx(FMath::Max<int32>(CurrentFirstLODIdx, MinLODIdx))
```

<a id="sym-1387622"></a>

## FStaticMeshRenderData::GetCurrentFirstLOD

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 930 · function

```
const FStaticMeshLODResources * FStaticMeshRenderData::GetCurrentFirstLOD(int32 MinLODIdx) const
```

AST · строки 930–934

```
932 Объявляет — const int32 LODIdx = GetCurrentFirstLODIdx(MinLODIdx);
933 Возвращает LODResources.IsValidIndex(LODIdx) ? &LODResources[LODIdx] : nullptr
```

<a id="sym-1387623"></a>

## FStaticMeshRenderData::FreeLODResources

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 937 · prototype

```
void FStaticMeshRenderData::FreeLODResources()
```

[Разбор связанной реализации](symbols-1354.md#sym-1353885)

<a id="sym-1387624"></a>

## FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 956 · prototype

```
FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext(UStaticMesh * InStaticMesh,bool InUnbuildLighting=true,bool InRefreshBounds=false)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354265)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387625"></a>

## FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 959 · prototype

```
FStaticMeshComponentRecreateRenderStateContext::FStaticMeshComponentRecreateRenderStateContext(const TArray<UStaticMesh * > & InStaticMeshes,bool InUnbuildLighting=true,bool InRefreshBounds=false)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354266)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387626"></a>

## FStaticMeshComponentRecreateRenderStateContext::GetComponentsUsingMesh

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 967 · prototype

```
const TArray<UStaticMeshComponent * > & FStaticMeshComponentRecreateRenderStateContext::GetComponentsUsingMesh(UStaticMesh * StaticMesh) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354267)

Комментарий исходника

```
Get all static mesh components that are using the provided static mesh.
@param StaticMesh	The static mesh from which you want to obtain a list of components.
@return An reference to an array of static mesh components that are using this mesh.
@note Will only work using the static meshes provided at construction.
```

<a id="sym-1387627"></a>

## FStaticMeshComponentRecreateRenderStateContext::~FStaticMeshComponentRecreateRenderStateContext

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 970 · prototype

```
FStaticMeshComponentRecreateRenderStateContext::~FStaticMeshComponentRecreateRenderStateContext()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354268)

Комментарий исходника

```
Destructor: recreates render state for all components that had their render states destroyed in the constructor.
```

<a id="sym-1387628"></a>

## FStaticMeshComponentBulkReregisterContext::FStaticMeshComponentBulkReregisterContext

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1008 · prototype

```
FStaticMeshComponentBulkReregisterContext::FStaticMeshComponentBulkReregisterContext(FSceneInterface * InScene,TArrayView<UActorComponent * > InComponents,EBulkReregister ReregisterType=EBulkReregister::Component)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354269)

Комментарий исходника

```
Initialization constructor.  Note that it's OK to pass things that aren't static meshes.  This class will filter those out.
```

<a id="sym-1387629"></a>

## FStaticMeshComponentBulkReregisterContext::~FStaticMeshComponentBulkReregisterContext

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1009 · prototype

```
FStaticMeshComponentBulkReregisterContext::~FStaticMeshComponentBulkReregisterContext()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354270)

<a id="sym-1387630"></a>

## FStaticMeshComponentBulkReregisterContext::AddSimpleConstructionScript

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1011 · prototype

```
void FStaticMeshComponentBulkReregisterContext::AddSimpleConstructionScript(USimpleConstructionScript * SCS)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354272)

<a id="sym-1387631"></a>

## FStaticMeshComponentBulkReregisterContext::SanitizeMeshComponents

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1014 · prototype

```
void FStaticMeshComponentBulkReregisterContext::SanitizeMeshComponents()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354273)

Комментарий исходника

```
Removes any static mesh components that have had their proxy created after the context is created
```

<a id="sym-1387632"></a>

## FStaticMeshComponentBulkReregisterContext::AddConstructedComponent

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1017 · prototype

```
void FStaticMeshComponentBulkReregisterContext::AddConstructedComponent(USceneComponent * SceneComp)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354275)

Комментарий исходника

```
Called by USCS_Node (child of USimpleConstructionScript) to track re-created components
```

<a id="sym-1387633"></a>

## FStaticMeshInstanceData::operator <<

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1039 · function

```
FArchive & FStaticMeshInstanceData::operator <<(FArchive & Ar,FInstanceTransformMatrix & V)
```

Границы Ctags · строки 1039–1056

```
1041 Возвращает Ar << V.InstanceTransform1[0] << V.InstanceTransform1[1] << V.InstanceTransform1[2] << V.InstanceTransform1[3] << V.InstanceTransform2[0] << V.InstanceTransform2[1] << V.InstanceTransform2[2] << V.InstanceTransform2[3] << V.InstanceTransform3[0] << V.InstanceTransform3[1] << V.InstanceTransform3[2] << V.InstanceTransform3[3]
```

<a id="sym-1387634"></a>

## FStaticMeshInstanceData::operator <<

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1064 · function

```
FArchive & FStaticMeshInstanceData::operator <<(FArchive & Ar,FInstanceLightMapVector & V)
```

Границы Ctags · строки 1064–1071

```
1066 Возвращает Ar << V.InstanceLightmapAndShadowMapUVBias[0] << V.InstanceLightmapAndShadowMapUVBias[1] << V.InstanceLightmapAndShadowMapUVBias[2] << V.InstanceLightmapAndShadowMapUVBias[3]
```

<a id="sym-1387635"></a>

## FStaticMeshInstanceData::FStaticMeshInstanceData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1075 · function

```
FStaticMeshInstanceData::FStaticMeshInstanceData()
```

AST · строки 1075–1077

```
1076 Пустое тело функции.
```

<a id="sym-1387636"></a>

## FStaticMeshInstanceData::FStaticMeshInstanceData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1083 · function

```
FStaticMeshInstanceData::FStaticMeshInstanceData(bool bInUseHalfFloat)
```

AST · строки 1083–1087

```
1084 Инициализирует — : bUseHalfFloat(PLATFORM_BUILTIN_VERTEX_HALF_FLOAT || bInUseHalfFloat)
1086 Вызывает AllocateBuffers(0)
```

<a id="sym-1387637"></a>

## FStaticMeshInstanceData::~FStaticMeshInstanceData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1089 · function

```
FStaticMeshInstanceData::~FStaticMeshInstanceData()
```

AST · строки 1089–1095

```
1091 Операция — delete InstanceOriginData
1092 Операция — delete InstanceLightmapData
1093 Операция — delete InstanceTransformData
1094 Операция — delete InstanceCustomData
```

<a id="sym-1387638"></a>

## FStaticMeshInstanceData::Serialize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1097 · prototype

```
void FStaticMeshInstanceData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329563)

<a id="sym-1387639"></a>

## FStaticMeshInstanceData::AllocateInstances

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1099 · function

```
void FStaticMeshInstanceData::AllocateInstances(int32 InNumInstances,int32 InNumCustomDataFloats,EResizeBufferFlags BufferFlags,bool DestroyExistingInstances)
```

AST · строки 1099–1125

```
1101 Записывает в NumInstances значение InNumInstances
1102 Записывает в NumCustomDataFloats значение InNumCustomDataFloats
1104 Если (DestroyExistingInstances)
1106   Вызывает InstanceOriginData->Empty(NumInstances)
1107   Вызывает InstanceLightmapData->Empty(NumInstances)
1108   Вызывает InstanceTransformData->Empty(NumInstances)
1109   Вызывает InstanceCustomData->Empty(NumCustomDataFloats * NumInstances)
1114 Вызывает InstanceOriginData->ResizeBuffer(NumInstances, BufferFlags)
1115 Записывает в InstanceOriginDataPtr значение InstanceOriginData->GetDataPointer()
1117 Вызывает InstanceLightmapData->ResizeBuffer(NumInstances, BufferFlags)
1118 Записывает в InstanceLightmapDataPtr значение InstanceLightmapData->GetDataPointer()
1120 Вызывает InstanceTransformData->ResizeBuffer(NumInstances, BufferFlags)
1121 Записывает в InstanceTransformDataPtr значение InstanceTransformData->GetDataPointer()
1123 Вызывает InstanceCustomData->ResizeBuffer(NumCustomDataFloats * NumInstances, BufferFlags)
1124 Записывает в InstanceCustomDataPtr значение InstanceCustomData->GetDataPointer()
```

<a id="sym-1387640"></a>

## FStaticMeshInstanceData::IsValidIndex

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1127 · function

```
int32 FStaticMeshInstanceData::IsValidIndex(int32 Index) const
```

Возвращает результат InstanceOriginData->IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1130

```
1129 Возвращает InstanceOriginData->IsValidIndex(Index)
```

<a id="sym-1387641"></a>

## FStaticMeshInstanceData::GetInstanceTransform

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1132 · function

```
void FStaticMeshInstanceData::GetInstanceTransform(int32 InstanceIndex,FRenderTransform & Transform) const
```

AST · строки 1132–1151

```
1134 Объявляет — FVector4f TransformVec[3];
1135 Если (bUseHalfFloat)
1137   Вызывает GetInstanceTransformInternal<FFloat16>(InstanceIndex, TransformVec)
1139 Иначе
1141   Вызывает GetInstanceTransformInternal<float>(InstanceIndex, TransformVec)
1144 Записывает в Transform.TransformRows[0] значение FVector3f(TransformVec[0].X, TransformVec[0].Y, TransformVec[0].Z)
1145 Записывает в Transform.TransformRows[1] значение FVector3f(TransformVec[1].X, TransformVec[1].Y, TransformVec[1].Z)
1146 Записывает в Transform.TransformRows[2] значение FVector3f(TransformVec[2].X, TransformVec[2].Y, TransformVec[2].Z)
1148 Объявляет — FVector4f Origin;
1149 Вызывает GetInstanceOriginInternal(InstanceIndex, Origin)
1150 Записывает в Transform.Origin значение FVector3f(Origin.X, Origin.Y, Origin.Z)
```

<a id="sym-1387642"></a>

## FStaticMeshInstanceData::GetInstanceRandomID

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1153 · function

```
void FStaticMeshInstanceData::GetInstanceRandomID(int32 InstanceIndex,float & RandomInstanceID) const
```

AST · строки 1153–1158

```
1155 Объявляет — FVector4f Origin;
1156 Вызывает GetInstanceOriginInternal(InstanceIndex, Origin)
1157 Записывает в RandomInstanceID значение Origin.W
```

<a id="sym-1387643"></a>

## FStaticMeshInstanceData::GetInstanceEditorData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1162 · function

```
void FStaticMeshInstanceData::GetInstanceEditorData(int32 InstanceIndex,FColor & HitProxyColorOut,bool & bSelectedOut) const
```

AST · строки 1162–1178

```
1165 Объявляет — FVector4f InstanceTransform[3];
1166 Если (bUseHalfFloat)
1168   Вызывает GetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1170 Иначе
1172   Вызывает GetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
1174 Записывает в bSelectedOut значение InstanceTransform[0][3] > 255.0f
1175 Записывает в HitProxyColorOut.R значение uint8(InstanceTransform[0][3] - (bSelectedOut ? 256.0f : 0.0f))
1176 Записывает в HitProxyColorOut.G значение uint8(InstanceTransform[1][3])
1177 Записывает в HitProxyColorOut.B значение uint8(InstanceTransform[2][3])
```

<a id="sym-1387644"></a>

## FStaticMeshInstanceData::GetInstanceLightMapData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1181 · function

```
void FStaticMeshInstanceData::GetInstanceLightMapData(int32 InstanceIndex,FVector4f & InstanceLightmapAndShadowMapUVBias) const
```

Передаёт управление GetInstanceLightMapDataInternal с аргументами InstanceIndex, InstanceLightmapAndShadowMapUVBias. Сам вызов записан как отдельная инструкция.

AST · строки 1181–1184

```
1183 Вызывает GetInstanceLightMapDataInternal(InstanceIndex, InstanceLightmapAndShadowMapUVBias)
```

<a id="sym-1387645"></a>

## FStaticMeshInstanceData::GetInstanceCustomDataValues

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1186 · function

```
void FStaticMeshInstanceData::GetInstanceCustomDataValues(int32 InstanceIndex,TArrayView<float> OutCustomData) const
```

Передаёт управление GetInstanceCustomDataInternal с аргументами InstanceIndex, OutCustomData. Сам вызов записан как отдельная инструкция.

AST · строки 1186–1189

```
1188 Вызывает GetInstanceCustomDataInternal(InstanceIndex, OutCustomData)
```

<a id="sym-1387646"></a>

## FStaticMeshInstanceData::SetInstance

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1191 · function

```
void FStaticMeshInstanceData::SetInstance(int32 InstanceIndex,const FMatrix44f & Transform,float RandomInstanceID,const FVector2D & LightmapUVBias,const FVector2D & ShadowmapUVBias)
```

AST · строки 1191–1216

```
1193 Объявляет — FVector4f Origin(Transform.M[3][0], Transform.M[3][1], Transform.M[3][2], RandomInstanceID);
1194 Вызывает SetInstanceOriginInternal(InstanceIndex, Origin)
1196 Объявляет — FVector4f InstanceTransform[3];
1197 Записывает в InstanceTransform[0] значение FVector4f(Transform.M[0][0], Transform.M[0][1], Transform.M[0][2], 0.0f)
1198 Записывает в InstanceTransform[1] значение FVector4f(Transform.M[1][0], Transform.M[1][1], Transform.M[1][2], 0.0f)
1199 Записывает в InstanceTransform[2] значение FVector4f(Transform.M[2][0], Transform.M[2][1], Transform.M[2][2], 0.0f)
1201 Если (bUseHalfFloat)
1203   Вызывает SetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1205 Иначе
1207   Вызывает SetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
1210 Вызывает SetInstanceLightMapDataInternal(InstanceIndex, FVector4f((float)LightmapUVBias.X, (float)LightmapUVBias.Y, (float)ShadowmapUVBias.X, (float)ShadowmapUVBias.Y))
1212 Цикл — for (int32 i = 0; i < NumCustomDataFloats; ++i)
1214   Вызывает SetInstanceCustomDataInternal(InstanceIndex, i, 0)
```

<a id="sym-1387647"></a>

## FStaticMeshInstanceData::SetInstance

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1218 · function

```
void FStaticMeshInstanceData::SetInstance(int32 InstanceIndex,const FMatrix44f & Transform,float RandomInstanceID)
```

AST · строки 1218–1223

```
1220 Объявляет — const FVector2D& LightmapUVBias = FVector2D::ZeroVector;
1221 Объявляет — const FVector2D& ShadowmapUVBias = FVector2D::ZeroVector;
1222 Вызывает SetInstance(InstanceIndex, Transform, RandomInstanceID, LightmapUVBias, ShadowmapUVBias)
```

<a id="sym-1387648"></a>

## FStaticMeshInstanceData::SetInstance

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1225 · function

```
void FStaticMeshInstanceData::SetInstance(int32 InstanceIndex,const FMatrix44f & Transform,const FVector2D & LightmapUVBias,const FVector2D & ShadowmapUVBias)
```

AST · строки 1225–1230

```
1227 Объявляет — float RandomInstanceID;
1228 Вызывает GetInstanceRandomID(InstanceIndex, RandomInstanceID)
1229 Вызывает SetInstance(InstanceIndex, Transform, RandomInstanceID, LightmapUVBias, ShadowmapUVBias)
```

<a id="sym-1387649"></a>

## FStaticMeshInstanceData::SetInstance

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1232 · function

```
void FStaticMeshInstanceData::SetInstance(int32 InstanceIndex,const FMatrix44f & Transform)
```

AST · строки 1232–1239

```
1234 Объявляет — const FVector2D& LightmapUVBias = FVector2D::ZeroVector;
1235 Объявляет — const FVector2D& ShadowmapUVBias = FVector2D::ZeroVector;
1236 Объявляет — float RandomInstanceID;
1237 Вызывает GetInstanceRandomID(InstanceIndex, RandomInstanceID)
1238 Вызывает SetInstance(InstanceIndex, Transform, RandomInstanceID, LightmapUVBias, ShadowmapUVBias)
```

<a id="sym-1387650"></a>

## FStaticMeshInstanceData::SetInstanceLightMapData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1241 · function

```
void FStaticMeshInstanceData::SetInstanceLightMapData(int32 InstanceIndex,const FVector2D & LightmapUVBias,const FVector2D & ShadowmapUVBias)
```

AST · строки 1241–1244

```
1243 Вызывает SetInstanceLightMapDataInternal(InstanceIndex, FVector4f((float)LightmapUVBias.X, (float)LightmapUVBias.Y, (float)ShadowmapUVBias.X, (float)ShadowmapUVBias.Y))
```

<a id="sym-1387651"></a>

## FStaticMeshInstanceData::SetInstanceCustomData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1246 · function

```
void FStaticMeshInstanceData::SetInstanceCustomData(int32 InstanceIndex,int32 Index,float CustomData)
```

Передаёт управление SetInstanceCustomDataInternal с аргументами InstanceIndex, Index, CustomData. Сам вызов записан как отдельная инструкция.

AST · строки 1246–1249

```
1248 Вызывает SetInstanceCustomDataInternal(InstanceIndex, Index, CustomData)
```

<a id="sym-1387652"></a>

## FStaticMeshInstanceData::NullifyInstance

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1251 · function

```
void FStaticMeshInstanceData::NullifyInstance(int32 InstanceIndex)
```

AST · строки 1251–1275

```
1253 Вызывает SetInstanceOriginInternal(InstanceIndex, FVector4f(0, 0, 0, 0))
1255 Объявляет — FVector4f InstanceTransform[3];
1256 Записывает в InstanceTransform[0] значение FVector4f(0, 0, 0, 0)
1257 Записывает в InstanceTransform[1] значение FVector4f(0, 0, 0, 0)
1258 Записывает в InstanceTransform[2] значение FVector4f(0, 0, 0, 0)
1260 Если (bUseHalfFloat)
1262   Вызывает SetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1264 Иначе
1266   Вызывает SetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
1269 Вызывает SetInstanceLightMapDataInternal(InstanceIndex, FVector4f(0, 0, 0, 0))
1271 Цикл — for (int32 i = 0; i < NumCustomDataFloats; ++i)
1273   Вызывает SetInstanceCustomDataInternal(InstanceIndex, i, 0)
```

<a id="sym-1387653"></a>

## FStaticMeshInstanceData::SetInstanceEditorData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1277 · function

```
void FStaticMeshInstanceData::SetInstanceEditorData(int32 InstanceIndex,FColor HitProxyColor,bool bSelected)
```

AST · строки 1277–1296

```
1279 Объявляет — FVector4f InstanceTransform[3];
1280 Если (bUseHalfFloat)
1282   Вызывает GetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1283   Записывает в InstanceTransform[0][3] значение ((float)HitProxyColor.R) + (bSelected ? 256.f : 0.0f)
1284   Записывает в InstanceTransform[1][3] значение (float)HitProxyColor.G
1285   Записывает в InstanceTransform[2][3] значение (float)HitProxyColor.B
1286   Вызывает SetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1288 Иначе
1290   Вызывает GetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
1291   Записывает в InstanceTransform[0][3] значение ((float)HitProxyColor.R) + (bSelected ? 256.f : 0.0f)
1292   Записывает в InstanceTransform[1][3] значение (float)HitProxyColor.G
1293   Записывает в InstanceTransform[2][3] значение (float)HitProxyColor.B
1294   Вызывает SetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
```

<a id="sym-1387654"></a>

## FStaticMeshInstanceData::ClearInstanceEditorData

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1298 · function

```
void FStaticMeshInstanceData::ClearInstanceEditorData(int32 InstanceIndex)
```

AST · строки 1298–1317

```
1300 Объявляет — FVector4f InstanceTransform[3];
1301 Если (bUseHalfFloat)
1303   Вызывает GetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1304   Записывает в InstanceTransform[0][3] значение 0.0f
1305   Записывает в InstanceTransform[1][3] значение 0.0f
1306   Записывает в InstanceTransform[2][3] значение 0.0f
1307   Вызывает SetInstanceTransformInternal<FFloat16>(InstanceIndex, InstanceTransform)
1309 Иначе
1311   Вызывает GetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
1312   Записывает в InstanceTransform[0][3] значение 0.0f
1313   Записывает в InstanceTransform[1][3] значение 0.0f
1314   Записывает в InstanceTransform[2][3] значение 0.0f
1315   Вызывает SetInstanceTransformInternal<float>(InstanceIndex, InstanceTransform)
```

<a id="sym-1387655"></a>

## FStaticMeshInstanceData::SwapInstance

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1319 · function

```
void FStaticMeshInstanceData::SwapInstance(int32 Index1,int32 Index2)
```

AST · строки 1319–1391

```
1321 Если (bUseHalfFloat)
1323   Объявляет — FInstanceTransformMatrix<FFloat16>* ElementData = reinterpret_cast<FInstanceTransformMatrix<FFloat16>*>(InstanceTransformDataPtr);
1324   Объявляет — uint32 CurrentSize = InstanceTransformData->Num() * InstanceTransformData->GetStride();
1325   Вызывает check((void*)((&ElementData[Index1]) + 1) <= (void*)(InstanceTransformDataPtr + CurrentSize))
1326   Вызывает check((void*)((&ElementData[Index1]) + 0) >= (void*)(InstanceTransformDataPtr))
1327   Вызывает check((void*)((&ElementData[Index2]) + 1) <= (void*)(InstanceTransformDataPtr + CurrentSize))
1328   Вызывает check((void*)((&ElementData[Index2]) + 0) >= (void*)(InstanceTransformDataPtr))
1330   Объявляет — FInstanceTransformMatrix<FFloat16> TempStore = ElementData[Index1];
1331   Записывает в ElementData[Index1] значение ElementData[Index2]
1332   Записывает в ElementData[Index2] значение TempStore
1334 Иначе
1336   Объявляет — FInstanceTransformMatrix<float>* ElementData = reinterpret_cast<FInstanceTransformMatrix<float>*>(InstanceTransformDataPtr);
1337   Объявляет — uint32 CurrentSize = InstanceTransformData->Num() * InstanceTransformData->GetStride();
1338   Вызывает check((void*)((&ElementData[Index1]) + 1) <= (void*)(InstanceTransformDataPtr + CurrentSize))
1339   Вызывает check((void*)((&ElementData[Index1]) + 0) >= (void*)(InstanceTransformDataPtr))
1340   Вызывает check((void*)((&ElementData[Index2]) + 1) <= (void*)(InstanceTransformDataPtr + CurrentSize))
1341   Вызывает check((void*)((&ElementData[Index2]) + 0) >= (void*)(InstanceTransformDataPtr))
1343   Объявляет — FInstanceTransformMatrix<float> TempStore = ElementData[Index1];
1344   Записывает в ElementData[Index1] значение ElementData[Index2]
1345   Записывает в ElementData[Index2] значение TempStore
1349 Объявляет — FVector4f* ElementData = reinterpret_cast<FVector4f*>(InstanceOriginDataPtr);
1350 Объявляет — uint32 CurrentSize = InstanceOriginData->Num() * InstanceOriginData->GetStride();
1351 Вызывает check((void*)((&ElementData[Index1]) + 1) <= (void*)(InstanceOriginDataPtr + CurrentSize))
1352 Вызывает check((void*)((&ElementData[Index1]) + 0) >= (void*)(InstanceOriginDataPtr))
1353 Вызывает check((void*)((&ElementData[Index2]) + 1) <= (void*)(InstanceOriginDataPtr + CurrentSize))
1354 Вызывает check((void*)((&ElementData[Index2]) + 0) >= (void*)(InstanceOriginDataPtr))
1356 Объявляет — FVector4f TempStore = ElementData[Index1];
1357 Записывает в ElementData[Index1] значение ElementData[Index2]
1358 Записывает в ElementData[Index2] значение TempStore
1361 Объявляет — FInstanceLightMapVector* ElementData = reinterpret_cast<FInstanceLightMapVector*>(InstanceLightmapDataPtr);
1362 Объявляет — uint32 CurrentSize = InstanceLightmapData->Num() * InstanceLightmapData->GetStride();
1363 Вызывает check((void*)((&ElementData[Index1]) + 1) <= (void*)(InstanceLightmapDataPtr + CurrentSize))
1364 Вызывает check((void*)((&ElementData[Index1]) + 0) >= (void*)(InstanceLightmapDataPtr))
1365 Вызывает check((void*)((&ElementData[Index2]) + 1) <= (void*)(InstanceLightmapDataPtr + CurrentSize))
1366 Вызывает check((void*)((&ElementData[Index2]) + 0) >= (void*)(InstanceLightmapDataPtr))
1368 Объявляет — FInstanceLightMapVector TempStore = ElementData[Index1];
1369 Записывает в ElementData[Index1] значение ElementData[Index2]
1370 Записывает в ElementData[Index2] значение TempStore
1373 Объявляет — float* ElementData = reinterpret_cast<float*>(InstanceCustomDataPtr);
1374 Объявляет — const uint32 CurrentSize = InstanceCustomData->Num() * InstanceCustomData->GetStride();
1376 Цикл — for (int32 i = 0; i < NumCustomDataFloats; ++i)
1378   Объявляет — const int32 CustomDataIndex1 = NumCustomDataFloats * Index1 + i;
1379   Объявляет — const int32 CustomDataIndex2 = NumCustomDataFloats * Index2 + i;
1381   Вызывает check((void*)((&ElementData[CustomDataIndex1]) + 1) <= (void*)(InstanceCustomDataPtr + CurrentSize))
1382   Вызывает check((void*)((&ElementData[CustomDataIndex1]) + 0) >= (void*)(InstanceCustomDataPtr))
1383   Вызывает check((void*)((&ElementData[CustomDataIndex2]) + 1) <= (void*)(InstanceCustomDataPtr + CurrentSize))
1384   Вызывает check((void*)((&ElementData[CustomDataIndex2]) + 0) >= (void*)(InstanceCustomDataPtr))
1386   Объявляет — float TempStore = ElementData[CustomDataIndex1];
1387   Записывает в ElementData[CustomDataIndex1] значение ElementData[CustomDataIndex2]
1388   Записывает в ElementData[CustomDataIndex2] значение TempStore
```

<a id="sym-1387656"></a>

## FStaticMeshInstanceData::GetNumInstances

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1393 · function

```
int32 FStaticMeshInstanceData::GetNumInstances() const
```

AST · строки 1393–1396

```
1395 Возвращает NumInstances
```

<a id="sym-1387657"></a>

## FStaticMeshInstanceData::GetNumCustomDataFloats

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1398 · function

```
int32 FStaticMeshInstanceData::GetNumCustomDataFloats() const
```

AST · строки 1398–1401

```
1400 Возвращает NumCustomDataFloats
```

<a id="sym-1387658"></a>

## FStaticMeshInstanceData::SetAllowCPUAccess

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1403 · function

```
void FStaticMeshInstanceData::SetAllowCPUAccess(bool InNeedsCPUAccess)
```

AST · строки 1403–1421

```
1405 Если (InstanceOriginData)
1407   Вызывает InstanceOriginData->GetResourceArray()->SetAllowCPUAccess(InNeedsCPUAccess)
1409 Если (InstanceLightmapData)
1411   Вызывает InstanceLightmapData->GetResourceArray()->SetAllowCPUAccess(InNeedsCPUAccess)
1413 Если (InstanceTransformData)
1415   Вызывает InstanceTransformData->GetResourceArray()->SetAllowCPUAccess(InNeedsCPUAccess)
1417 Если (InstanceCustomData)
1419   Вызывает InstanceCustomData->GetResourceArray()->SetAllowCPUAccess(InNeedsCPUAccess)
```

<a id="sym-1387659"></a>

## FStaticMeshInstanceData::GetTranslationUsesHalfs

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1423 · function

```
bool FStaticMeshInstanceData::GetTranslationUsesHalfs() const
```

AST · строки 1423–1426

```
1425 Возвращает bUseHalfFloat
```

<a id="sym-1387660"></a>

## FStaticMeshInstanceData::GetOriginResourceArray

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1428 · function

```
FResourceArrayInterface * FStaticMeshInstanceData::GetOriginResourceArray()
```

Возвращает результат InstanceOriginData->GetResourceArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1428–1431

```
1430 Возвращает InstanceOriginData->GetResourceArray()
```

<a id="sym-1387661"></a>

## FStaticMeshInstanceData::GetTransformResourceArray

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1433 · function

```
FResourceArrayInterface * FStaticMeshInstanceData::GetTransformResourceArray()
```

Возвращает результат InstanceTransformData->GetResourceArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1436

```
1435 Возвращает InstanceTransformData->GetResourceArray()
```

<a id="sym-1387662"></a>

## FStaticMeshInstanceData::GetLightMapResourceArray

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1438 · function

```
FResourceArrayInterface * FStaticMeshInstanceData::GetLightMapResourceArray()
```

Возвращает результат InstanceLightmapData->GetResourceArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1438–1441

```
1440 Возвращает InstanceLightmapData->GetResourceArray()
```

<a id="sym-1387663"></a>

## FStaticMeshInstanceData::GetCustomDataResourceArray

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1443 · function

```
FResourceArrayInterface * FStaticMeshInstanceData::GetCustomDataResourceArray()
```

Возвращает результат InstanceCustomData->GetResourceArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1443–1446

```
1445 Возвращает InstanceCustomData->GetResourceArray()
```

<a id="sym-1387664"></a>

## FStaticMeshInstanceData::GetOriginStride

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1448 · function

```
uint32 FStaticMeshInstanceData::GetOriginStride()
```

Возвращает результат InstanceOriginData->GetStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1448–1451

```
1450 Возвращает InstanceOriginData->GetStride()
```

<a id="sym-1387665"></a>

## FStaticMeshInstanceData::GetTransformStride

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1453 · function

```
uint32 FStaticMeshInstanceData::GetTransformStride()
```

Возвращает результат InstanceTransformData->GetStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1453–1456

```
1455 Возвращает InstanceTransformData->GetStride()
```

<a id="sym-1387666"></a>

## FStaticMeshInstanceData::GetLightMapStride

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1458 · function

```
uint32 FStaticMeshInstanceData::GetLightMapStride()
```

Возвращает результат InstanceLightmapData->GetStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1461

```
1460 Возвращает InstanceLightmapData->GetStride()
```

<a id="sym-1387667"></a>

## FStaticMeshInstanceData::GetCustomDataStride

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1463 · function

```
uint32 FStaticMeshInstanceData::GetCustomDataStride()
```

Возвращает результат InstanceCustomData->GetStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1463–1466

```
1465 Возвращает InstanceCustomData->GetStride()
```

<a id="sym-1387668"></a>

## FStaticMeshInstanceData::GetResourceSize

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1468 · function

```
SIZE_T FStaticMeshInstanceData::GetResourceSize() const
```

AST · строки 1468–1474

```
1470 Возвращает InstanceOriginData->GetResourceSize() + InstanceTransformData->GetResourceSize() + InstanceLightmapData->GetResourceSize() + InstanceCustomData->GetResourceSize()
```

<a id="sym-1387669"></a>

## FStaticMeshInstanceData::GetInstanceTransformInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1478 · function

```
void FStaticMeshInstanceData::GetInstanceTransformInternal(int32 InstanceIndex,FVector4f (& Transform)[3]) const
```

AST · строки 1478–1507

```
1480 Объявляет — FInstanceTransformMatrix<T>* ElementData = reinterpret_cast<FInstanceTransformMatrix<T>*>(InstanceTransformDataPtr);
1481 Объявляет — uint32 CurrentSize = InstanceTransformData->Num() * InstanceTransformData->GetStride();
1483 Если (ensure((void*)((&ElementData[InstanceIndex]) + 1) <= (void*)(InstanceTransformDataPtr + CurrentSize)) && ensure((void*)((&ElementData[InstanceIndex]) + 0) >= (void*)(InstanceTransformDataPtr)))
1486   Записывает в Transform[0][0] значение ElementData[InstanceIndex].InstanceTransform1[0]
1487   Записывает в Transform[0][1] значение ElementData[InstanceIndex].InstanceTransform1[1]
1488   Записывает в Transform[0][2] значение ElementData[InstanceIndex].InstanceTransform1[2]
1489   Записывает в Transform[0][3] значение ElementData[InstanceIndex].InstanceTransform1[3]
1491   Записывает в Transform[1][0] значение ElementData[InstanceIndex].InstanceTransform2[0]
1492   Записывает в Transform[1][1] значение ElementData[InstanceIndex].InstanceTransform2[1]
1493   Записывает в Transform[1][2] значение ElementData[InstanceIndex].InstanceTransform2[2]
1494   Записывает в Transform[1][3] значение ElementData[InstanceIndex].InstanceTransform2[3]
1496   Записывает в Transform[2][0] значение ElementData[InstanceIndex].InstanceTransform3[0]
1497   Записывает в Transform[2][1] значение ElementData[InstanceIndex].InstanceTransform3[1]
1498   Записывает в Transform[2][2] значение ElementData[InstanceIndex].InstanceTransform3[2]
1499   Записывает в Transform[2][3] значение ElementData[InstanceIndex].InstanceTransform3[3]
1501 Иначе
1503   Записывает в Transform[0] значение FVector4f(1.0f, 0.0f, 0.0f, 0.0f)
1504   Записывает в Transform[1] значение FVector4f(0.0f, 1.0f, 0.0f, 0.0f)
1505   Записывает в Transform[2] значение FVector4f(0.0f, 0.0f, 1.0f, 0.0f)
```

<a id="sym-1387670"></a>

## FStaticMeshInstanceData::GetInstanceOriginInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1509 · function

```
void FStaticMeshInstanceData::GetInstanceOriginInternal(int32 InstanceIndex,FVector4f & Origin) const
```

AST · строки 1509–1523

```
1511 Объявляет — FVector4f* ElementData = reinterpret_cast<FVector4f*>(InstanceOriginDataPtr);
1512 Объявляет — uint32 CurrentSize = InstanceOriginData->Num() * InstanceOriginData->GetStride();
1514 Если (ensure((void*)((&ElementData[InstanceIndex]) + 1) <= (void*)(InstanceOriginDataPtr + CurrentSize)) && ensure((void*)((&ElementData[InstanceIndex]) + 0) >= (void*)(InstanceOriginDataPtr)))
1517   Записывает в Origin значение ElementData[InstanceIndex]
1519 Иначе
1521   Записывает в Origin значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-1387671"></a>

## FStaticMeshInstanceData::GetInstanceLightMapDataInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1525 · function

```
void FStaticMeshInstanceData::GetInstanceLightMapDataInternal(int32 InstanceIndex,FVector4f & LightmapData) const
```

AST · строки 1525–1545

```
1527 Объявляет — FInstanceLightMapVector* ElementData = reinterpret_cast<FInstanceLightMapVector*>(InstanceLightmapDataPtr);
1528 Объявляет — uint32 CurrentSize = InstanceLightmapData->Num() * InstanceLightmapData->GetStride();
1530 Если (ensure((void*)((&ElementData[InstanceIndex]) + 1) <= (void*)(InstanceLightmapDataPtr + CurrentSize)) && ensure((void*)((&ElementData[InstanceIndex]) + 0) >= (void*)(InstanceLightmapDataPtr)))
1533   Записывает в LightmapData значение FVector4f ( float(ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[0]) / 32767.0f, float(ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[1]) / 32767.0f, float(ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[2]) / 32767.0f, float(ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[3]) / 32767.0f )
1541 Иначе
1543   Записывает в LightmapData значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-1387672"></a>

## FStaticMeshInstanceData::GetInstanceCustomDataInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1547 · function

```
void FStaticMeshInstanceData::GetInstanceCustomDataInternal(int32 InstanceIndex,TArrayView<float> OutCustomData) const
```

AST · строки 1547–1564

```
1549 Вызывает check(OutCustomData.Num() == NumCustomDataFloats)
1551 Объявляет — float* ElementData = reinterpret_cast<float*>(InstanceCustomDataPtr);
1552 Объявляет — const uint32 CurrentSize = InstanceCustomData->Num() * InstanceCustomData->GetStride();
1554 Цикл — for (int32 i = 0; i < NumCustomDataFloats; ++i)
1556   Объявляет — int32 CustomDataIndex = NumCustomDataFloats * InstanceIndex + i;
1558   Если (ensure((void*)((&ElementData[CustomDataIndex]) + 1) <= (void*)(InstanceCustomDataPtr + CurrentSize)) && ensure((void*)((&ElementData[CustomDataIndex]) + 0) >= (void*)(InstanceCustomDataPtr)))
1561     Записывает в OutCustomData[i] значение ElementData[CustomDataIndex]
```

<a id="sym-1387673"></a>

## FStaticMeshInstanceData::SetInstanceTransformInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1567 · function

```
void FStaticMeshInstanceData::SetInstanceTransformInternal(int32 InstanceIndex,FVector4f (Transform)[3]) const
```

AST · строки 1567–1590

```
1569 Объявляет — FInstanceTransformMatrix<T>* ElementData = reinterpret_cast<FInstanceTransformMatrix<T>*>(InstanceTransformDataPtr);
1570 Объявляет — uint32 CurrentSize = InstanceTransformData->Num() * InstanceTransformData->GetStride();
1572 Если (ensure((void*)((&ElementData[InstanceIndex]) + 1) <= (void*)(InstanceTransformDataPtr + CurrentSize)) && ensure((void*)((&ElementData[InstanceIndex]) + 0) >= (void*)(InstanceTransformDataPtr)))
1575   Записывает в ElementData[InstanceIndex].InstanceTransform1[0] значение Transform[0][0]
1576   Записывает в ElementData[InstanceIndex].InstanceTransform1[1] значение Transform[0][1]
1577   Записывает в ElementData[InstanceIndex].InstanceTransform1[2] значение Transform[0][2]
1578   Записывает в ElementData[InstanceIndex].InstanceTransform1[3] значение Transform[0][3]
1580   Записывает в ElementData[InstanceIndex].InstanceTransform2[0] значение Transform[1][0]
1581   Записывает в ElementData[InstanceIndex].InstanceTransform2[1] значение Transform[1][1]
1582   Записывает в ElementData[InstanceIndex].InstanceTransform2[2] значение Transform[1][2]
1583   Записывает в ElementData[InstanceIndex].InstanceTransform2[3] значение Transform[1][3]
1585   Записывает в ElementData[InstanceIndex].InstanceTransform3[0] значение Transform[2][0]
1586   Записывает в ElementData[InstanceIndex].InstanceTransform3[1] значение Transform[2][1]
1587   Записывает в ElementData[InstanceIndex].InstanceTransform3[2] значение Transform[2][2]
1588   Записывает в ElementData[InstanceIndex].InstanceTransform3[3] значение Transform[2][3]
```

<a id="sym-1387674"></a>

## FStaticMeshInstanceData::SetInstanceOriginInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1592 · function

```
void FStaticMeshInstanceData::SetInstanceOriginInternal(int32 InstanceIndex,const FVector4f & Origin) const
```

AST · строки 1592–1602

```
1594 Объявляет — FVector4f* ElementData = reinterpret_cast<FVector4f*>(InstanceOriginDataPtr);
1595 Объявляет — uint32 CurrentSize = InstanceOriginData->Num() * InstanceOriginData->GetStride();
1597 Если (ensureMsgf((void*)((&ElementData[InstanceIndex]) + 1) <= (void*)(InstanceOriginDataPtr + CurrentSize), TEXT("OOB Instance Set Under: %i, %u, %p, %p"), InstanceIndex, CurrentSize, &ElementData, InstanceOriginDataPtr) && ensureMsgf((void*)((&ElementData[InstanceIndex]) + 0) >= (void*)(InstanceOriginDataPtr), TEXT("OOB Instance Set: %i, %u, %p, %p"), InstanceIndex, CurrentSize, &ElementData, InstanceOriginDataPtr))
1600   Записывает в ElementData[InstanceIndex] значение Origin
```

<a id="sym-1387675"></a>

## FStaticMeshInstanceData::SetInstanceLightMapDataInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1604 · function

```
void FStaticMeshInstanceData::SetInstanceLightMapDataInternal(int32 InstanceIndex,const FVector4f & LightmapData) const
```

AST · строки 1604–1619

```
1606 Объявляет — FInstanceLightMapVector* ElementData = reinterpret_cast<FInstanceLightMapVector*>(InstanceLightmapDataPtr);
1607 Объявляет — uint32 CurrentSize = InstanceLightmapData->Num() * InstanceLightmapData->GetStride();
1609 Если (ensure((void*)((&ElementData[InstanceIndex]) + 1) <= (void*)(InstanceLightmapDataPtr + CurrentSize)) && ensure((void*)((&ElementData[InstanceIndex]) + 0) >= (void*)(InstanceLightmapDataPtr)))
1613   Записывает в ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[0] значение (int16)FMath::Clamp<int32>(FMath::TruncToInt(LightmapData.X * 32767.0f), MIN_int16, MAX_int16)
1614   Записывает в ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[1] значение (int16)FMath::Clamp<int32>(FMath::TruncToInt(LightmapData.Y * 32767.0f), MIN_int16, MAX_int16)
1615   Записывает в ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[2] значение (int16)FMath::Clamp<int32>(FMath::TruncToInt(LightmapData.Z * 32767.0f), MIN_int16, MAX_int16)
1616   Записывает в ElementData[InstanceIndex].InstanceLightmapAndShadowMapUVBias[3] значение (int16)FMath::Clamp<int32>(FMath::TruncToInt(LightmapData.W * 32767.0f), MIN_int16, MAX_int16)
```

<a id="sym-1387676"></a>

## FStaticMeshInstanceData::SetInstanceCustomDataInternal

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1621 · function

```
void FStaticMeshInstanceData::SetInstanceCustomDataInternal(int32 InstanceIndex,int32 DataIndex,float CustomData)
```

AST · строки 1621–1639

```
1623 Если (DataIndex >= NumCustomDataFloats)
1625   Завершает вызов без значения
1628 Объявляет — float* ElementData = reinterpret_cast<float*>(InstanceCustomDataPtr);
1629 Объявляет — const uint32 CurrentSize = InstanceCustomData->Num() * InstanceCustomData->GetStride();
1631 Объявляет — const int32 CustomDataIndex = NumCustomDataFloats * InstanceIndex + DataIndex;
1633 Если (ensure((void*)((&ElementData[CustomDataIndex]) + 1) <= (void*)(InstanceCustomDataPtr + CurrentSize)) && ensure((void*)((&ElementData[CustomDataIndex]) + 0) >= (void*)(InstanceCustomDataPtr)))
1636   Записывает в ElementData[CustomDataIndex] значение CustomData
```

<a id="sym-1387677"></a>

## FStaticMeshInstanceData::AllocateBuffers

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1641 · function

```
void FStaticMeshInstanceData::AllocateBuffers(int32 InNumInstances,EResizeBufferFlags BufferFlags=EResizeBufferFlags::None)
```

AST · строки 1641–1671

```
1643 Операция — delete InstanceOriginData
1644 Записывает в InstanceOriginDataPtr значение nullptr
1646 Операция — delete InstanceTransformData
1647 Записывает в InstanceTransformDataPtr значение nullptr
1649 Операция — delete InstanceLightmapData
1650 Записывает в InstanceLightmapDataPtr значение nullptr
1652 Операция — delete InstanceCustomData
1653 Записывает в InstanceCustomData значение nullptr
1655 Записывает в InstanceOriginData значение new TStaticMeshVertexData<FVector4f>()
1656 Вызывает InstanceOriginData->ResizeBuffer(InNumInstances, BufferFlags)
1657 Записывает в InstanceLightmapData значение new TStaticMeshVertexData<FInstanceLightMapVector>()
1658 Вызывает InstanceLightmapData->ResizeBuffer(InNumInstances, BufferFlags)
1659 Если (bUseHalfFloat)
1661   Записывает в InstanceTransformData значение new TStaticMeshVertexData<FInstanceTransformMatrix<FFloat16>>()
1663 Иначе
1665   Записывает в InstanceTransformData значение new TStaticMeshVertexData<FInstanceTransformMatrix<float>>()
1667 Вызывает InstanceTransformData->ResizeBuffer(InNumInstances, BufferFlags)
1669 Записывает в InstanceCustomData значение new TStaticMeshVertexData<float>()
1670 Вызывает InstanceCustomData->ResizeBuffer(NumCustomDataFloats * InNumInstances, BufferFlags)
```

<a id="sym-1387678"></a>

## RemapPaintedVertexColors

Source/Runtime/Engine/Public/StaticMeshResources.h, строка 1699 · prototype

```
void RemapPaintedVertexColors(const TArray<FPaintedVertex> & InPaintedVertices,const FColorVertexBuffer * InOverrideColors,const FPositionVertexBuffer & OldPositions,const FStaticMeshVertexBuffer & OldVertexBuffer,const FPositionVertexBuffer & NewPositions,const FStaticMeshVertexBuffer * OptionalVertexBuffer,TArray<FColor> & OutOverrideColors)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354195)

Комментарий исходника

```
Remaps painted vertex colors when the renderable mesh has changed.
@param InPaintedVertices - The original position and normal for each painted vertex.
@param InOverrideColors - The painted vertex colors.
@param NewPositions - Positions of the new renderable mesh on which colors are to be mapped.
@param OptionalVertexBuffer - [optional] Vertex buffer containing vertex normals for the new mesh.
@param OutOverrideColors - Will contain vertex colors for the new mesh.
```

<a id="sym-1387679"></a>

## GetStaticMeshComponentBoostPSOPrecachePriority

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 26 · prototype

```
EPSOPrecachePriority GetStaticMeshComponentBoostPSOPrecachePriority()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354278)

<a id="sym-1387680"></a>

## GetStaticMeshRayTracingWPOConfig

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 28 · prototype

```
void GetStaticMeshRayTracingWPOConfig(bool & bOutHasRayTracingRepresentation,bool & bOutDynamicRayTracingGeometry)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354284)

<a id="sym-1387681"></a>

## ShouldStaticMeshEvaluateWPOInRayTracing

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 29 · prototype

```
bool ShouldStaticMeshEvaluateWPOInRayTracing(FVector ViewCenter,const FBoxSphereBounds & Bounds)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354285)

<a id="sym-1387682"></a>

## FStaticMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 37 · prototype

```
SIZE_T FStaticMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354296)

<a id="sym-1387683"></a>

## FStaticMeshSceneProxy::FStaticMeshSceneProxy

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 40 · prototype

```
FStaticMeshSceneProxy::FStaticMeshSceneProxy(UStaticMeshComponent * Component,bool bForceLODsShareStaticLighting)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354286)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387684"></a>

## FStaticMeshSceneProxy::FStaticMeshSceneProxy

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 43 · prototype

```
FStaticMeshSceneProxy::FStaticMeshSceneProxy(const FStaticMeshSceneProxyDesc & InDesc,bool bForceLODsShareStaticLighting)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354287)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387685"></a>

## FStaticMeshSceneProxy::~FStaticMeshSceneProxy

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 45 · prototype

```
FStaticMeshSceneProxy::~FStaticMeshSceneProxy()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354292)

<a id="sym-1387686"></a>

## FStaticMeshSceneProxy::GetNumMeshBatches

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 48 · function

```
int32 FStaticMeshSceneProxy::GetNumMeshBatches() const
```

AST · строки 48–51

```
50 Возвращает 1
```

<a id="sym-1387687"></a>

## FStaticMeshSceneProxy::GetShadowMeshElement

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 54 · prototype

```
bool FStaticMeshSceneProxy::GetShadowMeshElement(int32 LODIndex,int32 BatchIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch,bool bDitheredLODTransition) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354297)

Комментарий исходника

```
Sets up a shadow FMeshBatch for a specific LOD.
```

<a id="sym-1387688"></a>

## FStaticMeshSceneProxy::GetMeshElement

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 57 · prototype

```
bool FStaticMeshSceneProxy::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354298)

Комментарий исходника

```
Sets up a FMeshBatch for a specific LOD and element.
```

<a id="sym-1387689"></a>

## FStaticMeshSceneProxy::GetRayTracingMeshElement

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 67 · prototype

```
bool FStaticMeshSceneProxy::GetRayTracingMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354299)

Комментарий исходника

```
Sets up a ray tracing FMeshBatch for a specific LOD.
```

<a id="sym-1387690"></a>

## FStaticMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 69 · prototype

```
void FStaticMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354304)

<a id="sym-1387691"></a>

## FStaticMeshSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 71 · prototype

```
void FStaticMeshSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354305)

<a id="sym-1387692"></a>

## FStaticMeshSceneProxy::GetWireframeMeshElement

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 74 · prototype

```
bool FStaticMeshSceneProxy::GetWireframeMeshElement(int32 LODIndex,int32 BatchIndex,const FMaterialRenderProxy * WireframeRenderProxy,uint8 InDepthPriorityGroup,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354306)

Комментарий исходника

```
Sets up a wireframe FMeshBatch for a specific LOD.
```

<a id="sym-1387693"></a>

## FStaticMeshSceneProxy::GetCollisionMeshElement

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 77 · prototype

```
bool FStaticMeshSceneProxy::GetCollisionMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,const FMaterialRenderProxy * RenderProxy,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354307)

Комментарий исходника

```
Sets up a collision FMeshBatch for a specific LOD and element.
```

<a id="sym-1387694"></a>

## FStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 85 · prototype

```
void FStaticMeshSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(FRHICommandListBase & RHICmdList,bool bEvaluate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354288)

<a id="sym-1387695"></a>

## FStaticMeshSceneProxy::GetCurrentFirstLODIdx_RenderThread

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 87 · function

```
uint8 FStaticMeshSceneProxy::GetCurrentFirstLODIdx_RenderThread() const
```

Возвращает результат GetCurrentFirstLODIdx_Internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetCurrentFirstLODIdx_Internal()
```

<a id="sym-1387696"></a>

## FStaticMeshSceneProxy::GetStreamingLODWantedDeficit

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 93 · prototype

```
uint8 FStaticMeshSceneProxy::GetStreamingLODWantedDeficit() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354323)

<a id="sym-1387697"></a>

## FStaticMeshSceneProxy::GetDesiredLODLevel_RenderThread

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 96 · function

```
FDesiredLODLevel FStaticMeshSceneProxy::GetDesiredLODLevel_RenderThread(const FSceneView * View) const
```

AST · строки 96–99

```
98 Возвращает FDesiredLODLevel::CreateFirst(GetCurrentFirstLODIdx_Internal())
```

<a id="sym-1387698"></a>

## FStaticMeshSceneProxy::GetLightMapCoordinateIndex

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 101 · prototype

```
int32 FStaticMeshSceneProxy::GetLightMapCoordinateIndex() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354289)

<a id="sym-1387699"></a>

## FStaticMeshSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 103 · prototype

```
bool FStaticMeshSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354290)

<a id="sym-1387700"></a>

## FStaticMeshSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 105 · prototype

```
void FStaticMeshSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & InPrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354291)

<a id="sym-1387701"></a>

## FStaticMeshSceneProxy::CanApplyStreamableRenderAssetScaleFactor

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 107 · function

```
bool FStaticMeshSceneProxy::CanApplyStreamableRenderAssetScaleFactor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-1387702"></a>

## FStaticMeshSceneProxy::SetMeshElementGeometrySource

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 111 · prototype

```
uint32 FStaticMeshSceneProxy::SetMeshElementGeometrySource(int32 LODIndex,int32 ElementIndex,bool bWireframe,bool bUseInversedIndices,bool bAllowPreCulledIndices,const FVertexFactory * VertexFactory,FMeshBatch & OutMeshElement) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354312)

<a id="sym-1387703"></a>

## FStaticMeshSceneProxy::SetMeshElementGeometrySource

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 121 · prototype

```
uint32 FStaticMeshSceneProxy::SetMeshElementGeometrySource(const FStaticMeshSection & Section,const FRawStaticIndexBuffer & IndexBuffer,const FAdditionalStaticMeshIndexBuffers * AdditionalIndexBuffers,const FVertexFactory * VertexFactory,bool bWireframe,bool bUseInversedIndices,FMeshBatch & OutMeshElement) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354311)

Комментарий исходника

```
Configures mesh batch vertex / index state. Returns the number of primitives used in the element.
```

<a id="sym-1387704"></a>

## FStaticMeshSceneProxy::SetMeshElementScreenSize

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 131 · prototype

```
void FStaticMeshSceneProxy::SetMeshElementScreenSize(int32 LODIndex,bool bDitheredLODTransition,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354313)

Комментарий исходника

```
Sets the screen size on a mesh element.
```

<a id="sym-1387705"></a>

## FStaticMeshSceneProxy::ShouldRenderBackFaces

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 134 · prototype

```
bool FStaticMeshSceneProxy::ShouldRenderBackFaces() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354314)

Комментарий исходника

```
Returns whether this mesh should render back-faces instead of front-faces - either with reversed indices or reversed cull mode
```

<a id="sym-1387706"></a>

## FStaticMeshSceneProxy::IsReversedCullingNeeded

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 137 · prototype

```
bool FStaticMeshSceneProxy::IsReversedCullingNeeded(bool bUseReversedIndices) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354315)

Комментарий исходника

```
Returns whether this mesh needs reverse culling when using reversed indices.
```

<a id="sym-1387707"></a>

## FStaticMeshSceneProxy::IsCollisionView

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 139 · prototype

```
bool FStaticMeshSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354321)

<a id="sym-1387708"></a>

## FStaticMeshSceneProxy::GetCurrentFirstLODIdx_Internal

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 142 · prototype

```
uint8 FStaticMeshSceneProxy::GetCurrentFirstLODIdx_Internal() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354322)

Комментарий исходника

```
Only call on render thread timeline
```

<a id="sym-1387709"></a>

## FStaticMeshSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 144 · prototype

```
void FStaticMeshSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354324)

<a id="sym-1387710"></a>

## FStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 149 · prototype

```
HHitProxy * FStaticMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354317)

<a id="sym-1387711"></a>

## FStaticMeshSceneProxy::CreateHitProxies

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 150 · prototype

```
HHitProxy * FStaticMeshSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354318)

<a id="sym-1387712"></a>

## FStaticMeshSceneProxy::DrawStaticElements

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 152 · prototype

```
void FStaticMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354320)

<a id="sym-1387713"></a>

## FStaticMeshSceneProxy::GetLOD

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 153 · prototype

```
int32 FStaticMeshSceneProxy::GetLOD(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354348)

<a id="sym-1387714"></a>

## FStaticMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 154 · prototype

```
FPrimitiveViewRelevance FStaticMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354337)

<a id="sym-1387715"></a>

## FStaticMeshSceneProxy::CanBeOccluded

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 155 · prototype

```
bool FStaticMeshSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354335)

<a id="sym-1387716"></a>

## FStaticMeshSceneProxy::AllowInstanceCullingOcclusionQueries

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 156 · function

```
bool FStaticMeshSceneProxy::AllowInstanceCullingOcclusionQueries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–156

```
156 Возвращает true
```

<a id="sym-1387717"></a>

## FStaticMeshSceneProxy::IsUsingDistanceCullFade

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 157 · prototype

```
bool FStaticMeshSceneProxy::IsUsingDistanceCullFade() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354336)

<a id="sym-1387718"></a>

## FStaticMeshSceneProxy::GetLightRelevance

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 158 · prototype

```
void FStaticMeshSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354338)

<a id="sym-1387719"></a>

## FStaticMeshSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 159 · prototype

```
void FStaticMeshSceneProxy::GetDistanceFieldAtlasData(const FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354339)

<a id="sym-1387720"></a>

## FStaticMeshSceneProxy::HasDistanceFieldRepresentation

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 160 · prototype

```
bool FStaticMeshSceneProxy::HasDistanceFieldRepresentation() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354340)

<a id="sym-1387721"></a>

## FStaticMeshSceneProxy::StaticMeshHasPendingStreaming

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 161 · prototype

```
bool FStaticMeshSceneProxy::StaticMeshHasPendingStreaming() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354341)

<a id="sym-1387722"></a>

## FStaticMeshSceneProxy::HasDynamicIndirectShadowCasterRepresentation

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 162 · prototype

```
bool FStaticMeshSceneProxy::HasDynamicIndirectShadowCasterRepresentation() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354342)

<a id="sym-1387723"></a>

## FStaticMeshSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 163 · function

```
uint32 FStaticMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 163–163

```
163 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1387724"></a>

## FStaticMeshSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 164 · function

```
SIZE_T FStaticMeshSceneProxy::GetAllocatedSize(void) const
```

AST · строки 164–164

```
164 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() + LODs.GetAllocatedSize() )
```

<a id="sym-1387725"></a>

## FStaticMeshSceneProxy::GetMeshDescription

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 166 · prototype

```
void FStaticMeshSceneProxy::GetMeshDescription(int32 LODIndex,TArray<FMeshBatch> & OutMeshElements) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354325)

<a id="sym-1387726"></a>

## FStaticMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 168 · prototype

```
void FStaticMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354326)

<a id="sym-1387727"></a>

## FStaticMeshSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 170 · prototype

```
const FCardRepresentationData * FStaticMeshSceneProxy::GetMeshCardRepresentation() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354327)

<a id="sym-1387728"></a>

## FStaticMeshSceneProxy::IsCullingReversedByComponent

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 172 · function

```
bool FStaticMeshSceneProxy::IsCullingReversedByComponent() const
```

AST · строки 172–172

```
172 Возвращает bReverseCulling
```

<a id="sym-1387729"></a>

## FStaticMeshSceneProxy::GetMeshPaintTextureDescriptor

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 174 · function

```
FUintVector2 FStaticMeshSceneProxy::GetMeshPaintTextureDescriptor() const
```

AST · строки 174–174

```
174 Возвращает MeshPaintTextureDescriptor
```

<a id="sym-1387730"></a>

## FStaticMeshSceneProxy::GetStaticRayTracingGeometries

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 177 · prototype

```
TArray<FRayTracingGeometry * > FStaticMeshSceneProxy::GetStaticRayTracingGeometries() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354329)

<a id="sym-1387731"></a>

## FStaticMeshSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 178 · prototype

```
void FStaticMeshSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354330)

<a id="sym-1387732"></a>

## FStaticMeshSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 179 · prototype

```
void FStaticMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354333)

<a id="sym-1387733"></a>

## FStaticMeshSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 180 · prototype

```
bool FStaticMeshSceneProxy::HasRayTracingRepresentation() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354328)

<a id="sym-1387734"></a>

## FStaticMeshSceneProxy::IsRayTracingRelevant

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 181 · function

```
bool FStaticMeshSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-1387735"></a>

## FStaticMeshSceneProxy::IsRayTracingStaticRelevant

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 182 · function

```
bool FStaticMeshSceneProxy::IsRayTracingStaticRelevant() const
```

AST · строки 182–187

```
184 Объявляет — const bool bAllowStaticLighting = IsStaticLightingAllowed();
185 Объявляет — const bool bIsStaticInstance = !bDynamicRayTracingInstances && !bDynamicRayTracingGeometry;
186 Возвращает bIsStaticInstance && !HasViewDependentDPG() && !(bAllowStaticLighting && HasStaticLighting() && !HasValidSettingsForStaticLighting())
```

<a id="sym-1387736"></a>

## FStaticMeshSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 188 · prototype

```
RayTracing::FGeometryGroupHandle FStaticMeshSceneProxy::GetRayTracingGeometryGroupHandle() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354331)

<a id="sym-1387737"></a>

## FStaticMeshSceneProxy::GetRaytracingVFAttributeData

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 189 · prototype

```
FRaytracingVFAttributeData FStaticMeshSceneProxy::GetRaytracingVFAttributeData(const FSceneView * View)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354332)

<a id="sym-1387738"></a>

## FStaticMeshSceneProxy::GetLCIs

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 192 · prototype

```
void FStaticMeshSceneProxy::GetLCIs(FLCIArray & LCIs)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354334)

<a id="sym-1387739"></a>

## FStaticMeshSceneProxy::GetPrimitiveDistance

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 195 · prototype

```
bool FStaticMeshSceneProxy::GetPrimitiveDistance(int32 LODIndex,int32 SectionIndex,const FVector & ViewOrigin,float & PrimitiveDistance) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354308)

<a id="sym-1387740"></a>

## FStaticMeshSceneProxy::GetMeshUVDensities

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 196 · prototype

```
bool FStaticMeshSceneProxy::GetMeshUVDensities(int32 LODIndex,int32 SectionIndex,FVector4 & WorldUVDensities) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354309)

<a id="sym-1387741"></a>

## FStaticMeshSceneProxy::GetMaterialTextureScales

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 197 · prototype

```
bool FStaticMeshSceneProxy::GetMaterialTextureScales(int32 LODIndex,int32 SectionIndex,const FMaterialRenderProxy * MaterialRenderProxy,FVector4f * OneOverScales,FIntVector4 * UVChannelIndices) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354310)

<a id="sym-1387742"></a>

## FStaticMeshSceneProxy::GetLightMapResolution

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 201 · function

```
int32 FStaticMeshSceneProxy::GetLightMapResolution() const
```

AST · строки 201–201

```
201 Возвращает LightMapResolution
```

<a id="sym-1387743"></a>

## FStaticMeshSceneProxy::FLODInfo::FLODInfo

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 240 · prototype

```
FStaticMeshSceneProxy::FLODInfo::FLODInfo(const FStaticMeshSceneProxyDesc & InProxyDesc,const FStaticMeshVertexFactoriesArray & InLODVertexFactories,int32 InLODIndex,int32 InClampedMinLOD,bool bLODsShareStaticLighting)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354343)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1387744"></a>

## FStaticMeshSceneProxy::FLODInfo::UsesMeshModifyingMaterials

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 242 · function

```
bool FStaticMeshSceneProxy::FLODInfo::UsesMeshModifyingMaterials() const
```

AST · строки 242–242

```
242 Возвращает bUsesMeshModifyingMaterials
```

<a id="sym-1387745"></a>

## FStaticMeshSceneProxy::FLODInfo::GetInteraction

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 245 · prototype

```
FLightInteraction FStaticMeshSceneProxy::FLODInfo::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354345)

Комментарий исходника

```
FLightCacheInterface.
```

<a id="sym-1387746"></a>

## FStaticMeshSceneProxy::FRayTracingLODInfo::FRayTracingLODInfo

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 268 · prototype

```
FStaticMeshSceneProxy::FRayTracingLODInfo::FRayTracingLODInfo(const FStaticMeshSceneProxyDesc & InProxyDesc,int32 InLODIndex)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354346)

<a id="sym-1387747"></a>

## FStaticMeshSceneProxy::GetRayTracingWPOConfig

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 284 · prototype

```
void FStaticMeshSceneProxy::GetRayTracingWPOConfig(bool & bOutHasRayTracingRepresentation,bool & bOutDynamicRayTracingGeometry) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354300)

<a id="sym-1387748"></a>

## FStaticMeshSceneProxy::ShouldEvaluateWPOInRayTracing

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 285 · prototype

```
bool FStaticMeshSceneProxy::ShouldEvaluateWPOInRayTracing(FVector ViewCenter) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354301)

<a id="sym-1387749"></a>

## FStaticMeshSceneProxy::CreateDynamicRayTracingGeometries

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 287 · prototype

```
void FStaticMeshSceneProxy::CreateDynamicRayTracingGeometries(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354302)

<a id="sym-1387750"></a>

## FStaticMeshSceneProxy::ReleaseDynamicRayTracingGeometries

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 288 · prototype

```
void FStaticMeshSceneProxy::ReleaseDynamicRayTracingGeometries()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354303)

<a id="sym-1387751"></a>

## FStaticMeshSceneProxy::GetScreenSize

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 377 · prototype

```
float FStaticMeshSceneProxy::GetScreenSize(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354347)

Комментарий исходника

```
Returns the display factor for the given LOD level

@Param LODIndex - The LOD to get the display factor for
```

<a id="sym-1387752"></a>

## FStaticMeshSceneProxy::GetLODMask

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 382 · prototype

```
FLODMask FStaticMeshSceneProxy::GetLODMask(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354349)

Комментарий исходника

```
Returns the LOD mask for a view, this is like the ordinary LOD but can return two values for dither fading
```

<a id="sym-1387753"></a>

## FStaticMeshSceneProxy::AddSpeedTreeWind

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 385 · prototype

```
void FStaticMeshSceneProxy::AddSpeedTreeWind()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354293)

<a id="sym-1387754"></a>

## FStaticMeshSceneProxy::RemoveSpeedTreeWind

Source/Runtime/Engine/Public/StaticMeshSceneProxy.h, строка 386 · prototype

```
void FStaticMeshSceneProxy::RemoveSpeedTreeWind()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354294)

<a id="sym-1387755"></a>

## FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 14 · prototype

```
FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354354)

<a id="sym-1387756"></a>

## FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 15 · prototype

```
FStaticMeshSceneProxyDesc::FStaticMeshSceneProxyDesc(const UStaticMeshComponent *)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354355)

<a id="sym-1387757"></a>

## FStaticMeshSceneProxyDesc::~FStaticMeshSceneProxyDesc

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 16 · prototype

```
FStaticMeshSceneProxyDesc::~FStaticMeshSceneProxyDesc()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354356)

<a id="sym-1387758"></a>

## FStaticMeshSceneProxyDesc::InitializeFromStaticMeshComponent

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 18 · prototype

```
void FStaticMeshSceneProxyDesc::InitializeFromStaticMeshComponent(const UStaticMeshComponent *)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354357)

<a id="sym-1387759"></a>

## FStaticMeshSceneProxyDesc::IsReverseCulling

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 97 · function

```
bool FStaticMeshSceneProxyDesc::IsReverseCulling() const
```

AST · строки 97–100

```
99 Возвращает bReverseCulling
```

<a id="sym-1387760"></a>

## FStaticMeshSceneProxyDesc::IsDisallowNanite

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 102 · function

```
bool FStaticMeshSceneProxyDesc::IsDisallowNanite() const
```

AST · строки 102–105

```
104 Возвращает bDisallowNanite
```

<a id="sym-1387761"></a>

## FStaticMeshSceneProxyDesc::IsForceDisableNanite

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 107 · function

```
bool FStaticMeshSceneProxyDesc::IsForceDisableNanite() const
```

AST · строки 107–110

```
109 Возвращает bForceDisableNanite
```

<a id="sym-1387762"></a>

## FStaticMeshSceneProxyDesc::IsForceNaniteForMasked

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 112 · function

```
bool FStaticMeshSceneProxyDesc::IsForceNaniteForMasked() const
```

AST · строки 112–115

```
114 Возвращает bForceNaniteForMasked
```

<a id="sym-1387763"></a>

## FStaticMeshSceneProxyDesc::GetForcedLodModel

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 117 · function

```
int32 FStaticMeshSceneProxyDesc::GetForcedLodModel() const
```

AST · строки 117–120

```
119 Возвращает ForcedLodModel
```

<a id="sym-1387764"></a>

## FStaticMeshSceneProxyDesc::GetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 122 · function

```
int32 FStaticMeshSceneProxyDesc::GetWorldPositionOffsetDisableDistance() const
```

AST · строки 122–125

```
124 Возвращает WorldPositionOffsetDisableDistance
```

<a id="sym-1387765"></a>

## FStaticMeshSceneProxyDesc::GetNanitePixelProgrammableDistance

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 127 · function

```
float FStaticMeshSceneProxyDesc::GetNanitePixelProgrammableDistance() const
```

AST · строки 127–130

```
129 Возвращает NanitePixelProgrammableDistance
```

<a id="sym-1387766"></a>

## FStaticMeshSceneProxyDesc::EvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 132 · function

```
bool FStaticMeshSceneProxyDesc::EvaluateWorldPositionOffsetInRayTracing() const
```

AST · строки 132–135

```
134 Возвращает bEvaluateWorldPositionOffsetInRayTracing
```

<a id="sym-1387767"></a>

## FStaticMeshSceneProxyDesc::IsDisplayNaniteFallbackMesh

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 137 · function

```
bool FStaticMeshSceneProxyDesc::IsDisplayNaniteFallbackMesh() const
```

AST · строки 137–140

```
139 Возвращает bDisplayNaniteFallbackMesh
```

<a id="sym-1387768"></a>

## FStaticMeshSceneProxyDesc::GetStaticMesh

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 142 · function

```
UStaticMesh * FStaticMeshSceneProxyDesc::GetStaticMesh() const
```

AST · строки 142–145

```
144 Возвращает StaticMesh
```

<a id="sym-1387769"></a>

## FStaticMeshSceneProxyDesc::GetLODParentPrimitive

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 147 · function

```
UObject * FStaticMeshSceneProxyDesc::GetLODParentPrimitive() const
```

AST · строки 147–150

```
149 Возвращает LODParentPrimitive
```

<a id="sym-1387770"></a>

## FStaticMeshSceneProxyDesc::GetNaniteResources

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 152 · function

```
const Nanite::FResources * FStaticMeshSceneProxyDesc::GetNaniteResources() const
```

AST · строки 152–155

```
154 Возвращает NaniteResources
```

<a id="sym-1387771"></a>

## FStaticMeshSceneProxyDesc::GetOverlayMaterial

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 157 · function

```
UMaterialInterface * FStaticMeshSceneProxyDesc::GetOverlayMaterial() const
```

AST · строки 157–160

```
159 Возвращает OverlayMaterial
```

<a id="sym-1387772"></a>

## FStaticMeshSceneProxyDesc::GetOverlayMaterialMaxDrawDistance

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 162 · function

```
float FStaticMeshSceneProxyDesc::GetOverlayMaterialMaxDrawDistance() const
```

AST · строки 162–165

```
164 Возвращает OverlayMaterialMaxDrawDistance
```

<a id="sym-1387773"></a>

## FStaticMeshSceneProxyDesc::GetStaticLightMapResolution

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 167 · function

```
int32 FStaticMeshSceneProxyDesc::GetStaticLightMapResolution() const
```

AST · строки 167–170

```
169 Возвращает StaticLightMapResolution
```

<a id="sym-1387774"></a>

## FStaticMeshSceneProxyDesc::GetObjectForPropertyColoration

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 172 · function

```
UObject * FStaticMeshSceneProxyDesc::GetObjectForPropertyColoration() const
```

AST · строки 172–175

```
174 Возвращает Component
```

<a id="sym-1387775"></a>

## FStaticMeshSceneProxyDesc::GetWireframeColor

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 177 · function

```
FColor FStaticMeshSceneProxyDesc::GetWireframeColor() const
```

AST · строки 177–180

```
179 Возвращает WireframeColor
```

<a id="sym-1387776"></a>

## FStaticMeshSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 183 · prototype

```
void FStaticMeshSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354358)

Комментарий исходника

```
Begin FPrimitiveSceneProxyDesc interface
```

<a id="sym-1387777"></a>

## FStaticMeshSceneProxyDesc::GetMaterial

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 186 · prototype

```
UMaterialInterface * FStaticMeshSceneProxyDesc::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit=false,bool bIgnoreNaniteOverrideMaterials=false) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354359)

<a id="sym-1387778"></a>

## FStaticMeshSceneProxyDesc::GetNumMaterials

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 187 · prototype

```
int32 FStaticMeshSceneProxyDesc::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354360)

<a id="sym-1387779"></a>

## FStaticMeshSceneProxyDesc::ShouldCreateMaterialCacheProxy

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 189 · prototype

```
bool FStaticMeshSceneProxyDesc::ShouldCreateMaterialCacheProxy() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354361)

<a id="sym-1387780"></a>

## FStaticMeshSceneProxyDesc::GetUStaticMeshComponent

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 191 · prototype

```
const UStaticMeshComponent * FStaticMeshSceneProxyDesc::GetUStaticMeshComponent() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354362)

<a id="sym-1387781"></a>

## FStaticMeshSceneProxyDesc::GetMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 192 · prototype

```
void FStaticMeshSceneProxyDesc::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotsOverlayMaterial) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354363)

<a id="sym-1387782"></a>

## FStaticMeshSceneProxyDesc::SetMaterialRelevance

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 194 · prototype

```
void FStaticMeshSceneProxyDesc::SetMaterialRelevance(const FMaterialRelevance & InRelevance)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354364)

<a id="sym-1387783"></a>

## FStaticMeshSceneProxyDesc::GetMaterialRelevance

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 195 · prototype

```
FMaterialRelevance FStaticMeshSceneProxyDesc::GetMaterialRelevance(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354365)

<a id="sym-1387784"></a>

## FStaticMeshSceneProxyDesc::GetMaterialRelevance

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 198 · prototype

```
FMaterialRelevance FStaticMeshSceneProxyDesc::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354366)

<a id="sym-1387785"></a>

## FStaticMeshSceneProxyDesc::GetMeshPaintTextureResource

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 200 · prototype

```
FTextureResource * FStaticMeshSceneProxyDesc::GetMeshPaintTextureResource() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354367)

<a id="sym-1387786"></a>

## FStaticMeshSceneProxyDesc::GetBodySetup

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 202 · prototype

```
UBodySetup * FStaticMeshSceneProxyDesc::GetBodySetup() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354368)

<a id="sym-1387787"></a>

## FStaticMeshSceneProxyDesc::HasValidNaniteData

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 204 · prototype

```
bool FStaticMeshSceneProxyDesc::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354369)

<a id="sym-1387788"></a>

## FStaticMeshSceneProxyDesc::ShouldCreateNaniteProxy

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 205 · prototype

```
bool FStaticMeshSceneProxyDesc::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials=nullptr) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354370)

<a id="sym-1387789"></a>

## FStaticMeshSceneProxyDesc::UseNaniteOverrideMaterials

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 206 · prototype

```
bool FStaticMeshSceneProxyDesc::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354371)

<a id="sym-1387790"></a>

## FStaticMeshSceneProxyDesc::GetNaniteAuditMaterial

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 207 · prototype

```
UMaterialInterface * FStaticMeshSceneProxyDesc::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354372)

<a id="sym-1387791"></a>

## FStaticMeshSceneProxyDesc::SetCollisionResponseToChannels

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 209 · prototype

```
void FStaticMeshSceneProxyDesc::SetCollisionResponseToChannels(const FCollisionResponseContainer & InContainer)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354373)

<a id="sym-1387792"></a>

## FStaticMeshSceneProxyDesc::GetCollisionResponseToChannels

Source/Runtime/Engine/Public/StaticMeshSceneProxyDesc.h, строка 210 · prototype

```
const FCollisionResponseContainer & FStaticMeshSceneProxyDesc::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354374)

<a id="sym-1387793"></a>

## TStaticMeshVertexData::TStaticMeshVertexData

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 22 · function

```
TStaticMeshVertexData::TStaticMeshVertexData(bool InNeedsCPUAccess=false)
```

AST · строки 22–25

```
23 Инициализирует — : Data(InNeedsCPUAccess)
24 Пустое тело функции.
```

<a id="sym-1387794"></a>

## TStaticMeshVertexData::ResizeBuffer

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 33 · function

```
void TStaticMeshVertexData::ResizeBuffer(uint32 NumVertices,EResizeBufferFlags BufferFlags=EResizeBufferFlags::None)
```

AST · строки 33–51

```
35 Если ((uint32)Data.Num() < NumVertices)
38   Если (!EnumHasAnyFlags(BufferFlags, EResizeBufferFlags::AllowSlackOnGrow))
40     Вызывает Data.Reserve(NumVertices)
43   Вызывает Data.AddUninitialized(NumVertices - Data.Num())
45 Иначе
45   Если ((uint32)Data.Num() > NumVertices)
48     Объявляет — EAllowShrinking AllowShinking = EnumHasAnyFlags(BufferFlags, EResizeBufferFlags::AllowSlackOnReduce) ? EAllowShrinking::No : EAllowShrinking::Yes;
49     Вызывает Data.RemoveAt(NumVertices, Data.Num() - NumVertices, AllowShinking)
```

<a id="sym-1387795"></a>

## TStaticMeshVertexData::Empty

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 53 · function

```
void TStaticMeshVertexData::Empty(uint32 NumVertices)
```

Передаёт управление Data.Empty с аргументами NumVertices. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Data.Empty(NumVertices)
```

<a id="sym-1387796"></a>

## TStaticMeshVertexData::IsValidIndex

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 58 · function

```
bool TStaticMeshVertexData::IsValidIndex(uint32 Index)
```

Возвращает результат Data.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Data.IsValidIndex(Index)
```

<a id="sym-1387797"></a>

## TStaticMeshVertexData::GetStride

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 66 · function

```
uint32 TStaticMeshVertexData::GetStride() const
```

Возвращает результат sizeof с аргументами VertexDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает sizeof(VertexDataType)
```

<a id="sym-1387798"></a>

## TStaticMeshVertexData::GetDataPointer

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 73 · function

```
uint8 * TStaticMeshVertexData::GetDataPointer()
```

AST · строки 73–76

```
75 Возвращает (uint8*)Data.GetData()
```

<a id="sym-1387799"></a>

## TStaticMeshVertexData::GetResourceArray

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 81 · function

```
FResourceArrayInterface * TStaticMeshVertexData::GetResourceArray()
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 81–84

```
83 Возвращает &Data
```

<a id="sym-1387800"></a>

## TStaticMeshVertexData::GetResourceArray

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 86 · function

```
const FResourceArrayInterface * TStaticMeshVertexData::GetResourceArray() const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 86–89

```
88 Возвращает &Data
```

<a id="sym-1387801"></a>

## TStaticMeshVertexData::Serialize

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 97 · function

```
void TStaticMeshVertexData::Serialize(FArchive & Ar,bool bForcePerElementSerialization=false)
```

Передаёт управление Data.FVertexResourceArray::BulkSerialize с аргументами Ar, bForcePerElementSerialization. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Data.FVertexResourceArray::BulkSerialize(Ar, bForcePerElementSerialization)
```

<a id="sym-1387802"></a>

## TStaticMeshVertexData::Assign

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 105 · function

```
void TStaticMeshVertexData::Assign(const TArray<VertexDataType> & Other)
```

AST · строки 105–112

```
107 Вызывает ResizeBuffer(Other.Num())
108 Если (Other.Num())
110   Вызывает memcpy(GetDataPointer(), &Other[0], Other.Num() * sizeof(VertexDataType))
```

<a id="sym-1387803"></a>

## TStaticMeshVertexData::GetResourceSize

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 120 · function

```
SIZE_T TStaticMeshVertexData::GetResourceSize() const
```

Возвращает результат Data.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Data.GetAllocatedSize()
```

<a id="sym-1387804"></a>

## TStaticMeshVertexData::Num

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 131 · function

```
int32 TStaticMeshVertexData::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Data.Num()
```

<a id="sym-1387805"></a>

## TStaticMeshVertexData::GetAllowCPUAccess

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 136 · function

```
bool TStaticMeshVertexData::GetAllowCPUAccess() const
```

Возвращает результат Data.GetAllowCPUAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Data.GetAllowCPUAccess()
```

<a id="sym-1387806"></a>

## TStaticMeshVertexData::OverrideFreezeSizeAndAlignment

Source/Runtime/Engine/Public/StaticMeshVertexData.h, строка 141 · function

```
void TStaticMeshVertexData::OverrideFreezeSizeAndAlignment(int64 & Size,int32 & Alignment) const
```

AST · строки 141–144

```
143 Записывает в Size значение sizeof(*this)
```

<a id="sym-1387807"></a>

## FStaticParameterBase::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 27 · prototype

```
FStaticParameterBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387808"></a>

## FStaticParameterBase::FStaticParameterBase

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 38 · function

```
FStaticParameterBase::FStaticParameterBase()
```

AST · строки 38–41

```
38 Инициализирует — : bOverride(false), ExpressionGUID(0, 0, 0, 0)
41 Пустое тело функции.
```

<a id="sym-1387809"></a>

## FStaticParameterBase::FStaticParameterBase

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 43 · function

```
FStaticParameterBase::FStaticParameterBase(const FMaterialParameterInfo & InInfo,bool InOverride,FGuid InGuid)
```

AST · строки 43–47

```
43 Инициализирует — : ParameterInfo(InInfo), bOverride(InOverride), ExpressionGUID(InGuid)
47 Пустое тело функции.
```

<a id="sym-1387810"></a>

## FStaticParameterBase::IsOverride

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 49 · function

```
bool FStaticParameterBase::IsOverride() const
```

AST · строки 49–49

```
49 Возвращает bOverride
```

<a id="sym-1387811"></a>

## operator <<

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 51 · function

```
FArchive & operator <<(FArchive & Ar,FStaticParameterBase & P)
```

Границы Ctags · строки 51–57

```
54 Вызывает check(false)
56 Возвращает Ar
```

<a id="sym-1387812"></a>

## FStaticParameterBase::operator ==

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 59 · function

```
bool FStaticParameterBase::operator ==(const FStaticParameterBase & Reference) const
```

AST · строки 59–62

```
61 Возвращает ParameterInfo == Reference.ParameterInfo && bOverride == Reference.bOverride && ExpressionGUID == Reference.ExpressionGUID
```

<a id="sym-1387813"></a>

## FStaticParameterBase::SerializeBase

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 64 · function

```
void FStaticParameterBase::SerializeBase(FArchive & Ar)
```

AST · строки 64–69

```
66 Операция — Ar << ParameterInfo
67 Операция — Ar << bOverride
68 Операция — Ar << ExpressionGUID
```

<a id="sym-1387814"></a>

## FStaticParameterBase::UpdateHash

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 72 · function

```
void FStaticParameterBase::UpdateHash(THasher & HashState) const
```

AST · строки 72–79

```
74 Объявляет — const FString ParameterName = ParameterInfo.ToString();
75 Вызывает HashState.Update((const uint8*)*ParameterName, ParameterName.Len() * sizeof(TCHAR))
76 Вызывает HashState.Update((const uint8*)&ExpressionGUID, sizeof(ExpressionGUID))
77 Объявляет — uint8 Override = bOverride;
78 Вызывает HashState.Update((const uint8*)&Override, sizeof(Override))
```

<a id="sym-1387815"></a>

## FStaticParameterBase::AppendKeyString

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 81 · prototype

```
void FStaticParameterBase::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337672)

<a id="sym-1387816"></a>

## FStaticParameterBase::Append

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 82 · prototype

```
void FStaticParameterBase::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337673)

<a id="sym-1387817"></a>

## FStaticSwitchParameter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 92 · prototype

```
FStaticSwitchParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387818"></a>

## FStaticSwitchParameter::FStaticSwitchParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 97 · function

```
FStaticSwitchParameter::FStaticSwitchParameter()
```

AST · строки 97–100

```
97 Инициализирует — : FStaticParameterBase(), Value(false)
100 Пустое тело функции.
```

<a id="sym-1387819"></a>

## FStaticSwitchParameter::FStaticSwitchParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 102 · function

```
FStaticSwitchParameter::FStaticSwitchParameter(const FMaterialParameterInfo & InInfo,bool InValue,bool InOverride,FGuid InGuid)
```

AST · строки 102–105

```
102 Инициализирует — : FStaticParameterBase(InInfo, InOverride, InGuid), Value(InValue)
105 Пустое тело функции.
```

<a id="sym-1387820"></a>

## FStaticSwitchParameter::operator ==

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 107 · function

```
bool FStaticSwitchParameter::operator ==(const FStaticSwitchParameter & Reference) const
```

AST · строки 107–110

```
109 Возвращает FStaticParameterBase::operator==(Reference) && Value == Reference.Value
```

<a id="sym-1387821"></a>

## operator <<

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 112 · function

```
FArchive & operator <<(FArchive & Ar,FStaticSwitchParameter & P)
```

Границы Ctags · строки 112–125

```
114 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
115 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MaterialAttributeLayerParameters)
117   Операция — Ar << P.ParameterInfo.Name
119 Иначе
121   Операция — Ar << P.ParameterInfo
123 Операция — Ar << P.Value << P.bOverride << P.ExpressionGUID
124 Возвращает Ar
```

<a id="sym-1387822"></a>

## FStaticSwitchParameter::UpdateHash

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 127 · function

```
void FStaticSwitchParameter::UpdateHash(FXxHash64Builder & HashState) const
```

AST · строки 127–132

```
129 Вызывает FStaticParameterBase::UpdateHash(HashState)
130 Объявляет — uint8 HashValue = Value;
131 Вызывает HashState.Update((const uint8*)&HashValue, sizeof(HashValue))
```

<a id="sym-1387823"></a>

## FStaticSwitchParameter::AppendKeyString

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 134 · prototype

```
void FStaticSwitchParameter::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337674)

<a id="sym-1387824"></a>

## FStaticSwitchParameter::Append

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 135 · prototype

```
void FStaticSwitchParameter::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337675)

<a id="sym-1387825"></a>

## FStaticSwitchParameter::GetValue

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 137 · function

```
void FStaticSwitchParameter::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 137–143

```
139 Записывает в OutResult.Value значение Value
140 Ветка препроцессора — #if WITH_EDITORONLY_DATA
141   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1387826"></a>

## FStaticSwitchParameter::IsValid

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 145 · function

```
bool FStaticSwitchParameter::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–145

```
145 Возвращает true
```

<a id="sym-1387827"></a>

## FStaticComponentMaskParameter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 154 · prototype

```
FStaticComponentMaskParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387828"></a>

## FStaticComponentMaskParameter::FStaticComponentMaskParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 168 · function

```
FStaticComponentMaskParameter::FStaticComponentMaskParameter()
```

AST · строки 168–174

```
168 Инициализирует — : FStaticParameterBase(), R(false), G(false), B(false), A(false)
174 Пустое тело функции.
```

<a id="sym-1387829"></a>

## FStaticComponentMaskParameter::FStaticComponentMaskParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 176 · function

```
FStaticComponentMaskParameter::FStaticComponentMaskParameter(const FMaterialParameterInfo & InInfo,bool InR,bool InG,bool InB,bool InA,bool InOverride,FGuid InGuid)
```

AST · строки 176–182

```
176 Инициализирует — : FStaticParameterBase(InInfo, InOverride, InGuid), R(InR), G(InG), B(InB), A(InA)
182 Пустое тело функции.
```

<a id="sym-1387830"></a>

## FStaticComponentMaskParameter::operator ==

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 184 · function

```
bool FStaticComponentMaskParameter::operator ==(const FStaticComponentMaskParameter & Reference) const
```

AST · строки 184–187

```
186 Возвращает FStaticParameterBase::operator==(Reference) && R == Reference.R && G == Reference.G && B == Reference.B && A == Reference.A
```

<a id="sym-1387831"></a>

## operator <<

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 189 · function

```
FArchive & operator <<(FArchive & Ar,FStaticComponentMaskParameter & P)
```

Границы Ctags · строки 189–202

```
191 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
192 Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MaterialAttributeLayerParameters)
194   Операция — Ar << P.ParameterInfo.Name
196 Иначе
198   Операция — Ar << P.ParameterInfo
200 Операция — Ar << P.R << P.G << P.B << P.A << P.bOverride << P.ExpressionGUID
201 Возвращает Ar
```

<a id="sym-1387832"></a>

## FStaticComponentMaskParameter::UpdateHash

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 205 · function

```
void FStaticComponentMaskParameter::UpdateHash(FSHA1 & HashState) const
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1387833"></a>

## FStaticComponentMaskParameter::UpdateHash

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 207 · function

```
void FStaticComponentMaskParameter::UpdateHash(FXxHash64Builder & HashState) const
```

AST · строки 207–216

```
209 Вызывает FStaticParameterBase::UpdateHash(HashState)
210 Объявляет — uint8 Values[4];
211 Записывает в Values[0] значение R
212 Записывает в Values[1] значение G
213 Записывает в Values[2] значение B
214 Записывает в Values[3] значение A
215 Вызывает HashState.Update((const uint8*)&Values, sizeof(Values))
```

<a id="sym-1387834"></a>

## FStaticComponentMaskParameter::AppendKeyString

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 218 · prototype

```
void FStaticComponentMaskParameter::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337676)

<a id="sym-1387835"></a>

## FStaticComponentMaskParameter::Append

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 219 · prototype

```
void FStaticComponentMaskParameter::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337677)

<a id="sym-1387836"></a>

## FStaticComponentMaskParameter::GetValue

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 221 · function

```
void FStaticComponentMaskParameter::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 221–227

```
223 Записывает в OutResult.Value значение FMaterialParameterValue(R, G, B, A)
224 Ветка препроцессора — #if WITH_EDITORONLY_DATA
225   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1387837"></a>

## FStaticComponentMaskParameter::IsValid

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 229 · function

```
bool FStaticComponentMaskParameter::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–229

```
229 Возвращает true
```

<a id="sym-1387838"></a>

## FStaticTerrainLayerWeightParameter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 240 · prototype

```
FStaticTerrainLayerWeightParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387839"></a>

## FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 244 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387840"></a>

## FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 245 · prototype

```
FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter(const FStaticTerrainLayerWeightParameter &)
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387841"></a>

## FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 246 · prototype

```
FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter(FStaticTerrainLayerWeightParameter &&)
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387842"></a>

## FStaticTerrainLayerWeightParameter::operator =

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 247 · prototype

```
FStaticTerrainLayerWeightParameter & FStaticTerrainLayerWeightParameter::operator =(const FStaticTerrainLayerWeightParameter &)
```

Явное объявление · строки 247–247

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1387843"></a>

## FStaticTerrainLayerWeightParameter::operator =

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 248 · prototype

```
FStaticTerrainLayerWeightParameter & FStaticTerrainLayerWeightParameter::operator =(FStaticTerrainLayerWeightParameter &&)
```

Явное объявление · строки 248–248

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1387844"></a>

## FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 278 · function

```
FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter(const FName & InName,int32 InWeightmapIndex,bool InWeightBasedBlend)
```

AST · строки 278–281

```
279 Инициализирует — : LayerName(InName) , WeightmapIndex(InWeightmapIndex)
281 Пустое тело функции.
```

<a id="sym-1387845"></a>

## FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 284 · function

```
FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter(const FName & InName,int32 InWeightmapIndex,bool InWeightBasedBlend,bool InIsRepeatedLayer)
```

AST · строки 284–288

```
285 Инициализирует — : LayerName(InName) , WeightmapIndex(InWeightmapIndex)
287 Пустое тело функции.
```

<a id="sym-1387846"></a>

## FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 290 · function

```
FStaticTerrainLayerWeightParameter::FStaticTerrainLayerWeightParameter(const FName & InName,int32 InWeightmapIndex)
```

AST · строки 290–293

```
291 Инициализирует — : LayerName(InName) , WeightmapIndex(InWeightmapIndex)
293 Пустое тело функции.
```

<a id="sym-1387847"></a>

## FStaticTerrainLayerWeightParameter::operator ==

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 295 · function

```
bool FStaticTerrainLayerWeightParameter::operator ==(const FStaticTerrainLayerWeightParameter & Reference) const
```

AST · строки 295–298

```
297 Возвращает LayerName == Reference.LayerName && WeightmapIndex == Reference.WeightmapIndex
```

<a id="sym-1387848"></a>

## operator <<

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 300 · function

```
FArchive & operator <<(FArchive & Ar,FStaticTerrainLayerWeightParameter & P)
```

Границы Ctags с фрагментами · строки 300–343

```
302 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar.UsingCustomVersion(FRenderingObjectVersion::GUID);
304 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
306 Ветка препроцессора — #if WITH_EDITORONLY_DATA
307   Если (Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MaterialAttributeLayerParameters)
309     Операция — Ar << P.LayerName
311   Иначе
311     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::TerrainLayerWeightsAreNotParameters)
313       Операция — Ar << P.ParameterInfo_DEPRECATED
314       Записывает в P.LayerName значение P.ParameterInfo_DEPRECATED.Name
316   Фрагмент с неоднозначным синтаксисом — else
319 Операция — Ar << P.LayerName
322 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::StaticParameterTerrainLayerWeightBlendType)
326   Объявляет — bool bDummyWeightBasedBlend = false;
327   Операция — Ar << bDummyWeightBasedBlend
330 Операция — Ar << P.WeightmapIndex
331 Ветка препроцессора — #if WITH_EDITORONLY_DATA
332   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::TerrainLayerWeightsAreNotParameters)
334     Операция — Ar << P.bOverride_DEPRECATED
337     Объявляет — FGuid DummyExpressionGUID_DEPRECATED;
338     Операция — Ar << DummyExpressionGUID_DEPRECATED
341 Возвращает Ar
342 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1387849"></a>

## FStaticTerrainLayerWeightParameter::UpdateHash

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 346 · function

```
void FStaticTerrainLayerWeightParameter::UpdateHash(FSHA1 & HashState) const
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1387850"></a>

## FStaticTerrainLayerWeightParameter::UpdateHash

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 348 · function

```
void FStaticTerrainLayerWeightParameter::UpdateHash(FXxHash64Builder & HashState) const
```

AST · строки 348–353

```
350 Объявляет — const FString LayerNameString = LayerName.ToString();
351 Вызывает HashState.Update((const uint8*)*LayerNameString, LayerNameString.Len() * sizeof(TCHAR))
352 Вызывает HashState.Update((const uint8*)&WeightmapIndex, sizeof(WeightmapIndex))
```

<a id="sym-1387851"></a>

## FStaticTerrainLayerWeightParameter::AppendKeyString

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 354 · prototype

```
void FStaticTerrainLayerWeightParameter::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337678)

<a id="sym-1387852"></a>

## FStaticTerrainLayerWeightParameter::Append

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 355 · prototype

```
void FStaticTerrainLayerWeightParameter::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337679)

<a id="sym-1387853"></a>

## FStaticMaterialLayersParameter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 362 · prototype

```
FStaticMaterialLayersParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387854"></a>

## FStaticMaterialLayersParameter::operator <<

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 369 · function

```
FArchive & FStaticMaterialLayersParameter::operator <<(FArchive & Ar,ID & P)
```

Границы Ctags · строки 369–374

```
371 Вызывает P.ParameterID.SerializeBase(Ar)
372 Вызывает P.Functions.SerializeForDDC(Ar)
373 Возвращает Ar
```

<a id="sym-1387855"></a>

## operator <<

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 382 · function

```
FArchive & operator <<(FArchive & Ar,FStaticMaterialLayersParameter & P)
```

Границы Ctags · строки 382–391

```
384 Операция — Ar << P.ParameterInfo << P.bOverride << P.ExpressionGUID
385 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
386 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::MaterialLayersParameterSerializationRefactor)
388   Вызывает P.Value.SerializeLegacy(Ar)
390 Возвращает Ar
```

<a id="sym-1387856"></a>

## FStaticParameterSetRuntimeData::FStaticParameterSetRuntimeData

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 400 · function

```
FStaticParameterSetRuntimeData::FStaticParameterSetRuntimeData()
```

AST · строки 400–400

```
400 Инициализирует — : bHasMaterialLayers(false)
400 Пустое тело функции.
```

<a id="sym-1387857"></a>

## FStaticParameterSetRuntimeData::FStaticParameterSetRuntimeData

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 401 · prototype

```
FStaticParameterSetRuntimeData::FStaticParameterSetRuntimeData(const FStaticParameterSetRuntimeData & Rhs)
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387858"></a>

## FStaticParameterSetRuntimeData::FStaticParameterSetRuntimeData

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 402 · prototype

```
FStaticParameterSetRuntimeData::FStaticParameterSetRuntimeData(const FStaticParameterSet & Rhs)
```

Явное объявление · строки 402–402

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1387859"></a>

## FStaticParameterSetRuntimeData::operator =

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 403 · prototype

```
FStaticParameterSetRuntimeData & FStaticParameterSetRuntimeData::operator =(const FStaticParameterSetRuntimeData & Rhs)
```

Явное объявление · строки 403–403

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1387860"></a>

## FStaticParameterSetRuntimeData::operator =

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 404 · prototype

```
FStaticParameterSetRuntimeData & FStaticParameterSetRuntimeData::operator =(const FStaticParameterSet & Rhs)
```

Явное объявление · строки 404–404

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1387861"></a>

## FStaticParameterSetRuntimeData::Empty

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 417 · function

```
void FStaticParameterSetRuntimeData::Empty()
```

AST · строки 417–422

```
419 Вызывает StaticSwitchParameters.Empty()
420 Вызывает MaterialLayers.Empty()
421 Записывает в bHasMaterialLayers значение false
```

<a id="sym-1387862"></a>

## FStaticParameterSetRuntimeData::IsEmpty

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 424 · function

```
bool FStaticParameterSetRuntimeData::IsEmpty() const
```

AST · строки 424–427

```
426 Возвращает StaticSwitchParameters.Num() == 0 && !bHasMaterialLayers
```

<a id="sym-1387863"></a>

## FStaticParameterSetEditorOnlyData::Empty

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 452 · function

```
void FStaticParameterSetEditorOnlyData::Empty()
```

AST · строки 452–457

```
454 Вызывает StaticComponentMaskParameters.Empty()
455 Вызывает TerrainLayerWeightParameters.Empty()
456 Вызывает MaterialLayers.Empty()
```

<a id="sym-1387864"></a>

## FStaticParameterSetEditorOnlyData::IsEmpty

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 459 · function

```
bool FStaticParameterSetEditorOnlyData::IsEmpty() const
```

AST · строки 459–462

```
461 Возвращает StaticComponentMaskParameters.Num() == 0 && TerrainLayerWeightParameters.Num() == 0
```

<a id="sym-1387865"></a>

## FStaticParameterSet::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 470 · prototype

```
FStaticParameterSet::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1387866"></a>

## FStaticParameterSet::FStaticParameterSet

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 477 · prototype

```
FStaticParameterSet::FStaticParameterSet()
```

Явное объявление · строки 477–477

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387867"></a>

## FStaticParameterSet::FStaticParameterSet

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 478 · prototype

```
FStaticParameterSet::FStaticParameterSet(const FStaticParameterSet & InValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337680)

<a id="sym-1387868"></a>

## FStaticParameterSet::FStaticParameterSet

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 479 · prototype

```
FStaticParameterSet::FStaticParameterSet(const FStaticParameterSetRuntimeData &)
```

Явное объявление · строки 479–479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1387869"></a>

## FStaticParameterSet::operator =

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 481 · prototype

```
FStaticParameterSet & FStaticParameterSet::operator =(const FStaticParameterSet & InValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337681)

<a id="sym-1387870"></a>

## FStaticParameterSet::operator =

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 482 · prototype

```
FStaticParameterSet & FStaticParameterSet::operator =(const FStaticParameterSetRuntimeData & InValue)
```

Явное объявление · строки 482–482

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1387871"></a>

## FStaticParameterSet::GetRuntime

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 484 · function

```
FStaticParameterSetRuntimeData & FStaticParameterSet::GetRuntime()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 484–484

```
484 Возвращает *this
```

<a id="sym-1387872"></a>

## FStaticParameterSet::GetRuntime

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 485 · function

```
const FStaticParameterSetRuntimeData & FStaticParameterSet::GetRuntime() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 485–485

```
485 Возвращает *this
```

<a id="sym-1387873"></a>

## FStaticParameterSet::IsEmpty

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 492 · function

```
bool FStaticParameterSet::IsEmpty() const
```

AST · строки 492–499

```
494 Если (!FStaticParameterSetRuntimeData::IsEmpty())
494   Возвращает false
495 Ветка препроцессора — #if WITH_EDITOR
496   Если (!EditorOnly.IsEmpty())
496     Возвращает false
498 Возвращает true
```

<a id="sym-1387874"></a>

## FStaticParameterSet::Empty

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 501 · function

```
void FStaticParameterSet::Empty()
```

AST · строки 501–509

```
503 Вызывает FStaticParameterSetRuntimeData::Empty()
504 Ветка препроцессора — #if WITH_EDITOR
505   Вызывает EditorOnly.Empty()
508 Вызывает check(IsEmpty())
```

<a id="sym-1387875"></a>

## FStaticParameterSet::GetMaterialLayers

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 511 · prototype

```
bool FStaticParameterSet::GetMaterialLayers(FMaterialLayersFunctions & OutMaterialLayers) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337686)

<a id="sym-1387876"></a>

## FStaticParameterSet::SerializeLegacy

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 514 · prototype

```
void FStaticParameterSet::SerializeLegacy(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337683)

<a id="sym-1387877"></a>

## FStaticParameterSet::UpdateLegacyTerrainLayerWeightData

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 515 · prototype

```
void FStaticParameterSet::UpdateLegacyTerrainLayerWeightData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337684)

<a id="sym-1387878"></a>

## FStaticParameterSet::UpdateLegacyMaterialLayersData

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 516 · prototype

```
void FStaticParameterSet::UpdateLegacyMaterialLayersData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337685)

<a id="sym-1387879"></a>

## FStaticParameterSet::Validate

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 518 · prototype

```
void FStaticParameterSet::Validate(const FStaticParameterSetRuntimeData & Runtime,const FStaticParameterSetEditorOnlyData & EditorOnly)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337687)

<a id="sym-1387880"></a>

## FStaticParameterSet::Validate

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 519 · function

```
void FStaticParameterSet::Validate()
```

AST · строки 519–522

```
521 Вызывает Validate(GetRuntime(), EditorOnly)
```

<a id="sym-1387881"></a>

## FStaticParameterSet::PostSerialize

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 525 · prototype

```
void FStaticParameterSet::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337682)

<a id="sym-1387882"></a>

## FStaticParameterSet::operator ==

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 533 · prototype

```
bool FStaticParameterSet::operator ==(const FStaticParameterSet & ReferenceSet) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337688)

Комментарий исходника

```
Tests this set against another for equality

@param ReferenceSet	The set to compare against
@return				true if the sets are equal
```

<a id="sym-1387883"></a>

## FStaticParameterSet::operator !=

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 535 · function

```
bool FStaticParameterSet::operator !=(const FStaticParameterSet & ReferenceSet) const
```

AST · строки 535–538

```
537 Возвращает !(*this == ReferenceSet)
```

<a id="sym-1387884"></a>

## FStaticParameterSet::Equivalent

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 540 · prototype

```
bool FStaticParameterSet::Equivalent(const FStaticParameterSet & ReferenceSet) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337693)

<a id="sym-1387885"></a>

## FStaticParameterSet::SetParameterValue

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 543 · prototype

```
void FStaticParameterSet::SetParameterValue(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags=EMaterialSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337694)

<a id="sym-1387886"></a>

## FStaticParameterSet::AddParametersOfType

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 544 · prototype

```
void FStaticParameterSet::AddParametersOfType(EMaterialParameterType Type,const TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & Values)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337695)

<a id="sym-1387887"></a>

## FStaticParameterSet::SortForEquivalent

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 564 · prototype

```
void FStaticParameterSet::SortForEquivalent()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337689)

<a id="sym-1387888"></a>

## FStaticParameterSet::SetStaticSwitchParameterValue

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 567 · prototype

```
void FStaticParameterSet::SetStaticSwitchParameterValue(const FMaterialParameterInfo & ParameterInfo,const FGuid & ExpressionGuid,bool Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337696)

<a id="sym-1387889"></a>

## FStaticParameterSet::SetStaticComponentMaskParameterValue

Source/Runtime/Engine/Public/StaticParameterSet.h, строка 568 · prototype

```
void FStaticParameterSet::SetStaticComponentMaskParameterValue(const FMaterialParameterInfo & ParameterInfo,const FGuid & ExpressionGuid,bool R,bool G,bool B,bool A)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337697)

<a id="sym-1387890"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStereoLayerFlags,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1387891"></a>

## FStereoLayerAdditionalFlagsManager::Get

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 44 · prototype

```
TSharedPtr<FStereoLayerAdditionalFlagsManager> FStereoLayerAdditionalFlagsManager::Get()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354438)

Комментарий исходника

```
Returns instance of this class. If it doesn't exist yet, it creates one and collects all the flags.
```

<a id="sym-1387892"></a>

## FStereoLayerAdditionalFlagsManager::CollectFlags

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 47 · prototype

```
void FStereoLayerAdditionalFlagsManager::CollectFlags(TSet<FName> & OutFlags)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354440)

Комментарий исходника

```
Collect all flags to use in StereoLayerComponents.
```

<a id="sym-1387893"></a>

## FStereoLayerAdditionalFlagsManager::Destroy

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 50 · prototype

```
void FStereoLayerAdditionalFlagsManager::Destroy()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354439)

Комментарий исходника

```
Destroys manager when a game or PIE session is ending.
```

<a id="sym-1387894"></a>

## FStereoLayerAdditionalFlagsManager::GetFlagValue

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 53 · prototype

```
uint32 FStereoLayerAdditionalFlagsManager::GetFlagValue(const FName Flag) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354443)

Комментарий исходника

```
Returns the value of the flag if it has been found, 0 otherwise.
```

<a id="sym-1387895"></a>

## FStereoLayerAdditionalFlagsManager::FStereoLayerAdditionalFlagsManager

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 56 · function

```
FStereoLayerAdditionalFlagsManager::FStereoLayerAdditionalFlagsManager()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1387896"></a>

## FStereoLayerAdditionalFlagsManager::CreateRuntimeFlagsMap

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 59 · prototype

```
void FStereoLayerAdditionalFlagsManager::CreateRuntimeFlagsMap()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354442)

Комментарий исходника

```
Create runtime mapping between flag names and values.
```

<a id="sym-1387897"></a>

## FStereoLayerAdditionalFlagsManager::CollectFlags

Source/Runtime/Engine/Public/StereoLayerAdditionalFlagsManager.h, строка 62 · prototype

```
void FStereoLayerAdditionalFlagsManager::CollectFlags()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354441)

Комментарий исходника

```
Parameterless private function to collect flags and store them in the UniqueFlags.
```

<a id="sym-1387898"></a>

## FStereoLayerVS::ShouldCompilePermutation

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 23 · function

```
bool FStereoLayerVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1387899"></a>

## FStereoLayerVS::FStereoLayerVS

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 25 · function

```
FStereoLayerVS::FStereoLayerVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 25–32

```
25 Инициализирует — : FGlobalShader(Initializer)
28 Вызывает InQuadAdjust.Bind(Initializer.ParameterMap, TEXT("InQuadAdjust"))
29 Вызывает InUVAdjust.Bind(Initializer.ParameterMap, TEXT("InUVAdjust"))
30 Вызывает InViewProjection.Bind(Initializer.ParameterMap, TEXT("InViewProjection"))
31 Вызывает InWorld.Bind(Initializer.ParameterMap, TEXT("InWorld"))
```

<a id="sym-1387900"></a>

## FStereoLayerVS::FStereoLayerVS

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 33 · function

```
FStereoLayerVS::FStereoLayerVS()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1387901"></a>

## FStereoLayerVS::SetParameters

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 35 · function

```
void FStereoLayerVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FVector2D QuadSize,FBox2D UVRect,const FMatrix & ViewProjection,const FMatrix & World)
```

AST · строки 35–61

```
37 Если (InQuadAdjust.IsBound())
39   Вызывает SetShaderValue(BatchedParameters, InQuadAdjust, FVector2f(QuadSize))
42 Если (InUVAdjust.IsBound())
44   Объявляет — FVector4f UVAdjust;
45   Записывает в UVAdjust.X значение static_cast<float>(UVRect.Min.X)
46   Записывает в UVAdjust.Y значение static_cast<float>(UVRect.Min.Y)
47   Записывает в UVAdjust.Z значение static_cast<float>(UVRect.Max.X - UVRect.Min.X)
48   Записывает в UVAdjust.W значение static_cast<float>(UVRect.Max.Y - UVRect.Min.Y)
49   Вызывает SetShaderValue(BatchedParameters, InUVAdjust, UVAdjust)
52 Если (InViewProjection.IsBound())
54   Вызывает SetShaderValue(BatchedParameters, InViewProjection, (FMatrix44f)ViewProjection)
57 Если (InWorld.IsBound())
59   Вызывает SetShaderValue(BatchedParameters, InWorld, (FMatrix44f)World)
```

<a id="sym-1387902"></a>

## FStereoLayerVS::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 64 · prototype

```
FStereoLayerVS::LAYOUT_FIELD(FShaderParameter,InQuadAdjust)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387903"></a>

## FStereoLayerVS::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 65 · prototype

```
FStereoLayerVS::LAYOUT_FIELD(FShaderParameter,InUVAdjust)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387904"></a>

## FStereoLayerVS::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 66 · prototype

```
FStereoLayerVS::LAYOUT_FIELD(FShaderParameter,InViewProjection)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387905"></a>

## FStereoLayerVS::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 67 · prototype

```
FStereoLayerVS::LAYOUT_FIELD(FShaderParameter,InWorld)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387906"></a>

## FStereoLayerPS_Base::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 72 · prototype

```
FStereoLayerPS_Base::DECLARE_TYPE_LAYOUT(FStereoLayerPS_Base,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1387907"></a>

## FStereoLayerPS_Base::ShouldCompilePermutation

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 75 · function

```
bool FStereoLayerPS_Base::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-1387908"></a>

## FStereoLayerPS_Base::SetParameters

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 77 · function

```
void FStereoLayerPS_Base::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,FRHISamplerState * SamplerStateRHI,FRHITexture * TextureRHI,bool bIsOpaque)
```

AST · строки 77–86

```
79 Вызывает SetTextureParameter(BatchedParameters, InTexture, InTextureSampler, SamplerStateRHI, TextureRHI)
81 Если (InIsOpaque.IsBound())
83   Объявляет — const float OpaqueVal = bIsOpaque ? 1.0 : 0.0;
84   Вызывает SetShaderValue(BatchedParameters, InIsOpaque, OpaqueVal)
```

<a id="sym-1387909"></a>

## FStereoLayerPS_Base::FStereoLayerPS_Base

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 89 · function

```
FStereoLayerPS_Base::FStereoLayerPS_Base(const ShaderMetaType::CompiledShaderInitializerType & Initializer,const TCHAR * TextureParamName)
```

AST · строки 89–95

```
89 Инициализирует — : FGlobalShader(Initializer)
92 Вызывает InTexture.Bind(Initializer.ParameterMap, TextureParamName, SPF_Mandatory)
93 Вызывает InTextureSampler.Bind(Initializer.ParameterMap, TEXT("InTextureSampler"))
94 Вызывает InIsOpaque.Bind(Initializer.ParameterMap, TEXT("InIsOpaque"))
```

<a id="sym-1387910"></a>

## FStereoLayerPS_Base::FStereoLayerPS_Base

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 96 · function

```
FStereoLayerPS_Base::FStereoLayerPS_Base()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1387911"></a>

## FStereoLayerPS_Base::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 98 · prototype

```
FStereoLayerPS_Base::LAYOUT_FIELD(FShaderResourceParameter,InTexture)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387912"></a>

## FStereoLayerPS_Base::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 99 · prototype

```
FStereoLayerPS_Base::LAYOUT_FIELD(FShaderResourceParameter,InTextureSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387913"></a>

## FStereoLayerPS_Base::LAYOUT_FIELD

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 100 · prototype

```
FStereoLayerPS_Base::LAYOUT_FIELD(FShaderParameter,InIsOpaque)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1387914"></a>

## FStereoLayerPS::ShouldCompilePermutation

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 111 · function

```
bool FStereoLayerPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-1387915"></a>

## FStereoLayerPS::FStereoLayerPS

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 113 · function

```
FStereoLayerPS::FStereoLayerPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 113–114

```
113 Инициализирует — : FStereoLayerPS_Base(Initializer, TEXT("InTexture"))
114 Пустое тело функции.
```

<a id="sym-1387916"></a>

## FStereoLayerPS::FStereoLayerPS

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 115 · function

```
FStereoLayerPS::FStereoLayerPS()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1387917"></a>

## FStereoLayerPS_External::ShouldCompilePermutation

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 126 · function

```
bool FStereoLayerPS_External::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-1387918"></a>

## FStereoLayerPS_External::FStereoLayerPS_External

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 128 · function

```
FStereoLayerPS_External::FStereoLayerPS_External(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 128–129

```
128 Инициализирует — : FStereoLayerPS_Base(Initializer, TEXT("InExternalTexture"))
129 Пустое тело функции.
```

<a id="sym-1387919"></a>

## FStereoLayerPS_External::FStereoLayerPS_External

Source/Runtime/Engine/Public/StereoLayerRendering.h, строка 130 · function

```
FStereoLayerPS_External::FStereoLayerPS_External()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1387920"></a>

## IStereoLayerShape::GetShapeName

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 21 · prototype

```
FName IStereoLayerShape::GetShapeName()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387921"></a>

## IStereoLayerShape::Clone

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 22 · prototype

```
IStereoLayerShape * IStereoLayerShape::Clone() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387922"></a>

## IStereoLayerShape::~IStereoLayerShape

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 23 · prototype

```
IStereoLayerShape::~IStereoLayerShape()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387923"></a>

## FCylinderLayer::FCylinderLayer

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 38 · function

```
FCylinderLayer::FCylinderLayer()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1387924"></a>

## FCylinderLayer::FCylinderLayer

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 39 · function

```
FCylinderLayer::FCylinderLayer(float InRadius,float InOverlayArc,float InHeight)
```

AST · строки 39–43

```
39 Инициализирует — : Radius(InRadius), OverlayArc(InOverlayArc), Height(InHeight)
43 Пустое тело функции.
```

<a id="sym-1387925"></a>

## FEquirectLayer::FEquirectLayer

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 62 · function

```
FEquirectLayer::FEquirectLayer()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1387926"></a>

## FEquirectLayer::FEquirectLayer

Source/Runtime/Engine/Public/StereoLayerShapes.h, строка 63 · function

```
FEquirectLayer::FEquirectLayer(FBox2D InLeftUVRect,FBox2D InRightUVRect,FVector2D InLeftScale,FVector2D InRightScale,FVector2D InLeftBias,FVector2D InRightBias,float InRadius)
```

AST · строки 63–71

```
63 Инициализирует — : LeftUVRect(InLeftUVRect), RightUVRect(InRightUVRect), LeftScale(InLeftScale), RightScale(InRightScale), LeftBias(InLeftBias), RightBias(InRightBias), Radius(InRadius)
71 Пустое тело функции.
```

<a id="sym-1387927"></a>

## IStereoRenderTargetManager::ShouldUseSeparateRenderTarget

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 33 · prototype

```
bool IStereoRenderTargetManager::ShouldUseSeparateRenderTarget() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387928"></a>

## IStereoRenderTargetManager::CalculateRenderTargetSize

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 38 · prototype

```
void IStereoRenderTargetManager::CalculateRenderTargetSize(const class FViewport & Viewport,uint32 & InOutSizeX,uint32 & InOutSizeY)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387929"></a>

## IStereoRenderTargetManager::NeedReAllocateViewportRenderTarget

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 43 · prototype

```
bool IStereoRenderTargetManager::NeedReAllocateViewportRenderTarget(const class FViewport & Viewport)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387930"></a>

## IStereoRenderTargetManager::NeedReAllocateShadingRateTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 48 · function

```
bool IStereoRenderTargetManager::NeedReAllocateShadingRateTexture(const TRefCountPtr<struct IPooledRenderTarget> & ShadingRateTarget)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1387931"></a>

## IStereoRenderTargetManager::AllocateRenderTargetTextures

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 56 · function

```
bool IStereoRenderTargetManager::AllocateRenderTargetTextures(FRHICommandListBase & RHICmdList,uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumLayers,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,TArray<FTextureRHIRef> & OutTargetableTextures,TArray<FTextureRHIRef> & OutShaderResourceTextures,uint32 NumSamples=1)
```

AST с фрагментами · строки 56–61

```
58 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AllocateRenderTargetTextures(SizeX, SizeY, Format, NumLayers, Flags, TargetableTextureFlags, OutTargetableTextures, OutShaderResourceTextures, NumSamples);
60 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1387932"></a>

## IStereoRenderTargetManager::AllocateRenderTargetTextures

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 64 · function

```
bool IStereoRenderTargetManager::AllocateRenderTargetTextures(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumLayers,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,TArray<FTextureRHIRef> & OutTargetableTextures,TArray<FTextureRHIRef> & OutShaderResourceTextures,uint32 NumSamples=1)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1387933"></a>

## IStereoRenderTargetManager::GetActualColorSwapchainFormat

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 69 · function

```
EPixelFormat IStereoRenderTargetManager::GetActualColorSwapchainFormat() const
```

AST · строки 69–69

```
69 Возвращает PF_Unknown
```

<a id="sym-1387934"></a>

## IStereoRenderTargetManager::AcquireColorTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 76 · function

```
int32 IStereoRenderTargetManager::AcquireColorTexture()
```

AST · строки 76–76

```
76 Возвращает -1
```

<a id="sym-1387935"></a>

## IStereoRenderTargetManager::AcquireDepthTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 83 · function

```
int32 IStereoRenderTargetManager::AcquireDepthTexture()
```

AST · строки 83–83

```
83 Возвращает -1
```

<a id="sym-1387936"></a>

## IStereoRenderTargetManager::AllocateDepthTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 91 · function

```
bool IStereoRenderTargetManager::AllocateDepthTexture(uint32 Index,uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,FTextureRHIRef & OutTargetableTexture,FTextureRHIRef & OutShaderResourceTexture,uint32 NumSamples=1)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1387937"></a>

## IStereoRenderTargetManager::AllocateShadingRateTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 100 · function

```
bool IStereoRenderTargetManager::AllocateShadingRateTexture(uint32 Index,uint32 RenderSizeX,uint32 RenderSizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ETextureCreateFlags TargetableTextureFlags,FTextureRHIRef & OutTexture,FIntPoint & OutTextureSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1387938"></a>

## IStereoRenderTargetManager::HDRGetMetaDataForStereo

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 111 · function

```
bool IStereoRenderTargetManager::HDRGetMetaDataForStereo(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-1387939"></a>

## IStereoRenderTargetManager::ReconfigureForShaderPlatform

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 118 · function

```
bool IStereoRenderTargetManager::ReconfigureForShaderPlatform(EShaderPlatform NewShaderPlatform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-1387940"></a>

## IStereoRenderTargetManager::GetRecommendedMotionVectorTextureSize

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 127 · function

```
bool IStereoRenderTargetManager::GetRecommendedMotionVectorTextureSize(FIntPoint & OutTextureSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-1387941"></a>

## IStereoRenderTargetManager::GetMotionVectorTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 141 · function

```
bool IStereoRenderTargetManager::GetMotionVectorTexture(uint32 Index,const FIntPoint & Size,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,FTextureRHIRef & OutTexture,uint32 NumSamples=1)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-1387942"></a>

## IStereoRenderTargetManager::GetMotionVectorDepthTexture

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 155 · function

```
bool IStereoRenderTargetManager::GetMotionVectorDepthTexture(uint32 Index,const FIntPoint & Size,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,FTextureRHIRef & OutTexture,uint32 NumSamples=1)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-1387943"></a>

## IStereoRenderTargetManager::GetStereoLayerPixelFormat

Source/Runtime/Engine/Public/StereoRenderTargetManager.h, строка 157 · function

```
EPixelFormat IStereoRenderTargetManager::GetStereoLayerPixelFormat()
```

AST · строки 157–157

```
157 Возвращает PF_B8G8R8A8
```

<a id="sym-1387944"></a>

## IStereoRendering::~IStereoRendering

Source/Runtime/Engine/Public/StereoRendering.h, строка 43 · prototype

```
IStereoRendering::~IStereoRendering()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1387945"></a>

## IStereoRendering::IsStereoEnabled

Source/Runtime/Engine/Public/StereoRendering.h, строка 48 · prototype

```
bool IStereoRendering::IsStereoEnabled() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387946"></a>

## IStereoRendering::IsStereoEnabledOnNextFrame

Source/Runtime/Engine/Public/StereoRendering.h, строка 54 · function

```
bool IStereoRendering::IsStereoEnabledOnNextFrame() const
```

Возвращает результат IsStereoEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает IsStereoEnabled()
```

<a id="sym-1387947"></a>

## IStereoRendering::EnableStereo

Source/Runtime/Engine/Public/StereoRendering.h, строка 60 · prototype

```
bool IStereoRendering::EnableStereo(bool stereo=true)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387948"></a>

## IStereoRendering::GetDesiredNumberOfViews

Source/Runtime/Engine/Public/StereoRendering.h, строка 66 · function

```
int32 IStereoRendering::GetDesiredNumberOfViews(bool bStereoRequested) const
```

AST · строки 66–66

```
66 Возвращает (bStereoRequested) ? 2 : 1
```

<a id="sym-1387949"></a>

## IStereoRendering::GetViewPassForIndex

Source/Runtime/Engine/Public/StereoRendering.h, строка 71 · function

```
EStereoscopicPass IStereoRendering::GetViewPassForIndex(bool bStereoRequested,int32 ViewIndex) const
```

AST · строки 71–79

```
73 Если (!bStereoRequested)
74   Возвращает EStereoscopicPass::eSSP_FULL
75 Иначе
75   Если (ViewIndex == 0)
76     Возвращает EStereoscopicPass::eSSP_PRIMARY
77   Иначе
78     Возвращает EStereoscopicPass::eSSP_SECONDARY
```

<a id="sym-1387950"></a>

## IStereoRendering::IsStereoEyePass

Source/Runtime/Engine/Public/StereoRendering.h, строка 84 · function

```
bool IStereoRendering::IsStereoEyePass(EStereoscopicPass Pass)
```

AST · строки 84–87

```
86 Возвращает !(Pass == EStereoscopicPass::eSSP_FULL)
```

<a id="sym-1387951"></a>

## IStereoRendering::IsStereoEyeView

Source/Runtime/Engine/Public/StereoRendering.h, строка 92 · prototype

```
bool IStereoRendering::IsStereoEyeView(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354445)

Комментарий исходника

```
Static helper. Return true if this is a stereoscopic view
```

<a id="sym-1387952"></a>

## IStereoRendering::IsAPrimaryPass

Source/Runtime/Engine/Public/StereoRendering.h, строка 97 · function

```
bool IStereoRendering::IsAPrimaryPass(EStereoscopicPass Pass)
```

AST · строки 97–100

```
99 Возвращает Pass == EStereoscopicPass::eSSP_FULL || Pass == EStereoscopicPass::eSSP_PRIMARY
```

<a id="sym-1387953"></a>

## IStereoRendering::IsAPrimaryView

Source/Runtime/Engine/Public/StereoRendering.h, строка 105 · prototype

```
bool IStereoRendering::IsAPrimaryView(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354446)

Комментарий исходника

```
Static helper. Return true if primary view
```

<a id="sym-1387954"></a>

## IStereoRendering::IsASecondaryPass

Source/Runtime/Engine/Public/StereoRendering.h, строка 110 · function

```
bool IStereoRendering::IsASecondaryPass(EStereoscopicPass Pass)
```

Результат определяет оператор == для левого операнда Pass и правого операнда EStereoscopicPass::eSSP_SECONDARY.

AST · строки 110–113

```
112 Возвращает Pass == EStereoscopicPass::eSSP_SECONDARY
```

<a id="sym-1387955"></a>

## IStereoRendering::IsASecondaryView

Source/Runtime/Engine/Public/StereoRendering.h, строка 118 · prototype

```
bool IStereoRendering::IsASecondaryView(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354447)

Комментарий исходника

```
Static helper. Return true if secondary view
```

<a id="sym-1387956"></a>

## IStereoRendering::GetLODViewIndex

Source/Runtime/Engine/Public/StereoRendering.h, строка 123 · function

```
uint32 IStereoRendering::GetLODViewIndex() const
```

AST · строки 123–126

```
125 Возвращает 0
```

<a id="sym-1387957"></a>

## IStereoRendering::IsStandaloneStereoOnlyDevice

Source/Runtime/Engine/Public/StereoRendering.h, строка 131 · function

```
bool IStereoRendering::IsStandaloneStereoOnlyDevice() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-1387958"></a>

## IStereoRendering::AdjustViewRect

Source/Runtime/Engine/Public/StereoRendering.h, строка 139 · prototype

```
void IStereoRendering::AdjustViewRect(const int32 ViewIndex,int32 & X,int32 & Y,uint32 & SizeX,uint32 & SizeY) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387959"></a>

## IStereoRendering::SetFinalViewRect

Source/Runtime/Engine/Public/StereoRendering.h, строка 144 · function

```
void IStereoRendering::SetFinalViewRect(class FRHICommandListImmediate & RHICmdList,const int32 ViewIndex,const FIntRect & FinalViewRect)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1387960"></a>

## IStereoRendering::GetTextSafeRegionBounds

Source/Runtime/Engine/Public/StereoRendering.h, строка 150 · function

```
FVector2D IStereoRendering::GetTextSafeRegionBounds() const
```

Возвращает результат FVector2D с аргументами 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает FVector2D(0.75f, 0.75f)
```

<a id="sym-1387961"></a>

## IStereoRendering::CalculateStereoViewOffset

Source/Runtime/Engine/Public/StereoRendering.h, строка 156 · prototype

```
void IStereoRendering::CalculateStereoViewOffset(const int32 ViewIndex,FRotator & ViewRotation,const float WorldToMeters,FVector & ViewLocation)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387962"></a>

## IStereoRendering::GetStereoProjectionMatrix

Source/Runtime/Engine/Public/StereoRendering.h, строка 162 · prototype

```
FMatrix IStereoRendering::GetStereoProjectionMatrix(const int32 ViewIndex) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1387963"></a>

## IStereoRendering::HasExternalViewState

Source/Runtime/Engine/Public/StereoRendering.h, строка 168 · function

```
bool IStereoRendering::HasExternalViewState(const int32 ViewIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-1387964"></a>

## IStereoRendering::GetExternalViewState

Source/Runtime/Engine/Public/StereoRendering.h, строка 178 · function

```
FSceneViewStateInterface * IStereoRendering::GetExternalViewState(const int32 ViewIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–181

```
180 Возвращает nullptr
```

<a id="sym-1387965"></a>

## IStereoRendering::RenderTexture_RenderThread

Source/Runtime/Engine/Public/StereoRendering.h, строка 186 · function

```
void IStereoRendering::RenderTexture_RenderThread(class FRHICommandListImmediate & RHICmdList,class FRHITexture * BackBuffer,class FRHITexture * SrcTexture,FVector2D WindowSize) const
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1387966"></a>

## IStereoRendering::RenderTexture_RenderThread

Source/Runtime/Engine/Public/StereoRendering.h, строка 187 · prototype

```
void IStereoRendering::RenderTexture_RenderThread(class FRDGBuilder & GraphBuilder,FRDGTextureRef BackBuffer,FRDGTextureRef SrcTexture,FVector2f WindowSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1387967"></a>

## IStereoRendering::GetRenderTargetManager

Source/Runtime/Engine/Public/StereoRendering.h, строка 192 · function

```
IStereoRenderTargetManager * IStereoRendering::GetRenderTargetManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 192–192

```
192 Возвращает nullptr
```

<a id="sym-1387968"></a>

## IStereoRendering::GetStereoLayers

Source/Runtime/Engine/Public/StereoRendering.h, строка 197 · function

```
IStereoLayers * IStereoRendering::GetStereoLayers()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 197–197

```
197 Возвращает nullptr
```

<a id="sym-1387969"></a>

## IStereoRendering::StartFinalPostprocessSettings

Source/Runtime/Engine/Public/StereoRendering.h, строка 200 · function

```
void IStereoRendering::StartFinalPostprocessSettings(struct FPostProcessSettings * StartPostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1387970"></a>

## IStereoRendering::OverrideFinalPostprocessSettings

Source/Runtime/Engine/Public/StereoRendering.h, строка 201 · function

```
bool IStereoRendering::OverrideFinalPostprocessSettings(struct FPostProcessSettings * OverridePostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex,float & BlendWeight)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–201

```
201 Возвращает false
```

<a id="sym-1387971"></a>

## IStereoRendering::EndFinalPostprocessSettings

Source/Runtime/Engine/Public/StereoRendering.h, строка 202 · function

```
void IStereoRendering::EndFinalPostprocessSettings(struct FPostProcessSettings * FinalPostProcessingSettings,const enum EStereoscopicPass StereoPassType,const int32 StereoViewIndex)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1387972"></a>

## IStereoRendering::IsStartInVR

Source/Runtime/Engine/Public/StereoRendering.h, строка 207 · prototype

```
bool IStereoRendering::IsStartInVR()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354450)

Комментарий исходника

```
Static helper. Return true if the Start in VR setting is set to true, or if we have the "-vr" commandline argument
```

<a id="sym-1387973"></a>

## FStreamableTexture::FStreamableTexture

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 19 · function

```
FStreamableTexture::FStreamableTexture()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1387974"></a>

## FStreamableTexture::FStreamableTexture

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 21 · function

```
FStreamableTexture::FStreamableTexture(const FString & InName,const FGuid & InGuid)
```

Границы Ctags · строки 21–26

```
26 Пустое тело функции.
```

<a id="sym-1387975"></a>

## FStreamableTexture::ComputeHash

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 37 · prototype

```
uint32 FStreamableTexture::ComputeHash() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354667)

<a id="sym-1387976"></a>

## UActorTextureStreamingBuildDataComponent::IsEditorOnly

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 49 · function

```
bool UActorTextureStreamingBuildDataComponent::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1387977"></a>

## UActorTextureStreamingBuildDataComponent::InitializeTextureStreamingContainer

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 54 · prototype

```
void UActorTextureStreamingBuildDataComponent::InitializeTextureStreamingContainer(uint32 InPackedTextureStreamingQualityLevelFeatureLevel)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354663)

Комментарий исходника

```
~Begin ITextureStreamingContainer Interface.
```

<a id="sym-1387978"></a>

## UActorTextureStreamingBuildDataComponent::RegisterStreamableTexture

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 55 · prototype

```
uint16 UActorTextureStreamingBuildDataComponent::RegisterStreamableTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354664)

<a id="sym-1387979"></a>

## UActorTextureStreamingBuildDataComponent::GetStreamableTexture

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 56 · prototype

```
bool UActorTextureStreamingBuildDataComponent::GetStreamableTexture(uint16 InTextureIndex,FString & OutTextureName,FGuid & OutTextureGuid) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354665)

<a id="sym-1387980"></a>

## UActorTextureStreamingBuildDataComponent::GetPackedTextureStreamingQualityLevelFeatureLevel

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 59 · function

```
uint32 UActorTextureStreamingBuildDataComponent::GetPackedTextureStreamingQualityLevelFeatureLevel() const
```

AST · строки 59–59

```
59 Возвращает PackedTextureStreamingQualityLevelFeatureLevel
```

<a id="sym-1387981"></a>

## UActorTextureStreamingBuildDataComponent::ComputeHash

Source/Runtime/Engine/Public/Streaming/ActorTextureStreamingBuildDataComponent.h, строка 60 · prototype

```
uint32 UActorTextureStreamingBuildDataComponent::ComputeHash() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354666)

<a id="sym-1387982"></a>

## FRenderAssetOwnerStreamingState::FRenderAssetOwnerStreamingState

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 10 · function

```
FRenderAssetOwnerStreamingState::FRenderAssetOwnerStreamingState()
```

AST · строки 10–19

```
11 Инициализирует — : bAttachedToStreamingManagerAsStatic(0) , bAttachedToStreamingManagerAsDynamic(0) , bHandledByStreamingManagerAsDynamic(0) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bAttachedToCoarseMeshStreamingManager(0) PRAGMA_ENABLE_DEPRECATION_WARNINGS , bIgnoreStreamingManagerUpdate(0)
18 Пустое тело функции.
```

<a id="sym-1387983"></a>

## FRenderAssetOwnerStreamingState::SetAttachedToStreamingManagerAsStatic

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 37 · function

```
void FRenderAssetOwnerStreamingState::SetAttachedToStreamingManagerAsStatic(bool bValue) const
```

Выполняет присваивание bAttachedToStreamingManagerAsStatic из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в bAttachedToStreamingManagerAsStatic значение bValue
```

<a id="sym-1387984"></a>

## FRenderAssetOwnerStreamingState::IsAttachedToStreamingManagerAsStatic

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 42 · function

```
bool FRenderAssetOwnerStreamingState::IsAttachedToStreamingManagerAsStatic() const
```

AST · строки 42–45

```
44 Возвращает bAttachedToStreamingManagerAsStatic
```

<a id="sym-1387985"></a>

## FRenderAssetOwnerStreamingState::SetAttachedToStreamingManagerAsDynamic

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 47 · function

```
void FRenderAssetOwnerStreamingState::SetAttachedToStreamingManagerAsDynamic(bool bValue) const
```

Выполняет присваивание bAttachedToStreamingManagerAsDynamic из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в bAttachedToStreamingManagerAsDynamic значение bValue
```

<a id="sym-1387986"></a>

## FRenderAssetOwnerStreamingState::IsAttachedToStreamingManagerAsDynamic

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 52 · function

```
bool FRenderAssetOwnerStreamingState::IsAttachedToStreamingManagerAsDynamic() const
```

AST · строки 52–55

```
54 Возвращает bAttachedToStreamingManagerAsDynamic
```

<a id="sym-1387987"></a>

## FRenderAssetOwnerStreamingState::SetHandledByStreamingManagerAsDynamic

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 57 · function

```
void FRenderAssetOwnerStreamingState::SetHandledByStreamingManagerAsDynamic(bool bValue) const
```

Выполняет присваивание bHandledByStreamingManagerAsDynamic из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в bHandledByStreamingManagerAsDynamic значение bValue
```

<a id="sym-1387988"></a>

## FRenderAssetOwnerStreamingState::IsHandledByStreamingManagerAsDynamic

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 62 · function

```
bool FRenderAssetOwnerStreamingState::IsHandledByStreamingManagerAsDynamic() const
```

AST · строки 62–65

```
64 Возвращает bHandledByStreamingManagerAsDynamic
```

<a id="sym-1387989"></a>

## FRenderAssetOwnerStreamingState::SetIgnoreStreamingManagerUpdate

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 67 · function

```
void FRenderAssetOwnerStreamingState::SetIgnoreStreamingManagerUpdate(bool bValue) const
```

Выполняет присваивание bIgnoreStreamingManagerUpdate из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bIgnoreStreamingManagerUpdate значение bValue
```

<a id="sym-1387990"></a>

## FRenderAssetOwnerStreamingState::IsIgnoreStreamingManagerUpdate

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 72 · function

```
bool FRenderAssetOwnerStreamingState::IsIgnoreStreamingManagerUpdate() const
```

AST · строки 72–75

```
74 Возвращает bIgnoreStreamingManagerUpdate
```

<a id="sym-1387991"></a>

## FRenderAssetOwnerStreamingState::SetAttachedToCoarseMeshStreamingManager

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 78 · function

```
void FRenderAssetOwnerStreamingState::SetAttachedToCoarseMeshStreamingManager(bool bValue) const
```

AST с фрагментами · строки 78–83

```
80 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bAttachedToCoarseMeshStreamingManager = bValue;
82 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1387992"></a>

## FRenderAssetOwnerStreamingState::IsAttachedToCoarseMeshStreamingManager

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 86 · function

```
bool FRenderAssetOwnerStreamingState::IsAttachedToCoarseMeshStreamingManager() const
```

AST с фрагментами · строки 86–91

```
88 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bAttachedToCoarseMeshStreamingManager;
90 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1387993"></a>

## FRenderAssetOwnerStreamingState::IsAttachedToStreamingManager

Source/Runtime/Engine/Public/Streaming/RenderAssetOwnerStreamingState.h, строка 94 · function

```
bool FRenderAssetOwnerStreamingState::IsAttachedToStreamingManager() const
```

AST · строки 94–97

```
96 Возвращает IsAttachedToStreamingManagerAsStatic() || IsAttachedToStreamingManagerAsDynamic()
```

<a id="sym-1387994"></a>

## AServerStreamingLevelsVisibility::SpawnServerActor

Source/Runtime/Engine/Public/Streaming/ServerStreamingLevelsVisibility.h, строка 21 · prototype

```
AServerStreamingLevelsVisibility * AServerStreamingLevelsVisibility::SpawnServerActor(UWorld * World)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354828)

<a id="sym-1387995"></a>

## AServerStreamingLevelsVisibility::Contains

Source/Runtime/Engine/Public/Streaming/ServerStreamingLevelsVisibility.h, строка 22 · prototype

```
bool AServerStreamingLevelsVisibility::Contains(const FName & InPackageName) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354829)

<a id="sym-1387996"></a>

## AServerStreamingLevelsVisibility::SetIsVisible

Source/Runtime/Engine/Public/Streaming/ServerStreamingLevelsVisibility.h, строка 23 · prototype

```
void AServerStreamingLevelsVisibility::SetIsVisible(ULevelStreaming * InStreamingLevel,bool bInIsVisible)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354831)

<a id="sym-1387997"></a>

## AServerStreamingLevelsVisibility::GetVisibleStreamingLevel

Source/Runtime/Engine/Public/Streaming/ServerStreamingLevelsVisibility.h, строка 24 · prototype

```
ULevelStreaming * AServerStreamingLevelsVisibility::GetVisibleStreamingLevel(const FName & InPackageName) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354830)

<a id="sym-1387998"></a>

## TLocklessGrowingStorage::Push

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 31 · function

```
void TLocklessGrowingStorage::Push(T && In)
```

AST · строки 31–35

```
33 Вызывает Queue.ProduceItem(MoveTemp(In))
34 Вызывает ItemCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1387999"></a>

## TLocklessGrowingStorage::ExtractAll

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 37 · function

```
void TLocklessGrowingStorage::ExtractAll(TArray<T> & Out)
```

AST · строки 37–48

```
39 Объявляет — const int32 PreviousNum = Out.Num();
40 Вызывает Queue.ConsumeAllFifo([&Out](T Item) { Out.Add(MoveTemp(Item)); })
46 Объявляет — const int32 DrainedCount = Out.Num() - PreviousNum;
47 Вызывает ItemCount.fetch_sub(DrainedCount, std::memory_order_relaxed)
```

<a id="sym-1388000"></a>

## TLocklessGrowingStorage::ExtractAll::__anonc1ca74df0102

Source/Runtime/Engine/Public/Streaming/SimpleStreamableAssetManager.h, строка 41 · function

```
TLocklessGrowingStorage::ExtractAll::__anonc1ca74df0102(T Item)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [&Out]
42 Вызывает Out.Add(MoveTemp(Item))
```

