# Записи 1573001–1574000

[По модулям](README.md) · [Предыдущий том](symbols-1573.md) · [Следующий том](symbols-1575.md)

<a id="sym-1573001"></a>

## SWindow::ActivationPolicy

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 801 · prototype

```
EWindowActivationPolicy SWindow::ActivationPolicy() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568535)

Комментарий исходника

```
@return the window activation policy used when showing the window
```

<a id="sym-1573002"></a>

## SWindow::AcceptsInput

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 804 · prototype

```
bool SWindow::AcceptsInput() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568536)

Комментарий исходника

```
@return true if the window accepts input; false if the window is non-interactive
```

<a id="sym-1573003"></a>

## SWindow::SetAcceptsInput

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 807 · function

```
void SWindow::SetAcceptsInput(bool bEnabled)
```

Выполняет присваивание bAcceptsInput из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 807–807

```
807 Записывает в bAcceptsInput значение bEnabled
```

<a id="sym-1573004"></a>

## SWindow::IsUserSized

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 810 · prototype

```
bool SWindow::IsUserSized() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568537)

Комментарий исходника

```
@return true if the user decides the size of the window
```

<a id="sym-1573005"></a>

## SWindow::IsAutosized

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 813 · prototype

```
bool SWindow::IsAutosized() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568538)

Комментарий исходника

```
@return true if the window is sized by the windows content
```

<a id="sym-1573006"></a>

## SWindow::SetSizingRule

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 816 · prototype

```
void SWindow::SetSizingRule(ESizingRule InSizingRule)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568539)

Комментарий исходника

```
Should this window automatically derive its size based on its content or be user-drive?
```

<a id="sym-1573007"></a>

## SWindow::IsRegularWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 819 · prototype

```
bool SWindow::IsRegularWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568540)

Комментарий исходника

```
@return true if this is a vanilla window, or one being used for some special purpose: e.g. tooltip or menu
```

<a id="sym-1573008"></a>

## SWindow::IsTopmostWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 822 · prototype

```
bool SWindow::IsTopmostWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568541)

Комментарий исходника

```
@return true if the window should be on top of all other windows; false otherwise
```

<a id="sym-1573009"></a>

## SWindow::SizeWillChangeOften

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 825 · function

```
bool SWindow::SizeWillChangeOften() const
```

AST · строки 825–828

```
827 Возвращает bSizeWillChangeOften
```

<a id="sym-1573010"></a>

## SWindow::ShouldPreserveAspectRatio

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 830 · function

```
bool SWindow::ShouldPreserveAspectRatio() const
```

AST · строки 830–833

```
832 Возвращает bShouldPreserveAspectRatio
```

<a id="sym-1573011"></a>

## SWindow::GetExpectedMaxWidth

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 836 · function

```
int32 SWindow::GetExpectedMaxWidth() const
```

AST · строки 836–839

```
838 Возвращает ExpectedMaxWidth
```

<a id="sym-1573012"></a>

## SWindow::GetExpectedMaxHeight

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 842 · function

```
int32 SWindow::GetExpectedMaxHeight() const
```

AST · строки 842–845

```
844 Возвращает ExpectedMaxHeight
```

<a id="sym-1573013"></a>

## SWindow::HasOSWindowBorder

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 848 · function

```
bool SWindow::HasOSWindowBorder() const
```

AST · строки 848–848

```
848 Возвращает bHasOSWindowBorder
```

<a id="sym-1573014"></a>

## SWindow::IsScreenspaceMouseWithin

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 851 · prototype

```
bool SWindow::IsScreenspaceMouseWithin(UE::Slate::FDeprecateVector2DParameter ScreenspaceMouseCoordinate) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568542)

Комментарий исходника

```
@return true if mouse coordinates is within this window
```

<a id="sym-1573015"></a>

## SWindow::HasSizingFrame

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 854 · prototype

```
bool SWindow::HasSizingFrame() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568543)

Комментарий исходника

```
@return true if this is a user-sized window with a thick edge
```

<a id="sym-1573016"></a>

## SWindow::HasCloseBox

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 857 · prototype

```
bool SWindow::HasCloseBox() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568544)

Комментарий исходника

```
@return true if this window has a close button/box on the titlebar area
```

<a id="sym-1573017"></a>

## SWindow::HasMaximizeBox

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 860 · prototype

```
bool SWindow::HasMaximizeBox() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568545)

Комментарий исходника

```
@return true if this window has a maximize button/box on the titlebar area
```

<a id="sym-1573018"></a>

## SWindow::HasMinimizeBox

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 863 · prototype

```
bool SWindow::HasMinimizeBox() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568546)

Комментарий исходника

```
@return true if this window has a minimize button/box on the titlebar area
```

<a id="sym-1573019"></a>

## SWindow::SetAsModalWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 866 · function

```
void SWindow::SetAsModalWindow()
```

AST · строки 866–871

```
868 Записывает в bIsModalWindow значение true
869 Записывает в bHasMaximizeButton значение false
870 Записывает в bHasMinimizeButton значение false
```

<a id="sym-1573020"></a>

## SWindow::IsModalWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 873 · function

```
bool SWindow::IsModalWindow()
```

AST · строки 873–876

```
875 Возвращает bIsModalWindow
```

<a id="sym-1573021"></a>

## SWindow::SetMirrorWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 879 · function

```
void SWindow::SetMirrorWindow(bool bSetMirrorWindow)
```

Выполняет присваивание bIsMirrorWindow из bSetMirrorWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 879–882

```
881 Записывает в bIsMirrorWindow значение bSetMirrorWindow
```

<a id="sym-1573022"></a>

## SWindow::SetIsHDR

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 884 · function

```
void SWindow::SetIsHDR(bool bHDR)
```

Выполняет присваивание bIsHDR из bHDR. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 884–887

```
886 Записывает в bIsHDR значение bHDR
```

<a id="sym-1573023"></a>

## SWindow::GetIsHDR

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 889 · function

```
bool SWindow::GetIsHDR() const
```

AST · строки 889–889

```
889 Возвращает bIsHDR
```

<a id="sym-1573024"></a>

## SWindow::SetViewportScaleUIOverride

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 891 · function

```
void SWindow::SetViewportScaleUIOverride(float InViewportScaleUIOverride)
```

Выполняет присваивание ViewportScaleUIOverride из InViewportScaleUIOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 891–894

```
893 Записывает в ViewportScaleUIOverride значение InViewportScaleUIOverride
```

<a id="sym-1573025"></a>

## SWindow::ResetViewportScaleUIOverride

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 896 · function

```
void SWindow::ResetViewportScaleUIOverride()
```

Выполняет присваивание ViewportScaleUIOverride из -1.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 896–899

```
898 Записывает в ViewportScaleUIOverride значение -1.0f
```

<a id="sym-1573026"></a>

## SWindow::GetViewportScaleUIOverride

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 901 · function

```
float SWindow::GetViewportScaleUIOverride() const
```

AST · строки 901–901

```
901 Возвращает ViewportScaleUIOverride
```

<a id="sym-1573027"></a>

## SWindow::IsVirtualWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 903 · function

```
bool SWindow::IsVirtualWindow() const
```

AST · строки 903–903

```
903 Возвращает bVirtualWindow
```

<a id="sym-1573028"></a>

## SWindow::IsMirrorWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 905 · function

```
bool SWindow::IsMirrorWindow()
```

AST · строки 905–908

```
907 Возвращает bIsMirrorWindow
```

<a id="sym-1573029"></a>

## SWindow::SetTitleBar

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 910 · function

```
void SWindow::SetTitleBar(const TSharedPtr<IWindowTitleBar> InTitleBar)
```

Выполняет присваивание TitleBar из InTitleBar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 910–913

```
912 Записывает в TitleBar значение InTitleBar
```

<a id="sym-1573030"></a>

## SWindow::GetTitleBar

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 915 · function

```
TSharedPtr<IWindowTitleBar> SWindow::GetTitleBar() const
```

AST · строки 915–918

```
917 Возвращает TitleBar
```

<a id="sym-1573031"></a>

## SWindow::OnCursorQuery

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 921 · prototype

```
FCursorReply SWindow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568547)

Комментарий исходника

```
Events
```

<a id="sym-1573032"></a>

## SWindow::OnIsActiveChanged

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 924 · prototype

```
bool SWindow::OnIsActiveChanged(const FWindowActivateEvent & ActivateEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568548)

Комментарий исходника

```
The system will call this method to notify the window that it has been places in the foreground or background.
```

<a id="sym-1573033"></a>

## SWindow::Maximize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 927 · prototype

```
void SWindow::Maximize()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568549)

Комментарий исходника

```
Windows functions
```

<a id="sym-1573034"></a>

## SWindow::Restore

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 928 · prototype

```
void SWindow::Restore()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568550)

<a id="sym-1573035"></a>

## SWindow::Minimize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 929 · prototype

```
void SWindow::Minimize()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568551)

<a id="sym-1573036"></a>

## SWindow::GetCurrentWindowZone

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 932 · prototype

```
EWindowZone::Type SWindow::GetCurrentWindowZone(UE::Slate::FDeprecateVector2DParameter LocalMousePosition)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568570)

Комментарий исходника

```
Gets the current Window Zone that mouse position is over.
```

<a id="sym-1573037"></a>

## SWindow::GetCornerRadius

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 940 · prototype

```
int32 SWindow::GetCornerRadius()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568552)

Комментарий исходника

```
@return Gets the radius of the corner rounding of the window.
```

<a id="sym-1573038"></a>

## SWindow::SupportsKeyboardFocus

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 942 · prototype

```
bool SWindow::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568553)

<a id="sym-1573039"></a>

## SWindow::IsDrawingEnabled

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 944 · function

```
bool SWindow::IsDrawingEnabled() const
```

AST · строки 944–944

```
944 Возвращает bIsDrawingEnabled
```

<a id="sym-1573040"></a>

## SWindow::Advanced_IsWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 946 · function

```
bool SWindow::Advanced_IsWindow() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 946–946

```
946 Возвращает true
```

<a id="sym-1573041"></a>

## SWindow::Advanced_IsInvalidationRoot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 947 · prototype

```
bool SWindow::Advanced_IsInvalidationRoot() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568487)

<a id="sym-1573042"></a>

## SWindow::Advanced_AsInvalidationRoot

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 948 · prototype

```
const FSlateInvalidationRoot * SWindow::Advanced_AsInvalidationRoot() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568488)

<a id="sym-1573043"></a>

## SWindow::CreateAccessibleWidget

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 951 · prototype

```
TSharedRef<FSlateAccessibleWidget> SWindow::CreateAccessibleWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568589)

<a id="sym-1573044"></a>

## SWindow::GetDefaultAccessibleText

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 952 · prototype

```
TOptional<FText> SWindow::GetDefaultAccessibleText(EAccessibleType AccessibleType=EAccessibleType::Main) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568590)

<a id="sym-1573045"></a>

## SWindow::OnFocusReceived

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 955 · prototype

```
FReply SWindow::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568554)

<a id="sym-1573046"></a>

## SWindow::OnMouseButtonDown

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 956 · prototype

```
FReply SWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568555)

<a id="sym-1573047"></a>

## SWindow::OnMouseButtonUp

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 957 · prototype

```
FReply SWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568556)

<a id="sym-1573048"></a>

## SWindow::OnMouseMove

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 958 · prototype

```
FReply SWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568557)

<a id="sym-1573049"></a>

## SWindow::OnPaint

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 960 · prototype

```
int32 SWindow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568576)

<a id="sym-1573050"></a>

## SWindow::ComputeDesiredSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 963 · prototype

```
FVector2D SWindow::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568558)

Комментарий исходника

```
The window's desired size takes into account the ratio between the slate units and the pixel size
```

<a id="sym-1573051"></a>

## SWindow::ComputeVolatility

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 964 · prototype

```
bool SWindow::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568559)

<a id="sym-1573052"></a>

## SWindow::ResizeWindowSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 967 · prototype

```
void SWindow::ResizeWindowSize(FVector2f NewWindowSize)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568478)

Комментарий исходника

```
Resize using already dpi scaled window size including borders/title bar
```

<a id="sym-1573053"></a>

## SWindow::OnGlobalInvalidationToggled

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 969 · prototype

```
void SWindow::OnGlobalInvalidationToggled(bool bGlobalInvalidationEnabled)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568560)

<a id="sym-1573054"></a>

## SWindow::GetWindowSizeFromClientSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 977 · prototype

```
UE::Slate::FDeprecateVector2DResult SWindow::GetWindowSizeFromClientSize(UE::Slate::FDeprecateVector2DParameter InClientSize,TOptional<float> DPIScale=TOptional<float> ())
```

[Разбор связанной реализации](symbols-1569.md#sym-1568441)

Комментарий исходника

```
For a given client size, calculate the window size required to accommodate any potential non-OS borders and title bars

@param InClientSize: Client size with DPI scaling already applied
@param DPIScale: Scale that will be applied for border and title. When not supplied detects DPIScale using native or initial position.
```

<a id="sym-1573055"></a>

## SWindow::IsFocusedInitially

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 980 · function

```
bool SWindow::IsFocusedInitially() const
```

AST · строки 980–983

```
982 Возвращает bFocusWhenFirstShown
```

<a id="sym-1573056"></a>

## SWindow::GetChildWindows

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 986 · prototype

```
const TArray<TSharedRef<SWindow>> & SWindow::GetChildWindows() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568561)

Комментарий исходника

```
@return the list of this window's child windows
```

<a id="sym-1573057"></a>

## SWindow::GetChildWindows

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 989 · prototype

```
TArray<TSharedRef<SWindow>> & SWindow::GetChildWindows()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568562)

Комментарий исходника

```
@return the list of this window's child windows
```

<a id="sym-1573058"></a>

## SWindow::AddChildWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 992 · prototype

```
void SWindow::AddChildWindow(const TSharedRef<SWindow> & ChildWindow)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568563)

Комментарий исходника

```
Add ChildWindow as this window's child
```

<a id="sym-1573059"></a>

## SWindow::GetParentWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 995 · prototype

```
TSharedPtr<SWindow> SWindow::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568564)

Комментарий исходника

```
@return the parent of this window; Invalid shared pointer if this window is not a child
```

<a id="sym-1573060"></a>

## SWindow::GetTopmostAncestor

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 998 · prototype

```
TSharedPtr<SWindow> SWindow::GetTopmostAncestor()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568565)

Комментарий исходника

```
Look up the parent chain until we find the top-level window that owns this window
```

<a id="sym-1573061"></a>

## SWindow::RemoveDescendantWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1001 · prototype

```
bool SWindow::RemoveDescendantWindow(const TSharedRef<SWindow> & DescendantToRemove)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568566)

Комментарий исходника

```
Remove DescendantToRemove from this window's children or their children.
```

<a id="sym-1573062"></a>

## SWindow::SetOnWorldSwitchHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1004 · prototype

```
void SWindow::SetOnWorldSwitchHack(FOnSwitchWorldHack & InOnWorldSwitchHack)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568567)

Комментарий исходника

```
Sets the delegate to call when switching worlds in before ticking,drawing, or sending messages to widgets in this window
```

<a id="sym-1573063"></a>

## SWindow::SwitchWorlds

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1012 · prototype

```
int32 SWindow::SwitchWorlds(int32 WorldId) const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568568)

Комментарий исходника

```
Hack to switch worlds

@param WorldId: User ID for a world that should be restored or -1 if no restore
@param The ID of the world restore later
```

<a id="sym-1573064"></a>

## SWindow::IsActive

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1015 · prototype

```
bool SWindow::IsActive() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568451)

Комментарий исходника

```
Is this window active?
```

<a id="sym-1573065"></a>

## SWindow::HasActiveChildren

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1018 · prototype

```
bool SWindow::HasActiveChildren() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568452)

Комментарий исходника

```
Are any of our child windows active?
```

<a id="sym-1573066"></a>

## SWindow::HasActiveParent

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1021 · prototype

```
bool SWindow::HasActiveParent() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568453)

Комментарий исходника

```
Are any of our parent windows active?
```

<a id="sym-1573067"></a>

## SWindow::SetViewportSizeDrivenByWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1026 · function

```
void SWindow::SetViewportSizeDrivenByWindow(bool bDrivenByWindow)
```

AST · строки 1026–1036

```
1028 Если (bDrivenByWindow)
1030   Записывает в ViewportSize значение FVector2f::ZeroVector
1032 Иначе
1034   Записывает в ViewportSize значение Size
```

<a id="sym-1573068"></a>

## SWindow::IsViewportSizeDrivenByWindow

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1041 · function

```
bool SWindow::IsViewportSizeDrivenByWindow() const
```

AST · строки 1041–1044

```
1043 Возвращает (ViewportSize.X == 0)
```

<a id="sym-1573069"></a>

## SWindow::GetViewportSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1049 · function

```
UE::Slate::FDeprecateVector2DResult SWindow::GetViewportSize() const
```

AST · строки 1049–1052

```
1051 Возвращает (ViewportSize.X != 0) ? ViewportSize : Size
```

<a id="sym-1573070"></a>

## SWindow::SetIndependentViewportSize

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1057 · function

```
void SWindow::SetIndependentViewportSize(const UE::Slate::FDeprecateVector2DParameter & VP)
```

Выполняет присваивание ViewportSize из VP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1057–1060

```
1059 Записывает в ViewportSize значение VP
```

<a id="sym-1573071"></a>

## SWindow::SetViewport

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1062 · function

```
void SWindow::SetViewport(TSharedRef<ISlateViewport> ViewportRef)
```

Выполняет присваивание Viewport из ViewportRef. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1062–1065

```
1064 Записывает в Viewport значение ViewportRef
```

<a id="sym-1573072"></a>

## SWindow::UnsetViewport

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1067 · function

```
void SWindow::UnsetViewport(TSharedRef<ISlateViewport> ViewportRef)
```

AST · строки 1067–1073

```
1069 Если (ensure(Viewport == ViewportRef))
1071   Вызывает Viewport.Reset()
```

<a id="sym-1573073"></a>

## SWindow::GetViewport

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1075 · function

```
TSharedPtr<ISlateViewport> SWindow::GetViewport()
```

Возвращает результат Viewport.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1078

```
1077 Возвращает Viewport.Pin()
```

<a id="sym-1573074"></a>

## SWindow::GetHittestGrid

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1086 · prototype

```
FHittestGrid & SWindow::GetHittestGrid()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568454)

Комментарий исходника

```
Access the hittest acceleration data structure for this window.
The grid is filled out every time the window is painted.

@see FHittestGrid for more details.
```

<a id="sym-1573075"></a>

## SWindow::GetSizeLimits

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1089 · prototype

```
FWindowSizeLimits SWindow::GetSizeLimits() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568455)

Комментарий исходника

```
Optional constraints on min and max sizes that this window can be.
```

<a id="sym-1573076"></a>

## SWindow::SetSizeLimits

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1092 · prototype

```
void SWindow::SetSizeLimits(const FWindowSizeLimits & InSizeLimits)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568456)

Комментарий исходника

```
Set optional constraints on min and max sizes that this window can be.
```

<a id="sym-1573077"></a>

## SWindow::SetAllowFastUpdate

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1094 · prototype

```
void SWindow::SetAllowFastUpdate(bool bInAllowFastUpdate)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568457)

<a id="sym-1573078"></a>

## SWindow::Tick

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1098 · prototype

```
void SWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568458)

Комментарий исходника

```
~ SWidget overrides
```

<a id="sym-1573079"></a>

## SWindow::GetWindowVisibility

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1101 · prototype

```
EVisibility SWindow::GetWindowVisibility() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568491)

Комментарий исходника

```
Windows that are not hittestable should not show up in the hittest grid.
```

<a id="sym-1573080"></a>

## SWindow::GetWindowCloseButtonToolTipText

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1104 · prototype

```
TAttribute<FText> SWindow::GetWindowCloseButtonToolTipText() const
```

[Разбор связанной реализации](symbols-1569.md#sym-1568492)

Комментарий исходника

```
Return the tooltip text that should be used for the window's Close button.
```

<a id="sym-1573081"></a>

## SWindow::MakeWindowTitleBar

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1107 · prototype

```
TSharedRef<SWidget> SWindow::MakeWindowTitleBar(const TSharedRef<SWindow> & Window,const TSharedPtr<SWidget> & CenterContent,EHorizontalAlignment CenterContentAlignment)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568448)

Комментарий исходника

```
Returns swindow title bar widgets.
```

<a id="sym-1573082"></a>

## SWindow::GetTitleAlignment

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1109 · prototype

```
EHorizontalAlignment SWindow::GetTitleAlignment()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568449)

Комментарий исходника

```
Returns the alignment type for the titlebar's title text.
```

<a id="sym-1573083"></a>

## SWindow::StartMorph

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1112 · prototype

```
void SWindow::StartMorph()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568486)

Комментарий исходника

```
Kick off a morph to whatever the target shape happens to be.
```

<a id="sym-1573084"></a>

## SWindow::CustomPrepass

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1114 · prototype

```
bool SWindow::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568490)

<a id="sym-1573085"></a>

## SWindow::FMorpher::FMorpher

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1242 · function

```
SWindow::FMorpher::FMorpher()
```

AST · строки 1242–1247

```
1243 Инициализирует — : StartingMorphShape( FSlateRect(0,0,100,100) ) , TargetMorphShape( FSlateRect(0,0,100,100) ) , bIsActive(false) , bIsAnimatingWindowSize(false)
1247 Пустое тело функции.
```

<a id="sym-1573086"></a>

## SWindow::ConstructWindowInternals

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1375 · prototype

```
void SWindow::ConstructWindowInternals()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568450)

<a id="sym-1573087"></a>

## SWindow::TriggerPlayMorphSequence

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1378 · prototype

```
EActiveTimerReturnType SWindow::TriggerPlayMorphSequence(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568585)

Комментарий исходника

```
One-off active timer to trigger a the morph sequence to play
```

<a id="sym-1573088"></a>

## SWindow::SetWindowBackground

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1380 · prototype

```
void SWindow::SetWindowBackground(const FSlateBrush * InWindowBackground)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568586)

<a id="sym-1573089"></a>

## SWindow::UpdateWindowContentVisibility

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1382 · prototype

```
void SWindow::UpdateWindowContentVisibility()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568587)

<a id="sym-1573090"></a>

## SWindow::GetRootWidget

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1385 · prototype

```
TSharedRef<SWidget> SWindow::GetRootWidget()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568573)

Комментарий исходника

```
~ FSlateInvalidationRoot overrides
```

<a id="sym-1573091"></a>

## SWindow::PaintSlowPath

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1386 · prototype

```
int32 SWindow::PaintSlowPath(const FSlateInvalidationContext & InvalidationContext)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568574)

<a id="sym-1573092"></a>

## SWindow::ProcessWindowInvalidation

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1391 · prototype

```
void SWindow::ProcessWindowInvalidation()
```

[Разбор связанной реализации](symbols-1569.md#sym-1568489)

Комментарий исходника

```
Process the invalidation of the widget contained by the window in GlobalInvalidation.
```

<a id="sym-1573093"></a>

## FScopedSwitchWorldHack::FScopedSwitchWorldHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1406 · prototype

```
FScopedSwitchWorldHack::FScopedSwitchWorldHack(const FWidgetPath & WidgetPath)
```

[Разбор связанной реализации](symbols-1569.md#sym-1568588)

<a id="sym-1573094"></a>

## FScopedSwitchWorldHack::FScopedSwitchWorldHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1408 · function

```
FScopedSwitchWorldHack::FScopedSwitchWorldHack(TSharedPtr<SWindow> InWindow)
```

AST · строки 1408–1416

```
1409 Инициализирует — : Window( InWindow ) , WorldId( -1 )
1412 Если ( Window.IsValid() )
1414   Записывает в WorldId значение Window->SwitchWorlds( WorldId )
```

<a id="sym-1573095"></a>

## FScopedSwitchWorldHack::~FScopedSwitchWorldHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1418 · function

```
FScopedSwitchWorldHack::~FScopedSwitchWorldHack()
```

AST · строки 1418–1424

```
1420 Если ( Window.IsValid() )
1422   Вызывает Window->SwitchWorlds( WorldId )
```

<a id="sym-1573096"></a>

## FScopedSwitchWorldHack::FScopedSwitchWorldHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1439 · function

```
FScopedSwitchWorldHack::FScopedSwitchWorldHack(const FWidgetPath & WidgetPath)
```

AST · строки 1439–1439

```
1439 Пустое тело функции.
```

<a id="sym-1573097"></a>

## FScopedSwitchWorldHack::FScopedSwitchWorldHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1440 · function

```
FScopedSwitchWorldHack::FScopedSwitchWorldHack(TSharedPtr<SWindow> InWindow)
```

AST · строки 1440–1440

```
1440 Пустое тело функции.
```

<a id="sym-1573098"></a>

## FScopedSwitchWorldHack::~FScopedSwitchWorldHack

Source/Runtime/SlateCore/Public/Widgets/SWindow.h, строка 1441 · prototype

```
FScopedSwitchWorldHack::~FScopedSwitchWorldHack()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573095)

<a id="sym-1573099"></a>

## FSlateWidgetClassData::FSlateWidgetClassData

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 53 · function

```
FSlateWidgetClassData::FSlateWidgetClassData(FName InWidgetTypeName)
```

AST · строки 53–55

```
54 Инициализирует — : WidgetType(InWidgetTypeName)
55 Пустое тело функции.
```

<a id="sym-1573100"></a>

## FSlateWidgetClassData::FSlateWidgetClassData

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 59 · function

```
FSlateWidgetClassData::FSlateWidgetClassData(TIdentity<InWidgetParentType>,FName InWidgetTypeName,void (* AttributeInitializer)(FSlateAttributeInitializer &))
```

AST · строки 59–67

```
60 Инициализирует — : WidgetType(InWidgetTypeName)
63 Объявляет — const FSlateWidgetClassData& ParentWidgetClassData = InWidgetParentType::StaticWidgetClass();
65 Объявляет — FSlateAttributeInitializer Initializer = {Descriptor, ParentWidgetClassData.GetAttributeDescriptor()};
66 Вызывает (*AttributeInitializer)(Initializer)
```

<a id="sym-1573101"></a>

## FSlateWidgetClassData::GetAttributeDescriptor

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 69 · function

```
const FSlateAttributeDescriptor & FSlateWidgetClassData::GetAttributeDescriptor() const
```

Границы Ctags · строки 69–69

```
69 Возвращает Descriptor
```

<a id="sym-1573102"></a>

## FSlateWidgetClassData::GetWidgetType

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 70 · function

```
FName FSlateWidgetClassData::GetWidgetType() const
```

AST · строки 70–70

```
70 Возвращает WidgetType
```

<a id="sym-1573103"></a>

## FSlateWidgetClassRegistration::FSlateWidgetClassRegistration

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 80 · function

```
FSlateWidgetClassRegistration::FSlateWidgetClassRegistration(const FSlateWidgetClassData &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1573104"></a>

## FSlateControlledConstruction::FSlateControlledConstruction

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 87 · prototype

```
FSlateControlledConstruction::FSlateControlledConstruction()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573105"></a>

## FSlateControlledConstruction::~FSlateControlledConstruction

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 88 · prototype

```
FSlateControlledConstruction::~FSlateControlledConstruction()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573106"></a>

## FSlateControlledConstruction::StaticWidgetClass

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 91 · function

```
const FSlateWidgetClassData & FSlateControlledConstruction::StaticWidgetClass()
```

Границы Ctags · строки 91–95

```
93 Объявляет — static FSlateWidgetClassData Instance = FSlateWidgetClassData(TEXT("FSlateControlledConstruction"));
94 Возвращает Instance
```

<a id="sym-1573107"></a>

## FSlateControlledConstruction::GetWidgetClass

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 96 · prototype

```
const FSlateWidgetClassData & FSlateControlledConstruction::GetWidgetClass() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1573108"></a>

## FSlateControlledConstruction::FSlateControlledConstruction

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 100 · prototype

```
FSlateControlledConstruction::FSlateControlledConstruction(const FSlateControlledConstruction & Other)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1573109"></a>

## FSlateControlledConstruction::operator =

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 103 · prototype

```
void FSlateControlledConstruction::operator =(const FSlateControlledConstruction & Other)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1573110"></a>

## FSlateControlledConstruction::operator new

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 106 · function

```
void * FSlateControlledConstruction::operator new(const size_t InSize)
```

Возвращает результат FMemory::Malloc с аргументами InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FMemory::Malloc(InSize)
```

<a id="sym-1573111"></a>

## FSlateControlledConstruction::operator new

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 112 · function

```
void * FSlateControlledConstruction::operator new(const size_t InSize,void * Addr)
```

AST · строки 112–115

```
114 Возвращает Addr
```

<a id="sym-1573112"></a>

## FSlateControlledConstruction::operator delete

Source/Runtime/SlateCore/Public/Widgets/SlateControlledConstruction.h, строка 125 · function

```
void FSlateControlledConstruction::operator delete(void * mem)
```

Передаёт управление FMemory::Free с аргументами mem. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает FMemory::Free(mem)
```

<a id="sym-1573113"></a>

## FSlateNullRenderer::FSlateNullRenderer

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 12 · function

```
FSlateNullRenderer::FSlateNullRenderer(const TSharedRef<FSlateFontServices> & InSlateFontServices,const TSharedRef<FSlateShaderResourceManager> & InResourceManager)
```

AST · строки 12–17

```
13 Инициализирует — : FSlateRenderer(InSlateFontServices) , ResourceManager(InResourceManager) , DrawBuffer(MakeUnique<FSlateDrawBuffer>())
16 Пустое тело функции.
```

<a id="sym-1573114"></a>

## FSlateNullRenderer::Initialize

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 19 · function

```
bool FSlateNullRenderer::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1573115"></a>

## FSlateNullRenderer::Destroy

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 24 · function

```
void FSlateNullRenderer::Destroy()
```

Передаёт управление DrawBuffer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает DrawBuffer.Reset()
```

<a id="sym-1573116"></a>

## FSlateNullRenderer::AcquireDrawBuffer

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 29 · function

```
FSlateDrawBuffer & FSlateNullRenderer::AcquireDrawBuffer()
```

Границы Ctags · строки 29–38

```
31 Вызывает ensureMsgf(!DrawBuffer->IsLocked(), TEXT("The DrawBuffer is already locked. Make sure to call ReleaseDrawBuffer to release the DrawBuffer"))
32 Вызывает DrawBuffer->Lock()
35 Вызывает DrawBuffer->ClearBuffer()
37 Возвращает *DrawBuffer
```

<a id="sym-1573117"></a>

## FSlateNullRenderer::ReleaseDrawBuffer

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 40 · function

```
void FSlateNullRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

AST · строки 40–44

```
42 Вызывает ensureMsgf(DrawBuffer.Get() == &InWindowDrawBuffer, TEXT("It release a DrawBuffer that is not a member of the SlateNullRenderer"))
43 Вызывает InWindowDrawBuffer.Unlock()
```

<a id="sym-1573118"></a>

## FSlateNullRenderer::CreateViewport

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 46 · function

```
void FSlateNullRenderer::CreateViewport(const TSharedRef<SWindow> Window)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1573119"></a>

## FSlateNullRenderer::UpdateFullscreenState

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 50 · function

```
void FSlateNullRenderer::UpdateFullscreenState(const TSharedRef<SWindow> Window,uint32 OverrideResX,uint32 OverrideResY)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1573120"></a>

## FSlateNullRenderer::RestoreSystemResolution

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 54 · function

```
void FSlateNullRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1573121"></a>

## FSlateNullRenderer::OnWindowDestroyed

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 58 · function

```
void FSlateNullRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1573122"></a>

## FSlateNullRenderer::DrawWindows

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 62 · function

```
void FSlateNullRenderer::DrawWindows(FSlateDrawBuffer & WindowDrawBuffer)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-1573123"></a>

## FSlateNullRenderer::GenerateDynamicImageResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 66 · function

```
FIntPoint FSlateNullRenderer::GenerateDynamicImageResource(const FName InTextureName)
```

Возвращает результат FIntPoint с аргументами  0, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FIntPoint( 0, 0 )
```

<a id="sym-1573124"></a>

## FSlateNullRenderer::GenerateDynamicImageResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 71 · function

```
bool FSlateNullRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1573125"></a>

## FSlateNullRenderer::GetResourceHandle

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 76 · function

```
FSlateResourceHandle FSlateNullRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

AST · строки 76–79

```
78 Возвращает ResourceManager.IsValid() ? ResourceManager->GetResourceHandle(Brush) : FSlateResourceHandle()
```

<a id="sym-1573126"></a>

## FSlateNullRenderer::RemoveDynamicBrushResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 81 · function

```
void FSlateNullRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1573127"></a>

## FSlateNullRenderer::ReleaseDynamicResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 85 · function

```
void FSlateNullRenderer::ReleaseDynamicResource(const FSlateBrush & InBrush)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1573128"></a>

## FSlateNullRenderer::PrepareToTakeScreenshot

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 89 · function

```
void FSlateNullRenderer::PrepareToTakeScreenshot(const FIntRect & Rect,TArray<FColor> * OutColorData,SWindow * InScreenshotWindow)
```

AST · строки 89–97

```
91 Если (OutColorData)
93   Объявляет — int32 TotalSize = Rect.Width() * Rect.Height();
94   Вызывает OutColorData->Empty(TotalSize)
95   Вызывает OutColorData->AddZeroed(TotalSize)
```

<a id="sym-1573129"></a>

## FSlateNullRenderer::CreateUpdatableTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 99 · function

```
FSlateUpdatableTexture * FSlateNullRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–102

```
101 Возвращает nullptr
```

<a id="sym-1573130"></a>

## FSlateNullRenderer::CreateSharedHandleTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 104 · function

```
FSlateUpdatableTexture * FSlateNullRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 104–107

```
106 Возвращает nullptr
```

<a id="sym-1573131"></a>

## FSlateNullRenderer::ReleaseUpdatableTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 109 · function

```
void FSlateNullRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1573132"></a>

## FSlateNullRenderer::RequestResize

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 113 · function

```
void FSlateNullRenderer::RequestResize(const TSharedPtr<SWindow> & Window,uint32 NewWidth,uint32 NewHeight)
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-1573133"></a>

## FSlateNullRenderer::GetResourceCriticalSection

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 117 · function

```
FCriticalSection * FSlateNullRenderer::GetResourceCriticalSection()
```

Применяет унарный оператор & к ResourceCriticalSection и возвращает результат.

AST · строки 117–120

```
119 Возвращает &ResourceCriticalSection
```

<a id="sym-1573134"></a>

## FSlateNullRenderer::RegisterCurrentScene_Impl

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 122 · function

```
void FSlateNullRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

AST · строки 122–125

```
123 Пустое тело функции.
```

<a id="sym-1573135"></a>

## FSlateNullRenderer::GetCurrentSceneIndex

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 127 · function

```
int32 FSlateNullRenderer::GetCurrentSceneIndex() const
```

AST · строки 127–131

```
130 Возвращает -1
```

<a id="sym-1573136"></a>

## FSlateNullRenderer::SetCurrentSceneIndex

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 133 · function

```
void FSlateNullRenderer::SetCurrentSceneIndex(int32 InIndex)
```

AST · строки 133–136

```
134 Пустое тело функции.
```

<a id="sym-1573137"></a>

## FSlateNullRenderer::ClearScenes

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 138 · function

```
void FSlateNullRenderer::ClearScenes()
```

AST · строки 138–141

```
139 Пустое тело функции.
```

<a id="sym-1573138"></a>

## FSlateNullRenderer::Sync

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.cpp, строка 143 · function

```
void FSlateNullRenderer::Sync() const
```

AST · строки 143–148

```
145 Ветка препроцессора — #if UE_SLATE_NULL_RENDERER_WITH_ENGINE
146   Вызывает FFrameEndSync::Sync(FFrameEndSync::EFlushMode::EndFrame)
```

<a id="sym-1573139"></a>

## FSlateNullRenderer::FSlateNullRenderer

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 20 · prototype

```
FSlateNullRenderer::FSlateNullRenderer(const TSharedRef<FSlateFontServices> & InSlateFontServices,const TSharedRef<FSlateShaderResourceManager> & InResourceManager)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573113)

<a id="sym-1573140"></a>

## FSlateNullRenderer::Initialize

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 23 · prototype

```
bool FSlateNullRenderer::Initialize()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573114)

Комментарий исходника

```
FSlateRenderer interface
```

<a id="sym-1573141"></a>

## FSlateNullRenderer::Destroy

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 24 · prototype

```
void FSlateNullRenderer::Destroy()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573115)

<a id="sym-1573142"></a>

## FSlateNullRenderer::AcquireDrawBuffer

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 25 · prototype

```
FSlateDrawBuffer & FSlateNullRenderer::AcquireDrawBuffer()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573116)

<a id="sym-1573143"></a>

## FSlateNullRenderer::ReleaseDrawBuffer

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 26 · prototype

```
void FSlateNullRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573117)

<a id="sym-1573144"></a>

## FSlateNullRenderer::OnWindowDestroyed

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 27 · prototype

```
void FSlateNullRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573121)

<a id="sym-1573145"></a>

## FSlateNullRenderer::RequestResize

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 28 · prototype

```
void FSlateNullRenderer::RequestResize(const TSharedPtr<SWindow> & Window,uint32 NewWidth,uint32 NewHeight)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573132)

<a id="sym-1573146"></a>

## FSlateNullRenderer::CreateViewport

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 29 · prototype

```
void FSlateNullRenderer::CreateViewport(const TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573118)

<a id="sym-1573147"></a>

## FSlateNullRenderer::UpdateFullscreenState

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 30 · prototype

```
void FSlateNullRenderer::UpdateFullscreenState(const TSharedRef<SWindow> Window,uint32 OverrideResX,uint32 OverrideResY)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573119)

<a id="sym-1573148"></a>

## FSlateNullRenderer::SetSystemResolution

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 31 · function

```
void FSlateNullRenderer::SetSystemResolution(uint32 Width,uint32 Height)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1573149"></a>

## FSlateNullRenderer::RestoreSystemResolution

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 32 · prototype

```
void FSlateNullRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573120)

<a id="sym-1573150"></a>

## FSlateNullRenderer::DrawWindows

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 33 · prototype

```
void FSlateNullRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573122)

<a id="sym-1573151"></a>

## FSlateNullRenderer::ReleaseDynamicResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 34 · prototype

```
void FSlateNullRenderer::ReleaseDynamicResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573127)

<a id="sym-1573152"></a>

## FSlateNullRenderer::RemoveDynamicBrushResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 35 · prototype

```
void FSlateNullRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573126)

<a id="sym-1573153"></a>

## FSlateNullRenderer::GenerateDynamicImageResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 36 · prototype

```
FIntPoint FSlateNullRenderer::GenerateDynamicImageResource(const FName InTextureName)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573123)

<a id="sym-1573154"></a>

## FSlateNullRenderer::GenerateDynamicImageResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 37 · prototype

```
bool FSlateNullRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573124)

<a id="sym-1573155"></a>

## FSlateNullRenderer::PrepareToTakeScreenshot

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 38 · prototype

```
void FSlateNullRenderer::PrepareToTakeScreenshot(const FIntRect & Rect,TArray<FColor> * OutColorData,SWindow * InScreenshotWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573128)

<a id="sym-1573156"></a>

## FSlateNullRenderer::GetResourceHandle

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 39 · prototype

```
FSlateResourceHandle FSlateNullRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573125)

<a id="sym-1573157"></a>

## FSlateNullRenderer::CreateUpdatableTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 40 · prototype

```
FSlateUpdatableTexture * FSlateNullRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573129)

<a id="sym-1573158"></a>

## FSlateNullRenderer::CreateSharedHandleTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 41 · prototype

```
FSlateUpdatableTexture * FSlateNullRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573130)

<a id="sym-1573159"></a>

## FSlateNullRenderer::ReleaseUpdatableTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 42 · prototype

```
void FSlateNullRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573131)

<a id="sym-1573160"></a>

## FSlateNullRenderer::GetResourceCriticalSection

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 43 · prototype

```
FCriticalSection * FSlateNullRenderer::GetResourceCriticalSection()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573133)

<a id="sym-1573161"></a>

## FSlateNullRenderer::GetCurrentSceneIndex

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 44 · prototype

```
int32 FSlateNullRenderer::GetCurrentSceneIndex() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573135)

<a id="sym-1573162"></a>

## FSlateNullRenderer::SetCurrentSceneIndex

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 45 · prototype

```
void FSlateNullRenderer::SetCurrentSceneIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573136)

<a id="sym-1573163"></a>

## FSlateNullRenderer::ClearScenes

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 46 · prototype

```
void FSlateNullRenderer::ClearScenes()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573137)

<a id="sym-1573164"></a>

## FSlateNullRenderer::Sync

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 47 · prototype

```
void FSlateNullRenderer::Sync() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573138)

<a id="sym-1573165"></a>

## FSlateNullRenderer::RegisterCurrentScene_Impl

Source/Runtime/SlateNullRenderer/Private/SlateNullRenderer.h, строка 50 · prototype

```
void FSlateNullRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573134)

<a id="sym-1573166"></a>

## FSlateNullShaderResourceManager::GetNumAtlasPages

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 23 · function

```
int32 FSlateNullShaderResourceManager::GetNumAtlasPages() const
```

AST · строки 23–23

```
23 Возвращает 0
```

<a id="sym-1573167"></a>

## FSlateNullShaderResourceManager::GetAtlasPageResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 24 · function

```
class:FSlateShaderResource * FSlateNullShaderResourceManager::GetAtlasPageResource(const int32 InIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-1573168"></a>

## FSlateNullShaderResourceManager::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 25 · function

```
bool FSlateNullShaderResourceManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1573169"></a>

## FSlateNullShaderResourceManager::GetAtlasSlotInfoAtPosition

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 27 · function

```
FAtlasSlotInfo FSlateNullShaderResourceManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

Возвращает результат FAtlasSlotInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FAtlasSlotInfo()
```

<a id="sym-1573170"></a>

## FSlateNullShaderResourceManager::GetShaderResource

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 31 · function

```
FSlateShaderResourceProxy * FSlateNullShaderResourceManager::GetShaderResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-1573171"></a>

## FSlateNullShaderResourceManager::GetTextureAtlasProvider

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 32 · function

```
ISlateAtlasProvider * FSlateNullShaderResourceManager::GetTextureAtlasProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 32–32

```
32 Возвращает this
```

<a id="sym-1573172"></a>

## FSlateNullShaderResourceManager::GetResourceHandle

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 33 · function

```
FSlateResourceHandle FSlateNullShaderResourceManager::GetResourceHandle(const FSlateBrush & InBrush)
```

AST · строки 33–37

```
35 Объявляет — static const FSlateResourceHandle NullHandle(MakeShareable(new FSlateSharedHandleData));
36 Возвращает NullHandle
```

<a id="sym-1573173"></a>

## FSlateFontTextureNull::FSlateFontTextureNull

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 47 · function

```
FSlateFontTextureNull::FSlateFontTextureNull()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1573174"></a>

## FSlateFontTextureNull::GetWidth

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 50 · function

```
uint32 FSlateFontTextureNull::GetWidth() const
```

AST · строки 50–50

```
50 Возвращает 0
```

<a id="sym-1573175"></a>

## FSlateFontTextureNull::GetHeight

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 51 · function

```
uint32 FSlateFontTextureNull::GetHeight() const
```

AST · строки 51–51

```
51 Возвращает 0
```

<a id="sym-1573176"></a>

## FSlateFontTextureNull::GetType

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 52 · function

```
ESlateShaderResource::Type FSlateFontTextureNull::GetType() const
```

AST · строки 52–55

```
54 Возвращает ESlateShaderResource::NativeTexture
```

<a id="sym-1573177"></a>

## FSlateFontTextureNull::GetSizeX

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 59 · function

```
uint32 FSlateFontTextureNull::GetSizeX() const
```

AST · строки 59–59

```
59 Возвращает 0
```

<a id="sym-1573178"></a>

## FSlateFontTextureNull::GetSizeY

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 60 · function

```
uint32 FSlateFontTextureNull::GetSizeY() const
```

AST · строки 60–60

```
60 Возвращает 0
```

<a id="sym-1573179"></a>

## FSlateFontTextureNull::GetFriendlyName

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 61 · function

```
FString FSlateFontTextureNull::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FSlateFontTextureNull". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает TEXT("FSlateFontTextureNull")
```

<a id="sym-1573180"></a>

## FSlateFontAtlasNull::FSlateFontAtlasNull

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 69 · function

```
FSlateFontAtlasNull::FSlateFontAtlasNull(float AtlasSize)
```

AST · строки 69–71

```
70 Инициализирует — : FSlateFontAtlas(AtlasSize, AtlasSize, ESlateFontAtlasContentType::Alpha, ESlateTextureAtlasPaddingStyle::PadWithZero)
71 Пустое тело функции.
```

<a id="sym-1573181"></a>

## FSlateFontAtlasNull::GetSlateTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 73 · function

```
class:FSlateShaderResource * FSlateFontAtlasNull::GetSlateTexture() const
```

Применяет унарный оператор & к NullFontTexture и возвращает результат.

AST · строки 73–73

```
73 Возвращает &NullFontTexture
```

<a id="sym-1573182"></a>

## FSlateFontAtlasNull::GetEngineTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 74 · function

```
class:FTextureResource * FSlateFontAtlasNull::GetEngineTexture()
```

AST · строки 74–81

```
76 Ветка препроцессора — #if WITH_ENGINE
77   Возвращает &NullFontTexture
78   Ветка препроцессора — #else
79     Возвращает nullptr
```

<a id="sym-1573183"></a>

## FSlateFontAtlasNull::ConditionalUpdateTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 82 · function

```
void FSlateFontAtlasNull::ConditionalUpdateTexture()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1573184"></a>

## FSlateFontAtlasNull::ReleaseResources

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 83 · function

```
void FSlateFontAtlasNull::ReleaseResources()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1573185"></a>

## FSlateNullFontAtlasFactory::FSlateNullFontAtlasFactory

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 93 · function

```
FSlateNullFontAtlasFactory::FSlateNullFontAtlasFactory()
```

AST · строки 93–95

```
94 Инициализирует — : AtlasSize(2048)
95 Пустое тело функции.
```

<a id="sym-1573186"></a>

## FSlateNullFontAtlasFactory::~FSlateNullFontAtlasFactory

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 97 · function

```
FSlateNullFontAtlasFactory::~FSlateNullFontAtlasFactory()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1573187"></a>

## FSlateNullFontAtlasFactory::GetAtlasSize

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 99 · function

```
FIntPoint FSlateNullFontAtlasFactory::GetAtlasSize(ESlateFontAtlasContentType InContentType) const
```

Возвращает результат FIntPoint с аргументами AtlasSize, AtlasSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FIntPoint(AtlasSize, AtlasSize)
```

<a id="sym-1573188"></a>

## FSlateNullFontAtlasFactory::CreateFontAtlas

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 104 · function

```
TSharedRef<FSlateFontAtlas> FSlateNullFontAtlasFactory::CreateFontAtlas(ESlateFontAtlasContentType InContentType) const
```

AST · строки 104–107

```
106 Возвращает MakeShareable(new FSlateFontAtlasNull(AtlasSize))
```

<a id="sym-1573189"></a>

## FSlateNullFontAtlasFactory::CreateNonAtlasedTexture

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 109 · function

```
TSharedPtr<ISlateFontTexture> FSlateNullFontAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 109–112

```
111 Возвращает nullptr
```

<a id="sym-1573190"></a>

## FSlateNullRendererModule::CreateSlateNullRenderer

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 128 · function

```
TSharedRef<FSlateRenderer> FSlateNullRendererModule::CreateSlateNullRenderer()
```

AST · строки 128–133

```
130 Вызывает ConditionalCreateResources()
132 Возвращает MakeShareable( new FSlateNullRenderer(SlateFontServices.ToSharedRef(), ResourceManager.ToSharedRef()) )
```

<a id="sym-1573191"></a>

## FSlateNullRendererModule::CreateSlateFontAtlasFactory

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 135 · function

```
TSharedRef<ISlateFontAtlasFactory> FSlateNullRendererModule::CreateSlateFontAtlasFactory()
```

Возвращает результат MakeShareable с аргументами  new FSlateNullFontAtlasFactory . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает MakeShareable( new FSlateNullFontAtlasFactory )
```

<a id="sym-1573192"></a>

## FSlateNullRendererModule::StartupModule

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 140 · function

```
void FSlateNullRendererModule::StartupModule()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1573193"></a>

## FSlateNullRendererModule::ShutdownModule

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 141 · function

```
void FSlateNullRendererModule::ShutdownModule()
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1573194"></a>

## FSlateNullRendererModule::ConditionalCreateResources

Source/Runtime/SlateNullRenderer/Private/SlateNullRendererModule.cpp, строка 144 · function

```
void FSlateNullRendererModule::ConditionalCreateResources()
```

AST · строки 144–157

```
146 Если (!SlateFontServices.IsValid())
148   Объявляет — const TSharedRef<FSlateFontCache> FontCache = MakeShareable(new FSlateFontCache(MakeShareable(new FSlateNullFontAtlasFactory), ESlateTextureAtlasThreadId::Game));
150   Записывает в SlateFontServices значение MakeShareable(new FSlateFontServices(FontCache, FontCache))
153 Если (!ResourceManager.IsValid())
155   Записывает в ResourceManager значение MakeShareable(new FSlateNullShaderResourceManager)
```

<a id="sym-1573195"></a>

## ISlateNullRendererModule::CreateSlateNullRenderer

Source/Runtime/SlateNullRenderer/Public/Interfaces/ISlateNullRendererModule.h, строка 23 · prototype

```
TSharedRef<FSlateRenderer> ISlateNullRendererModule::CreateSlateNullRenderer()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1573196"></a>

## ISlateNullRendererModule::CreateSlateFontAtlasFactory

Source/Runtime/SlateNullRenderer/Public/Interfaces/ISlateNullRendererModule.h, строка 25 · prototype

```
TSharedRef<ISlateFontAtlasFactory> ISlateNullRendererModule::CreateSlateFontAtlasFactory()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1573197"></a>

## USlateFXSubsystem::GetPostProcessorProxy

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 13 · function

```
TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateFXSubsystem::GetPostProcessorProxy(ESlatePostRT InSlatePostBufferBit)
```

AST · строки 13–26

```
15 Объявляет — TSharedPtr<FSlateRHIPostBufferProcessorProxy> Result = nullptr;
17 Если (GEngine)
19   Если (USlateFXSubsystem* SlateFXSubsystem = GEngine->GetEngineSubsystem<USlateFXSubsystem>())
21     Записывает в Result значение SlateFXSubsystem->GetSlatePostProcessorProxy(InSlatePostBufferBit)
25 Возвращает Result
```

<a id="sym-1573198"></a>

## USlateFXSubsystem::BeginDestroy

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 28 · function

```
void USlateFXSubsystem::BeginDestroy()
```

AST · строки 28–34

```
31 Вызывает FlushRenderingCommands()
33 Вызывает Super::BeginDestroy()
```

<a id="sym-1573199"></a>

## USlateFXSubsystem::GetSlatePostProcessorProxy

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 36 · function

```
TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateFXSubsystem::GetSlatePostProcessorProxy(ESlatePostRT InPostBufferBit)
```

AST · строки 36–44

```
38 Если (TSharedPtr<FSlateRHIPostBufferProcessorProxy>* ProcessorProxy = SlatePostBufferProcessorProxies.Find(InPostBufferBit))
40   Возвращает *ProcessorProxy
43 Возвращает nullptr
```

<a id="sym-1573200"></a>

## USlateFXSubsystem::GetSlatePostProcessor

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 46 · function

```
USlatePostBufferProcessor * USlateFXSubsystem::GetSlatePostProcessor(ESlatePostRT InPostBufferBit)
```

Возвращает результат Super::GetSlatePostProcessor с аргументами InPostBufferBit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Super::GetSlatePostProcessor(InPostBufferBit)
```

<a id="sym-1573201"></a>

## USlateFXSubsystem::CreatePostBufferProcessorProxy

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 51 · function

```
TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateFXSubsystem::CreatePostBufferProcessorProxy(TSubclassOf<USlatePostBufferProcessor> PostProcessorClass)
```

AST · строки 51–69

```
53 Если (PostProcessorClass)
55   Если (PostProcessorClass->IsChildOf(USlatePostBufferBlur::StaticClass()))
57     Возвращает MakeShared<FSlatePostBufferBlurProxy>()
61   Вызывает UE_LOGF(LogSlate, Warning, "Failed to create FSlateRHIPostBufferProcessorProxy for USlatePostBufferProcessor %ls", *(PostProcessorClass.Get()->GetName()))
63 Иначе
65   Вызывает UE_LOGF(LogSlate, Warning, "Failed to create FSlateRHIPostBufferProcessorProxy for an invalid USlatePostBufferProcessor")
68 Возвращает TSharedPtr<FSlateRHIPostBufferProcessorProxy>()
```

<a id="sym-1573202"></a>

## USlateFXSubsystem::OnInitProcessors

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 71 · function

```
void USlateFXSubsystem::OnInitProcessors()
```

AST · строки 71–97

```
73 Вызывает SlatePostBufferProcessorProxies.Empty()
75 Если (const USlateRHIRendererSettings* SlateRendererSettings = USlateRHIRendererSettings::Get())
77   Перебор — for (ESlatePostRT SlatePostBufferBit : TEnumRange<ESlatePostRT>())
79     Объявляет — const FSlatePostSettings& PostSetting = SlateRendererSettings->GetSlatePostSetting(SlatePostBufferBit);
80     Если (PostSetting.bEnabled && PostSetting.PostProcessorClass)
82       Если (TObjectPtr<USlatePostBufferProcessor> BufferProcessor = NewObject<USlatePostBufferProcessor>(this, PostSetting.PostProcessorClass))
84         Объявляет — TSharedPtr<FSlateRHIPostBufferProcessorProxy> PostProcessorProxy = CreatePostBufferProcessorProxy(PostSetting.PostProcessorClass);
85         Если (ensure(PostProcessorProxy))
87           Вызывает BufferProcessor->SetRenderThreadProxy(PostProcessorProxy)
88           Вызывает PostProcessorProxy->SetOwningProcessorObject(BufferProcessor)
89           Вызывает SlatePostBufferProcessors.Add(SlatePostBufferBit, BufferProcessor)
90           Вызывает SlatePostBufferProcessorProxies.Add(SlatePostBufferBit, PostProcessorProxy)
91           Вызывает PostProcessorProxy->OnUpdateValuesRenderThread()
```

<a id="sym-1573203"></a>

## USlateFXSubsystem::OnCleanupProcessors

Source/Runtime/SlateRHIRenderer/Private/FX/SlateFXSubsystem.cpp, строка 99 · function

```
void USlateFXSubsystem::OnCleanupProcessors()
```

Передаёт управление SlatePostBufferProcessorProxies.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает SlatePostBufferProcessorProxies.Empty()
```

<a id="sym-1573204"></a>

## FSlatePostBufferBlurProxy::PostProcess_Renderthread

Source/Runtime/SlateRHIRenderer/Private/FX/SlateRHIPostBufferBlur.cpp, строка 13 · function

```
void FSlatePostBufferBlurProxy::PostProcess_Renderthread(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,const FScreenPassTexture & OutputTexture)
```

AST · строки 13–30

```
15 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SlatePostBufferBlur")
17 Если (GaussianBlurStrength_RenderThread < UE_SMALL_NUMBER)
19   Вызывает AddSlatePostProcessCopy(GraphBuilder, InputTexture, OutputTexture)
21 Иначе
23   Объявляет — FSlatePostProcessSimpleBlurPassInputs BlurInputs;
24   Записывает в BlurInputs.InputTexture значение InputTexture
25   Записывает в BlurInputs.OutputTexture значение OutputTexture
26   Записывает в BlurInputs.Strength значение GaussianBlurStrength_RenderThread
28   Вызывает AddSlatePostProcessBlurPass(GraphBuilder, BlurInputs)
```

<a id="sym-1573205"></a>

## FSlatePostBufferBlurProxy::OnUpdateValuesRenderThread

Source/Runtime/SlateRHIRenderer/Private/FX/SlateRHIPostBufferBlur.cpp, строка 32 · function

```
void FSlatePostBufferBlurProxy::OnUpdateValuesRenderThread()
```

AST · строки 32–76

```
35 Если (!ParamUpdateFence.IsFenceComplete())
37   Завершает вызов без значения
41 Если (USlatePostBufferBlur* ParentBlurObject = Cast<USlatePostBufferBlur>(ParentObject))
43   Если (ParentBlurObject->GaussianBlurStrength != GaussianBlurStrength_RenderThread)
48     Объявляет — bool bUpdatedInRenderThread = ParentBlurObject->GaussianBlurStrength == GaussianBlurStrengthPreDraw;
50     Если (bUpdatedInRenderThread)
52       Записывает в ParentBlurObject->GaussianBlurStrength значение GaussianBlurStrength_RenderThread
53       Записывает в GaussianBlurStrengthPreDraw значение GaussianBlurStrength_RenderThread
55     Иначе
58       Объявляет — float GaussianBlurStrengthCopy = ParentBlurObject->GaussianBlurStrength;
59       Записывает в GaussianBlurStrengthPreDraw значение GaussianBlurStrengthCopy
62       Объявляет — TWeakPtr<FSlatePostBufferBlurProxy> TempWeakThis = SharedThis(this);
63       Вызывает ENQUEUE_RENDER_COMMAND(FUpdateValuesRenderThreadFX_Blur)([TempWeakThis, GaussianBlurStrengthCopy](FRHICommandListImmediate& RHICmdList) { if (TSharedPtr<FSlatePostBufferBlurProxy> SharedThisPin = TempWeakThis.Pin()) { SharedThisPin->GaussianBlurStrength_RenderThread = GaussianBlurStrengthCopy; } })
72       Вызывает ParamUpdateFence.BeginFence()
```

<a id="sym-1573206"></a>

## FSlatePostBufferBlurProxy::OnUpdateValuesRenderThread::__anona13a77b30102

Source/Runtime/SlateRHIRenderer/Private/FX/SlateRHIPostBufferBlur.cpp, строка 64 · function

```
FSlatePostBufferBlurProxy::OnUpdateValuesRenderThread::__anona13a77b30102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [TempWeakThis, GaussianBlurStrengthCopy]
65 Если (TSharedPtr<FSlatePostBufferBlurProxy> SharedThisPin = TempWeakThis.Pin())
67   Записывает в SharedThisPin->GaussianBlurStrength_RenderThread значение GaussianBlurStrengthCopy
```

<a id="sym-1573207"></a>

## FSlate3DRenderer::FSlate3DRenderer

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 17 · function

```
FSlate3DRenderer::FSlate3DRenderer(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateRHIResourceManager> InResourceManager,bool bInUseGammaCorrection)
```

AST · строки 17–25

```
18 Инициализирует — : SlateFontServices( InSlateFontServices ) , ResourceManager( InResourceManager ) , bGammaCorrection(bInUseGammaCorrection)
22 Записывает в RenderTargetPolicy значение MakeShareable( new FSlateRHIRenderingPolicy( SlateFontServices, ResourceManager ) )
24 Записывает в ElementBatcher значение MakeUnique<FSlateElementBatcher>(RenderTargetPolicy.ToSharedRef())
```

<a id="sym-1573208"></a>

## FSlate3DRenderer::Cleanup

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 27 · function

```
void FSlate3DRenderer::Cleanup()
```

Передаёт управление BeginCleanup с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает BeginCleanup(this)
```

<a id="sym-1573209"></a>

## FSlate3DRenderer::SetUseGammaCorrection

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 32 · function

```
void FSlate3DRenderer::SetUseGammaCorrection(bool bInUseGammaCorrection)
```

Выполняет присваивание bGammaCorrection из bInUseGammaCorrection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в bGammaCorrection значение bInUseGammaCorrection
```

<a id="sym-1573210"></a>

## FSlate3DRenderer::SetApplyColorDeficiencyCorrection

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 37 · function

```
void FSlate3DRenderer::SetApplyColorDeficiencyCorrection(bool bInAllowColorDeficiencyCorrection)
```

Выполняет присваивание bAllowColorDeficiencyCorrection из bInAllowColorDeficiencyCorrection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в bAllowColorDeficiencyCorrection значение bInAllowColorDeficiencyCorrection
```

<a id="sym-1573211"></a>

## FSlate3DRenderer::AcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 42 · function

```
FSlateDrawBuffer & FSlate3DRenderer::AcquireDrawBuffer()
```

Границы Ctags · строки 42–60

```
44 Записывает в FreeBufferIndex значение (FreeBufferIndex + 1) % NUM_DRAW_BUFFERS
45 Объявляет — FSlateDrawBuffer* Buffer = &DrawBuffers[FreeBufferIndex];
47 Цикл с условием — while (!Buffer->Lock())
49   Вызывает FlushRenderingCommands()
51   Вызывает UE_LOGF(LogSlate, Log, "Slate: Had to block on waiting for a draw buffer")
52   Записывает в FreeBufferIndex значение (FreeBufferIndex + 1) % NumDrawBuffers
54   Записывает в Buffer значение &DrawBuffers[FreeBufferIndex]
57 Вызывает Buffer->ClearBuffer()
59 Возвращает *Buffer
```

<a id="sym-1573212"></a>

## FSlate3DRenderer::ReleaseDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 62 · function

```
void FSlate3DRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

AST · строки 62–82

```
64 Ветка препроцессора — #if DO_CHECK
65   Объявляет — bool bFound = false;
66   Цикл — for (int32 Index = 0; Index < NUM_DRAW_BUFFERS; ++Index)
68     Если (&DrawBuffers[Index] == &InWindowDrawBuffer)
70       Записывает в bFound значение true
71       Выходит из ближайшего цикла или switch — break;
74   Вызывает ensureMsgf(bFound, TEXT("It release a DrawBuffer that is not a member of the Slate3DRenderer"))
77 Вызывает ENQUEUE_RENDER_COMMAND(SlateReleaseDrawBufferCommand)( [DrawBuffer = &InWindowDrawBuffer](FRHICommandListImmediate& RHICmdList) { DrawBuffer->Unlock(FRDGBuilder::GetAsyncExecuteTask()); })
```

<a id="sym-1573213"></a>

## FSlate3DRenderer::ReleaseDrawBuffer::__anon8673ee3c0102

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 79 · function

```
FSlate3DRenderer::ReleaseDrawBuffer::__anon8673ee3c0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [DrawBuffer = &InWindowDrawBuffer]
80 Вызывает DrawBuffer->Unlock(FRDGBuilder::GetAsyncExecuteTask())
```

<a id="sym-1573214"></a>

## FSlate3DRenderer::DrawWindow_GameThread

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 84 · function

```
void FSlate3DRenderer::DrawWindow_GameThread(FSlateDrawBuffer & DrawBuffer)
```

AST · строки 84–114

```
86 Вызывает check( IsInGameThread() )
88 Объявляет — const TSharedRef<FSlateFontCache> FontCache = SlateFontServices->GetGameThreadFontCache();
90 Объявляет — const TArray<TSharedRef<FSlateWindowElementList>>& WindowElementLists = DrawBuffer.GetWindowElementLists();
92 Цикл — for (int32 WindowIndex = 0; WindowIndex < WindowElementLists.Num(); WindowIndex++)
94   Объявляет — FSlateWindowElementList& ElementList = *WindowElementLists[WindowIndex];
96   Объявляет — SWindow* Window = ElementList.GetPaintWindow();
98   Если (Window)
100     Объявляет — const FVector2D WindowSize = Window->GetSizeInScreen();
101     Если (WindowSize.X > 0.0 && WindowSize.Y > 0.0)
104       Вызывает ElementBatcher->AddElements(ElementList)
107       Вызывает FontCache->UpdateCache()
110       Вызывает ElementBatcher->ResetBatches()
```

<a id="sym-1573215"></a>

## FSlate3DRenderer::DrawWindowToTarget_RenderThread

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 116 · function

```
void FSlate3DRenderer::DrawWindowToTarget_RenderThread(FRDGBuilder & GraphBuilder,const FRenderThreadUpdateContext & Context)
```

AST · строки 116–192

```
118 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Stat_Slate_WidgetRendererRenderThread)
119 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, Slate3D, "SlateRenderToTarget")
121 Вызывает check(Context.RenderTarget)
123 Объявляет — const TArray<TSharedRef<FSlateWindowElementList>>& WindowsToDraw = Context.WindowDrawBuffer->GetWindowElementLists();
125 Объявляет — FRDGTexture* SlateElementsTexture = RegisterExternalTexture(GraphBuilder, Context.RenderTarget->GetRenderTargetTexture(), TEXT("SlateElementsTexture"));
126 Объявляет — const FIntPoint SlateElementsExtent = SlateElementsTexture->Desc.Extent;
128 Объявляет — FRDGTexture* SlateStencilTexture = nullptr;
129 Объявляет — bool bStencilClippingRequired = false;
131 Объявляет — TArray<FSlateElementsBuffers, FRDGArrayAllocator> SlateElementsBuffers;
132 Вызывает SlateElementsBuffers.Reserve(WindowsToDraw.Num())
134 Перебор — for (const TSharedRef<FSlateWindowElementList>& WindowElementList : WindowsToDraw)
136   Объявляет — FSlateBatchData& BatchData = WindowElementList->GetBatchData();
138   Вызывает SlateElementsBuffers.Emplace(BuildSlateElementsBuffers(GraphBuilder, BatchData))
140   Обновляет bStencilClippingRequired операцией |= с BatchData.IsStencilClippingRequired()
143 Если (bStencilClippingRequired)
145   Записывает в SlateStencilTexture значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(SlateElementsExtent, PF_DepthStencil, FClearValueBinding::DepthZero, GetSlateTransientDepthStencilFlags()), TEXT("SlateStencilTexture"))
150 Объявляет — ERenderTargetLoadAction ElementsLoadAction = Context.bClearTarget ? ERenderTargetLoadAction::EClear : ERenderTargetLoadAction::ELoad;
152 Объявляет — const auto ConsumeLoadAction = [] (ERenderTargetLoadAction& InOutLoadAction) { ERenderTargetLoadAction LoadAction = InOutLoadAction; InOutLoadAction = ERenderTargetLoadAction::ELoad; return LoadAction; };
159 Цикл — for (int32 WindowElementIndex = 0; WindowElementIndex < WindowsToDraw.Num(); ++WindowElementIndex)
161   Объявляет — const TSharedRef<FSlateWindowElementList>& WindowElementList = WindowsToDraw[WindowElementIndex];
163   Объявляет — FSlateBatchData& BatchData = WindowElementList->GetBatchData();
165   Если (BatchData.GetRenderBatches().IsEmpty())
167     Переходит к следующей итерации — continue;
170   Объявляет — const FVector ElementsOffset(Context.WindowDrawBuffer->ViewOffset, 0.0f);
171   Объявляет — const FMatrix ElementsMatrix(FTranslationMatrix::Make(ElementsOffset) * CreateSlateProjectionMatrix(SlateElementsExtent.X, SlateElementsExtent.Y));
173   Объявляет — FSlateDrawElementsPassInputs DrawElementsInputs = { .StencilTexture = SlateStencilTexture , .ElementsTexture = SlateElementsTexture , .ElementsLoadAction = ConsumeLoadAction(ElementsLoadAction) , .ElementsBuffers = SlateElementsBuffers[WindowElementIndex] , .ElementsMatrix = FMatrix44f(ElementsMatrix) , .ElementsOffset = FVector2f(ElementsOffset.X, ElementsOffset.Y) , .Time = FGameTime::CreateDilated(Context.RealTimeSeconds, Context.DeltaRealTimeSeconds, Context.WorldTimeSeconds, Context.DeltaTimeSeconds) , .bAllowGammaCorrection = bGammaCorrection };
185   Вызывает AddSlateDrawElementsPass(GraphBuilder, *RenderTargetPolicy, DrawElementsInputs, BatchData.GetRenderBatches(), BatchData.GetFirstRenderBatchIndex())
188 Если (ConsumeLoadAction(ElementsLoadAction) == ERenderTargetLoadAction::EClear)
190   Вызывает AddClearRenderTargetPass(GraphBuilder, SlateElementsTexture)
```

<a id="sym-1573216"></a>

## FSlate3DRenderer::DrawWindowToTarget_RenderThread::__anon8673ee3c0202

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.cpp, строка 153 · function

```
FSlate3DRenderer::DrawWindowToTarget_RenderThread::__anon8673ee3c0202(ERenderTargetLoadAction& InOutLoadAction)
```

Лямбда AST · строки 153–157

```
152 Захват лямбды — []
154 Объявляет — ERenderTargetLoadAction LoadAction = InOutLoadAction;
155 Записывает в InOutLoadAction значение ERenderTargetLoadAction::ELoad
156 Возвращает LoadAction
```

<a id="sym-1573217"></a>

## FSlate3DRenderer::FSlate3DRenderer

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 19 · prototype

```
FSlate3DRenderer::FSlate3DRenderer(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateRHIResourceManager> InResourceManager,bool bUseGammaCorrection=false)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573207)

<a id="sym-1573218"></a>

## FSlate3DRenderer::Cleanup

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 21 · prototype

```
void FSlate3DRenderer::Cleanup()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573208)

<a id="sym-1573219"></a>

## FSlate3DRenderer::SetUseGammaCorrection

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 23 · prototype

```
void FSlate3DRenderer::SetUseGammaCorrection(bool bUseGammaCorrection)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573209)

<a id="sym-1573220"></a>

## FSlate3DRenderer::SetApplyColorDeficiencyCorrection

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 24 · prototype

```
void FSlate3DRenderer::SetApplyColorDeficiencyCorrection(bool bApplyColorCorrection)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573210)

<a id="sym-1573221"></a>

## FSlate3DRenderer::AcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 26 · prototype

```
FSlateDrawBuffer & FSlate3DRenderer::AcquireDrawBuffer()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573211)

<a id="sym-1573222"></a>

## FSlate3DRenderer::ReleaseDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 27 · prototype

```
void FSlate3DRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & DrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573212)

<a id="sym-1573223"></a>

## FSlate3DRenderer::DrawWindow_GameThread

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 28 · prototype

```
void FSlate3DRenderer::DrawWindow_GameThread(FSlateDrawBuffer & DrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573214)

<a id="sym-1573224"></a>

## FSlate3DRenderer::DrawWindowToTarget_RenderThread

Source/Runtime/SlateRHIRenderer/Private/Slate3DRenderer.h, строка 29 · prototype

```
void FSlate3DRenderer::DrawWindowToTarget_RenderThread(FRDGBuilder & GraphBuilder,const struct FRenderThreadUpdateContext & Context)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573215)

<a id="sym-1573225"></a>

## FSlateAtlasedTextureResource::FSlateAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.cpp, строка 6 · function

```
FSlateAtlasedTextureResource::FSlateAtlasedTextureResource(UTexture * InTexture)
```

AST · строки 6–9

```
7 Инициализирует — : FSlateBaseUTextureResource(InTexture)
8 Пустое тело функции.
```

<a id="sym-1573226"></a>

## FSlateAtlasedTextureResource::~FSlateAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.cpp, строка 11 · function

```
FSlateAtlasedTextureResource::~FSlateAtlasedTextureResource()
```

AST · строки 11–18

```
13 Цикл — for ( FObjectResourceMap::TIterator ProxyIt(ProxyMap); ProxyIt; ++ProxyIt )
15   Объявляет — FSlateShaderResourceProxy* Proxy = ProxyIt.Value();
16   Операция — delete Proxy
```

<a id="sym-1573227"></a>

## FSlateAtlasedTextureResource::IsResourceValid

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.cpp, строка 20 · function

```
bool FSlateAtlasedTextureResource::IsResourceValid() const
```

AST · строки 20–23

```
22 Возвращает TextureObject && TextureObject->IsValidLowLevel()
```

<a id="sym-1573228"></a>

## FSlateAtlasedTextureResource::FindOrCreateAtlasedProxy

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.cpp, строка 25 · function

```
FSlateShaderResourceProxy * FSlateAtlasedTextureResource::FindOrCreateAtlasedProxy(UObject * InAtlasedObject,const FSlateAtlasData & AtlasData)
```

AST · строки 25–43

```
27 Объявляет — FSlateShaderResourceProxy* Proxy = ProxyMap.FindRef(InAtlasedObject);
28 Если ( Proxy == nullptr )
31   Объявляет — FVector2D ActualSize(TextureObject->GetSurfaceWidth() * AtlasData.SizeUV.X, TextureObject->GetSurfaceHeight() * AtlasData.SizeUV.Y);
33   Записывает в Proxy значение new FSlateShaderResourceProxy()
34   Записывает в Proxy->Resource значение this
35   Записывает в Proxy->ActualSize значение ActualSize.IntPoint()
36   Записывает в Proxy->StartUV значение FVector2f(AtlasData.StartUV)
37   Записывает в Proxy->SizeUV значение FVector2f(AtlasData.SizeUV)
39   Вызывает ProxyMap.Add(InAtlasedObject, Proxy)
42 Возвращает Proxy
```

<a id="sym-1573229"></a>

## FSlateAtlasedTextureResource::FSlateAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.h, строка 18 · prototype

```
FSlateAtlasedTextureResource::FSlateAtlasedTextureResource(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573225)

Комментарий исходника

```
Initializes a new atlased UTexture resource, the incoming texture should be the entire atlas.
```

<a id="sym-1573230"></a>

## FSlateAtlasedTextureResource::~FSlateAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.h, строка 21 · prototype

```
FSlateAtlasedTextureResource::~FSlateAtlasedTextureResource()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573226)

Комментарий исходника

```
Destructor
```

<a id="sym-1573231"></a>

## FSlateAtlasedTextureResource::IsResourceValid

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.h, строка 24 · prototype

```
bool FSlateAtlasedTextureResource::IsResourceValid() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573227)

Комментарий исходника

```
Begin FSlateShaderResource Interface
```

<a id="sym-1573232"></a>

## FSlateAtlasedTextureResource::FindOrCreateAtlasedProxy

Source/Runtime/SlateRHIRenderer/Private/SlateAtlasedTextureResource.h, строка 32 · prototype

```
FSlateShaderResourceProxy * FSlateAtlasedTextureResource::FindOrCreateAtlasedProxy(UObject * InAtlasedObject,const FSlateAtlasData & AtlasData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573228)

Комментарий исходника

```
Finds or creates the rendering proxy for a given atlas'ed object.
@param InAtlasedObject The atlased object to find a rendering proxy for.
@param InAtlasedObjectInterface The Interface pointer for the InAtlasedObject.
```

<a id="sym-1573233"></a>

## DEFINE_STAT

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.cpp, строка 5 · prototype

```
DEFINE_STAT(STAT_SlateVertexBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1573234"></a>

## TSlateElementVertexBuffer::TSlateElementVertexBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 24 · function

```
TSlateElementVertexBuffer::TSlateElementVertexBuffer()
```

AST · строки 24–28

```
25 Инициализирует — : BufferSize(0) , MinBufferSize(0) , BufferUsageSize(0)
28 Пустое тело функции.
```

<a id="sym-1573235"></a>

## TSlateElementVertexBuffer::~TSlateElementVertexBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 30 · prototype

```
TSlateElementVertexBuffer::~TSlateElementVertexBuffer()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573236"></a>

## TSlateElementVertexBuffer::Init

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 32 · function

```
void TSlateElementVertexBuffer::Init(int32 MinNumVertices)
```

AST · строки 32–44

```
34 Записывает в MinBufferSize значение sizeof(VertexType) * FMath::Max( MinNumVertices, 100 )
36 Если ( IsInRenderingThread() )
38   Вызывает InitResource(FRHICommandListImmediate::Get())
40 Иначе
42   Вызывает BeginInitResource(this)
```

<a id="sym-1573237"></a>

## TSlateElementVertexBuffer::Destroy

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 46 · function

```
void TSlateElementVertexBuffer::Destroy()
```

AST · строки 46–56

```
48 Если ( IsInRenderingThread() )
50   Вызывает ReleaseResource()
52 Иначе
54   Вызывает BeginReleaseResource(this)
```

<a id="sym-1573238"></a>

## TSlateElementVertexBuffer::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 59 · function

```
void TSlateElementVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST с фрагментами · строки 59–77

```
61 Если ( !IsValidRef(VertexBufferRHI) )
63   Вызывает check( MinBufferSize > 0 )
65   Вызывает SetBufferSize(MinBufferSize)
67   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("SlateElementVertices"), MinBufferSize) .AddUsage(EBufferUsageFlags::Dynamic) .DetermineInitialState();
72   Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
75   Вызывает check(IsValidRef(VertexBufferRHI))
```

<a id="sym-1573239"></a>

## TSlateElementVertexBuffer::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 80 · function

```
void TSlateElementVertexBuffer::ReleaseRHI()
```

AST · строки 80–84

```
82 Вызывает VertexBufferRHI.SafeRelease()
83 Вызывает SetBufferSize(0)
```

<a id="sym-1573240"></a>

## TSlateElementVertexBuffer::GetFriendlyName

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 87 · function

```
FString TSlateElementVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "SlateElementVertices". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TEXT("SlateElementVertices")
```

<a id="sym-1573241"></a>

## TSlateElementVertexBuffer::GetBufferSize

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 90 · function

```
int32 TSlateElementVertexBuffer::GetBufferSize() const
```

AST · строки 90–90

```
90 Возвращает BufferSize
```

<a id="sym-1573242"></a>

## TSlateElementVertexBuffer::GetBufferUsageSize

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 93 · function

```
int32 TSlateElementVertexBuffer::GetBufferUsageSize() const
```

AST · строки 93–93

```
93 Возвращает BufferUsageSize
```

<a id="sym-1573243"></a>

## TSlateElementVertexBuffer::ResetBufferUsage

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 96 · function

```
void TSlateElementVertexBuffer::ResetBufferUsage()
```

Выполняет присваивание BufferUsageSize из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в BufferUsageSize значение 0
```

<a id="sym-1573244"></a>

## TSlateElementVertexBuffer::PreFillBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 99 · function

```
void TSlateElementVertexBuffer::PreFillBuffer(FRHICommandListBase & RHICmdList,int32 RequiredVertexCount,bool bShrinkToMinSize)
```

AST · строки 99–119

```
101 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlatePreFullBufferTime)
103 Если (RequiredVertexCount > 0 )
105   Ветка препроцессора — #if !SLATE_USE_32BIT_INDICES
107     Вызывает checkf(RequiredVertexCount < 0xFFFF, TEXT("Slate vertex buffer is too large (%d) to work with uint16 indices"), RequiredVertexCount)
109   Объявляет — int32 RequiredBufferSize = RequiredVertexCount*sizeof(VertexType);
112   Если (RequiredBufferSize > GetBufferSize() || bShrinkToMinSize)
114     Вызывает ResizeBuffer(RHICmdList, RequiredBufferSize)
117   Записывает в BufferUsageSize значение RequiredBufferSize
```

<a id="sym-1573245"></a>

## TSlateElementVertexBuffer::GetMinBufferSize

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 121 · function

```
int32 TSlateElementVertexBuffer::GetMinBufferSize() const
```

AST · строки 121–121

```
121 Возвращает MinBufferSize
```

<a id="sym-1573246"></a>

## TSlateElementVertexBuffer::ResizeBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 125 · function

```
void TSlateElementVertexBuffer::ResizeBuffer(FRHICommandListBase & RHICmdList,int32 NewSizeBytes)
```

AST · строки 125–146

```
127 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Slate_RTResizeBuffer)
129 Объявляет — int32 FinalSize = FMath::Max( NewSizeBytes, MinBufferSize );
131 Если (FinalSize != 0 && FinalSize != BufferSize)
133   Вызывает VertexBufferRHI.SafeRelease()
135   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("SlateElementVertices"), FinalSize) .AddUsage(EBufferUsageFlags::Dynamic) .DetermineInitialState();
140   Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
142   Вызывает check(IsValidRef(VertexBufferRHI))
144   Вызывает SetBufferSize(FinalSize)
```

<a id="sym-1573247"></a>

## TSlateElementVertexBuffer::SetBufferSize

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 148 · function

```
void TSlateElementVertexBuffer::SetBufferSize(int32 NewBufferSize)
```

AST · строки 148–153

```
150 Вызывает DEC_MEMORY_STAT_BY(STAT_SlateVertexBufferMemory, BufferSize)
151 Записывает в BufferSize значение NewBufferSize
152 Вызывает INC_MEMORY_STAT_BY(STAT_SlateVertexBufferMemory, BufferSize)
```

<a id="sym-1573248"></a>

## TSlateElementVertexBuffer::TSlateElementVertexBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 166 · prototype

```
TSlateElementVertexBuffer::TSlateElementVertexBuffer(const TSlateElementVertexBuffer &)
```

Комментарий исходника

```
Hidden copy methods.
```

<a id="sym-1573249"></a>

## TSlateElementVertexBuffer::operator =

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 167 · prototype

```
void TSlateElementVertexBuffer::operator =(const TSlateElementVertexBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1573250"></a>

## FSlateStencilClipVertexBuffer::FSlateStencilClipVertexBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 174 · function

```
FSlateStencilClipVertexBuffer::FSlateStencilClipVertexBuffer()
```

AST · строки 174–175

```
175 Пустое тело функции.
```

<a id="sym-1573251"></a>

## FSlateStencilClipVertexBuffer::~FSlateStencilClipVertexBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 177 · prototype

```
FSlateStencilClipVertexBuffer::~FSlateStencilClipVertexBuffer()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573252"></a>

## FSlateStencilClipVertexBuffer::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 180 · function

```
void FSlateStencilClipVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 180–191

```
182 Если (!IsValidRef(VertexBufferRHI))
184   Объявляет — const uint32 Verts[] = { 0, 1, 2, 3 };
186   Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("SlateStencilClipVertexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Verts))
189   Вызывает check(IsValidRef(VertexBufferRHI))
```

<a id="sym-1573253"></a>

## FSlateStencilClipVertexBuffer::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 194 · function

```
void FSlateStencilClipVertexBuffer::ReleaseRHI()
```

Передаёт управление VertexBufferRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает VertexBufferRHI.SafeRelease()
```

<a id="sym-1573254"></a>

## FSlateStencilClipVertexBuffer::GetFriendlyName

Source/Runtime/SlateRHIRenderer/Private/SlateElementVertexBuffer.h, строка 200 · function

```
FString FSlateStencilClipVertexBuffer::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "SlateElementVertices". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает TEXT("SlateElementVertices")
```

<a id="sym-1573255"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SlateRHIRenderer/Private/SlateFontBlueprintLibrary.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSlateFontBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1573256"></a>

## USlateFontBlueprintLibrary::MakeSlateFontInfo

Source/Runtime/SlateRHIRenderer/Private/SlateFontBlueprintLibrary.cpp, строка 12 · function

```
FSlateFontInfo USlateFontBlueprintLibrary::MakeSlateFontInfo(const UObject * FontObject,UObject * FontMaterial,FFontOutlineSettings OutlineSettings,FName TypefaceFontName,float Size,int32 LetterSpacing,float SkewAmount,bool bForceMonospaced,bool bMaterialIsStencil,float MonospacedWidth)
```

AST с фрагментами · строки 12–44

```
14 Объявляет — FSlateFontInfo SlateFontInfo = FSlateFontInfo();
15 Записывает в SlateFontInfo.FontObject значение FontObject
16 Записывает в SlateFontInfo.FontMaterial значение FontMaterial
17 Записывает в SlateFontInfo.OutlineSettings значение OutlineSettings
18 Записывает в SlateFontInfo.TypefaceFontName значение TypefaceFontName
19 Записывает в SlateFontInfo.Size значение Size
20 Записывает в SlateFontInfo.LetterSpacing значение LetterSpacing
21 Записывает в SlateFontInfo.SkewAmount значение SkewAmount
22 Записывает в SlateFontInfo.bForceMonospaced значение bForceMonospaced
23 Записывает в SlateFontInfo.bMaterialIsStencil значение bMaterialIsStencil
24 Записывает в SlateFontInfo.MonospacedWidth значение MonospacedWidth
26 Если (FontMaterial && !FontMaterial->IsA<UMaterialInterface>())
28   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
29     Если (FFrame::GetThreadLocalTopStackFrame() && FFrame::GetThreadLocalTopStackFrame()->Object)
31       Объявляет — FText ErrorMessage = FText::FromString(TEXT("Font Material is not of type material. Either remove the reference or replace it with an object of type material."));
32       Объявляет — const FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::FatalError, ErrorMessage);
33       Вызывает FBlueprintCoreDelegates::ThrowScriptException(FFrame::GetThreadLocalTopStackFrame()->Object, *FFrame::GetThreadLocalTopStackFrame(), ExceptionInfo)
35     Фрагмент с неоднозначным синтаксисом — else
38   Вызывает UE_LOGF(LogSlateFontBlueprint, Warning, "Font Material is not of type material. It will be replaced with an empty material.")
40   Записывает в SlateFontInfo.FontMaterial значение nullptr
43 Возвращает SlateFontInfo
```

<a id="sym-1573257"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SlateRHIRenderer/Private/SlateFontBlueprintLibrary.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateFontBlueprint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1573258"></a>

## USlateFontBlueprintLibrary::MakeSlateFontInfo

Source/Runtime/SlateRHIRenderer/Private/SlateFontBlueprintLibrary.h, строка 19 · prototype

```
FSlateFontInfo USlateFontBlueprintLibrary::MakeSlateFontInfo(const UObject * FontObject,UObject * FontMaterial,FFontOutlineSettings OutlineSettings,FName TypefaceFontName,float Size=24.0f,int32 LetterSpacing=0,float SkewAmount=0.0f,bool bForceMonospaced=false,bool bMaterialIsStencil=false,float MonospacedWidth=1.0f)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573256)

Комментарий исходника

```
TODO: add deprecation in a second step to make migration process easier
UFUNCTION(BlueprintPure, Category = "Slate Font", meta = (DeprecatedFunction, DeprecationMessage = "MakeSlateFontInfo from SlateFontBlueprintLibrary has been deprecated, use MakeSlateFontInfo from SlateFontInfoBlueprintLibrary instead."))
```

<a id="sym-1573259"></a>

## SlateMaterialResource::CheckInvalidUMaterial

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 15 · function

```
void SlateMaterialResource::CheckInvalidUMaterial(const UMaterialInterface & InMaterialResource,const FName & InDebugName)
```

AST · строки 15–39

```
17 Если (GSlateCheckUObjectRenderResources)
19   Объявляет — bool bIsValidLowLevel = InMaterialResource.IsValidLowLevelFast(false);
20   Если (!bIsValidLowLevel || !IsValid(&InMaterialResource) || InMaterialResource.GetClass() == UMaterialInterface::StaticClass())
22     Вызывает UE_LOGF(LogSlate, Error, "Material '%ls' is not valid. PendingKill:'%d'. ValidLowLevelFast:'%d'. InvalidClass:'%d'" , *InDebugName.ToString() , (bIsValidLowLevel ? !IsValid(&InMaterialResource) : false) , bIsValidLowLevel , (bIsValidLowLevel ? InMaterialResource.GetClass() == UMaterialInterface::StaticClass() : false))
28     Объявляет — const TCHAR* Message = TEXT("We detected an invalid resource in FSlateMaterialResource. Check the log for more detail.");
29     Если (GSlateCheckUObjectRenderResourcesShouldLogFatal)
31       Вызывает UE_LOGF(LogSlate, Fatal, "%ls", Message)
33     Иначе
35       Вызывает ensureAlwaysMsgf(false, TEXT("%s"), Message)
```

<a id="sym-1573260"></a>

## SlateMaterialResource::CheckInvalidMaterialProxy

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 41 · function

```
void SlateMaterialResource::CheckInvalidMaterialProxy(const FMaterialRenderProxy * MaterialProxy,const FName & InDebugName)
```

AST · строки 41–64

```
43 Если (GSlateCheckUObjectRenderResources)
45   Если (MaterialProxy == nullptr || MaterialProxy->IsDeleted() || MaterialProxy->IsMarkedForGarbageCollection())
47     Вызывает UE_LOGF(LogSlate, Error, "Material '%ls' Render Proxy is: nullptr:'%d'. Deleted:'%d'. Marked for GC:'%d'" , *InDebugName.ToString() , (MaterialProxy == nullptr) , (MaterialProxy ? MaterialProxy->IsDeleted() : false) , (MaterialProxy ? MaterialProxy->IsMarkedForGarbageCollection() : false))
53     Объявляет — const TCHAR* Message = TEXT("We detected an invalid resource render proxy in FSlateMaterialResource. Check the log for more detail.");
54     Если (GSlateCheckUObjectRenderResourcesShouldLogFatal)
56       Вызывает UE_LOGF(LogSlate, Fatal, "%ls", Message)
58     Иначе
60       Вызывает ensureAlwaysMsgf(false, TEXT("%s"), Message)
```

<a id="sym-1573261"></a>

## FSlateMaterialResource::FSlateMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 69 · function

```
FSlateMaterialResource::FSlateMaterialResource(const UMaterialInterface & InMaterialResource,const FVector2f InImageSize,FSlateShaderResource * InTextureMask)
```

AST · строки 69–125

```
70 Инициализирует — : MaterialObject( &InMaterialResource) , SlateProxy( new FSlateShaderResourceProxy ) , TextureMaskResource( InTextureMask ) , Width(FMath::RoundToInt(InImageSize.X)) , Height(FMath::RoundToInt(InImageSize.Y)) , CachedSlatePostBuffers(ESlatePostRT::None) , CachedUsesVirtualTextures(false)
78 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
79   Вызывает SlateMaterialResource::CheckInvalidUMaterial(InMaterialResource, NAME_None)
81   Записывает в MaterialProxy значение InMaterialResource.GetRenderProxy()
83   Записывает в MaterialObjectWeakPtr значение MaterialObject
84   Вызывает UpdateMaterialName()
86   Вызывает SlateMaterialResource::CheckInvalidMaterialProxy(MaterialProxy, DebugName)
87   Ветка препроцессора — #else
88     Записывает в MaterialProxy значение InMaterialResource.GetRenderProxy()
91 Записывает в SlateProxy->ActualSize значение InImageSize.IntPoint()
92 Записывает в SlateProxy->Resource значение this
94 Если (MaterialObject && (IsInRenderingThread() || IsInGameThread()))
96   Объявляет — TArray<UTexture*> OutUsedTextures;
97   Вызывает MaterialObject->GetUsedTextures(OutUsedTextures)
99   Записывает в CachedSlatePostBuffers значение ESlatePostRT::None
101   Если (const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get())
103     Перебор — for (const UTexture* OutUsedTexture : OutUsedTextures)
105       Перебор — for (const TPair<ESlatePostRT, FSlatePostSettings>& SlatePostSetting : RendererSettings->GetSlatePostSettings())
107         Объявляет — const ESlatePostRT SlatePostBitflag = SlatePostSetting.Key;
108         Объявляет — const FSlatePostSettings& SlatePostSettingValue = SlatePostSetting.Value;
110         Если (SlatePostSettingValue.bEnabled && OutUsedTexture && OutUsedTexture->GetPathName() == SlatePostSettingValue.GetPathToSlatePostRT())
112           Обновляет CachedSlatePostBuffers операцией |= с SlatePostBitflag
116       Обновляет CachedUsesVirtualTextures операцией |= с (OutUsedTexture && OutUsedTexture->IsCurrentlyVirtualTextured())
121 Если (MaterialProxy && (MaterialProxy->IsDeleted() || MaterialProxy->IsMarkedForGarbageCollection()))
123   Записывает в MaterialProxy значение nullptr
```

<a id="sym-1573262"></a>

## FSlateMaterialResource::~FSlateMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 127 · function

```
FSlateMaterialResource::~FSlateMaterialResource()
```

AST · строки 127–133

```
129 Если (SlateProxy)
131   Операция — delete SlateProxy
```

<a id="sym-1573263"></a>

## FSlateMaterialResource::GetUsedSlatePostBuffers

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 135 · function

```
ESlatePostRT FSlateMaterialResource::GetUsedSlatePostBuffers() const
```

AST · строки 135–138

```
137 Возвращает CachedSlatePostBuffers
```

<a id="sym-1573264"></a>

## FSlateMaterialResource::RequiresVirtualTextureFeedback

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 140 · function

```
bool FSlateMaterialResource::RequiresVirtualTextureFeedback() const
```

AST · строки 140–143

```
142 Возвращает CachedUsesVirtualTextures
```

<a id="sym-1573265"></a>

## FSlateMaterialResource::IsResourceValid

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 145 · function

```
bool FSlateMaterialResource::IsResourceValid() const
```

AST · строки 145–154

```
147 Если (MaterialProxy && MaterialObject)
150   Возвращает MaterialProxy == MaterialObject->GetRenderProxy()
153 Возвращает true
```

<a id="sym-1573266"></a>

## FSlateMaterialResource::UpdateMaterial

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 156 · function

```
void FSlateMaterialResource::UpdateMaterial(const UMaterialInterface & InMaterialResource,const FVector2f InImageSize,FSlateShaderResource * InTextureMask)
```

AST · строки 156–212

```
158 Записывает в MaterialObject значение ensure(IsValid(&InMaterialResource) && InMaterialResource.IsValidLowLevelFast(false)) ? &InMaterialResource : nullptr
159 Записывает в MaterialProxy значение MaterialObject ? MaterialObject->GetRenderProxy() : nullptr
161 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
162   Вызывает SlateMaterialResource::CheckInvalidUMaterial(InMaterialResource, DebugName)
164   Записывает в MaterialObjectWeakPtr значение MaterialObject
165   Вызывает UpdateMaterialName()
167   Вызывает SlateMaterialResource::CheckInvalidMaterialProxy(MaterialProxy, DebugName)
170 Если (MaterialObject && (IsInRenderingThread() || IsInGameThread()))
173   Объявляет — TArray<UTexture*> OutUsedTextures;
174   Вызывает MaterialObject->GetUsedTextures(OutUsedTextures)
176   Записывает в CachedSlatePostBuffers значение ESlatePostRT::None
177   Если (const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get())
179     Перебор — for (const UTexture* OutUsedTexture : OutUsedTextures)
181       Перебор — for (const TPair<ESlatePostRT, FSlatePostSettings>& SlatePostSetting : RendererSettings->GetSlatePostSettings())
183         Объявляет — const ESlatePostRT SlatePostBitflag = SlatePostSetting.Key;
184         Объявляет — const FSlatePostSettings& SlatePostSettingValue = SlatePostSetting.Value;
186         Если (SlatePostSettingValue.bEnabled && OutUsedTexture && OutUsedTexture->GetPathName() == SlatePostSettingValue.GetPathToSlatePostRT())
188           Обновляет CachedSlatePostBuffers операцией |= с SlatePostBitflag
195 Если (MaterialProxy && (MaterialProxy->IsDeleted() || MaterialProxy->IsMarkedForGarbageCollection()))
197   Записывает в MaterialProxy значение nullptr
200 Если (!SlateProxy)
202   Записывает в SlateProxy значение new FSlateShaderResourceProxy
205 Записывает в TextureMaskResource значение InTextureMask
207 Записывает в SlateProxy->ActualSize значение InImageSize.IntPoint()
208 Записывает в SlateProxy->Resource значение this
210 Записывает в Width значение FMath::RoundToInt(InImageSize.X)
211 Записывает в Height значение FMath::RoundToInt(InImageSize.Y)
```

<a id="sym-1573267"></a>

## FSlateMaterialResource::ResetMaterial

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 214 · function

```
void FSlateMaterialResource::ResetMaterial()
```

AST · строки 214–234

```
216 Записывает в MaterialObject значение nullptr
217 Записывает в MaterialProxy значение nullptr
219 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
220   Записывает в MaterialObjectWeakPtr значение nullptr
221   Вызывает UpdateMaterialName()
224 Записывает в CachedSlatePostBuffers значение ESlatePostRT::None
226 Записывает в TextureMaskResource значение nullptr
227 Если (SlateProxy)
229   Операция — delete SlateProxy
231 Записывает в SlateProxy значение nullptr
232 Записывает в Width значение 0
233 Записывает в Height значение 0
```

<a id="sym-1573268"></a>

## FSlateMaterialResource::UpdateMaterialName

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 237 · function

```
void FSlateMaterialResource::UpdateMaterialName()
```

AST · строки 237–253

```
239 Объявляет — const UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(MaterialObject);
240 Если (MID && MID->Parent)
243   Записывает в DebugName значение MID->Parent->GetFName()
245 Иначе
245   Если (MaterialObject)
247     Записывает в DebugName значение MaterialObject->GetFName()
249   Иначе
251     Записывает в DebugName значение NAME_None
```

<a id="sym-1573269"></a>

## FSlateMaterialResource::CheckForStaleResources

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.cpp, строка 255 · function

```
void FSlateMaterialResource::CheckForStaleResources() const
```

AST · строки 255–265

```
257 Если (DebugName != NAME_None)
260   Объявляет — const bool bEvenIfPendingKill = true;
262   Объявляет — const bool bThreadSafe = true;
263   Вызывает checkf(MaterialObjectWeakPtr.IsValid(bEvenIfPendingKill, bThreadSafe), TEXT("Material %s has become invalid.  This means the resource was garbage collected while slate was using it"), *DebugName.ToString())
```

<a id="sym-1573270"></a>

## FSlateMaterialResource::FSlateMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 17 · prototype

```
FSlateMaterialResource::FSlateMaterialResource(const UMaterialInterface & InMaterialResource,const FVector2f InImageSize,FSlateShaderResource * InTextureMask=nullptr)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573261)

<a id="sym-1573271"></a>

## FSlateMaterialResource::~FSlateMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 18 · prototype

```
FSlateMaterialResource::~FSlateMaterialResource()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573262)

<a id="sym-1573272"></a>

## FSlateMaterialResource::GetWidth

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 21 · function

```
uint32 FSlateMaterialResource::GetWidth() const
```

AST · строки 21–21

```
21 Возвращает Width
```

<a id="sym-1573273"></a>

## FSlateMaterialResource::GetHeight

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 22 · function

```
uint32 FSlateMaterialResource::GetHeight() const
```

AST · строки 22–22

```
22 Возвращает Height
```

<a id="sym-1573274"></a>

## FSlateMaterialResource::GetType

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 23 · function

```
ESlateShaderResource::Type FSlateMaterialResource::GetType() const
```

AST · строки 23–23

```
23 Возвращает ESlateShaderResource::Material
```

<a id="sym-1573275"></a>

## FSlateMaterialResource::GetUsedSlatePostBuffers

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 24 · prototype

```
ESlatePostRT FSlateMaterialResource::GetUsedSlatePostBuffers() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573263)

<a id="sym-1573276"></a>

## FSlateMaterialResource::RequiresVirtualTextureFeedback

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 25 · prototype

```
bool FSlateMaterialResource::RequiresVirtualTextureFeedback() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573264)

<a id="sym-1573277"></a>

## FSlateMaterialResource::IsResourceValid

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 26 · prototype

```
bool FSlateMaterialResource::IsResourceValid() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573265)

<a id="sym-1573278"></a>

## FSlateMaterialResource::UpdateMaterial

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 29 · prototype

```
void FSlateMaterialResource::UpdateMaterial(const UMaterialInterface & InMaterialResource,const FVector2f InImageSize,FSlateShaderResource * InTextureMask)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573266)

<a id="sym-1573279"></a>

## FSlateMaterialResource::ResetMaterial

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 30 · prototype

```
void FSlateMaterialResource::ResetMaterial()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573267)

<a id="sym-1573280"></a>

## FSlateMaterialResource::GetRenderProxy

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 33 · function

```
FMaterialRenderProxy * FSlateMaterialResource::GetRenderProxy() const
```

AST · строки 33–33

```
33 Возвращает MaterialProxy
```

<a id="sym-1573281"></a>

## FSlateMaterialResource::GetMaterialObject

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 36 · function

```
const UMaterialInterface * FSlateMaterialResource::GetMaterialObject() const
```

AST · строки 36–39

```
38 Возвращает MaterialObject
```

<a id="sym-1573282"></a>

## FSlateMaterialResource::GetResourceProxy

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 42 · function

```
FSlateShaderResourceProxy * FSlateMaterialResource::GetResourceProxy() const
```

AST · строки 42–42

```
42 Возвращает SlateProxy
```

<a id="sym-1573283"></a>

## FSlateMaterialResource::GetTextureMaskResource

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 44 · function

```
FSlateShaderResource * FSlateMaterialResource::GetTextureMaskResource() const
```

AST · строки 44–44

```
44 Возвращает TextureMaskResource
```

<a id="sym-1573284"></a>

## FSlateMaterialResource::CheckForStaleResources

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 47 · prototype

```
void FSlateMaterialResource::CheckForStaleResources() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573269)

<a id="sym-1573285"></a>

## FSlateMaterialResource::UpdateMaterialName

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialResource.h, строка 75 · prototype

```
void FSlateMaterialResource::UpdateMaterialName()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573268)

<a id="sym-1573286"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 12 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSlateMaterialShaderVS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1573287"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 13 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSlateMaterialShaderPS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1573288"></a>

## FSlateMaterialShaderVS::FSlateMaterialShaderVS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 15 · function

```
FSlateMaterialShaderVS::FSlateMaterialShaderVS(const FMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 15–17

```
16 Инициализирует — : FMaterialShader(Initializer)
17 Пустое тело функции.
```

<a id="sym-1573289"></a>

## FSlateMaterialShaderVS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 19 · function

```
void FSlateMaterialShaderVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 19–27

```
22 Вызывает OutEnvironment.SetDefine( TEXT("USE_MATERIALS"), 1 )
23 Вызывает OutEnvironment.SetDefine( TEXT("NUM_CUSTOMIZED_UVS"), Parameters.MaterialParameters.NumCustomizedUVs )
24 Вызывает OutEnvironment.SetDefine(TEXT("HAS_SCREEN_POSITION"), (bool)Parameters.MaterialParameters.bHasVertexPositionOffsetConnected)
26 Вызывает FMaterialShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
```

<a id="sym-1573290"></a>

## FSlateMaterialShaderVS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 29 · function

```
bool FSlateMaterialShaderVS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

Результат определяет оператор == для левого операнда Parameters.MaterialParameters.MaterialDomain и правого операнда MD_UI.

AST · строки 29–32

```
31 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_UI
```

<a id="sym-1573291"></a>

## FSlateMaterialShaderVS::SetMaterialShaderParameters

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 34 · function

```
void FSlateMaterialShaderVS::SetMaterialShaderParameters(FMeshDrawSingleShaderBindings & ShaderBindings,const FSceneInterface * Scene,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

AST · строки 34–46

```
41 Объявляет — const auto& ViewUniformBufferParameter = GetUniformBufferParameter<FViewUniformShaderParameters>();
42 Вызывает ShaderBindings.Add(ViewUniformBufferParameter, ViewUniformBuffer)
44 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Scene ? Scene->GetFeatureLevel() : GMaxRHIFeatureLevel;
45 Вызывает FMaterialShader::GetShaderBindings(Scene, FeatureLevel, *MaterialRenderProxy, *Material, ShaderBindings)
```

<a id="sym-1573292"></a>

## FSlateMaterialShaderPS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 48 · function

```
bool FSlateMaterialShaderPS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

Результат определяет оператор == для левого операнда Parameters.MaterialParameters.MaterialDomain и правого операнда MD_UI.

AST · строки 48–51

```
50 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_UI
```

<a id="sym-1573293"></a>

## FSlateMaterialShaderPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 54 · function

```
void FSlateMaterialShaderPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 54–61

```
57 Вызывает OutEnvironment.SetDefine( TEXT("USE_MATERIALS"), 1 )
58 Вызывает OutEnvironment.SetDefine( TEXT("NUM_CUSTOMIZED_UVS"), Parameters.MaterialParameters.NumCustomizedUVs)
60 Вызывает FMaterialShader::ModifyCompilationEnvironment( Parameters, OutEnvironment )
```

<a id="sym-1573294"></a>

## FSlateMaterialShaderPS::FSlateMaterialShaderPS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 63 · function

```
FSlateMaterialShaderPS::FSlateMaterialShaderPS(const FMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

AST · строки 63–72

```
64 Инициализирует — : FMaterialShader(Initializer)
66 Вызывает ShaderParams.Bind(Initializer.ParameterMap, TEXT("ShaderParams"))
67 Вызывает ShaderParams2.Bind(Initializer.ParameterMap, TEXT("ShaderParams2"))
68 Вызывает GammaAndAlphaValues.Bind(Initializer.ParameterMap, TEXT("GammaAndAlphaValues"))
69 Вызывает DrawFlags.Bind(Initializer.ParameterMap, TEXT("DrawFlags"))
70 Вызывает AdditionalTextureParameter.Bind(Initializer.ParameterMap, TEXT("ElementTexture"))
71 Вызывает TextureParameterSampler.Bind(Initializer.ParameterMap, TEXT("ElementTextureSampler"))
```

<a id="sym-1573295"></a>

## FSlateMaterialShaderPS::SetMaterialShaderParameters

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 74 · function

```
void FSlateMaterialShaderPS::SetMaterialShaderParameters(FMeshDrawSingleShaderBindings & ShaderBindings,const FSceneInterface * Scene,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material,const FShaderParams & InShaderParams)
```

AST · строки 74–90

```
82 Вызывает ShaderBindings.Add(ShaderParams, (FVector4f)InShaderParams.PixelParams)
83 Вызывает ShaderBindings.Add(ShaderParams2, (FVector4f)InShaderParams.PixelParams2)
85 Объявляет — const auto& ViewUniformBufferParameter = GetUniformBufferParameter<FViewUniformShaderParameters>();
86 Вызывает ShaderBindings.Add(ViewUniformBufferParameter, ViewUniformBuffer)
88 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Scene ? Scene->GetFeatureLevel() : GMaxRHIFeatureLevel;
89 Вызывает FMaterialShader::GetShaderBindings(Scene, FeatureLevel, *MaterialRenderProxy, *Material, ShaderBindings)
```

<a id="sym-1573296"></a>

## FSlateMaterialShaderPS::SetAdditionalTexture

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 92 · function

```
void FSlateMaterialShaderPS::SetAdditionalTexture(FMeshDrawSingleShaderBindings & ShaderBindings,FRHITexture * InTexture,const FSamplerStateRHIRef SamplerState)
```

Передаёт управление ShaderBindings.AddTexture с аргументами AdditionalTextureParameter, TextureParameterSampler, SamplerState, InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает ShaderBindings.AddTexture(AdditionalTextureParameter, TextureParameterSampler, SamplerState, InTexture)
```

<a id="sym-1573297"></a>

## FSlateMaterialShaderPS::SetDisplayGammaAndContrast

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 97 · function

```
void FSlateMaterialShaderPS::SetDisplayGammaAndContrast(FMeshDrawSingleShaderBindings & ShaderBindings,float InDisplayGamma,float InContrast)
```

AST · строки 97–102

```
99 Объявляет — FVector4f InGammaValues(2.2f / InDisplayGamma, 1.0f / InDisplayGamma, 0.0f, InContrast);
101 Вызывает ShaderBindings.Add(GammaAndAlphaValues, InGammaValues)
```

<a id="sym-1573298"></a>

## FSlateMaterialShaderPS::SetDrawFlags

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 104 · function

```
void FSlateMaterialShaderPS::SetDrawFlags(FMeshDrawSingleShaderBindings & ShaderBindings,ESlateShader InShaderType,bool bDrawDisabledEffect)
```

AST · строки 104–109

```
106 Объявляет — FUintVector4 InDrawFlags((bDrawDisabledEffect ? 1u : 0u), uint32(InShaderType), 0, 0);
108 Вызывает ShaderBindings.Add(DrawFlags, InDrawFlags)
```

<a id="sym-1573299"></a>

## IMPLEMENT_SLATE_VERTEXMATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 116 · prototype

```
IMPLEMENT_SLATE_VERTEXMATERIALSHADER_TYPE(true)
```

[Одноимённые определения макроса](macros.md#macro-675)

Комментарий исходника

```
Instancing vertex shader
```

<a id="sym-1573300"></a>

## IMPLEMENT_SLATE_VERTEXMATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 118 · prototype

```
IMPLEMENT_SLATE_VERTEXMATERIALSHADER_TYPE(false)
```

[Одноимённые определения макроса](macros.md#macro-675)

Комментарий исходника

```
Non instancing vertex shader
```

<a id="sym-1573301"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 125 · prototype

```
Custom IMPLEMENT_SLATE_MATERIALSHADER_TYPE(Default)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573302"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 126 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(Border)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573303"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 127 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(GrayscaleFont)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573304"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 128 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(ColorFont)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573305"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 129 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(RoundedBox)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573306"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 130 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(SdfFont)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573307"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 131 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(MsdfFont)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573308"></a>

## IMPLEMENT_SLATE_MATERIALSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.cpp, строка 132 · prototype

```
IMPLEMENT_SLATE_MATERIALSHADER_TYPE(Dynamic)
```

[Одноимённые определения макроса](macros.md#macro-673)

<a id="sym-1573309"></a>

## FSlateMaterialShaderVS::DECLARE_TYPE_LAYOUT

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 16 · prototype

```
FSlateMaterialShaderVS::DECLARE_TYPE_LAYOUT(FSlateMaterialShaderVS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1573310"></a>

## FSlateMaterialShaderVS::FSlateMaterialShaderVS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 18 · function

```
FSlateMaterialShaderVS::FSlateMaterialShaderVS()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1573311"></a>

## FSlateMaterialShaderVS::FSlateMaterialShaderVS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 19 · prototype

```
FSlateMaterialShaderVS::FSlateMaterialShaderVS(const FMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573288)

<a id="sym-1573312"></a>

## FSlateMaterialShaderVS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 21 · prototype

```
void FSlateMaterialShaderVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573289)

<a id="sym-1573313"></a>

## FSlateMaterialShaderVS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 23 · prototype

```
bool FSlateMaterialShaderVS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573290)

<a id="sym-1573314"></a>

## FSlateMaterialShaderVS::SetMaterialShaderParameters

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 25 · prototype

```
void FSlateMaterialShaderVS::SetMaterialShaderParameters(FMeshDrawSingleShaderBindings & ShaderBindings,const FSceneInterface * Scene,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573291)

<a id="sym-1573315"></a>

## FSlateMaterialShaderPS::DECLARE_TYPE_LAYOUT

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 35 · prototype

```
FSlateMaterialShaderPS::DECLARE_TYPE_LAYOUT(FSlateMaterialShaderPS,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1573316"></a>

## FSlateMaterialShaderPS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 39 · prototype

```
bool FSlateMaterialShaderPS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573292)

Комментарий исходника

```
Only compile shaders used with UI.
```

<a id="sym-1573317"></a>

## FSlateMaterialShaderPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 42 · prototype

```
void FSlateMaterialShaderPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573293)

Комментарий исходника

```
Modifies the compilation of this shader.
```

<a id="sym-1573318"></a>

## FSlateMaterialShaderPS::FSlateMaterialShaderPS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 44 · function

```
FSlateMaterialShaderPS::FSlateMaterialShaderPS()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1573319"></a>

## FSlateMaterialShaderPS::FSlateMaterialShaderPS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 45 · prototype

```
FSlateMaterialShaderPS::FSlateMaterialShaderPS(const FMaterialShaderType::CompiledShaderInitializerType & Initializer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573294)

<a id="sym-1573320"></a>

## FSlateMaterialShaderPS::SetMaterialShaderParameters

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 47 · prototype

```
void FSlateMaterialShaderPS::SetMaterialShaderParameters(FMeshDrawSingleShaderBindings & ShaderBindings,const FSceneInterface * Scene,const TUniformBufferRef<FViewUniformShaderParameters> & ViewUniformBuffer,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material,const FShaderParams & InShaderParams)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573295)

<a id="sym-1573321"></a>

## FSlateMaterialShaderPS::SetDisplayGammaAndContrast

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 55 · prototype

```
void FSlateMaterialShaderPS::SetDisplayGammaAndContrast(FMeshDrawSingleShaderBindings & ShaderBindings,float InDisplayGamma,float InContrast)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573297)

<a id="sym-1573322"></a>

## FSlateMaterialShaderPS::SetAdditionalTexture

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 57 · prototype

```
void FSlateMaterialShaderPS::SetAdditionalTexture(FMeshDrawSingleShaderBindings & ShaderBindings,FRHITexture * InTexture,const FSamplerStateRHIRef SamplerState)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573296)

<a id="sym-1573323"></a>

## FSlateMaterialShaderPS::SetDrawFlags

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 59 · prototype

```
void FSlateMaterialShaderPS::SetDrawFlags(FMeshDrawSingleShaderBindings & ShaderBindings,ESlateShader InShaderType,bool bDrawDisabledEffect)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573298)

<a id="sym-1573324"></a>

## FSlateMaterialShaderPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 62 · prototype

```
FSlateMaterialShaderPS::LAYOUT_FIELD(FShaderParameter,GammaAndAlphaValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573325"></a>

## FSlateMaterialShaderPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 63 · prototype

```
FSlateMaterialShaderPS::LAYOUT_FIELD(FShaderParameter,DrawFlags)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573326"></a>

## FSlateMaterialShaderPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 64 · prototype

```
FSlateMaterialShaderPS::LAYOUT_FIELD(FShaderParameter,ShaderParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573327"></a>

## FSlateMaterialShaderPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 65 · prototype

```
FSlateMaterialShaderPS::LAYOUT_FIELD(FShaderParameter,ShaderParams2)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573328"></a>

## FSlateMaterialShaderPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 67 · prototype

```
FSlateMaterialShaderPS::LAYOUT_FIELD(FShaderResourceParameter,TextureParameterSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Extra texture (like a font atlas) to be used in addition to any material textures
```

<a id="sym-1573329"></a>

## FSlateMaterialShaderPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 68 · prototype

```
FSlateMaterialShaderPS::LAYOUT_FIELD(FShaderResourceParameter,AdditionalTextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573330"></a>

## TSlateMaterialShaderVS::DECLARE_SHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 75 · prototype

```
TSlateMaterialShaderVS::DECLARE_SHADER_TYPE(TSlateMaterialShaderVS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1573331"></a>

## TSlateMaterialShaderVS::TSlateMaterialShaderVS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 77 · function

```
TSlateMaterialShaderVS::TSlateMaterialShaderVS()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1573332"></a>

## TSlateMaterialShaderVS::TSlateMaterialShaderVS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 79 · function

```
TSlateMaterialShaderVS::TSlateMaterialShaderVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 79–81

```
80 Инициализирует — : FSlateMaterialShaderVS( Initializer )
81 Пустое тело функции.
```

<a id="sym-1573333"></a>

## TSlateMaterialShaderVS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 84 · function

```
bool TSlateMaterialShaderVS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

Возвращает результат FSlateMaterialShaderVS::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FSlateMaterialShaderVS::ShouldCompilePermutation(Parameters)
```

<a id="sym-1573334"></a>

## TSlateMaterialShaderVS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 90 · function

```
void TSlateMaterialShaderVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 90–95

```
92 Вызывает FSlateMaterialShaderVS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
94 Вызывает OutEnvironment.SetDefine(TEXT("USE_SLATE_INSTANCING"), (uint32)( bUseInstancing ? 1 : 0 ))
```

<a id="sym-1573335"></a>

## IsValidSlateMaterialShaderType

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 98 · prototype

```
bool IsValidSlateMaterialShaderType(ESlateShader ShaderType,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573664)

<a id="sym-1573336"></a>

## TSlateMaterialShaderPS::DECLARE_SHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 104 · prototype

```
TSlateMaterialShaderPS::DECLARE_SHADER_TYPE(TSlateMaterialShaderPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1573337"></a>

## TSlateMaterialShaderPS::TSlateMaterialShaderPS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 106 · function

```
TSlateMaterialShaderPS::TSlateMaterialShaderPS()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1573338"></a>

## TSlateMaterialShaderPS::TSlateMaterialShaderPS

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 108 · function

```
TSlateMaterialShaderPS::TSlateMaterialShaderPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 108–110

```
109 Инициализирует — : FSlateMaterialShaderPS( Initializer )
110 Пустое тело функции.
```

<a id="sym-1573339"></a>

## TSlateMaterialShaderPS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 113 · function

```
bool TSlateMaterialShaderPS::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 113–116

```
115 Возвращает FSlateMaterialShaderPS::ShouldCompilePermutation(Parameters) && IsValidSlateMaterialShaderType(ShaderType, Parameters.Platform)
```

<a id="sym-1573340"></a>

## TSlateMaterialShaderPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateMaterialShader.h, строка 119 · function

```
void TSlateMaterialShaderPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 119–124

```
121 Вызывает FSlateMaterialShaderPS::ModifyCompilationEnvironment(Parameters,OutEnvironment)
123 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_TYPE"), (uint32)ShaderType)
```

<a id="sym-1573341"></a>

## FSlateDynamicTextureResource::FSlateDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateNativeTextureResource.cpp, строка 7 · function

```
FSlateDynamicTextureResource::FSlateDynamicTextureResource(FSlateTexture2DRHIRef * ExistingTexture)
```

AST · строки 7–12

```
8 Инициализирует — : Proxy(new FSlateShaderResourceProxy) , RHIRefTexture(ExistingTexture != NULL ? ExistingTexture : new FSlateTexture2DRHIRef(NULL, 0, 0))
11 Записывает в Proxy->Resource значение RHIRefTexture
```

<a id="sym-1573342"></a>

## FSlateDynamicTextureResource::~FSlateDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateNativeTextureResource.cpp, строка 14 · function

```
FSlateDynamicTextureResource::~FSlateDynamicTextureResource()
```

AST · строки 14–25

```
16 Если (Proxy)
18   Операция — delete Proxy
21 Если (RHIRefTexture)
23   Операция — delete RHIRefTexture
```

<a id="sym-1573343"></a>

## FSlateDynamicTextureResource::FSlateDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateNativeTextureResource.h, строка 14 · prototype

```
FSlateDynamicTextureResource::FSlateDynamicTextureResource(FSlateTexture2DRHIRef * ExistingTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573341)

<a id="sym-1573344"></a>

## FSlateDynamicTextureResource::~FSlateDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateNativeTextureResource.h, строка 15 · prototype

```
FSlateDynamicTextureResource::~FSlateDynamicTextureResource()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573342)

<a id="sym-1573345"></a>

## FSlatePostProcessResource::FSlatePostProcessResource

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 10 · function

```
FSlatePostProcessResource::FSlatePostProcessResource(int32 InRenderTargetCount)
```

AST · строки 10–16

```
11 Инициализирует — : PixelFormat(PF_Unknown) , RenderTargetSize(FIntPoint::ZeroValue) , RenderTargetCount(InRenderTargetCount)
15 Записывает в FrameUsed значение GFrameCounter
```

<a id="sym-1573346"></a>

## FSlatePostProcessResource::~FSlatePostProcessResource

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 18 · function

```
FSlatePostProcessResource::~FSlatePostProcessResource()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-1573347"></a>

## FSlatePostProcessResource::Update

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 23 · function

```
void FSlatePostProcessResource::Update(const FIntPoint & NewSize,EPixelFormat RequestedPixelFormat)
```

AST · строки 23–38

```
25 Если (NewSize.X > RenderTargetSize.X || NewSize.Y > RenderTargetSize.Y || RenderTargetSize == FIntPoint::ZeroValue || RenderTargets.Num() == 0 || PixelFormat != RequestedPixelFormat)
27   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
29   Если (!IsInitialized())
31     Вызывает InitResource(RHICmdList)
34   Объявляет — FIntPoint NewMaxSize(FMath::Max(NewSize.X, RenderTargetSize.X), FMath::Max(NewSize.Y, RenderTargetSize.Y));
35   Вызывает ResizeTargets(RHICmdList, NewMaxSize, RequestedPixelFormat)
37 Записывает в FrameUsed значение GFrameCounter
```

<a id="sym-1573348"></a>

## FSlatePostProcessResource::ResizeTargets

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 40 · function

```
void FSlatePostProcessResource::ResizeTargets(FRHICommandListBase & RHICmdList,const FIntPoint & NewSize,EPixelFormat RequestedPixelFormat)
```

AST с фрагментами · строки 40–67

```
42 Вызывает check(IsInRenderingThread())
44 Вызывает RenderTargets.Empty()
46 Записывает в RenderTargetSize значение NewSize
47 Записывает в PixelFormat значение RequestedPixelFormat
48 Если (RenderTargetSize.X > 0 && RenderTargetSize.Y > 0)
50   Цикл — for (int32 TexIndex = 0; TexIndex < RenderTargetCount; ++TexIndex)
52     Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FSlatePostProcessResource")) .SetExtent(RenderTargetSize) .SetFormat(PixelFormat) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
59     Объявляет — FTextureRHIRef RenderTargetTextureRHI = RHICmdList.CreateTexture(Desc);
61     Вызывает RenderTargets.Add(RenderTargetTextureRHI)
65 Фрагмент с неоднозначным синтаксисом — STAT(int64 TotalMemory = RenderTargetCount * GPixelFormats[PixelFormat].BlockBytes*RenderTargetSize.X*RenderTargetSize.Y)
65 Операция — ;
66 Вызывает SET_MEMORY_STAT(STAT_SLATEPPRenderTargetMem, TotalMemory)
```

<a id="sym-1573349"></a>

## FSlatePostProcessResource::CleanUp

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 69 · function

```
void FSlatePostProcessResource::CleanUp()
```

AST · строки 69–74

```
71 Вызывает BeginReleaseResource(this)
73 Вызывает BeginCleanup(this)
```

<a id="sym-1573350"></a>

## FSlatePostProcessResource::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 76 · function

```
void FSlatePostProcessResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1573351"></a>

## FSlatePostProcessResource::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.cpp, строка 80 · function

```
void FSlatePostProcessResource::ReleaseRHI()
```

AST · строки 80–87

```
82 Вызывает SET_MEMORY_STAT(STAT_SLATEPPRenderTargetMem, 0)
84 Записывает в RenderTargetSize значение FIntPoint::ZeroValue
86 Вызывает RenderTargets.Empty()
```

<a id="sym-1573352"></a>

## FSlatePostProcessResource::FSlatePostProcessResource

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 16 · prototype

```
FSlatePostProcessResource::FSlatePostProcessResource(int32 InRenderTargetCount)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573345)

<a id="sym-1573353"></a>

## FSlatePostProcessResource::~FSlatePostProcessResource

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 17 · prototype

```
FSlatePostProcessResource::~FSlatePostProcessResource()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573346)

<a id="sym-1573354"></a>

## FSlatePostProcessResource::GetRenderTarget

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 19 · function

```
const FTextureRHIRef & FSlatePostProcessResource::GetRenderTarget(int32 Index)
```

Возвращает результат индексирования RenderTargets значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RenderTargets.

Границы Ctags · строки 19–22

```
21 Возвращает RenderTargets[Index]
```

<a id="sym-1573355"></a>

## FSlatePostProcessResource::Update

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 25 · prototype

```
void FSlatePostProcessResource::Update(const FIntPoint & NewSize,EPixelFormat RequestedPixelFormat)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573347)

Комментарий исходника

```
Performs per frame updates to this resource
```

<a id="sym-1573356"></a>

## FSlatePostProcessResource::CleanUp

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 27 · prototype

```
void FSlatePostProcessResource::CleanUp()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573349)

<a id="sym-1573357"></a>

## FSlatePostProcessResource::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 30 · prototype

```
void FSlatePostProcessResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573350)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1573358"></a>

## FSlatePostProcessResource::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 31 · prototype

```
void FSlatePostProcessResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573351)

<a id="sym-1573359"></a>

## FSlatePostProcessResource::GetWidth

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 34 · function

```
uint32 FSlatePostProcessResource::GetWidth() const
```

AST · строки 34–34

```
34 Возвращает RenderTargetSize.X
```

<a id="sym-1573360"></a>

## FSlatePostProcessResource::GetHeight

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 35 · function

```
uint32 FSlatePostProcessResource::GetHeight() const
```

AST · строки 35–35

```
35 Возвращает RenderTargetSize.Y
```

<a id="sym-1573361"></a>

## FSlatePostProcessResource::GetType

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 36 · function

```
ESlateShaderResource::Type FSlatePostProcessResource::GetType() const
```

AST · строки 36–36

```
36 Возвращает ESlateShaderResource::PostProcess
```

<a id="sym-1573362"></a>

## FSlatePostProcessResource::GetPixelFormat

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 38 · function

```
EPixelFormat FSlatePostProcessResource::GetPixelFormat() const
```

AST · строки 38–38

```
38 Возвращает PixelFormat
```

<a id="sym-1573363"></a>

## FSlatePostProcessResource::GetFrameUsed

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 39 · function

```
uint64 FSlatePostProcessResource::GetFrameUsed()
```

AST · строки 39–39

```
39 Возвращает FrameUsed
```

<a id="sym-1573364"></a>

## FSlatePostProcessResource::ResizeTargets

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessResource.h, строка 43 · prototype

```
void FSlatePostProcessResource::ResizeTargets(FRHICommandListBase & RHICmdList,const FIntPoint & NewSize,EPixelFormat RequestedPixelFormat)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573348)

Комментарий исходника

```
Resizes targets to the new size
```

<a id="sym-1573365"></a>

## GetSlateHDRUILevel

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 25 · function

```
float GetSlateHDRUILevel()
```

AST · строки 25–29

```
27 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.Level"));
28 Возвращает CVar ? CVar->GetFloat() : 1.0f
```

<a id="sym-1573366"></a>

## GetSlateHDRUILuminance

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 31 · function

```
float GetSlateHDRUILuminance()
```

AST · строки 31–35

```
33 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.Luminance"));
34 Возвращает CVar ? CVar->GetFloat() : 203.f
```

<a id="sym-1573367"></a>

## GetSlateHDRUILuminanceMode

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 37 · function

```
int32 GetSlateHDRUILuminanceMode()
```

AST · строки 37–41

```
39 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.Luminance.Mode"));
40 Возвращает CVar ? CVar->GetInt() : 1
```

<a id="sym-1573368"></a>

## GetSlateHDRUICompositeEOTF

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 43 · function

```
int32 GetSlateHDRUICompositeEOTF()
```

AST · строки 43–47

```
45 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.CompositeEOTF"));
46 Возвращает CVar ? CVar->GetInt() : 0
```

<a id="sym-1573369"></a>

## GetSlateHDRUICompositeEOTFGamma

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 49 · function

```
float GetSlateHDRUICompositeEOTFGamma()
```

AST · строки 49–53

```
51 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.CompositeEOTF.Gamma"));
52 Возвращает CVar ? CVar->GetFloat() : 2.4f
```

<a id="sym-1573370"></a>

## GetSlateHDRUICompositeBlend

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 55 · function

```
int32 GetSlateHDRUICompositeBlend()
```

AST · строки 55–59

```
57 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.CompositeBlend"));
58 Возвращает CVar ? CVar->GetInt() : 0
```

<a id="sym-1573371"></a>

## GetSlateHDRUICompositeBlendGamma

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 61 · function

```
float GetSlateHDRUICompositeBlendGamma()
```

AST · строки 61–65

```
63 Объявляет — static auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.HDR.UI.CompositeBlend.Gamma"));
64 Возвращает CVar ? CVar->GetFloat() : 2.4f
```

<a id="sym-1573372"></a>

## GetSlateTransientRenderTargetFlags

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 67 · function

```
ETextureCreateFlags GetSlateTransientRenderTargetFlags()
```

AST с фрагментами · строки 67–75

```
69 Возвращает ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource | ETextureCreateFlags::FastVRAM // Avoid fast clear metadata when this flag is set, since we'd otherwise have to clear transient render targets instead of discard.
71 Ветка препроцессора — #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND
72   Фрагмент с неоднозначным синтаксисом — | ETextureCreateFlags::NoFastClear
74 Операция — ;
```

<a id="sym-1573373"></a>

## GetSlateTransientDepthStencilFlags

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 77 · function

```
ETextureCreateFlags GetSlateTransientDepthStencilFlags()
```

AST · строки 77–80

```
79 Возвращает ETextureCreateFlags::DepthStencilTargetable | ETextureCreateFlags::FastVRAM
```

<a id="sym-1573374"></a>

## FCompositeHDRForBlurPS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 88 · prototype

```
FCompositeHDRForBlurPS::DECLARE_GLOBAL_SHADER(FCompositeHDRForBlurPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573375"></a>

## FCompositeHDRForBlurPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 89 · prototype

```
FCompositeHDRForBlurPS::SHADER_USE_PARAMETER_STRUCT(FCompositeHDRForBlurPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573376"></a>

## FCompositeHDRForBlurPS::SHADER_PARAMETER_RDG_TEXTURE

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 95 · function

```
FParameters, FCompositeHDRForBlurPS::SHADER_PARAMETER_RDG_TEXTURE(Texture2D,UITexture)
```

Границы Ctags · строки 95–113

```
112 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && (RHISupportsGeometryShaders(Parameters.Platform) || RHISupportsVertexShaderLayer(Parameters.Platform))
```

<a id="sym-1573377"></a>

## FCompositeHDRForBlurPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 115 · function

```
void FCompositeHDRForBlurPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 115–119

```
117 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
118 Вызывает OutEnvironment.SetDefine(TEXT("COMPOSITE_UI_FOR_BLUR_PS"), 1)
```

<a id="sym-1573378"></a>

## AddSlateCompositeHDRForBlurPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 133 · function

```
FScreenPassTexture AddSlateCompositeHDRForBlurPass(FRDGBuilder & GraphBuilder,const FSlateCompositeHDRForBlurPassInputs & Inputs)
```

AST · строки 133–175

```
135 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
136 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
137 Объявляет — FRDGTexture* UIWriteMaskTexture = nullptr;
139 Если (RHISupportsRenderTargetWriteMask(GMaxRHIShaderPlatform))
141   Вызывает FRenderTargetWriteMask::Decode(GraphBuilder, ShaderMap, MakeArrayView({ Inputs.InputCompositeTexture }), UIWriteMaskTexture, TexCreate_None, TEXT("UIRTWriteMask"))
144 Объявляет — FScreenPassRenderTarget Output( GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D(Inputs.OutputExtent, PF_FloatR11G11B10, FClearValueBinding::Black, GetSlateTransientRenderTargetFlags()), TEXT("CompositeHDRUI")), ERenderTargetLoadAction::ENoAction);
150 Объявляет — const FScreenPassTextureViewport InputViewport = FScreenPassTextureViewport(Inputs.InputCompositeTexture, Inputs.InputRect);
151 Объявляет — const FScreenPassTextureViewport OutputViewport = FScreenPassTextureViewport(Output);
153 Объявляет — FCompositeHDRForBlurPS::FPermutationDomain PermutationVector;
154 Вызывает PermutationVector.Set<FCompositeHDRForBlurPS::FUseSRGBEncoding>(Inputs.InputTexture->Desc.Format == PF_FloatRGBA)
156 Объявляет — FCompositeHDRForBlurPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositeHDRForBlurPS::FParameters>();
157 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
158 Записывает в PassParameters->SceneTexture значение Inputs.InputTexture
159 Записывает в PassParameters->UITexture значение Inputs.InputCompositeTexture
160 Записывает в PassParameters->UIWriteMaskTexture значение UIWriteMaskTexture
161 Записывает в PassParameters->UISampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
162 Записывает в PassParameters->UITextureSize значение InputViewport.Extent
163 Записывает в PassParameters->UILevel значение GetSlateHDRUILevel()
164 Записывает в PassParameters->UILuminance значение GetSlateHDRUILuminanceMode() ? GetSlateHDRUILuminance() : Inputs.HDRPaperWhiteInNits
165 Записывает в PassParameters->UICompositeEOTF значение GetSlateHDRUICompositeEOTF()
166 Записывает в PassParameters->UICompositeEOTFGamma значение GetSlateHDRUICompositeEOTFGamma()
167 Записывает в PassParameters->UICompositeBlend значение GetSlateHDRUICompositeBlend()
168 Объявляет — const float UICompositeBlendGamma = GetSlateHDRUICompositeBlendGamma();
169 Записывает в PassParameters->UICompositeBlendGamma значение UICompositeBlendGamma
170 Записывает в PassParameters->UICompositeBlendInvGamma значение 1.f / UICompositeBlendGamma
172 Объявляет — TShaderMapRef<FCompositeHDRForBlurPS> PixelShader(ShaderMap, PermutationVector);
173 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("CompositeHDR"), FeatureLevel, OutputViewport, InputViewport, PixelShader, PassParameters)
174 Возвращает Output
```

<a id="sym-1573379"></a>

## FSlatePostProcessDirectResamplePS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 182 · prototype

```
FSlatePostProcessDirectResamplePS::DECLARE_GLOBAL_SHADER(FSlatePostProcessDirectResamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573380"></a>

## FSlatePostProcessDirectResamplePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 183 · prototype

```
FSlatePostProcessDirectResamplePS::SHADER_USE_PARAMETER_STRUCT(FSlatePostProcessDirectResamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573381"></a>

## FSlatePostProcessResample2x2PS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 198 · prototype

```
FSlatePostProcessResample2x2PS::DECLARE_GLOBAL_SHADER(FSlatePostProcessResample2x2PS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573382"></a>

## FSlatePostProcessResample2x2PS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 199 · prototype

```
FSlatePostProcessResample2x2PS::SHADER_USE_PARAMETER_STRUCT(FSlatePostProcessResample2x2PS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573383"></a>

## AddSlatePostProcessDownsamplePass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 219 · function

```
FScreenPassTexture AddSlatePostProcessDownsamplePass(FRDGBuilder & GraphBuilder,const FSlatePostProcessDownsamplePassInputs & Inputs)
```

AST · строки 219–259

```
221 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
222 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
224 Объявляет — const FScreenPassRenderTarget Output( GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(Inputs.OutputExtent, Inputs.InputTexture.Texture->Desc.Format, FClearValueBinding::None, GetSlateTransientRenderTargetFlags()), TEXT("DownsampleUI")), ERenderTargetLoadAction::ENoAction);
228 Объявляет — const FScreenPassTextureViewport InputViewport(Inputs.InputTexture);
230 Объявляет — const FScreenPassTextureViewport ProportionalInputViewport(Inputs.InputTexture.Texture, FIntRect(Inputs.InputTexture.ViewRect.Min, Inputs.InputTexture.ViewRect.Min + FIntPoint(Inputs.Downscale) * Inputs.OutputExtent));
232 Объявляет — const FScreenPassTextureViewportParameters InputParameters = GetScreenPassTextureViewportParameters(InputViewport);
233 Объявляет — const FScreenPassTextureViewport OutputViewport(Output);
235 Если (Inputs.Downscale <= 2)
237   Объявляет — TShaderMapRef<FSlatePostProcessDirectResamplePS> PixelShader(ShaderMap);
238   Объявляет — FSlatePostProcessDirectResamplePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSlatePostProcessDirectResamplePS::FParameters>();
239   Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
240   Записывает в PassParameters->ElementTexture значение Inputs.InputTexture.Texture
241   Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
242   Записывает в PassParameters->UVBounds значение FVector4f(InputParameters.UVViewportBilinearMin, InputParameters.UVViewportBilinearMax)
243   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("DownsampleUI"), FeatureLevel, OutputViewport, ProportionalInputViewport, PixelShader, PassParameters)
245 Иначе
247   Объявляет — const float OffsetFactor = Inputs.Downscale == 3 ? 2.f/3.f : 1.f;
248   Объявляет — TShaderMapRef<FSlatePostProcessResample2x2PS> PixelShader(ShaderMap);
249   Объявляет — FSlatePostProcessResample2x2PS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSlatePostProcessResample2x2PS::FParameters>();
250   Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
251   Записывает в PassParameters->ElementTexture значение Inputs.InputTexture.Texture
252   Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
253   Записывает в PassParameters->ShaderParams значение FVector4f(OffsetFactor * InputParameters.ExtentInverse.X, OffsetFactor * InputParameters.ExtentInverse.Y, 0.0f, 0.0f)
254   Записывает в PassParameters->UVBounds значение FVector4f(InputParameters.UVViewportBilinearMin, InputParameters.UVViewportBilinearMax)
255   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("DownsampleUI"), FeatureLevel, OutputViewport, ProportionalInputViewport, PixelShader, PassParameters)
258 Возвращает Output
```

<a id="sym-1573384"></a>

## FSlatePostProcessUpsamplePS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 274 · prototype

```
FSlatePostProcessUpsamplePS::DECLARE_GLOBAL_SHADER(FSlatePostProcessUpsamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573385"></a>

## FSlatePostProcessUpsamplePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 275 · prototype

```
FSlatePostProcessUpsamplePS::SHADER_USE_PARAMETER_STRUCT(FSlatePostProcessUpsamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573386"></a>

## AddSlatePostProcessUpsamplePass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 306 · function

```
void AddSlatePostProcessUpsamplePass(FRDGBuilder & GraphBuilder,const FSlatePostProcessUpsampleInputs & Inputs)
```

AST · строки 306–387

```
308 Объявляет — FSlatePostProcessUpsamplePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSlatePostProcessUpsamplePS::FParameters>();
309 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(Inputs.OutputTexture, Inputs.OutputLoadAction)
311 Если (Inputs.ClippingStencilBinding)
313   Записывает в PassParameters->RenderTargets.DepthStencil значение *Inputs.ClippingStencilBinding
316 Объявляет — ESlatePostProcessUpsampleOutputFormat OutputFormat = ESlatePostProcessUpsampleOutputFormat::SDR;
318 Если (Inputs.OutputTextureToClear)
320   Записывает в OutputFormat значение Inputs.OutputTexture->Desc.Format == PF_FloatRGBA ? ESlatePostProcessUpsampleOutputFormat::HDR_SCRGB : ESlatePostProcessUpsampleOutputFormat::HDR_PQ10
324   Записывает в PassParameters->RenderTargets[1] значение FRenderTargetBinding(Inputs.OutputTextureToClear, ERenderTargetLoadAction::ELoad)
327 Объявляет — FSlatePostProcessUpsamplePS::FPermutationDomain PermutationVector;
328 Вызывает PermutationVector.Set<FSlatePostProcessUpsamplePS::FUpsampleOutputFormat>(OutputFormat)
330 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
331 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
333 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(ShaderMap);
334 Объявляет — TShaderMapRef<FSlatePostProcessUpsamplePS> PixelShader(ShaderMap, PermutationVector);
336 Объявляет — const FScreenPassTextureViewport InputViewport(Inputs.InputTexture);
337 Объявляет — const FScreenPassTextureViewport OutputViewport(Inputs.OutputTexture, Inputs.OutputRect);
338 Объявляет — const FScreenPassTextureViewportParameters InputParameters = GetScreenPassTextureViewportParameters(InputViewport);
340 Записывает в PassParameters->ElementTexture значение Inputs.InputTexture.Texture
341 Записывает в PassParameters->ElementTextureSampler значение Inputs.InputTexture.ViewRect == Inputs.OutputRect ? TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI() : TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
345 Записывает в PassParameters->ShaderParams значение FVector4f(InputParameters.ViewportSize, InputParameters.UVViewportSize)
346 Записывает в PassParameters->ShaderParams2 значение Inputs.CornerRadius
350 Объявляет — FRHIBlendState* const BlendState = (Inputs.CornerRadius == FVector4f::Zero()) ? TStaticBlendState< CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_RGBA, BO_Add, BF_Zero, BF_Zero, BO_Add, BF_Zero, BF_Zero>::GetRHI() : TStaticBlendState< CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha, CW_RGBA, BO_Add, BF_Zero, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_InverseSourceAlpha>::GetRHI();
358 Объявляет — FScreenPassPipelineState PipelineState(VertexShader, PixelShader, BlendState);
359 Вызывает GetSlateClippingPipelineState(Inputs.ClippingOp, PipelineState.DepthStencilState, PipelineState.StencilRef)
361 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("Upsample"), PassParameters, ERDGPassFlags::Raster, [OutputViewport, InputViewport, ClippingElementsViewRect = Inputs.ClippingElementsViewRect, PipelineState, PixelShader, ClippingOp = Inputs.ClippingOp, PassParameters](FRDGAsyncTask, FRHICommandList& RHICmdList) { if (ClippingOp && ClippingOp->Method == EClippingMethod::Stencil) { // Stencil clipping quads have their own viewport. RHICmdList.SetViewport(ClippingElementsViewRect.Min.X, ClippingElementsViewRect.Min.Y, 0.0f, ClippingElementsViewRect.Max.X, ClippingElementsViewRect.Max.Y, 1.0f); // Stencil clipping will issue its own draw calls. SetSlateClipping(RHICmdList, ClippingOp, ClippingElementsViewRect); } RHICmdList.SetViewport(OutputViewport.Rect.Min.X, OutputViewport.Rect.Min.Y, 0.0f, OutputViewport.Rect.Max.X, OutputViewport.Rect.Max.Y, 1.0f); if (ClippingOp && ClippingOp->Method == EClippingMethod::Scissor) { SetSlateClipping(RHICmdList, ClippingOp, ClippingElementsViewRect); } SetScreenPassPipelineState(RHICmdList, PipelineState); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters); DrawScreenPass_PostSetup(RHICmdList, FScreenPassViewInfo(), OutputViewport, InputViewport, PipelineState, EScreenPassDrawFlags::None); })
```

<a id="sym-1573387"></a>

## AddSlatePostProcessUpsamplePass::__anonadaaf4340102

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 366 · function

```
AddSlatePostProcessUpsamplePass::__anonadaaf4340102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 366–386

```
365 Захват лямбды — [OutputViewport, InputViewport, ClippingElementsViewRect = Inputs.ClippingElementsViewRect, PipelineState, PixelShader, ClippingOp = Inputs.ClippingOp, PassParameters]
367 Если (ClippingOp && ClippingOp->Method == EClippingMethod::Stencil)
370   Вызывает RHICmdList.SetViewport(ClippingElementsViewRect.Min.X, ClippingElementsViewRect.Min.Y, 0.0f, ClippingElementsViewRect.Max.X, ClippingElementsViewRect.Max.Y, 1.0f)
373   Вызывает SetSlateClipping(RHICmdList, ClippingOp, ClippingElementsViewRect)
376 Вызывает RHICmdList.SetViewport(OutputViewport.Rect.Min.X, OutputViewport.Rect.Min.Y, 0.0f, OutputViewport.Rect.Max.X, OutputViewport.Rect.Max.Y, 1.0f)
378 Если (ClippingOp && ClippingOp->Method == EClippingMethod::Scissor)
380   Вызывает SetSlateClipping(RHICmdList, ClippingOp, ClippingElementsViewRect)
383 Вызывает SetScreenPassPipelineState(RHICmdList, PipelineState)
384 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PassParameters)
385 Вызывает DrawScreenPass_PostSetup(RHICmdList, FScreenPassViewInfo(), OutputViewport, InputViewport, PipelineState, EScreenPassDrawFlags::None)
```

<a id="sym-1573388"></a>

## FSlatePostProcessOptimizedKawaseUpsamplePS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 394 · prototype

```
FSlatePostProcessOptimizedKawaseUpsamplePS::DECLARE_GLOBAL_SHADER(FSlatePostProcessOptimizedKawaseUpsamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573389"></a>

## FSlatePostProcessOptimizedKawaseUpsamplePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 395 · prototype

```
FSlatePostProcessOptimizedKawaseUpsamplePS::SHADER_USE_PARAMETER_STRUCT(FSlatePostProcessOptimizedKawaseUpsamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573390"></a>

## GetSlateKawaseBlurUpsampleParameters

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 432 · function

```
FSlateKawaseBlurUpsampleParameters GetSlateKawaseBlurUpsampleParameters(float Sigma)
```

AST · строки 432–459

```
434 Если (Sigma < 1.f)
436   Возвращает FSlateKawaseBlurUpsampleParameters()
439 Объявляет — const float X = Sigma;
440 Объявляет — const float X2 = X*X;
441 Объявляет — FSlateKawaseBlurUpsampleParameters Parameters;
442 Если (Sigma >= 1.543f)
444   Записывает в Parameters.NearSampleWeight значение 0.258865f + 0.804972f * FMath::Exp(-0.035687f*X2 - 0.949113f*X + 0.065214f)
445   Записывает в Parameters.FarSampleWeight значение 0.234567f - 5.067121f * FMath::Exp(-0.194387f*X2 - 0.205952f*X - 2.948161f)
446   Записывает в Parameters.NearSampleOffset значение 0.908440f + 4.887250f/(-3.585551f*X2 + 3.686305f*X - 6.595607f)
447   Записывает в Parameters.SideSampleOffsets.X значение 0.901689f + 1.158662f/(-1.046629f*X2 + 1.466162f*X - 2.044516f)
449 Иначе
451   Записывает в Parameters.NearSampleWeight значение 0.975216f - 0.713882f * FMath::Sqrt(-0.250094f*X2 + 1.061462f*X - 0.483218f)
452   Записывает в Parameters.FarSampleWeight значение -0.049043f*X2 + 0.222989f*X - 0.114601f
453   Записывает в Parameters.NearSampleOffset значение X > 1.25f ? FMath::Max(0.171405f + 0.268551f * FMath::Sqrt(3.329612f*X2 - 7.222064f*X + 3.883447f), 0.25f) : 0.25f
454   Записывает в Parameters.SideSampleOffsets.X значение FMath::Max(0.957531f - 2.539860f/(2.309942f*X2 - 2.981188f*X + 3.588718f), 0.25f)
456 Записывает в Parameters.SideSampleOffsets.Y значение FMath::Min(-1.420319f - 1.375146f/(-0.831627f*X2 + 1.249141f*X - 1.997956f), -0.75f)
457 Записывает в Parameters.FarSampleOffset значение FMath::Min(-1.408462f - 1.766000f/(-1.348784f*X2 + 2.441929f*X - 3.247581f), -0.75f)
458 Возвращает Parameters
```

<a id="sym-1573391"></a>

## GetSlateKawaseTwoFullResolutionPassesOffsets

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 461 · function

```
FVector2f GetSlateKawaseTwoFullResolutionPassesOffsets(float Sigma)
```

AST · строки 461–497

```
463 Объявляет — const float X = Sigma;
464 Объявляет — const float X2 = X*X;
465 Объявляет — const float X3 = X*X2;
466 Объявляет — const float SqrtX = FMath::Sqrt(X);
467 Объявляет — FVector2f Offsets(0.f);
468 Если (X >= .9125f && X <= 1.18f)
470   Записывает в Offsets значение FVector2f(.611335f - 1.199396f * FMath::Exp(1.f / (2.318341f*X3 - 5.224627f*X2 + 2.320031f*X + 4.521828f*SqrtX - 4.418420f)))
472 Иначе
472   Если (X < 1.f)
474     Если (X < .8f)
476       Если (X >= .25f)
478         Записывает в Offsets[0] значение 2.581554f * FMath::Exp(1.f / (-.581899f*X2 - .030902f*X))
480       Если (X >= .2f)
482         Записывает в Offsets[1] значение FMath::Max(-.005631f + .527485f * FMath::Exp(1.f / (-8.671486f*X3 - 6.569889f*X2 + 9.311589f*X - 4.983829f*SqrtX + .479089f)), 1.f)
485     Иначе
487       Записывает в Offsets[0] значение 68.634628f*X3 - 162.504166f*X2 + 103.115616f*X + 47.546867f*SqrtX - 55.950523f
488       Записывает в Offsets[1] значение .433818f - 7.626031f * FMath::Exp(1.f - 1.f / (6.921899f*X3 - .834526f*X2 - 15.626254f*X + 3.757118f*SqrtX + 6.258511f))
491   Иначе
493     Записывает в Offsets[0] значение FMath::Min(.535894f - .009497f * FMath::Loge(FMath::Max(-3.618996f*X3 + 6.220135f*X2 + 3.839638f*X - 7.252954f, .000001f)), .594476f)
494     Записывает в Offsets[1] значение 1.263563f + .098106f * FMath::Loge(1.174112f*X3 - 4.153324f*X2 + 4.932609f*X - 1.965301f)
496 Возвращает Offsets
```

<a id="sym-1573392"></a>

## GetSlateKawaseBlurInternalConfiguration

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 499 · function

```
FSlateKawaseBlurInternalConfiguration GetSlateKawaseBlurInternalConfiguration(float Sigma)
```

AST · строки 499–546

```
502 Объявляет — constexpr float SIGMA_TO_LEVELS_LOG_BASE = 2.043f;
504 Объявляет — FSlateKawaseBlurInternalConfiguration Configuration = { };
505 Если (Sigma <= .27f)
507   Возвращает Configuration
509 Если (Sigma <= .8f)
511   Объявляет — const float X = Sigma;
512   Записывает в Configuration.LowestLevelSteps значение 1
513   Записывает в Configuration.DownsampleOffset значение Configuration.ResampleOffset = 0.255305f * FMath::Exp(1.f - 1.f / (2.392349f*X*X*X + 3.736583f*X*X - 1.020735f*X + 0.123777f))
515 Иначе
515   Если (Sigma < 4.f/3.f)
517     Объявляет — const FVector2f Offsets = GetSlateKawaseTwoFullResolutionPassesOffsets(Sigma);
518     Записывает в Configuration.LowestLevelSteps значение 2
519     Записывает в Configuration.DownsampleOffset значение Offsets[0]
520     Записывает в Configuration.ResampleOffset значение Offsets[1]
522   Иначе
524     Записывает в Configuration.NumDownsampleLevels значение FMath::Max(int32((FMath::Loge(Sigma) - FMath::Loge(3.5f)) / FMath::Loge(SIGMA_TO_LEVELS_LOG_BASE) + 2.f), 1)
525     Записывает в Configuration.DownsampleOffset значение 7.f/9.f
527     Объявляет — const float StageSigma = Configuration.NumDownsampleLevels <= 1 ? Sigma : Sigma * FMath::Pow(SIGMA_TO_LEVELS_LOG_BASE, 1.f - float(Configuration.NumDownsampleLevels)) - 0.16f;
528     Объявляет — float UpsampleSigma = StageSigma;
529     Если (StageSigma > 2.f)
530       Записывает в UpsampleSigma значение 2.f
531       Записывает в Configuration.LowestLevelSteps значение 1
532       Объявляет — float X = StageSigma;
533       Если (Configuration.NumDownsampleLevels > 1)
535         Записывает в X значение 1.16f * (X - SIGMA_TO_LEVELS_LOG_BASE) + SIGMA_TO_LEVELS_LOG_BASE
537       Записывает в Configuration.ResampleOffset значение 1.664566f - FMath::Exp(-0.082114f*X*X - 0.387889f*X + 1.595579f)
538       Если (Configuration.ResampleOffset > Configuration.DownsampleOffset)
539         Записывает в Configuration.LowestLevelSteps значение 2
540         Записывает в Configuration.ResampleOffset значение Configuration.NumDownsampleLevels <= 1 ? .625f * (StageSigma - SIGMA_TO_LEVELS_LOG_BASE) : 2.f/3.f * (StageSigma - 2.f)
543     Записывает в Configuration.UpsampleParameters значение GetSlateKawaseBlurUpsampleParameters(UpsampleSigma)
545 Возвращает Configuration
```

<a id="sym-1573393"></a>

## AddSlateKawaseBlurSymmetricalPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 548 · function

```
FScreenPassTexture AddSlateKawaseBlurSymmetricalPass(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,uint32 DownscaleFactor,float SampleOffset)
```

AST · строки 548–576

```
550 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
551 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
553 Объявляет — const FIntPoint OutputExtent = DownscaleFactor > 1 ? GetDownscaledExtent(InputTexture.ViewRect.Size(), DownscaleFactor) : InputTexture.ViewRect.Size();
554 Объявляет — TShaderMapRef<FSlatePostProcessResample2x2PS> PixelShader(ShaderMap);
555 Объявляет — const FScreenPassRenderTarget Output( GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(OutputExtent, InputTexture.Texture->Desc.Format, FClearValueBinding::None, GetSlateTransientRenderTargetFlags()), TEXT("PostBlurUI")), ERenderTargetLoadAction::ENoAction);
559 Объявляет — const FScreenPassTextureViewport InputViewport(InputTexture);
562 Объявляет — const FScreenPassTextureViewport ProportionalInputViewport(InputTexture.Texture, FIntRect(InputTexture.ViewRect.Min, InputTexture.ViewRect.Min + FIntPoint(DownscaleFactor) * OutputExtent));
564 Объявляет — const FScreenPassTextureViewportParameters InputParameters = GetScreenPassTextureViewportParameters(InputViewport);
565 Объявляет — const FScreenPassTextureViewport OutputViewport(Output);
567 Объявляет — FSlatePostProcessResample2x2PS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSlatePostProcessResample2x2PS::FParameters>();
568 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
569 Записывает в PassParameters->ElementTexture значение InputTexture.Texture
570 Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
571 Записывает в PassParameters->ShaderParams значение SampleOffset * FVector4f(InputParameters.ExtentInverse.X, InputParameters.ExtentInverse.Y, 0.0f, 0.0f)
572 Записывает в PassParameters->UVBounds значение FVector4f(InputParameters.UVViewportBilinearMin, InputParameters.UVViewportBilinearMax)
574 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("PostBlurUI"), GMaxRHIFeatureLevel, OutputViewport, ProportionalInputViewport, PixelShader, PassParameters)
575 Возвращает Output
```

<a id="sym-1573394"></a>

## AddSlateKawaseBlurUpsamplePass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 578 · function

```
FScreenPassTexture AddSlateKawaseBlurUpsamplePass(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,const FIntPoint & OutputExtent,const FSlateKawaseBlurUpsampleParameters & Parameters)
```

AST · строки 578–602

```
580 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
581 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
583 Объявляет — TShaderMapRef<FSlatePostProcessOptimizedKawaseUpsamplePS> PixelShader(ShaderMap);
584 Объявляет — const FScreenPassRenderTarget Output( GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(OutputExtent, InputTexture.Texture->Desc.Format, FClearValueBinding::None, GetSlateTransientRenderTargetFlags()), TEXT("PostBlurUI")), ERenderTargetLoadAction::ENoAction);
588 Объявляет — const FScreenPassTextureViewport InputViewport(InputTexture);
589 Объявляет — const FScreenPassTextureViewportParameters InputParameters = GetScreenPassTextureViewportParameters(InputViewport);
590 Объявляет — const FScreenPassTextureViewport OutputViewport(Output.Texture, FIntRect(FIntPoint(0), FIntPoint(2) * InputTexture.ViewRect.Size()));
592 Объявляет — FSlatePostProcessOptimizedKawaseUpsamplePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSlatePostProcessOptimizedKawaseUpsamplePS::FParameters>();
593 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
594 Записывает в PassParameters->ElementTexture значение InputTexture.Texture
595 Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
596 Записывает в PassParameters->ShaderParams значение FVector4f(InputParameters.ExtentInverse.X, InputParameters.ExtentInverse.Y, Parameters.NearSampleWeight, Parameters.FarSampleWeight)
597 Записывает в PassParameters->ShaderParams2 значение FVector4f(Parameters.SideSampleOffsets.X, Parameters.SideSampleOffsets.Y, Parameters.NearSampleOffset, Parameters.FarSampleOffset)
598 Записывает в PassParameters->UVBounds значение FVector4f(InputParameters.UVViewportBilinearMin, InputParameters.UVViewportBilinearMax)
600 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("PostBlurUI"), GMaxRHIFeatureLevel, OutputViewport, InputViewport, PixelShader, PassParameters)
601 Возвращает Output
```

<a id="sym-1573395"></a>

## AddSlateKawaseBlur

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 604 · function

```
FScreenPassTexture AddSlateKawaseBlur(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,const FSlateKawaseBlurInternalConfiguration & Configuration)
```

AST · строки 604–632

```
606 Если (Configuration.NumDownsampleLevels == 0 && Configuration.LowestLevelSteps == 0)
608   Возвращает InputTexture
611 Объявляет — FScreenPassTexture BlurTexture(InputTexture);
612 Объявляет — TArray<FIntPoint, TInlineAllocator<256>> UpsampleStageExtents;
613 Вызывает UpsampleStageExtents.SetNumUninitialized(Configuration.NumDownsampleLevels)
615 Цикл — for (uint32 DownsampleStage = 0; DownsampleStage < Configuration.NumDownsampleLevels; ++DownsampleStage)
617   Записывает в UpsampleStageExtents[DownsampleStage] значение BlurTexture.ViewRect.Size()
618   Записывает в BlurTexture значение AddSlateKawaseBlurSymmetricalPass(GraphBuilder, BlurTexture, 2, Configuration.DownsampleOffset)
621 Цикл — for (uint32 LowestLevelStep = 0; LowestLevelStep < Configuration.LowestLevelSteps; ++LowestLevelStep)
623   Объявляет — const float SampleOffset = Configuration.NumDownsampleLevels == 0 && LowestLevelStep == 0 ? Configuration.DownsampleOffset : Configuration.ResampleOffset;
624   Записывает в BlurTexture значение AddSlateKawaseBlurSymmetricalPass(GraphBuilder, BlurTexture, 1, SampleOffset)
627 Цикл — for (int32 UpsampleStage = int32(Configuration.NumDownsampleLevels)-1; UpsampleStage >= 0; --UpsampleStage)
629   Записывает в BlurTexture значение AddSlateKawaseBlurUpsamplePass(GraphBuilder, BlurTexture, UpsampleStageExtents[UpsampleStage], Configuration.UpsampleParameters)
631 Возвращает BlurTexture
```

<a id="sym-1573396"></a>

## FSlatePostProcessBlurPS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 641 · prototype

```
FSlatePostProcessBlurPS::DECLARE_GLOBAL_SHADER(FSlatePostProcessBlurPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573397"></a>

## FSlatePostProcessBlurPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 642 · prototype

```
FSlatePostProcessBlurPS::SHADER_USE_PARAMETER_STRUCT(FSlatePostProcessBlurPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573398"></a>

## AddSlatePostProcessOldGaussianBlur

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 657 · function

```
FScreenPassTexture AddSlatePostProcessOldGaussianBlur(FRDGBuilder & GraphBuilder,const FSlatePostProcessBlurPassInputs & Inputs)
```

AST · строки 657–755

```
659 Объявляет — const auto GetWeight = [](float Dist, float Strength) { float Strength2 = Strength*Strength; return (1.0f / FMath::Sqrt(2 * PI*Strength2))*FMath::Exp(-(Dist*Dist) / (2 * Strength2)); };
665 Объявляет — const auto GetWeightsAndOffset = [GetWeight](float Dist, float Sigma) { float Offset1 = Dist; float Weight1 = GetWeight(Offset1, Sigma); float Offset2 = Dist + 1; float Weight2 = GetWeight(Offset2, Sigma); float TotalWeight = Weight1 + Weight2; float Offset = 0; if (TotalWeight > 0) { Offset = (Weight1 * Offset1 + Weight2 * Offset2) / TotalWeight; } return FVector2f(TotalWeight, Offset); };
684 Объявляет — const int32 SampleCount = FMath::DivideAndRoundUp(Inputs.KernelSize, 2u);
687 Объявляет — TArray<FVector4f, FRDGArrayAllocator> WeightsAndOffsets;
688 Вызывает WeightsAndOffsets.AddUninitialized(SampleCount % 2 == 0 ? SampleCount / 2 : SampleCount / 2 + 1)
689 Записывает в WeightsAndOffsets[0] значение FVector4f(FVector2f(GetWeight(0, Inputs.Strength), 0), GetWeightsAndOffset(1, Inputs.Strength) )
691 Цикл — for (uint32 X = 3, SampleIndex = 1; X < Inputs.KernelSize; X += 4, SampleIndex++)
693   Записывает в WeightsAndOffsets[SampleIndex] значение FVector4f(GetWeightsAndOffset((float)X, Inputs.Strength), GetWeightsAndOffset((float)(X + 2), Inputs.Strength))
696 Объявляет — FScreenPassTextureViewport OutputTextureViewport(Inputs.InputRect.Size());
698 Объявляет — const EPixelFormat InputPixelFormat = Inputs.InputTexture->Desc.Format;
701 Объявляет — FScreenPassTexture BlurInputTexture(Inputs.InputTexture, Inputs.InputRect);
703 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
704 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
705 Объявляет — TShaderMapRef<FSlatePostProcessBlurPS> PixelShader(ShaderMap);
707 Объявляет — FScreenPassRenderTarget BlurOutputTexture( GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(OutputTextureViewport.Extent, InputPixelFormat, FClearValueBinding::None, GetSlateTransientRenderTargetFlags()), TEXT("SlateBlurHorizontalTexture")), ERenderTargetLoadAction::ENoAction);
711 Объявляет — FSlatePostProcessBlurPS::FParameters* PassParameters = nullptr;
714 Объявляет — const FScreenPassTextureViewport BlurInputViewport(BlurInputTexture);
715 Объявляет — const FScreenPassTextureViewportParameters BlurInputParameters = GetScreenPassTextureViewportParameters(BlurInputViewport);
717 Записывает в PassParameters значение GraphBuilder.AllocParameters<FSlatePostProcessBlurPS::FParameters>()
718 Записывает в PassParameters->RenderTargets[0] значение BlurOutputTexture.GetRenderTargetBinding()
719 Записывает в PassParameters->ElementTexture значение BlurInputTexture.Texture
720 Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
721 Записывает в PassParameters->SampleCount значение SampleCount
722 Записывает в PassParameters->BufferSizeAndDirection значение FVector4f(BlurInputParameters.ExtentInverse, FVector2f(1.0f, 0.0f))
723 Записывает в PassParameters->UVBounds значение FVector4f(BlurInputParameters.UVViewportBilinearMin, BlurInputParameters.UVViewportBilinearMax)
725 Вызывает check(PassParameters->WeightAndOffsets.Num() * sizeof(PassParameters->WeightAndOffsets[0]) >= WeightsAndOffsets.Num() * sizeof(WeightsAndOffsets[0]))
726 Вызывает FPlatformMemory::Memcpy(PassParameters->WeightAndOffsets.GetData(), WeightsAndOffsets.GetData(), WeightsAndOffsets.Num() * sizeof(WeightsAndOffsets[0]))
728 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("Horizontal"), FeatureLevel, FScreenPassTextureViewport(BlurOutputTexture), BlurInputViewport, PixelShader, PassParameters)
731 Записывает в BlurInputTexture значение BlurOutputTexture
732 Записывает в BlurOutputTexture значение FScreenPassRenderTarget( GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(OutputTextureViewport.Extent, InputPixelFormat, FClearValueBinding::None, GetSlateTransientRenderTargetFlags()), TEXT("SlateBlurVerticalTexture")), ERenderTargetLoadAction::ENoAction)
737 Объявляет — const FScreenPassTextureViewport BlurInputViewport(BlurInputTexture);
738 Объявляет — const FScreenPassTextureViewportParameters BlurInputParameters = GetScreenPassTextureViewportParameters(BlurInputViewport);
740 Записывает в PassParameters значение GraphBuilder.AllocParameters<FSlatePostProcessBlurPS::FParameters>()
741 Записывает в PassParameters->RenderTargets[0] значение BlurOutputTexture.GetRenderTargetBinding()
742 Записывает в PassParameters->ElementTexture значение BlurInputTexture.Texture
743 Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
744 Записывает в PassParameters->SampleCount значение SampleCount
745 Записывает в PassParameters->BufferSizeAndDirection значение FVector4f(BlurInputParameters.ExtentInverse, FVector2f(0.0f, 1.0f))
746 Записывает в PassParameters->UVBounds значение FVector4f(BlurInputParameters.UVViewportBilinearMin, BlurInputParameters.UVViewportBilinearMax)
748 Вызывает check(PassParameters->WeightAndOffsets.Num() * sizeof(PassParameters->WeightAndOffsets[0]) >= WeightsAndOffsets.Num() * sizeof(WeightsAndOffsets[0]))
749 Вызывает FPlatformMemory::Memcpy(PassParameters->WeightAndOffsets.GetData(), WeightsAndOffsets.GetData(), WeightsAndOffsets.Num() * sizeof(WeightsAndOffsets[0]))
751 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("Vertical"), FeatureLevel, FScreenPassTextureViewport(BlurOutputTexture), BlurInputViewport, PixelShader, PassParameters)
754 Возвращает BlurOutputTexture
```

<a id="sym-1573399"></a>

## AddSlatePostProcessOldGaussianBlur::__anonadaaf4340202

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 660 · function

```
AddSlatePostProcessOldGaussianBlur::__anonadaaf4340202(float Dist, float Strength)
```

Лямбда AST · строки 660–663

```
659 Захват лямбды — []
661 Объявляет — float Strength2 = Strength*Strength;
662 Возвращает (1.0f / FMath::Sqrt(2 * PI*Strength2))*FMath::Exp(-(Dist*Dist) / (2 * Strength2))
```

<a id="sym-1573400"></a>

## AddSlatePostProcessOldGaussianBlur::__anonadaaf4340302

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 666 · function

```
AddSlatePostProcessOldGaussianBlur::__anonadaaf4340302(float Dist, float Sigma)
```

Лямбда AST · строки 666–682

```
665 Захват лямбды — [GetWeight]
667 Объявляет — float Offset1 = Dist;
668 Объявляет — float Weight1 = GetWeight(Offset1, Sigma);
670 Объявляет — float Offset2 = Dist + 1;
671 Объявляет — float Weight2 = GetWeight(Offset2, Sigma);
673 Объявляет — float TotalWeight = Weight1 + Weight2;
674 Объявляет — float Offset = 0;
676 Если (TotalWeight > 0)
678   Записывает в Offset значение (Weight1 * Offset1 + Weight2 * Offset2) / TotalWeight
681 Возвращает FVector2f(TotalWeight, Offset)
```

<a id="sym-1573401"></a>

## AddSlatePostProcessBlurPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 757 · function

```
void AddSlatePostProcessBlurPass(FRDGBuilder & GraphBuilder,const FSlatePostProcessBlurPassInputs & Inputs)
```

AST · строки 757–831

```
759 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "GaussianBlur")
760 Вызывает CSV_CUSTOM_STAT(Slate, PostProcessBlurPassCount, 1, ECsvCustomStatOp::Accumulate)
762 Объявляет — FIntRect UnscaledRect(Inputs.OutputRect);
763 Объявляет — FScreenPassTexture BlurInputTexture(Inputs.InputTexture, Inputs.InputRect);
764 Объявляет — FScreenPassTexture BlurOutputTexture;
765 Объявляет — FScreenPassTextureViewport OutputTextureViewport(Inputs.InputRect.Size());
766 Если (Inputs.DownsampleAmount > 1)
768   Записывает в OutputTextureViewport значение FScreenPassTextureViewport(GetDownscaledExtent(Inputs.InputRect.Size(), Inputs.DownsampleAmount))
772 Если (Inputs.SDRCompositeUITexture)
774   Объявляет — FSlateCompositeHDRForBlurPassInputs CompositeInputs;
775   Записывает в CompositeInputs.InputRect значение Inputs.InputRect
776   Записывает в CompositeInputs.InputTexture значение Inputs.InputTexture
777   Записывает в CompositeInputs.InputCompositeTexture значение Inputs.SDRCompositeUITexture
778   Записывает в CompositeInputs.OutputExtent значение OutputTextureViewport.Extent
779   Записывает в CompositeInputs.HDRPaperWhiteInNits значение Inputs.HDRPaperWhiteInNits
781   Записывает в BlurInputTexture значение AddSlateCompositeHDRForBlurPass(GraphBuilder, CompositeInputs)
784 Иначе
784   Если (Inputs.DownsampleAmount > 1)
786     Объявляет — FSlatePostProcessDownsamplePassInputs DownsampleInputs;
787     Записывает в DownsampleInputs.InputTexture значение BlurInputTexture
788     Записывает в DownsampleInputs.OutputExtent значение OutputTextureViewport.Extent
789     Записывает в DownsampleInputs.Downscale значение Inputs.DownsampleAmount
791     Записывает в BlurInputTexture значение AddSlatePostProcessDownsamplePass(GraphBuilder, DownsampleInputs)
795     Объявляет — const FIntPoint UnscaledSize = FIntPoint(Inputs.DownsampleAmount) * BlurInputTexture.ViewRect.Size();
796     Если (Inputs.InputRect.Size() == Inputs.OutputRect.Size())
798       Записывает в UnscaledRect.Max значение UnscaledRect.Min + UnscaledSize
800     Иначе
800       Если (Inputs.InputRect.Width() != 0 && Inputs.InputRect.Height() != 0)
802         Записывает в UnscaledRect.Max значение UnscaledRect.Min + (FVector2f(Inputs.OutputRect.Size()) / FVector2f(Inputs.InputRect.Size()) * FVector2f(UnscaledSize)).IntPoint()
806 Если (SlatePostBlurDualKawaseFilterEnable)
808   Объявляет — const FSlateKawaseBlurInternalConfiguration Configuration = GetSlateKawaseBlurInternalConfiguration(Inputs.Strength);
809   Записывает в BlurOutputTexture значение AddSlateKawaseBlur(GraphBuilder, BlurInputTexture, Configuration)
811 Иначе
813   Объявляет — FSlatePostProcessBlurPassInputs DownscaledInputs(Inputs);
814   Записывает в DownscaledInputs.InputTexture значение BlurInputTexture.Texture
815   Записывает в DownscaledInputs.InputRect значение BlurInputTexture.ViewRect
816   Записывает в DownscaledInputs.DownsampleAmount значение 0
817   Записывает в BlurOutputTexture значение AddSlatePostProcessOldGaussianBlur(GraphBuilder, DownscaledInputs)
820 Объявляет — FSlatePostProcessUpsampleInputs UpsampleInputs;
821 Записывает в UpsampleInputs.InputTexture значение BlurOutputTexture
822 Записывает в UpsampleInputs.OutputTextureToClear значение Inputs.SDRCompositeUITexture
823 Записывает в UpsampleInputs.OutputTexture значение Inputs.OutputTexture
824 Записывает в UpsampleInputs.OutputRect значение UnscaledRect
825 Записывает в UpsampleInputs.ClippingOp значение Inputs.ClippingOp
826 Записывает в UpsampleInputs.ClippingStencilBinding значение Inputs.ClippingStencilBinding
827 Записывает в UpsampleInputs.ClippingElementsViewRect значение Inputs.ClippingElementsViewRect
828 Записывает в UpsampleInputs.CornerRadius значение Inputs.CornerRadius
830 Вызывает AddSlatePostProcessUpsamplePass(GraphBuilder, UpsampleInputs)
```

<a id="sym-1573402"></a>

## AddSlatePostProcessCopy

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 833 · function

```
void AddSlatePostProcessCopy(FRDGBuilder & GraphBuilder,FScreenPassTexture Input,FScreenPassTexture Output)
```

AST · строки 833–857

```
835 Если (Input.ViewRect.Size() == Output.ViewRect.Size())
837   Вызывает AddDrawTexturePass(GraphBuilder, FScreenPassViewInfo(), Input, Output)
839 Иначе
843   Объявляет — const FScreenPassRenderTarget OutputTarget(Output, ERenderTargetLoadAction::ELoad);
844   Объявляет — const FScreenPassTextureViewport InputViewport(Input);
845   Объявляет — const FScreenPassTextureViewport OutputViewport(Output);
847   Объявляет — TShaderMapRef<FCopyRectPS> PixelShader(GetGlobalShaderMap(FScreenPassViewInfo().FeatureLevel));
849   Объявляет — FCopyRectPS::FParameters* Parameters = GraphBuilder.AllocParameters<FCopyRectPS::FParameters>();
850   Записывает в Parameters->InputTexture значение Input.Texture
851   Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
852   Записывает в Parameters->RenderTargets[0] значение OutputTarget.GetRenderTargetBinding()
853   Записывает в Parameters->RenderTargets.MultiViewCount значение 1
855   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("DrawTexture"), FScreenPassViewInfo(), OutputViewport, InputViewport, PixelShader, Parameters)
```

<a id="sym-1573403"></a>

## AddSlatePostProcessBlurPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 859 · function

```
void AddSlatePostProcessBlurPass(FRDGBuilder & GraphBuilder,const FSlatePostProcessSimpleBlurPassInputs & SimpleInputs)
```

AST · строки 859–906

```
861 Объявляет — const int32 MinKernelSize = 3;
862 Объявляет — const int32 MaxKernelSize = 255;
863 Объявляет — const int32 Downsample2Threshold = 9;
864 Объявляет — const int32 Downsample3Threshold = 64;
865 Объявляет — const int32 Downsample4Threshold = 96;
866 Объявляет — const float StrengthToKernelSize = 3.0f;
867 Объявляет — const float MinStrength = 0.5f;
869 Объявляет — float Strength = FMath::Max(MinStrength, SimpleInputs.Strength);
870 Если (SlatePostBlurStrengthOverride > 0.f)
872   Записывает в Strength значение FMath::Max(MinStrength, SlatePostBlurStrengthOverride)
874 Объявляет — int32 KernelSize = FMath::RoundToInt(Strength * StrengthToKernelSize);
875 Объявляет — int32 DownsampleAmount = 0;
877 Если (KernelSize > Downsample2Threshold)
879   Записывает в DownsampleAmount значение KernelSize >= Downsample3Threshold ? KernelSize >= Downsample4Threshold ? 4 : 3 : 2
880   Обновляет KernelSize операцией /= с DownsampleAmount
884 Если (KernelSize % 2 == 0)
886   Операция — ++KernelSize
889 Если (DownsampleAmount > 0)
891   Обновляет Strength операцией /= с DownsampleAmount
894 Записывает в KernelSize значение FMath::Clamp(KernelSize, MinKernelSize, MaxKernelSize)
896 Объявляет — FSlatePostProcessBlurPassInputs Inputs;
897 Записывает в Inputs.InputTexture значение SimpleInputs.InputTexture.Texture
898 Записывает в Inputs.InputRect значение SimpleInputs.InputTexture.ViewRect
899 Записывает в Inputs.OutputTexture значение SimpleInputs.OutputTexture.Texture
900 Записывает в Inputs.OutputRect значение SimpleInputs.OutputTexture.ViewRect
901 Записывает в Inputs.KernelSize значение KernelSize
902 Записывает в Inputs.Strength значение Strength
903 Записывает в Inputs.DownsampleAmount значение DownsampleAmount
905 Вызывает AddSlatePostProcessBlurPass(GraphBuilder, Inputs)
```

<a id="sym-1573404"></a>

## FSlatePostProcessColorDeficiencyPS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 913 · prototype

```
FSlatePostProcessColorDeficiencyPS::DECLARE_GLOBAL_SHADER(FSlatePostProcessColorDeficiencyPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573405"></a>

## FSlatePostProcessColorDeficiencyPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 914 · prototype

```
FSlatePostProcessColorDeficiencyPS::SHADER_USE_PARAMETER_STRUCT(FSlatePostProcessColorDeficiencyPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573406"></a>

## AddSlatePostProcessColorDeficiencyPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.cpp, строка 929 · function

```
void AddSlatePostProcessColorDeficiencyPass(FRDGBuilder & GraphBuilder,const FSlatePostProcessColorDeficiencyPassInputs & Inputs)
```

AST · строки 929–958

```
931 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
932 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(FeatureLevel);
933 Объявляет — TShaderMapRef<FSlatePostProcessColorDeficiencyPS> PixelShader(ShaderMap);
934 Объявляет — const FRDGTextureDesc& InputDesc = Inputs.InputTexture.Texture->Desc;
936 Объявляет — const FScreenPassRenderTarget Output( GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(InputDesc.Extent, InputDesc.Format, FClearValueBinding::None, GetSlateTransientRenderTargetFlags()), TEXT("ColorDeficiency")), ERenderTargetLoadAction::ENoAction);
940 Объявляет — FSlatePostProcessColorDeficiencyPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSlatePostProcessColorDeficiencyPS::FParameters>();
941 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
942 Записывает в PassParameters->ElementTexture значение Inputs.InputTexture.Texture
943 Записывает в PassParameters->ElementTextureSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
944 Записывает в PassParameters->ColorVisionDeficiencyType значение (float)GSlateColorDeficiencyType
945 Записывает в PassParameters->ColorVisionDeficiencySeverity значение (float)GSlateColorDeficiencySeverity
946 Записывает в PassParameters->bCorrectDeficiency значение GSlateColorDeficiencyCorrection ? 1.0f : 0.0f
947 Записывает в PassParameters->bSimulateCorrectionWithDeficiency значение GSlateShowColorDeficiencyCorrectionWithDeficiency ? 1.0f : 0.0f
949 Объявляет — const FScreenPassTextureViewport Viewport(Output);
950 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("ColorDeficiency"), FeatureLevel, Viewport, Viewport, PixelShader, PassParameters)
952 Объявляет — FSlatePostProcessUpsampleInputs UpsampleInputs;
953 Записывает в UpsampleInputs.InputTexture значение Output
954 Записывает в UpsampleInputs.OutputTexture значение Inputs.OutputTexture.Texture
955 Записывает в UpsampleInputs.OutputRect значение Inputs.OutputTexture.ViewRect
957 Вызывает AddSlatePostProcessUpsamplePass(GraphBuilder, UpsampleInputs)
```

<a id="sym-1573407"></a>

## FSlateClippingOp::Scissor

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 28 · function

```
FSlateClippingOp * FSlateClippingOp::Scissor(FRDGBuilder & GraphBuilder,FVector2f Offset,FSlateRect Rect)
```

AST · строки 28–36

```
30 Объявляет — FSlateClippingOp* Op = GraphBuilder.AllocPOD<FSlateClippingOp>();
31 Записывает в Op->Data_Scissor.Rect значение Rect
32 Записывает в Op->Offset значение Offset
33 Записывает в Op->Method значение EClippingMethod::Scissor
34 Записывает в Op->MaskingId значение 0
35 Возвращает Op
```

<a id="sym-1573408"></a>

## FSlateClippingOp::Stencil

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 38 · function

```
FSlateClippingOp * FSlateClippingOp::Stencil(FRDGBuilder & GraphBuilder,FVector2f Offset,TConstArrayView<FSlateClippingZone> Zones,int32 MaskingId)
```

AST · строки 38–46

```
40 Объявляет — FSlateClippingOp* Op = GraphBuilder.AllocPOD<FSlateClippingOp>();
41 Записывает в Op->Data_Stencil.Zones значение Zones
42 Записывает в Op->Offset значение Offset
43 Записывает в Op->Method значение EClippingMethod::Stencil
44 Записывает в Op->MaskingId значение MaskingId
45 Возвращает Op
```

<a id="sym-1573409"></a>

## GetSlateClippingPipelineState

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 49 · prototype

```
bool GetSlateClippingPipelineState(const FSlateClippingOp * ClippingStateOp,FRHIDepthStencilState * & OutDepthStencilState,uint8 & OutStencilRef)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573683)

<a id="sym-1573410"></a>

## SetSlateClipping

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 51 · prototype

```
void SetSlateClipping(FRHICommandList & RHICmdList,const FSlateClippingOp * ClippingStateOp,FIntRect ViewportRect)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573684)

<a id="sym-1573411"></a>

## GetSlateTransientRenderTargetFlags

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 75 · prototype

```
ETextureCreateFlags GetSlateTransientRenderTargetFlags()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573372)

<a id="sym-1573412"></a>

## GetSlateTransientDepthStencilFlags

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 76 · prototype

```
ETextureCreateFlags GetSlateTransientDepthStencilFlags()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573373)

<a id="sym-1573413"></a>

## AddSlatePostProcessCopy

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 79 · prototype

```
void AddSlatePostProcessCopy(FRDGBuilder & GraphBuilder,FScreenPassTexture Input,FScreenPassTexture Output)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573402)

Комментарий исходника

```
Directly copies or resamples Input into Output with bilinear interpolation if the extent is different.
```

<a id="sym-1573414"></a>

## AddSlatePostProcessBlurPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 81 · prototype

```
void AddSlatePostProcessBlurPass(FRDGBuilder & GraphBuilder,const FSlatePostProcessBlurPassInputs & Inputs)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573401)

<a id="sym-1573415"></a>

## AddSlatePostProcessColorDeficiencyPass

Source/Runtime/SlateRHIRenderer/Private/SlatePostProcessor.h, строка 89 · prototype

```
void AddSlatePostProcessColorDeficiencyPass(FRDGBuilder & GraphBuilder,const FSlatePostProcessColorDeficiencyPassInputs & Inputs)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573406)

<a id="sym-1573416"></a>

## FSlateFontTextureRHIResource::FSlateFontTextureRHIResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 8 · function

```
FSlateFontTextureRHIResource::FSlateFontTextureRHIResource(uint32 InWidth,uint32 InHeight,ESlateFontAtlasContentType InContentType)
```

AST · строки 8–13

```
9 Инициализирует — : Width(InWidth) , Height(InHeight) , ContentType(InContentType)
12 Пустое тело функции.
```

<a id="sym-1573417"></a>

## FSlateFontTextureRHIResource::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 15 · function

```
void FSlateFontTextureRHIResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 15–82

```
17 Вызывает check( IsInRenderingThread() )
20 Если ( Width > 0 && Height > 0 )
22   Объявляет — const EPixelFormat PixelFormat = GetRHIPixelFormat();
24   Вызывает check( !IsValidRef( ShaderResource) )
26   Объявляет — const static FLazyName ClassName(TEXT("FSlateFontTextureRHIResource"));
27   Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FSlateFontTextureRHIResource"), Width, Height, PixelFormat) .SetClassName(ClassName);
31   Выбор ветви — switch (ContentType)
32     Ветка ESlateFontAtlasContentType::Alpha
33     Ветка ESlateFontAtlasContentType::Msdf
34       Выходит из ближайшего цикла или switch — break;
35     Ветка ESlateFontAtlasContentType::Color
36       Вызывает Desc.AddFlags(ETextureCreateFlags::SRGB)
37       Выходит из ближайшего цикла или switch — break;
38     Ветка default
39       Вызывает checkNoEntry()
41       Вызывает Desc.AddFlags(ETextureCreateFlags::SRGB)
42       Выходит из ближайшего цикла или switch — break;
45   Записывает в ShaderResource значение RHICmdList.CreateTexture(Desc)
47   Вызывает check( IsValidRef( ShaderResource ) )
50   Записывает в TextureRHI значение ShaderResource
53   Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer ( SF_Bilinear, AM_Clamp, AM_Clamp, AM_Wrap, 0, 1, // Disable anisotropic filtering, since aniso doesn't respect MaxLOD 0, 0 );
64   Записывает в SamplerStateRHI значение GetOrCreateSamplerState(SamplerStateInitializer)
67   Объявляет — FSamplerStateInitializerRHI DeferredPassSamplerStateInitializer ( SF_Bilinear, AM_Clamp, AM_Clamp, AM_Wrap, 0, 1, // Disable anisotropic filtering, since aniso doesn't respect MaxLOD 0, 0 );
78   Записывает в DeferredPassSamplerStateRHI значение GetOrCreateSamplerState(DeferredPassSamplerStateInitializer)
80   Вызывает INC_MEMORY_STAT_BY(STAT_SlateTextureGPUMemory, Width*Height*GPixelFormats[PixelFormat].BlockBytes)
```

<a id="sym-1573418"></a>

## FSlateFontTextureRHIResource::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 84 · function

```
void FSlateFontTextureRHIResource::ReleaseRHI()
```

AST · строки 84–97

```
86 Вызывает check( IsInRenderingThread() )
89 Если ( IsValidRef(ShaderResource) )
91   Объявляет — const EPixelFormat PixelFormat = GetRHIPixelFormat();
93   Вызывает DEC_MEMORY_STAT_BY(STAT_SlateTextureGPUMemory, Width*Height*GPixelFormats[PixelFormat].BlockBytes)
96 Вызывает ShaderResource.SafeRelease()
```

<a id="sym-1573419"></a>

## FSlateFontTextureRHIResource::GetRHIPixelFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 99 · function

```
EPixelFormat FSlateFontTextureRHIResource::GetRHIPixelFormat() const
```

AST · строки 99–112

```
101 Выбор ветви — switch (ContentType)
102   Ветка ESlateFontAtlasContentType::Alpha
103     Возвращает PF_A8
104   Ветка ESlateFontAtlasContentType::Color
105   Ветка ESlateFontAtlasContentType::Msdf
106     Возвращает PF_B8G8R8A8
107   Ветка default
108     Вызывает checkNoEntry()
110     Возвращает PF_B8G8R8A8
```

<a id="sym-1573420"></a>

## FSlateFontAtlasRHI::FSlateFontAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 114 · function

```
FSlateFontAtlasRHI::FSlateFontAtlasRHI(uint32 Width,uint32 Height,ESlateFontAtlasContentType InContentType,ESlateTextureAtlasPaddingStyle InPaddingStyle)
```

AST · строки 114–123

```
115 Инициализирует — : FSlateFontAtlas(Width, Height, InContentType, InPaddingStyle) , FontTexture(new FSlateFontTextureRHIResource(Width, Height, InContentType))
118 Если (InContentType == ESlateFontAtlasContentType::Msdf)
121   Записывает в bNeedsUpdate значение true
```

<a id="sym-1573421"></a>

## FSlateFontAtlasRHI::~FSlateFontAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 125 · function

```
FSlateFontAtlasRHI::~FSlateFontAtlasRHI()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1573422"></a>

## FSlateFontAtlasRHI::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 129 · function

```
void FSlateFontAtlasRHI::ReleaseResources()
```

AST · строки 129–134

```
131 Вызывает checkSlow( IsThreadSafeForSlateRendering() )
133 Вызывает BeginReleaseResource( FontTexture.Get() )
```

<a id="sym-1573423"></a>

## FSlateFontAtlasRHI::ConditionalUpdateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 136 · function

```
void FSlateFontAtlasRHI::ConditionalUpdateTexture()
```

AST · строки 136–171

```
138 Если ( bNeedsUpdate )
140   Если (IsInRenderingThread())
142     Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
143     Вызывает FontTexture->InitResource(RHICmdList)
145     Объявляет — uint32 DestStride;
146     Объявляет — uint8* TempData = (uint8*)RHICmdList.LockTexture2D( FontTexture->GetTypedResource(), 0, RLM_WriteOnly, /*out*/ DestStride, false );
148     Вызывает FMemory::Memcpy( TempData, AtlasData.GetData(), GetSlateFontAtlasContentBytesPerPixel(ContentType)*AtlasWidth*AtlasHeight )
149     Вызывает RHICmdList.UnlockTexture2D( FontTexture->GetTypedResource(),0,false )
151   Иначе
153     Вызывает checkSlow( IsThreadSafeForSlateRendering() )
155     Вызывает BeginInitResource( FontTexture.Get() )
157     Объявляет — FSlateFontAtlasRHI* Atlas = this;
158     Вызывает ENQUEUE_RENDER_COMMAND(SlateUpdateFontAtlasTextureCommand)( [Atlas](FRHICommandListImmediate& RHICmdList) { uint32 DestStride; uint8* TempData = (uint8*)RHICmdList.LockTexture2D( Atlas->FontTexture->GetTypedResource(), 0, RLM_WriteOnly, /*out*/ DestStride, false ); // check( DestStride == Atlas.BytesPerPixel * Atlas.AtlasWidth ); // Temporarily disabling check FMemory::Memcpy( TempData, Atlas->AtlasData.GetData(), GetSlateFontAtlasContentBytesPerPixel(Atlas->GetContentType())*Atlas->AtlasWidth*Atlas->AtlasHeight ); RHICmdList.UnlockTexture2D( Atlas->FontTexture->GetTypedResource(),0,false ); })
169   Записывает в bNeedsUpdate значение false
```

<a id="sym-1573424"></a>

## FSlateFontAtlasRHI::ConditionalUpdateTexture::__anona066dcf90102

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 160 · function

```
FSlateFontAtlasRHI::ConditionalUpdateTexture::__anona066dcf90102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 160–166

```
159 Захват лямбды — [Atlas]
161 Объявляет — uint32 DestStride;
162 Объявляет — uint8* TempData = (uint8*)RHICmdList.LockTexture2D( Atlas->FontTexture->GetTypedResource(), 0, RLM_WriteOnly, /*out*/ DestStride, false );
164 Вызывает FMemory::Memcpy( TempData, Atlas->AtlasData.GetData(), GetSlateFontAtlasContentBytesPerPixel(Atlas->GetContentType())*Atlas->AtlasWidth*Atlas->AtlasHeight )
165 Вызывает RHICmdList.UnlockTexture2D( Atlas->FontTexture->GetTypedResource(),0,false )
```

<a id="sym-1573425"></a>

## FSlateFontTextureRHI::FSlateFontTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 173 · function

```
FSlateFontTextureRHI::FSlateFontTextureRHI(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData)
```

AST · строки 173–199

```
174 Инициализирует — : FontTexture(new FSlateFontTextureRHIResource(InWidth, InHeight, InContentType))
176 Если (IsInRenderingThread())
178   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
180   Вызывает FontTexture->InitResource(RHICmdList)
181   Вызывает UpdateTextureFromSource(RHICmdList, InWidth, InHeight, InRawData)
183 Иначе
185   Вызывает checkSlow(IsThreadSafeForSlateRendering())
187   Вызывает PendingSourceData.Reset(new FPendingSourceData(InWidth, InHeight, InRawData))
189   Вызывает BeginInitResource(FontTexture.Get())
191   Объявляет — FSlateFontTextureRHI* This = this;
192   Вызывает ENQUEUE_RENDER_COMMAND(SlateUpdateFontTextureCommand)( [This](FRHICommandListImmediate& RHICmdList) { This->UpdateTextureFromSource(RHICmdList, This->PendingSourceData->SourceWidth, This->PendingSourceData->SourceHeight, This->PendingSourceData->SourceData); This->PendingSourceData.Reset(); })
```

<a id="sym-1573426"></a>

## FSlateFontTextureRHI::FSlateFontTextureRHI::__anona066dcf90202

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 194 · function

```
FSlateFontTextureRHI::FSlateFontTextureRHI::__anona066dcf90202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 194–197

```
193 Захват лямбды — [This]
195 Вызывает This->UpdateTextureFromSource(RHICmdList, This->PendingSourceData->SourceWidth, This->PendingSourceData->SourceHeight, This->PendingSourceData->SourceData)
196 Вызывает This->PendingSourceData.Reset()
```

<a id="sym-1573427"></a>

## FSlateFontTextureRHI::~FSlateFontTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 201 · function

```
FSlateFontTextureRHI::~FSlateFontTextureRHI()
```

AST · строки 201–203

```
202 Пустое тело функции.
```

<a id="sym-1573428"></a>

## FSlateFontTextureRHI::GetAtlasDataCopy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 205 · function

```
void FSlateFontTextureRHI::GetAtlasDataCopy(TArray<uint8> & OutData) const
```

Передаёт управление OutData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–209

```
207 Вызывает OutData.Empty()
```

<a id="sym-1573429"></a>

## FSlateFontTextureRHI::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 211 · function

```
void FSlateFontTextureRHI::ReleaseResources()
```

AST · строки 211–216

```
213 Вызывает checkSlow(IsThreadSafeForSlateRendering())
215 Вызывает BeginReleaseResource(FontTexture.Get())
```

<a id="sym-1573430"></a>

## FSlateFontTextureRHI::UpdateTextureFromSource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.cpp, строка 218 · function

```
void FSlateFontTextureRHI::UpdateTextureFromSource(FRHICommandListImmediate & RHICmdList,const uint32 SourceWidth,const uint32 SourceHeight,const TArray<uint8> & SourceData)
```

AST · строки 218–239

```
220 Объявляет — const uint32 BytesPerPixel = GetSlateFontAtlasContentBytesPerPixel(GetContentType());
222 Объявляет — uint32 DestStride;
223 Объявляет — uint8* LockedTextureData = static_cast<uint8*>(RHICmdList.LockTexture2D(FontTexture->GetTypedResource(), 0, RLM_WriteOnly, /*out*/ DestStride, false));
226 Если (BytesPerPixel * SourceWidth == DestStride)
228   Вызывает FMemory::Memcpy(LockedTextureData, SourceData.GetData(), BytesPerPixel * SourceWidth * SourceHeight)
230 Иначе
232   Цикл — for (uint32 RowIndex = 0; RowIndex < SourceHeight; ++RowIndex)
234     Вызывает FMemory::Memcpy(LockedTextureData + (RowIndex * DestStride), SourceData.GetData() + (RowIndex * SourceWidth), BytesPerPixel * SourceWidth)
238 Вызывает RHICmdList.UnlockTexture2D(FontTexture->GetTypedResource(), 0, false)
```

<a id="sym-1573431"></a>

## FSlateFontTextureRHIResource::FSlateFontTextureRHIResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 23 · prototype

```
FSlateFontTextureRHIResource::FSlateFontTextureRHIResource(uint32 InWidth,uint32 InHeight,ESlateFontAtlasContentType InContentType)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573416)

Комментарий исходника

```
Constructor.  Initializes the texture

@param InWidth The width of the texture
@param InHeight The height of the texture
```

<a id="sym-1573432"></a>

## FSlateFontTextureRHIResource::GetWidth

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 26 · function

```
uint32 FSlateFontTextureRHIResource::GetWidth() const
```

AST · строки 26–26

```
26 Возвращает Width
```

<a id="sym-1573433"></a>

## FSlateFontTextureRHIResource::GetHeight

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 27 · function

```
uint32 FSlateFontTextureRHIResource::GetHeight() const
```

AST · строки 27–27

```
27 Возвращает Height
```

<a id="sym-1573434"></a>

## FSlateFontTextureRHIResource::GetSizeX

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 30 · function

```
uint32 FSlateFontTextureRHIResource::GetSizeX() const
```

AST · строки 30–30

```
30 Возвращает Width
```

<a id="sym-1573435"></a>

## FSlateFontTextureRHIResource::GetSizeY

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 31 · function

```
uint32 FSlateFontTextureRHIResource::GetSizeY() const
```

AST · строки 31–31

```
31 Возвращает Height
```

<a id="sym-1573436"></a>

## FSlateFontTextureRHIResource::GetFriendlyName

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 32 · function

```
FString FSlateFontTextureRHIResource::GetFriendlyName() const
```

Возвращает результат TEXT с аргументами "FSlateFontTextureRHIResource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("FSlateFontTextureRHIResource")
```

<a id="sym-1573437"></a>

## FSlateFontTextureRHIResource::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 35 · prototype

```
void FSlateFontTextureRHIResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573417)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1573438"></a>

## FSlateFontTextureRHIResource::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 36 · prototype

```
void FSlateFontTextureRHIResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573418)

<a id="sym-1573439"></a>

## FSlateFontTextureRHIResource::GetContentType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 39 · function

```
ESlateFontAtlasContentType FSlateFontTextureRHIResource::GetContentType() const
```

AST · строки 39–39

```
39 Возвращает ContentType
```

<a id="sym-1573440"></a>

## FSlateFontTextureRHIResource::GetRHIPixelFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 42 · prototype

```
EPixelFormat FSlateFontTextureRHIResource::GetRHIPixelFormat() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573419)

<a id="sym-1573441"></a>

## FSlateFontAtlasRHI::FSlateFontAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 60 · prototype

```
FSlateFontAtlasRHI::FSlateFontAtlasRHI(uint32 Width,uint32 Height,ESlateFontAtlasContentType InContentType,ESlateTextureAtlasPaddingStyle InPaddingStyle)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573420)

<a id="sym-1573442"></a>

## FSlateFontAtlasRHI::~FSlateFontAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 61 · prototype

```
FSlateFontAtlasRHI::~FSlateFontAtlasRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573421)

<a id="sym-1573443"></a>

## FSlateFontAtlasRHI::GetSlateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 66 · function

```
class:FSlateShaderResource * FSlateFontAtlasRHI::GetSlateTexture() const
```

Возвращает результат FontTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает FontTexture.Get()
```

<a id="sym-1573444"></a>

## FSlateFontAtlasRHI::GetEngineTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 67 · function

```
class:FTextureResource * FSlateFontAtlasRHI::GetEngineTexture()
```

Возвращает результат FontTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FontTexture.Get()
```

<a id="sym-1573445"></a>

## FSlateFontAtlasRHI::ConditionalUpdateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 68 · prototype

```
void FSlateFontAtlasRHI::ConditionalUpdateTexture()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573423)

<a id="sym-1573446"></a>

## FSlateFontAtlasRHI::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 69 · prototype

```
void FSlateFontAtlasRHI::ReleaseResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573422)

<a id="sym-1573447"></a>

## FSlateFontTextureRHI::FSlateFontTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 80 · prototype

```
FSlateFontTextureRHI::FSlateFontTextureRHI(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573425)

<a id="sym-1573448"></a>

## FSlateFontTextureRHI::~FSlateFontTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 81 · prototype

```
FSlateFontTextureRHI::~FSlateFontTextureRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573427)

<a id="sym-1573449"></a>

## FSlateFontTextureRHI::GetSlateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 86 · function

```
class:FSlateShaderResource * FSlateFontTextureRHI::GetSlateTexture() const
```

Возвращает результат FontTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FontTexture.Get()
```

<a id="sym-1573450"></a>

## FSlateFontTextureRHI::GetEngineTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 87 · function

```
class:FTextureResource * FSlateFontTextureRHI::GetEngineTexture()
```

Возвращает результат FontTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает FontTexture.Get()
```

<a id="sym-1573451"></a>

## FSlateFontTextureRHI::GetContentType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 88 · function

```
ESlateFontAtlasContentType FSlateFontTextureRHI::GetContentType() const
```

Возвращает результат FontTexture->GetContentType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FontTexture->GetContentType()
```

<a id="sym-1573452"></a>

## FSlateFontTextureRHI::ReleaseRenderingResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 89 · function

```
void FSlateFontTextureRHI::ReleaseRenderingResources()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает ReleaseResources()
```

<a id="sym-1573453"></a>

## FSlateFontTextureRHI::GetAtlasDataCopy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 93 · prototype

```
void FSlateFontTextureRHI::GetAtlasDataCopy(TArray<uint8> & OutData) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573428)

<a id="sym-1573454"></a>

## FSlateFontTextureRHI::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 95 · prototype

```
void FSlateFontTextureRHI::ReleaseResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573429)

<a id="sym-1573455"></a>

## FSlateFontTextureRHI::UpdateTextureFromSource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 97 · prototype

```
void FSlateFontTextureRHI::UpdateTextureFromSource(FRHICommandListImmediate & RHICmdList,const uint32 SourceWidth,const uint32 SourceHeight,const TArray<uint8> & SourceData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573430)

<a id="sym-1573456"></a>

## FSlateFontTextureRHI::FPendingSourceData::FPendingSourceData

Source/Runtime/SlateRHIRenderer/Private/SlateRHIFontTexture.h, строка 101 · function

```
FSlateFontTextureRHI::FPendingSourceData::FPendingSourceData(uint32 InSourceWidth,uint32 InSourceHeight,TArray<uint8> InSourceData)
```

AST · строки 101–106

```
102 Инициализирует — : SourceWidth(InSourceWidth) , SourceHeight(InSourceHeight) , SourceData(MoveTemp(InSourceData))
105 Пустое тело функции.
```

<a id="sym-1573457"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 72 · prototype

```
CSV_DEFINE_CATEGORY(RenderThreadIdle,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1573458"></a>

## IsVSyncRequired

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 182 · function

```
bool IsVSyncRequired(const FSlateElementBatcher & ElementBatcher)
```

AST · строки 182–198

```
184 Объявляет — bool bLockToVsync = ElementBatcher.RequiresVsync();
186 Если (GIsEditor)
188   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSyncEditor"));
189   Обновляет bLockToVsync операцией |= с (CVar->GetInt() != 0)
191 Иначе
193   Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VSync"));
194   Обновляет bLockToVsync операцией |= с (CVar->GetInt() != 0)
197 Возвращает bLockToVsync
```

<a id="sym-1573459"></a>

## ShouldPresent

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 200 · function

```
bool ShouldPresent(const bool IsCameraCut)
```

AST · строки 200–213

```
202 Объявляет — bool bPresent = true;
205 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SkipPresentOnCameraCut"));
206 Если ((CVar->GetInt() != 0) && IsCameraCut)
208   Записывает в bPresent значение false
212 Возвращает bPresent
```

<a id="sym-1573460"></a>

## CreateSlateProjectionMatrix

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 215 · function

```
FMatrix CreateSlateProjectionMatrix(uint32 Width,uint32 Height)
```

AST · строки 215–232

```
218 Объявляет — const float Left = 0;
219 Объявляет — const float Right = Left + Width;
220 Объявляет — const float Top = 0;
221 Объявляет — const float Bottom = Top + Height;
222 Объявляет — const float ZNear = -100.0f;
223 Объявляет — const float ZFar = 100.0f;
224 Возвращает AdjustProjectionMatrixForRHI( FMatrix( FPlane(2.0f / (Right - Left), 0, 0, 0), FPlane(0, 2.0f / (Top - Bottom), 0, 0), FPlane(0, 0, 1 / (ZNear - ZFar), 0), FPlane((Left + Right) / (Left - Right), (Top + Bottom) / (Bottom - Top), ZNear / (ZNear - ZFar), 1) ) )
```

<a id="sym-1573461"></a>

## FSlateViewportInfo::FSlateViewportInfo

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 254 · prototype

```
FSlateViewportInfo::FSlateViewportInfo(FSlateRHIRenderer & InRenderer,const TSharedRef<SWindow> InWindow,FIntPoint InExtent)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573479)

<a id="sym-1573462"></a>

## FSlateViewportInfo::IsDisplayFormatHDR

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 256 · prototype

```
bool FSlateViewportInfo::IsDisplayFormatHDR() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573492)

<a id="sym-1573463"></a>

## FSlateViewportInfo::ResizeViewport

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 257 · prototype

```
void FSlateViewportInfo::ResizeViewport(FIntPoint ExtentToResizeTo,bool bInFullscreen)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573493)

<a id="sym-1573464"></a>

## FSlateViewportInfo::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 258 · prototype

```
void FSlateViewportInfo::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573491)

<a id="sym-1573465"></a>

## FSlateViewportInfo::IsViewportRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 260 · function

```
bool FSlateViewportInfo::IsViewportRHI() const
```

AST · строки 260–263

```
262 Возвращает ViewportOrTextureRHI.IsType<FViewportRHIRef>()
```

<a id="sym-1573466"></a>

## FSlateViewportInfo::IsTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 265 · function

```
bool FSlateViewportInfo::IsTextureRHI() const
```

AST · строки 265–268

```
267 Возвращает !IsViewportRHI()
```

<a id="sym-1573467"></a>

## FSlateViewportInfo::GetViewportRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 270 · function

```
FViewportRHIRef & FSlateViewportInfo::GetViewportRHI()
```

Границы Ctags · строки 270–270

```
270 Возвращает ViewportOrTextureRHI.Get<FViewportRHIRef>()
```

<a id="sym-1573468"></a>

## FSlateViewportInfo::GetViewportRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 271 · function

```
FViewportRHIRef const & FSlateViewportInfo::GetViewportRHI() const
```

Границы Ctags · строки 271–271

```
271 Возвращает ViewportOrTextureRHI.Get<FViewportRHIRef>()
```

<a id="sym-1573469"></a>

## FSlateViewportInfo::GetTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 272 · function

```
FTextureRHIRef & FSlateViewportInfo::GetTextureRHI()
```

Границы Ctags · строки 272–272

```
272 Возвращает ViewportOrTextureRHI.Get<FTextureRHIRef >()
```

<a id="sym-1573470"></a>

## FSlateViewportInfo::GetTextureRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 273 · function

```
FTextureRHIRef const & FSlateViewportInfo::GetTextureRHI() const
```

Границы Ctags · строки 273–273

```
273 Возвращает ViewportOrTextureRHI.Get<FTextureRHIRef >()
```

<a id="sym-1573471"></a>

## FSlateViewportInfo::GetBackBufferResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 275 · prototype

```
FRHITexture * FSlateViewportInfo::GetBackBufferResource(TOptional<int32> LayerIndex) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573485)

<a id="sym-1573472"></a>

## FSlateViewportInfo::GetBackBufferResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 276 · prototype

```
FRHITexture * FSlateViewportInfo::GetBackBufferResource() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573486)

<a id="sym-1573473"></a>

## FSlateViewportInfo::SetCustomPresent

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 277 · prototype

```
void FSlateViewportInfo::SetCustomPresent(FRHICustomPresent * CustomPresent)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573487)

<a id="sym-1573474"></a>

## FSlateViewportInfo::SetWindowCropSize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 278 · prototype

```
void FSlateViewportInfo::SetWindowCropSize(FIntRect & NewCropWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573489)

<a id="sym-1573475"></a>

## FSlateViewportInfo::CreateNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 280 · prototype

```
void FSlateViewportInfo::CreateNativeLayer(int32 NativeLayer,void * NativeViewHandle)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573482)

<a id="sym-1573476"></a>

## FSlateViewportInfo::DeleteNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 281 · prototype

```
void FSlateViewportInfo::DeleteNativeLayer(int32 NativeLayer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573484)

<a id="sym-1573477"></a>

## FSlateViewportInfo::ClampExtent

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 284 · function

```
FIntPoint FSlateViewportInfo::ClampExtent(FIntPoint Extent)
```

AST · строки 284–302

```
287 Записывает в Extent значение Extent.ComponentMax(FIntPoint(MIN_VIEWPORT_SIZE, MIN_VIEWPORT_SIZE))
289 Если (Extent.X > MAX_VIEWPORT_SIZE)
291   Вызывает UE_LOGF(LogSlate, Warning, "Tried to set viewport width size to %d.  Clamping size to max allowed size of %d instead.", Extent.X, MAX_VIEWPORT_SIZE)
292   Записывает в Extent.X значение MAX_VIEWPORT_SIZE
295 Если (Extent.Y > MAX_VIEWPORT_SIZE)
297   Вызывает UE_LOGF(LogSlate, Warning, "Tried to set viewport height size to %d.  Clamping size to max allowed size of %d instead.", Extent.Y, MAX_VIEWPORT_SIZE)
298   Записывает в Extent.Y значение MAX_VIEWPORT_SIZE
301 Возвращает Extent
```

<a id="sym-1573478"></a>

## FSlateViewportInfo::CreateTexture2D

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 304 · prototype

```
void FSlateViewportInfo::CreateTexture2D()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573480)

<a id="sym-1573479"></a>

## FSlateViewportInfo::FSlateViewportInfo

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 307 · function

```
FSlateViewportInfo::FSlateViewportInfo(FSlateRHIRenderer & InRenderer,const TSharedRef<SWindow> InWindow,FIntPoint InExtent)
```

AST · строки 307–338

```
308 Инициализирует — : Renderer(InRenderer) , Window(InWindow) , ViewportOrTextureRHI(TInPlaceType<FViewportRHIRef>(), nullptr) , Extent(ClampExtent(InExtent)) , ProjectionMatrix(CreateSlateProjectionMatrix(Extent.X, Extent.Y)) , bFullscreen(Renderer.IsViewportFullscreen(*Window))
315 Объявляет — void* OSWindow = Window->GetNativeWindow()->GetOSWindowHandle();
317 Вызывает HDRGetMetaDataForWindow(HDRMetaData, Window->GetPositionInScreen(), Window->GetPositionInScreen() + Window->GetSizeInScreen(), OSWindow)
319 Записывает в PixelFormat значение Renderer.GetViewportPixelFormat(*Window, HDRMetaData.bHDRSupported)
321 Если (Window->GetNativeWindow()->IsRenderingOffScreen())
323   Вызывает ViewportOrTextureRHI.Emplace<FTextureRHIRef>()
324   Вызывает CreateTexture2D()
326 Иначе
328   Записывает в GetViewportRHI() значение RHICreateViewport(OSWindow, Extent.X, Extent.Y, bFullscreen, PixelFormat)
331 Вызывает BeginInitResource(this)
333 Вызывает Window->SetIsHDR(IsDisplayFormatHDR())
337 Вызывает CreateNativeLayer(std::numeric_limits<int32>::min(), nullptr)
```

<a id="sym-1573480"></a>

## FSlateViewportInfo::CreateTexture2D

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 340 · function

```
void FSlateViewportInfo::CreateTexture2D()
```

AST · строки 340–355

```
342 Вызывает check(IsTextureRHI())
344 Вызывает ENQUEUE_RENDER_COMMAND(CreateOffScreenTexture)([this](FRHICommandListImmediate& RHICmdList) { FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("SlateOffScreenViewportTexture"), Extent, PixelFormat) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable) .SetClearValue(FClearValueBinding::Transparent) .SetInitialState(ERHIAccess::SRVMask); GetTextureRHI() = RHICmdList.CreateTexture(CreateDesc); })
354 Вызывает FlushRenderingCommands()
```

<a id="sym-1573481"></a>

## FSlateViewportInfo::CreateTexture2D::__anon6e97ef680102

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 345 · function

```
FSlateViewportInfo::CreateTexture2D::__anon6e97ef680102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 345–352

```
344 Захват лямбды — [this]
346 Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("SlateOffScreenViewportTexture"), Extent, PixelFormat) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable) .SetClearValue(FClearValueBinding::Transparent) .SetInitialState(ERHIAccess::SRVMask);
351 Записывает в GetTextureRHI() значение RHICmdList.CreateTexture(CreateDesc)
```

<a id="sym-1573482"></a>

## FSlateViewportInfo::CreateNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 357 · function

```
void FSlateViewportInfo::CreateNativeLayer(int32 NativeLayer,void * NativeViewHandle)
```

AST · строки 357–409

```
361 Вызывает FlushRenderingCommands()
363 Объявляет — bool bAlreadyCreated = false;
364 Вызывает Layers.NativeLayers.Add(NativeLayer, &bAlreadyCreated)
367 Объявляет — TArray<int32> NativeLayersSorted = Layers.NativeLayers.Array();
368 Вызывает NativeLayersSorted.Sort([](const int32& A, const int32& B) { return A > B; })
373 Вызывает Layers.Ranges.Empty()
374 Цикл — for (int32 Index = 0; NativeLayersSorted.Num() > Index; ++Index)
376   Объявляет — TInterval<int32>& Range = Layers.Ranges.Emplace_GetRef();
378   Если (Index == 0)
380     Записывает в Range.Min значение NativeLayersSorted[Index]
381     Записывает в Range.Max значение std::numeric_limits<int32>::max()
383   Иначе
383     Если (Index == Layers.NativeLayers.Num() - 1)
385       Вызывает check(NativeLayersSorted[Index] == std::numeric_limits<int32>::min())
387       Записывает в Range.Min значение std::numeric_limits<int32>::min()
388       Записывает в Range.Max значение NativeLayersSorted[Index - 1]
390     Иначе
392       Записывает в Range.Min значение NativeLayersSorted[Index]
393       Записывает в Range.Max значение NativeLayersSorted[Index - 1]
397 Если (!bAlreadyCreated)
399   Если (IsViewportRHI())
401     Вызывает GetViewportRHI()->CreateNativeLayer(NativeLayer, NativeViewHandle, Layers.Ranges)
403   Иначе
406     Вызывает checkf(NativeLayer == std::numeric_limits<int32>::min(), TEXT("Layered viewports are not currently implemented for off-screen rendering."))
```

<a id="sym-1573483"></a>

## FSlateViewportInfo::CreateNativeLayer::__anon6e97ef680202

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 369 · function

```
FSlateViewportInfo::CreateNativeLayer::__anon6e97ef680202(const int32& A, const int32& B)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — []
370 Возвращает A > B
```

<a id="sym-1573484"></a>

## FSlateViewportInfo::DeleteNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 411 · function

```
void FSlateViewportInfo::DeleteNativeLayer(int32 NativeLayer)
```

AST · строки 411–452

```
415 Вызывает FlushRenderingCommands()
418 Вызывает check(NativeLayer != std::numeric_limits<int32>::min())
420 Вызывает check(Layers.NativeLayers.Contains(NativeLayer))
421 Вызывает Layers.NativeLayers.Remove(NativeLayer)
423 Если (IsViewportRHI())
425   Вызывает GetViewportRHI()->DeleteNativeLayer(NativeLayer)
427 Иначе
430   Вызывает checkf(false, TEXT("Layered viewports are not currently implemented for off-screen rendering."))
433 Объявляет — bool FoundLayerRangeToRemove = false;
436 Цикл — for (int32 Index = Layers.Ranges.Num() - 2; 0 <= Index; --Index)
438   Если (NativeLayer == Layers.Ranges[Index].Min)
441     Вызывает check(Layers.Ranges[Index + 1].Max == NativeLayer)
443     Записывает в Layers.Ranges[Index + 1].Max значение Layers.Ranges[Index].Max
444     Вызывает Layers.Ranges.RemoveAt(Index)
445     Записывает в FoundLayerRangeToRemove значение true
447     Выходит из ближайшего цикла или switch — break;
451 Вызывает check(FoundLayerRangeToRemove)
```

<a id="sym-1573485"></a>

## FSlateViewportInfo::GetBackBufferResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 454 · function

```
FRHITexture * FSlateViewportInfo::GetBackBufferResource(TOptional<int32> LayerIndex) const
```

AST · строки 454–476

```
456 Вызывает check(IsInRenderingThread())
457 Если (IsViewportRHI())
459   Если (Layers.NativeLayers.Num() > 1)
461     Возвращает LayerIndex.IsSet() ? RHIGetViewportBackBufferAtLayerIndex(GetViewportRHI(), LayerIndex.GetValue()) : RHIGetViewportBackBuffer(GetViewportRHI())
465   Иначе
467     Вызывает check(!LayerIndex.IsSet() || LayerIndex.GetValue() == std::numeric_limits<int32>::min())
468     Возвращает RHIGetViewportBackBuffer(GetViewportRHI())
471 Иначе
473   Вызывает checkf(!LayerIndex.IsSet() || LayerIndex.GetValue() == std::numeric_limits<int32>::min(), TEXT("Layers not currently implemented for off-screen rendering"))
474   Возвращает GetTextureRHI()
```

<a id="sym-1573486"></a>

## FSlateViewportInfo::GetBackBufferResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 478 · function

```
FRHITexture * FSlateViewportInfo::GetBackBufferResource() const
```

Возвращает результат GetBackBufferResource с аргументами {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает GetBackBufferResource({})
```

<a id="sym-1573487"></a>

## FSlateViewportInfo::SetCustomPresent

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 483 · function

```
void FSlateViewportInfo::SetCustomPresent(FRHICustomPresent * CustomPresent)
```

AST · строки 483–494

```
485 Вызывает check(IsInRenderingThread())
486 Если (IsViewportRHI())
488   Вызывает FRHICommandListImmediate::Get().EnqueueLambda(TEXT("SetCustomPresent"), [ViewportRHI = GetViewportRHI(), CustomPresent](FRHICommandListImmediate&) { ViewportRHI->SetCustomPresent(CustomPresent); })
```

<a id="sym-1573488"></a>

## FSlateViewportInfo::SetCustomPresent::__anon6e97ef680302

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 490 · function

```
FSlateViewportInfo::SetCustomPresent::__anon6e97ef680302(FRHICommandListImmediate&)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [ViewportRHI = GetViewportRHI(), CustomPresent]
491 Вызывает ViewportRHI->SetCustomPresent(CustomPresent)
```

<a id="sym-1573489"></a>

## FSlateViewportInfo::SetWindowCropSize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 496 · function

```
void FSlateViewportInfo::SetWindowCropSize(FIntRect & NewCropWindow)
```

AST · строки 496–507

```
498 Вызывает check(IsInRenderingThread())
499 Если (IsViewportRHI())
501   Вызывает FRHICommandListImmediate::Get().EnqueueLambda(TEXT("SetWindowCropSize"), [ViewportRHI = GetViewportRHI(), RHINewCropWindow = NewCropWindow](FRHICommandListImmediate&) { ViewportRHI->SetWindowCropSize(RHINewCropWindow); })
```

<a id="sym-1573490"></a>

## FSlateViewportInfo::SetWindowCropSize::__anon6e97ef680402

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 503 · function

```
FSlateViewportInfo::SetWindowCropSize::__anon6e97ef680402(FRHICommandListImmediate&)
```

Лямбда AST · строки 503–505

```
502 Захват лямбды — [ViewportRHI = GetViewportRHI(), RHINewCropWindow = NewCropWindow]
504 Вызывает ViewportRHI->SetWindowCropSize(RHINewCropWindow)
```

<a id="sym-1573491"></a>

## FSlateViewportInfo::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 509 · function

```
void FSlateViewportInfo::ReleaseRHI()
```

AST · строки 509–522

```
512 Вызывает FRHICommandListImmediate::Get().SubmitAndBlockUntilGPUIdle()
514 Если (IsViewportRHI())
516   Записывает в GetViewportRHI() значение nullptr
518 Иначе
520   Записывает в GetTextureRHI() значение nullptr
```

<a id="sym-1573492"></a>

## FSlateViewportInfo::IsDisplayFormatHDR

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 524 · function

```
bool FSlateViewportInfo::IsDisplayFormatHDR() const
```

AST · строки 524–527

```
526 Возвращает HDRMetaData.bHDRSupported
```

<a id="sym-1573493"></a>

## FSlateViewportInfo::ResizeViewport

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 529 · function

```
void FSlateViewportInfo::ResizeViewport(FIntPoint ExtentToResizeTo,bool bInFullscreen)
```

AST · строки 529–592

```
531 Вызывает check(IsThreadSafeForSlateRendering())
532 Если (!IsInGameThread() || IsInSlateThread())
534   Завершает вызов без значения
537 Записывает в ExtentToResizeTo значение ClampExtent(ExtentToResizeTo)
539 Объявляет — FHDRMetaData NewHDRMetaData;
540 Вызывает HDRGetMetaDataForWindow(NewHDRMetaData, Window->GetPositionInScreen(), Window->GetPositionInScreen() + Window->GetSizeInScreen(), Window->GetNativeWindow()->GetOSWindowHandle())
542 Объявляет — bool bHDRStale = false;
543 Обновляет bHDRStale операцией |= с NewHDRMetaData.DisplayOutputFormat != HDRMetaData.DisplayOutputFormat
544 Обновляет bHDRStale операцией |= с NewHDRMetaData.DisplayColorGamut != HDRMetaData.DisplayColorGamut
545 Обновляет bHDRStale операцией |= с NewHDRMetaData.HDRPaperWhiteInNits != HDRMetaData.HDRPaperWhiteInNits
546 Обновляет bHDRStale операцией |= с NewHDRMetaData.bHDRSupported != HDRMetaData.bHDRSupported
548 Если (bHDRStale || Extent != ExtentToResizeTo || bFullscreen != bInFullscreen)
555   Вызывает SuspendTextureStreamingRenderTasks()
558   Вызывает ENQUEUE_RENDER_COMMAND(FAsyncCleanup)([](FRHICommandListImmediate&) { FRDGBuilder::WaitForAsyncDeleteTask(); })
564   Вызывает FlushRenderingCommands()
566   Записывает в Extent значение ExtentToResizeTo
567   Записывает в ProjectionMatrix значение CreateSlateProjectionMatrix(Extent.X, Extent.Y)
568   Записывает в bFullscreen значение bInFullscreen
569   Записывает в HDRMetaData значение NewHDRMetaData
571   Записывает в PixelFormat значение Renderer.GetViewportPixelFormat(*Window, HDRMetaData.bHDRSupported)
573   Если (IsViewportRHI())
575     Вызывает ensureMsgf(GetViewportRHI()->GetRefCount() == 1, TEXT("Viewport backbuffer was not properly released"))
576     Вызывает RHIResizeViewport(GetViewportRHI(), Extent.X, Extent.Y, bFullscreen, PixelFormat)
578   Иначе
580     Вызывает CreateTexture2D()
584   Вызывает ResumeTextureStreamingRenderTasks()
587   Если (bHDRStale)
589     Вызывает Window->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1573494"></a>

## FSlateViewportInfo::ResizeViewport::__anon6e97ef680502

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 559 · function

```
FSlateViewportInfo::ResizeViewport::__anon6e97ef680502(FRHICommandListImmediate&)
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — []
560 Вызывает FRDGBuilder::WaitForAsyncDeleteTask()
```

<a id="sym-1573495"></a>

## FSlateRHIRenderer::FSlateRHIRenderer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 620 · function

```
FSlateRHIRenderer::FSlateRHIRenderer(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateRHIResourceManager> InResourceManager)
```

AST · строки 620–629

```
621 Инициализирует — : FSlateRenderer(InSlateFontServices) , ResourceManager(InResourceManager) , bIsStandaloneStereoOnlyDevice(IHeadMountedDisplayModule::IsAvailable() && IHeadMountedDisplayModule::Get().IsStandaloneStereoOnlyDevice())
625 Перебор — for (uint64& LastFramePostBufferUsed : LastFramesPostBufferUsed)
627   Записывает в LastFramePostBufferUsed значение 0
```

<a id="sym-1573496"></a>

## FSlateRHIRenderer::Initialize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 631 · function

```
bool FSlateRHIRenderer::Initialize()
```

AST · строки 631–647

```
633 Вызывает LoadUsedTextures()
635 Записывает в RenderingPolicy значение MakeShareable(new FSlateRHIRenderingPolicy(SlateFontServices.ToSharedRef(), ResourceManager.ToSharedRef()))
637 Записывает в ElementBatcher значение MakeUnique<FSlateElementBatcher>(RenderingPolicy.ToSharedRef())
639 Записывает в CurrentSceneIndex значение -1
640 Вызывает ActiveScenes.Empty()
642 Если (!SceneRemovedHandle.IsValid())
644   Записывает в SceneRemovedHandle значение GetRendererModule().GetSceneRemovedEvent().AddRaw(this, &FSlateRHIRenderer::OnSceneRemoved)
646 Возвращает true
```

<a id="sym-1573497"></a>

## FSlateRHIRenderer::Destroy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 649 · function

```
void FSlateRHIRenderer::Destroy()
```

AST · строки 649–683

```
651 Если (SceneRemovedHandle.IsValid())
653   Вызывает GetRendererModule().GetSceneRemovedEvent().Remove(SceneRemovedHandle)
654   Вызывает SceneRemovedHandle.Reset()
657 Вызывает ResourceManager->ReleaseResources()
658 Вызывает SlateFontServices->ReleaseResources()
660 Перебор — for (auto& Entry : WindowToViewportInfo)
662   Вызывает BeginReleaseResource(Entry.Value)
665 Вызывает FlushPendingDeletes()
666 Вызывает FlushRenderingCommands()
668 Вызывает ElementBatcher.Reset()
669 Вызывает RenderingPolicy.Reset()
670 Вызывает ResourceManager.Reset()
671 Вызывает SlateFontServices.Reset()
673 Вызывает DeferredUpdateContexts.Empty()
675 Перебор — for (auto& Entry : WindowToViewportInfo)
677   Операция — delete Entry.Value
679 Вызывает WindowToViewportInfo.Empty()
681 Записывает в CurrentSceneIndex значение -1
682 Вызывает ActiveScenes.Empty()
```

<a id="sym-1573498"></a>

## FSlateRHIRenderer::AcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 686 · function

```
FSlateDrawBuffer & FSlateRHIRenderer::AcquireDrawBuffer()
```

Границы Ctags · строки 686–719

```
688 Записывает в FreeBufferIndex значение (FreeBufferIndex + 1) % NumDrawBuffers
690 Объявляет — FSlateDrawBuffer* Buffer = &DrawBuffers[FreeBufferIndex];
692 Цикл с условием — while (!Buffer->Lock())
696   Если (IsInSlateThread())
701     Вызывает FPlatformProcess::Sleep(0.001f)
703   Иначе
705     Вызывает FlushCommands()
706     Записывает в FreeBufferIndex значение (FreeBufferIndex + 1) % NumDrawBuffers
710   Записывает в Buffer значение &DrawBuffers[FreeBufferIndex]
714 Вызывает DynamicBrushesToRemove[FreeBufferIndex].Empty()
716 Вызывает Buffer->ClearBuffer()
717 Вызывает Buffer->UpdateResourceVersion(ResourceVersion)
718 Возвращает *Buffer
```

<a id="sym-1573499"></a>

## FSlateRHIRenderer::ReleaseDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 721 · function

```
void FSlateRHIRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & WindowDrawBuffer)
```

AST · строки 721–740

```
723 Ветка препроцессора — #if DO_CHECK
724   Объявляет — bool bFound = false;
725   Цикл — for (int32 Index = 0; Index < NumDrawBuffers; ++Index)
727     Если (&DrawBuffers[Index] == &WindowDrawBuffer)
729       Записывает в bFound значение true
730       Выходит из ближайшего цикла или switch — break;
733   Вызывает ensureMsgf(bFound, TEXT("It release a DrawBuffer that is not a member of the SlateRHIRenderer"))
736 Вызывает ENQUEUE_RENDER_COMMAND(SlateReleaseDrawBufferCommand)([&WindowDrawBuffer](FRHICommandList& RHICmdList) { WindowDrawBuffer.Unlock(FRDGBuilder::GetAsyncExecuteTask()); })
```

<a id="sym-1573500"></a>

## FSlateRHIRenderer::ReleaseDrawBuffer::__anon6e97ef680602

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 737 · function

```
FSlateRHIRenderer::ReleaseDrawBuffer::__anon6e97ef680602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — [&WindowDrawBuffer]
738 Вызывает WindowDrawBuffer.Unlock(FRDGBuilder::GetAsyncExecuteTask())
```

<a id="sym-1573501"></a>

## FSlateRHIRenderer::CreateViewport

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 742 · function

```
void FSlateRHIRenderer::CreateViewport(const TSharedRef<SWindow> Window)
```

AST · строки 742–758

```
744 Если (WindowToViewportInfo.Contains(&Window.Get()))
746   Завершает вызов без значения
749 Вызывает FlushRenderingCommands()
751 Объявляет — const FVector2f ViewportSize = Window->GetViewportSize();
753 Объявляет — FIntPoint Extent;
754 Записывает в Extent.X значение FMath::CeilToInt(ViewportSize.X)
755 Записывает в Extent.Y значение FMath::CeilToInt(ViewportSize.Y)
757 Вызывает WindowToViewportInfo.Add(&Window.Get(), new FSlateViewportInfo(*this, Window, Extent))
```

<a id="sym-1573502"></a>

## FSlateRHIRenderer::GetViewportPixelFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 760 · function

```
EPixelFormat FSlateRHIRenderer::GetViewportPixelFormat(const SWindow & Window,bool bDisplayFormatIsHDR)
```

AST с фрагментами · строки 760–781

```
763 Если (bDisplayFormatIsHDR)
765   Возвращает GRHIHDRDisplayOutputFormat
769 Фрагмент с неоднозначным синтаксисом — if (bIsStandaloneStereoOnlyDevice
770 Ветка препроцессора — #if ALPHA_BLENDED_WINDOWS
771   Фрагмент с неоднозначным синтаксисом — || ((Window.GetTransparencySupport() == EWindowTransparency::PerPixel) && !IsDefaultBackBufferLinearSDR()) #endif )
775   Возвращает GetSlateRecommendedColorFormat()
779   Объявляет — static const auto CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat"));
780   Возвращает EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::FromInt(CVarDefaultBackBufferPixelFormat->GetValueOnGameThread()))
```

<a id="sym-1573503"></a>

## FSlateRHIRenderer::OnVirtualDesktopSizeChanged

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 783 · function

```
void FSlateRHIRenderer::OnVirtualDesktopSizeChanged(const FDisplayMetrics & NewDisplayMetric)
```

Выполняет присваивание bUpdateHDRDisplayInformation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 783–789

```
788 Записывает в bUpdateHDRDisplayInformation значение true
```

<a id="sym-1573504"></a>

## FSlateRHIRenderer::UpdateFullscreenState

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 791 · function

```
void FSlateRHIRenderer::UpdateFullscreenState(const TSharedRef<SWindow> Window,uint32 OverrideResX,uint32 OverrideResY)
```

AST · строки 791–816

```
793 Объявляет — FSlateViewportInfo* ViewInfo = WindowToViewportInfo.FindRef(&Window.Get());
795 Если (!ViewInfo)
797   Вызывает CreateViewport(Window)
800 Записывает в ViewInfo значение WindowToViewportInfo.FindRef(&Window.Get())
802 Если (ViewInfo)
804   Объявляет — const bool bFullscreen = IsViewportFullscreen(*Window);
805   Объявляет — const bool bIsRenderingStereo = GEngine && GEngine->XRSystem.IsValid() && GEngine->StereoRenderingDevice.IsValid() && GEngine->StereoRenderingDevice->IsStereoEnabled();
807   Объявляет — FIntPoint ExtentToResizeTo(OverrideResX ? OverrideResX : GSystemResolution.ResX, OverrideResY ? OverrideResY : GSystemResolution.ResY);
809   Если ((GIsEditor && Window->IsViewportSizeDrivenByWindow()) || (Window->GetWindowMode() == EWindowMode::WindowedFullscreen) || bIsRenderingStereo)
811     Записывает в ExtentToResizeTo значение ViewInfo->Extent
814   Вызывает ViewInfo->ResizeViewport(ExtentToResizeTo, bFullscreen)
```

<a id="sym-1573505"></a>

## FSlateRHIRenderer::SetSystemResolution

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 818 · function

```
void FSlateRHIRenderer::SetSystemResolution(uint32 Width,uint32 Height)
```

AST · строки 818–822

```
820 Вызывает FSystemResolution::RequestResolutionChange(Width, Height, FPlatformProperties::HasFixedResolution() ? EWindowMode::Fullscreen : GSystemResolution.WindowMode)
821 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
```

<a id="sym-1573506"></a>

## FSlateRHIRenderer::RestoreSystemResolution

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 824 · function

```
void FSlateRHIRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

AST · строки 824–833

```
826 Если (!GIsEditor && InWindow->GetWindowMode() == EWindowMode::Fullscreen)
831   Вызывает GSystemResolution.ForceRefresh()
```

<a id="sym-1573507"></a>

## FSlateRHIRenderer::OnWindowDestroyed

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 835 · function

```
void FSlateRHIRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 835–854

```
837 Если (FSlateViewportInfo** ViewportInfoPtr = WindowToViewportInfo.Find(&InWindow.Get()))
839   Объявляет — FSlateViewportInfo* ViewportInfo = *ViewportInfoPtr;
842   Вызывает FlushRenderingCommands()
843   Вызывает BeginReleaseResource(ViewportInfo)
844   Вызывает FlushRenderingCommands()
845   Операция — delete ViewportInfo
847   Вызывает WindowToViewportInfo.Remove(&InWindow.Get())
852   Вызывает FlushRenderingCommands()
```

<a id="sym-1573508"></a>

## SupportsCompositeUIWithSceneHDR

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 857 · function

```
bool SupportsCompositeUIWithSceneHDR(const EShaderPlatform Platform)
```

AST · строки 857–860

```
859 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5) && (RHISupportsGeometryShaders(Platform) || RHISupportsVertexShaderLayer(Platform))
```

<a id="sym-1573509"></a>

## CompositeUIWithSceneHDR

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 862 · function

```
bool CompositeUIWithSceneHDR()
```

AST · строки 862–868

```
864 Возвращает GRHISupportsHDROutput && RHISupportsVolumeTextureRendering(GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel)) && SupportsCompositeUIWithSceneHDR(GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel)) && CVarUICompositeMode.GetValueOnAnyThread() != 0
```

<a id="sym-1573510"></a>

## FCompositeShader::FCompositeShader

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 894 · function

```
FCompositeShader::FCompositeShader()
```

AST · строки 894–894

```
894 Пустое тело функции.
```

<a id="sym-1573511"></a>

## FCompositeShader::FCompositeShader

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 896 · function

```
FCompositeShader::FCompositeShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 896–898

```
897 Инициализирует — : FGlobalShader(Initializer)
898 Пустое тело функции.
```

<a id="sym-1573512"></a>

## FCompositeShader::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 900 · function

```
bool FCompositeShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат SupportsCompositeUIWithSceneHDR с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–903

```
902 Возвращает SupportsCompositeUIWithSceneHDR(Parameters.Platform)
```

<a id="sym-1573513"></a>

## FCompositePS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 909 · prototype

```
FCompositePS::DECLARE_GLOBAL_SHADER(FCompositePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573514"></a>

## FCompositePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 910 · prototype

```
FCompositePS::SHADER_USE_PARAMETER_STRUCT(FCompositePS,FCompositeShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573515"></a>

## FCompositeCS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 927 · prototype

```
FCompositeCS::DECLARE_GLOBAL_SHADER(FCompositeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573516"></a>

## FCompositeCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 928 · prototype

```
FCompositeCS::SHADER_USE_PARAMETER_STRUCT(FCompositeCS,FCompositeShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573517"></a>

## FCompositeCS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 931 · function

```
FParameters, FCompositeCS::SHADER_PARAMETER_STRUCT_INCLUDE(FCompositeShaderCommonParameters,Common)
```

Границы Ctags · строки 931–939

```
938 Возвращает RHISupports4ComponentUAVReadWrite(ShaderPlatform) && RHISupportsSwapchainUAVs(ShaderPlatform)
```

<a id="sym-1573518"></a>

## FCompositeCS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 941 · function

```
bool FCompositeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 941–944

```
943 Возвращает FCompositeShader::ShouldCompilePermutation(Parameters) && IsShaderSupported(Parameters.Platform)
```

<a id="sym-1573519"></a>

## FCompositeCS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 946 · function

```
void FCompositeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 946–951

```
948 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
949 Вызывает OutEnvironment.SetDefine(TEXT("USE_COMPUTE_FOR_COMPOSITION"), 1)
950 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), NUM_THREADS_PER_GROUP)
```

<a id="sym-1573520"></a>

## FSlateRHIRenderer::DrawWindowViewport_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 956 · function

```
void FSlateRHIRenderer::DrawWindowViewport_RenderThread(ISlateViewport * SlateViewport,FRDGBuilder & GraphBuilder,const FSlateDrawWindowPassInputs & Inputs,FRHITexture ** ViewportTextureRHI,FRHITexture ** OutputTextureRHI,FSlateViewportInfo & ViewportInfo,FSlateBatchData & BatchData,FSlateBatchData & BatchDataHDR,TOptional<int32> NativeLayer,TInterval<int32> LayerRange)
```

AST · строки 956–1210

```
963 Записывает в *ViewportTextureRHI значение SlateViewport && SlateViewport->UseSeparateRenderTarget() ? static_cast<FSlateRenderTargetRHI*>(SlateViewport->GetViewportRenderTargetTexture())->GetTypedResource() : nullptr
966 Объявляет — FRHITexture* SwapChainTextureRHI = ViewportInfo.GetBackBufferResource(NativeLayer);
969 Объявляет — const bool bCompositeStereoToSwapChain = *ViewportTextureRHI && GEngine && GEngine->StereoRenderingDevice.IsValid() && SlateViewport && SlateViewport->IsStereoscopic3D();
972 Записывает в *OutputTextureRHI значение bCompositeStereoToSwapChain ? *ViewportTextureRHI : SwapChainTextureRHI
974 Объявляет — const TCHAR* OutputTextureName;
975 Если (NativeLayer.IsSet())
977   Записывает в OutputTextureName значение GraphBuilder.AllocObject<FString>(FString::Printf(TEXT("SlateOutputTexture-%d"), NativeLayer.GetValue()))->GetCharArray().GetData()
979 Иначе
981   Записывает в OutputTextureName значение TEXT("SlateOutputTexture")
984 Объявляет — FRDGTexture* OutputTexture = RegisterExternalTexture(GraphBuilder, *OutputTextureRHI, OutputTextureName);
987 Объявляет — FRDGTexture* ElementsTexture = OutputTexture;
988 Объявляет — const FIntPoint OutputExtent = OutputTexture->Desc.Extent;
990 Объявляет — const bool bCompositeUIWithSceneHDR = ViewportInfo.IsDisplayFormatHDR() && CompositeUIWithSceneHDR();
992 Объявляет — bool bClearElementsTexture = Inputs.bClear || GSlateWireframe;
994 Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
995   Обновляет bClearElementsTexture операцией |= с CVarShowSlateBatching.GetValueOnRenderThread() != 0 || CVarShowSlateOverdraw.GetValueOnRenderThread() != 0
998 Если (bCompositeUIWithSceneHDR)
1000   Объявляет — const ETextureCreateFlags WriteMaskFlags = RHISupportsRenderTargetWriteMask(GMaxRHIShaderPlatform) ? ETextureCreateFlags::NoFastClearFinalize | ETextureCreateFlags::DisableDCC : ETextureCreateFlags::None;
1002   Записывает в ElementsTexture значение GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( OutputExtent, GetSlateRecommendedColorFormat(), FClearValueBinding::Transparent, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | WriteMaskFlags), TEXT("CompositeUIWithSceneHDRTexture"))
1011   Записывает в bClearElementsTexture значение true
1014 Объявляет — const bool bRequiresVirtualTextureFeedback = BatchData.IsVirtualTextureFeedbackRequired() || BatchDataHDR.IsVirtualTextureFeedbackRequired();
1015 Если (bRequiresVirtualTextureFeedback)
1017   Вызывает VirtualTexture::BeginFeedback(GraphBuilder)
1020 Объявляет — const FSlateElementsBuffers SlateElementsBuffers = BuildSlateElementsBuffers(GraphBuilder, BatchData);
1021 Объявляет — const FSlateElementsBuffers SlateElementsBuffersHDR = BuildSlateElementsBuffers(GraphBuilder, BatchDataHDR);
1023 Объявляет — FRDGTexture* SlateStencilTexture = nullptr;
1025 Если (BatchData.IsStencilClippingRequired() || BatchDataHDR.IsStencilClippingRequired())
1027   Записывает в SlateStencilTexture значение GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(OutputExtent, PF_DepthStencil, FClearValueBinding::DepthZero, GetSlateTransientDepthStencilFlags()), TEXT("SlateDepthStencil"))
1030 Объявляет — FSlateDrawElementsPassInputs DrawElementsInputs = { .SceneViewportTexture = OutputTexture , .ElementsMatrix = FMatrix44f(ViewportInfo.ProjectionMatrix) , .SceneViewRect = Inputs.SceneViewRect , .CursorPosition = Inputs.CursorPosition , .Time = Inputs.Time , .HDRDisplayColorGamut = ViewportInfo.HDRMetaData.DisplayColorGamut , .HDRPaperWhiteInNits = ViewportInfo.HDRMetaData.HDRPaperWhiteInNits , .UsedSlatePostBuffers = Inputs.UsedSlatePostBuffers , .ViewportScaleUI = Inputs.ViewportScaleUI , .bWireframe = GSlateWireframe , .bElementsTextureIsHDRDisplay = ViewportInfo.HDRMetaData.bHDRSupported };
1045 Если (ScreenshotState.ViewportToCapture == &ViewportInfo)
1048   Записывает в LayerRange значение TInterval<int32>(std::numeric_limits<int32>::min(), std::numeric_limits<int32>::max())
1051 Если (bCompositeUIWithSceneHDR)
1054   Записывает в DrawElementsInputs.bAllowColorDeficiencyCorrection значение false
1056   Если (!BatchDataHDR.GetRenderBatches().IsEmpty())
1058     Записывает в DrawElementsInputs.ElementsTexture значение OutputTexture
1059     Записывает в DrawElementsInputs.ElementsLoadAction значение ERenderTargetLoadAction::EClear
1060     Записывает в DrawElementsInputs.ElementsBuffers значение SlateElementsBuffersHDR
1061     Записывает в DrawElementsInputs.StencilTexture значение BatchDataHDR.IsStencilClippingRequired() ? SlateStencilTexture : nullptr
1063     Вызывает AddSlateDrawElementsPass(GraphBuilder, *RenderingPolicy, DrawElementsInputs, BatchDataHDR.GetRenderBatches(), BatchDataHDR.GetFirstRenderBatchIndex(), LayerRange)
1068   Записывает в DrawElementsInputs.bElementsTextureIsHDRDisplay значение false
1071 Записывает в DrawElementsInputs.ElementsTexture значение ElementsTexture
1072 Записывает в DrawElementsInputs.ElementsLoadAction значение bClearElementsTexture ? ERenderTargetLoadAction::EClear : ERenderTargetLoadAction::ELoad
1073 Записывает в DrawElementsInputs.ElementsBuffers значение SlateElementsBuffers
1074 Записывает в DrawElementsInputs.StencilTexture значение BatchData.IsStencilClippingRequired() ? SlateStencilTexture : nullptr
1076 Вызывает AddSlateDrawElementsPass(GraphBuilder, *RenderingPolicy, DrawElementsInputs, BatchData.GetRenderBatches(), BatchData.GetFirstRenderBatchIndex(), LayerRange)
1080 Если (bCompositeUIWithSceneHDR)
1082   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "CompositeUI")
1084   Объявляет — FRDGTexture* ElementsWriteMaskTexture = nullptr;
1086   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1088   Если (RHISupportsRenderTargetWriteMask(GMaxRHIShaderPlatform))
1090     Вызывает FRenderTargetWriteMask::Decode(GraphBuilder, ShaderMap, MakeArrayView({ ElementsTexture }), ElementsWriteMaskTexture, ETextureCreateFlags::None, TEXT("ElementsWriteMaskTexture"))
1093   Объявляет — static const auto CVarOutputDevice = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HDR.Display.OutputDevice"));
1095   Объявляет — FCompositeShader::FPermutationDomain PermutationVector;
1096   Вызывает PermutationVector.Set<FCompositeShader::FSCRGBEncoding>(ViewportInfo.HDRMetaData.DisplayOutputFormat == EDisplayOutputFormat::HDR_ACES_1000nit_ScRGB || ViewportInfo.HDRMetaData.DisplayOutputFormat == EDisplayOutputFormat::HDR_ACES_2000nit_ScRGB)
1097   Вызывает PermutationVector.Set<FCompositeShader::FApplyColorDeficiency>(GSlateColorDeficiencyType != EColorVisionDeficiency::NormalVision && GSlateColorDeficiencySeverity > 0)
1099   Объявляет — FCompositeShaderCommonParameters CommonParameters;
1100   Записывает в CommonParameters.UIWriteMaskTexture значение ElementsWriteMaskTexture
1101   Записывает в CommonParameters.UITexture значение ElementsTexture
1102   Записывает в CommonParameters.UISampler значение TStaticSamplerState<SF_Point>::GetRHI()
1103   Записывает в CommonParameters.UILevel значение CVarUILevel.GetValueOnRenderThread()
1104   Записывает в CommonParameters.UILuminance значение CVarHDRUILuminanceMode.GetValueOnRenderThread() ? CVarHDRUILuminance.GetValueOnRenderThread() : ViewportInfo.HDRMetaData.HDRPaperWhiteInNits
1107   Записывает в CommonParameters.UICompositeEOTF значение CVarHDRUICompositeEOTF.GetValueOnRenderThread()
1108   Записывает в CommonParameters.UICompositeEOTFGamma значение CVarHDRUICompositeEOTFGamma.GetValueOnRenderThread()
1109   Записывает в CommonParameters.UICompositeBlend значение CVarHDRUICompositeBlend.GetValueOnRenderThread()
1110   Объявляет — const float UICompositeBlendGamma = CVarHDRUICompositeBlendGamma.GetValueOnRenderThread();
1111   Записывает в CommonParameters.UICompositeBlendGamma значение UICompositeBlendGamma
1112   Записывает в CommonParameters.UICompositeBlendInvGamma значение 1.f / UICompositeBlendGamma
1113   Записывает в CommonParameters.ColorVisionDeficiencySeverity значение (float)GSlateColorDeficiencySeverity
1114   Записывает в CommonParameters.ColorVisionDeficiencyType значение (float)GSlateColorDeficiencyType
1115   Записывает в CommonParameters.bSimulateCorrectionWithDeficiency значение GSlateShowColorDeficiencyCorrectionWithDeficiency ? 1.0f : 0.0f
1116   Записывает в CommonParameters.bCorrectDeficiency значение GSlateColorDeficiencyCorrection ? 1.0f : 0.0f
1118   Если (FCompositeCS::IsShaderSupported(GMaxRHIShaderPlatform))
1120     Объявляет — FCompositeCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositeCS::FParameters>();
1121     Записывает в PassParameters->Common значение CommonParameters
1122     Записывает в PassParameters->RWSceneTexture значение GraphBuilder.CreateUAV(OutputTexture)
1123     Записывает в PassParameters->SceneTextureDimensions значение FVector4f((float)OutputExtent.X, (float)OutputExtent.Y, 1.0f/(float)OutputExtent.X, 1.0f/(float)OutputExtent.Y)
1125     Объявляет — TShaderMapRef<FCompositeCS> ComputeShader(ShaderMap, PermutationVector);
1127     Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CompositeUI"), ComputeShader, PassParameters, FIntVector( FMath::DivideAndRoundUp<int32>(OutputExtent.X, FCompositeCS::NUM_THREADS_PER_GROUP), FMath::DivideAndRoundUp<int32>(OutputExtent.Y, FCompositeCS::NUM_THREADS_PER_GROUP), 1))
1137   Иначе
1139     Объявляет — FRDGTexture* ViewportCopyTexture = GraphBuilder.CreateTexture( FRDGTextureDesc::Create2D( OutputExtent, OutputTexture->Desc.Format, FClearValueBinding::Transparent, GetSlateTransientRenderTargetFlags()), TEXT("SlateViewportCopyTexture"));
1147     Вызывает AddCopyTexturePass(GraphBuilder, OutputTexture, ViewportCopyTexture)
1149     Объявляет — const FScreenPassTextureViewport Viewport(OutputTexture);
1151     Объявляет — FCompositePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCompositePS::FParameters>();
1152     Записывает в PassParameters->Common значение CommonParameters
1153     Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::ENoAction)
1154     Записывает в PassParameters->SceneTexture значение ViewportCopyTexture
1155     Записывает в PassParameters->SceneSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1157     Объявляет — TShaderMapRef<FCompositePS> PixelShader(ShaderMap, PermutationVector);
1159     Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("CompositeUI"), FScreenPassViewInfo(), Viewport, Viewport, PixelShader, PassParameters)
1163 Если (bCompositeStereoToSwapChain)
1165   Объявляет — FRDGTexture* SwapChainTexture = RegisterExternalTexture(GraphBuilder, SwapChainTextureRHI, TEXT("StereoSpectatorSwapChainTexture"));
1166   Вызывает GraphBuilder.SetTextureAccessFinal(SwapChainTexture, ERHIAccess::Present)
1167   Вызывает GEngine->StereoRenderingDevice->RenderTexture_RenderThread(GraphBuilder, SwapChainTexture, OutputTexture, Inputs.WindowElementList->GetWindowSize())
1170 Иначе
1172   Вызывает GraphBuilder.SetTextureAccessFinal(OutputTexture, ERHIAccess::Present)
1175 Если (bRequiresVirtualTextureFeedback)
1177   Вызывает VirtualTexture::EndFeedback(GraphBuilder)
1180 Если (ScreenshotState.ViewportToCapture == &ViewportInfo)
1183   Объявляет — FIntRect ViewRectClamped;
1184   Записывает в ViewRectClamped.Min значение ScreenshotState.ViewRect.Min
1185   Записывает в ViewRectClamped.Max значение ScreenshotState.ViewRect.Max.ComponentMin(OutputExtent)
1186   Записывает в ViewRectClamped.Max значение ScreenshotState.ViewRect.Min.ComponentMax(ViewRectClamped.Max)
1188   Если (ViewRectClamped != ScreenshotState.ViewRect)
1190     Вызывает UE_LOGF(LogSlate, Warning, "Slate: Screenshot rect max coordinate had to be clamped from [%d, %d] to [%d, %d]", ScreenshotState.ViewRect.Max.X, ScreenshotState.ViewRect.Max.Y, ViewRectClamped.Max.X, ViewRectClamped.Max.Y)
1193   Если (!ViewRectClamped.IsEmpty())
1195     Вызывает AddReadbackTexturePass(GraphBuilder, RDG_EVENT_NAME("ScreenshotReadback"), OutputTexture, [this, OutputTexture, ViewRectClamped, ColorDataHDR = ScreenshotState.ColorDataHDR, ColorData = ScreenshotState.ColorData] (FRHICommandListImmediate& RHICmdList) { if (ColorDataHDR) { RHICmdList.ReadSurfaceData(OutputTexture->GetRHI(), ViewRectClamped, *ColorDataHDR, FReadSurfaceDataFlags(RCM_MinMax)); } else { check(ColorData); RHICmdList.ReadSurfaceData(OutputTexture->GetRHI(), ViewRectClamped, *ColorData, FReadSurfaceDataFlags()); } })
```

<a id="sym-1573521"></a>

## FSlateRHIRenderer::DrawWindowViewport_RenderThread::__anon6e97ef680702

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1197 · function

```
FSlateRHIRenderer::DrawWindowViewport_RenderThread::__anon6e97ef680702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1197–1207

```
1196 Захват лямбды — [this, OutputTexture, ViewRectClamped, ColorDataHDR = ScreenshotState.ColorDataHDR, ColorData = ScreenshotState.ColorData]
1198 Если (ColorDataHDR)
1200   Вызывает RHICmdList.ReadSurfaceData(OutputTexture->GetRHI(), ViewRectClamped, *ColorDataHDR, FReadSurfaceDataFlags(RCM_MinMax))
1202 Иначе
1204   Вызывает check(ColorData)
1205   Вызывает RHICmdList.ReadSurfaceData(OutputTexture->GetRHI(), ViewRectClamped, *ColorData, FReadSurfaceDataFlags())
```

<a id="sym-1573522"></a>

## FSlateRHIRenderer::DrawWindow_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1212 · function

```
FSlateDrawWindowPassOutputs FSlateRHIRenderer::DrawWindow_RenderThread(FRDGBuilder & GraphBuilder,const FSlateDrawWindowPassInputs & Inputs)
```

AST · строки 1212–1284

```
1214 Вызывает LLM_SCOPE(ELLMTag::SceneRender)
1216 Объявляет — FSlateViewportInfo& ViewportInfo = *Inputs.ViewportInfo;
1218 Вызывает FMaterialRenderProxy::UpdateDeferredCachedUniformExpressions(GraphBuilder.RHICmdList)
1219 Вызывает GetRendererModule().InitializeSystemTextures(GraphBuilder.RHICmdList)
1221 Объявляет — TOptional<FSlateDrawWindowPassOutputs> Outputs;
1223 Объявляет — uint32 GPUIndex = ViewportInfo.IsViewportRHI() ? RHIGetViewportNextPresentGPUIndex(ViewportInfo.GetViewportRHI()) : 0;
1227 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::FromIndex(GPUIndex))
1228 Ветка препроцессора — #if WANTS_DRAW_MESH_EVENTS
1229   Вызывает RDG_EVENT_SCOPE_CONDITIONAL_STAT(GraphBuilder, Inputs.WindowTitle.IsEmpty(), SlateUI, "SlateUI Title = <none>")
1230   Вызывает RDG_EVENT_SCOPE_CONDITIONAL_STAT(GraphBuilder, !Inputs.WindowTitle.IsEmpty(), SlateUI, "SlateUI Title = %s", *Inputs.WindowTitle)
1231   Ветка препроцессора — #else
1232     Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, SlateUI, "SlateUI")
1234 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, Slate)
1235 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Slate::DrawWindow_RenderThread)
1237 Перебор — for (TInterval<int32> const& LayerRange : ViewportInfo.Layers.Ranges)
1239   Если (ViewportInfo.IsViewportRHI())
1242     Вызывает ViewportInfo.GetViewportRHI()->SetDefaultNativeLayer(LayerRange.Min)
1245   Объявляет — FRHITexture* ViewportTextureRHI = nullptr;
1246   Объявляет — FRHITexture* OutputTextureRHI = nullptr;
1248   Вызывает DrawWindowViewport_RenderThread( Inputs.Window->GetViewport().Get() , GraphBuilder , Inputs , &ViewportTextureRHI , &OutputTextureRHI , ViewportInfo , Inputs.WindowElementList->GetBatchData() , Inputs.WindowElementList->GetBatchDataHDR() , LayerRange.Min , LayerRange )
1261   Если (!Outputs.IsSet())
1263     Записывает в Outputs значение FSlateDrawWindowPassOutputs { .ViewportInfo = ViewportInfo, .ViewportTextureRHI = ViewportTextureRHI, .OutputTextureRHI = OutputTextureRHI }
1270   Иначе
1270     Если (ScreenshotState.ViewportToCapture == &ViewportInfo)
1273       Выходит из ближайшего цикла или switch — break;
1277 Если (ViewportInfo.IsViewportRHI())
1280   Вызывает ViewportInfo.GetViewportRHI()->SetDefaultNativeLayer(std::numeric_limits<int32>::min())
1283 Возвращает Outputs.GetValue()
```

<a id="sym-1573523"></a>

## FSlateRHIRenderer::PresentWindow_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1286 · function

```
void FSlateRHIRenderer::PresentWindow_RenderThread(FRHICommandListImmediate & RHICmdList,const FSlateDrawWindowPassInputs & DrawPassInputs,const FSlateDrawWindowPassOutputs & DrawPassOutputs)
```

AST · строки 1286–1402

```
1288 Вызывает OnBackBufferReadyToPresentDelegate.Broadcast(*DrawPassInputs.Window, DrawPassOutputs.ViewportInfo)
1290 Объявляет — uint32 StartTime = FPlatformTime::Cycles();
1292 Если (GRHIGlobals.NeedsExtraTransitions)
1294   Объявляет — TArray<FRHITransitionInfo, TInlineAllocator<2>> Transitions = { FRHITransitionInfo(DrawPassOutputs.OutputTextureRHI, ERHIAccess::Unknown, ERHIAccess::Present) };
1299   Если (DrawPassOutputs.ViewportInfo.IsViewportRHI())
1301     Если (FRHITexture* OptionalSDRBuffer = DrawPassOutputs.ViewportInfo.GetViewportRHI()->GetOptionalSDRBackBuffer(DrawPassOutputs.OutputTextureRHI))
1303       Вызывает RHICmdList.Transition(FRHITransitionInfo(OptionalSDRBuffer, ERHIAccess::Unknown, ERHIAccess::Present))
1307   Вызывает RHICmdList.Transition(Transitions)
1310 Если (DrawPassOutputs.ViewportInfo.IsViewportRHI())
1312   Вызывает RHICmdList.EnqueueLambda([CurrentFrameCounter = GFrameCounterRenderThread, ViewportRHI = DrawPassOutputs.ViewportInfo.GetViewportRHI()](FRHICommandListImmediate& InRHICmdList) { ViewportRHI->SetPresentLatencyCallbacks( [CurrentFrameCounter]() { UEngine::SetPresentLatencyMarkerStart(CurrentFrameCounter); }, [CurrentFrameCounter]() { UEngine::SetPresentLatencyMarkerEnd(CurrentFrameCounter); } ); })
1320   Вызывает RHICmdList.EndDrawingViewport(DrawPassOutputs.ViewportInfo.GetViewportRHI(), FRHIPresentArgs(/*.FrameCounter*/ GFrameCounterRenderThread, /*.bPresent*/ DrawPassInputs.bPresent, /*.bLockToVsync*/ DrawPassInputs.bLockToVsync))
1323 Объявляет — uint32 EndTime = FPlatformTime::Cycles();
1325 Записывает в GSwapBufferTime значение EndTime - StartTime
1326 Вызывает SET_CYCLE_COUNTER(STAT_PresentTime, GSwapBufferTime)
1328 Объявляет — static uint32 LastTimestamp = FPlatformTime::Cycles();
1329 Объявляет — uint32 ThreadTime = EndTime - LastTimestamp;
1330 Записывает в LastTimestamp значение EndTime
1332 Объявляет — uint32 RenderThreadIdle = 0;
1334 Объявляет — UE::Stats::FThreadIdleStats& RenderThread = UE::Stats::FThreadIdleStats::Get();
1335 Записывает в GRenderThreadIdle[ERenderThreadIdleTypes::WaitingForAllOtherSleep] значение RenderThread.Waits
1336 Обновляет GRenderThreadIdle[ERenderThreadIdleTypes::WaitingForGPUPresent] операцией += с GSwapBufferTime
1338 Вызывает SET_CYCLE_COUNTER(STAT_RenderingIdleTime_RenderThreadSleepTime, GRenderThreadIdle[ERenderThreadIdleTypes::WaitingForAllOtherSleep])
1339 Вызывает SET_CYCLE_COUNTER(STAT_RenderingIdleTime_WaitingForGPUQuery , GRenderThreadIdle[ERenderThreadIdleTypes::WaitingForGPUQuery ])
1340 Вызывает SET_CYCLE_COUNTER(STAT_RenderingIdleTime_WaitingForGPUPresent , GRenderThreadIdle[ERenderThreadIdleTypes::WaitingForGPUPresent ])
1342 Объявляет — const uint32 RenderThreadNonCriticalWaits = RenderThread.Waits - RenderThread.WaitsCriticalPath;
1343 Объявляет — const uint32 RenderThreadWaitingForGPUQuery = GRenderThreadIdle[ERenderThreadIdleTypes::WaitingForGPUQuery];
1346 Вызывает CSV_CUSTOM_STAT(RenderThreadIdle, Total , FPlatformTime::ToMilliseconds(RenderThread.Waits ), ECsvCustomStatOp::Set)
1347 Вызывает CSV_CUSTOM_STAT(RenderThreadIdle, CriticalPath , FPlatformTime::ToMilliseconds(RenderThread.WaitsCriticalPath), ECsvCustomStatOp::Set)
1348 Вызывает CSV_CUSTOM_STAT(RenderThreadIdle, SwapBuffer , FPlatformTime::ToMilliseconds(GSwapBufferTime ), ECsvCustomStatOp::Set)
1349 Вызывает CSV_CUSTOM_STAT(RenderThreadIdle, NonCriticalPath, FPlatformTime::ToMilliseconds(RenderThreadNonCriticalWaits ), ECsvCustomStatOp::Set)
1350 Вызывает CSV_CUSTOM_STAT(RenderThreadIdle, GPUQuery , FPlatformTime::ToMilliseconds(RenderThreadWaitingForGPUQuery), ECsvCustomStatOp::Set)
1352 Цикл — for (int32 Index = 0; Index < ERenderThreadIdleTypes::Num; Index++)
1354   Обновляет RenderThreadIdle операцией += с GRenderThreadIdle[Index]
1355   Записывает в GRenderThreadIdle[Index] значение 0
1358 Вызывает SET_CYCLE_COUNTER(STAT_RenderingIdleTime, RenderThreadIdle)
1359 Записывает в GRenderThreadTime значение (ThreadTime > RenderThreadIdle) ? (ThreadTime - RenderThreadIdle) : ThreadTime
1360 Записывает в GRenderThreadWaitTime значение RenderThreadIdle
1363 Объявляет — uint32 RenderThreadNonCriticalPathIdle = RenderThreadIdle - RenderThread.WaitsCriticalPath;
1364 Записывает в GRenderThreadTimeCriticalPath значение (ThreadTime > RenderThreadNonCriticalPathIdle) ? (ThreadTime - RenderThreadNonCriticalPathIdle) : ThreadTime
1365 Вызывает SET_CYCLE_COUNTER(STAT_RenderThreadCriticalPath, GRenderThreadTimeCriticalPath)
1367 Если (CVarRenderThreadTimeIncludesDependentWaits.GetValueOnRenderThread())
1370   Записывает в GRenderThreadTime значение GRenderThreadTimeCriticalPath
1374 Вызывает RenderThread.Reset()
1376 Объявляет — static TOptional<uint32> RHITCycles;
1377 Если (IsRunningRHIInSeparateThread())
1379   Вызывает RHICmdList.EnqueueLambda([](FRHICommandListImmediate&) { // Update RHI thread time UE::Stats::FThreadIdleStats& RHIThreadStats = UE::Stats::FThreadIdleStats::Get(); if (!RHITCycles.IsSet()) { RHITCycles = FPlatformTime::Cycles(); } uint32 Next = FPlatformTime::Cycles(); int32 Result = int32(Next - RHITCycles.GetValue() - RHIThreadStats.Waits); RHITCycles = Next; FPlatformAtomics::AtomicStore((int32*)&GRHIThreadTime, FMath::Max(Result, 0)); RHIThreadStats.Reset(); })
1398 Иначе
1400   Вызывает RHITCycles.Reset()
```

<a id="sym-1573524"></a>

## FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680802

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1313 · function

```
FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680802(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 1313–1318

```
1312 Захват лямбды — [CurrentFrameCounter = GFrameCounterRenderThread, ViewportRHI = DrawPassOutputs.ViewportInfo.GetViewportRHI()]
1314 Вызывает ViewportRHI->SetPresentLatencyCallbacks( [CurrentFrameCounter]() { UEngine::SetPresentLatencyMarkerStart(CurrentFrameCounter); }, [CurrentFrameCounter]() { UEngine::SetPresentLatencyMarkerEnd(CurrentFrameCounter); } )
```

<a id="sym-1573525"></a>

## FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680802::__anon6e97ef680902

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1315 · function

```
FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680802::__anon6e97ef680902()
```

Лямбда AST · строки 1315–1315

```
1315 Захват лямбды — [CurrentFrameCounter]
1315 Вызывает UEngine::SetPresentLatencyMarkerStart(CurrentFrameCounter)
```

<a id="sym-1573526"></a>

## FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680802::__anon6e97ef680a02

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1316 · function

```
FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680802::__anon6e97ef680a02()
```

Лямбда AST · строки 1316–1316

```
1316 Захват лямбды — [CurrentFrameCounter]
1316 Вызывает UEngine::SetPresentLatencyMarkerEnd(CurrentFrameCounter)
```

<a id="sym-1573527"></a>

## FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680b02

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1380 · function

```
FSlateRHIRenderer::PresentWindow_RenderThread::__anon6e97ef680b02(FRHICommandListImmediate&)
```

Лямбда AST · строки 1380–1396

```
1379 Захват лямбды — []
1382 Объявляет — UE::Stats::FThreadIdleStats& RHIThreadStats = UE::Stats::FThreadIdleStats::Get();
1384 Если (!RHITCycles.IsSet())
1386   Записывает в RHITCycles значение FPlatformTime::Cycles()
1389 Объявляет — uint32 Next = FPlatformTime::Cycles();
1391 Объявляет — int32 Result = int32(Next - RHITCycles.GetValue() - RHIThreadStats.Waits);
1392 Записывает в RHITCycles значение Next
1394 Вызывает FPlatformAtomics::AtomicStore((int32*)&GRHIThreadTime, FMath::Max(Result, 0))
1395 Вызывает RHIThreadStats.Reset()
```

<a id="sym-1573528"></a>

## FSlateRHIRenderer::DrawWindows

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1404 · function

```
void FSlateRHIRenderer::DrawWindows(FSlateDrawBuffer & WindowDrawBuffer)
```

Передаёт управление DrawWindows_Private с аргументами WindowDrawBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1404–1407

```
1406 Вызывает DrawWindows_Private(WindowDrawBuffer)
```

<a id="sym-1573529"></a>

## FSlateRHIRenderer::PrepareToTakeScreenshot

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1409 · function

```
void FSlateRHIRenderer::PrepareToTakeScreenshot(const FIntRect & Rect,TArray<FColor> * OutColorData,SWindow * InScreenshotWindow)
```

AST · строки 1409–1417

```
1411 Вызывает check(OutColorData)
1413 Записывает в ScreenshotState.ViewRect значение Rect
1414 Записывает в ScreenshotState.ViewportToCapture значение WindowToViewportInfo.FindRef(InScreenshotWindow)
1415 Записывает в ScreenshotState.ColorData значение OutColorData
1416 Записывает в ScreenshotState.ColorDataHDR значение nullptr
```

<a id="sym-1573530"></a>

## FSlateRHIRenderer::PrepareToTakeHDRScreenshot

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1419 · function

```
void FSlateRHIRenderer::PrepareToTakeHDRScreenshot(const FIntRect & Rect,TArray<FLinearColor> * OutColorData,SWindow * InScreenshotWindow)
```

AST · строки 1419–1427

```
1421 Вызывает check(OutColorData)
1423 Записывает в ScreenshotState.ViewRect значение Rect
1424 Записывает в ScreenshotState.ViewportToCapture значение WindowToViewportInfo.FindRef(InScreenshotWindow)
1425 Записывает в ScreenshotState.ColorData значение nullptr
1426 Записывает в ScreenshotState.ColorDataHDR значение OutColorData
```

<a id="sym-1573531"></a>

## FSlateDrawWindowsCommand::IsEmpty

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1431 · function

```
bool FSlateDrawWindowsCommand::IsEmpty()
```

AST · строки 1431–1431

```
1431 Возвращает Windows.IsEmpty() && DeferredUpdates.IsEmpty()
```

<a id="sym-1573532"></a>

## FSlateRHIRenderer::CreateNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1438 · function

```
void FSlateRHIRenderer::CreateNativeLayer(int32 NewNativeLayer,SWindow & InWindow,void * NativeViewHandle)
```

AST · строки 1438–1445

```
1440 Объявляет — FSlateViewportInfo* ViewportInfo = WindowToViewportInfo.FindRef(&InWindow);
1441 Если (ViewportInfo != nullptr)
1443   Вызывает ViewportInfo->CreateNativeLayer(NewNativeLayer, NativeViewHandle)
```

<a id="sym-1573533"></a>

## FSlateRHIRenderer::DeleteNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1447 · function

```
void FSlateRHIRenderer::DeleteNativeLayer(int32 OldNativeLayer,SWindow & InWindow)
```

AST · строки 1447–1454

```
1449 Объявляет — FSlateViewportInfo* ViewportInfo = WindowToViewportInfo.FindRef(&InWindow);
1450 Если (ViewportInfo != nullptr)
1452   Вызывает ViewportInfo->DeleteNativeLayer(OldNativeLayer)
```

<a id="sym-1573534"></a>

## FSlateRHIRenderer::DrawWindows_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1457 · function

```
void FSlateRHIRenderer::DrawWindows_RenderThread(FRHICommandListImmediate & RHICmdList,TConstArrayView<FSlateDrawWindowPassInputs> Windows,TConstArrayView<FRenderThreadUpdateContext> DeferredUpdates)
```

AST · строки 1457–1510

```
1459 Операция — struct FWindowPresentCommand { FWindowPresentCommand(const FSlateDrawWindowPassInputs& InInputs, const FSlateDrawWindowPassOutputs& InOutputs) : Inputs(InInputs) , Outputs(InOutputs) {} const FSlateDrawWindowPassInputs& Inputs; FSlateDrawWindowPassOutputs Outputs; }
1470 Объявляет — TArray<FWindowPresentCommand, FConcurrentLinearArrayAllocator> WindowPresentCommands;
1471 Вызывает WindowPresentCommands.Reserve(Windows.Num())
1473 Объявляет — int32 WindowIndex = 0;
1475 Тело цикла — do
1478   Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("Slate"), ERDGBuilderFlags::ParallelSetup | ERDGBuilderFlags::ParallelExecute);
1480   Перебор — for (const FRenderThreadUpdateContext& DeferredUpdateContext : DeferredUpdates)
1482     Вызывает DeferredUpdateContext.Renderer->DrawWindowToTarget_RenderThread(GraphBuilder, DeferredUpdateContext)
1486   Цикл — for (int32 NumWindows = 0; NumWindows < 8 && WindowIndex < Windows.Num(); ++NumWindows, ++WindowIndex)
1488     Объявляет — const FSlateDrawWindowPassInputs& DrawWindowPassInputs = Windows[WindowIndex];
1489     Вызывает WindowPresentCommands.Emplace(DrawWindowPassInputs, DrawWindow_RenderThread(GraphBuilder, DrawWindowPassInputs))
1492   Вызывает GraphBuilder.AddDispatchHint()
1493   Вызывает GraphBuilder.Execute()
1496   Перебор — for (const FRenderThreadUpdateContext& DeferredUpdateContext : DeferredUpdates)
1498     Вызывает DeferredUpdateContext.Renderer->ReleaseDrawBuffer(*DeferredUpdateContext.WindowDrawBuffer)
1501   Перебор — for (const FWindowPresentCommand& Command : WindowPresentCommands)
1503     Вызывает PresentWindow_RenderThread(RHICmdList, Command.Inputs, Command.Outputs)
1505   Вызывает WindowPresentCommands.Reset()
1507   Записывает в DeferredUpdates значение {}
1475 Условие продолжения — (WindowIndex < Windows.Num())
```

<a id="sym-1573535"></a>

## FSlateRHIRenderer::DrawWindows_RenderThread::FWindowPresentCommand::FWindowPresentCommand

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1461 · function

```
FSlateRHIRenderer::DrawWindows_RenderThread::FWindowPresentCommand::FWindowPresentCommand(const FSlateDrawWindowPassInputs & InInputs,const FSlateDrawWindowPassOutputs & InOutputs)
```

AST · строки 1461–1464

```
1462 Инициализирует — : Inputs(InInputs) , Outputs(InOutputs)
1464 Пустое тело функции.
```

<a id="sym-1573536"></a>

## FSlateRHIRenderer::DrawWindows_Private

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1512 · function

```
void FSlateRHIRenderer::DrawWindows_Private(FSlateDrawBuffer & WindowDrawBuffer)
```

AST с фрагментами · строки 1512–1771

```
1514 Вызывает checkSlow(IsThreadSafeForSlateRendering())
1515 Вызывает CSV_SCOPED_TIMING_STAT(Slate, DrawWindows_Private)
1517 Если (bUpdateHDRDisplayInformation && IsHDRAllowed() && IsInGameThread())
1519   Вызывает FlushRenderingCommands()
1520   Вызывает RHIHandleDisplayChange()
1521   Записывает в bUpdateHDRDisplayInformation значение false
1524 Если (DoesThreadOwnSlateRendering())
1526   Вызывает ResourceManager->UpdateTextureAtlases()
1529 Объявляет — USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::GetMutable();
1531 Объявляет — const float AppDeltaTime = FApp::GetDeltaTime();
1532 Объявляет — const FGameTime AppDilatedTime = FGameTime::CreateDilated(FPlatformTime::Seconds() - GStartTime, AppDeltaTime, FApp::GetCurrentTime() - GStartTime, AppDeltaTime);
1533 Объявляет — const FVector2f AppCursorPosition = FSlateApplication::Get().GetCursorPos();
1534 Объявляет — const bool bAppCanRender = GIsClient && !IsRunningCommandlet() && !GUsingNullRHI;
1535 Объявляет — const bool bAppCanRenderPostProcess = RendererSettings && IsInGameThread() && UAssetManager::IsInitialized() && bAppCanRender && CVarCopyBackbufferToSlatePostRenderTargets.GetValueOnGameThread() > 0;
1536 Объявляет — EPixelFormat AppViewportSceneFormat = PF_Unknown;
1537 Объявляет — FIntPoint AppViewportExtentMax = FIntPoint::ZeroValue;
1538 Объявляет — ESlatePostRT PostProcessAnyUsedBits = ESlatePostRT::None;
1540 Объявляет — const TSharedRef<FSlateFontCache> FontCache = SlateFontServices->GetFontCache();
1542 Операция — struct FWindowToRender { SWindow* Window; FSlateWindowElementList* WindowElementList; FSlateViewportInfo* ViewportInfo; FIntPoint ViewportOffset; FIntPoint ViewportExtent; FIntRect ViewportRect; float ViewportScaleUI; ESlatePostRT PostProcessUsedBits; ESlatePostRT PostProcessCustumDrawBits; FIntPoint CursorPosition; bool bLockToVsync; bool bPresent; }
1558 Объявляет — TArray<FWindowToRender, FConcurrentLinearArrayAllocator> WindowsToRender;
1560 Если (bAppCanRender)
1562   Вызывает WindowsToRender.Reserve(WindowDrawBuffer.GetWindowElementLists().Num())
1564   Перебор — for (const TSharedRef<FSlateWindowElementList>& WindowElementListRef : WindowDrawBuffer.GetWindowElementLists())
1566     Объявляет — FSlateWindowElementList* WindowElementList = &(*WindowElementListRef);
1568     Объявляет — SWindow* Window = WindowElementList->GetRenderWindow();
1570     Если (!Window)
1572       Вызывает ensureMsgf(false, TEXT("Window isn't valid but being drawn!"))
1573       Переходит к следующей итерации — continue;
1577     Объявляет — const FVector2f WindowSize = Window->GetViewportSize();
1578     Если (WindowSize.X <= 0.0f || WindowSize.Y <= 0.0f)
1580       Переходит к следующей итерации — continue;
1583     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherWindowElements)
1586     Объявляет — FVector2f ViewportCursorPosition = AppCursorPosition - Window->GetPositionInScreen();
1587     Объявляет — FIntPoint ViewportOffset = FIntPoint::ZeroValue;
1588     Объявляет — FIntPoint ViewportExtent = FIntPoint::ZeroValue;
1589     Объявляет — FIntRect ViewportRect;
1590     Объявляет — float ViewportScaleUI = Window->GetViewportScaleUIOverride();
1591     Объявляет — bool bCameraCut = false;
1593     Если (ISlateViewport* Viewport = Window->GetViewport().Get())
1595       Объявляет — TSharedPtr<SWidget> ViewportWidget = Viewport->GetWidget().Pin();
1597       Если (ViewportWidget)
1599         Записывает в ViewportOffset значение FIntPoint( FMath::RoundToInt32(ViewportWidget->GetTickSpaceGeometry().GetAbsolutePosition().X - Window->GetPositionInScreen().X), FMath::RoundToInt32(ViewportWidget->GetTickSpaceGeometry().GetAbsolutePosition().Y - Window->GetPositionInScreen().Y))
1603         Обновляет ViewportCursorPosition операцией -= с ViewportWidget->GetPaintSpaceGeometry().AbsolutePosition
1606       Записывает в ViewportExtent значение Viewport->GetSize()
1607       Записывает в ViewportRect значение FIntRect(ViewportOffset, ViewportOffset + ViewportExtent)
1609       Вызывает ensureMsgf(AppViewportSceneFormat == PF_Unknown || AppViewportSceneFormat == Viewport->GetSceneTargetFormat(), TEXT("Multiple viewport formats coming from multiple windows are not a supported scenario in slate. This will cause undefined behavior with Slate Post Buffers."))
1612       Записывает в AppViewportSceneFormat значение Viewport->GetSceneTargetFormat()
1613       Записывает в AppViewportExtentMax значение AppViewportExtentMax.ComponentMax(ViewportExtent)
1615       Если (ViewportScaleUI < 0.0f)
1617         Записывает в ViewportScaleUI значение GetDefault<UUserInterfaceSettings>()->GetDPIScaleBasedOnSize(ViewportExtent)
1620       Записывает в bCameraCut значение Viewport->IsCameraCut()
1623     Если (FSlateViewportInfo* ViewportInfo = WindowToViewportInfo.FindRef(Window))
1625       Если (Window->IsViewportSizeDrivenByWindow())
1627         Вызывает ViewportInfo->ResizeViewport(ViewportInfo->Extent, IsViewportFullscreen(*Window))
1630       Вызывает Window->SetIsHDR(ViewportInfo->HDRMetaData.bHDRSupported)
1631       Вызывает Window->ResetViewportScaleUIOverride()
1633       Вызывает ElementBatcher->SetCompositeHDRViewports(ViewportInfo->HDRMetaData.bHDRSupported && CompositeUIWithSceneHDR())
1634       Вызывает ElementBatcher->AddElements(*WindowElementList)
1636       Объявляет — const bool bWindowCanRenderPostProcess = bAppCanRender && ViewportExtent != FIntPoint::ZeroValue;
1637       Объявляет — const ESlatePostRT PostProcessUsedBits = bWindowCanRenderPostProcess ? ElementBatcher->GetUsedSlatePostBuffers() : ESlatePostRT::None;
1638       Объявляет — const ESlatePostRT PostProcessCustomDrawBits = bWindowCanRenderPostProcess ? ElementBatcher->GetResourceUpdatingPostBuffers() : ESlatePostRT::None;
1639       Объявляет — const bool bLockToVsync = IsVSyncRequired(*ElementBatcher);
1640       Объявляет — const bool bPresent = ShouldPresent(bCameraCut);
1642       Вызывает ElementBatcher->ResetBatches()
1643       Вызывает ElementBatcher->SetCompositeHDRViewports(false)
1645       Вызывает WindowsToRender.Emplace(FWindowToRender { .Window = Window , .WindowElementList = WindowElementList , .ViewportInfo = ViewportInfo , .ViewportOffset = ViewportOffset , .ViewportExtent = ViewportExtent , .ViewportRect = ViewportRect , .ViewportScaleUI = ViewportScaleUI , .PostProcessUsedBits = PostProcessUsedBits , .PostProcessCustumDrawBits = PostProcessCustomDrawBits , .CursorPosition = FIntPoint(ViewportCursorPosition.X, ViewportCursorPosition.Y) , .bLockToVsync = bLockToVsync , .bPresent = bPresent })
1661       Обновляет PostProcessAnyUsedBits операцией |= с PostProcessUsedBits
1667 Вызывает FontCache->UpdateCache()
1670 Если (bAppCanRenderPostProcess)
1672   Если (AppViewportExtentMax.X != 0 && AppViewportExtentMax.Y != 0)
1674     Перебор — for (ESlatePostRT Bit : MakeFlagsRange(PostProcessAnyUsedBits))
1676       Если (UTextureRenderTarget2D* RenderTarget = RendererSettings->LoadGetPostBufferRT(Bit))
1678         Объявляет — const int32 PostBufferDownscale = RendererSettings->GetSlatePostBufferDownscaleFactor(Bit);
1679         Объявляет — FIntPoint TargetSize = AppViewportExtentMax;
1680         Если (PostBufferDownscale > 1)
1682           Записывает в TargetSize значение GetDownscaledExtent(TargetSize, PostBufferDownscale)
1685         Если (RenderTarget->SizeX != TargetSize.X || RenderTarget->SizeY != TargetSize.Y || RenderTarget->GetFormat() != AppViewportSceneFormat)
1687           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AllocatePostProcessTexture)
1688           Вызывает RenderTarget->InitCustomFormat(TargetSize.X, TargetSize.Y, AppViewportSceneFormat, true)
1690         Записывает в PostProcessRenderTargets.LastUsedFrameCounter[(int32)Bit] значение GFrameCounter
1695   Перебор — for (ESlatePostRT Bit : MakeFlagsRange(ESlatePostRT::All & ~PostProcessAnyUsedBits))
1697     Объявляет — UTextureRenderTarget2D* RenderTarget = RendererSettings->TryGetPostBufferRT(Bit);
1697     Операция — ;
1699     Если (RenderTarget && RenderTarget->GetResource() && RenderTarget->SizeX != 1 && RenderTarget->SizeY != 1 && PostProcessRenderTargets.LastUsedFrameCounter[(int32)Bit] < GFrameCounter)
1706       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TrimPostProcessTexture)
1707       Вызывает RenderTarget->InitCustomFormat(1, 1, PF_A2B10G10R10, true)
1712 Объявляет — TUniquePtr<FSlateDrawWindowsCommand> DrawWindowsCommand = MakeUnique<FSlateDrawWindowsCommand>();
1713 Вызывает DrawWindowsCommand->Windows.Reserve(WindowsToRender.Num())
1714 Записывает в DrawWindowsCommand->DeferredUpdates значение MoveTemp(DeferredUpdateContexts)
1716 Объявляет — bool bScreenshotProcessed = false;
1718 Перебор — for (const FWindowToRender& WindowToRender : WindowsToRender)
1720   Обновляет bScreenshotProcessed операцией |= с ScreenshotState.ViewportToCapture == WindowToRender.ViewportInfo
1722   Если (bAppCanRender)
1724     Вызывает DrawWindowsCommand->Windows.Emplace(FSlateDrawWindowPassInputs { .Renderer = this , .WindowElementList = WindowToRender.WindowElementList , .Window = WindowToRender.Window , .ViewportInfo = WindowToRender.ViewportInfo , .CursorPosition = WindowToRender.CursorPosition , .SceneViewRect = WindowToRender.ViewportRect , .ViewportScaleUI = WindowToRender.ViewportScaleUI , .UsedSlatePostBuffers = WindowToRender.PostProcessUsedBits #if WANTS_DRAW_MESH_EVENTS , .WindowTitle = WindowToRender.Window->GetTitle().ToString() #endif , .Time = AppDilatedTime , .bLockToVsync = WindowToRender.bLockToVsync #if ALPHA_BLENDED_WINDOWS , .bClear = WindowToRender.Window->GetTransparencySupport() == EWindowTransparency::PerPixel #endif , .bPresent = WindowToRender.bPresent })
1747 Если (!DrawWindowsCommand->IsEmpty())
1749   Вызывает ENQUEUE_RENDER_COMMAND(SlateDrawWindowsCommand)([this, DrawWindowsCommand = MoveTemp(DrawWindowsCommand)](FRHICommandListImmediate& RHICmdList) { DrawWindows_RenderThread(RHICmdList, DrawWindowsCommand->Windows, DrawWindowsCommand->DeferredUpdates); })
1754   Вызывает check(DeferredUpdateContexts.IsEmpty())
1757 Если (bScreenshotProcessed)
1759   Вызывает FlushRenderingCommands()
1760   Записывает в ScreenshotState значение {}
1763 Перебор — for (const FWindowToRender& WindowToRender : WindowsToRender)
1765   Вызывает SlateWindowRendered.Broadcast(*WindowToRender.Window)
1768 Вызывает FlushPendingDeletes()
1769 Вызывает FontCache->ConditionalFlushCache()
1770 Вызывает ResourceManager->ConditionalFlushAtlases()
```

<a id="sym-1573537"></a>

## FSlateRHIRenderer::DrawWindows_Private::__anon6e97ef680c02

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1750 · function

```
FSlateRHIRenderer::DrawWindows_Private::__anon6e97ef680c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1750–1752

```
1749 Захват лямбды — [this, DrawWindowsCommand = MoveTemp(DrawWindowsCommand)]
1751 Вызывает DrawWindows_RenderThread(RHICmdList, DrawWindowsCommand->Windows, DrawWindowsCommand->DeferredUpdates)
```

<a id="sym-1573538"></a>

## FSlateRHIRenderer::GenerateDynamicImageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1773 · function

```
FIntPoint FSlateRHIRenderer::GenerateDynamicImageResource(const FName InTextureName)
```

AST · строки 1773–1793

```
1775 Вызывает check(IsInGameThread())
1777 Объявляет — uint32 Width = 0;
1778 Объявляет — uint32 Height = 0;
1779 Объявляет — TArray<uint8> RawData;
1781 Объявляет — TSharedPtr<FSlateDynamicTextureResource> TextureResource = ResourceManager->GetDynamicTextureResourceByName(InTextureName);
1782 Если (!TextureResource.IsValid())
1785   Объявляет — bool bSucceeded = ResourceManager->LoadTexture(InTextureName, InTextureName.ToString(), Width, Height, RawData);
1786   Если (bSucceeded)
1788     Записывает в TextureResource значение ResourceManager->MakeDynamicTextureResource(InTextureName, Width, Height, RawData)
1792 Возвращает TextureResource.IsValid() ? TextureResource->Proxy->ActualSize : FIntPoint(0, 0)
```

<a id="sym-1573539"></a>

## FSlateRHIRenderer::GenerateDynamicImageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1795 · function

```
bool FSlateRHIRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

AST · строки 1795–1805

```
1797 Вызывает check(IsInGameThread())
1799 Объявляет — TSharedPtr<FSlateDynamicTextureResource> TextureResource = ResourceManager->GetDynamicTextureResourceByName(ResourceName);
1800 Если (!TextureResource.IsValid())
1802   Записывает в TextureResource значение ResourceManager->MakeDynamicTextureResource(ResourceName, Width, Height, Bytes)
1804 Возвращает TextureResource.IsValid()
```

<a id="sym-1573540"></a>

## FSlateRHIRenderer::GenerateDynamicImageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1807 · function

```
bool FSlateRHIRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

AST · строки 1807–1817

```
1809 Вызывает check(IsInGameThread())
1811 Объявляет — TSharedPtr<FSlateDynamicTextureResource> TextureResource = ResourceManager->GetDynamicTextureResourceByName(ResourceName);
1812 Если (!TextureResource.IsValid())
1814   Записывает в TextureResource значение ResourceManager->MakeDynamicTextureResource(ResourceName, TextureData)
1816 Возвращает TextureResource.IsValid()
```

<a id="sym-1573541"></a>

## FSlateRHIRenderer::GetResourceHandle

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1819 · function

```
FSlateResourceHandle FSlateRHIRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Возвращает результат ResourceManager->GetResourceHandle с аргументами Brush, LocalSize, DrawScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает ResourceManager->GetResourceHandle(Brush, LocalSize, DrawScale)
```

<a id="sym-1573542"></a>

## FSlateRHIRenderer::CanRenderResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1824 · function

```
bool FSlateRHIRenderer::CanRenderResource(UObject & InResourceObject) const
```

AST · строки 1824–1827

```
1826 Возвращает Cast<UTexture>(&InResourceObject) || Cast<ISlateTextureAtlasInterface>(&InResourceObject) || Cast<UMaterialInterface>(&InResourceObject)
```

<a id="sym-1573543"></a>

## FSlateRHIRenderer::RemoveDynamicBrushResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1829 · function

```
void FSlateRHIRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

AST · строки 1829–1835

```
1831 Если (BrushToRemove.IsValid())
1833   Вызывает DynamicBrushesToRemove[FreeBufferIndex].Add(BrushToRemove)
```

<a id="sym-1573544"></a>

## FSlateRHIRenderer::FlushCommands

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1837 · function

```
void FSlateRHIRenderer::FlushCommands() const
```

AST · строки 1837–1843

```
1839 Если (IsInGameThread() || IsInSlateThread())
1841   Вызывает FlushRenderingCommands()
```

<a id="sym-1573545"></a>

## FSlateRHIRenderer::Sync

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1845 · function

```
void FSlateRHIRenderer::Sync() const
```

Передаёт управление FFrameEndSync::Sync с аргументами FFrameEndSync::EFlushMode::EndFrame. Сам вызов записан как отдельная инструкция.

AST · строки 1845–1848

```
1847 Вызывает FFrameEndSync::Sync(FFrameEndSync::EFlushMode::EndFrame)
```

<a id="sym-1573546"></a>

## FSlateRHIRenderer::EndFrame

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1850 · function

```
void FSlateRHIRenderer::EndFrame() const
```

AST · строки 1850–1856

```
1852 Вызывает ENQUEUE_RENDER_COMMAND(SlateRHIEndFrame)([](FRHICommandListImmediate& RHICmdList) { RHICmdList.EndFrame(); })
```

<a id="sym-1573547"></a>

## FSlateRHIRenderer::EndFrame::__anon6e97ef680d02

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1853 · function

```
FSlateRHIRenderer::EndFrame::__anon6e97ef680d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1853–1855

```
1852 Захват лямбды — []
1854 Вызывает RHICmdList.EndFrame()
```

<a id="sym-1573548"></a>

## FSlateRHIRenderer::ReloadTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1858 · function

```
void FSlateRHIRenderer::ReloadTextureResources()
```

Передаёт управление ResourceManager->ReloadTextures без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1858–1861

```
1860 Вызывает ResourceManager->ReloadTextures()
```

<a id="sym-1573549"></a>

## FSlateRHIRenderer::LoadUsedTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1863 · function

```
void FSlateRHIRenderer::LoadUsedTextures()
```

AST · строки 1863–1869

```
1865 Если (ResourceManager.IsValid())
1867   Вызывает ResourceManager->LoadUsedTextures()
```

<a id="sym-1573550"></a>

## FSlateRHIRenderer::LoadStyleResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1871 · function

```
void FSlateRHIRenderer::LoadStyleResources(const ISlateStyle & Style)
```

AST · строки 1871–1877

```
1873 Если (ResourceManager.IsValid())
1875   Вызывает ResourceManager->LoadStyleResources(Style)
```

<a id="sym-1573551"></a>

## FSlateRHIRenderer::ReleaseDynamicResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1879 · function

```
void FSlateRHIRenderer::ReleaseDynamicResource(const FSlateBrush & InBrush)
```

AST · строки 1879–1883

```
1881 Вызывает ensure(IsInGameThread())
1882 Вызывает ResourceManager->ReleaseDynamicResource(InBrush)
```

<a id="sym-1573552"></a>

## FSlateRHIRenderer::GetViewportResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1885 · function

```
void * FSlateRHIRenderer::GetViewportResource(const SWindow & Window)
```

AST · строки 1885–1897

```
1887 Вызывает checkSlow(IsThreadSafeForSlateRendering())
1889 Объявляет — FSlateViewportInfo** InfoPtr = WindowToViewportInfo.Find(&Window);
1891 Если (InfoPtr && (*InfoPtr)->IsViewportRHI())
1893   Возвращает (*InfoPtr)->GetViewportRHI()
1896 Возвращает nullptr
```

<a id="sym-1573553"></a>

## FSlateRHIRenderer::GetViewportProvider

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1899 · function

```
ISlateViewportProvider * FSlateRHIRenderer::GetViewportProvider(const SWindow & Window)
```

AST · строки 1899–1911

```
1901 Вызывает checkSlow(IsThreadSafeForSlateRendering())
1903 Объявляет — FSlateViewportInfo** InfoPtr = WindowToViewportInfo.Find(&Window);
1905 Если (InfoPtr)
1907   Возвращает *InfoPtr
1910 Возвращает nullptr
```

<a id="sym-1573554"></a>

## FSlateRHIRenderer::SetColorVisionDeficiencyType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1913 · function

```
void FSlateRHIRenderer::SetColorVisionDeficiencyType(EColorVisionDeficiency Type,int32 Severity,bool bCorrectDeficiency,bool bShowCorrectionWithDeficiency)
```

AST · строки 1913–1919

```
1915 Записывает в GSlateColorDeficiencyType значение Type
1916 Записывает в GSlateColorDeficiencySeverity значение FMath::Clamp(Severity, 0, 10)
1917 Записывает в GSlateColorDeficiencyCorrection значение bCorrectDeficiency
1918 Записывает в GSlateShowColorDeficiencyCorrectionWithDeficiency значение bShowCorrectionWithDeficiency
```

<a id="sym-1573555"></a>

## FSlateRHIRenderer::CreateUpdatableTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1921 · function

```
FSlateUpdatableTexture * FSlateRHIRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

AST · строки 1921–1927

```
1923 Объявляет — const bool bCreateEmptyTexture = true;
1924 Объявляет — FSlateTexture2DRHIRef* NewTexture = new FSlateTexture2DRHIRef(Width, Height, GetSlateRecommendedColorFormat(), nullptr, TexCreate_None, bCreateEmptyTexture);
1925 Вызывает BeginInitResource(NewTexture)
1926 Возвращает NewTexture
```

<a id="sym-1573556"></a>

## FSlateRHIRenderer::CreateSharedHandleTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1929 · function

```
FSlateUpdatableTexture * FSlateRHIRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1929–1932

```
1931 Возвращает nullptr
```

<a id="sym-1573557"></a>

## FSlateRHIRenderer::ReleaseUpdatableTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1934 · function

```
void FSlateRHIRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

AST · строки 1934–1945

```
1936 Если (IsInRenderingThread())
1938   Вызывает Texture->GetRenderResource()->ReleaseResource()
1939   Операция — delete Texture
1941 Иначе
1943   Вызывает Texture->Cleanup()
```

<a id="sym-1573558"></a>

## FSlateRHIRenderer::GetTextureAtlasProvider

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1947 · function

```
ISlateAtlasProvider * FSlateRHIRenderer::GetTextureAtlasProvider()
```

AST · строки 1947–1955

```
1949 Если (ResourceManager.IsValid())
1951   Возвращает ResourceManager->GetTextureAtlasProvider()
1954 Возвращает nullptr
```

<a id="sym-1573559"></a>

## FSlateRHIRenderer::RegisterCurrentScene_Impl

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1957 · function

```
void FSlateRHIRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

AST · строки 1957–1981

```
1959 Вызывает check(IsInGameThread())
1960 Если (Scene && Scene->GetWorld())
1962   Записывает в CurrentSceneIndex значение ActiveScenes.IndexOfByPredicate([&Scene](const FSceneInterface* TestScene) { return TestScene->GetWorld() == Scene->GetWorld(); })
1964   Если (CurrentSceneIndex == INDEX_NONE)
1966     Записывает в CurrentSceneIndex значение ActiveScenes.Add(Scene)
1968     Если (CurrentSceneIndex >= 0)
1970       Вызывает ENQUEUE_RENDER_COMMAND(RegisterCurrentSceneOnPolicy)([RenderingPolicy = RenderingPolicy.Get(), Scene, CurrentSceneIndex = CurrentSceneIndex](FRHICommandListBase&) { RenderingPolicy->AddSceneAt(Scene, CurrentSceneIndex); })
1977 Иначе
1979   Записывает в CurrentSceneIndex значение -1
```

<a id="sym-1573560"></a>

## FSlateRHIRenderer::RegisterCurrentScene_Impl::__anon6e97ef680e02

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1962 · function

```
FSlateRHIRenderer::RegisterCurrentScene_Impl::__anon6e97ef680e02(const FSceneInterface* TestScene)
```

Лямбда AST · строки 1962–1962

```
1962 Захват лямбды — [&Scene]
1962 Возвращает TestScene->GetWorld() == Scene->GetWorld()
```

<a id="sym-1573561"></a>

## FSlateRHIRenderer::RegisterCurrentScene_Impl::__anon6e97ef680f02

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1971 · function

```
FSlateRHIRenderer::RegisterCurrentScene_Impl::__anon6e97ef680f02(FRHICommandListBase&)
```

Лямбда AST · строки 1971–1973

```
1970 Захват лямбды — [RenderingPolicy = RenderingPolicy.Get(), Scene, CurrentSceneIndex = CurrentSceneIndex]
1972 Вызывает RenderingPolicy->AddSceneAt(Scene, CurrentSceneIndex)
```

<a id="sym-1573562"></a>

## FSlateRHIRenderer::OnSceneRemoved

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 1983 · function

```
void FSlateRHIRenderer::OnSceneRemoved(FSceneInterface * Scene)
```

AST · строки 1983–1998

```
1985 Вызывает check(IsInGameThread())
1986 Объявляет — const int32 SceneIdx = ActiveScenes.Find(Scene);
1987 Если (SceneIdx != INDEX_NONE)
1992   Вызывает FSlateApplication::Get().InvalidateAllWidgets(false)
1993   Вызывает ClearScenes()
```

<a id="sym-1573563"></a>

## FSlateRHIRenderer::GetCurrentSceneIndex

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2000 · function

```
int32 FSlateRHIRenderer::GetCurrentSceneIndex() const
```

AST · строки 2000–2003

```
2002 Возвращает CurrentSceneIndex
```

<a id="sym-1573564"></a>

## FSlateRHIRenderer::SetCurrentSceneIndex

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2005 · function

```
void FSlateRHIRenderer::SetCurrentSceneIndex(int32 InIndex)
```

AST · строки 2005–2014

```
2007 Ветка препроцессора — #if DO_CHECK
2008   Если (!ensureMsgf(InIndex < 0 || ActiveScenes.Num() > InIndex, TEXT("FSlateRHIRenderer::SetCurrentSceneIndex: Invalid index %d (only %d scenes exist)."), InIndex, ActiveScenes.Num()))
2010     Завершает вызов без значения
2013 Записывает в CurrentSceneIndex значение InIndex
```

<a id="sym-1573565"></a>

## FSlateRHIRenderer::ClearScenes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2016 · function

```
void FSlateRHIRenderer::ClearScenes()
```

AST · строки 2016–2028

```
2018 Если (!IsInSlateThread())
2020   Записывает в CurrentSceneIndex значение -1
2021   Вызывает ActiveScenes.Empty()
2023   Вызывает ENQUEUE_RENDER_COMMAND(ClearScenesOnPolicy)([RenderingPolicy = RenderingPolicy.Get()](FRHICommandListBase&) { RenderingPolicy->ClearScenes(); })
```

<a id="sym-1573566"></a>

## FSlateRHIRenderer::ClearScenes::__anon6e97ef681002

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2024 · function

```
FSlateRHIRenderer::ClearScenes::__anon6e97ef681002(FRHICommandListBase&)
```

Лямбда AST · строки 2024–2026

```
2023 Захват лямбды — [RenderingPolicy = RenderingPolicy.Get()]
2025 Вызывает RenderingPolicy->ClearScenes()
```

<a id="sym-1573567"></a>

## FSlateRHIRenderer::GetSlateRecommendedColorFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2030 · function

```
EPixelFormat FSlateRHIRenderer::GetSlateRecommendedColorFormat()
```

Выбирает возвращаемое выражение по условию bIsStandaloneStereoOnlyDevice. При истинном условии вычисляется PF_R8G8B8A8, при ложном — PF_B8G8R8A8.

AST · строки 2030–2033

```
2032 Возвращает bIsStandaloneStereoOnlyDevice ? PF_R8G8B8A8 : PF_B8G8R8A8
```

<a id="sym-1573568"></a>

## FSlateRHIRenderer::DestroyCachedFastPathRenderingData

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2035 · function

```
void FSlateRHIRenderer::DestroyCachedFastPathRenderingData(FSlateCachedFastPathRenderingData * CachedFastPathRenderingData)
```

AST · строки 2035–2040

```
2037 Вызывает check(CachedFastPathRenderingData)
2038 Объявляет — FScopeLock ScopeLock(GetResourceCriticalSection());
2039 Вызывает PendingDeletes.CachedFastPathRenderingData.Emplace(CachedFastPathRenderingData)
```

<a id="sym-1573569"></a>

## FSlateRHIRenderer::DestroyCachedFastPathElementData

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2042 · function

```
void FSlateRHIRenderer::DestroyCachedFastPathElementData(FSlateCachedElementData * CachedElementData)
```

AST · строки 2042–2047

```
2044 Вызывает check(CachedElementData)
2045 Объявляет — FScopeLock ScopeLock(GetResourceCriticalSection());
2046 Вызывает PendingDeletes.CachedElementData.Emplace(CachedElementData)
```

<a id="sym-1573570"></a>

## FSlateRHIRenderer::FlushPendingDeletes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2049 · function

```
void FSlateRHIRenderer::FlushPendingDeletes()
```

AST · строки 2049–2068

```
2051 Объявляет — FScopeLock ScopeLock(GetResourceCriticalSection());
2052 Если (!PendingDeletes.IsEmpty())
2054   Вызывает ENQUEUE_RENDER_COMMAND(SlateDeferredDelete)([InPendingDeletes = MoveTemp(PendingDeletes)](FRHICommandListBase&) { for (FSlateCachedFastPathRenderingData* Data : InPendingDeletes.CachedFastPathRenderingData) { delete Data; } for (FSlateCachedElementData* Data : InPendingDeletes.CachedElementData) { delete Data; } })
2066   Записывает в PendingDeletes значение {}
```

<a id="sym-1573571"></a>

## FSlateRHIRenderer::FlushPendingDeletes::__anon6e97ef681102

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2055 · function

```
FSlateRHIRenderer::FlushPendingDeletes::__anon6e97ef681102(FRHICommandListBase&)
```

Лямбда AST · строки 2055–2065

```
2054 Захват лямбды — [InPendingDeletes = MoveTemp(PendingDeletes)]
2056 Перебор — for (FSlateCachedFastPathRenderingData* Data : InPendingDeletes.CachedFastPathRenderingData)
2058   Операция — delete Data
2061 Перебор — for (FSlateCachedElementData* Data : InPendingDeletes.CachedElementData)
2063   Операция — delete Data
```

<a id="sym-1573572"></a>

## FSlateRHIRenderer::AreShadersInitialized

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2070 · function

```
bool FSlateRHIRenderer::AreShadersInitialized() const
```

AST · строки 2070–2094

```
2072 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2073   Объявляет — static bool bSlateShadersInitialized = false;
2074   Объявляет — static FDelegateHandle GlobalShaderCompilationDelegateHandle;
2076   Если (!bSlateShadersInitialized)
2078     Записывает в bSlateShadersInitialized значение IsGlobalShaderMapComplete(TEXT("SlateElement"))
2081     Если (bSlateShadersInitialized)
2083       Записывает в GlobalShaderCompilationDelegateHandle значение GetOnGlobalShaderCompilation().AddLambda([]() { bSlateShadersInitialized = false; GetOnGlobalShaderCompilation().Remove(GlobalShaderCompilationDelegateHandle); })
2090   Возвращает bSlateShadersInitialized
2091   Ветка препроцессора — #else
2092     Возвращает true
```

<a id="sym-1573573"></a>

## FSlateRHIRenderer::AreShadersInitialized::__anon6e97ef681202

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2084 · function

```
FSlateRHIRenderer::AreShadersInitialized::__anon6e97ef681202()
```

Лямбда AST · строки 2084–2087

```
2083 Захват лямбды — []
2085 Записывает в bSlateShadersInitialized значение false
2086 Вызывает GetOnGlobalShaderCompilation().Remove(GlobalShaderCompilationDelegateHandle)
```

<a id="sym-1573574"></a>

## FSlateRHIRenderer::GetResourceCriticalSection

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2096 · function

```
FCriticalSection * FSlateRHIRenderer::GetResourceCriticalSection()
```

Возвращает результат ResourceManager->GetResourceCriticalSection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2096–2099

```
2098 Возвращает ResourceManager->GetResourceCriticalSection()
```

<a id="sym-1573575"></a>

## FSlateRHIRenderer::ReleaseAccessedResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2101 · function

```
void FSlateRHIRenderer::ReleaseAccessedResources(bool bImmediatelyFlush)
```

AST · строки 2101–2112

```
2103 Если (bImmediatelyFlush)
2107   Вызывает ClearScenes()
2110   Операция — ResourceVersion++
```

<a id="sym-1573576"></a>

## FSlateRHIRenderer::RequestResize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2114 · function

```
void FSlateRHIRenderer::RequestResize(const TSharedPtr<SWindow> & Window,uint32 NewWidth,uint32 NewHeight)
```

AST · строки 2114–2124

```
2116 Вызывает checkSlow(IsThreadSafeForSlateRendering())
2118 Объявляет — FSlateViewportInfo* ViewInfo = WindowToViewportInfo.FindRef(Window.Get());
2120 Если (ViewInfo)
2122   Вызывает ViewInfo->ResizeViewport(FIntPoint(NewWidth, NewHeight), IsViewportFullscreen(*Window))
```

<a id="sym-1573577"></a>

## FSlateRHIRenderer::AddWidgetRendererUpdate

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2126 · function

```
void FSlateRHIRenderer::AddWidgetRendererUpdate(const FRenderThreadUpdateContext & Context,bool bDeferredRenderTargetUpdate)
```

AST · строки 2126–2141

```
2128 Если (bDeferredRenderTargetUpdate)
2130   Вызывает DeferredUpdateContexts.Add(Context)
2132 Иначе
2134   Вызывает ENQUEUE_RENDER_COMMAND(DrawWidgetRendererImmediate)([Context](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("SlateWidgetRender"), ERDGBuilderFlags::ParallelSetup | ERDGBuilderFlags::ParallelExecute); Context.Renderer->DrawWindowToTarget_RenderThread(GraphBuilder, Context); GraphBuilder.Execute(); })
```

<a id="sym-1573578"></a>

## FSlateRHIRenderer::AddWidgetRendererUpdate::__anon6e97ef681302

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.cpp, строка 2135 · function

```
FSlateRHIRenderer::AddWidgetRendererUpdate::__anon6e97ef681302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2135–2139

```
2134 Захват лямбды — [Context]
2136 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("SlateWidgetRender"), ERDGBuilderFlags::ParallelSetup | ERDGBuilderFlags::ParallelExecute);
2137 Вызывает Context.Renderer->DrawWindowToTarget_RenderThread(GraphBuilder, Context)
2138 Вызывает GraphBuilder.Execute()
```

<a id="sym-1573579"></a>

## CreateSlateProjectionMatrix

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 24 · prototype

```
FMatrix CreateSlateProjectionMatrix(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573460)

<a id="sym-1573580"></a>

## FSlateRHIRenderer::FSlateRHIRenderer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 43 · prototype

```
FSlateRHIRenderer::FSlateRHIRenderer(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateRHIResourceManager> InResourceManager)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573495)

<a id="sym-1573581"></a>

## FSlateRHIRenderer::Initialize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 46 · prototype

```
bool FSlateRHIRenderer::Initialize()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573496)

Комментарий исходника

```
FSlateRenderer interface
```

<a id="sym-1573582"></a>

## FSlateRHIRenderer::Destroy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 47 · prototype

```
void FSlateRHIRenderer::Destroy()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573497)

<a id="sym-1573583"></a>

## FSlateRHIRenderer::AcquireDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 48 · prototype

```
FSlateDrawBuffer & FSlateRHIRenderer::AcquireDrawBuffer()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573498)

<a id="sym-1573584"></a>

## FSlateRHIRenderer::ReleaseDrawBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 49 · prototype

```
void FSlateRHIRenderer::ReleaseDrawBuffer(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573499)

<a id="sym-1573585"></a>

## FSlateRHIRenderer::OnWindowDestroyed

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 50 · prototype

```
void FSlateRHIRenderer::OnWindowDestroyed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573507)

<a id="sym-1573586"></a>

## FSlateRHIRenderer::RequestResize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 51 · prototype

```
void FSlateRHIRenderer::RequestResize(const TSharedPtr<SWindow> & Window,uint32 NewWidth,uint32 NewHeight)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573576)

<a id="sym-1573587"></a>

## FSlateRHIRenderer::CreateViewport

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 52 · prototype

```
void FSlateRHIRenderer::CreateViewport(const TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573501)

<a id="sym-1573588"></a>

## FSlateRHIRenderer::UpdateFullscreenState

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 53 · prototype

```
void FSlateRHIRenderer::UpdateFullscreenState(const TSharedRef<SWindow> Window,uint32 OverrideResX,uint32 OverrideResY)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573504)

<a id="sym-1573589"></a>

## FSlateRHIRenderer::SetSystemResolution

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 54 · prototype

```
void FSlateRHIRenderer::SetSystemResolution(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573505)

<a id="sym-1573590"></a>

## FSlateRHIRenderer::RestoreSystemResolution

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 55 · prototype

```
void FSlateRHIRenderer::RestoreSystemResolution(const TSharedRef<SWindow> InWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573506)

<a id="sym-1573591"></a>

## FSlateRHIRenderer::DrawWindows

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 56 · prototype

```
void FSlateRHIRenderer::DrawWindows(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573528)

<a id="sym-1573592"></a>

## FSlateRHIRenderer::FlushCommands

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 57 · prototype

```
void FSlateRHIRenderer::FlushCommands() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573544)

<a id="sym-1573593"></a>

## FSlateRHIRenderer::Sync

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 58 · prototype

```
void FSlateRHIRenderer::Sync() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573545)

<a id="sym-1573594"></a>

## FSlateRHIRenderer::ReleaseDynamicResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 59 · prototype

```
void FSlateRHIRenderer::ReleaseDynamicResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573551)

<a id="sym-1573595"></a>

## FSlateRHIRenderer::RemoveDynamicBrushResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 60 · prototype

```
void FSlateRHIRenderer::RemoveDynamicBrushResource(TSharedPtr<FSlateDynamicImageBrush> BrushToRemove)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573543)

<a id="sym-1573596"></a>

## FSlateRHIRenderer::GenerateDynamicImageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 61 · prototype

```
FIntPoint FSlateRHIRenderer::GenerateDynamicImageResource(const FName InTextureName)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573538)

<a id="sym-1573597"></a>

## FSlateRHIRenderer::GenerateDynamicImageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 62 · prototype

```
bool FSlateRHIRenderer::GenerateDynamicImageResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573539)

<a id="sym-1573598"></a>

## FSlateRHIRenderer::GenerateDynamicImageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 63 · prototype

```
bool FSlateRHIRenderer::GenerateDynamicImageResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573540)

<a id="sym-1573599"></a>

## FSlateRHIRenderer::GetResourceHandle

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 64 · prototype

```
FSlateResourceHandle FSlateRHIRenderer::GetResourceHandle(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573541)

<a id="sym-1573600"></a>

## FSlateRHIRenderer::CanRenderResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 65 · prototype

```
bool FSlateRHIRenderer::CanRenderResource(UObject & InResourceObject) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573542)

<a id="sym-1573601"></a>

## FSlateRHIRenderer::GetViewportResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 66 · prototype

```
void * FSlateRHIRenderer::GetViewportResource(const SWindow & Window)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573552)

<a id="sym-1573602"></a>

## FSlateRHIRenderer::GetViewportProvider

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 67 · prototype

```
ISlateViewportProvider * FSlateRHIRenderer::GetViewportProvider(const SWindow & Window)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573553)

<a id="sym-1573603"></a>

## FSlateRHIRenderer::SetColorVisionDeficiencyType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 68 · prototype

```
void FSlateRHIRenderer::SetColorVisionDeficiencyType(EColorVisionDeficiency Type,int32 Severity,bool bCorrectDeficiency,bool bShowCorrectionWithDeficiency)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573554)

<a id="sym-1573604"></a>

## FSlateRHIRenderer::CreateUpdatableTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 69 · prototype

```
FSlateUpdatableTexture * FSlateRHIRenderer::CreateUpdatableTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573555)

<a id="sym-1573605"></a>

## FSlateRHIRenderer::CreateSharedHandleTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 70 · prototype

```
FSlateUpdatableTexture * FSlateRHIRenderer::CreateSharedHandleTexture(void * SharedHandle)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573556)

<a id="sym-1573606"></a>

## FSlateRHIRenderer::ReleaseUpdatableTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 71 · prototype

```
void FSlateRHIRenderer::ReleaseUpdatableTexture(FSlateUpdatableTexture * Texture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573557)

<a id="sym-1573607"></a>

## FSlateRHIRenderer::GetTextureAtlasProvider

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 72 · prototype

```
ISlateAtlasProvider * FSlateRHIRenderer::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573558)

<a id="sym-1573608"></a>

## FSlateRHIRenderer::GetResourceCriticalSection

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 73 · prototype

```
FCriticalSection * FSlateRHIRenderer::GetResourceCriticalSection()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573574)

<a id="sym-1573609"></a>

## FSlateRHIRenderer::ReleaseAccessedResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 74 · prototype

```
void FSlateRHIRenderer::ReleaseAccessedResources(bool bImmediatelyFlush)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573575)

<a id="sym-1573610"></a>

## FSlateRHIRenderer::GetCurrentSceneIndex

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 75 · prototype

```
int32 FSlateRHIRenderer::GetCurrentSceneIndex() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573563)

<a id="sym-1573611"></a>

## FSlateRHIRenderer::SetCurrentSceneIndex

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 76 · prototype

```
void FSlateRHIRenderer::SetCurrentSceneIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573564)

<a id="sym-1573612"></a>

## FSlateRHIRenderer::ClearScenes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 77 · prototype

```
void FSlateRHIRenderer::ClearScenes()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573565)

<a id="sym-1573613"></a>

## FSlateRHIRenderer::RegisterCurrentScene_Impl

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 80 · prototype

```
void FSlateRHIRenderer::RegisterCurrentScene_Impl(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573559)

<a id="sym-1573614"></a>

## FSlateRHIRenderer::GetSlateRecommendedColorFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 83 · prototype

```
EPixelFormat FSlateRHIRenderer::GetSlateRecommendedColorFormat()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573567)

<a id="sym-1573615"></a>

## FSlateRHIRenderer::DestroyCachedFastPathRenderingData

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 84 · prototype

```
void FSlateRHIRenderer::DestroyCachedFastPathRenderingData(struct FSlateCachedFastPathRenderingData * InRenderingData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573568)

<a id="sym-1573616"></a>

## FSlateRHIRenderer::DestroyCachedFastPathElementData

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 85 · prototype

```
void FSlateRHIRenderer::DestroyCachedFastPathElementData(FSlateCachedElementData * InCachedElementData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573569)

<a id="sym-1573617"></a>

## FSlateRHIRenderer::EndFrame

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 86 · prototype

```
void FSlateRHIRenderer::EndFrame() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573546)

<a id="sym-1573618"></a>

## FSlateRHIRenderer::AddWidgetRendererUpdate

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 87 · prototype

```
void FSlateRHIRenderer::AddWidgetRendererUpdate(const struct FRenderThreadUpdateContext & Context,bool bDeferredRenderTargetUpdate)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573577)

<a id="sym-1573619"></a>

## FSlateRHIRenderer::CreateNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 90 · prototype

```
void FSlateRHIRenderer::CreateNativeLayer(int32 NewNativeLayer,SWindow & InWindow,void * NativeViewHandle)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573532)

<a id="sym-1573620"></a>

## FSlateRHIRenderer::DeleteNativeLayer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 91 · prototype

```
void FSlateRHIRenderer::DeleteNativeLayer(int32 OldNativeLayer,SWindow & InWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573533)

<a id="sym-1573621"></a>

## FSlateRHIRenderer::ReloadTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 97 · prototype

```
void FSlateRHIRenderer::ReloadTextureResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573548)

Комментарий исходника

```
Reloads texture resources from disk
```

<a id="sym-1573622"></a>

## FSlateRHIRenderer::LoadStyleResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 99 · prototype

```
void FSlateRHIRenderer::LoadStyleResources(const ISlateStyle & Style)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573550)

<a id="sym-1573623"></a>

## FSlateRHIRenderer::AreShadersInitialized

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 102 · prototype

```
bool FSlateRHIRenderer::AreShadersInitialized() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573572)

Комментарий исходника

```
Returns whether shaders that Slate depends on have been compiled.
```

<a id="sym-1573624"></a>

## FSlateRHIRenderer::PrepareToTakeScreenshot

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 104 · prototype

```
void FSlateRHIRenderer::PrepareToTakeScreenshot(const FIntRect & Rect,TArray<FColor> * OutColorData,SWindow * ScreenshotWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573529)

<a id="sym-1573625"></a>

## FSlateRHIRenderer::PrepareToTakeHDRScreenshot

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 105 · prototype

```
void FSlateRHIRenderer::PrepareToTakeHDRScreenshot(const FIntRect & Rect,TArray<FLinearColor> * OutColorData,SWindow * ScreenshotWindow)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573530)

<a id="sym-1573626"></a>

## FSlateRHIRenderer::DrawWindow_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 108 · prototype

```
FSlateDrawWindowPassOutputs FSlateRHIRenderer::DrawWindow_RenderThread(FRDGBuilder & GraphBuilder,const FSlateDrawWindowPassInputs & Inputs)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573522)

<a id="sym-1573627"></a>

## FSlateRHIRenderer::DrawWindowViewport_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 110 · prototype

```
void FSlateRHIRenderer::DrawWindowViewport_RenderThread(ISlateViewport * SlateViewport,FRDGBuilder & GraphBuilder,const FSlateDrawWindowPassInputs & Inputs,FRHITexture ** ViewportTextureRHI,FRHITexture ** OutputTextureRHI,FSlateViewportInfo & ViewportInfo,FSlateBatchData & BatchData,FSlateBatchData & BatchDataHDR,TOptional<int32> NativeLayer,TInterval<int32> LayerRange)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573520)

<a id="sym-1573628"></a>

## FSlateRHIRenderer::PresentWindow_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 116 · prototype

```
void FSlateRHIRenderer::PresentWindow_RenderThread(FRHICommandListImmediate & RHICmdList,const FSlateDrawWindowPassInputs & DrawPassInputs,const FSlateDrawWindowPassOutputs & DrawPassOutputs)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573523)

<a id="sym-1573629"></a>

## FSlateRHIRenderer::DrawWindows_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 118 · prototype

```
void FSlateRHIRenderer::DrawWindows_RenderThread(FRHICommandListImmediate & RHICmdList,TConstArrayView<FSlateDrawWindowPassInputs> Windows,TConstArrayView<FRenderThreadUpdateContext> DeferredUpdates)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573534)

<a id="sym-1573630"></a>

## FSlateRHIRenderer::LoadUsedTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 121 · prototype

```
void FSlateRHIRenderer::LoadUsedTextures()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573549)

Комментарий исходника

```
Loads all known textures from Slate styles
```

<a id="sym-1573631"></a>

## FSlateRHIRenderer::GetViewportPixelFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 123 · prototype

```
EPixelFormat FSlateRHIRenderer::GetViewportPixelFormat(const SWindow & Window,bool bDisplayFormatIsHDR)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573502)

<a id="sym-1573632"></a>

## FSlateRHIRenderer::DrawWindows_Private

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 130 · prototype

```
void FSlateRHIRenderer::DrawWindows_Private(FSlateDrawBuffer & InWindowDrawBuffer)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573536)

Комментарий исходника

```
Creates necessary resources to render a window and sends draw commands to the rendering thread

@param WindowDrawBuffer	The buffer containing elements to draw
```

<a id="sym-1573633"></a>

## FSlateRHIRenderer::CleanUpdatableTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 136 · prototype

```
void FSlateRHIRenderer::CleanUpdatableTextures()
```

Комментарий исходника

```
Delete the updateable textures we've marked for delete that have already had their GPU resources released, but may
have already been used on the game thread at the time they were released.
```

<a id="sym-1573634"></a>

## FSlateRHIRenderer::OnVirtualDesktopSizeChanged

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 138 · prototype

```
void FSlateRHIRenderer::OnVirtualDesktopSizeChanged(const FDisplayMetrics & NewDisplayMetric)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573503)

<a id="sym-1573635"></a>

## FSlateRHIRenderer::__anonf0961e8d0108::IsEmpty

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 168 · function

```
bool FSlateRHIRenderer::__anonf0961e8d0108::IsEmpty() const
```

AST · строки 168–168

```
168 Возвращает CachedFastPathRenderingData.IsEmpty() && CachedElementData.IsEmpty()
```

<a id="sym-1573636"></a>

## FSlateRHIRenderer::FlushPendingDeletes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 172 · prototype

```
void FSlateRHIRenderer::FlushPendingDeletes()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573570)

<a id="sym-1573637"></a>

## FSlateRHIRenderer::OnSceneRemoved

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderer.h, строка 197 · prototype

```
void FSlateRHIRenderer::OnSceneRemoved(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573562)

<a id="sym-1573638"></a>

## FSlateRHIFontAtlasFactory::FSlateRHIFontAtlasFactory

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 22 · function

```
FSlateRHIFontAtlasFactory::FSlateRHIFontAtlasFactory()
```

AST · строки 22–46

```
24 Объявляет — auto GetAtlasSizeFromConfig = [](const TCHAR* InConfigKey, const FString& InConfigFilename, int32& OutAtlasSize) { if (GConfig) { GConfig->GetInt(TEXT("SlateRenderer"), InConfigKey, OutAtlasSize, InConfigFilename); if (GConfig->GetInt(TEXT("SlateRenderer"), TEXT("FontAtlasSize"), OutAtlasSize, InConfigFilename)) { UE_LOGF(LogCore, Warning, "The 'FontAtlasSize' setting for 'SlateRenderer' is deprecated. Use '%ls' instead.", InConfigKey); } } OutAtlasSize = FMath::Clamp(OutAtlasSize, 128, 2048); };
37 Записывает в GrayscaleAtlasSize значение GIsEditor ? 2048 : 1024
38 Записывает в ColorAtlasSize значение 512
39 Записывает в SdfAtlasSize значение GIsEditor ? 1024 : 512
41 Объявляет — const FString& ConfigFilename = GIsEditor ? GEditorIni : GEngineIni;
42 Вызывает GetAtlasSizeFromConfig(TEXT("GrayscaleFontAtlasSize"), ConfigFilename, GrayscaleAtlasSize)
43 Вызывает GetAtlasSizeFromConfig(TEXT("ColorFontAtlasSize"), ConfigFilename, ColorAtlasSize)
44 Вызывает GetAtlasSizeFromConfig(TEXT("SdfFontAtlasSize"), ConfigFilename, SdfAtlasSize)
```

<a id="sym-1573639"></a>

## FSlateRHIFontAtlasFactory::FSlateRHIFontAtlasFactory::__anon0c4dadee0102

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 25 · function

```
FSlateRHIFontAtlasFactory::FSlateRHIFontAtlasFactory::__anon0c4dadee0102(const TCHAR* InConfigKey, const FString& InConfigFilename, int32& OutAtlasSize)
```

Лямбда AST · строки 25–35

```
24 Захват лямбды — []
26 Если (GConfig)
28   Вызывает GConfig->GetInt(TEXT("SlateRenderer"), InConfigKey, OutAtlasSize, InConfigFilename)
29   Если (GConfig->GetInt(TEXT("SlateRenderer"), TEXT("FontAtlasSize"), OutAtlasSize, InConfigFilename))
31     Вызывает UE_LOGF(LogCore, Warning, "The 'FontAtlasSize' setting for 'SlateRenderer' is deprecated. Use '%ls' instead.", InConfigKey)
34 Записывает в OutAtlasSize значение FMath::Clamp(OutAtlasSize, 128, 2048)
```

<a id="sym-1573640"></a>

## FSlateRHIFontAtlasFactory::~FSlateRHIFontAtlasFactory

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 48 · function

```
FSlateRHIFontAtlasFactory::~FSlateRHIFontAtlasFactory()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1573641"></a>

## FSlateRHIFontAtlasFactory::GetAtlasSize

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 52 · function

```
FIntPoint FSlateRHIFontAtlasFactory::GetAtlasSize(ESlateFontAtlasContentType InContentType) const
```

AST · строки 52–67

```
54 Выбор ветви — switch (InContentType)
56   Ветка ESlateFontAtlasContentType::Alpha
57     Возвращает FIntPoint(GrayscaleAtlasSize, GrayscaleAtlasSize)
58   Ветка ESlateFontAtlasContentType::Color
59     Возвращает FIntPoint(ColorAtlasSize, ColorAtlasSize)
60   Ветка ESlateFontAtlasContentType::Msdf
61     Возвращает FIntPoint(SdfAtlasSize, SdfAtlasSize)
62   Ветка default
63     Вызывает checkNoEntry()
65     Возвращает FIntPoint(ColorAtlasSize, ColorAtlasSize)
```

<a id="sym-1573642"></a>

## FSlateRHIFontAtlasFactory::CreateFontAtlas

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 69 · function

```
TSharedRef<FSlateFontAtlas> FSlateRHIFontAtlasFactory::CreateFontAtlas(ESlateFontAtlasContentType InContentType) const
```

AST · строки 69–73

```
71 Объявляет — const FIntPoint AtlasSize = GetAtlasSize(InContentType);
72 Возвращает MakeShareable(new FSlateFontAtlasRHI(AtlasSize.X, AtlasSize.Y, InContentType, ESlateTextureAtlasPaddingStyle::PadWithZero))
```

<a id="sym-1573643"></a>

## FSlateRHIFontAtlasFactory::CreateNonAtlasedTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 75 · function

```
TSharedPtr<ISlateFontTexture> FSlateRHIFontAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,ESlateFontAtlasContentType InContentType,const TArray<uint8> & InRawData) const
```

AST · строки 75–87

```
77 Если (GIsEditor)
79   Объявляет — const FIntPoint AtlasSize = GetAtlasSize(InContentType);
80   Объявляет — const uint32 MaxFontTextureDimension = FMath::Min(AtlasSize.Y * 4u, GetMax2DTextureDimension());
81   Если (InWidth <= MaxFontTextureDimension && InHeight <= MaxFontTextureDimension)
83     Возвращает MakeShareable(new FSlateFontTextureRHI(InWidth, InHeight, InContentType, InRawData))
86 Возвращает nullptr
```

<a id="sym-1573644"></a>

## FSlateRHIRendererModule::CreateSlateRHIRenderer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 106 · function

```
TSharedRef<FSlateRenderer> FSlateRHIRendererModule::CreateSlateRHIRenderer()
```

AST · строки 106–111

```
108 Вызывает ConditionalCreateResources()
110 Возвращает MakeShareable( new FSlateRHIRenderer( SlateFontServices.ToSharedRef(), ResourceManager.ToSharedRef() ) )
```

<a id="sym-1573645"></a>

## FSlateRHIRendererModule::CreateSlate3DRenderer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 113 · function

```
TSharedRef<ISlate3DRenderer,ESPMode::ThreadSafe> FSlateRHIRendererModule::CreateSlate3DRenderer(bool bUseGammaCorrection)
```

AST · строки 113–120

```
115 Вызывает ConditionalCreateResources()
117 Возвращает MakeShareable(new FSlate3DRenderer(SlateFontServices.ToSharedRef(), ResourceManager.ToSharedRef(), bUseGammaCorrection), [=] (FSlate3DRenderer* Renderer) { Renderer->Cleanup(); })
```

<a id="sym-1573646"></a>

## FSlateRHIRendererModule::CreateSlate3DRenderer::__anon0c4dadee0202

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 117 · function

```
FSlateRHIRendererModule::CreateSlate3DRenderer::__anon0c4dadee0202(FSlate3DRenderer* Renderer)
```

Лямбда AST · строки 117–119

```
117 Захват лямбды — [=]
118 Вызывает Renderer->Cleanup()
```

<a id="sym-1573647"></a>

## FSlateRHIRendererModule::CreateSlateFontAtlasFactory

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 122 · function

```
TSharedRef<ISlateFontAtlasFactory> FSlateRHIRendererModule::CreateSlateFontAtlasFactory()
```

Возвращает результат MakeShareable с аргументами new FSlateRHIFontAtlasFactory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает MakeShareable(new FSlateRHIFontAtlasFactory)
```

<a id="sym-1573648"></a>

## FSlateRHIRendererModule::CreateInstanceBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 127 · function

```
TSharedRef<ISlateUpdatableInstanceBuffer> FSlateRHIRendererModule::CreateInstanceBuffer(int32 InitialInstanceCount)
```

AST · строки 127–130

```
129 Возвращает MakeShareable( new FSlateUpdatableInstanceBuffer(InitialInstanceCount) )
```

<a id="sym-1573649"></a>

## FSlateRHIRendererModule::StartupModule

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 132 · function

```
void FSlateRHIRendererModule::StartupModule()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1573650"></a>

## FSlateRHIRendererModule::ShutdownModule

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 133 · function

```
void FSlateRHIRendererModule::ShutdownModule()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1573651"></a>

## FSlateRHIRendererModule::ConditionalCreateResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererModule.cpp, строка 137 · function

```
void FSlateRHIRendererModule::ConditionalCreateResources()
```

AST · строки 137–151

```
139 Если ( !ResourceManager.IsValid() )
141   Записывает в ResourceManager значение MakeShareable( new FSlateRHIResourceManager )
144 Если ( !SlateFontServices.IsValid() )
146   Объявляет — const TSharedRef<FSlateFontCache> GameThreadFontCache = MakeShareable(new FSlateFontCache(MakeShareable(new FSlateRHIFontAtlasFactory), ESlateTextureAtlasThreadId::Game));
147   Объявляет — const TSharedRef<FSlateFontCache> RenderThreadFontCache = MakeShareable(new FSlateFontCache(MakeShareable(new FSlateRHIFontAtlasFactory), ESlateTextureAtlasThreadId::Render));
149   Записывает в SlateFontServices значение MakeShareable(new FSlateFontServices(GameThreadFontCache, RenderThreadFontCache))
```

<a id="sym-1573652"></a>

## FSlatePostSettings::FSlatePostSettings

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 16 · function

```
FSlatePostSettings::FSlatePostSettings()
```

AST · строки 16–24

```
17 Инициализирует — : bEnabled(false) , Resolution(ESlatePostResolution::Full) , PostProcessorClass(nullptr) , PathToSlatePostRT(FString()) , CachedSlatePostRT(nullptr) , bLoadAttempted(false)
23 Пустое тело функции.
```

<a id="sym-1573653"></a>

## USlateRHIRendererSettings::USlateRHIRendererSettings

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 26 · function

```
USlateRHIRendererSettings::USlateRHIRendererSettings()
```

AST · строки 26–43

```
28 Вызывает SlatePostSettings.Add(ESlatePostRT::ESlatePostRT_0, FSlatePostSettings())
29 Вызывает SlatePostSettings.Add(ESlatePostRT::ESlatePostRT_1, FSlatePostSettings())
30 Вызывает SlatePostSettings.Add(ESlatePostRT::ESlatePostRT_2, FSlatePostSettings())
31 Вызывает SlatePostSettings.Add(ESlatePostRT::ESlatePostRT_3, FSlatePostSettings())
32 Вызывает SlatePostSettings.Add(ESlatePostRT::ESlatePostRT_4, FSlatePostSettings())
35 Записывает в SlatePostSettings[ESlatePostRT::ESlatePostRT_0].bEnabled значение CVarDefaultEnablePostRenderTarget_0.GetValueOnAnyThread()
38 Записывает в SlatePostSettings[ESlatePostRT::ESlatePostRT_0].PathToSlatePostRT значение "/Engine/EngineResources/SlatePost0_RT.SlatePost0_RT"
39 Записывает в SlatePostSettings[ESlatePostRT::ESlatePostRT_1].PathToSlatePostRT значение "/Engine/EngineResources/SlatePost1_RT.SlatePost1_RT"
40 Записывает в SlatePostSettings[ESlatePostRT::ESlatePostRT_2].PathToSlatePostRT значение "/Engine/EngineResources/SlatePost2_RT.SlatePost2_RT"
41 Записывает в SlatePostSettings[ESlatePostRT::ESlatePostRT_3].PathToSlatePostRT значение "/Engine/EngineResources/SlatePost3_RT.SlatePost3_RT"
42 Записывает в SlatePostSettings[ESlatePostRT::ESlatePostRT_4].PathToSlatePostRT значение "/Engine/EngineResources/SlatePost4_RT.SlatePost4_RT"
```

<a id="sym-1573654"></a>

## USlateRHIRendererSettings::~USlateRHIRendererSettings

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 45 · function

```
USlateRHIRendererSettings::~USlateRHIRendererSettings()
```

AST · строки 45–62

```
49 Если (!GExitPurge)
51   Перебор — for (TPair<ESlatePostRT, FSlatePostSettings>& SlatePostSetting : SlatePostSettings)
53     Объявляет — FSlatePostSettings& PostSetting = SlatePostSetting.Value;
55     Объявляет — UObject* SlatePostBuffer = PostSetting.CachedSlatePostRT;
56     Если (SlatePostBuffer)
58       Вызывает SlatePostBuffer->RemoveFromRoot()
```

<a id="sym-1573655"></a>

## USlateRHIRendererSettings::BeginDestroy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 64 · function

```
void USlateRHIRendererSettings::BeginDestroy()
```

AST · строки 64–70

```
67 Вызывает FlushRenderingCommands()
69 Вызывает Super::BeginDestroy()
```

<a id="sym-1573656"></a>

## USlateRHIRendererSettings::GetMutableSlatePostSetting

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 72 · function

```
FSlatePostSettings & USlateRHIRendererSettings::GetMutableSlatePostSetting(ESlatePostRT InPostBufferBit)
```

Возвращает результат индексирования SlatePostSettings значением InPostBufferBit. Проверка допустимости индекса внутри оператора [] зависит от типа SlatePostSettings.

Границы Ctags · строки 72–75

```
74 Возвращает SlatePostSettings[InPostBufferBit]
```

<a id="sym-1573657"></a>

## USlateRHIRendererSettings::GetSlatePostSetting

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 77 · function

```
const FSlatePostSettings & USlateRHIRendererSettings::GetSlatePostSetting(ESlatePostRT InPostBufferBit) const
```

Возвращает результат индексирования SlatePostSettings значением InPostBufferBit. Проверка допустимости индекса внутри оператора [] зависит от типа SlatePostSettings.

Границы Ctags · строки 77–80

```
79 Возвращает SlatePostSettings[InPostBufferBit]
```

<a id="sym-1573658"></a>

## USlateRHIRendererSettings::TryGetPostBufferRT

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 82 · function

```
UTextureRenderTarget2D * USlateRHIRendererSettings::TryGetPostBufferRT(ESlatePostRT InPostBufferBit) const
```

AST · строки 82–85

```
84 Возвращает SlatePostSettings[InPostBufferBit].CachedSlatePostRT
```

<a id="sym-1573659"></a>

## USlateRHIRendererSettings::LoadGetPostBufferRT

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 87 · function

```
UTextureRenderTarget2D * USlateRHIRendererSettings::LoadGetPostBufferRT(ESlatePostRT InPostBufferBit)
```

AST · строки 87–112

```
89 Объявляет — FSlatePostSettings& SlatePostSetting = SlatePostSettings[InPostBufferBit];
91 Объявляет — UTextureRenderTarget2D* Result = nullptr;
93 Если (SlatePostSetting.bEnabled)
95   Записывает в Result значение SlatePostSetting.CachedSlatePostRT
97   Если (!Result && !SlatePostSetting.bLoadAttempted)
99     Записывает в Result значение LoadObject<UTextureRenderTarget2D>(nullptr, *SlatePostSetting.PathToSlatePostRT, nullptr, LOAD_None, nullptr)
101     Если (Result)
103       Вызывает Result->AddToRoot()
104       Записывает в SlatePostSetting.CachedSlatePostRT значение Result
107     Записывает в SlatePostSetting.bLoadAttempted значение true
111 Возвращает Result
```

<a id="sym-1573660"></a>

## USlateRHIRendererSettings::GetSlatePostSettings

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 114 · function

```
const TMap<ESlatePostRT,FSlatePostSettings> & USlateRHIRendererSettings::GetSlatePostSettings() const
```

Границы Ctags · строки 114–117

```
116 Возвращает SlatePostSettings
```

<a id="sym-1573661"></a>

## USlateRHIRendererSettings::GetSlatePostBufferDownscaleFactor

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRendererSettings.cpp, строка 119 · function

```
int32 USlateRHIRendererSettings::GetSlatePostBufferDownscaleFactor(ESlatePostRT InPostBufferBit) const
```

AST · строки 119–130

```
121 Выбор ветви — switch (GetSlatePostSetting(InPostBufferBit).Resolution)
123   Ветка ESlatePostResolution::Full
124     Возвращает 1
125   Ветка ESlatePostResolution::Half
126     Возвращает 2
128 Вызывает checkNoEntry()
129 Возвращает 1
```

<a id="sym-1573662"></a>

## UpdateNoiseTextureParameters

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 44 · prototype

```
void UpdateNoiseTextureParameters(FViewUniformShaderParameters & ViewUniformShaderParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1573663"></a>

## GetSlateMaterialShaderMode

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 73 · function

```
int32 GetSlateMaterialShaderMode(EShaderPlatform ShaderPlatform)
```

AST · строки 73–82

```
75 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("slate.MaterialShaderMode"));
76 Объявляет — const int32 Mode = PerPlatformCVar.Get(ShaderPlatform);
77 Объявляет — static FShaderPlatformCachedIniValue<int32> MobilePerPlatformCVar(TEXT("slate.Mobile.MaterialShaderMode"));
78 Объявляет — const int32 MobileMode = MobilePerPlatformCVar.Get(ShaderPlatform);
80 Объявляет — const bool bIsMobile = IsMobilePlatform(ShaderPlatform);
81 Возвращает bIsMobile && MobileMode >= 0 ? MobileMode : Mode
```

<a id="sym-1573664"></a>

## IsValidSlateMaterialShaderType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 84 · function

```
bool IsValidSlateMaterialShaderType(ESlateShader ShaderType,EShaderPlatform ShaderPlatform)
```

AST · строки 84–99

```
86 Объявляет — const int32 SlateMaterialShaderMode = GetSlateMaterialShaderMode(ShaderPlatform);
87 Выбор ветви — switch (ESlateMaterialShaderMode(SlateMaterialShaderMode))
89   Ветка ESlateMaterialShaderMode::Static
90     Возвращает ShaderType != ESlateShader::Dynamic
91   Ветка ESlateMaterialShaderMode::Hybrid
92     Возвращает ShaderType == ESlateShader::Default || ShaderType == ESlateShader::Dynamic
94   Ветка ESlateMaterialShaderMode::Dynamic
95     Возвращает ShaderType == ESlateShader::Dynamic
96   Ветка default
97     Возвращает true
```

<a id="sym-1573665"></a>

## FSlateRHIRenderingPolicy::FSlateRHIRenderingPolicy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 128 · function

```
FSlateRHIRenderingPolicy::FSlateRHIRenderingPolicy(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateRHIResourceManager> InResourceManager)
```

AST · строки 128–131

```
129 Инициализирует — : FSlateRenderingPolicy(InSlateFontServices, 0) , ResourceManager(InResourceManager)
131 Пустое тело функции.
```

<a id="sym-1573666"></a>

## FSlateRHIRenderingPolicy::AddSceneAt

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 133 · function

```
void FSlateRHIRenderingPolicy::AddSceneAt(FSceneInterface * Scene,int32 Index)
```

Передаёт управление ResourceManager->AddSceneAt с аргументами Scene, Index. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ResourceManager->AddSceneAt(Scene, Index)
```

<a id="sym-1573667"></a>

## FSlateRHIRenderingPolicy::ClearScenes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 138 · function

```
void FSlateRHIRenderingPolicy::ClearScenes()
```

Передаёт управление ResourceManager->ClearScenes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает ResourceManager->ClearScenes()
```

<a id="sym-1573668"></a>

## GetTextureLODGroups

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 145 · function

```
TConstArrayView<FTextureLODGroup> GetTextureLODGroups()
```

AST · строки 145–155

```
147 Если (UDeviceProfileManager::DeviceProfileManagerSingleton)
149   Если (UDeviceProfile* Profile = UDeviceProfileManager::DeviceProfileManagerSingleton->GetActiveProfile())
151     Возвращает Profile->GetTextureLODSettings()->TextureLODGroups
154 Возвращает {}
```

<a id="sym-1573669"></a>

## GetSamplerFilter

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 157 · function

```
ETextureSamplerFilter GetSamplerFilter(TConstArrayView<FTextureLODGroup> TextureLODGroups,const UTexture * Texture)
```

AST · строки 157–184

```
160 Объявляет — ETextureSamplerFilter Filter = ETextureSamplerFilter::Point;
162 Выбор ветви — switch (Texture->Filter)
164   Ветка TF_Nearest
165     Записывает в Filter значение ETextureSamplerFilter::Point
166     Выходит из ближайшего цикла или switch — break;
167   Ветка TF_Bilinear
168     Записывает в Filter значение ETextureSamplerFilter::Bilinear
169     Выходит из ближайшего цикла или switch — break;
170   Ветка TF_Trilinear
171     Записывает в Filter значение ETextureSamplerFilter::Trilinear
172     Выходит из ближайшего цикла или switch — break;
175   Ветка default
177     Если (Texture->LODGroup < TextureLODGroups.Num())
179       Записывает в Filter значение TextureLODGroups[Texture->LODGroup].Filter
183 Возвращает Filter
```

<a id="sym-1573670"></a>

## GetSamplerState

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 186 · function

```
FRHISamplerState * GetSamplerState(ESlateBatchDrawFlag DrawFlags,ETextureSamplerFilter Filter)
```

AST · строки 186–276

```
188 Объявляет — FRHISamplerState* SamplerState = nullptr;
190 Если (EnumHasAllFlags(DrawFlags, (ESlateBatchDrawFlag::TileU | ESlateBatchDrawFlag::TileV)))
192   Выбор ветви — switch (Filter)
194     Ветка ETextureSamplerFilter::Point
195       Записывает в SamplerState значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
196       Выходит из ближайшего цикла или switch — break;
197     Ветка ETextureSamplerFilter::AnisotropicPoint
198       Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicPoint, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
199       Выходит из ближайшего цикла или switch — break;
200     Ветка ETextureSamplerFilter::Trilinear
201       Записывает в SamplerState значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
202       Выходит из ближайшего цикла или switch — break;
203     Ветка ETextureSamplerFilter::AnisotropicLinear
204       Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicLinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
205       Выходит из ближайшего цикла или switch — break;
206     Ветка default
207       Записывает в SamplerState значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
208       Выходит из ближайшего цикла или switch — break;
211 Иначе
211   Если (EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::TileU))
213     Выбор ветви — switch (Filter)
215       Ветка ETextureSamplerFilter::Point
216         Записывает в SamplerState значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Clamp, AM_Wrap>::GetRHI()
217         Выходит из ближайшего цикла или switch — break;
218       Ветка ETextureSamplerFilter::AnisotropicPoint
219         Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicPoint, AM_Wrap, AM_Clamp, AM_Wrap>::GetRHI()
220         Выходит из ближайшего цикла или switch — break;
221       Ветка ETextureSamplerFilter::Trilinear
222         Записывает в SamplerState значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Clamp, AM_Wrap>::GetRHI()
223         Выходит из ближайшего цикла или switch — break;
224       Ветка ETextureSamplerFilter::AnisotropicLinear
225         Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicLinear, AM_Wrap, AM_Clamp, AM_Wrap>::GetRHI()
226         Выходит из ближайшего цикла или switch — break;
227       Ветка default
228         Записывает в SamplerState значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Clamp, AM_Wrap>::GetRHI()
229         Выходит из ближайшего цикла или switch — break;
232   Иначе
232     Если (EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::TileV))
234       Выбор ветви — switch (Filter)
236         Ветка ETextureSamplerFilter::Point
237           Записывает в SamplerState значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Wrap, AM_Wrap>::GetRHI()
238           Выходит из ближайшего цикла или switch — break;
239         Ветка ETextureSamplerFilter::AnisotropicPoint
240           Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Wrap, AM_Wrap>::GetRHI()
241           Выходит из ближайшего цикла или switch — break;
242         Ветка ETextureSamplerFilter::Trilinear
243           Записывает в SamplerState значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Wrap, AM_Wrap>::GetRHI()
244           Выходит из ближайшего цикла или switch — break;
245         Ветка ETextureSamplerFilter::AnisotropicLinear
246           Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Wrap, AM_Wrap>::GetRHI()
247           Выходит из ближайшего цикла или switch — break;
248         Ветка default
249           Записывает в SamplerState значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Wrap, AM_Wrap>::GetRHI()
250           Выходит из ближайшего цикла или switch — break;
253     Иначе
255       Выбор ветви — switch (Filter)
257         Ветка ETextureSamplerFilter::Point
258           Записывает в SamplerState значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
259           Выходит из ближайшего цикла или switch — break;
260         Ветка ETextureSamplerFilter::AnisotropicPoint
261           Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicPoint, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
262           Выходит из ближайшего цикла или switch — break;
263         Ветка ETextureSamplerFilter::Trilinear
264           Записывает в SamplerState значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
265           Выходит из ближайшего цикла или switch — break;
266         Ветка ETextureSamplerFilter::AnisotropicLinear
267           Записывает в SamplerState значение TStaticSamplerState<SF_AnisotropicLinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
268           Выходит из ближайшего цикла или switch — break;
269         Ветка default
270           Записывает в SamplerState значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
271           Выходит из ближайшего цикла или switch — break;
275 Возвращает SamplerState
```

<a id="sym-1573671"></a>

## GetTexturePixelShader

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 279 · function

```
TShaderRef<FSlateElementPS> GetTexturePixelShader(FGlobalShaderMap * ShaderMap,ESlateShader ShaderType,ESlateDrawEffect DrawEffects,bool bUseTextureGrayscale,bool bIsVirtualTexture)
```

AST с фрагментами · строки 279–471

```
281 Объявляет — TShaderRef<FSlateElementPS> PixelShader;
283 Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
284   Если (CVarShowSlateOverdraw.GetValueOnAnyThread() != 0)
286     Записывает в PixelShader значение TShaderMapRef<FSlateDebugOverdrawPS>(ShaderMap)
288   Фрагмент с неоднозначным синтаксисом — else
291 Объявляет — const bool bDrawDisabled = EnumHasAllFlags( DrawEffects, ESlateDrawEffect::DisabledEffect );
292 Объявляет — const bool bUseTextureAlpha = !EnumHasAllFlags( DrawEffects, ESlateDrawEffect::IgnoreTextureAlpha );
294 Если (bDrawDisabled)
296   Выбор ветви — switch (ShaderType)
298     Ветка default
299     Ветка ESlateShader::Default
300       Если (bUseTextureAlpha)
302         Если (bIsVirtualTexture)
304           Если (bUseTextureGrayscale)
306             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, true, true, true> >(ShaderMap)
308           Иначе
310             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, true, false, true> >(ShaderMap)
313         Иначе
315           Если (bUseTextureGrayscale)
317             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, true, true, false> >(ShaderMap)
319           Иначе
321             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, true, false, false> >(ShaderMap)
325       Иначе
327         Если (bIsVirtualTexture)
329           Если (bUseTextureGrayscale)
331             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, false, true, true> >(ShaderMap)
333           Иначе
335             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, false, false, true> >(ShaderMap)
338         Иначе
340           Если (bUseTextureGrayscale)
342             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, false, true, false> >(ShaderMap)
344           Иначе
346             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, true, false, false, false> >(ShaderMap)
350       Выходит из ближайшего цикла или switch — break;
351     Ветка ESlateShader::Border
352       Если ( bUseTextureAlpha )
354         Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Border, true, true> >(ShaderMap)
356       Иначе
358         Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Border, true, false> >(ShaderMap)
360       Выходит из ближайшего цикла или switch — break;
361     Ветка ESlateShader::GrayscaleFont
362       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::GrayscaleFont, true> >(ShaderMap)
363       Выходит из ближайшего цикла или switch — break;
364     Ветка ESlateShader::ColorFont
365       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::ColorFont, true> >(ShaderMap)
366       Выходит из ближайшего цикла или switch — break;
367     Ветка ESlateShader::LineSegment
368       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::LineSegment, true> >(ShaderMap)
369       Выходит из ближайшего цикла или switch — break;
370     Ветка ESlateShader::RoundedBox
371       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::RoundedBox, true> >(ShaderMap)
372       Выходит из ближайшего цикла или switch — break;
373     Ветка ESlateShader::SdfFont
374       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::SdfFont, true> >(ShaderMap)
375       Выходит из ближайшего цикла или switch — break;
376     Ветка ESlateShader::MsdfFont
377       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::MsdfFont, true> >(ShaderMap)
378       Выходит из ближайшего цикла или switch — break;
381 Иначе
383   Выбор ветви — switch (ShaderType)
385     Ветка default
386     Ветка ESlateShader::Default
387       Если (bUseTextureAlpha)
389         Если (bIsVirtualTexture)
391           Если (bUseTextureGrayscale)
393             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, true, true, true> >(ShaderMap)
395           Иначе
397             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, true, false, true> >(ShaderMap)
400         Иначе
402           Если (bUseTextureGrayscale)
404             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, true, true, false> >(ShaderMap)
406           Иначе
408             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, true, false, false> >(ShaderMap)
412       Иначе
414         Если (bIsVirtualTexture)
416           Если (bUseTextureGrayscale)
418             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, false, true, true> >(ShaderMap)
420           Иначе
422             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, false, false, true> >(ShaderMap)
425         Иначе
427           Если (bUseTextureGrayscale)
429             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, false, true, false> >(ShaderMap)
431           Иначе
433             Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Default, false, false, false, false> >(ShaderMap)
437       Выходит из ближайшего цикла или switch — break;
438     Ветка ESlateShader::Border
439       Если (bUseTextureAlpha)
441         Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Border, false, true> >(ShaderMap)
443       Иначе
445         Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::Border, false, false> >(ShaderMap)
447       Выходит из ближайшего цикла или switch — break;
448     Ветка ESlateShader::GrayscaleFont
449       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::GrayscaleFont, false> >(ShaderMap)
450       Выходит из ближайшего цикла или switch — break;
451     Ветка ESlateShader::ColorFont
452       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::ColorFont, false> >(ShaderMap)
453       Выходит из ближайшего цикла или switch — break;
454     Ветка ESlateShader::LineSegment
455       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::LineSegment, false> >(ShaderMap)
456       Выходит из ближайшего цикла или switch — break;
457     Ветка ESlateShader::RoundedBox
458       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::RoundedBox, false> >(ShaderMap)
459       Выходит из ближайшего цикла или switch — break;
460     Ветка ESlateShader::SdfFont
461       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::SdfFont, false> >(ShaderMap)
462       Выходит из ближайшего цикла или switch — break;
463     Ветка ESlateShader::MsdfFont
464       Записывает в PixelShader значение TShaderMapRef<TSlateElementPS<ESlateShader::MsdfFont, false> >(ShaderMap)
465       Выходит из ближайшего цикла или switch — break;
470 Возвращает PixelShader
```

<a id="sym-1573672"></a>

## ChooseMaterialShaderTypes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 473 · function

```
bool ChooseMaterialShaderTypes(ESlateShader ShaderType,EShaderPlatform ShaderPlatform,bool bUseInstancing,FMaterialShaderTypes & OutShaderTypes)
```

AST · строки 473–536

```
475 Объявляет — const int32 SlateMaterialShaderMode = GetSlateMaterialShaderMode(ShaderPlatform);
476 Выбор ветви — switch (ESlateMaterialShaderMode(SlateMaterialShaderMode))
478   Ветка ESlateMaterialShaderMode::Static
479     Выбор ветви — switch (ShaderType)
481       Ветка ESlateShader::Default
482         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::Default>>()
483         Выходит из ближайшего цикла или switch — break;
484       Ветка ESlateShader::Border
485         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::Border>>()
486         Выходит из ближайшего цикла или switch — break;
487       Ветка ESlateShader::GrayscaleFont
488         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::GrayscaleFont>>()
489         Выходит из ближайшего цикла или switch — break;
490       Ветка ESlateShader::ColorFont
491         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::ColorFont>>()
492         Выходит из ближайшего цикла или switch — break;
493       Ветка ESlateShader::Custom
494         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::Custom>>()
495         Выходит из ближайшего цикла или switch — break;
496       Ветка ESlateShader::RoundedBox
497         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::RoundedBox>>()
498         Выходит из ближайшего цикла или switch — break;
499       Ветка ESlateShader::SdfFont
500         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::SdfFont>>()
501         Выходит из ближайшего цикла или switch — break;
502       Ветка ESlateShader::MsdfFont
503         Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::MsdfFont>>()
504         Выходит из ближайшего цикла или switch — break;
505       Ветка default
506         Возвращает false
508     Выходит из ближайшего цикла или switch — break;
509   Ветка ESlateMaterialShaderMode::Hybrid
510     Если (ShaderType == ESlateShader::Default)
512       Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::Default>>()
514     Иначе
516       Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::Dynamic>>()
518     Выходит из ближайшего цикла или switch — break;
519   Ветка ESlateMaterialShaderMode::Dynamic
520     Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderPS<ESlateShader::Dynamic>>()
521     Выходит из ближайшего цикла или switch — break;
522   Ветка default
523     Возвращает false
526 Если (bUseInstancing)
528   Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderVS<true>>()
530 Иначе
532   Вызывает OutShaderTypes.AddShaderType<TSlateMaterialShaderVS<false>>()
535 Возвращает true
```

<a id="sym-1573673"></a>

## GetRHIPrimitiveType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 538 · function

```
EPrimitiveType GetRHIPrimitiveType(ESlateDrawPrimitive SlateType)
```

AST · строки 538–548

```
540 Выбор ветви — switch(SlateType)
542   Ветка ESlateDrawPrimitive::LineList
543     Возвращает PT_LineList
544   Ветка ESlateDrawPrimitive::TriangleList
545   Ветка default
546     Возвращает PT_TriangleList
```

<a id="sym-1573674"></a>

## GetMaterialBlendState

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 550 · function

```
FRHIBlendState * GetMaterialBlendState(FSlateShaderResource * TextureMaskResource,const FMaterial * Material)
```

AST · строки 550–582

```
552 Если (TextureMaskResource && IsOpaqueOrMaskedBlendMode(*Material))
555   Возвращает TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
557 Иначе
559   Выбор ветви — switch (Material->GetBlendMode())
561     Ветка default
562     Ветка BLEND_Opaque
563       Возвращает TStaticBlendState<>::GetRHI()
564     Ветка BLEND_Masked
565       Возвращает TStaticBlendState<>::GetRHI()
566     Ветка BLEND_Translucent
567       Возвращает TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
568     Ветка BLEND_Additive
570       Возвращает TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
571     Ветка BLEND_Modulate
573       Возвращает TStaticBlendState<CW_RGB, BO_Add, BF_Zero, BF_SourceColor>::GetRHI()
574     Ветка BLEND_AlphaComposite
576       Возвращает TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
577     Ветка BLEND_AlphaHoldout
579       Возвращает TStaticBlendState<CW_RGBA, BO_Add, BF_Zero, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_InverseSourceAlpha>::GetRHI()
580   Операция — ;
```

<a id="sym-1573675"></a>

## BuildSlateElementsBuffers

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 586 · function

```
FSlateElementsBuffers BuildSlateElementsBuffers(FRDGBuilder & GraphBuilder,FSlateBatchData & BatchData)
```

AST · строки 586–630

```
588 Объявляет — FSlateElementsBuffers ElementsBuffers;
590 Если (BatchData.GetRenderBatches().IsEmpty())
592   Возвращает ElementsBuffers
596 Объявляет — const FSlateVertexArray& Data = BatchData.GetFinalVertexData();
598 Объявляет — FRDGBufferDesc BufferDesc;
599 Записывает в BufferDesc.Usage значение EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::Volatile
600 Записывает в BufferDesc.BytesPerElement значение sizeof(Data[0])
601 Записывает в BufferDesc.NumElements значение BatchData.GetMaxNumFinalVertices()
603 Если (BufferDesc.NumElements > 0)
605   Записывает в ElementsBuffers.VertexBuffer значение GraphBuilder.CreateBuffer(BufferDesc, TEXT("SlateElementsVertexBuffer"))
606   Вызывает GraphBuilder.QueueBufferUpload(ElementsBuffers.VertexBuffer, Data.GetData(), Data.Num() * BufferDesc.BytesPerElement, ERDGInitialDataFlags::NoCopy)
611 Объявляет — const FSlateIndexArray& Data = BatchData.GetFinalIndexData();
613 Объявляет — FRDGBufferDesc BufferDesc;
614 Записывает в BufferDesc.Usage значение EBufferUsageFlags::IndexBuffer | EBufferUsageFlags::Volatile
615 Записывает в BufferDesc.BytesPerElement значение sizeof(Data[0])
616 Записывает в BufferDesc.NumElements значение BatchData.GetMaxNumFinalIndices()
618 Если (BufferDesc.NumElements > 0)
620   Записывает в ElementsBuffers.IndexBuffer значение GraphBuilder.CreateBuffer(BufferDesc, TEXT("SlateElementIndexBuffer"))
621   Вызывает GraphBuilder.QueueBufferUpload(ElementsBuffers.IndexBuffer, Data.GetData(), Data.Num() * BufferDesc.BytesPerElement, ERDGInitialDataFlags::NoCopy)
625 Вызывает SET_DWORD_STAT(STAT_SlateNumLayers, BatchData.GetNumLayers())
626 Вызывает SET_DWORD_STAT(STAT_SlateNumBatches, BatchData.GetNumFinalBatches())
627 Вызывает SET_DWORD_STAT(STAT_SlateVertexCount, BatchData.GetFinalVertexData().Num())
629 Возвращает ElementsBuffers
```

<a id="sym-1573676"></a>

## SHADER_PARAMETER

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 635 · prototype

```
FSlateViewUniformParameters, SHADER_PARAMETER(FMatrix44f,ViewProjection)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1573677"></a>

## FSlateSceneViewAllocator::RDG_FRIEND_ALLOCATOR_FRIEND

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 659 · prototype

```
FSlateSceneViewAllocator::RDG_FRIEND_ALLOCATOR_FRIEND(FSlateSceneViewAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1713)

<a id="sym-1573678"></a>

## FSlateSceneViewAllocator::Create

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 661 · function

```
FSlateSceneViewAllocator * FSlateSceneViewAllocator::Create(FRDGBuilder & GraphBuilder,FSlateRHIResourceManager & ResourceManager,const FSlateSceneViewAllocateInputs & Inputs)
```

AST · строки 661–664

```
663 Возвращает GraphBuilder.AllocObject<FSlateSceneViewAllocator>(ResourceManager, Inputs)
```

<a id="sym-1573679"></a>

## FSlateSceneViewAllocator::GetViewUniformBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 666 · function

```
const TUniformBufferRef<FViewUniformShaderParameters> & FSlateSceneViewAllocator::GetViewUniformBuffer(const FSlateSceneView * View) const
```

Границы Ctags · строки 666–669

```
668 Возвращает UniformBuffers[(int32)View->FeatureLevel]
```

<a id="sym-1573680"></a>

## FSlateSceneViewAllocator::BeginAllocateSceneView

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 671 · function

```
const FSlateSceneView * FSlateSceneViewAllocator::BeginAllocateSceneView(FRDGBuilder & GraphBuilder,int32 SceneViewIndex)
```

AST · строки 671–687

```
673 Если (!SceneViews.IsValidIndex(SceneViewIndex))
675   Записывает в SceneViewIndex значение SceneViewWithNullSceneIndex
678 Объявляет — const FSlateSceneView& SceneView = SceneViews[SceneViewIndex];
679 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = SceneView.FeatureLevel;
681 Если (TUniformBufferRef<FViewUniformShaderParameters>& UniformBuffer = UniformBuffers[(int32)FeatureLevel]; !UniformBuffer)
683   Записывает в UniformBuffer значение CreateUniformBuffer(FeatureLevel, AllocateInputs)
686 Возвращает &SceneView
```

<a id="sym-1573681"></a>

## FSlateSceneViewAllocator::FSlateSceneViewAllocator

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 690 · function

```
FSlateSceneViewAllocator::FSlateSceneViewAllocator(FSlateRHIResourceManager & ResourceManager,const FSlateSceneViewAllocateInputs & Inputs)
```

AST · строки 690–704

```
691 Инициализирует — : SceneViewWithNullSceneIndex(ResourceManager.GetSceneCount()) , NumScenes(SceneViewWithNullSceneIndex + 1) , AllocateInputs(Inputs)
695 Вызывает SceneViews.SetNum(NumScenes)
696 Записывает в SceneViews.Last().FeatureLevel значение GMaxRHIFeatureLevel
698 Цикл — for (int32 Index = 0; Index < SceneViewWithNullSceneIndex; ++Index)
700   Объявляет — const FSceneInterface* Scene = ResourceManager.GetSceneAt(Index);
701   Записывает в SceneViews[Index].Scene значение Scene
702   Записывает в SceneViews[Index].FeatureLevel значение Scene->GetFeatureLevel()
```

<a id="sym-1573682"></a>

## FSlateSceneViewAllocator::CreateUniformBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 706 · function

```
TUniformBufferRef<FViewUniformShaderParameters> FSlateSceneViewAllocator::CreateUniformBuffer(ERHIFeatureLevel::Type FeatureLevel,const FSlateSceneViewAllocateInputs & Inputs)
```

AST · строки 706–756

```
708 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSlateSceneViewAllocator::CreateUniformBuffer)
710 Объявляет — static const FEngineShowFlags DefaultShowFlags(ESFIM_Game);
712 Объявляет — FIntRect ViewRect = Inputs.ViewRect;
715 Если (ViewRect.IsEmpty())
717   Записывает в ViewRect.Max значение Inputs.TextureExtent
720 Объявляет — FViewMatrices::FMinimalInitializer Initializer;
721 Записывает в Initializer.ProjectionMatrix значение FMatrix(Inputs.ViewProjectionMatrix)
722 Записывает в Initializer.ConstrainedViewRect значение ViewRect
724 Объявляет — const FViewMatrices ViewMatrices(Initializer);
726 Объявляет — const FSetupViewUniformParametersInputs SetupViewUniformParameterInputs = { .EngineShowFlags = &DefaultShowFlags , .UnscaledViewRect = ViewRect , .Time = Inputs.Time , .CursorPosition = Inputs.CursorPosition };
734 Объявляет — FViewUniformShaderParameters ViewUniformShaderParameters;
736 Вызывает SetupCommonViewUniformBufferParameters(ViewUniformShaderParameters, Inputs.TextureExtent, 1, ViewRect, ViewMatrices, ViewMatrices, SetupViewUniformParameterInputs)
739 Записывает в ViewUniformShaderParameters.ViewportScaleUI значение Inputs.ViewportScaleUI
742 Записывает в ViewUniformShaderParameters.CursorPosition значение Inputs.CursorPosition
745 Записывает в ViewUniformShaderParameters.BufferToSceneTextureScale значение FVector2f(1.0f, 1.0f)
747 Записывает в ViewUniformShaderParameters.MobilePreviewMode значение (FeatureLevel == ERHIFeatureLevel::ES3_1) && GMaxRHIFeatureLevel > ERHIFeatureLevel::ES3_1 ? 1.0f : 0.0f
749 Вызывает UpdateNoiseTextureParameters(ViewUniformShaderParameters)
751 Объявляет — VirtualTexture::FFeedbackShaderParams VirtualTextureFeedbackShaderParams;
752 Вызывает VirtualTexture::GetFeedbackShaderParams(VirtualTextureFeedbackShaderParams)
753 Вызывает VirtualTexture::UpdateViewUniformShaderParameters(VirtualTextureFeedbackShaderParams, ViewUniformShaderParameters)
755 Возвращает TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(ViewUniformShaderParameters, UniformBuffer_SingleFrame)
```

<a id="sym-1573683"></a>

## GetSlateClippingPipelineState

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 767 · function

```
bool GetSlateClippingPipelineState(const FSlateClippingOp * ClippingStateOp,FRHIDepthStencilState * & OutDepthStencilState,uint8 & OutStencilRef)
```

AST · строки 767–803

```
769 Если (ClippingStateOp && ClippingStateOp->Method == EClippingMethod::Stencil)
774   Записывает в OutDepthStencilState значение TStaticDepthStencilState< /*bEnableDepthWrite*/ false , /*DepthTest*/ CF_Always , /*bEnableFrontFaceStencil*/ true , /*FrontFaceStencilTest*/ CF_Equal , /*FrontFaceStencilFailStencilOp*/ SO_Keep , /*FrontFaceDepthFailStencilOp*/ SO_Keep , /*FrontFacePassStencilOp*/ SO_Keep , /*bEnableBackFaceStencil*/ true , /*BackFaceStencilTest*/ CF_Equal , /*BackFaceStencilFailStencilOp*/ SO_Keep , /*BackFaceDepthFailStencilOp*/ SO_Keep , /*BackFacePassStencilOp*/ SO_Keep , /*StencilReadMask*/ 0xFF , /*StencilWriteMask*/ 0xFF>::GetRHI()
794   Записывает в OutStencilRef значение ClippingStateOp->MaskingId + ClippingStateOp->Data_Stencil.Zones.Num()
795   Возвращает true
797 Иначе
799   Записывает в OutDepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
800   Записывает в OutStencilRef значение 0
801   Возвращает false
```

<a id="sym-1573684"></a>

## SetSlateClipping

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 805 · function

```
void SetSlateClipping(FRHICommandList & RHICmdList,const FSlateClippingOp * ClippingStateOp,FIntRect ViewportRect)
```

AST · строки 805–950

```
807 Вызывает check(RHICmdList.IsInsideRenderPass())
809 Если (ClippingStateOp)
811   Объявляет — const FVector2f ElementOffset = ClippingStateOp->Offset;
813   Объявляет — const auto ClampRectToViewport = [ElementOffset, ViewportRect] (FSlateRect ScissorRect) { ScissorRect.Left = FMath::Clamp(ScissorRect.Left + ElementOffset.X, (float)ViewportRect.Min.X, (float)ViewportRect.Max.X); ScissorRect.Top = FMath::Clamp(ScissorRect.Top + ElementOffset.Y, (float)ViewportRect.Min.Y, (float)ViewportRect.Max.Y); ScissorRect.Right = FMath::Clamp(ScissorRect.Right + ElementOffset.X, ScissorRect.Left, (float)ViewportRect.Max.X); ScissorRect.Bottom = FMath::Clamp(ScissorRect.Bottom + ElementOffset.Y, ScissorRect.Top, (float)ViewportRect.Max.Y); return ScissorRect; };
822   Если (ClippingStateOp->Method == EClippingMethod::Scissor)
824     Объявляет — const FSlateRect ScissorRect = ClampRectToViewport(ClippingStateOp->Data_Scissor.Rect);
825     Вызывает RHICmdList.SetScissorRect(true, ScissorRect.Left, ScissorRect.Top, ScissorRect.Right, ScissorRect.Bottom)
827   Иначе
829     Вызывает check(ClippingStateOp->Method == EClippingMethod::Stencil)
831     Объявляет — const TConstArrayView<FSlateClippingZone> Zones = ClippingStateOp->Data_Stencil.Zones;
832     Вызывает check(Zones.Num() > 0)
839     Объявляет — const FSlateRect ScissorRect = ClampRectToViewport(Zones.Last().GetBoundingBox().Round());
840     Вызывает RHICmdList.SetScissorRect(true, ScissorRect.Left, ScissorRect.Top, ScissorRect.Right, ScissorRect.Bottom)
842     Объявляет — const uint8 MaskingId = ClippingStateOp->MaskingId;
844     Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIShaderPlatform);
845     Объявляет — TShaderMapRef<FSlateMaskingVS> VertexShader(ShaderMap);
846     Объявляет — TShaderMapRef<FSlateMaskingPS> PixelShader(ShaderMap);
849     Объявляет — FGraphicsPipelineStateInitializer WriteMaskPSOInit;
850     Вызывает RHICmdList.ApplyCachedRenderTargets(WriteMaskPSOInit)
851     Записывает в WriteMaskPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
852     Записывает в WriteMaskPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
853     Записывает в WriteMaskPSOInit.DepthStencilState значение TStaticDepthStencilState< /*bEnableDepthWrite*/ false , /*DepthTest*/ CF_Always , /*bEnableFrontFaceStencil*/ true , /*FrontFaceStencilTest*/ CF_Always , /*FrontFaceStencilFailStencilOp*/ SO_Keep , /*FrontFaceDepthFailStencilOp*/ SO_Keep , /*FrontFacePassStencilOp*/ SO_Replace , /*bEnableBackFaceStencil*/ true , /*BackFaceStencilTest*/ CF_Always , /*BackFaceStencilFailStencilOp*/ SO_Keep , /*BackFaceDepthFailStencilOp*/ SO_Keep , /*BackFacePassStencilOp*/ SO_Replace , /*StencilReadMask*/ 0xFF , /*StencilWriteMask*/ 0xFF>::GetRHI()
870     Записывает в WriteMaskPSOInit.BoundShaderState.VertexDeclarationRHI значение GSlateMaskingVertexDeclaration.VertexDeclarationRHI
871     Записывает в WriteMaskPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
872     Записывает в WriteMaskPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
873     Записывает в WriteMaskPSOInit.PrimitiveType значение PT_TriangleStrip
876     Вызывает SetGraphicsPipelineState(RHICmdList, WriteMaskPSOInit, MaskingId + 1)
879     Объявляет — const FVector2f A ( 2.0f / ViewportRect.Width(), 2.0f / -ViewportRect.Height() );
885     Объявляет — const FVector2f B ( (ViewportRect.Min.X + ViewportRect.Max.X) / -ViewportRect.Width(), (ViewportRect.Min.Y + ViewportRect.Max.Y) / ViewportRect.Height() );
891     Объявляет — const auto TransformVertex = [A, B, ElementOffset](FVector2f P) { return FVector2f((P.X + ElementOffset.X) * A.X + B.X, (P.Y + ElementOffset.Y) * A.Y + B.Y); };
896     Объявляет — const auto SetMaskingParameters = [VertexShader, TransformVertex] (FRHIBatchedShaderParameters& BatchedParameters, const FSlateClippingZone& Zone) { FSlateMaskingVS::FParameters Parameters; Parameters.MaskRectPacked[0] = FVector4f(TransformVertex(Zone.TopLeft), TransformVertex(Zone.TopRight)); Parameters.MaskRectPacked[1] = FVector4f(TransformVertex(Zone.BottomLeft), TransformVertex(Zone.BottomRight)); SetShaderParameters(BatchedParameters, VertexShader, Parameters); };
905     Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
906     Вызывает SetMaskingParameters(BatchedParameters, Zones[0])
907     Вызывает RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters)
908     Вызывает RHICmdList.SetStreamSource(0, GSlateStencilClipVertexBuffer.VertexBufferRHI, 0)
909     Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
916     Записывает в WriteMaskPSOInit.DepthStencilState значение TStaticDepthStencilState< /*bEnableDepthWrite*/ false , /*DepthTest*/ CF_Always , /*bEnableFrontFaceStencil*/ true , /*FrontFaceStencilTest*/ CF_Always , /*FrontFaceStencilFailStencilOp*/ SO_Keep , /*FrontFaceDepthFailStencilOp*/ SO_Keep , /*FrontFacePassStencilOp*/ SO_SaturatedIncrement , /*bEnableBackFaceStencil*/ true , /*BackFaceStencilTest*/ CF_Always , /*BackFaceStencilFailStencilOp*/ SO_Keep , /*BackFaceDepthFailStencilOp*/ SO_Keep , /*BackFacePassStencilOp*/ SO_SaturatedIncrement , /*StencilReadMask*/ 0xFF , /*StencilWriteMask*/ 0xFF>::GetRHI()
933     Вызывает SetGraphicsPipelineState(RHICmdList, WriteMaskPSOInit, 0)
936     Цикл — for (int32 MaskIndex = 1; MaskIndex < Zones.Num(); MaskIndex++)
938       Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
939       Вызывает SetMaskingParameters(BatchedParameters, Zones[MaskIndex])
940       Вызывает RHICmdList.SetBatchedShaderParameters(VertexShader.GetVertexShader(), BatchedParameters)
941       Вызывает RHICmdList.SetStreamSource(0, GSlateStencilClipVertexBuffer.VertexBufferRHI, 0)
942       Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
946 Иначе
948   Вызывает RHICmdList.SetScissorRect(false, 0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-1573685"></a>

## SetSlateClipping::__anonea74303f0102

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 814 · function

```
SetSlateClipping::__anonea74303f0102(FSlateRect ScissorRect)
```

Лямбда AST · строки 814–820

```
813 Захват лямбды — [ElementOffset, ViewportRect]
815 Записывает в ScissorRect.Left значение FMath::Clamp(ScissorRect.Left + ElementOffset.X, (float)ViewportRect.Min.X, (float)ViewportRect.Max.X)
816 Записывает в ScissorRect.Top значение FMath::Clamp(ScissorRect.Top + ElementOffset.Y, (float)ViewportRect.Min.Y, (float)ViewportRect.Max.Y)
817 Записывает в ScissorRect.Right значение FMath::Clamp(ScissorRect.Right + ElementOffset.X, ScissorRect.Left, (float)ViewportRect.Max.X)
818 Записывает в ScissorRect.Bottom значение FMath::Clamp(ScissorRect.Bottom + ElementOffset.Y, ScissorRect.Top, (float)ViewportRect.Max.Y)
819 Возвращает ScissorRect
```

<a id="sym-1573686"></a>

## SetSlateClipping::__anonea74303f0202

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 892 · function

```
SetSlateClipping::__anonea74303f0202(FVector2f P)
```

Лямбда AST · строки 892–894

```
891 Захват лямбды — [A, B, ElementOffset]
893 Возвращает FVector2f((P.X + ElementOffset.X) * A.X + B.X, (P.Y + ElementOffset.Y) * A.Y + B.Y)
```

<a id="sym-1573687"></a>

## SetSlateClipping::__anonea74303f0302

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 897 · function

```
SetSlateClipping::__anonea74303f0302(FRHIBatchedShaderParameters& BatchedParameters, const FSlateClippingZone& Zone)
```

Лямбда AST · строки 897–902

```
896 Захват лямбды — [VertexShader, TransformVertex]
898 Объявляет — FSlateMaskingVS::FParameters Parameters;
899 Записывает в Parameters.MaskRectPacked[0] значение FVector4f(TransformVertex(Zone.TopLeft), TransformVertex(Zone.TopRight))
900 Записывает в Parameters.MaskRectPacked[1] значение FVector4f(TransformVertex(Zone.BottomLeft), TransformVertex(Zone.BottomRight))
901 Вызывает SetShaderParameters(BatchedParameters, VertexShader, Parameters)
```

<a id="sym-1573688"></a>

## CreateSlateClipping

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 967 · function

```
const FSlateClippingOp * CreateSlateClipping(FRDGBuilder & GraphBuilder,const FVector2f ElementsOffset,const FSlateClippingState * ClippingState,FSlateClippingCreateContext & Context)
```

AST · строки 967–1003

```
969 Записывает в Context.StencilAction значение ESlateClippingStencilAction::None
971 Если (ClippingState)
973   Если (ClippingState->GetClippingMethod() == EClippingMethod::Scissor)
975     Операция — Context.NumScissors++
977     Объявляет — const FSlateClippingZone& ScissorRect = ClippingState->ScissorRect.GetValue();
979     Возвращает FSlateClippingOp::Scissor(GraphBuilder, ElementsOffset, FSlateRect(ScissorRect.TopLeft.X, ScissorRect.TopLeft.Y, ScissorRect.BottomRight.X, ScissorRect.BottomRight.Y))
981   Иначе
983     Операция — Context.NumStencils++
985     Объявляет — TConstArrayView<FSlateClippingZone> StencilQuads = ClippingState->StencilQuads;
986     Вызывает check(StencilQuads.Num() > 0)
989     Если (Context.MaskingId + StencilQuads.Num() > 255)
991       Записывает в Context.MaskingId значение 0
995     Записывает в Context.StencilAction значение Context.MaskingId == 0 ? ESlateClippingStencilAction::Clear : ESlateClippingStencilAction::Write
997     Объявляет — const FSlateClippingOp* Op = FSlateClippingOp::Stencil(GraphBuilder, ElementsOffset, StencilQuads, Context.MaskingId);
998     Обновляет Context.MaskingId операцией += с StencilQuads.Num()
999     Возвращает Op
1002 Возвращает nullptr
```

<a id="sym-1573689"></a>

## GetSlateRenderBatchType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1015 · function

```
ESlateRenderBatchType GetSlateRenderBatchType(const FSlateRenderBatch & DrawBatch)
```

AST · строки 1015–1028

```
1017 Если (DrawBatch.CustomDrawer != nullptr)
1019   Возвращает ESlateRenderBatchType::CustomDrawer
1022 Если (DrawBatch.ShaderType == ESlateShader::PostProcess)
1024   Возвращает ESlateRenderBatchType::PostProcess
1027 Возвращает ESlateRenderBatchType::Primitive
```

<a id="sym-1573690"></a>

## FSlateDrawShaderBindings::FSlateDrawShaderBindings

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1032 · function

```
FSlateDrawShaderBindings::FSlateDrawShaderBindings(const TShaderRef<FShader> & InShader,const FMeshDrawShaderBindingsLayout & InLayout,uint8 * InData)
```

AST · строки 1032–1035

```
1033 Инициализирует — : FMeshDrawSingleShaderBindings(InLayout, InData) , Shader(InShader)
1035 Пустое тело функции.
```

<a id="sym-1573691"></a>

## FSlateDrawShaderBindings::Create

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1038 · function

```
FSlateDrawShaderBindings * FSlateDrawShaderBindings::Create(FRDGBuilder & GraphBuilder,const TShaderRef<FShader> & Shader)
```

AST · строки 1038–1045

```
1040 Объявляет — const FMeshDrawShaderBindingsLayout Layout(Shader);
1041 Объявляет — const uint32 DataSize = Layout.GetDataSizeBytes();
1042 Объявляет — uint8* Data = (uint8*)GraphBuilder.Alloc(DataSize);
1043 Вызывает FMemory::Memzero(Data, DataSize)
1044 Возвращает new (GraphBuilder.Alloc(sizeof(FSlateDrawShaderBindings))) FSlateDrawShaderBindings(Shader, Layout, Data)
```

<a id="sym-1573692"></a>

## FSlateDrawShaderBindings::SetOnCommandList

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1047 · function

```
void FSlateDrawShaderBindings::SetOnCommandList(FRHICommandList & RHICmdList) const
```

AST · строки 1047–1052

```
1049 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
1050 Вызывает FReadOnlyMeshDrawSingleShaderBindings::SetShaderBindings(BatchedParameters, FReadOnlyMeshDrawSingleShaderBindings(*this))
1051 Вызывает RHICmdList.SetBatchedShaderParameters(Shader.GetGraphicsShader(), BatchedParameters)
```

<a id="sym-1573693"></a>

## CreateSlateRenderBatchOp

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1094 · function

```
FSlateRenderBatchOp * CreateSlateRenderBatchOp(FRDGBuilder & GraphBuilder,const FSlateRenderBatchCreateInputs & Inputs,const FSlateRenderBatch * RenderBatch,const FSlateClippingOp * ClippingStateOp)
```

AST с фрагментами · строки 1094–1344

```
1100 Объявляет — const FSlateShaderResource* ShaderResource = RenderBatch->ShaderResource;
1101 Объявляет — const ESlateBatchDrawFlag DrawFlags = RenderBatch->DrawFlags;
1102 Объявляет — const ESlateDrawEffect DrawEffects = RenderBatch->DrawEffects;
1103 Объявляет — const ESlateShader ShaderType = RenderBatch->ShaderType;
1104 Объявляет — const FShaderParams& ShaderParams = RenderBatch->ShaderParams;
1106 Вызывает check(ShaderResource == nullptr || !ShaderResource->Debug_IsDestroyed())
1107 Объявляет — const ESlateShaderResource::Type ResourceType = ShaderResource ? ShaderResource->GetType() : ESlateShaderResource::Invalid;
1109 Объявляет — const bool bUseInstancing = RenderBatch->InstanceCount > 0 && RenderBatch->InstanceData != nullptr;
1111 Объявляет — const float FinalGamma = EnumHasAnyFlags(DrawFlags, ESlateBatchDrawFlag::ReverseGamma) ? (1.0f / Inputs.EngineGamma) : EnumHasAnyFlags(DrawFlags, ESlateBatchDrawFlag::NoGamma) ? 1.0f : Inputs.DisplayGamma;
1112 Объявляет — const float FinalContrast = EnumHasAnyFlags(DrawFlags, ESlateBatchDrawFlag::NoGamma) ? 1 : Inputs.DisplayContrast;
1114 Объявляет — FRHIBlendState* BlendState = nullptr;
1115 Объявляет — FSlateDrawShaderBindings* PixelBindings = nullptr;
1116 Объявляет — FSlateDrawShaderBindings* VertexBindings = nullptr;
1118 Ветка препроцессора — #if WITH_SLATE_DRAW_EVENTS
1119   Объявляет — const FString* MaterialName = nullptr;
1122 Если (ResourceType == ESlateShaderResource::Material)
1125   Если (!GEngine)
1127     Возвращает nullptr
1130   Объявляет — FSlateMaterialResource* MaterialShaderResource = (FSlateMaterialResource*)ShaderResource;
1131   Вызывает MaterialShaderResource->CheckForStaleResources()
1133   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MaterialShaderResource->GetRenderProxy();
1135   Если (!MaterialRenderProxy)
1137     Возвращает nullptr
1140   Объявляет — const FSlateSceneView* SceneView = Inputs.SceneViewAllocator->BeginAllocateSceneView(GraphBuilder, RenderBatch->SceneIndex);
1141   Объявляет — const ERHIFeatureLevel::Type SceneFeatureLevel = SceneView->FeatureLevel;
1142   Объявляет — const EShaderPlatform SceneShaderPlatform = GetFeatureLevelShaderPlatform(SceneFeatureLevel);
1143   Объявляет — const FSceneInterface* Scene = SceneView->Scene;
1144   Объявляет — const TUniformBufferRef<FViewUniformShaderParameters>& ViewUniformBuffer = Inputs.SceneViewAllocator->GetViewUniformBuffer(SceneView);
1146   Объявляет — TShaderRef<FSlateMaterialShaderVS> VertexShader;
1147   Объявляет — TShaderRef<FSlateMaterialShaderPS> PixelShader;
1149   Объявляет — FMaterialShaderTypes ShaderTypesToGet;
1150   Если (!ChooseMaterialShaderTypes(ShaderType, SceneShaderPlatform, bUseInstancing, ShaderTypesToGet))
1152     Вызывает checkf(false, TEXT("Unsupported Slate shader type for use with materials"))
1153     Возвращает nullptr
1155   Объявляет — const FMaterial* EffectiveMaterial = nullptr;
1157   Цикл с условием — while (MaterialRenderProxy)
1159     Объявляет — const FMaterial* Material = MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(GraphBuilder.RHICmdList, SceneFeatureLevel);
1160     Объявляет — FMaterialShaders Shaders;
1161     Если (Material && Material->TryGetShaders(ShaderTypesToGet, nullptr, Shaders))
1163       Записывает в EffectiveMaterial значение Material
1164       Вызывает Shaders.TryGetVertexShader(VertexShader)
1165       Вызывает Shaders.TryGetPixelShader(PixelShader)
1166       Выходит из ближайшего цикла или switch — break;
1169     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(SceneFeatureLevel)
1172   Если (!VertexShader.IsValid() || !PixelShader.IsValid())
1174     Возвращает nullptr
1177   Ветка препроцессора — #if WITH_SLATE_DRAW_EVENTS
1178     Записывает в MaterialName значение &MaterialRenderProxy->GetMaterialName()
1181   Записывает в VertexBindings значение FSlateDrawShaderBindings::Create(GraphBuilder, VertexShader)
1182   Вызывает VertexShader->SetMaterialShaderParameters(*VertexBindings, Scene, ViewUniformBuffer, MaterialRenderProxy, EffectiveMaterial)
1184   Объявляет — const bool bDrawDisabled = EnumHasAllFlags(RenderBatch->DrawEffects, ESlateDrawEffect::DisabledEffect);
1186   Записывает в PixelBindings значение FSlateDrawShaderBindings::Create(GraphBuilder, PixelShader)
1187   Вызывает PixelShader->SetMaterialShaderParameters(*PixelBindings, Scene, ViewUniformBuffer, MaterialRenderProxy, EffectiveMaterial, ShaderParams)
1188   Вызывает PixelShader->SetDisplayGammaAndContrast(*PixelBindings, FinalGamma, FinalContrast)
1189   Вызывает PixelShader->SetDrawFlags(*PixelBindings, ShaderType, bDrawDisabled)
1191   Объявляет — auto* MaskResource = static_cast<TSlateTexture<FTextureRHIRef>*>(MaterialShaderResource->GetTextureMaskResource());
1193   Если (MaskResource)
1195     Вызывает PixelShader->SetAdditionalTexture(*PixelBindings, MaskResource->GetTypedResource(), TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI())
1197   Иначе
1199     Вызывает PixelShader->SetAdditionalTexture(*PixelBindings, GBlackTexture->TextureRHI, TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI())
1202   Записывает в BlendState значение GetMaterialBlendState(MaskResource, EffectiveMaterial)
1204 Иначе
1206   Вызывает check(!bUseInstancing)
1208   Объявляет — TShaderRef<FSlateElementPS> PixelShader;
1210   Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
1211     Объявляет — TShaderRef<FSlateDebugBatchingPS> BatchingPixelShader;
1212     Если (CVarShowSlateBatching.GetValueOnRenderThread() != 0)
1214       Записывает в BatchingPixelShader значение TShaderMapRef<FSlateDebugBatchingPS>(Inputs.ShaderMap)
1215       Записывает в PixelShader значение BatchingPixelShader
1217     Фрагмент с неоднозначным синтаксисом — else
1220   Объявляет — bool bIsVirtualTexture = false;
1224   Объявляет — bool bUseTextureGrayscale = false;
1226   Если (ShaderResource != nullptr && ResourceType == ESlateShaderResource::TextureObject)
1228     Объявляет — FSlateBaseUTextureResource* TextureObjectResource = const_cast<FSlateBaseUTextureResource*>(static_cast<const FSlateBaseUTextureResource*>(ShaderResource));
1230     Если (UTexture* TextureObj = TextureObjectResource->GetTextureObject())
1232       Записывает в bIsVirtualTexture значение TextureObj->IsCurrentlyVirtualTextured()
1234       Если (TextureObj->CompressionSettings == TC_Alpha)
1236         Записывает в bUseTextureGrayscale значение true
1241   Записывает в PixelShader значение GetTexturePixelShader(Inputs.ShaderMap, ShaderType, DrawEffects, bUseTextureGrayscale, bIsVirtualTexture)
1244   Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
1245     Если (BatchingPixelShader.IsValid())
1247       Записывает в BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI()
1249     Иначе
1249       Если (CVarShowSlateOverdraw.GetValueOnRenderThread() != 0)
1251         Записывает в BlendState значение TStaticBlendState<CW_RGB, BO_Add, BF_One, BF_One, BO_Add, BF_Zero, BF_InverseSourceAlpha>::GetRHI()
1253     Фрагмент с неоднозначным синтаксисом — else
1256   Записывает в BlendState значение EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::NoBlending) ? TStaticBlendState<>::GetRHI() : (EnumHasAllFlags(DrawFlags, ESlateBatchDrawFlag::PreMultipliedAlpha) ? TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI() : TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI())
1265   Объявляет — FRHISamplerState* SamplerState = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
1266   Объявляет — FRHITexture* TextureRHI = GWhiteTexture->TextureRHI;
1267   Объявляет — bool bIsVirtualTexture = false;
1268   Объявляет — FTextureResource* TextureResource = nullptr;
1270   Если (ShaderResource)
1272     Объявляет — ETextureSamplerFilter Filter = ETextureSamplerFilter::Bilinear;
1274     Если (ResourceType == ESlateShaderResource::TextureObject)
1276       Объявляет — FSlateBaseUTextureResource* TextureObjectResource = (FSlateBaseUTextureResource*)ShaderResource;
1277       Если (UTexture* TextureObj = TextureObjectResource->GetTextureObject())
1279         Вызывает TextureObjectResource->CheckForStaleResources()
1281         Записывает в TextureRHI значение TextureObjectResource->AccessRHIResource()
1286         Если (TextureRHI == nullptr)
1290           Записывает в TextureRHI значение GTransparentBlackTexture->TextureRHI
1293         Записывает в TextureResource значение TextureObj->GetResource()
1295         Записывает в Filter значение GetSamplerFilter(Inputs.TextureLODGroups, TextureObj)
1296         Записывает в bIsVirtualTexture значение TextureObj->IsCurrentlyVirtualTextured()
1299     Иначе
1301       Объявляет — FRHITexture* NativeTextureRHI = ((TSlateTexture<FTextureRHIRef>*)ShaderResource)->GetTypedResource();
1303       Записывает в TextureRHI значение NativeTextureRHI ? NativeTextureRHI : (FRHITexture*)GWhiteTexture->TextureRHI
1306     Записывает в SamplerState значение GetSamplerState(DrawFlags, Filter)
1309   Записывает в PixelBindings значение FSlateDrawShaderBindings::Create(GraphBuilder, PixelShader)
1311   Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
1312     Если (BatchingPixelShader.IsValid())
1314       Вызывает BatchingPixelShader->SetBatchColor(*PixelBindings, Inputs.BatchColor)
1318   Если (bIsVirtualTexture && TextureResource != nullptr)
1320     Вызывает PixelShader->SetVirtualTextureParameters(*PixelBindings, static_cast<FVirtualTexture2DResource*>(TextureResource))
1322   Иначе
1324     Вызывает PixelShader->SetTexture(*PixelBindings, TextureRHI, SamplerState)
1327   Вызывает PixelShader->SetShaderParams(*PixelBindings, ShaderParams)
1328   Вызывает PixelShader->SetDisplayGammaAndInvertAlphaAndContrast(*PixelBindings, FinalGamma, EnumHasAllFlags(DrawEffects, ESlateDrawEffect::InvertAlpha) ? 1.0f : 0.0f, FinalContrast)
1331 Объявляет — FSlateRenderBatchOp* RenderBatchOp = GraphBuilder.AllocPOD<FSlateRenderBatchOp>();
1332 Записывает в RenderBatchOp->RenderBatch значение RenderBatch
1333 Записывает в RenderBatchOp->ClippingStateOp значение ClippingStateOp
1334 Записывает в RenderBatchOp->ShaderResourceType значение ResourceType
1335 Записывает в RenderBatchOp->VertexBindings значение VertexBindings
1336 Записывает в RenderBatchOp->PixelBindings значение PixelBindings
1337 Записывает в RenderBatchOp->InstanceBuffer значение bUseInstancing ? RenderBatch->InstanceData->GetRHI() : nullptr
1338 Записывает в RenderBatchOp->BlendState значение BlendState
1339 Записывает в RenderBatchOp->Next значение nullptr
1340 Ветка препроцессора — #if WITH_SLATE_DRAW_EVENTS
1341   Записывает в RenderBatchOp->MaterialName значение MaterialName
1343 Возвращает RenderBatchOp
```

<a id="sym-1573694"></a>

## DrawSlateRenderBatch

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1354 · function

```
void DrawSlateRenderBatch(FRHICommandList & RHICmdList,FSlateRenderBatchDrawState & State,const FSlateRenderBatchDrawInputs & Inputs,const FSlateRenderBatchOp & RenderBatchOp)
```

AST · строки 1354–1485

```
1360 Объявляет — const FSlateClippingOp* ClippingStateOp = RenderBatchOp.ClippingStateOp;
1361 Объявляет — const FSlateRenderBatch& RenderBatch = *RenderBatchOp.RenderBatch;
1363 Если (State.LastClippingOp != ClippingStateOp)
1365   Вызывает GetSlateClippingPipelineState(ClippingStateOp, State.GraphicsPSOInit.DepthStencilState, State.StencilRef)
1366   Вызывает SetSlateClipping(RHICmdList, ClippingStateOp, Inputs.ElementsViewRect)
1367   Записывает в State.LastClippingOp значение ClippingStateOp
1370 Объявляет — FRHIBuffer* ElementsVertexBuffer = Inputs.ElementsBuffers.VertexBuffer->GetRHI();
1371 Объявляет — FRHIBuffer* ElementsIndexBuffer = Inputs.ElementsBuffers.IndexBuffer->GetRHI();
1373 Записывает в State.GraphicsPSOInit.BlendState значение RenderBatchOp.BlendState
1375 Если (EnumHasAllFlags(RenderBatch.DrawFlags, ESlateBatchDrawFlag::Wireframe))
1377   Записывает в State.GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Wireframe>::GetRHI()
1379 Иначе
1381   Записывает в State.GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid>::GetRHI()
1384 Вызывает check(RenderBatch.NumIndices > 0)
1385 Объявляет — const uint32 PrimitiveCount = RenderBatch.DrawPrimitiveType == ESlateDrawPrimitive::LineList ? RenderBatch.NumIndices / 2 : RenderBatch.NumIndices / 3;
1387 Записывает в State.GraphicsPSOInit.StatePrecachePSOHash значение 0
1388 Если (RenderBatchOp.ShaderResourceType == ESlateShaderResource::Material)
1390   Вызывает SLATE_DRAW_EVENTF(RHICmdList, MaterialBatch, TEXT("Slate Material: %s"), *RenderBatchOp.MaterialName)
1392   Записывает в State.GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение RenderBatchOp.InstanceBuffer ? GSlateInstancedVertexDeclaration.VertexDeclarationRHI : GSlateVertexDeclaration.VertexDeclarationRHI
1393   Объявляет — const bool bIsRequired = false;
1394   Записывает в State.GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение RenderBatchOp.VertexBindings->Shader.GetVertexShader(bIsRequired)
1395   Записывает в State.GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение RenderBatchOp.PixelBindings->Shader.GetPixelShader(bIsRequired)
1396   Записывает в State.GraphicsPSOInit.PrimitiveType значение GetRHIPrimitiveType(RenderBatch.DrawPrimitiveType)
1398   Если (!State.GraphicsPSOInit.BoundShaderState.VertexShaderRHI || !State.GraphicsPSOInit.BoundShaderState.PixelShaderRHI)
1400     Объявляет — static bool bLoggedOnce = false;
1401     Вызывает UE_CLOGF(!bLoggedOnce, LogSlate, Error, "Unable to create shaders to render a Slate material")
1402     Записывает в bLoggedOnce значение true
1403     Завершает вызов без значения
1406   Если (UPSOPrecacheSettingsManager::GetSettings().bSkipSlateMaterialDrawOnPSOTooLate && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
1409     Записывает в State.GraphicsPSOInit.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(State.GraphicsPSOInit)
1410     Объявляет — FGraphEventRef CompletionEvent;
1411     Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
1412     Объявляет — EPSOPrecacheResult PSOPrecacheResult = PipelineStateCache::CheckPipelineStateInCache(State.GraphicsPSOInit, CompletionEvent, PSOPrecacheRequestID);
1413     Если (PSOPrecacheResult == EPSOPrecacheResult::Active)
1415       Вызывает PipelineStateCache::BoostPrecachePriority(EPSOPrecachePriority::Highest, PSOPrecacheRequestID)
1416       Завершает вызов без значения
1420   Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
1421     Если (PSOCollectorStats::IsFullPrecachingValidationEnabled() && UPSOPrecacheSettingsManager::GetSettings().bSlateMaterials)
1423       Объявляет — static const int32 MaterialPSOCollectorIndex = FPSOCollectorCreateManager::GetIndex(GetFeatureLevelShadingPath(GMaxRHIFeatureLevel), SlateMaterialPSOCollectorName);
1425       Вызывает PSOCollectorStats::CheckFullPipelineStateInCache(State.GraphicsPSOInit, EPSOPrecacheResult::Unknown, (const FMaterial*)nullptr, nullptr, nullptr, MaterialPSOCollectorIndex)
1429   Вызывает SetGraphicsPipelineState(RHICmdList, State.GraphicsPSOInit, State.StencilRef)
1431   Вызывает RenderBatchOp.VertexBindings->SetOnCommandList(RHICmdList)
1432   Вызывает RenderBatchOp.PixelBindings->SetOnCommandList(RHICmdList)
1434   Вызывает RHICmdList.SetStreamSource(0, ElementsVertexBuffer, RenderBatch.VertexOffset * sizeof(FSlateVertex))
1436   Если (RenderBatchOp.InstanceBuffer)
1438     Вызывает RHICmdList.SetStreamSource(1, RenderBatchOp.InstanceBuffer, RenderBatch.InstanceOffset * sizeof(FSlateInstanceBufferData::ElementType))
1439     Вызывает RHICmdList.DrawIndexedPrimitive(ElementsIndexBuffer, 0, 0, RenderBatch.NumVertices, RenderBatch.IndexOffset, PrimitiveCount, RenderBatch.InstanceCount)
1441   Иначе
1443     Вызывает RHICmdList.SetStreamSource(1, nullptr, 0)
1444     Вызывает RHICmdList.DrawIndexedPrimitive(ElementsIndexBuffer, 0, 0, RenderBatch.NumVertices, RenderBatch.IndexOffset, PrimitiveCount, 1)
1447 Иначе
1449   Если (EnumHasAllFlags(RenderBatch.DrawFlags, ESlateBatchDrawFlag::Wireframe) || Inputs.bWireframe)
1451     Записывает в State.GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Wireframe>::GetRHI()
1453     Если (Inputs.bWireframe)
1455       Записывает в State.GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
1458   Иначе
1460     Записывает в State.GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid>::GetRHI()
1463   Объявляет — TShaderMapRef<FSlateElementVS> GlobalVertexShader(Inputs.ShaderMap);
1465   Записывает в State.GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSlateVertexDeclaration.VertexDeclarationRHI
1466   Записывает в State.GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение GlobalVertexShader.GetVertexShader()
1467   Записывает в State.GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение RenderBatchOp.PixelBindings->Shader.GetPixelShader()
1468   Записывает в State.GraphicsPSOInit.PrimitiveType значение GetRHIPrimitiveType(RenderBatch.DrawPrimitiveType)
1470   Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
1471     Если (PSOCollectorStats::IsFullPrecachingValidationEnabled() && UPSOPrecacheSettingsManager::GetSettings().GlobalShaderMode > 0)
1473       Объявляет — static const int32 GlobalPSOCollectorIndex = FGlobalPSOCollectorManager::GetIndex(SlateGlobalPSOCollectorName);
1474       Вызывает PSOCollectorStats::CheckGlobalGraphicsPipelineStateInCache(State.GraphicsPSOInit, GlobalPSOCollectorIndex)
1478   Вызывает SetGraphicsPipelineState(RHICmdList, State.GraphicsPSOInit, State.StencilRef)
1480   Вызывает RenderBatchOp.PixelBindings->SetOnCommandList(RHICmdList)
1482   Вызывает RHICmdList.SetStreamSource(0, ElementsVertexBuffer, RenderBatch.VertexOffset * sizeof(FSlateVertex))
1483   Вызывает RHICmdList.DrawIndexedPrimitive(ElementsIndexBuffer, 0, 0, RenderBatch.NumVertices, RenderBatch.IndexOffset, PrimitiveCount, RenderBatch.InstanceCount)
```

<a id="sym-1573695"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1488 · function

```
FSlateRenderBatchParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FSceneTextureExtractsParameters,SceneTextures)
```

Границы Ctags с фрагментами · строки 1488–1806

```
1503 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddSlateDrawElements)
1505 Объявляет — const FIntPoint ElementsTextureExtent = Inputs.ElementsTexture->Desc.Extent;
1506 Объявляет — const FScreenPassTexture ElementsTexture(Inputs.ElementsTexture);
1508 Объявляет — const float EngineGamma = GEngine ? GEngine->GetDisplayGamma() : 2.2f;
1509 Объявляет — const float DisplayGamma = Inputs.bAllowGammaCorrection && !Inputs.bElementsTextureIsHDRDisplay ? EngineGamma : 1.0f;
1511 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIShaderPlatform);
1513 Объявляет — FSlateRHIResourceManager& ResourceManager = RenderingPolicy.GetResourceManagerRHI();
1515 Объявляет — const FSlateSceneViewAllocateInputs SceneViewAllocateInputs = { .TextureExtent = ElementsTextureExtent , .ViewRect = Inputs.SceneViewRect , .ViewProjectionMatrix = Inputs.ElementsMatrix , .CursorPosition = Inputs.CursorPosition , .Time = Inputs.Time , .ViewportScaleUI = Inputs.ViewportScaleUI };
1525 Объявляет — FSlateSceneViewAllocator* SceneViewAllocator = FSlateSceneViewAllocator::Create(GraphBuilder, ResourceManager, SceneViewAllocateInputs);
1527 Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
1528   Объявляет — FRandomStream BatchColors(1337);
1531 Объявляет — FSlateRenderBatchCreateInputs RenderBatchCreateInputs { .ShaderMap = ShaderMap , .SceneViewAllocator = SceneViewAllocator , .TextureLODGroups = GetTextureLODGroups() , .DisplayGamma = DisplayGamma , .DisplayContrast = GSlateContrast , .EngineGamma = EngineGamma #if WITH_SLATE_VISUALIZERS , .BatchColor = FLinearColor(BatchColors.GetUnitVector()) #endif };
1545 Объявляет — FSlateRenderBatchDrawInputs* RenderBatchDrawInputs = GraphBuilder.AllocPOD<FSlateRenderBatchDrawInputs>();
1547 Записывает в *RenderBatchDrawInputs значение { .ShaderMap = ShaderMap , .ElementsBuffers = Inputs.ElementsBuffers , .ElementsViewRect = ElementsTexture.ViewRect , .bWireframe = Inputs.bWireframe }
1555 Объявляет — ERenderTargetLoadAction ElementsLoadAction = Inputs.ElementsLoadAction;
1557 Объявляет — const auto ConsumeLoadAction = [] (ERenderTargetLoadAction& InOutLoadAction) { ERenderTargetLoadAction LoadAction = InOutLoadAction; InOutLoadAction = ERenderTargetLoadAction::ELoad; return LoadAction; };
1564 Объявляет — TUniformBufferRef<FSlateViewUniformParameters> SlateViewUniformBuffer;
1566 Объявляет — FSlateRenderBatchParameters* NoneStencilActionPassParameters = GraphBuilder.AllocParameters<FSlateRenderBatchParameters>();
1567 Записывает в NoneStencilActionPassParameters->SceneTextures значение GetSceneTextureExtracts().GetShaderParameters()
1568 Записывает в NoneStencilActionPassParameters->ElementsVertexBuffer значение Inputs.ElementsBuffers.VertexBuffer
1569 Записывает в NoneStencilActionPassParameters->ElementsIndexBuffer значение Inputs.ElementsBuffers.IndexBuffer
1570 Записывает в NoneStencilActionPassParameters->RenderTargets[0] значение FRenderTargetBinding(Inputs.ElementsTexture, ERenderTargetLoadAction::ELoad)
1573 Объявляет — FSlateViewUniformParameters UniformParameters;
1574 Записывает в UniformParameters.ViewProjection значение Inputs.ElementsMatrix
1575 Записывает в NoneStencilActionPassParameters->SlateView значение TUniformBufferRef<FSlateViewUniformParameters>::CreateUniformBufferImmediate(UniformParameters, UniformBuffer_SingleFrame)
1578 Объявляет — FSlateRenderBatchParameters* ClearStencilActionPassParameters = nullptr;
1579 Объявляет — FSlateRenderBatchParameters* WriteStencilActionPassParameters = nullptr;
1581 Если (Inputs.StencilTexture)
1583   Записывает в WriteStencilActionPassParameters значение GraphBuilder.AllocParameters<FSlateRenderBatchParameters>(NoneStencilActionPassParameters)
1584   Записывает в WriteStencilActionPassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(Inputs.StencilTexture, ERenderTargetLoadAction::ENoAction, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthNop_StencilWrite)
1586   Записывает в ClearStencilActionPassParameters значение GraphBuilder.AllocParameters<FSlateRenderBatchParameters>(WriteStencilActionPassParameters)
1587   Вызывает ClearStencilActionPassParameters->RenderTargets.DepthStencil.SetStencilLoadAction(ERenderTargetLoadAction::EClear)
1590 Объявляет — FSlateRenderBatchParameters* LastPassParameters = NoneStencilActionPassParameters;
1591 Объявляет — const FSlateClippingState* LastClippingState = nullptr;
1592 Объявляет — const FSlateClippingOp* LastClippingOp = nullptr;
1594 Объявляет — FSlateClippingCreateContext ClippingCreateContext;
1596 Объявляет — FSlateRenderBatchOp* RenderBatchHeadOp = nullptr;
1597 Объявляет — FSlateRenderBatchOp* RenderBatchTailOp = nullptr;
1598 Объявляет — int32 NumRenderBatchOps = 0;
1600 Объявляет — const auto FlushDrawElementsPass = [&] { if (!NumRenderBatchOps) { return; } if (ERenderTargetLoadAction LoadAction = ConsumeLoadAction(ElementsLoadAction); LoadAction != ERenderTargetLoadAction::ELoad) { // Load action differs from the default read one, so make a copy and modify. LastPassParameters = GraphBuilder.AllocParameters<FSlateRenderBatchParameters>(LastPassParameters); LastPassParameters->RenderTargets[0].SetLoadAction(LoadAction); } FRDGPass* Pass = GraphBuilder.AddPass(RDG_EVENT_NAME("ElementBatch"), LastPassParameters, ERDGPassFlags::Raster, [Inputs = RenderBatchDrawInputs, RenderBatchHeadOp] (FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(Inputs->ElementsViewRect.Min.X, Inputs->ElementsViewRect.Min.Y, 0.0f, Inputs->ElementsViewRect.Max.X, Inputs->ElementsViewRect.Max.Y, 1.0f); RHICmdList.SetScissorRect(false, 0, 0, 0, 0); FSlateRenderBatchDrawState DrawState; RHICmdList.ApplyCachedRenderTargets(DrawState.GraphicsPSOInit); DrawState.GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); const FSlateRenderBatchOp* RenderBatchOp = RenderBatchHeadOp; for (; RenderBatchOp != nullptr; RenderBatchOp = RenderBatchOp->Next) { DrawSlateRenderBatch(RHICmdList, DrawState, *Inputs, *RenderBatchOp); } }); GraphBuilder.SetPassWorkload(Pass, NumRenderBatchOps); RenderBatchHeadOp = RenderBatchTailOp = nullptr; NumRenderBatchOps = 0; };
1636 Объявляет — int32 NextRenderBatchIndex = FirstBatchIndex;
1638 Цикл с условием — while (NextRenderBatchIndex != INDEX_NONE)
1640   Объявляет — const FSlateRenderBatch& NextRenderBatch = RenderBatches[NextRenderBatchIndex];
1641   Объявляет — int32 NextRenderBatchLayer = NextRenderBatch.GetLayer();
1643   Записывает в NextRenderBatchIndex значение NextRenderBatch.NextBatchIndex
1645   Если (NextRenderBatchLayer < LayerRange.Min || (NextRenderBatchLayer >= LayerRange.Max && LayerRange.Max != std::numeric_limits<int32_t>::max()))
1647     Переходит к следующей итерации — continue;
1650   Объявляет — FSlateRenderBatchParameters* NextPassParameters = LastPassParameters;
1651   Объявляет — const FSlateClippingState* NextClippingState = NextRenderBatch.ClippingState;
1652   Объявляет — const FSlateClippingOp* NextClippingOp = LastClippingOp;
1654   Если (NextClippingState != LastClippingState)
1656     Записывает в NextClippingOp значение CreateSlateClipping(GraphBuilder, Inputs.ElementsOffset, NextClippingState, ClippingCreateContext)
1658     Выбор ветви — switch (ClippingCreateContext.StencilAction)
1660       Ветка ESlateClippingStencilAction::Clear
1661         Записывает в NextPassParameters значение ClearStencilActionPassParameters
1662         Выходит из ближайшего цикла или switch — break;
1664       Ветка ESlateClippingStencilAction::Write
1665         Записывает в NextPassParameters значение WriteStencilActionPassParameters
1666         Выходит из ближайшего цикла или switch — break;
1668       Ветка ESlateClippingStencilAction::None
1669         Записывает в NextPassParameters значение NoneStencilActionPassParameters
1670         Выходит из ближайшего цикла или switch — break;
1673     Записывает в LastClippingState значение NextClippingState
1674     Записывает в LastClippingOp значение NextClippingOp
1677   Объявляет — const ESlateRenderBatchType NextRenderBatchType = GetSlateRenderBatchType(NextRenderBatch);
1680   Если (NextRenderBatchType != ESlateRenderBatchType::Primitive || NextPassParameters != LastPassParameters)
1682     Вызывает FlushDrawElementsPass()
1685   Записывает в LastPassParameters значение NextPassParameters
1687   Выбор ветви — switch (NextRenderBatchType)
1689     Ветка ESlateRenderBatchType::CustomDrawer
1692       Если (ConsumeLoadAction(ElementsLoadAction) == ERenderTargetLoadAction::EClear)
1694         Вызывает AddClearRenderTargetPass(GraphBuilder, Inputs.ElementsTexture)
1697       Объявляет — ICustomSlateElement::FDrawPassInputs DrawInputs;
1698       Записывает в DrawInputs.ElementsMatrix значение Inputs.ElementsMatrix
1699       Записывает в DrawInputs.ElementsOffset значение Inputs.ElementsOffset
1700       Записывает в DrawInputs.OutputTexture значение ElementsTexture.Texture
1701       Записывает в DrawInputs.SceneViewRect значение Inputs.SceneViewRect
1702       Записывает в DrawInputs.HDRDisplayColorGamut значение Inputs.HDRDisplayColorGamut
1703       Записывает в DrawInputs.UsedSlatePostBuffers значение Inputs.UsedSlatePostBuffers
1704       Записывает в DrawInputs.bOutputIsHDRDisplay значение Inputs.bElementsTextureIsHDRDisplay
1705       Записывает в DrawInputs.bWireFrame значение Inputs.bWireframe
1707       Вызывает NextRenderBatch.CustomDrawer->Draw_RenderThread(GraphBuilder, DrawInputs)
1710       Записывает в LastClippingState значение nullptr
1711       Записывает в LastClippingOp значение nullptr
1712       Выходит из ближайшего цикла или switch — break;
1714     Ветка ESlateRenderBatchType::PostProcess
1716       Объявляет — const FShaderParams& ShaderParams = NextRenderBatch.ShaderParams;
1718       Объявляет — FSlatePostProcessBlurPassInputs BlurInputs;
1720       Если (Inputs.SceneViewportTexture && Inputs.SceneViewportTexture != Inputs.ElementsTexture)
1723         Записывает в BlurInputs.InputTexture значение Inputs.SceneViewportTexture
1725         Если (HasBeenProduced(Inputs.ElementsTexture))
1727           Записывает в BlurInputs.SDRCompositeUITexture значение Inputs.ElementsTexture
1730       Иначе
1733         Записывает в BlurInputs.InputTexture значение Inputs.ElementsTexture
1734         Записывает в BlurInputs.OutputLoadAction значение ConsumeLoadAction(ElementsLoadAction)
1737       Записывает в BlurInputs.InputRect значение FIntRect(ShaderParams.PixelParams.X + Inputs.ElementsOffset.X, ShaderParams.PixelParams.Y + Inputs.ElementsOffset.Y, ShaderParams.PixelParams.Z + Inputs.ElementsOffset.X, ShaderParams.PixelParams.W + Inputs.ElementsOffset.Y)
1738       Записывает в BlurInputs.OutputTexture значение Inputs.SceneViewportTexture ? Inputs.SceneViewportTexture : Inputs.ElementsTexture
1739       Записывает в BlurInputs.OutputRect значение BlurInputs.InputRect
1740       Записывает в BlurInputs.ClippingOp значение NextClippingOp
1741       Записывает в BlurInputs.ClippingStencilBinding значение &NextPassParameters->RenderTargets.DepthStencil
1742       Записывает в BlurInputs.ClippingElementsViewRect значение RenderBatchDrawInputs->ElementsViewRect
1743       Записывает в BlurInputs.KernelSize значение ShaderParams.PixelParams2.X
1744       Записывает в BlurInputs.Strength значение ShaderParams.PixelParams2.Y
1745       Записывает в BlurInputs.DownsampleAmount значение ShaderParams.PixelParams2.Z
1746       Записывает в BlurInputs.CornerRadius значение ShaderParams.PixelParams3
1747       Записывает в BlurInputs.HDRPaperWhiteInNits значение Inputs.HDRPaperWhiteInNits
1749       Вызывает AddSlatePostProcessBlurPass(GraphBuilder, BlurInputs)
1750       Выходит из ближайшего цикла или switch — break;
1752     Ветка ESlateRenderBatchType::Primitive
1754       Если (FSlateRenderBatchOp* RenderBatchOp = CreateSlateRenderBatchOp(GraphBuilder, RenderBatchCreateInputs, &NextRenderBatch, NextClippingOp))
1756         Если (!RenderBatchTailOp)
1758           Записывает в RenderBatchHeadOp значение RenderBatchTailOp = RenderBatchOp
1760         Иначе
1762           Записывает в RenderBatchTailOp->Next значение RenderBatchOp
1763           Записывает в RenderBatchTailOp значение RenderBatchOp
1765         Операция — NumRenderBatchOps++
1767         Ветка препроцессора — #if WITH_SLATE_VISUALIZERS
1769           Записывает в RenderBatchCreateInputs.BatchColor значение FLinearColor(BatchColors.GetUnitVector())
1773       Выходит из ближайшего цикла или switch — break;
1775     Ветка default
1775       Вызывает checkNoEntry()
1779 Если (NumRenderBatchOps > 0)
1781   Вызывает FlushDrawElementsPass()
1785 Если (ConsumeLoadAction(ElementsLoadAction) == ERenderTargetLoadAction::EClear)
1787   Вызывает AddClearRenderTargetPass(GraphBuilder, Inputs.ElementsTexture)
1789 Иначе
1792   Ветка препроцессора — #if !(PLATFORM_IOS || PLATFORM_ANDROID)
1793     Если (Inputs.bAllowColorDeficiencyCorrection && GSlateColorDeficiencyType != EColorVisionDeficiency::NormalVision && GSlateColorDeficiencySeverity > 0)
1795       Объявляет — FSlatePostProcessColorDeficiencyPassInputs ColorDeficiencyInputs;
1796       Записывает в ColorDeficiencyInputs.InputTexture значение ElementsTexture
1797       Записывает в ColorDeficiencyInputs.OutputTexture значение ElementsTexture
1799       Вызывает AddSlatePostProcessColorDeficiencyPass(GraphBuilder, ColorDeficiencyInputs)
1804 Вызывает INC_DWORD_STAT_BY(STAT_SlateScissorClips, ClippingCreateContext.NumScissors)
1805 Вызывает INC_DWORD_STAT_BY(STAT_SlateStencilClips, ClippingCreateContext.NumStencils)
```

<a id="sym-1573696"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonea74303f0402

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1558 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonea74303f0402(ERenderTargetLoadAction& InOutLoadAction)
```

Лямбда AST · строки 1558–1562

```
1557 Захват лямбды — []
1559 Объявляет — ERenderTargetLoadAction LoadAction = InOutLoadAction;
1560 Записывает в InOutLoadAction значение ERenderTargetLoadAction::ELoad
1561 Возвращает LoadAction
```

<a id="sym-1573697"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonea74303f0502

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1601 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonea74303f0502
```

Лямбда AST · строки 1601–1634

```
1600 Захват лямбды — [&]
1602 Если (!NumRenderBatchOps)
1604   Завершает вызов без значения
1607 Если (ERenderTargetLoadAction LoadAction = ConsumeLoadAction(ElementsLoadAction); LoadAction != ERenderTargetLoadAction::ELoad)
1610   Записывает в LastPassParameters значение GraphBuilder.AllocParameters<FSlateRenderBatchParameters>(LastPassParameters)
1611   Вызывает LastPassParameters->RenderTargets[0].SetLoadAction(LoadAction)
1614 Объявляет — FRDGPass* Pass = GraphBuilder.AddPass(RDG_EVENT_NAME("ElementBatch"), LastPassParameters, ERDGPassFlags::Raster, [Inputs = RenderBatchDrawInputs, RenderBatchHeadOp] (FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.SetViewport(Inputs->ElementsViewRect.Min.X, Inputs->ElementsViewRect.Min.Y, 0.0f, Inputs->ElementsViewRect.Max.X, Inputs->ElementsViewRect.Max.Y, 1.0f); RHICmdList.SetScissorRect(false, 0, 0, 0, 0); FSlateRenderBatchDrawState DrawState; RHICmdList.ApplyCachedRenderTargets(DrawState.GraphicsPSOInit); DrawState.GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); const FSlateRenderBatchOp* RenderBatchOp = RenderBatchHeadOp; for (; RenderBatchOp != nullptr; RenderBatchOp = RenderBatchOp->Next) { DrawSlateRenderBatch(RHICmdList, DrawState, *Inputs, *RenderBatchOp); } });
1631 Вызывает GraphBuilder.SetPassWorkload(Pass, NumRenderBatchOps)
1632 Записывает в RenderBatchHeadOp значение RenderBatchTailOp = nullptr
1633 Записывает в NumRenderBatchOps значение 0
```

<a id="sym-1573698"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anonea74303f0502::__anonea74303f0602

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1615 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anonea74303f0502::__anonea74303f0602(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1615–1629

```
1614 Захват лямбды — [Inputs = RenderBatchDrawInputs, RenderBatchHeadOp]
1616 Вызывает RHICmdList.SetViewport(Inputs->ElementsViewRect.Min.X, Inputs->ElementsViewRect.Min.Y, 0.0f, Inputs->ElementsViewRect.Max.X, Inputs->ElementsViewRect.Max.Y, 1.0f)
1617 Вызывает RHICmdList.SetScissorRect(false, 0, 0, 0, 0)
1619 Объявляет — FSlateRenderBatchDrawState DrawState;
1620 Вызывает RHICmdList.ApplyCachedRenderTargets(DrawState.GraphicsPSOInit)
1621 Записывает в DrawState.GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1623 Объявляет — const FSlateRenderBatchOp* RenderBatchOp = RenderBatchHeadOp;
1625 Цикл — for (; RenderBatchOp != nullptr; RenderBatchOp = RenderBatchOp->Next)
1627   Вызывает DrawSlateRenderBatch(RHICmdList, DrawState, *Inputs, *RenderBatchOp)
```

<a id="sym-1573699"></a>

## GetSlateShaderTypesToPrecache

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1808 · function

```
TConstArrayView<ESlateShader> GetSlateShaderTypesToPrecache(EShaderPlatform ShaderPlatform)
```

AST · строки 1808–1842

```
1810 Объявляет — static const ESlateShader StaticShaderTypes[] = { ESlateShader::Default, ESlateShader::Border, ESlateShader::GrayscaleFont, ESlateShader::Custom, ESlateShader::RoundedBox };
1819 Объявляет — static const ESlateShader HybridShaderTypes[] = { ESlateShader::Default, ESlateShader::Dynamic };
1825 Объявляет — static const ESlateShader DynamicShaderTypes[] = { ESlateShader::Dynamic };
1830 Объявляет — const int32 SlateMaterialShaderMode = GetSlateMaterialShaderMode(ShaderPlatform);
1831 Выбор ветви — switch (ESlateMaterialShaderMode(SlateMaterialShaderMode))
1833   Ветка ESlateMaterialShaderMode::Static
1834     Возвращает TConstArrayView<ESlateShader>(StaticShaderTypes)
1835   Ветка ESlateMaterialShaderMode::Hybrid
1836     Возвращает TConstArrayView<ESlateShader>(HybridShaderTypes)
1837   Ветка ESlateMaterialShaderMode::Dynamic
1838     Возвращает TConstArrayView<ESlateShader>(DynamicShaderTypes)
1839   Ветка default
1840     Возвращает TConstArrayView<ESlateShader>()
```

<a id="sym-1573700"></a>

## GetDefaultBackBufferPixelFormat

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1844 · function

```
EPixelFormat GetDefaultBackBufferPixelFormat()
```

AST · строки 1844–1848

```
1846 Объявляет — static const auto CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat"));
1847 Возвращает EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::FromInt(CVarDefaultBackBufferPixelFormat->GetValueOnGameThread()))
```

<a id="sym-1573701"></a>

## AddSlatePSOInitializer

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1850 · function

```
void AddSlatePSOInitializer(FRHIBlendState * BlendState,bool bInstanced,ESlateDrawPrimitive DrawPrimitiveType,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,const FSceneTexturesConfig & SceneTexturesConfig,int32 PSOCollectorIndex,const FMaterial * Material,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1850–1900

```
1861 Вызывает check(VertexShaderRHI && PixelShaderRHI)
1863 Объявляет — auto AddPSOInitializer = [&](EPixelFormat RenderTargetFormat) { FGraphicsPipelineStateInitializer GraphicsPSOInit; GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid>::GetRHI(); GraphicsPSOInit.BlendState = BlendState; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = bInstanced ? GSlateInstancedVertexDeclaration.VertexDeclarationRHI : GSlateVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShaderRHI; GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShaderRHI; GraphicsPSOInit.PrimitiveType = GetRHIPrimitiveType(DrawPrimitiveType); FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo; AddRenderTargetInfo(RenderTargetFormat, ETextureCreateFlags::RenderTargetable, RenderTargetsInfo); RenderTargetsInfo.NumSamples = 1; GraphicsPSOInit.StatePrecachePSOHash = RHIComputeStatePrecachePSOHash(GraphicsPSOInit); ApplyTargetsInfo(GraphicsPSOInit, RenderTargetsInfo); FPSOPrecacheData PSOPrecacheData; PSOPrecacheData.bRequired = true; PSOPrecacheData.Priority = EPSOPrecachePriority::High; PSOPrecacheData.Type = FPSOPrecacheData::EType::Graphics; PSOPrecacheData.GraphicsPSOInitializer = GraphicsPSOInit; PSOPrecacheData.InMemoryMode = UPSOPrecacheSettingsManager::GetSettings().bKeepSlatePSOsInMemoryForActiveMaterials ? EPSOPrecacheInMemoryMode::Cached : EPSOPrecacheInMemoryMode::Uncached; #if PSO_PRECACHING_VALIDATE PSOPrecacheData.ResourceName = Material ? Material->GetAssetName() : FString(TEXT("")); PSOPrecacheData.PSOCollectorIndex = PSOCollectorIndex; PSOPrecacheData.VertexFactoryType = nullptr; #endif // PSO_PRECACHING_VALIDATE PSOInitializers.Add(MoveTemp(PSOPrecacheData)); };
1898 Вызывает AddPSOInitializer(GetDefaultBackBufferPixelFormat())
1899 Вызывает AddPSOInitializer(PF_B8G8R8A8)
```

<a id="sym-1573702"></a>

## AddSlatePSOInitializer::__anonea74303f0702

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1864 · function

```
AddSlatePSOInitializer::__anonea74303f0702(EPixelFormat RenderTargetFormat)
```

Лямбда AST · строки 1864–1896

```
1863 Захват лямбды — [&]
1865 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1867 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1868 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid>::GetRHI()
1869 Записывает в GraphicsPSOInit.BlendState значение BlendState
1871 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение bInstanced ? GSlateInstancedVertexDeclaration.VertexDeclarationRHI : GSlateVertexDeclaration.VertexDeclarationRHI
1872 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShaderRHI
1873 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShaderRHI
1874 Записывает в GraphicsPSOInit.PrimitiveType значение GetRHIPrimitiveType(DrawPrimitiveType)
1876 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
1877 Вызывает AddRenderTargetInfo(RenderTargetFormat, ETextureCreateFlags::RenderTargetable, RenderTargetsInfo)
1878 Записывает в RenderTargetsInfo.NumSamples значение 1
1880 Записывает в GraphicsPSOInit.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(GraphicsPSOInit)
1881 Вызывает ApplyTargetsInfo(GraphicsPSOInit, RenderTargetsInfo)
1883 Объявляет — FPSOPrecacheData PSOPrecacheData;
1884 Записывает в PSOPrecacheData.bRequired значение true
1885 Записывает в PSOPrecacheData.Priority значение EPSOPrecachePriority::High
1886 Записывает в PSOPrecacheData.Type значение FPSOPrecacheData::EType::Graphics
1887 Записывает в PSOPrecacheData.GraphicsPSOInitializer значение GraphicsPSOInit
1888 Записывает в PSOPrecacheData.InMemoryMode значение UPSOPrecacheSettingsManager::GetSettings().bKeepSlatePSOsInMemoryForActiveMaterials ? EPSOPrecacheInMemoryMode::Cached : EPSOPrecacheInMemoryMode::Uncached
1889 Ветка препроцессора — #if PSO_PRECACHING_VALIDATE
1890   Записывает в PSOPrecacheData.ResourceName значение Material ? Material->GetAssetName() : FString(TEXT(""))
1891   Записывает в PSOPrecacheData.PSOCollectorIndex значение PSOCollectorIndex
1892   Записывает в PSOPrecacheData.VertexFactoryType значение nullptr
1895 Вызывает PSOInitializers.Add(MoveTemp(PSOPrecacheData))
```

<a id="sym-1573703"></a>

## SlateGlobalPSOCollector

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1902 · function

```
void SlateGlobalPSOCollector(const FSceneTexturesConfig & SceneTexturesConfig,int32 GlobalPSOCollectorIndex,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1902–1952

```
1904 Объявляет — EShaderPlatform ShaderPlatform = SceneTexturesConfig.ShaderPlatform;
1905 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(ShaderPlatform);
1907 Объявляет — bool bRequired = false;
1910 Объявляет — TSet<FRHIPixelShader*> SlateElementPixelShaders;
1911 Цикл — for (int32 ShaderTypeIndex = 0; ShaderTypeIndex <= (int32)ESlateShader::Dynamic; ++ShaderTypeIndex)
1913   Объявляет — ESlateShader ShaderType = (ESlateShader) ShaderTypeIndex;
1914   Цикл — for (int32 DrawEffectsIndex = 0; DrawEffectsIndex <= (int32)ESlateDrawEffect::ReverseGamma; ++DrawEffectsIndex)
1916     Объявляет — ESlateDrawEffect DrawEffects = (ESlateDrawEffect) DrawEffectsIndex;
1917     Цикл — for (int32 UseTextureGreyScaleIndex = 0; UseTextureGreyScaleIndex < 2; ++UseTextureGreyScaleIndex)
1919       Объявляет — bool bUseTextureGrayscale = UseTextureGreyScaleIndex > 0;
1920       Цикл — for (int32 IsVirtualTextureIndex = 0; IsVirtualTextureIndex < 2; ++IsVirtualTextureIndex)
1922         Объявляет — bool bIsVirtualTexture = IsVirtualTextureIndex > 0;
1924         Объявляет — TShaderRef<FSlateElementPS> SlateElementPS = GetTexturePixelShader(GlobalShaderMap, ShaderType, DrawEffects, bUseTextureGrayscale, bIsVirtualTexture);
1925         Объявляет — FRHIPixelShader* RHIPixelShader = static_cast<FRHIPixelShader*>(SlateElementPS.GetRHIShaderBase(SF_Pixel, bRequired));
1926         Если (RHIPixelShader)
1928           Вызывает SlateElementPixelShaders.Add(RHIPixelShader)
1935 Объявляет — TArray<FBlendStateRHIRef> SlateElementBlendStates;
1936 Вызывает SlateElementBlendStates.Add(TStaticBlendState<>::GetRHI())
1937 Вызывает SlateElementBlendStates.Add(TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI())
1938 Вызывает SlateElementBlendStates.Add(TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI())
1940 Объявляет — TShaderMapRef<FSlateElementVS> SlateElementVertexShader(GlobalShaderMap);
1941 Объявляет — FRHIVertexShader* RHIVertexShader = static_cast<FRHIVertexShader*>(SlateElementVertexShader.GetRHIShaderBase(SF_Vertex));
1943 Перебор — for (FRHIPixelShader* SlateElementPixelShader : SlateElementPixelShaders)
1945   Перебор — for (FBlendStateRHIRef& BlendState : SlateElementBlendStates)
1947     Объявляет — bool bInstanced = false;
1948     Вызывает AddSlatePSOInitializer(BlendState, bInstanced, ESlateDrawPrimitive::TriangleList, RHIVertexShader, SlateElementPixelShader, SceneTexturesConfig, GlobalPSOCollectorIndex, nullptr, PSOInitializers)
1949     Вызывает AddSlatePSOInitializer(BlendState, bInstanced, ESlateDrawPrimitive::LineList, RHIVertexShader, SlateElementPixelShader, SceneTexturesConfig, GlobalPSOCollectorIndex, nullptr, PSOInitializers)
```

<a id="sym-1573704"></a>

## FSlateMaterialPSOCollector::FSlateMaterialPSOCollector

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1961 · function

```
FSlateMaterialPSOCollector::FSlateMaterialPSOCollector(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1961–1965

```
1961 Инициализирует — : IPSOCollector(FPSOCollectorCreateManager::GetIndex(GetFeatureLevelShadingPath(InFeatureLevel), SlateMaterialPSOCollectorName)), FeatureLevel(InFeatureLevel)
1964 Пустое тело функции.
```

<a id="sym-1573705"></a>

## FSlateMaterialPSOCollector::CollectPSOInitializers

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1967 · prototype

```
void FSlateMaterialPSOCollector::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573706)

<a id="sym-1573706"></a>

## FSlateMaterialPSOCollector::CollectPSOInitializers

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 1976 · function

```
void FSlateMaterialPSOCollector::CollectPSOInitializers(const FSceneTexturesConfig & SceneTexturesConfig,const FMaterial & Material,const FPSOPrecacheVertexFactoryData & VertexFactoryData,const FPSOPrecacheParams & PreCacheParams,TArray<FPSOPrecacheData> & PSOInitializers)
```

AST · строки 1976–2035

```
1984 Если (!Material.IsUIMaterial() || !UPSOPrecacheSettingsManager::GetSettings().bSlateMaterials)
1986   Завершает вызов без значения
1989 Объявляет — const EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform(FeatureLevel);
1991 Объявляет — const bool bRequired = false;
1992 Перебор — for (ESlateShader ShaderType : GetSlateShaderTypesToPrecache(ShaderPlatform))
1994   Объявляет — int32 UseInstancingCount = ShaderType == ESlateShader::Custom ? 2 : 1;
1995   Цикл — for (int32 UseInstancingIndex = 0; UseInstancingIndex < UseInstancingCount; ++UseInstancingIndex)
1997     Объявляет — bool bUseInstancing = UseInstancingIndex > 0;
1999     Объявляет — FMaterialShaderTypes ShaderTypesToGet;
2000     Если (!ChooseMaterialShaderTypes(ShaderType, ShaderPlatform, bUseInstancing, ShaderTypesToGet))
2002       Переходит к следующей итерации — continue;
2005     Объявляет — FMaterialShaders Shaders;
2006     Если (!Material.TryGetShaders(ShaderTypesToGet, nullptr, Shaders))
2008       Переходит к следующей итерации — continue;
2011     Объявляет — TShaderRef<FSlateMaterialShaderVS> VertexShader;
2012     Объявляет — TShaderRef<FSlateMaterialShaderPS> PixelShader;
2013     Вызывает Shaders.TryGetVertexShader(VertexShader)
2014     Вызывает Shaders.TryGetPixelShader(PixelShader)
2015     Если (!VertexShader.IsValid() || !PixelShader.IsValid())
2017       Переходит к следующей итерации — continue;
2020     Объявляет — FRHIVertexShader* RHIVertexShader = VertexShader.GetVertexShader(bRequired);
2021     Объявляет — FRHIPixelShader* RHIPixelShader = PixelShader.GetPixelShader(bRequired);
2022     Если (RHIVertexShader == nullptr || RHIPixelShader == nullptr)
2024       Переходит к следующей итерации — continue;
2028     Объявляет — FSlateShaderResource* MaskResource = nullptr;
2029     Объявляет — FRHIBlendState* BlendState = GetMaterialBlendState(MaskResource, &Material);
2032     Вызывает AddSlatePSOInitializer(BlendState, bUseInstancing, ESlateDrawPrimitive::TriangleList, RHIVertexShader, RHIPixelShader, SceneTexturesConfig, PSOCollectorIndex, &Material, PSOInitializers)
```

<a id="sym-1573707"></a>

## CreateSlateMaterialPSOCollector

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.cpp, строка 2037 · function

```
IPSOCollector * CreateSlateMaterialPSOCollector(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2037–2040

```
2039 Возвращает new FSlateMaterialPSOCollector(FeatureLevel)
```

<a id="sym-1573708"></a>

## FSlateRHIRenderingPolicy::FSlateRHIRenderingPolicy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 34 · prototype

```
FSlateRHIRenderingPolicy::FSlateRHIRenderingPolicy(TSharedRef<FSlateFontServices> InSlateFontServices,TSharedRef<FSlateRHIResourceManager> InResourceManager)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573665)

<a id="sym-1573709"></a>

## FSlateRHIRenderingPolicy::GetResourceManager

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 36 · function

```
TSharedRef<FSlateShaderResourceManager> FSlateRHIRenderingPolicy::GetResourceManager() const
```

AST · строки 36–36

```
36 Возвращает ResourceManager
```

<a id="sym-1573710"></a>

## FSlateRHIRenderingPolicy::IsVertexColorInLinearSpace

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 37 · function

```
bool FSlateRHIRenderingPolicy::IsVertexColorInLinearSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1573711"></a>

## FSlateRHIRenderingPolicy::GetResourceManagerRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 39 · function

```
FSlateRHIResourceManager & FSlateRHIRenderingPolicy::GetResourceManagerRHI() const
```

Возвращает результат ResourceManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–39

```
39 Возвращает ResourceManager.Get()
```

<a id="sym-1573712"></a>

## FSlateRHIRenderingPolicy::AddSceneAt

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 41 · prototype

```
void FSlateRHIRenderingPolicy::AddSceneAt(FSceneInterface * Scene,int32 Index)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573666)

<a id="sym-1573713"></a>

## FSlateRHIRenderingPolicy::ClearScenes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 42 · prototype

```
void FSlateRHIRenderingPolicy::ClearScenes()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573667)

<a id="sym-1573714"></a>

## BuildSlateElementsBuffers

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 54 · prototype

```
FSlateElementsBuffers BuildSlateElementsBuffers(FRDGBuilder & GraphBuilder,FSlateBatchData & BatchData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573675)

<a id="sym-1573715"></a>

## AddSlateDrawElementsPass

Source/Runtime/SlateRHIRenderer/Private/SlateRHIRenderingPolicy.h, строка 78 · prototype

```
void AddSlateDrawElementsPass(FRDGBuilder & GraphBuilder,const FSlateRHIRenderingPolicy & RenderingPolicy,const FSlateDrawElementsPassInputs & Inputs,TConstArrayView<FSlateRenderBatch> RenderBatches,int32 FirstBatchIndex,TInterval<int32> LayerRange=TInterval<int32> (std::numeric_limits<int32>::min (),std::numeric_limits<int32>::max ()))
```

Реализация для этой записи пока не установлена.

<a id="sym-1573716"></a>

## FSlateRHITextureAtlasFactory::CreateTextureAtlas

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 45 · function

```
TUniquePtr<FSlateTextureAtlas> FSlateRHITextureAtlasFactory::CreateTextureAtlas(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization) const
```

Возвращает результат CreateTextureAtlasInternal с аргументами AtlasSize, AtlasStride, PaddingStyle, bUpdatesAfterInitialization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает CreateTextureAtlasInternal(AtlasSize, AtlasStride, PaddingStyle, bUpdatesAfterInitialization)
```

<a id="sym-1573717"></a>

## FSlateRHITextureAtlasFactory::CreateNonAtlasedTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 50 · function

```
TUniquePtr<FSlateShaderResource> FSlateRHITextureAtlasFactory::CreateNonAtlasedTexture(const uint32 InWidth,const uint32 InHeight,const TArray<uint8> & InRawData) const
```

AST · строки 50–66

```
52 Объявляет — uint32 MaxSize = FMath::Max(InWidth, InHeight);
54 Объявляет — const uint32 MaxTextureDimension = FMath::Min(MaxSize, GetMax2DTextureDimension());
55 Если (InWidth <= MaxTextureDimension && InHeight <= MaxTextureDimension)
57   Объявляет — TSharedPtr<FSlateTextureData, ESPMode::ThreadSafe> TextureData = MakeShared<FSlateTextureData, ESPMode::ThreadSafe>(InWidth, InHeight, GPixelFormats[PF_B8G8R8A8].BlockBytes, InRawData);
59   Объявляет — TUniquePtr<FSlateTexture2DRHIRef> NewTexture = MakeUnique<FSlateTexture2DRHIRef>(InWidth, InHeight, PF_B8G8R8A8, TextureData, TexCreate_SRGB | TexCreate_ShaderResource);
60   Вызывает BeginInitResource(NewTexture.Get())
62   Возвращает NewTexture
65 Возвращает nullptr
```

<a id="sym-1573718"></a>

## FSlateRHITextureAtlasFactory::ReleaseTextureAtlases

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 68 · function

```
void FSlateRHITextureAtlasFactory::ReleaseTextureAtlases(const TArray<TUniquePtr<FSlateTextureAtlas>> & InTextureAtlases,const TArray<TUniquePtr<FSlateShaderResource>> & InNonAtlasedTextures,const bool bWaitForRelease) const
```

AST · строки 68–87

```
70 Перебор — for (const TUniquePtr<FSlateTextureAtlas>& Atlas : InTextureAtlases)
72   Вызывает Atlas->ReleaseResources()
75 Перебор — for (const TUniquePtr<FSlateShaderResource>& Texture : InNonAtlasedTextures)
77   Объявляет — FSlateTexture2DRHIRef* RHITexture = static_cast<FSlateTexture2DRHIRef*>(Texture.Get());
78   Вызывает BeginReleaseResource(RHITexture)
81 Если (bWaitForRelease)
83   Объявляет — FRenderCommandFence Fence;
84   Вызывает Fence.BeginFence()
85   Вызывает Fence.Wait()
```

<a id="sym-1573719"></a>

## FSlateRHITextureAtlasFactory::CreateTextureAtlasInternal

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 89 · function

```
TUniquePtr<FSlateTextureAtlasRHI> FSlateRHITextureAtlasFactory::CreateTextureAtlasInternal(int32 AtlasSize,int32 AtlasStride,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization)
```

AST · строки 89–92

```
91 Возвращает MakeUnique<FSlateTextureAtlasRHI>(AtlasSize, AtlasSize, PaddingStyle, bUpdatesAfterInitialization)
```

<a id="sym-1573720"></a>

## FDynamicResourceMap::FDynamicResourceMap

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 95 · function

```
FDynamicResourceMap::FDynamicResourceMap()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1573721"></a>

## FDynamicResourceMap::GetDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 99 · function

```
TSharedPtr<FSlateDynamicTextureResource> FDynamicResourceMap::GetDynamicTextureResource(FName ResourceName) const
```

Возвращает результат NativeTextureMap.FindRef с аргументами  ResourceName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает NativeTextureMap.FindRef( ResourceName )
```

<a id="sym-1573722"></a>

## FDynamicResourceMap::GetUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 104 · function

```
TSharedPtr<FSlateUTextureResource> FDynamicResourceMap::GetUTextureResource(UTexture * TextureObject) const
```

AST · строки 104–112

```
106 Если (TextureObject)
108   Возвращает TextureMap.FindRef(TextureObject)
111 Возвращает nullptr
```

<a id="sym-1573723"></a>

## FDynamicResourceMap::GetAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 114 · function

```
TSharedPtr<FSlateAtlasedTextureResource> FDynamicResourceMap::GetAtlasedTextureResource(UTexture * InObject) const
```

AST · строки 114–122

```
116 Если ( InObject )
118   Возвращает ObjectMap.FindRef(InObject)
121 Возвращает nullptr
```

<a id="sym-1573724"></a>

## FDynamicResourceMap::GetMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 124 · function

```
TSharedPtr<FSlateMaterialResource> FDynamicResourceMap::GetMaterialResource(const FMaterialKey & InKey) const
```

Возвращает результат MaterialMap.FindRef с аргументами  InKey . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает MaterialMap.FindRef( InKey )
```

<a id="sym-1573725"></a>

## FDynamicResourceMap::AddDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 130 · function

```
void FDynamicResourceMap::AddDynamicTextureResource(FName ResourceName,TSharedRef<FSlateDynamicTextureResource> InResource)
```

Передаёт управление NativeTextureMap.Add с аргументами  ResourceName, InResource . Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает NativeTextureMap.Add( ResourceName, InResource )
```

<a id="sym-1573726"></a>

## FDynamicResourceMap::AddUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 135 · function

```
void FDynamicResourceMap::AddUTextureResource(UTexture * TextureObject,TSharedRef<FSlateUTextureResource> InResource)
```

AST · строки 135–142

```
137 Если ( TextureObject )
139   Вызывает check(TextureObject == InResource->GetTextureObject())
140   Вызывает TextureMap.Add(TextureObject, InResource)
```

<a id="sym-1573727"></a>

## FDynamicResourceMap::AddMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 144 · function

```
void FDynamicResourceMap::AddMaterialResource(const FMaterialKey & InKey,TSharedRef<FSlateMaterialResource> InMaterialResource)
```

AST · строки 144–148

```
146 Вызывает check(InKey.Material == InMaterialResource->GetMaterialObject() )
147 Вызывает MaterialMap.Add(InKey, InMaterialResource)
```

<a id="sym-1573728"></a>

## FDynamicResourceMap::RemoveDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 150 · function

```
void FDynamicResourceMap::RemoveDynamicTextureResource(FName ResourceName)
```

Передаёт управление NativeTextureMap.Remove с аргументами ResourceName. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает NativeTextureMap.Remove(ResourceName)
```

<a id="sym-1573729"></a>

## FDynamicResourceMap::RemoveUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 155 · function

```
void FDynamicResourceMap::RemoveUTextureResource(UTexture * TextureObject)
```

AST · строки 155–161

```
157 Если (TextureObject)
159   Вызывает TextureMap.Remove(TextureObject)
```

<a id="sym-1573730"></a>

## FDynamicResourceMap::RemoveMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 163 · function

```
void FDynamicResourceMap::RemoveMaterialResource(const FMaterialKey & InKey)
```

Передаёт управление MaterialMap.Remove с аргументами InKey. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает MaterialMap.Remove(InKey)
```

<a id="sym-1573731"></a>

## FDynamicResourceMap::AddAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 168 · function

```
void FDynamicResourceMap::AddAtlasedTextureResource(UTexture * TextureObject,TSharedRef<FSlateAtlasedTextureResource> InResource)
```

AST · строки 168–174

```
170 Если ( TextureObject )
172   Вызывает ObjectMap.Add(TextureObject, InResource)
```

<a id="sym-1573732"></a>

## FDynamicResourceMap::RemoveAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 176 · function

```
void FDynamicResourceMap::RemoveAtlasedTextureResource(UTexture * TextureObject)
```

Передаёт управление ObjectMap.Remove с аргументами TextureObject. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает ObjectMap.Remove(TextureObject)
```

<a id="sym-1573733"></a>

## FDynamicResourceMap::Empty

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 181 · function

```
void FDynamicResourceMap::Empty()
```

AST · строки 181–186

```
183 Вызывает EmptyUTextureResources()
184 Вызывает EmptyMaterialResources()
185 Вызывает EmptyDynamicTextureResources()
```

<a id="sym-1573734"></a>

## FDynamicResourceMap::EmptyDynamicTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 188 · function

```
void FDynamicResourceMap::EmptyDynamicTextureResources()
```

Передаёт управление NativeTextureMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает NativeTextureMap.Empty()
```

<a id="sym-1573735"></a>

## FDynamicResourceMap::EmptyUTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 193 · function

```
void FDynamicResourceMap::EmptyUTextureResources()
```

Передаёт управление TextureMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает TextureMap.Empty()
```

<a id="sym-1573736"></a>

## FDynamicResourceMap::EmptyMaterialResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 198 · function

```
void FDynamicResourceMap::EmptyMaterialResources()
```

Передаёт управление MaterialMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает MaterialMap.Empty()
```

<a id="sym-1573737"></a>

## FDynamicResourceMap::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 203 · function

```
void FDynamicResourceMap::ReleaseResources()
```

AST · строки 203–214

```
205 Цикл — for (TMap<FName, TSharedPtr<FSlateDynamicTextureResource> >::TIterator It(NativeTextureMap); It; ++It)
207   Вызывает BeginReleaseResource(It.Value()->RHIRefTexture)
210 Цикл — for ( FTextureResourceMap::TIterator It(TextureMap); It; ++It )
212   Вызывает It.Value()->ResetTexture()
```

<a id="sym-1573738"></a>

## FDynamicResourceMap::RemoveExpiredTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 216 · function

```
void FDynamicResourceMap::RemoveExpiredTextureResources(TArray<TSharedPtr<FSlateUTextureResource>> & RemovedTextures)
```

AST · строки 216–228

```
218 Цикл — for (FTextureResourceMap::TIterator It(TextureMap); It; ++It)
220   Объявляет — TWeakObjectPtr<UTexture>& Key = It.Key();
221   Если (!Key.IsValid())
223     Вызывает RemovedTextures.Push(It.Value())
224     Вызывает It.Value()->ResetTexture()
225     Вызывает It.RemoveCurrent()
```

<a id="sym-1573739"></a>

## FDynamicResourceMap::RemoveExpiredMaterialResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 230 · function

```
void FDynamicResourceMap::RemoveExpiredMaterialResources(TArray<TSharedPtr<FSlateMaterialResource>> & RemovedMaterials)
```

AST · строки 230–242

```
232 Цикл — for (FMaterialResourceMap::TIterator It(MaterialMap); It; ++It)
234   Объявляет — FMaterialKey& Key = It.Key();
235   Если (Key.Material.ResolveObjectPtr() == nullptr)
237     Вызывает RemovedMaterials.Push(It.Value())
238     Вызывает It.Value()->ResetMaterial()
239     Вызывает It.RemoveCurrent()
```

<a id="sym-1573740"></a>

## FSlateRHIResourceManager::FSlateRHIResourceManager

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 244 · function

```
FSlateRHIResourceManager::FSlateRHIResourceManager()
```

AST · строки 244–283

```
245 Инициализирует — : bResourceCriticalSectionLockedForGC(false) , bExpiredResourcesNeedCleanup(false) , BadResourceTexture(nullptr) , DeleteResourcesCommand( TEXT("Slate.DeleteResources"), *LOCTEXT("CommandText_DeleteResources", "Flushes and deletes all resources created by Slate's RHI Resource Manager.").ToString(), FConsoleCommandDelegate::CreateRaw(this, &FSlateRHIResourceManager::DeleteBrushResourcesCommand))
253 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FSlateRHIResourceManager::OnAppExit)
254 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FSlateRHIResourceManager::OnPreGarbageCollect)
255 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FSlateRHIResourceManager::OnPostGarbageCollect)
257 Записывает в MaxAltasedTextureSize значение FIntPoint(256, 256)
258 Если (GIsEditor)
260   Записывает в AtlasSize значение 2048
262 Иначе
264   Записывает в AtlasSize значение 1024
265   Если (GConfig)
267     Объявляет — int32 RequestedSize = 1024;
268     Вызывает GConfig->GetInt(TEXT("SlateRenderer"), TEXT("TextureAtlasSize"), RequestedSize, GEngineIni)
269     Записывает в AtlasSize значение FMath::Clamp<uint32>(RequestedSize, 0, 2048)
271     Объявляет — int32 MaxAtlasedTextureWidth = 256;
272     Объявляет — int32 MaxAtlasedTextureHeight = 256;
273     Вызывает GConfig->GetInt(TEXT("SlateRenderer"), TEXT("MaxAtlasedTextureWidth"), MaxAtlasedTextureWidth, GEngineIni)
274     Вызывает GConfig->GetInt(TEXT("SlateRenderer"), TEXT("MaxAtlasedTextureHeight"), MaxAtlasedTextureHeight, GEngineIni)
277     Записывает в MaxAltasedTextureSize.X значение FMath::Clamp<int32>(MaxAtlasedTextureWidth, 0, AtlasSize)
278     Записывает в MaxAltasedTextureSize.Y значение FMath::Clamp<int32>(MaxAtlasedTextureHeight, 0, AtlasSize)
282 Вызывает CreateVectorGraphicsCache()
```

<a id="sym-1573741"></a>

## FSlateRHIResourceManager::~FSlateRHIResourceManager

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 285 · function

```
FSlateRHIResourceManager::~FSlateRHIResourceManager()
```

AST · строки 285–297

```
287 Вызывает FCoreDelegates::OnPreExit.RemoveAll( this )
288 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
289 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
291 Если (GIsRHIInitialized)
293   Вызывает FlushRenderingCommands()
295   Вызывает DeleteResources()
```

<a id="sym-1573742"></a>

## FSlateRHIResourceManager::CreateVectorGraphicsCache

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 299 · function

```
void FSlateRHIResourceManager::CreateVectorGraphicsCache()
```

AST · строки 299–302

```
301 Записывает в VectorGraphicsCache значение MakeUnique<FSlateVectorGraphicsCache>(MakeShared<FSlateRHITextureAtlasFactory>())
```

<a id="sym-1573743"></a>

## FSlateRHIResourceManager::OnPreGarbageCollect

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 304 · function

```
void FSlateRHIResourceManager::OnPreGarbageCollect()
```

AST · строки 304–312

```
306 Вызывает check(bResourceCriticalSectionLockedForGC == false)
307 Записывает в bResourceCriticalSectionLockedForGC значение (GSlateLoadingThreadId != 0) && CVarSlateRHIResourceManagerLockWhenGCing.GetValueOnGameThread()
308 Если (bResourceCriticalSectionLockedForGC)
310   Вызывает ResourceCriticalSection.Lock()
```

<a id="sym-1573744"></a>

## FSlateRHIResourceManager::OnPostGarbageCollect

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 314 · function

```
void FSlateRHIResourceManager::OnPostGarbageCollect()
```

AST · строки 314–326

```
316 Если (bResourceCriticalSectionLockedForGC)
318   Вызывает CleanupExpiredResources()
319   Вызывает ResourceCriticalSection.Unlock()
320   Записывает в bResourceCriticalSectionLockedForGC значение false
322 Иначе
324   Вызывает TryToCleanupExpiredResources(true)
```

<a id="sym-1573745"></a>

## FSlateRHIResourceManager::TryToCleanupExpiredResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 328 · function

```
void FSlateRHIResourceManager::TryToCleanupExpiredResources(bool bForceCleanup)
```

AST · строки 328–353

```
330 Если (!(IsInGameThread() && !IsInSlateThread()))
332   Завершает вызов без значения
335 Если (bForceCleanup || bExpiredResourcesNeedCleanup)
337   Если (ResourceCriticalSection.TryLock())
339     Вызывает CleanupExpiredResources()
340     Вызывает ResourceCriticalSection.Unlock()
342   Иначе
350     Записывает в bExpiredResourcesNeedCleanup значение true
```

<a id="sym-1573746"></a>

## FSlateRHIResourceManager::CleanupExpiredResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 355 · function

```
void FSlateRHIResourceManager::CleanupExpiredResources()
```

AST · строки 355–361

```
357 Записывает в bExpiredResourcesNeedCleanup значение false
359 Вызывает DynamicResourceMap.RemoveExpiredTextureResources(UTextureFreeList)
360 Вызывает DynamicResourceMap.RemoveExpiredMaterialResources(MaterialResourceFreeList)
```

<a id="sym-1573747"></a>

## FSlateRHIResourceManager::GetNumAtlasPages

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 363 · function

```
int32 FSlateRHIResourceManager::GetNumAtlasPages() const
```

AST · строки 363–366

```
365 Возвращает PrecachedTextureAtlases.Num() + VectorGraphicsCache->GetNumAtlasPages()
```

<a id="sym-1573748"></a>

## FSlateRHIResourceManager::GetAtlasPageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 368 · function

```
FSlateShaderResource * FSlateRHIResourceManager::GetAtlasPageResource(const int32 InIndex) const
```

AST · строки 368–371

```
370 Возвращает InIndex < PrecachedTextureAtlases.Num() ? PrecachedTextureAtlases[InIndex]->GetAtlasTexture() : VectorGraphicsCache->GetAtlasPageResource(InIndex - PrecachedTextureAtlases.Num())
```

<a id="sym-1573749"></a>

## FSlateRHIResourceManager::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 373 · function

```
bool FSlateRHIResourceManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 373–376

```
375 Возвращает false
```

<a id="sym-1573750"></a>

## FSlateRHIResourceManager::GetAtlasSlotInfoAtPosition

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 379 · function

```
FAtlasSlotInfo FSlateRHIResourceManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

AST · строки 379–405

```
381 Объявляет — const FSlateTextureAtlas* Atlas = nullptr;
383 Объявляет — bool bIsPrecachedTextureAtlases = PrecachedTextureAtlases.IsValidIndex(AtlasIndex);
384 Если (bIsPrecachedTextureAtlases)
386   Записывает в Atlas значение PrecachedTextureAtlases[AtlasIndex]
388 Иначе
390   Записывает в Atlas значение VectorGraphicsCache->GetAtlas(AtlasIndex - PrecachedTextureAtlases.Num())
393 Объявляет — FAtlasSlotInfo NewInfo;
394 Если (Atlas)
396   Объявляет — const FAtlasedTextureSlot* Slot = Atlas->GetSlotAtPosition(InPosition);
397   Если (Slot)
399     Записывает в NewInfo.AtlasSlotRect значение FSlateRect(FVector2f((float)Slot->X, (float)Slot->Y), FVector2f((float)(Slot->X + Slot->Width), (float)(Slot->Y + Slot->Height)))
400     Записывает в NewInfo.TextureName значение bIsPrecachedTextureAtlases ? AtlasDebugData.FindRef(Slot) : VectorGraphicsCache->GetAtlasDebugData(Slot)
404 Возвращает NewInfo
```

<a id="sym-1573751"></a>

## FSlateRHIResourceManager::Tick

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 408 · function

```
void FSlateRHIResourceManager::Tick(float DeltaSeconds)
```

Передаёт управление TryToCleanupExpiredResources с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает TryToCleanupExpiredResources(false)
```

<a id="sym-1573752"></a>

## FSlateRHIResourceManager::CreateTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 413 · function

```
void FSlateRHIResourceManager::CreateTextures(const TArray<const FSlateBrush * > & Resources)
```

AST с фрагментами · строки 413–500

```
415 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSlateRHIResourceManager::CreateTextures)
417 Операция — struct FLoadTextureInfo : public FNewTextureInfo { bool bSucceeded = false; const FSlateBrush* Brush; }
423 Объявляет — TMap<FName, FLoadTextureInfo> TextureInfoMap;
424 Цикл — for( int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ++ResourceIndex )
426   Объявляет — const FSlateBrush& Brush = *Resources[ResourceIndex];
427   Объявляет — const FName TextureName = Brush.GetResourceName();
428   Если (Brush.GetImageType() != ESlateBrushImageType::Vector && TextureName != NAME_None && !Brush.HasUObject() && !Brush.IsDynamicallyLoaded() && !ResourceMap.Contains(TextureName) )
431     Объявляет — FLoadTextureInfo& Info = TextureInfoMap.FindOrAdd( TextureName );
433     Записывает в Info.Brush значение &Brush
434     Записывает в Info.bSrgb значение (Brush.ImageType != ESlateBrushImageType::Linear)
438     Обновляет Info.bShouldAtlas операцией &= с ( Brush.Tiling == ESlateBrushTileType::NoTile && Info.bSrgb && AtlasSize > 0 )
444 Вызывает FModuleManager::Get().LoadModuleChecked(FName("ImageWrapper"))
446 Объявляет — TArray<FName> TexturesToLoad;
447 Вызывает TextureInfoMap.GenerateKeyArray(TexturesToLoad)
449 Объявляет — const uint32 BytesPerPixel = GPixelFormats[PF_R8G8B8A8].BlockBytes;
450 Вызывает check( BytesPerPixel == 4 )
452 Вызывает ParallelFor( TexturesToLoad.Num(), [&](int32 TextureIndex) { // TextureInfoMap is being accessed multi-threaded, it must not be changed during this phase FName& TextureName = TexturesToLoad[TextureIndex]; FLoadTextureInfo& Info = TextureInfoMap.FindChecked(TextureName); uint32 Width = 0; uint32 Height = 0; TArray<uint8> RawData; Info.bSucceeded = LoadTexture(*Info.Brush, Width, Height, RawData); if ( Info.bSucceeded ) { Info.TextureData = MakeShareable(new FSlateTextureData(Width, Height, BytesPerPixel, MoveTemp(RawData))); const bool bTooLargeForAtlas = (Width >= (uint32)MaxAltasedTextureSize.X || Height >= (uint32)MaxAltasedTextureSize.Y || Width >= AtlasSize || Height >= AtlasSize); Info.bShouldAtlas &= !bTooLargeForAtlas; } }, EParallelForFlags::Unbalanced )
477 Перебор — for (FName& TextureName : TexturesToLoad)
479   Объявляет — FLoadTextureInfo& Info = TextureInfoMap.FindChecked(TextureName);
480   Если (!Info.bSucceeded || !ensureMsgf(Info.TextureData->GetRawBytes().Num() > 0, TEXT("Slate resource: (%s) contains no data"), *TextureName.ToString()))
482     Вызывает TextureInfoMap.Remove(TextureName)
487 Вызывает TextureInfoMap.ValueSort( FCompareFNewTextureInfoByTextureSize() )
489 Цикл — for( TMap<FName,FLoadTextureInfo>::TConstIterator It(TextureInfoMap); It; ++It )
491   Объявляет — const FLoadTextureInfo& Info = It.Value();
492   Объявляет — FName TextureName = It.Key();
494   Вызывает checkSlow( TextureName != NAME_None )
496   Объявляет — FSlateShaderResourceProxy* NewTexture = GenerateTextureResource( Info, TextureName );
498   Вызывает ResourceMap.Add( TextureName, NewTexture )
```

<a id="sym-1573753"></a>

## FSlateRHIResourceManager::CreateTextures::__anon76dc65b40102

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 455 · function

```
FSlateRHIResourceManager::CreateTextures::__anon76dc65b40102(int32 TextureIndex)
```

Лямбда AST · строки 455–472

```
454 Захват лямбды — [&]
457 Объявляет — FName& TextureName = TexturesToLoad[TextureIndex];
458 Объявляет — FLoadTextureInfo& Info = TextureInfoMap.FindChecked(TextureName);
460 Объявляет — uint32 Width = 0;
461 Объявляет — uint32 Height = 0;
462 Объявляет — TArray<uint8> RawData;
463 Записывает в Info.bSucceeded значение LoadTexture(*Info.Brush, Width, Height, RawData)
465 Если ( Info.bSucceeded )
467   Записывает в Info.TextureData значение MakeShareable(new FSlateTextureData(Width, Height, BytesPerPixel, MoveTemp(RawData)))
469   Объявляет — const bool bTooLargeForAtlas = (Width >= (uint32)MaxAltasedTextureSize.X || Height >= (uint32)MaxAltasedTextureSize.Y || Width >= AtlasSize || Height >= AtlasSize);
470   Обновляет Info.bShouldAtlas операцией &= с !bTooLargeForAtlas
```

<a id="sym-1573754"></a>

## FSlateRHIResourceManager::LoadTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 502 · function

```
bool FSlateRHIResourceManager::LoadTexture(const FSlateBrush & InBrush,uint32 & Width,uint32 & Height,TArray<uint8> & DecodedImage)
```

AST · строки 502–507

```
504 Объявляет — FString ResourcePath = GetResourcePath( InBrush );
506 Возвращает LoadTexture(InBrush.GetResourceName(), ResourcePath, Width, Height, DecodedImage)
```

<a id="sym-1573755"></a>

## FSlateRHIResourceManager::LoadTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 514 · function

```
bool FSlateRHIResourceManager::LoadTexture(const FName & TextureName,const FString & ResourcePath,uint32 & OutWidth,uint32 & OutHeight,TArray<uint8> & OutDecodedImage)
```

AST · строки 514–533

```
517 Записывает в OutWidth значение OutHeight = 0
519 Объявляет — FImage Image;
520 Если ( ! FImageUtils::LoadImage(*ResourcePath,Image) )
522   Вызывает UE_CLOGF(!IsRunningCommandlet(), LogSlate, Log, "Could not load file for Slate resource: [%ls] file: [%ls]", *TextureName.ToString(),*ResourcePath )
523   Возвращает false
526 Вызывает Image.ChangeFormat(ERawImageFormat::BGRA8,EGammaSpace::sRGB)
528 Записывает в OutWidth значение Image.SizeX
529 Записывает в OutHeight значение Image.SizeY
530 Записывает в OutDecodedImage значение MoveTemp(Image.RawData)
532 Возвращает true
```

<a id="sym-1573756"></a>

## FSlateRHIResourceManager::GenerateTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 535 · function

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::GenerateTextureResource(const FNewTextureInfo & Info,const FName TextureName)
```

AST · строки 535–598

```
537 Объявляет — FSlateShaderResourceProxy* NewProxy = NULL;
538 Объявляет — const uint32 Width = Info.TextureData->GetWidth();
539 Объявляет — const uint32 Height = Info.TextureData->GetHeight();
541 Если ( Info.bShouldAtlas )
543   Объявляет — const FAtlasedTextureSlot* NewSlot = NULL;
544   Объявляет — FSlateTextureAtlasRHI* Atlas = NULL;
547   Цикл — for( int32 AtlasIndex = 0; AtlasIndex < PrecachedTextureAtlases.Num() && !NewSlot; ++AtlasIndex )
549     Записывает в Atlas значение PrecachedTextureAtlases[AtlasIndex]
550     Записывает в NewSlot значение Atlas->AddTexture( Width, Height, Info.TextureData->GetRawBytes() )
553   Если ( !NewSlot )
555     Вызывает INC_DWORD_STAT_BY(STAT_SlateNumTextureAtlases, 1)
557     Объявляет — bool bCanUpdateAfterInitialization = GIsEditor;
558     Записывает в Atlas значение new FSlateTextureAtlasRHI( AtlasSize, AtlasSize, ESlateTextureAtlasPaddingStyle::DilateBorder, bCanUpdateAfterInitialization)
559     Вызывает PrecachedTextureAtlases.Add( Atlas )
560     Записывает в NewSlot значение PrecachedTextureAtlases.Last()->AddTexture( Width, Height, Info.TextureData->GetRawBytes() )
563   Вызывает check( Atlas && NewSlot )
565   Ветка препроцессора — #if WITH_ATLAS_DEBUGGING
566     Вызывает AtlasDebugData.Add(NewSlot, TextureName)
570   Записывает в NewProxy значение new FSlateShaderResourceProxy
571   Записывает в NewProxy->Resource значение Atlas->GetAtlasTexture()
572   Объявляет — const uint32 Padding = NewSlot->Padding;
573   Записывает в NewProxy->StartUV значение FVector2f((float)(NewSlot->X + Padding) / Atlas->GetWidth(), (float)(NewSlot->Y + Padding) / Atlas->GetHeight())
574   Записывает в NewProxy->SizeUV значение FVector2f( (float)(NewSlot->Width-Padding*2) / Atlas->GetWidth(), (float)(NewSlot->Height-Padding*2) / Atlas->GetHeight() )
575   Записывает в NewProxy->ActualSize значение FIntPoint( Width, Height )
577 Иначе
579   Записывает в NewProxy значение new FSlateShaderResourceProxy
582   Объявляет — FSlateTexture2DRHIRef* Texture = new FSlateTexture2DRHIRef( Width, Height, PF_B8G8R8A8, Info.TextureData, (Info.bSrgb ? TexCreate_SRGB : TexCreate_None) | TexCreate_ShaderResource );
584   Вызывает NonAtlasedTextures.Add( Texture )
586   Вызывает INC_DWORD_STAT_BY( STAT_SlateNumNonAtlasedTextures, 1 )
588   Вызывает BeginInitResource( Texture )
591   Записывает в NewProxy->Resource значение Texture
592   Записывает в NewProxy->StartUV значение FVector2f::ZeroVector
593   Записывает в NewProxy->SizeUV значение FVector2f::UnitVector
594   Записывает в NewProxy->ActualSize значение FIntPoint( Width, Height )
597 Возвращает NewProxy
```

<a id="sym-1573757"></a>

## LoadUObjectForBrush

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 600 · function

```
void LoadUObjectForBrush(const FSlateBrush & InBrush)
```

AST · строки 600–628

```
603 Объявляет — FString Path = InBrush.GetResourceName().ToString();
605 Если (!Path.IsEmpty() && Path.StartsWith(FSlateBrush::UTextureIdentifier()))
607   Объявляет — FString NewPath = Path.RightChop(FSlateBrush::UTextureIdentifier().Len());
608   Объявляет — UObject* TextureObject = LoadObject<UTexture2D>(NULL, *NewPath, NULL, LOAD_None, NULL);
609   Объявляет — FSlateBrush* Brush = const_cast<FSlateBrush*>(&InBrush);
612   Если ( !TextureObject )
614     Вызывает UE_LOGF(LogSlate, Warning, "Error loading UTexture from path: %ls not found", *Path)
615     Записывает в TextureObject значение GEngine->DefaultTexture
617   Иначе
620     Вызывает TextureObject->AddToRoot()
624   Вызывает Brush->SetResourceObject(TextureObject)
626   Вызывает UE_LOGF(LogSlate, Warning, "The texture:// method of loading UTextures for use in Slate is deprecated.  Please convert %ls to a Brush Asset", *Path)
```

<a id="sym-1573758"></a>

## FSlateRHIResourceManager::GetShaderResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 630 · function

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::GetShaderResource(const FSlateBrush & InBrush,FVector2f LocalSize,float DrawScale)
```

AST · строки 630–671

```
632 Вызывает SCOPE_CYCLE_COUNTER( STAT_SlateGetResourceTime )
634 Вызывает checkSlow( IsThreadSafeForSlateRendering() )
636 Объявляет — UObject* ResourceObject = InBrush.GetResourceObject();
637 Объявляет — FSlateShaderResourceProxy* Resource = nullptr;
639 Если (ResourceObject != nullptr && (!IsValidChecked(ResourceObject) || ResourceObject->IsUnreachable() || ResourceObject->HasAnyFlags(RF_BeginDestroyed)))
641   Вызывает UE_LOGF(LogSlate, Warning, "Attempted to access resource for %ls which is pending kill, unreachable or pending destroy", *ResourceObject->GetName())
643 Иначе
645   Если (InBrush.GetImageType() == ESlateBrushImageType::Vector)
647     Записывает в Resource значение GetVectorResource(InBrush, LocalSize, DrawScale)
649   Иначе
649     Если (!InBrush.IsDynamicallyLoaded() && !InBrush.HasUObject())
651       Записывает в Resource значение ResourceMap.FindRef(InBrush.GetResourceName())
653     Иначе
653       Если (ResourceObject && ResourceObject->IsA<UMaterialInterface>())
655         Объявляет — FSlateMaterialResource* MaterialResource = GetMaterialResource(ResourceObject, &InBrush, nullptr, 0);
656         Записывает в Resource значение MaterialResource->GetResourceProxy()
658       Иначе
658         Если (InBrush.IsDynamicallyLoaded() || (InBrush.HasUObject()))
660           Если (InBrush.HasUObject() && ResourceObject == nullptr)
663             Вызывает LoadUObjectForBrush(InBrush)
666           Записывает в Resource значение FindOrCreateDynamicTextureResource(InBrush)
670 Возвращает Resource
```

<a id="sym-1573759"></a>

## FSlateRHIResourceManager::GetFontShaderResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 673 · function

```
FSlateShaderResource * FSlateRHIResourceManager::GetFontShaderResource(int32 InTextureAtlasIndex,FSlateShaderResource * FontTextureAtlas,const class UObject * FontMaterial)
```

AST · строки 673–699

```
675 Если ( FontMaterial == nullptr )
677   Возвращает FontTextureAtlas
679 Иначе
679   Если (!FontMaterial->IsA<UMaterialInterface>())
681     Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
682       Объявляет — FString ErrorMsg = FString::Format(TEXT("Cannot render object '{0}' as a material because it's of type {1} instead of type MaterialInterface. Make sure all materials passed for rendering in slate are Material Interfaces. This is caused by bad user data (a UObject that is not a UMaterialInterface) passed for rendering."), { FontMaterial->GetFullName(), FontMaterial->GetClass()->GetName() });
684       Если (GSlateCheckUObjectRenderResourcesShouldLogFatal)
686         Вызывает UE_LOGF(LogSlate, Fatal, "%ls", *ErrorMsg)
688       Иначе
690         Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
693     Возвращает FontTextureAtlas
695   Иначе
697     Возвращает GetMaterialResource( FontMaterial, nullptr, FontTextureAtlas, InTextureAtlasIndex )
```

<a id="sym-1573760"></a>

## FSlateRHIResourceManager::GetTextureAtlasProvider

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 701 · function

```
ISlateAtlasProvider * FSlateRHIResourceManager::GetTextureAtlasProvider()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 701–704

```
703 Возвращает this
```

<a id="sym-1573761"></a>

## FSlateRHIResourceManager::MakeDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 706 · function

```
TSharedPtr<FSlateDynamicTextureResource> FSlateRHIResourceManager::MakeDynamicTextureResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

AST · строки 706–711

```
709 Объявляет — FSlateTextureDataRef TextureStorage = MakeShareable(new FSlateTextureData(Width, Height, GPixelFormats[PF_B8G8R8A8].BlockBytes, Bytes));
710 Возвращает MakeDynamicTextureResource(ResourceName, TextureStorage)
```

<a id="sym-1573762"></a>

## FSlateRHIResourceManager::MakeDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 713 · function

```
TSharedPtr<FSlateDynamicTextureResource> FSlateRHIResourceManager::MakeDynamicTextureResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

AST · строки 713–753

```
715 Объявляет — TSharedPtr<FSlateDynamicTextureResource> TextureResource;
717 Если (DynamicTextureFreeList.Num() > 0)
719   Записывает в TextureResource значение DynamicTextureFreeList.Pop(EAllowShrinking::No)
721 Иначе
724   Записывает в TextureResource значение MakeShareable(new FSlateDynamicTextureResource(nullptr))
727 Записывает в TextureResource->Proxy->ActualSize значение FIntPoint(TextureData->GetWidth(), TextureData->GetHeight())
730 Вызывает check( TextureData->GetBytesPerPixel() == 4 )
733 Объявляет — FSlateDynamicTextureResource* InTextureResource = TextureResource.Get();
734 Объявляет — FSlateTextureDataPtr InNewTextureData = TextureData;
735 Вызывает ENQUEUE_RENDER_COMMAND(InitNewSlateDynamicTextureResource)( [InTextureResource, InNewTextureData](FRHICommandListImmediate& RHICmdList) { if (InNewTextureData.IsValid()) { // Set the texture to use as the texture we just loaded InTextureResource->RHIRefTexture->SetTextureData(InNewTextureData, PF_B8G8R8A8, TexCreate_SRGB); } // Initialize and link the rendering resource InTextureResource->RHIRefTexture->InitResource(RHICmdList); })
749 Вызывает DynamicResourceMap.AddDynamicTextureResource( ResourceName, TextureResource.ToSharedRef() )
750 Вызывает INC_DWORD_STAT_BY(STAT_SlateNumDynamicTextures, 1)
752 Возвращает TextureResource
```

<a id="sym-1573763"></a>

## FSlateRHIResourceManager::MakeDynamicTextureResource::__anon76dc65b40202

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 737 · function

```
FSlateRHIResourceManager::MakeDynamicTextureResource::__anon76dc65b40202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 737–746

```
736 Захват лямбды — [InTextureResource, InNewTextureData]
738 Если (InNewTextureData.IsValid())
741   Вызывает InTextureResource->RHIRefTexture->SetTextureData(InNewTextureData, PF_B8G8R8A8, TexCreate_SRGB)
745 Вызывает InTextureResource->RHIRefTexture->InitResource(RHICmdList)
```

<a id="sym-1573764"></a>

## FSlateRHIResourceManager::GetDynamicTextureResourceByName

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 755 · function

```
TSharedPtr<FSlateDynamicTextureResource> FSlateRHIResourceManager::GetDynamicTextureResourceByName(FName ResourceName)
```

Возвращает результат DynamicResourceMap.GetDynamicTextureResource с аргументами  ResourceName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–758

```
757 Возвращает DynamicResourceMap.GetDynamicTextureResource( ResourceName )
```

<a id="sym-1573765"></a>

## FSlateRHIResourceManager::MakeDynamicUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 760 · function

```
TSharedPtr<FSlateUTextureResource> FSlateRHIResourceManager::MakeDynamicUTextureResource(UTexture * InTextureObject)
```

AST · строки 760–808

```
763 Объявляет — TSharedPtr<FSlateUTextureResource> TextureResource;
766 Объявляет — FNewTextureInfo Info;
768 Объявляет — bool bUsingDeprecatedUTexturePath = false;
770 Объявляет — bool bSucceeded = false;
771 Если ( InTextureObject != NULL )
773   Записывает в TextureResource значение DynamicResourceMap.GetUTextureResource( InTextureObject )
774   Если ( TextureResource.IsValid() )
777     Возвращает TextureResource
780   Записывает в bSucceeded значение true
783 Если ( bSucceeded )
786   Если (UTextureFreeList.Num() > 0)
788     Записывает в TextureResource значение UTextureFreeList.Pop(EAllowShrinking::No)
789     Вызывает TextureResource->UpdateTexture(InTextureObject)
791   Иначе
794     Записывает в TextureResource значение MakeShareable(new FSlateUTextureResource(InTextureObject))
797   Записывает в TextureResource->Proxy->ActualSize значение FIntPoint(FMath::TruncToInt32(InTextureObject->GetSurfaceWidth()), FMath::TruncToInt32(InTextureObject->GetSurfaceHeight()))
799 Иначе
802   Записывает в TextureResource значение FSlateUTextureResource::NullResource
805 Вызывает DynamicResourceMap.AddUTextureResource(InTextureObject, TextureResource.ToSharedRef())
807 Возвращает TextureResource
```

<a id="sym-1573766"></a>

## FSlateRHIResourceManager::FindOrCreateDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 811 · function

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::FindOrCreateDynamicTextureResource(const FSlateBrush & InBrush)
```

AST · строки 811–912

```
813 Вызывает checkSlow( IsThreadSafeForSlateRendering() )
815 Объявляет — const FName ResourceName = InBrush.GetResourceName();
816 Если ( ResourceName.IsValid() && ResourceName != NAME_None )
818   Если ( UObject* ResourceObject = InBrush.GetResourceObject() )
820     Если ( UTexture* TextureObject = Cast<UTexture>(ResourceObject) )
822       Объявляет — TSharedPtr<FSlateUTextureResource> TextureResource = DynamicResourceMap.GetUTextureResource(TextureObject);
824       Если ( !TextureResource.IsValid() )
826         Записывает в TextureResource значение MakeDynamicUTextureResource(TextureObject)
827         Если ( TextureResource.IsValid() )
829           Вызывает INC_DWORD_STAT_BY(STAT_SlateNumDynamicTextures, 1)
833       Если ( TextureResource.IsValid() && TextureResource->GetTextureObject() && TextureResource->GetTextureObject()->GetResource())
835         Вызывает TextureResource->UpdateTexture(TextureObject)
836         Возвращает TextureResource->Proxy
839     Иначе
839       Если ( ISlateTextureAtlasInterface* AtlasedTextureObject = Cast<ISlateTextureAtlasInterface>(ResourceObject) )
841         Объявляет — const FSlateAtlasData& AtlasData = AtlasedTextureObject->GetSlateAtlasData();
842         Если ( AtlasData.AtlasTexture )
844           Объявляет — TSharedPtr<FSlateAtlasedTextureResource> AtlasResource = DynamicResourceMap.GetAtlasedTextureResource(AtlasData.AtlasTexture);
846           Если ( !AtlasResource.IsValid() )
848             Записывает в AtlasResource значение MakeShareable(new FSlateAtlasedTextureResource(AtlasData.AtlasTexture))
849             Вызывает DynamicResourceMap.AddAtlasedTextureResource(AtlasData.AtlasTexture, AtlasResource.ToSharedRef())
852           Объявляет — FSlateShaderResourceProxy* AtlasedProxy = AtlasResource->FindOrCreateAtlasedProxy(ResourceObject, AtlasData);
854           Возвращает AtlasedProxy
857         Возвращает nullptr
859       Иначе
861         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
862           Объявляет — static TSet<UObject*> FailedTextures;
863           Если ( !FailedTextures.Contains(ResourceObject) )
865             Вызывает FailedTextures.Add(ResourceObject)
867             Если (IsValid(ResourceObject))
869               Вызывает ensureMsgf(false, TEXT("Slate RHI Error - Invalid Texture2D, ResourceName: '%s', Path: '%s', Class: '%s'"), *ResourceName.ToString(), *ResourceObject->GetFullName(), *ResourceObject->GetClass()->GetName())
874             Иначе
876               Вызывает ensureMsgf(false, TEXT("Slate RHI Error - Invalid Texture2D, ResourceName: '%s'. UObject not valid."), *ResourceName.ToString())
879           Записывает в ResourceObject значение GetBadResourceTexture()
880           Ветка препроцессора — #else
881             Возвращает nullptr
885   Иначе
887     Объявляет — TSharedPtr<FSlateDynamicTextureResource> TextureResource = DynamicResourceMap.GetDynamicTextureResource( ResourceName );
889     Если ( !TextureResource.IsValid() )
891       Объявляет — uint32 Width;
892       Объявляет — uint32 Height;
893       Объявляет — TArray<uint8> RawData;
896       Объявляет — bool bSucceeded = LoadTexture(ResourceName, ResourceName.ToString(), Width, Height, RawData);
897       Если (bSucceeded)
899         Записывает в TextureResource значение MakeDynamicTextureResource(ResourceName, Width, Height, RawData)
903     Если (TextureResource.IsValid())
905       Возвращает TextureResource->Proxy
911 Возвращает nullptr
```

<a id="sym-1573767"></a>

## FSlateRHIResourceManager::GetMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 914 · function

```
FSlateMaterialResource * FSlateRHIResourceManager::GetMaterialResource(const UObject * InMaterial,const FSlateBrush * InBrush,FSlateShaderResource * TextureMask,int32 InMaskKey)
```

AST · строки 914–946

```
916 Вызывает checkSlow(IsThreadSafeForSlateRendering())
918 Объявляет — const UMaterialInterface* Material = CastChecked<UMaterialInterface>(InMaterial);
920 Объявляет — FVector2f ImageSize = InBrush ? UE::Slate::CastToVector2f(InBrush->ImageSize) : FVector2f::ZeroVector;
921 Объявляет — FMaterialKey Key(Material, ImageSize, InMaskKey);
923 Объявляет — TSharedPtr<FSlateMaterialResource> MaterialResource = DynamicResourceMap.GetMaterialResource(Key);
924 Если (!MaterialResource.IsValid())
927   Если (MaterialResourceFreeList.Num() > 0)
929     Записывает в MaterialResource значение MaterialResourceFreeList.Pop()
930     Вызывает ensure(MaterialResource->GetResourceProxy() == nullptr)
931     Вызывает MaterialResource->UpdateMaterial( *Material, ImageSize, TextureMask )
933   Иначе
935     Записывает в MaterialResource значение MakeShareable(new FSlateMaterialResource(*Material, ImageSize, TextureMask))
938   Вызывает DynamicResourceMap.AddMaterialResource(Key, MaterialResource.ToSharedRef())
940 Иначе
942   Вызывает MaterialResource->UpdateMaterial( *Material, ImageSize, TextureMask )
945 Возвращает MaterialResource.Get()
```

<a id="sym-1573768"></a>

## FSlateRHIResourceManager::GetVectorResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 948 · function

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::GetVectorResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

Возвращает результат VectorGraphicsCache->GetShaderResource с аргументами Brush, LocalSize, DrawScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–951

```
950 Возвращает VectorGraphicsCache->GetShaderResource(Brush, LocalSize, DrawScale)
```

<a id="sym-1573769"></a>

## FSlateRHIResourceManager::OnAppExit

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 953 · function

```
void FSlateRHIResourceManager::OnAppExit()
```

AST · строки 953–962

```
955 Вызывает FlushRenderingCommands()
957 Вызывает ReleaseResources()
959 Вызывает FlushRenderingCommands()
961 Вызывает DeleteResources()
```

<a id="sym-1573770"></a>

## FSlateRHIResourceManager::ContainsTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 964 · function

```
bool FSlateRHIResourceManager::ContainsTexture(const FName & ResourceName) const
```

Возвращает результат ResourceMap.Contains с аргументами  ResourceName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–967

```
966 Возвращает ResourceMap.Contains( ResourceName )
```

<a id="sym-1573771"></a>

## FSlateRHIResourceManager::ReleaseDynamicResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 969 · function

```
void FSlateRHIResourceManager::ReleaseDynamicResource(const FSlateBrush & InBrush)
```

AST · строки 969–1032

```
971 Вызывает checkSlow(IsThreadSafeForSlateRendering())
974 Если ( InBrush.HasUObject() || InBrush.IsDynamicallyLoaded() )
977   Записывает в InBrush.ResourceHandle значение FSlateResourceHandle()
979   Объявляет — FName ResourceName = InBrush.GetResourceName();
981   Объявляет — UObject* ResourceObject = InBrush.GetResourceObject();
983   Если ( ResourceObject && DynamicResourceMap.GetNumObjectResources() > 0 )
985     Объявляет — TSharedPtr<FSlateUTextureResource> TextureResource = DynamicResourceMap.GetUTextureResource(Cast<UTexture>(ResourceObject));
987     Если (TextureResource.IsValid())
990       Вызывает DynamicResourceMap.RemoveUTextureResource(TextureResource->GetTextureObject())
991       Вызывает TextureResource->ResetTexture()
992       Вызывает UTextureFreeList.Add(TextureResource)
994       Вызывает DEC_DWORD_STAT_BY(STAT_SlateNumDynamicTextures, 1)
996     Иначе
998       Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(ResourceObject);
1000       Объявляет — FMaterialKey Key(Material, UE::Slate::CastToVector2f(InBrush.ImageSize), 0);
1002       Объявляет — TSharedPtr<FSlateMaterialResource> MaterialResource = DynamicResourceMap.GetMaterialResource(Key);
1004       Вызывает DynamicResourceMap.RemoveMaterialResource(Key)
1006       Если (MaterialResource.IsValid())
1008         Вызывает MaterialResource->ResetMaterial()
1009         Вызывает MaterialResourceFreeList.Add( MaterialResource )
1013   Иначе
1013     Если ( !ResourceObject )
1015       Объявляет — TSharedPtr<FSlateDynamicTextureResource> TextureResource = DynamicResourceMap.GetDynamicTextureResource(ResourceName);
1018       Если (TextureResource.IsValid() && (!TextureResource->Proxy || TextureResource->Proxy->HandleData.IsUnique() || !TextureResource->Proxy->HandleData.IsValid()))
1021         Вызывает BeginReleaseResource(TextureResource->RHIRefTexture)
1024         Вызывает DynamicResourceMap.RemoveDynamicTextureResource(ResourceName)
1026         Вызывает DynamicTextureFreeList.Add( TextureResource )
1028         Вызывает DEC_DWORD_STAT_BY(STAT_SlateNumDynamicTextures, 1)
```

<a id="sym-1573772"></a>

## FSlateRHIResourceManager::LoadUsedTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1034 · function

```
void FSlateRHIResourceManager::LoadUsedTextures()
```

AST · строки 1034–1040

```
1036 Объявляет — TArray< const FSlateBrush* > Resources;
1037 Вызывает FSlateStyleRegistry::GetAllResources( Resources )
1039 Вызывает CreateTextures( Resources )
```

<a id="sym-1573773"></a>

## FSlateRHIResourceManager::LoadStyleResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1042 · function

```
void FSlateRHIResourceManager::LoadStyleResources(const ISlateStyle & Style)
```

AST · строки 1042–1048

```
1044 Объявляет — TArray< const FSlateBrush* > Resources;
1045 Вызывает Style.GetResources( Resources )
1047 Вызывает CreateTextures( Resources )
```

<a id="sym-1573774"></a>

## FSlateRHIResourceManager::UpdateTextureAtlases

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1050 · function

```
void FSlateRHIResourceManager::UpdateTextureAtlases()
```

AST · строки 1050–1058

```
1052 Цикл — for( int32 AtlasIndex = 0; AtlasIndex < PrecachedTextureAtlases.Num(); ++AtlasIndex )
1054   Вызывает PrecachedTextureAtlases[AtlasIndex]->ConditionalUpdateTexture()
1057 Вызывает VectorGraphicsCache->UpdateCache()
```

<a id="sym-1573775"></a>

## FSlateRHIResourceManager::ConditionalFlushAtlases

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1061 · function

```
void FSlateRHIResourceManager::ConditionalFlushAtlases()
```

Передаёт управление VectorGraphicsCache->ConditionalFlushCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1061–1064

```
1063 Вызывает VectorGraphicsCache->ConditionalFlushCache()
```

<a id="sym-1573776"></a>

## FSlateRHIResourceManager::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1066 · function

```
void FSlateRHIResourceManager::ReleaseResources()
```

AST · строки 1066–1088

```
1068 Вызывает checkSlow( IsThreadSafeForSlateRendering() )
1070 Цикл — for( int32 AtlasIndex = 0; AtlasIndex < PrecachedTextureAtlases.Num(); ++AtlasIndex )
1072   Вызывает PrecachedTextureAtlases[AtlasIndex]->ReleaseResources()
1075 Цикл — for( int32 ResourceIndex = 0; ResourceIndex < NonAtlasedTextures.Num(); ++ResourceIndex )
1077   Вызывает BeginReleaseResource( NonAtlasedTextures[ResourceIndex] )
1080 Вызывает DynamicResourceMap.ReleaseResources()
1082 Если (VectorGraphicsCache != nullptr)
1084   Вызывает VectorGraphicsCache->ReleaseResources()
```

<a id="sym-1573777"></a>

## FSlateRHIResourceManager::DeleteBrushResourcesCommand

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1090 · function

```
void FSlateRHIResourceManager::DeleteBrushResourcesCommand()
```

AST · строки 1090–1097

```
1092 Вызывает FlushRenderingCommands()
1094 Объявляет — FScopeLock ScopeLock(&ResourceCriticalSection);
1096 Вызывает DeleteUObjectBrushResources()
```

<a id="sym-1573778"></a>

## FSlateRHIResourceManager::DeleteResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1099 · function

```
void FSlateRHIResourceManager::DeleteResources()
```

AST · строки 1099–1128

```
1101 Объявляет — FScopeLock ScopeLock(&ResourceCriticalSection);
1103 Цикл — for( int32 AtlasIndex = 0; AtlasIndex < PrecachedTextureAtlases.Num(); ++AtlasIndex )
1105   Операция — delete PrecachedTextureAtlases[AtlasIndex]
1108 Цикл — for( int32 ResourceIndex = 0; ResourceIndex < NonAtlasedTextures.Num(); ++ResourceIndex )
1110   Операция — delete NonAtlasedTextures[ResourceIndex]
1113 Вызывает SET_DWORD_STAT(STAT_SlateNumNonAtlasedTextures, 0)
1114 Вызывает SET_DWORD_STAT(STAT_SlateNumTextureAtlases, 0)
1115 Вызывает SET_DWORD_STAT(STAT_SlateNumDynamicTextures, 0)
1117 Вызывает PrecachedTextureAtlases.Empty()
1118 Вызывает NonAtlasedTextures.Empty()
1119 Вызывает DynamicTextureFreeList.Empty()
1121 Вызывает VectorGraphicsCache.Reset()
1124 Вызывает ClearTextureMap()
1126 Вызывает DeleteUObjectBrushResources()
```

<a id="sym-1573779"></a>

## FSlateRHIResourceManager::DeleteUObjectBrushResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1130 · function

```
void FSlateRHIResourceManager::DeleteUObjectBrushResources()
```

AST · строки 1130–1135

```
1132 Вызывает DynamicResourceMap.Empty()
1133 Вызывает MaterialResourceFreeList.Empty()
1134 Вызывает UTextureFreeList.Empty()
```

<a id="sym-1573780"></a>

## FSlateRHIResourceManager::ReloadTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1137 · function

```
void FSlateRHIResourceManager::ReloadTextures()
```

AST · строки 1137–1154

```
1139 Вызывает checkSlow( IsThreadSafeForSlateRendering() )
1142 Вызывает ReleaseResources()
1145 Вызывает FlushRenderingCommands()
1148 Вызывает DeleteResources()
1150 Вызывает CreateVectorGraphicsCache()
1153 Вызывает LoadUsedTextures()
```

<a id="sym-1573781"></a>

## FSlateRHIResourceManager::GetBadResourceTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1156 · function

```
UTexture * FSlateRHIResourceManager::GetBadResourceTexture()
```

AST · строки 1156–1165

```
1158 Если ( BadResourceTexture == nullptr )
1160   Записывает в BadResourceTexture значение FImageUtils::CreateCheckerboardTexture(FColor(255, 0, 255), FColor(255, 255, 0))
1161   Вызывает BadResourceTexture->AddToRoot()
1164 Возвращает BadResourceTexture
```

<a id="sym-1573782"></a>

## FSlateRHIResourceManager::GetSceneCount

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1168 · function

```
int32 FSlateRHIResourceManager::GetSceneCount()
```

AST · строки 1168–1172

```
1170 Вызывает checkSlow(IsInRenderingThread())
1171 Возвращает ActiveScenes.Num()
```

<a id="sym-1573783"></a>

## FSlateRHIResourceManager::GetSceneAt

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1174 · function

```
FSceneInterface * FSlateRHIResourceManager::GetSceneAt(int32 Index)
```

AST · строки 1174–1178

```
1176 Вызывает checkSlow(IsInRenderingThread())
1177 Возвращает ActiveScenes[Index]
```

<a id="sym-1573784"></a>

## FSlateRHIResourceManager::AddSceneAt

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1180 · function

```
void FSlateRHIResourceManager::AddSceneAt(FSceneInterface * Scene,int32 Index)
```

AST · строки 1180–1188

```
1182 Вызывает checkSlow(IsInRenderingThread())
1183 Если (ActiveScenes.Num() <= Index)
1185   Вызывает ActiveScenes.SetNumZeroed(Index + 1)
1187 Записывает в ActiveScenes[Index] значение Scene
```

<a id="sym-1573785"></a>

## FSlateRHIResourceManager::ClearScenes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.cpp, строка 1190 · function

```
void FSlateRHIResourceManager::ClearScenes()
```

AST · строки 1190–1194

```
1192 Вызывает checkSlow(IsInRenderingThread())
1193 Вызывает ActiveScenes.Empty()
```

<a id="sym-1573786"></a>

## FMaterialKey::FMaterialKey

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 37 · function

```
FMaterialKey::FMaterialKey(const UMaterialInterface * InMaterial,const FVector2f InImageSize,int32 InMaskKey)
```

AST · строки 37–41

```
38 Инициализирует — : Material(InMaterial) , ImageSize(InImageSize) , MaskKey(InMaskKey)
41 Пустое тело функции.
```

<a id="sym-1573787"></a>

## operator ==

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 43 · function

```
bool operator ==(const FMaterialKey & Lhs,const FMaterialKey & Rhs)
```

AST · строки 43–46

```
45 Возвращает Lhs.Material == Rhs.Material && Lhs.ImageSize == Rhs.ImageSize && Lhs.MaskKey == Rhs.MaskKey
```

<a id="sym-1573788"></a>

## GetTypeHash

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 48 · function

```
uint32 GetTypeHash(const FMaterialKey & Key)
```

AST · строки 48–51

```
50 Возвращает HashCombine(GetTypeHash(Key.Material), HashCombine(GetTypeHash(Key.ImageSize), Key.MaskKey))
```

<a id="sym-1573789"></a>

## FDynamicResourceMap::FDynamicResourceMap

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 57 · prototype

```
FDynamicResourceMap::FDynamicResourceMap()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573720)

<a id="sym-1573790"></a>

## FDynamicResourceMap::GetDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 59 · prototype

```
TSharedPtr<FSlateDynamicTextureResource> FDynamicResourceMap::GetDynamicTextureResource(FName ResourceName) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573721)

<a id="sym-1573791"></a>

## FDynamicResourceMap::GetUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 61 · prototype

```
TSharedPtr<FSlateUTextureResource> FDynamicResourceMap::GetUTextureResource(UTexture * TextureObject) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573722)

<a id="sym-1573792"></a>

## FDynamicResourceMap::GetAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 63 · prototype

```
TSharedPtr<FSlateAtlasedTextureResource> FDynamicResourceMap::GetAtlasedTextureResource(UTexture * InObject) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573723)

<a id="sym-1573793"></a>

## FDynamicResourceMap::GetMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 65 · prototype

```
TSharedPtr<FSlateMaterialResource> FDynamicResourceMap::GetMaterialResource(const FMaterialKey & InKey) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573724)

<a id="sym-1573794"></a>

## FDynamicResourceMap::AddUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 67 · prototype

```
void FDynamicResourceMap::AddUTextureResource(UTexture * TextureObject,TSharedRef<FSlateUTextureResource> InResource)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573726)

<a id="sym-1573795"></a>

## FDynamicResourceMap::RemoveUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 68 · prototype

```
void FDynamicResourceMap::RemoveUTextureResource(UTexture * TextureObject)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573729)

<a id="sym-1573796"></a>

## FDynamicResourceMap::AddDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 70 · prototype

```
void FDynamicResourceMap::AddDynamicTextureResource(FName ResourceName,TSharedRef<FSlateDynamicTextureResource> InResource)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573725)

<a id="sym-1573797"></a>

## FDynamicResourceMap::RemoveDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 71 · prototype

```
void FDynamicResourceMap::RemoveDynamicTextureResource(FName ResourceName)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573728)

<a id="sym-1573798"></a>

## FDynamicResourceMap::AddMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 73 · prototype

```
void FDynamicResourceMap::AddMaterialResource(const FMaterialKey & InKey,TSharedRef<FSlateMaterialResource> InResource)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573727)

<a id="sym-1573799"></a>

## FDynamicResourceMap::RemoveMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 74 · prototype

```
void FDynamicResourceMap::RemoveMaterialResource(const FMaterialKey & InKey)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573730)

<a id="sym-1573800"></a>

## FDynamicResourceMap::AddAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 76 · prototype

```
void FDynamicResourceMap::AddAtlasedTextureResource(UTexture * TextureObject,TSharedRef<FSlateAtlasedTextureResource> InResource)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573731)

<a id="sym-1573801"></a>

## FDynamicResourceMap::RemoveAtlasedTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 77 · prototype

```
void FDynamicResourceMap::RemoveAtlasedTextureResource(UTexture * TextureObject)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573732)

<a id="sym-1573802"></a>

## FDynamicResourceMap::FindOrCreateAtlasedProxy

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 79 · prototype

```
FSlateShaderResourceProxy * FDynamicResourceMap::FindOrCreateAtlasedProxy(UObject * InObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1573803"></a>

## FDynamicResourceMap::Empty

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 81 · prototype

```
void FDynamicResourceMap::Empty()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573733)

<a id="sym-1573804"></a>

## FDynamicResourceMap::EmptyUTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 83 · prototype

```
void FDynamicResourceMap::EmptyUTextureResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573735)

<a id="sym-1573805"></a>

## FDynamicResourceMap::EmptyMaterialResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 84 · prototype

```
void FDynamicResourceMap::EmptyMaterialResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573736)

<a id="sym-1573806"></a>

## FDynamicResourceMap::EmptyDynamicTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 85 · prototype

```
void FDynamicResourceMap::EmptyDynamicTextureResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573734)

<a id="sym-1573807"></a>

## FDynamicResourceMap::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 87 · prototype

```
void FDynamicResourceMap::ReleaseResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573737)

<a id="sym-1573808"></a>

## FDynamicResourceMap::GetNumObjectResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 89 · function

```
uint32 FDynamicResourceMap::GetNumObjectResources() const
```

AST · строки 89–89

```
89 Возвращает TextureMap.Num() + MaterialMap.Num()
```

<a id="sym-1573809"></a>

## FDynamicResourceMap::RemoveExpiredTextureResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 92 · prototype

```
void FDynamicResourceMap::RemoveExpiredTextureResources(TArray<TSharedPtr<FSlateUTextureResource>> & RemovedTextures)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573738)

<a id="sym-1573810"></a>

## FDynamicResourceMap::RemoveExpiredMaterialResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 93 · prototype

```
void FDynamicResourceMap::RemoveExpiredMaterialResources(TArray<TSharedPtr<FSlateMaterialResource>> & RemovedMaterials)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573739)

<a id="sym-1573811"></a>

## FSlateRHIResourceManager::FSlateRHIResourceManager

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 117 · prototype

```
FSlateRHIResourceManager::FSlateRHIResourceManager()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573740)

<a id="sym-1573812"></a>

## FSlateRHIResourceManager::~FSlateRHIResourceManager

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 118 · prototype

```
FSlateRHIResourceManager::~FSlateRHIResourceManager()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573741)

<a id="sym-1573813"></a>

## FSlateRHIResourceManager::GetNumAtlasPages

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 121 · prototype

```
int32 FSlateRHIResourceManager::GetNumAtlasPages() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573747)

Комментарий исходника

```
ISlateAtlasProvider interface
```

<a id="sym-1573814"></a>

## FSlateRHIResourceManager::GetAtlasPageResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 122 · prototype

```
FSlateShaderResource * FSlateRHIResourceManager::GetAtlasPageResource(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573748)

<a id="sym-1573815"></a>

## FSlateRHIResourceManager::IsAtlasPageResourceAlphaOnly

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 123 · prototype

```
bool FSlateRHIResourceManager::IsAtlasPageResourceAlphaOnly(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573749)

<a id="sym-1573816"></a>

## FSlateRHIResourceManager::GetAtlasSlotInfoAtPosition

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 125 · prototype

```
FAtlasSlotInfo FSlateRHIResourceManager::GetAtlasSlotInfoAtPosition(FIntPoint InPosition,int32 AtlasIndex) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573750)

<a id="sym-1573817"></a>

## FSlateRHIResourceManager::GetTickableTickType

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 129 · function

```
ETickableTickType FSlateRHIResourceManager::GetTickableTickType() const
```

AST · строки 129–129

```
129 Возвращает ETickableTickType::Always
```

<a id="sym-1573818"></a>

## FSlateRHIResourceManager::IsTickableWhenPaused

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 130 · function

```
bool FSlateRHIResourceManager::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-1573819"></a>

## FSlateRHIResourceManager::IsTickableInEditor

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 131 · function

```
bool FSlateRHIResourceManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–131

```
131 Возвращает true
```

<a id="sym-1573820"></a>

## FSlateRHIResourceManager::GetStatId

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 132 · function

```
TStatId FSlateRHIResourceManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FSlateRHIResourceManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FSlateRHIResourceManager, STATGROUP_Tickables)
```

<a id="sym-1573821"></a>

## FSlateRHIResourceManager::Tick

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 133 · prototype

```
void FSlateRHIResourceManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573751)

<a id="sym-1573822"></a>

## FSlateRHIResourceManager::LoadUsedTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 139 · prototype

```
void FSlateRHIResourceManager::LoadUsedTextures()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573772)

Комментарий исходника

```
Loads and creates rendering resources for all used textures.  
In this implementation all textures must be known at startup time or they will not be found
```

<a id="sym-1573823"></a>

## FSlateRHIResourceManager::LoadStyleResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 141 · prototype

```
void FSlateRHIResourceManager::LoadStyleResources(const ISlateStyle & Style)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573773)

<a id="sym-1573824"></a>

## FSlateRHIResourceManager::UpdateTextureAtlases

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 146 · prototype

```
void FSlateRHIResourceManager::UpdateTextureAtlases()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573774)

Комментарий исходника

```
Updates texture atlases if needed
```

<a id="sym-1573825"></a>

## FSlateRHIResourceManager::ConditionalFlushAtlases

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 147 · prototype

```
void FSlateRHIResourceManager::ConditionalFlushAtlases()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573775)

<a id="sym-1573826"></a>

## FSlateRHIResourceManager::GetShaderResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 150 · prototype

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::GetShaderResource(const FSlateBrush & InBrush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573758)

Комментарий исходника

```
FSlateShaderResourceManager interface
```

<a id="sym-1573827"></a>

## FSlateRHIResourceManager::GetFontShaderResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 151 · prototype

```
FSlateShaderResource * FSlateRHIResourceManager::GetFontShaderResource(int32 InTextureAtlasIndex,FSlateShaderResource * FontTextureAtlas,const class UObject * FontMaterial)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573759)

<a id="sym-1573828"></a>

## FSlateRHIResourceManager::GetTextureAtlasProvider

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 152 · prototype

```
ISlateAtlasProvider * FSlateRHIResourceManager::GetTextureAtlasProvider()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573760)

<a id="sym-1573829"></a>

## FSlateRHIResourceManager::MakeDynamicUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 159 · prototype

```
TSharedPtr<FSlateUTextureResource> FSlateRHIResourceManager::MakeDynamicUTextureResource(UTexture * InTextureObject)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573765)

Комментарий исходника

```
Makes a dynamic texture resource and begins use of it

@param InTextureObject	The texture object to create the resource from
```

<a id="sym-1573830"></a>

## FSlateRHIResourceManager::MakeDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 169 · prototype

```
TSharedPtr<FSlateDynamicTextureResource> FSlateRHIResourceManager::MakeDynamicTextureResource(FName ResourceName,uint32 Width,uint32 Height,const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573761)

Комментарий исходника

```
Makes a dynamic texture resource and begins use of it

@param ResourceName			The name identifier of the resource
@param Width					The width of the resource
@param Height				The height of the resource
@param Bytes					The payload containing the resource
```

<a id="sym-1573831"></a>

## FSlateRHIResourceManager::MakeDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 171 · prototype

```
TSharedPtr<FSlateDynamicTextureResource> FSlateRHIResourceManager::MakeDynamicTextureResource(FName ResourceName,FSlateTextureDataRef TextureData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573762)

<a id="sym-1573832"></a>

## FSlateRHIResourceManager::GetDynamicTextureResourceByName

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 178 · prototype

```
TSharedPtr<FSlateDynamicTextureResource> FSlateRHIResourceManager::GetDynamicTextureResourceByName(FName ResourceName)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573764)

Комментарий исходника

```
Find a dynamic texture resource 

@param ResourceName			The name identifier of the resource
```

<a id="sym-1573833"></a>

## FSlateRHIResourceManager::ContainsTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 183 · prototype

```
bool FSlateRHIResourceManager::ContainsTexture(const FName & ResourceName) const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573770)

Комментарий исходника

```
Returns true if a texture resource with the passed in resource name is available
```

<a id="sym-1573834"></a>

## FSlateRHIResourceManager::ReleaseDynamicResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 186 · prototype

```
void FSlateRHIResourceManager::ReleaseDynamicResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573771)

Комментарий исходника

```
Releases a specific dynamic resource
```

<a id="sym-1573835"></a>

## FSlateRHIResourceManager::LoadTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 193 · prototype

```
bool FSlateRHIResourceManager::LoadTexture(const FName & TextureName,const FString & ResourcePath,uint32 & Width,uint32 & Height,TArray<uint8> & DecodedImage)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573755)

Комментарий исходника

```
Creates a new texture from the given texture name

@param TextureName	The name of the texture to load
```

<a id="sym-1573836"></a>

## FSlateRHIResourceManager::LoadTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 194 · prototype

```
bool FSlateRHIResourceManager::LoadTexture(const FSlateBrush & InBrush,uint32 & Width,uint32 & Height,TArray<uint8> & DecodedImage)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573754)

<a id="sym-1573837"></a>

## FSlateRHIResourceManager::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 200 · prototype

```
void FSlateRHIResourceManager::ReleaseResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573776)

Комментарий исходника

```
Releases rendering resources
```

<a id="sym-1573838"></a>

## FSlateRHIResourceManager::ReloadTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 207 · prototype

```
void FSlateRHIResourceManager::ReloadTextures()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573780)

Комментарий исходника

```
Reloads texture resources for all used textures.  

@param InExtraResources     Optional list of textures to create that aren't in the style.
```

<a id="sym-1573839"></a>

## FSlateRHIResourceManager::GetSceneCount

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 209 · prototype

```
int32 FSlateRHIResourceManager::GetSceneCount()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573782)

<a id="sym-1573840"></a>

## FSlateRHIResourceManager::GetSceneAt

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 210 · prototype

```
FSceneInterface * FSlateRHIResourceManager::GetSceneAt(int32 Index)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573783)

<a id="sym-1573841"></a>

## FSlateRHIResourceManager::AddSceneAt

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 211 · prototype

```
void FSlateRHIResourceManager::AddSceneAt(FSceneInterface * Scene,int32 Index)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573784)

<a id="sym-1573842"></a>

## FSlateRHIResourceManager::ClearScenes

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 212 · prototype

```
void FSlateRHIResourceManager::ClearScenes()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573785)

<a id="sym-1573843"></a>

## FSlateRHIResourceManager::GetResourceCriticalSection

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 214 · function

```
FCriticalSection * FSlateRHIResourceManager::GetResourceCriticalSection()
```

Применяет унарный оператор & к ResourceCriticalSection и возвращает результат.

AST · строки 214–214

```
214 Возвращает &ResourceCriticalSection
```

<a id="sym-1573844"></a>

## FSlateRHIResourceManager::CreateVectorGraphicsCache

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 217 · prototype

```
void FSlateRHIResourceManager::CreateVectorGraphicsCache()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573742)

<a id="sym-1573845"></a>

## FSlateRHIResourceManager::OnPreGarbageCollect

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 219 · prototype

```
void FSlateRHIResourceManager::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573743)

<a id="sym-1573846"></a>

## FSlateRHIResourceManager::OnPostGarbageCollect

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 220 · prototype

```
void FSlateRHIResourceManager::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573744)

<a id="sym-1573847"></a>

## FSlateRHIResourceManager::TryToCleanupExpiredResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 222 · prototype

```
void FSlateRHIResourceManager::TryToCleanupExpiredResources(bool bForceCleanup)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573745)

<a id="sym-1573848"></a>

## FSlateRHIResourceManager::CleanupExpiredResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 223 · prototype

```
void FSlateRHIResourceManager::CleanupExpiredResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573746)

<a id="sym-1573849"></a>

## FSlateRHIResourceManager::DeleteResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 228 · prototype

```
void FSlateRHIResourceManager::DeleteResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573778)

Комментарий исходника

```
Deletes resources created by the manager
```

<a id="sym-1573850"></a>

## FSlateRHIResourceManager::DeleteUObjectBrushResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 233 · prototype

```
void FSlateRHIResourceManager::DeleteUObjectBrushResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573779)

Комментарий исходника

```
Deletes re-creatable brush resources - a soft reset.
```

<a id="sym-1573851"></a>

## FSlateRHIResourceManager::DeleteBrushResourcesCommand

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 238 · prototype

```
void FSlateRHIResourceManager::DeleteBrushResourcesCommand()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573777)

Комментарий исходника

```
Debugging command to try forcing a refresh of UObject brushes.
```

<a id="sym-1573852"></a>

## FSlateRHIResourceManager::CreateTextures

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 245 · prototype

```
void FSlateRHIResourceManager::CreateTextures(const TArray<const FSlateBrush * > & Resources)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573752)

Комментарий исходника

```
Creates textures from files on disk and atlases them if possible

@param Resources	The brush resources to load images for
```

<a id="sym-1573853"></a>

## FSlateRHIResourceManager::GenerateTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 252 · prototype

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::GenerateTextureResource(const FNewTextureInfo & Info,const FName TextureName)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573756)

Комментарий исходника

```
Generates rendering resources for a texture

@param Info	Information on how to generate the texture
```

<a id="sym-1573854"></a>

## FSlateRHIResourceManager::FindOrCreateDynamicTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 260 · prototype

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::FindOrCreateDynamicTextureResource(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573766)

Комментарий исходника

```
Returns a texture rendering resource from for a dynamically loaded texture or utexture object
Note: this will load the UTexture or image if needed 

@param InBrush	Slate brush for the dynamic resource
```

<a id="sym-1573855"></a>

## FSlateRHIResourceManager::GetMaterialResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 267 · prototype

```
FSlateMaterialResource * FSlateRHIResourceManager::GetMaterialResource(const UObject * InMaterial,const FSlateBrush * InBrush,FSlateShaderResource * TextureMask,int32 InMaskKey)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573767)

Комментарий исходника

```
Returns a rendering resource for a material

@param InMaterial	The material object
```

<a id="sym-1573856"></a>

## FSlateRHIResourceManager::GetVectorResource

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 276 · prototype

```
FSlateShaderResourceProxy * FSlateRHIResourceManager::GetVectorResource(const FSlateBrush & Brush,FVector2f LocalSize,float DrawScale)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573768)

Комментарий исходника

```
Returns a rendering resource for a brush that generates ector graphics (may generate it internally)

@param InBrush	The brush to with texture to get
@param LocalSize	The unscaled local size of the final image
@param DrawScale	Any scaling applied to the final image
```

<a id="sym-1573857"></a>

## FSlateRHIResourceManager::OnAppExit

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 281 · prototype

```
void FSlateRHIResourceManager::OnAppExit()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573769)

Комментарий исходника

```
Called when the application exists before the UObject system shuts down so we can free object resources
```

<a id="sym-1573858"></a>

## FSlateRHIResourceManager::GetBadResourceTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHIResourceManager.h, строка 286 · prototype

```
UTexture * FSlateRHIResourceManager::GetBadResourceTexture()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573781)

Комментарий исходника

```
Get or create the bad resource texture.
```

<a id="sym-1573859"></a>

## FSlateTextureAtlasRHI::FSlateTextureAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 14 · function

```
FSlateTextureAtlasRHI::FSlateTextureAtlasRHI(uint32 InWidth,uint32 InHeight,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization)
```

AST · строки 14–18

```
15 Инициализирует — : FSlateTextureAtlas(InWidth, InHeight, GPixelFormats[PF_B8G8R8A8].BlockBytes, PaddingStyle, bUpdatesAfterInitialization) , AtlasTexture(new FSlateTexture2DRHIRef(InWidth, InHeight, PF_B8G8R8A8, NULL, TexCreate_SRGB, true))
17 Пустое тело функции.
```

<a id="sym-1573860"></a>

## FSlateTextureAtlasRHI::~FSlateTextureAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 21 · function

```
FSlateTextureAtlasRHI::~FSlateTextureAtlasRHI()
```

AST · строки 21–27

```
23 Если (AtlasTexture != nullptr)
25   Операция — delete AtlasTexture
```

<a id="sym-1573861"></a>

## FSlateTextureAtlasRHI::GetAtlasTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 30 · function

```
FSlateShaderResource * FSlateTextureAtlasRHI::GetAtlasTexture() const
```

AST · строки 30–33

```
32 Возвращает AtlasTexture
```

<a id="sym-1573862"></a>

## FSlateTextureAtlasRHI::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 38 · function

```
void FSlateTextureAtlasRHI::ReleaseResources()
```

AST · строки 38–42

```
40 Записывает в bNeedsUpdate значение false
41 Вызывает BeginReleaseResource(AtlasTexture)
```

<a id="sym-1573863"></a>

## FSlateTextureAtlasRHI::UpdateTexture_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 44 · function

```
void FSlateTextureAtlasRHI::UpdateTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FSlateTextureData * RenderThreadData)
```

AST · строки 44–73

```
46 Вызывает check(IsInRenderingThread())
48 Если (!AtlasTexture->IsInitialized())
50   Вызывает AtlasTexture->InitResource(RHICmdList)
53 Вызывает check(AtlasTexture->IsInitialized())
55 Объявляет — const TArray<uint8>& RawBytes = RenderThreadData->GetRawBytes();
56 Объявляет — const uint8 * RawBytesPtr = RawBytes.GetData();
58 Если ( RawBytesPtr != nullptr )
60   Объявляет — uint32 DestStride;
61   Объявляет — uint8* TempData = (uint8*)RHICmdList.LockTexture2D(AtlasTexture->GetTypedResource(), 0, RLM_WriteOnly, /*out*/ DestStride, false);
64   Если ( TempData != nullptr )
66     Вызывает FMemory::Memcpy(TempData, RawBytesPtr, RenderThreadData->GetBytesPerPixel() * RenderThreadData->GetWidth() * RenderThreadData->GetHeight())
68     Вызывает RHICmdList.UnlockTexture2D(AtlasTexture->GetTypedResource(), 0, false)
72 Операция — delete RenderThreadData
```

<a id="sym-1573864"></a>

## FSlateTextureAtlasRHI::ConditionalUpdateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 79 · function

```
void FSlateTextureAtlasRHI::ConditionalUpdateTexture()
```

AST · строки 79–101

```
81 Вызывает checkSlow(IsThreadSafeForSlateRendering())
83 Если (bNeedsUpdate)
86   Объявляет — FSlateTextureData* RenderThreadData = new FSlateTextureData( AtlasWidth, AtlasHeight, BytesPerPixel, AtlasData );
87   Объявляет — FSlateTextureAtlasRHI* Atlas = this;
88   Вызывает ENQUEUE_RENDER_COMMAND(SlateUpdateAtlasTextureCommand)( [Atlas, RenderThreadData](FRHICommandListImmediate& RHICmdList) { Atlas->UpdateTexture_RenderThread(RHICmdList, RenderThreadData); })
94   Записывает в bNeedsUpdate значение false
96   Если (!bUpdatesAfterInitialization)
98     Вызывает EmptyAtlasData()
```

<a id="sym-1573865"></a>

## FSlateTextureAtlasRHI::ConditionalUpdateTexture::__anon1cb2ea370102

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.cpp, строка 90 · function

```
FSlateTextureAtlasRHI::ConditionalUpdateTexture::__anon1cb2ea370102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [Atlas, RenderThreadData]
91 Вызывает Atlas->UpdateTexture_RenderThread(RHICmdList, RenderThreadData)
```

<a id="sym-1573866"></a>

## FSlateTextureAtlasRHI::FSlateTextureAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.h, строка 27 · prototype

```
FSlateTextureAtlasRHI::FSlateTextureAtlasRHI(uint32 InWidth,uint32 InHeight,ESlateTextureAtlasPaddingStyle PaddingStyle,bool bUpdatesAfterInitialization)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573859)

Комментарий исходника

```
Creates and initializes a new instance.

@param InWidth
@param InHeight
@param PaddingStyle
```

<a id="sym-1573867"></a>

## FSlateTextureAtlasRHI::~FSlateTextureAtlasRHI

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.h, строка 32 · prototype

```
FSlateTextureAtlasRHI::~FSlateTextureAtlasRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573860)

Комментарий исходника

```
Destructor.
```

<a id="sym-1573868"></a>

## FSlateTextureAtlasRHI::GetAtlasTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.h, строка 41 · prototype

```
FSlateShaderResource * FSlateTextureAtlasRHI::GetAtlasTexture() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573861)

Комментарий исходника

```
Gets the atlas' underlying texture resource.

@return The texture resource.
```

<a id="sym-1573869"></a>

## FSlateTextureAtlasRHI::ReleaseResources

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.h, строка 43 · prototype

```
void FSlateTextureAtlasRHI::ReleaseResources()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573862)

<a id="sym-1573870"></a>

## FSlateTextureAtlasRHI::UpdateTexture_RenderThread

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.h, строка 51 · prototype

```
void FSlateTextureAtlasRHI::UpdateTexture_RenderThread(FRHICommandListImmediate & RHICmdList,FSlateTextureData * RenderThreadData)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573863)

Комментарий исходника

```
Updates the texture on the render thread.

@param RHICmdList
@param RenderThreadData
```

<a id="sym-1573871"></a>

## FSlateTextureAtlasRHI::ConditionalUpdateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateRHITextureAtlas.h, строка 57 · prototype

```
void FSlateTextureAtlasRHI::ConditionalUpdateTexture()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573864)

<a id="sym-1573872"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 15 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FSlateElementPS)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1573873"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 33 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,true,true,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

Комментарий исходника

```
All the different permutations of shaders used by slate. Uses #defines to avoid dynamic branches
```

<a id="sym-1573874"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 34 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,true,true,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573875"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 35 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Border,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573876"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 36 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,true,true,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573877"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 37 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,true,true,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573878"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 38 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Border,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573879"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 39 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,false,true,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573880"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 40 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,false,true,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573881"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 41 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Border,false,false,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573882"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 42 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,false,true,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573883"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 43 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,false,true,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573884"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 44 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Border,true,false,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573885"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 47 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573886"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 48 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,true,false,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573887"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 49 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,false,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573888"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 50 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,true,false,false,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573889"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 51 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573890"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 52 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,true,false,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573891"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 53 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,false,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573892"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 54 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(Default,false,false,false,true)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573893"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 56 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(GrayscaleFont,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573894"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 57 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(GrayscaleFont,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573895"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 59 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(ColorFont,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573896"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 60 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(ColorFont,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573897"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 62 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(LineSegment,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573898"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 63 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(LineSegment,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573899"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 65 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(RoundedBox,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573900"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 66 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(RoundedBox,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573901"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 68 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(SdfFont,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573902"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 69 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(SdfFont,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573903"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 71 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(MsdfFont,false,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573904"></a>

## IMPLEMENT_SLATE_PIXELSHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 72 · prototype

```
IMPLEMENT_SLATE_PIXELSHADER_TYPE(MsdfFont,true,true,false,false)
```

[Одноимённые определения макроса](macros.md#macro-674)

<a id="sym-1573905"></a>

## FSlateVertexDeclaration::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 83 · function

```
void FSlateVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 83–95

```
85 Объявляет — FVertexDeclarationElementList Elements;
86 Объявляет — uint16 Stride = sizeof(FSlateVertex);
87 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, TexCoords), VET_Float4, 0, Stride))
88 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, MaterialTexCoords), VET_Float2, 1, Stride))
89 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, Position), VET_Float2, 2, Stride))
90 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, Color), VET_Color, 3, Stride))
91 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, SecondaryColor), VET_Color, 4, Stride))
92 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, PixelSize), VET_UShort2, 5, Stride))
94 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1573906"></a>

## FSlateVertexDeclaration::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 97 · function

```
void FSlateVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1573907"></a>

## FSlateInstancedVertexDeclaration::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 106 · function

```
void FSlateInstancedVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 106–118

```
108 Объявляет — FVertexDeclarationElementList Elements;
109 Объявляет — uint16 Stride = sizeof(FSlateVertex);
110 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, TexCoords), VET_Float4, 0, Stride))
111 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, MaterialTexCoords), VET_Float2, 1, Stride))
112 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, Position), VET_Float2, 2, Stride))
113 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, Color), VET_Color, 3, Stride))
114 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FSlateVertex, SecondaryColor), VET_Color, 4, Stride))
115 Вызывает Elements.Add(FVertexElement(1, 0, VET_Float4, 5, sizeof(FVector4f), true))
117 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1573908"></a>

## FSlateElementPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 120 · function

```
void FSlateElementPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 120–124

```
122 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HDR.Display.OutputDevice"));
123 Вызывает OutEnvironment.SetDefine(TEXT("USE_709"), CVar ? (CVar->GetValueOnGameThread() == (int32)EDisplayOutputFormat::SDR_Rec709) : 1)
```

<a id="sym-1573909"></a>

## FSlateMaskingVertexDeclaration::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 130 · function

```
void FSlateMaskingVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 130–137

```
132 Объявляет — FVertexDeclarationElementList Elements;
133 Объявляет — uint16 Stride = sizeof(uint32);
134 Вызывает Elements.Add(FVertexElement(0, 0, VET_UByte4, 0, Stride))
136 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1573910"></a>

## FSlateMaskingVertexDeclaration::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 139 · function

```
void FSlateMaskingVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1573911"></a>

## SHADER_PARAMETER_TEXTURE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 146 · prototype

```
FSlateElementVirtualTextureParams, SHADER_PARAMETER_TEXTURE(Texture2D<uint4>,PageTableTexture)
```

[Одноимённые определения макроса](macros.md#macro-1791)

<a id="sym-1573912"></a>

## FSlateElementPS::SetVirtualTextureParameters

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.cpp, строка 157 · function

```
void FSlateElementPS::SetVirtualTextureParameters(FMeshDrawSingleShaderBindings & ShaderBindings,FVirtualTexture2DResource * InVirtualTexture)
```

AST · строки 157–198

```
159 Если (InVirtualTexture == nullptr)
161   Завершает вызов без значения
164 Объявляет — const uint32 LayerIndex = 0;
166 Объявляет — IAllocatedVirtualTexture* AllocatedVT = InVirtualTexture->AcquireAllocatedVT();
167 Объявляет — FRHIShaderResourceView* PhysicalView = AllocatedVT->GetPhysicalTextureSRV(LayerIndex, InVirtualTexture->bSRGB);
169 Вызывает ShaderBindings.Add(TextureParameter, PhysicalView)
170 Вызывает ShaderBindings.Add(TextureParameterSampler, InVirtualTexture->SamplerStateRHI)
172 Объявляет — FUintVector4 PackedPageTableUniform[2];
173 Вызывает AllocatedVT->GetPackedPageTableUniform(PackedPageTableUniform)
175 Объявляет — FUintVector4 PackedUniform;
176 Вызывает AllocatedVT->GetPackedUniform(&PackedUniform, LayerIndex)
178 Объявляет — VirtualTexture::FFeedbackShaderParams VirtualTextureFeedbackShaderParams;
179 Вызывает VirtualTexture::GetFeedbackShaderParams(VirtualTextureFeedbackShaderParams)
181 Объявляет — const FUintVector4 FeedbackParams{ VirtualTextureFeedbackShaderParams.TileMask, VirtualTextureFeedbackShaderParams.TileShift, VirtualTextureFeedbackShaderParams.TileJitterOffset, VirtualTextureFeedbackShaderParams.BufferSize };
187 Объявляет — FSlateElementVirtualTextureParams VTParams;
188 Записывает в VTParams.PageTableTexture значение AllocatedVT->GetPageTableTexture(LayerIndex)
189 Записывает в VTParams.FeedbackBuffer значение VirtualTextureFeedbackShaderParams.BufferUAV
190 Записывает в VTParams.PackedPageTableUniform0 значение PackedPageTableUniform[0]
191 Записывает в VTParams.PackedPageTableUniform1 значение PackedPageTableUniform[1]
192 Записывает в VTParams.PackedUniform значение PackedUniform
193 Записывает в VTParams.FeedbackParams значение FeedbackParams
194 Записывает в VTParams.LayerIndex значение LayerIndex
196 Объявляет — TUniformBufferRef<FSlateElementVirtualTextureParams> VTParamsUB = CreateUniformBufferImmediate(VTParams, EUniformBufferUsage::UniformBuffer_SingleFrame);
197 Вызывает ShaderBindings.Add(VirtualTextureParams, VTParamsUB)
```

<a id="sym-1573913"></a>

## FSlateVertexDeclaration::~FSlateVertexDeclaration

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 29 · prototype

```
FSlateVertexDeclaration::~FSlateVertexDeclaration()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573914"></a>

## FSlateVertexDeclaration::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 32 · prototype

```
void FSlateVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573905)

Комментарий исходника

```
Initializes the vertex declaration RHI resource
```

<a id="sym-1573915"></a>

## FSlateVertexDeclaration::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 35 · prototype

```
void FSlateVertexDeclaration::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573906)

Комментарий исходника

```
Releases the vertex declaration RHI resource
```

<a id="sym-1573916"></a>

## FSlateInstancedVertexDeclaration::~FSlateInstancedVertexDeclaration

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 44 · prototype

```
FSlateInstancedVertexDeclaration::~FSlateInstancedVertexDeclaration()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573917"></a>

## FSlateInstancedVertexDeclaration::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 47 · prototype

```
void FSlateInstancedVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573907)

Комментарий исходника

```
Initializes the vertex declaration RHI resource
```

<a id="sym-1573918"></a>

## FSlateMaskingVertexDeclaration::~FSlateMaskingVertexDeclaration

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 55 · prototype

```
FSlateMaskingVertexDeclaration::~FSlateMaskingVertexDeclaration()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573919"></a>

## FSlateMaskingVertexDeclaration::InitRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 58 · prototype

```
void FSlateMaskingVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573909)

Комментарий исходника

```
Initializes the vertex declaration RHI resource
```

<a id="sym-1573920"></a>

## FSlateMaskingVertexDeclaration::ReleaseRHI

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 61 · prototype

```
void FSlateMaskingVertexDeclaration::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573910)

Комментарий исходника

```
Releases the vertex declaration RHI resource
```

<a id="sym-1573921"></a>

## FSlateElementVS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 67 · prototype

```
FSlateElementVS::DECLARE_GLOBAL_SHADER(FSlateElementVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573922"></a>

## FSlateElementVS::FSlateElementVS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 69 · prototype

```
FSlateElementVS::FSlateElementVS()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573923"></a>

## FSlateElementVS::FSlateElementVS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 71 · function

```
FSlateElementVS::FSlateElementVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 71–73

```
72 Инициализирует — : FGlobalShader(Initializer)
73 Пустое тело функции.
```

<a id="sym-1573924"></a>

## FSlateElementPS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 79 · prototype

```
FSlateElementPS::DECLARE_GLOBAL_SHADER(FSlateElementPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573925"></a>

## FSlateElementPS::FSlateElementPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 81 · prototype

```
FSlateElementPS::FSlateElementPS()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1573926"></a>

## FSlateElementPS::FSlateElementPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 83 · function

```
FSlateElementPS::FSlateElementPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 83–92

```
84 Инициализирует — : FGlobalShader(Initializer)
86 Вызывает TextureParameter.Bind(Initializer.ParameterMap, TEXT("ElementTexture"))
87 Вызывает TextureParameterSampler.Bind(Initializer.ParameterMap, TEXT("ElementTextureSampler"))
88 Вызывает ShaderParams.Bind(Initializer.ParameterMap, TEXT("ShaderParams"))
89 Вызывает ShaderParams2.Bind(Initializer.ParameterMap, TEXT("ShaderParams2"))
90 Вызывает GammaAndAlphaValues.Bind(Initializer.ParameterMap,TEXT("GammaAndAlphaValues"))
91 Вызывает VirtualTextureParams.Bind(Initializer.ParameterMap, TEXT("SlateElementVirtualTextureParams"))
```

<a id="sym-1573927"></a>

## FSlateElementPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 94 · prototype

```
void FSlateElementPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573908)

<a id="sym-1573928"></a>

## FSlateElementPS::SetTexture

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 102 · function

```
void FSlateElementPS::SetTexture(FMeshDrawSingleShaderBindings & ShaderBindings,FRHITexture * InTexture,const FSamplerStateRHIRef SamplerState)
```

Передаёт управление ShaderBindings.AddTexture с аргументами TextureParameter, TextureParameterSampler, SamplerState, InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает ShaderBindings.AddTexture(TextureParameter, TextureParameterSampler, SamplerState, InTexture)
```

<a id="sym-1573929"></a>

## FSlateElementPS::SetVirtualTextureParameters

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 112 · prototype

```
void FSlateElementPS::SetVirtualTextureParameters(FMeshDrawSingleShaderBindings & ShaderBindings,FVirtualTexture2DResource * InVirtualTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573912)

Комментарий исходника

```
Sets the texture used by this shader in case a VirtualTexture is used

@param InVirtualTexture	Virtual Texture resource to use when this pixel shader is bound
```

<a id="sym-1573930"></a>

## FSlateElementPS::SetShaderParams

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 119 · function

```
void FSlateElementPS::SetShaderParams(FMeshDrawSingleShaderBindings & ShaderBindings,const FShaderParams & InShaderParams)
```

AST · строки 119–123

```
121 Вызывает ShaderBindings.Add(ShaderParams, InShaderParams.PixelParams)
122 Вызывает ShaderBindings.Add(ShaderParams2, InShaderParams.PixelParams2)
```

<a id="sym-1573931"></a>

## FSlateElementPS::SetDisplayGammaAndInvertAlphaAndContrast

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 130 · function

```
void FSlateElementPS::SetDisplayGammaAndInvertAlphaAndContrast(FMeshDrawSingleShaderBindings & ShaderBindings,float InDisplayGamma,float bInvertAlpha,float InContrast)
```

AST · строки 130–135

```
132 Объявляет — FVector4f Values( 2.2f / InDisplayGamma, 1.0f/InDisplayGamma, bInvertAlpha, InContrast);
134 Вызывает ShaderBindings.Add(GammaAndAlphaValues, Values)
```

<a id="sym-1573932"></a>

## FSlateElementPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 138 · prototype

```
FSlateElementPS::LAYOUT_FIELD(FShaderResourceParameter,TextureParameter)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573933"></a>

## FSlateElementPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 139 · prototype

```
FSlateElementPS::LAYOUT_FIELD(FShaderResourceParameter,TextureParameterSampler)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573934"></a>

## FSlateElementPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 140 · prototype

```
FSlateElementPS::LAYOUT_FIELD(FShaderParameter,ShaderParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573935"></a>

## FSlateElementPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 141 · prototype

```
FSlateElementPS::LAYOUT_FIELD(FShaderParameter,ShaderParams2)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573936"></a>

## FSlateElementPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 142 · prototype

```
FSlateElementPS::LAYOUT_FIELD(FShaderParameter,GammaAndAlphaValues)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573937"></a>

## FSlateElementPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 143 · prototype

```
FSlateElementPS::LAYOUT_FIELD(FShaderUniformBufferParameter,VirtualTextureParams)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573938"></a>

## TSlateElementPS::DECLARE_SHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 152 · prototype

```
TSlateElementPS::DECLARE_SHADER_TYPE(TSlateElementPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1573939"></a>

## TSlateElementPS::TSlateElementPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 155 · function

```
TSlateElementPS::TSlateElementPS()
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-1573940"></a>

## TSlateElementPS::TSlateElementPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 160 · function

```
TSlateElementPS::TSlateElementPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 160–163

```
161 Инициализирует — : FSlateElementPS( Initializer )
162 Пустое тело функции.
```

<a id="sym-1573941"></a>

## TSlateElementPS::ModifyCompilationEnvironment

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 169 · function

```
void TSlateElementPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 169–180

```
172 Вызывает OutEnvironment.SetDefine(TEXT("SHADER_TYPE"), (uint32)ShaderType)
173 Вызывает OutEnvironment.SetDefine(TEXT("DRAW_DISABLED_EFFECT"), (uint32)( bDrawDisabledEffect ? 1 : 0 ))
174 Вызывает OutEnvironment.SetDefine(TEXT("USE_TEXTURE_ALPHA"), (uint32)( bUseTextureAlpha ? 1 : 0 ))
175 Вызывает OutEnvironment.SetDefine(TEXT("USE_MATERIALS"), (uint32)0)
176 Вызывает OutEnvironment.SetDefine(TEXT("USE_TEXTURE_GRAYSCALE"), (uint32)(bUseTextureGrayscale ? 1 : 0))
177 Вызывает OutEnvironment.SetDefine(TEXT("SAMPLE_VIRTUAL_TEXTURE"), (uint32)(bIsVirtualTexture ? 1 : 0))
179 Вызывает FSlateElementPS::ModifyCompilationEnvironment( Parameters, OutEnvironment )
```

<a id="sym-1573942"></a>

## FSlateDebugOverdrawPS::DECLARE_SHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 188 · prototype

```
FSlateDebugOverdrawPS::DECLARE_SHADER_TYPE(FSlateDebugOverdrawPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1573943"></a>

## FSlateDebugOverdrawPS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 191 · function

```
bool FSlateDebugOverdrawPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 191–194

```
193 Возвращает true
```

<a id="sym-1573944"></a>

## FSlateDebugOverdrawPS::FSlateDebugOverdrawPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 196 · function

```
FSlateDebugOverdrawPS::FSlateDebugOverdrawPS()
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-1573945"></a>

## FSlateDebugOverdrawPS::FSlateDebugOverdrawPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 201 · function

```
FSlateDebugOverdrawPS::FSlateDebugOverdrawPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 201–204

```
202 Инициализирует — : FSlateElementPS( Initializer )
203 Пустое тело функции.
```

<a id="sym-1573946"></a>

## FSlateDebugBatchingPS::DECLARE_SHADER_TYPE

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 212 · prototype

```
FSlateDebugBatchingPS::DECLARE_SHADER_TYPE(FSlateDebugBatchingPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1573947"></a>

## FSlateDebugBatchingPS::ShouldCompilePermutation

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 215 · function

```
bool FSlateDebugBatchingPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–218

```
217 Возвращает true
```

<a id="sym-1573948"></a>

## FSlateDebugBatchingPS::FSlateDebugBatchingPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 220 · function

```
FSlateDebugBatchingPS::FSlateDebugBatchingPS()
```

AST · строки 220–222

```
221 Пустое тело функции.
```

<a id="sym-1573949"></a>

## FSlateDebugBatchingPS::FSlateDebugBatchingPS

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 225 · function

```
FSlateDebugBatchingPS::FSlateDebugBatchingPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 225–229

```
226 Инициализирует — : FSlateElementPS( Initializer )
228 Вызывает BatchColor.Bind(Initializer.ParameterMap, TEXT("BatchColor"))
```

<a id="sym-1573950"></a>

## FSlateDebugBatchingPS::SetBatchColor

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 236 · function

```
void FSlateDebugBatchingPS::SetBatchColor(FMeshDrawSingleShaderBindings & ShaderBindings,const FLinearColor & InBatchColor)
```

Передаёт управление ShaderBindings.Add с аргументами BatchColor, InBatchColor. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает ShaderBindings.Add(BatchColor, InBatchColor)
```

<a id="sym-1573951"></a>

## FSlateDebugBatchingPS::LAYOUT_FIELD

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 242 · prototype

```
FSlateDebugBatchingPS::LAYOUT_FIELD(FShaderParameter,BatchColor)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1573952"></a>

## FSlateMaskingVS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 248 · prototype

```
FSlateMaskingVS::DECLARE_GLOBAL_SHADER(FSlateMaskingVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573953"></a>

## FSlateMaskingVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 249 · prototype

```
FSlateMaskingVS::SHADER_USE_PARAMETER_STRUCT(FSlateMaskingVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573954"></a>

## FSlateMaskingPS::DECLARE_GLOBAL_SHADER

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 259 · prototype

```
FSlateMaskingPS::DECLARE_GLOBAL_SHADER(FSlateMaskingPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1573955"></a>

## FSlateMaskingPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/SlateRHIRenderer/Private/SlateShaders.h, строка 260 · prototype

```
FSlateMaskingPS::SHADER_USE_PARAMETER_STRUCT(FSlateMaskingPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1573956"></a>

## FSlateBaseUTextureResource::FSlateBaseUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 8 · function

```
FSlateBaseUTextureResource::FSlateBaseUTextureResource(UTexture * InTexture)
```

AST · строки 8–24

```
9 Инициализирует — : TextureObject(InTexture) , CachedSlatePostBuffers(ESlatePostRT::None) , CachedIsVirtualTexture(false)
13 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
14   Записывает в ObjectWeakPtr значение InTexture
15   Вызывает UpdateDebugName()
18 Ветка препроцессора — #if WITH_EDITOR
20   Записывает в CachedIsVirtualTexture значение TextureObject != nullptr && TextureObject->VirtualTextureStreaming && UseVirtualTexturing(GMaxRHIShaderPlatform)
21   Ветка препроцессора — #else
22     Записывает в CachedIsVirtualTexture значение TextureObject != nullptr && TextureObject->IsCurrentlyVirtualTextured()
```

<a id="sym-1573957"></a>

## FSlateBaseUTextureResource::~FSlateBaseUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 26 · function

```
FSlateBaseUTextureResource::~FSlateBaseUTextureResource()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1573958"></a>

## FSlateBaseUTextureResource::GetWidth

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 30 · function

```
uint32 FSlateBaseUTextureResource::GetWidth() const
```

Возвращает результат TextureObject->GetSurfaceWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TextureObject->GetSurfaceWidth()
```

<a id="sym-1573959"></a>

## FSlateBaseUTextureResource::GetHeight

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 35 · function

```
uint32 FSlateBaseUTextureResource::GetHeight() const
```

Возвращает результат TextureObject->GetSurfaceHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TextureObject->GetSurfaceHeight()
```

<a id="sym-1573960"></a>

## FSlateBaseUTextureResource::GetType

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 40 · function

```
ESlateShaderResource::Type FSlateBaseUTextureResource::GetType() const
```

AST · строки 40–43

```
42 Возвращает ESlateShaderResource::TextureObject
```

<a id="sym-1573961"></a>

## FSlateBaseUTextureResource::GetUsedSlatePostBuffers

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 45 · function

```
ESlatePostRT FSlateBaseUTextureResource::GetUsedSlatePostBuffers() const
```

AST · строки 45–48

```
47 Возвращает CachedSlatePostBuffers
```

<a id="sym-1573962"></a>

## FSlateBaseUTextureResource::RequiresVirtualTextureFeedback

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 50 · function

```
bool FSlateBaseUTextureResource::RequiresVirtualTextureFeedback() const
```

AST · строки 50–53

```
52 Возвращает CachedIsVirtualTexture
```

<a id="sym-1573963"></a>

## FSlateBaseUTextureResource::UpdateDebugName

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 56 · function

```
void FSlateBaseUTextureResource::UpdateDebugName()
```

AST · строки 56–66

```
58 Если (TextureObject)
60   Записывает в DebugName значение TextureObject->GetFName()
62 Иначе
64   Записывает в DebugName значение NAME_None
```

<a id="sym-1573964"></a>

## FSlateBaseUTextureResource::CheckForStaleResources

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 68 · function

```
void FSlateBaseUTextureResource::CheckForStaleResources() const
```

AST · строки 68–88

```
70 Если (DebugName != NAME_None && GSlateCheckUObjectRenderResources)
73   Объявляет — const bool bEvenIfPendingKill = true;
75   Объявляет — const bool bThreadSafe = true;
76   Если (!ObjectWeakPtr.IsValid(bEvenIfPendingKill, bThreadSafe))
78     Если (GSlateCheckUObjectRenderResourcesShouldLogFatal)
80       Вызывает UE_LOGF(LogSlate, Fatal, "Texture %ls has become invalid. This means the resource was garbage collected while slate was using it", *DebugName.ToString())
82     Иначе
84       Вызывает checkf(false, TEXT("Texture %s has become invalid. This means the resource was garbage collected while slate was using it"), *DebugName.ToString())
```

<a id="sym-1573965"></a>

## FSlateUTextureResource::FSlateUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 94 · function

```
FSlateUTextureResource::FSlateUTextureResource(UTexture * InTexture)
```

AST · строки 94–121

```
95 Инициализирует — : FSlateBaseUTextureResource(InTexture) , Proxy(new FSlateShaderResourceProxy)
98 Если (TextureObject)
101   Записывает в Proxy->ActualSize значение InTexture ? FIntPoint(InTexture->GetSurfaceWidth(), InTexture->GetSurfaceHeight()) : FIntPoint(1, 1)
104   Записывает в Proxy->Resource значение this
106   Записывает в CachedSlatePostBuffers значение ESlatePostRT::None
107   Если (const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get())
109     Перебор — for (const TPair<ESlatePostRT, FSlatePostSettings>& SlatePostSetting : RendererSettings->GetSlatePostSettings())
111       Объявляет — const ESlatePostRT SlatePostBitflag = SlatePostSetting.Key;
112       Объявляет — const FSlatePostSettings& SlatePostSettingValue = SlatePostSetting.Value;
114       Если (SlatePostSettingValue.bEnabled && InTexture && InTexture->GetPathName() == SlatePostSettingValue.GetPathToSlatePostRT())
116         Обновляет CachedSlatePostBuffers операцией |= с SlatePostBitflag
```

<a id="sym-1573966"></a>

## FSlateUTextureResource::~FSlateUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 123 · function

```
FSlateUTextureResource::~FSlateUTextureResource()
```

AST · строки 123–129

```
125 Если ( Proxy )
127   Операция — delete Proxy
```

<a id="sym-1573967"></a>

## FSlateUTextureResource::UpdateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 131 · function

```
void FSlateUTextureResource::UpdateTexture(UTexture * InTexture)
```

AST · строки 131–177

```
133 Записывает в TextureObject значение InTexture
135 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
136   Записывает в ObjectWeakPtr значение TextureObject
137   Вызывает UpdateDebugName()
140 Если (!Proxy && TextureObject)
142   Записывает в Proxy значение new FSlateShaderResourceProxy
145 Если (Proxy && TextureObject)
147   Записывает в CachedSlatePostBuffers значение ESlatePostRT::None
148   Если (const USlateRHIRendererSettings* RendererSettings = USlateRHIRendererSettings::Get())
150     Перебор — for (const TPair<ESlatePostRT, FSlatePostSettings>& SlatePostSetting : RendererSettings->GetSlatePostSettings())
152       Объявляет — const ESlatePostRT SlatePostBitflag = SlatePostSetting.Key;
153       Объявляет — const FSlatePostSettings& SlatePostSettingValue = SlatePostSetting.Value;
155       Если (SlatePostSettingValue.bEnabled && InTexture && InTexture->GetPathName() == SlatePostSettingValue.GetPathToSlatePostRT())
157         Обновляет CachedSlatePostBuffers операцией |= с SlatePostBitflag
162   Объявляет — FTexture* TextureResource = TextureObject->GetResource();
164   Записывает в Proxy->Resource значение this
168   Если (TextureResource)
170     Записывает в Proxy->ActualSize значение FIntPoint(TextureResource->GetSizeX(), TextureResource->GetSizeY())
172   Иначе
174     Записывает в Proxy->ActualSize значение FIntPoint(0, 0)
```

<a id="sym-1573968"></a>

## FSlateUTextureResource::ResetTexture

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.cpp, строка 179 · function

```
void FSlateUTextureResource::ResetTexture()
```

AST · строки 179–195

```
181 Записывает в TextureObject значение nullptr
183 Ветка препроцессора — #if SLATE_CHECK_UOBJECT_RENDER_RESOURCES
184   Записывает в ObjectWeakPtr значение nullptr
185   Вызывает UpdateDebugName()
188 Записывает в CachedSlatePostBuffers значение ESlatePostRT::None
190 Если (Proxy)
192   Операция — delete Proxy
194 Записывает в Proxy значение nullptr
```

<a id="sym-1573969"></a>

## FSlateBaseUTextureResource::FSlateBaseUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 15 · prototype

```
FSlateBaseUTextureResource::FSlateBaseUTextureResource(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573956)

<a id="sym-1573970"></a>

## FSlateBaseUTextureResource::~FSlateBaseUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 16 · prototype

```
FSlateBaseUTextureResource::~FSlateBaseUTextureResource()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573957)

<a id="sym-1573971"></a>

## FSlateBaseUTextureResource::GetWidth

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 21 · prototype

```
uint32 FSlateBaseUTextureResource::GetWidth() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573958)

Комментарий исходника

```
FSlateShaderRsourceInterface
```

<a id="sym-1573972"></a>

## FSlateBaseUTextureResource::GetHeight

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 22 · prototype

```
uint32 FSlateBaseUTextureResource::GetHeight() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573959)

<a id="sym-1573973"></a>

## FSlateBaseUTextureResource::GetType

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 23 · prototype

```
ESlateShaderResource::Type FSlateBaseUTextureResource::GetType() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573960)

<a id="sym-1573974"></a>

## FSlateBaseUTextureResource::GetUsedSlatePostBuffers

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 24 · prototype

```
ESlatePostRT FSlateBaseUTextureResource::GetUsedSlatePostBuffers() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573961)

<a id="sym-1573975"></a>

## FSlateBaseUTextureResource::RequiresVirtualTextureFeedback

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 25 · prototype

```
bool FSlateBaseUTextureResource::RequiresVirtualTextureFeedback() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573962)

<a id="sym-1573976"></a>

## FSlateBaseUTextureResource::AccessRHIResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 28 · function

```
FTextureRHIRef FSlateBaseUTextureResource::AccessRHIResource()
```

AST · строки 28–39

```
30 Если ( TextureObject && TextureObject->GetResource())
32   Объявляет — FTexture* TextureResource = TextureObject->GetResource();
33   Записывает в TextureResource->LastRenderTime значение FApp::GetCurrentTime()
35   Возвращает TextureResource->TextureRHI
38 Возвращает FTextureRHIRef()
```

<a id="sym-1573977"></a>

## FSlateBaseUTextureResource::GetTextureObject

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 41 · function

```
UTexture * FSlateBaseUTextureResource::GetTextureObject() const
```

AST · строки 41–41

```
41 Возвращает TextureObject
```

<a id="sym-1573978"></a>

## FSlateBaseUTextureResource::CheckForStaleResources

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 45 · prototype

```
void FSlateBaseUTextureResource::CheckForStaleResources() const
```

[Разбор связанной реализации](symbols-1574.md#sym-1573964)

<a id="sym-1573979"></a>

## FSlateBaseUTextureResource::UpdateDebugName

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 50 · prototype

```
void FSlateBaseUTextureResource::UpdateDebugName()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573963)

<a id="sym-1573980"></a>

## FSlateUTextureResource::FSlateUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 75 · prototype

```
FSlateUTextureResource::FSlateUTextureResource(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573965)

<a id="sym-1573981"></a>

## FSlateUTextureResource::~FSlateUTextureResource

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 76 · prototype

```
FSlateUTextureResource::~FSlateUTextureResource()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573966)

<a id="sym-1573982"></a>

## FSlateUTextureResource::UpdateTexture

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 81 · prototype

```
void FSlateUTextureResource::UpdateTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573967)

Комментарий исходника

```
Updates the rendering resource with a potentially new texture
```

<a id="sym-1573983"></a>

## FSlateUTextureResource::ResetTexture

Source/Runtime/SlateRHIRenderer/Private/SlateUTextureResource.h, строка 82 · prototype

```
void FSlateUTextureResource::ResetTexture()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573968)

<a id="sym-1573984"></a>

## FSlateUpdatableInstanceBuffer::FSlateUpdatableInstanceBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.cpp, строка 8 · function

```
FSlateUpdatableInstanceBuffer::FSlateUpdatableInstanceBuffer(int32 InitialInstanceCount)
```

AST · строки 8–12

```
10 Записывает в Proxy значение new FRenderProxy
11 Вызывает Proxy->InstanceBufferResource.Init(InitialInstanceCount)
```

<a id="sym-1573985"></a>

## FSlateUpdatableInstanceBuffer::~FSlateUpdatableInstanceBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.cpp, строка 14 · function

```
FSlateUpdatableInstanceBuffer::~FSlateUpdatableInstanceBuffer()
```

AST · строки 14–23

```
16 Вызывает ENQUEUE_RENDER_COMMAND(SlateUpdatableInstanceBuffer_DeleteProxy)( [Ptr = Proxy](FRHICommandListImmediate&) { delete Ptr; })
22 Записывает в Proxy значение nullptr
```

<a id="sym-1573986"></a>

## FSlateUpdatableInstanceBuffer::~FSlateUpdatableInstanceBuffer::__anon157de39a0102

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.cpp, строка 18 · function

```
FSlateUpdatableInstanceBuffer::~FSlateUpdatableInstanceBuffer::__anon157de39a0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [Ptr = Proxy]
19 Операция — delete Ptr
```

<a id="sym-1573987"></a>

## FSlateUpdatableInstanceBuffer::Update

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.cpp, строка 25 · function

```
void FSlateUpdatableInstanceBuffer::Update(FSlateInstanceBufferData & Data)
```

AST · строки 25–39

```
27 Вызывает check(IsThreadSafeForSlateRendering())
29 Записывает в NumInstances значение Data.Num()
30 Если (NumInstances > 0)
33   Вызывает ENQUEUE_RENDER_COMMAND(SlateUpdatableInstanceBuffer_Update)( [Ptr = Proxy, LocalDataRT = MoveTemp(Data)](FRHICommandListImmediate& RHICmdList) mutable { Ptr->Update(RHICmdList, LocalDataRT); })
```

<a id="sym-1573988"></a>

## FSlateUpdatableInstanceBuffer::Update::__anon157de39a0202

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.cpp, строка 35 · function

```
FSlateUpdatableInstanceBuffer::Update::__anon157de39a0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [Ptr = Proxy, LocalDataRT = MoveTemp(Data)]
36 Вызывает Ptr->Update(RHICmdList, LocalDataRT)
```

<a id="sym-1573989"></a>

## FSlateUpdatableInstanceBuffer::FRenderProxy::Update

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.cpp, строка 41 · function

```
void FSlateUpdatableInstanceBuffer::FRenderProxy::Update(FRHICommandListImmediate & RHICmdList,FSlateInstanceBufferData & Data)
```

Границы Ctags · строки 41–53

```
43 Вызывает SCOPE_CYCLE_COUNTER(STAT_SlateUpdateInstanceBuffer)
45 Вызывает InstanceBufferResource.PreFillBuffer(RHICmdList, Data.Num(), false)
47 Объявляет — int32 RequiredVertexBufferSize = Data.Num() * Data.GetTypeSize();
48 Объявляет — uint8* InstanceBufferData = (uint8*)RHICmdList.LockBuffer(InstanceBufferResource.VertexBufferRHI, 0, RequiredVertexBufferSize, RLM_WriteOnly);
50 Вызывает FMemory::Memcpy(InstanceBufferData, Data.GetData(), RequiredVertexBufferSize)
52 Вызывает RHICmdList.UnlockBuffer(InstanceBufferResource.VertexBufferRHI)
```

<a id="sym-1573990"></a>

## FSlateUpdatableInstanceBuffer::FRenderProxy::~FRenderProxy

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 21 · function

```
FSlateUpdatableInstanceBuffer::FRenderProxy::~FRenderProxy()
```

Передаёт управление InstanceBufferResource.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает InstanceBufferResource.Destroy()
```

<a id="sym-1573991"></a>

## FSlateUpdatableInstanceBuffer::FRenderProxy::Update

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 26 · prototype

```
void FSlateUpdatableInstanceBuffer::FRenderProxy::Update(FRHICommandListImmediate & RHICmdList,FSlateInstanceBufferData & Data)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573989)

<a id="sym-1573992"></a>

## FSlateUpdatableInstanceBuffer::FRenderProxy::GetRHI

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 28 · function

```
FRHIBuffer * FSlateUpdatableInstanceBuffer::FRenderProxy::GetRHI() const
```

AST · строки 28–31

```
30 Возвращает InstanceBufferResource.VertexBufferRHI
```

<a id="sym-1573993"></a>

## FSlateUpdatableInstanceBuffer::FSlateUpdatableInstanceBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 35 · prototype

```
FSlateUpdatableInstanceBuffer::FSlateUpdatableInstanceBuffer(int32 InstanceCount)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573984)

<a id="sym-1573994"></a>

## FSlateUpdatableInstanceBuffer::~FSlateUpdatableInstanceBuffer

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 36 · prototype

```
FSlateUpdatableInstanceBuffer::~FSlateUpdatableInstanceBuffer()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573985)

<a id="sym-1573995"></a>

## FSlateUpdatableInstanceBuffer::GetNumInstances

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 40 · function

```
uint32 FSlateUpdatableInstanceBuffer::GetNumInstances() const
```

AST · строки 40–40

```
40 Возвращает NumInstances
```

<a id="sym-1573996"></a>

## FSlateUpdatableInstanceBuffer::GetRenderProxy

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 41 · function

```
ISlateUpdatableInstanceBufferRenderProxy * FSlateUpdatableInstanceBuffer::GetRenderProxy() const
```

AST · строки 41–41

```
41 Возвращает Proxy
```

<a id="sym-1573997"></a>

## FSlateUpdatableInstanceBuffer::Update

Source/Runtime/SlateRHIRenderer/Private/SlateUpdatableBuffer.h, строка 42 · prototype

```
void FSlateUpdatableInstanceBuffer::Update(FSlateInstanceBufferData & Data)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573987)

<a id="sym-1573998"></a>

## USlateFXSubsystem::GetPostProcessorProxy

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 21 · prototype

```
UE_API TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateFXSubsystem::GetPostProcessorProxy(ESlatePostRT InSlatePostBufferBit)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573197)

<a id="sym-1573999"></a>

## USlateFXSubsystem::BeginDestroy

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 24 · prototype

```
UE_API void USlateFXSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-1574.md#sym-1573198)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1574000"></a>

## USlateFXSubsystem::GetSlatePostProcessorProxy

Source/Runtime/SlateRHIRenderer/Public/FX/SlateFXSubsystem.h, строка 28 · prototype

```
UE_API TSharedPtr<FSlateRHIPostBufferProcessorProxy> USlateFXSubsystem::GetSlatePostProcessorProxy(ESlatePostRT InPostBufferBit)
```

[Разбор связанной реализации](symbols-1574.md#sym-1573199)

Комментарий исходника

```
Get post processor proxy for a particular post buffer index, if it exists
```

