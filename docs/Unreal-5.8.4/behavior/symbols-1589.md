# Записи 1588001–1589000

[По модулям](README.md) · [Предыдущий том](symbols-1588.md) · [Следующий том](symbols-1590.md)

<a id="sym-1588001"></a>

## UWidgetBlueprintLibrary::GetAllWidgetsWithInterface

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 313 · prototype

```
void UWidgetBlueprintLibrary::GetAllWidgetsWithInterface(const UObject * WorldContextObject,TArray<UUserWidget * > & FoundWidgets,TSubclassOf<UInterface> Interface,bool TopLevelOnly)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587149)

Комментарий исходника

```
Find all widgets in the world with the specified interface.
This is a slow operation, use with caution e.g. do not use every frame.
@param Interface The interface to find. Must be specified or result array will be empty.
@param FoundWidgets Output array of widgets that implement the specified interface.
@param TopLevelOnly Only the widgets that are direct children of the viewport will be returned.
```

<a id="sym-1588002"></a>

## UWidgetBlueprintLibrary::GetInputEventFromKeyEvent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 316 · prototype

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromKeyEvent(const FKeyEvent & Event)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587150)

<a id="sym-1588003"></a>

## UWidgetBlueprintLibrary::GetKeyEventFromAnalogInputEvent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 319 · prototype

```
FKeyEvent UWidgetBlueprintLibrary::GetKeyEventFromAnalogInputEvent(const FAnalogInputEvent & Event)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587151)

<a id="sym-1588004"></a>

## UWidgetBlueprintLibrary::GetInputEventFromCharacterEvent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 322 · prototype

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromCharacterEvent(const FCharacterEvent & Event)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587152)

<a id="sym-1588005"></a>

## UWidgetBlueprintLibrary::GetInputEventFromPointerEvent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 325 · prototype

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromPointerEvent(const FPointerEvent & Event)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587153)

<a id="sym-1588006"></a>

## UWidgetBlueprintLibrary::GetInputEventFromNavigationEvent

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 328 · prototype

```
FInputEvent UWidgetBlueprintLibrary::GetInputEventFromNavigationEvent(const FNavigationEvent & Event)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587154)

<a id="sym-1588007"></a>

## UWidgetBlueprintLibrary::GetSafeZonePadding

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 334 · prototype

```
void UWidgetBlueprintLibrary::GetSafeZonePadding(const UObject * WorldContextObject,FVector4 & SafePadding,FVector2D & SafePaddingScale,FVector4 & SpillOverPadding)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587155)

Комментарий исходника

```
Gets the amount of padding that needs to be added when accounting for the safe zone on TVs.
```

<a id="sym-1588008"></a>

## UWidgetBlueprintLibrary::SetColorVisionDeficiencyType

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 344 · prototype

```
void UWidgetBlueprintLibrary::SetColorVisionDeficiencyType(EColorVisionDeficiency Type,float Severity,bool CorrectDeficiency,bool ShowCorrectionWithDeficiency)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587156)

Комментарий исходника

```
Apply color deficiency correction settings to the game window 
@param Type The type of color deficiency correction to apply.
@param Severity Intensity of the color deficiency correction effect, from 0 to 1.
@param CorrectDeficiency Shifts the color spectrum to the visible range based on the current deficiency type.
@param ShowCorrectionWithDeficiency If you're correcting the color deficiency, you can use this to visualize what the correction looks like with the deficiency.
```

<a id="sym-1588009"></a>

## UWidgetBlueprintLibrary::SetHardwareCursor

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 350 · prototype

```
bool UWidgetBlueprintLibrary::SetHardwareCursor(const UObject * WorldContextObject,EMouseCursor::Type CursorShape,FName CursorName,FVector2D HotSpot)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587157)

Комментарий исходника

```
Loads or sets a hardware cursor from the content directory in the game.
```

<a id="sym-1588010"></a>

## UWidgetBlueprintLibrary::SetWindowTitleBarState

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 353 · prototype

```
void UWidgetBlueprintLibrary::SetWindowTitleBarState(UWidget * TitleBarContent,EWindowTitleBarMode Mode,bool bTitleBarDragEnabled,bool bWindowButtonsVisible,bool bTitleBarVisible)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587158)

<a id="sym-1588011"></a>

## UWidgetBlueprintLibrary::RestorePreviousWindowTitleBarState

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 356 · prototype

```
void UWidgetBlueprintLibrary::RestorePreviousWindowTitleBarState()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587159)

<a id="sym-1588012"></a>

## UWidgetBlueprintLibrary::DECLARE_DYNAMIC_DELEGATE

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 358 · prototype

```
UWidgetBlueprintLibrary::DECLARE_DYNAMIC_DELEGATE(FOnGameWindowCloseButtonClickedDelegate)
```

Явное объявление · строки 358–358

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameWindowCloseButtonClickedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-1588013"></a>

## UWidgetBlueprintLibrary::SetWindowTitleBarOnCloseClickedDelegate

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 361 · prototype

```
void UWidgetBlueprintLibrary::SetWindowTitleBarOnCloseClickedDelegate(FOnGameWindowCloseButtonClickedDelegate Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1588014"></a>

## UWidgetBlueprintLibrary::SetWindowTitleBarCloseButtonActive

Source/Runtime/UMG/Public/Blueprint/WidgetBlueprintLibrary.h, строка 364 · prototype

```
void UWidgetBlueprintLibrary::SetWindowTitleBarCloseButtonActive(bool bActive)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587162)

<a id="sym-1588015"></a>

## FWidgetChild::FWidgetChild

Source/Runtime/UMG/Public/Blueprint/WidgetChild.h, строка 22 · prototype

```
FWidgetChild::FWidgetChild()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587163)

<a id="sym-1588016"></a>

## FWidgetChild::FWidgetChild

Source/Runtime/UMG/Public/Blueprint/WidgetChild.h, строка 23 · prototype

```
FWidgetChild::FWidgetChild(const class UUserWidget * Outer,FName InChildName)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587164)

<a id="sym-1588017"></a>

## FWidgetChild::GetFName

Source/Runtime/UMG/Public/Blueprint/WidgetChild.h, строка 25 · function

```
FName FWidgetChild::GetFName() const
```

AST · строки 25–28

```
27 Возвращает WidgetName
```

<a id="sym-1588018"></a>

## FWidgetChild::GetWidget

Source/Runtime/UMG/Public/Blueprint/WidgetChild.h, строка 30 · function

```
UWidget * FWidgetChild::GetWidget() const
```

Возвращает результат WidgetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает WidgetPtr.Get()
```

<a id="sym-1588019"></a>

## FWidgetChild::Resolve

Source/Runtime/UMG/Public/Blueprint/WidgetChild.h, строка 36 · prototype

```
UWidget * FWidgetChild::Resolve(const class UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587165)

Комментарий исходника

```
Resolves the Widget ptr using it's name.
```

<a id="sym-1588020"></a>

## UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPosition

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 64 · prototype

```
bool UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPosition(const APlayerController * PlayerController,FVector WorldLocation,FVector2D & ScreenPosition,bool bPlayerViewportRelative)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587167)

Комментарий исходника

```
Gets the projected world to screen position for a player, then converts it into a widget
position, which takes into account any quality scaling.
@param PlayerController The player controller to project the position in the world to their screen.
@param WorldLocation The world location to project from.
@param ScreenPosition The position in the viewport with quality scale removed and DPI scale remove.
@param bPlayerViewportRelative Should this be relative to the player viewport subregion (useful when using player attached widgets in split screen or when aspect-ratio constrained)
@return true if the position projects onto the screen.
```

<a id="sym-1588021"></a>

## UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPositionWithDistance

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 72 · prototype

```
bool UWidgetLayoutLibrary::ProjectWorldLocationToWidgetPositionWithDistance(const APlayerController * PlayerController,FVector WorldLocation,FVector & ScreenPosition,bool bPlayerViewportRelative)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587168)

Комментарий исходника

```
Convert a World Space 3D position into a 2D Widget Screen Space position, with distance from the camera the Z component.  This
takes into account any quality scaling as well.

@return true if the world coordinate was successfully projected to the screen.
```

<a id="sym-1588022"></a>

## UWidgetLayoutLibrary::GetViewportScale

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 78 · prototype

```
float UWidgetLayoutLibrary::GetViewportScale(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587169)

Комментарий исходника

```
Gets the current DPI Scale being applied to the viewport and all the Widgets.
```

<a id="sym-1588023"></a>

## UWidgetLayoutLibrary::GetViewportScale

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 83 · prototype

```
float UWidgetLayoutLibrary::GetViewportScale(const UGameViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587170)

Комментарий исходника

```
Gets the current DPI Scale being applied to the viewport and all the Widgets.
```

<a id="sym-1588024"></a>

## UWidgetLayoutLibrary::GetViewportSize

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 89 · prototype

```
FVector2D UWidgetLayoutLibrary::GetViewportSize(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587175)

Комментарий исходника

```
Gets the size of the game viewport.
```

<a id="sym-1588025"></a>

## UWidgetLayoutLibrary::GetViewportWidgetGeometry

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 97 · prototype

```
FGeometry UWidgetLayoutLibrary::GetViewportWidgetGeometry(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587176)

Комментарий исходника

```
Gets the geometry of the widget holding all widgets added to the "Viewport".  You
can use this geometry to convert between absolute and local space of widgets held on this
widget.
```

<a id="sym-1588026"></a>

## UWidgetLayoutLibrary::GetPlayerScreenWidgetGeometry

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 105 · prototype

```
FGeometry UWidgetLayoutLibrary::GetPlayerScreenWidgetGeometry(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587177)

Комментарий исходника

```
Gets the geometry of the widget holding all widgets added to the "Player Screen". You
can use this geometry to convert between absolute and local space of widgets held on this
widget.
```

<a id="sym-1588027"></a>

## UWidgetLayoutLibrary::GetMousePositionOnPlatform

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 111 · prototype

```
FVector2D UWidgetLayoutLibrary::GetMousePositionOnPlatform()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587171)

Комментарий исходника

```
Gets the platform's mouse cursor position.  This is the 'absolute' desktop location of the mouse.
```

<a id="sym-1588028"></a>

## UWidgetLayoutLibrary::GetMousePositionOnViewport

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 117 · prototype

```
FVector2D UWidgetLayoutLibrary::GetMousePositionOnViewport(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587172)

Комментарий исходника

```
Gets the platform's mouse cursor position in the local space of the viewport widget.
```

<a id="sym-1588029"></a>

## UWidgetLayoutLibrary::GetMousePositionScaledByDPI

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 127 · prototype

```
bool UWidgetLayoutLibrary::GetMousePositionScaledByDPI(const APlayerController * Player,float & LocationX,float & LocationY)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587173)

Комментарий исходника

```
UE_DEPRECATED(4.17, "Use GetMousePositionOnViewport() instead.  Optionally and for more options, you can use GetViewportWidgetGeometry and GetPlayerScreenWidgetGeometry are newly introduced to give you the geometry of the viewport and the player screen for widgets to help convert between spaces.")
```

<a id="sym-1588030"></a>

## UWidgetLayoutLibrary::GetMousePositionScaledByDPI

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 128 · prototype

```
bool UWidgetLayoutLibrary::GetMousePositionScaledByDPI(const APlayerController * Player,double & LocationX,double & LocationY)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587174)

<a id="sym-1588031"></a>

## UWidgetLayoutLibrary::SlotAsBorderSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 135 · prototype

```
class:UBorderSlot * UWidgetLayoutLibrary::SlotAsBorderSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587178)

Комментарий исходника

```
Gets the slot object on the child widget as a Border Slot, allowing you to manipulate layout information.
@param Widget The child widget of a border panel.
```

<a id="sym-1588032"></a>

## UWidgetLayoutLibrary::SlotAsCanvasSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 142 · prototype

```
UCanvasPanelSlot * UWidgetLayoutLibrary::SlotAsCanvasSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587179)

Комментарий исходника

```
Gets the slot object on the child widget as a Canvas Slot, allowing you to manipulate layout information.
@param Widget The child widget of a canvas panel.
```

<a id="sym-1588033"></a>

## UWidgetLayoutLibrary::SlotAsGridSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 149 · prototype

```
UGridSlot * UWidgetLayoutLibrary::SlotAsGridSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587180)

Комментарий исходника

```
Gets the slot object on the child widget as a Grid Slot, allowing you to manipulate layout information.
@param Widget The child widget of a grid panel.
```

<a id="sym-1588034"></a>

## UWidgetLayoutLibrary::SlotAsHorizontalBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 156 · prototype

```
UHorizontalBoxSlot * UWidgetLayoutLibrary::SlotAsHorizontalBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587181)

Комментарий исходника

```
Gets the slot object on the child widget as a Horizontal Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Horizontal Box.
```

<a id="sym-1588035"></a>

## UWidgetLayoutLibrary::SlotAsOverlaySlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 163 · prototype

```
UOverlaySlot * UWidgetLayoutLibrary::SlotAsOverlaySlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587182)

Комментарий исходника

```
Gets the slot object on the child widget as a Overlay Slot, allowing you to manipulate layout information.
@param Widget The child widget of a overlay panel.
```

<a id="sym-1588036"></a>

## UWidgetLayoutLibrary::SlotAsUniformGridSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 170 · prototype

```
UUniformGridSlot * UWidgetLayoutLibrary::SlotAsUniformGridSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587183)

Комментарий исходника

```
Gets the slot object on the child widget as a Uniform Grid Slot, allowing you to manipulate layout information.
@param Widget The child widget of a uniform grid panel.
```

<a id="sym-1588037"></a>

## UWidgetLayoutLibrary::SlotAsVerticalBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 177 · prototype

```
UVerticalBoxSlot * UWidgetLayoutLibrary::SlotAsVerticalBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587184)

Комментарий исходника

```
Gets the slot object on the child widget as a Vertical Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Vertical Box.
```

<a id="sym-1588038"></a>

## UWidgetLayoutLibrary::SlotAsScrollBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 185 · prototype

```
UScrollBoxSlot * UWidgetLayoutLibrary::SlotAsScrollBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587185)

Комментарий исходника

```
Gets the slot object on the child widget as a Scroll Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Scroll Box.
```

<a id="sym-1588039"></a>

## UWidgetLayoutLibrary::SlotAsSafeBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 192 · prototype

```
USafeZoneSlot * UWidgetLayoutLibrary::SlotAsSafeBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587186)

Комментарий исходника

```
Gets the slot object on the child widget as a Safe Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Safe Box.
```

<a id="sym-1588040"></a>

## UWidgetLayoutLibrary::SlotAsScaleBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 199 · prototype

```
UScaleBoxSlot * UWidgetLayoutLibrary::SlotAsScaleBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587187)

Комментарий исходника

```
Gets the slot object on the child widget as a Scale Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Scale Box.
```

<a id="sym-1588041"></a>

## UWidgetLayoutLibrary::SlotAsSizeBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 206 · prototype

```
USizeBoxSlot * UWidgetLayoutLibrary::SlotAsSizeBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587188)

Комментарий исходника

```
Gets the slot object on the child widget as a Size Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Size Box.
```

<a id="sym-1588042"></a>

## UWidgetLayoutLibrary::SlotAsStackBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 213 · prototype

```
UStackBoxSlot * UWidgetLayoutLibrary::SlotAsStackBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587189)

Комментарий исходника

```
Gets the slot object on the child widget as a Stack Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Stack Box.
```

<a id="sym-1588043"></a>

## UWidgetLayoutLibrary::SlotAsWrapBoxSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 220 · prototype

```
UWrapBoxSlot * UWidgetLayoutLibrary::SlotAsWrapBoxSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587190)

Комментарий исходника

```
Gets the slot object on the child widget as a Wrap Box Slot, allowing you to manipulate its information.
@param Widget The child widget of a Wrap Box.
```

<a id="sym-1588044"></a>

## UWidgetLayoutLibrary::SlotAsWidgetSwitcherSlot

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 227 · prototype

```
UWidgetSwitcherSlot * UWidgetLayoutLibrary::SlotAsWidgetSwitcherSlot(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587191)

Комментарий исходника

```
Gets the slot object on the child widget as a Widget Switcher Slot, allowing you to manipulate its information.
@param Widget The child widget of a Widget Switcher Slot.
```

<a id="sym-1588045"></a>

## UWidgetLayoutLibrary::RemoveAllWidgets

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 233 · prototype

```
void UWidgetLayoutLibrary::RemoveAllWidgets(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587192)

Комментарий исходника

```
Removes all widgets from the viewport.
```

<a id="sym-1588046"></a>

## UWidgetLayoutLibrary::GetDesignTimeInfo

Source/Runtime/UMG/Public/Blueprint/WidgetLayoutLibrary.h, строка 247 · prototype

```
FWidgetDesignTimeInfo UWidgetLayoutLibrary::GetDesignTimeInfo(const UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587193)

Комментарий исходника

```
Returns design-time preview information from the UMG Designer.
Use this in PreConstruct to adapt widget layout to the designer's current preview
dimensions (e.g., switching between portrait and landscape layouts).

Logs an error and returns zeroed values if called outside of a design-time preview
(e.g., at runtime or from a non-preview context). Use viewport/display system
queries instead for runtime orientation.

@param Widget	The calling widget (auto-filled via DefaultToSelf).
```

<a id="sym-1588047"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 17 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(UWidget *,FCustomWidgetNavigationDelegate,EUINavigation,Navigation)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (UWidget *,FCustomWidgetNavigationDelegate,EUINavigation,Navigation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1588048"></a>

## FWidgetNavigationData::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 25 · prototype

```
FWidgetNavigationData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1588049"></a>

## FWidgetNavigationData::Resolve

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 41 · prototype

```
void FWidgetNavigationData::Resolve(class UUserWidget * Outer,class UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586848)

<a id="sym-1588050"></a>

## FWidgetNavigationData::TryToRenameBinding

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 44 · prototype

```
void FWidgetNavigationData::TryToRenameBinding(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586849)

<a id="sym-1588051"></a>

## UWidgetNavigation::GetNavigationData

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 92 · prototype

```
FWidgetNavigationData & UWidgetNavigation::GetNavigationData(EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586851)

<a id="sym-1588052"></a>

## UWidgetNavigation::GetNavigationRule

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 95 · prototype

```
EUINavigationRule UWidgetNavigation::GetNavigationRule(EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586852)

<a id="sym-1588053"></a>

## UWidgetNavigation::TryToRenameBinding

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 98 · prototype

```
void UWidgetNavigation::TryToRenameBinding(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586853)

Комментарий исходника

```
Try to rename any explicit or custom bindings from an old to a new name. This method can be overridden to customize resolving rules.
```

<a id="sym-1588054"></a>

## UWidgetNavigation::ResolveRules

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 103 · prototype

```
void UWidgetNavigation::ResolveRules(class UUserWidget * Outer,class UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586854)

Комментарий исходника

```
Resolve widget names. This method can be overridden to customize resolving rules.
```

<a id="sym-1588055"></a>

## UWidgetNavigation::UpdateMetaData

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 106 · prototype

```
void UWidgetNavigation::UpdateMetaData(TSharedRef<FNavigationMetaData> MetaData)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586855)

Комментарий исходника

```
Updates a slate metadata object to match this configured navigation ruleset.
```

<a id="sym-1588056"></a>

## UWidgetNavigation::IsDefaultNavigation

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 109 · prototype

```
bool UWidgetNavigation::IsDefaultNavigation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586856)

Комментарий исходника

```
@return true if the configured navigation object is the same as an un-customized navigation rule set.
```

<a id="sym-1588057"></a>

## UWidgetNavigation::UpdateMetaDataEntry

Source/Runtime/UMG/Public/Blueprint/WidgetNavigation.h, строка 113 · prototype

```
void UWidgetNavigation::UpdateMetaDataEntry(TSharedRef<FNavigationMetaData> MetaData,const FWidgetNavigationData & NavData,EUINavigation Nav)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586857)

<a id="sym-1588058"></a>

## UWidgetTree::GetWorld

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 26 · prototype

```
UWorld * UWidgetTree::GetWorld() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587196)

Комментарий исходника

```
Begin UObject
```

<a id="sym-1588059"></a>

## UWidgetTree::IsCapturingAsRootObjectForTransaction

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 29 · prototype

```
bool UWidgetTree::IsCapturingAsRootObjectForTransaction() const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587195)

<a id="sym-1588060"></a>

## UWidgetTree::FindWidget

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 34 · prototype

```
UWidget * UWidgetTree::FindWidget(const FName & Name) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587197)

Комментарий исходника

```
Finds the widget in the tree by name.
```

<a id="sym-1588061"></a>

## UWidgetTree::FindWidget

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 37 · prototype

```
UWidget * UWidgetTree::FindWidget(TSharedRef<SWidget> InWidget) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587199)

Комментарий исходника

```
Finds a widget in the tree using the native widget as the key.
```

<a id="sym-1588062"></a>

## UWidgetTree::FindWidget

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 41 · function

```
WidgetT * UWidgetTree::FindWidget(const FName & Name) const
```

AST · строки 41–44

```
43 Возвращает Cast<WidgetT>(FindWidget(Name))
```

<a id="sym-1588063"></a>

## UWidgetTree::RemoveWidget

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 47 · prototype

```
bool UWidgetTree::RemoveWidget(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587205)

Комментарий исходника

```
Removes the widget from the hierarchy and all sub widgets.
```

<a id="sym-1588064"></a>

## UWidgetTree::FindWidgetParent

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 50 · prototype

```
class:UPanelWidget * UWidgetTree::FindWidgetParent(UWidget * Widget,int32 & OutChildIndex)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587201)

Комментарий исходника

```
Gets the parent widget of a given widget, and potentially the child index.
```

<a id="sym-1588065"></a>

## UWidgetTree::FindWidgetChild

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 56 · prototype

```
UWidget * UWidgetTree::FindWidgetChild(UPanelWidget * ParentWidget,FName ChildWidgetName,int32 & OutChildIndex)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587202)

Комментарий исходника

```
Searches recursively through the children of the given ParentWidget to find a child widget of the given name.
If successful, also gets the index the child ultimately occupies within the starting ParentWidget (INDEX_NONE otherwise)
```

<a id="sym-1588066"></a>

## UWidgetTree::FindChildIndex

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 62 · prototype

```
int32 UWidgetTree::FindChildIndex(const UPanelWidget * ParentWidget,const UWidget * ChildWidget)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587204)

Комментарий исходника

```
Determines the child index of the given ParentWidget that the given ChildWidget ultimately occupies, accounting for nesting
@return The child slot index within ParentWidget that ChildWidget ultimately occupies (INDEX_NONE if ChildWidget is not within ParentWidget at any level)
```

<a id="sym-1588067"></a>

## UWidgetTree::GetAllWidgets

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 65 · prototype

```
void UWidgetTree::GetAllWidgets(TArray<UWidget * > & Widgets) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587207)

Комментарий исходника

```
Gathers all the widgets in the tree recursively
```

<a id="sym-1588068"></a>

## UWidgetTree::GetChildWidgets

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 68 · prototype

```
void UWidgetTree::GetChildWidgets(UWidget * Parent,TArray<UWidget * > & Widgets)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587209)

Комментарий исходника

```
Gathers descendant child widgets of a parent widget.
```

<a id="sym-1588069"></a>

## UWidgetTree::TryMoveWidgetToNewTree

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 71 · prototype

```
bool UWidgetTree::TryMoveWidgetToNewTree(UWidget * Widget,UWidgetTree * DestinationTree)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587206)

Комментарий исходника

```
Attempts to move a constructed Widget to another tree. Returns true on a successful move.
```

<a id="sym-1588070"></a>

## UWidgetTree::ForEachWidget

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 78 · prototype

```
void UWidgetTree::ForEachWidget(TFunctionRef<void (UWidget *)> Predicate) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587211)

Комментарий исходника

```
Iterates through all widgets including widgets contained in named slots, other than
investigating named slots, this code does not dive into foreign WidgetTrees, as would exist
inside another user widget.
```

<a id="sym-1588071"></a>

## UWidgetTree::ForEachWidgetAndDescendants

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 84 · prototype

```
void UWidgetTree::ForEachWidgetAndDescendants(TFunctionRef<void (UWidget *)> Predicate) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587212)

Комментарий исходника

```
Iterates through all widgets including widgets contained in named slots, other than
investigating named slots.  This includes foreign widget trees inside of other UserWidgets.
```

<a id="sym-1588072"></a>

## UWidgetTree::ForWidgetAndChildren

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 91 · prototype

```
void UWidgetTree::ForWidgetAndChildren(UWidget * Widget,TFunctionRef<void (UWidget *)> Predicate)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587214)

Комментарий исходника

```
Iterates through all child widgets including widgets contained in named slots, other than
investigating named slots, this code does not dive into foreign WidgetTrees, as would exist
inside another user widget.
```

<a id="sym-1588073"></a>

## UWidgetTree::ForEachWidgetUntil

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 96 · prototype

```
void UWidgetTree::ForEachWidgetUntil(TFunctionRef<bool (UWidget *)> Predicate) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587215)

Комментарий исходника

```
Iterates widgets according to ForEachWidget until Predicate returns false.
```

<a id="sym-1588074"></a>

## UWidgetTree::ForEachWidgetAndChildrenUntil

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 101 · prototype

```
bool UWidgetTree::ForEachWidgetAndChildrenUntil(UWidget * Widget,TFunctionRef<bool (UWidget *)> Predicate)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587216)

Комментарий исходника

```
Iterates widgets according to ForWidgetAndChildren until Predicate returns false.
```

<a id="sym-1588075"></a>

## UWidgetTree::ConstructWidget

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 106 · function

```
WidgetT * UWidgetTree::ConstructWidget(TSubclassOf<WidgetT> WidgetClass=WidgetT::StaticClass (),FName WidgetName=NAME_None)
```

AST · строки 106–122

```
108 Если (WidgetClass != nullptr)
110   Если (std::is_base_of_v<UUserWidget, WidgetT>)
112     Возвращает CreateWidget<WidgetT>(this, *WidgetClass, WidgetName)
114   Иначе
116     Операция — static_assert(std::is_base_of_v<UWidget, WidgetT>, "WidgetTree::ConstructWidget can only create UWidget objects.");
117     Возвращает NewObject<WidgetT>(this, WidgetClass, WidgetName, RF_Transactional)
121 Возвращает nullptr
```

<a id="sym-1588076"></a>

## UWidgetTree::GetSlotNames

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 128 · prototype

```
void UWidgetTree::GetSlotNames(TArray<FName> & SlotNames) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587217)

Комментарий исходника

```
Gets the names for slots that we can store widgets into.
```

<a id="sym-1588077"></a>

## UWidgetTree::GetContentForSlot

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 131 · prototype

```
UWidget * UWidgetTree::GetContentForSlot(FName SlotName) const
```

[Разбор связанной реализации](symbols-1588.md#sym-1587218)

Комментарий исходника

```
Gets the widget for a given slot by name, will return nullptr if no widget is in the slot.
```

<a id="sym-1588078"></a>

## UWidgetTree::SetContentForSlot

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 134 · prototype

```
void UWidgetTree::SetContentForSlot(FName SlotName,UWidget * Content)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587219)

Комментарий исходника

```
Sets the widget for a given slot by name.
```

<a id="sym-1588079"></a>

## UWidgetTree::PreSave

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 139 · prototype

```
void UWidgetTree::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1588.md#sym-1587220)

Комментарий исходника

```
UObject interface
```

<a id="sym-1588080"></a>

## UWidgetTree::PostLoad

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 140 · prototype

```
void UWidgetTree::PostLoad()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587222)

<a id="sym-1588081"></a>

## UWidgetTree::FixupOrphanedWidgetNames

Source/Runtime/UMG/Public/Blueprint/WidgetTree.h, строка 144 · prototype

```
void UWidgetTree::FixupOrphanedWidgetNames()
```

[Разбор связанной реализации](symbols-1588.md#sym-1587223)

<a id="sym-1588082"></a>

## UBackgroundBlur::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 76 · prototype

```
void UBackgroundBlur::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584657)

<a id="sym-1588083"></a>

## UBackgroundBlur::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 79 · prototype

```
void UBackgroundBlur::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584683)

<a id="sym-1588084"></a>

## UBackgroundBlur::GetPaletteCategory

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 80 · prototype

```
const FText UBackgroundBlur::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584684)

<a id="sym-1588085"></a>

## UBackgroundBlur::SetPadding

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 84 · prototype

```
void UBackgroundBlur::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584663)

<a id="sym-1588086"></a>

## UBackgroundBlur::GetPadding

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 86 · prototype

```
FMargin UBackgroundBlur::GetPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584664)

<a id="sym-1588087"></a>

## UBackgroundBlur::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 89 · prototype

```
void UBackgroundBlur::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584665)

<a id="sym-1588088"></a>

## UBackgroundBlur::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 91 · prototype

```
EHorizontalAlignment UBackgroundBlur::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584666)

<a id="sym-1588089"></a>

## UBackgroundBlur::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 94 · prototype

```
void UBackgroundBlur::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584667)

<a id="sym-1588090"></a>

## UBackgroundBlur::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 96 · prototype

```
EVerticalAlignment UBackgroundBlur::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584668)

<a id="sym-1588091"></a>

## UBackgroundBlur::SetApplyAlphaToBlur

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 99 · prototype

```
void UBackgroundBlur::SetApplyAlphaToBlur(bool bInApplyAlphaToBlur)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584669)

<a id="sym-1588092"></a>

## UBackgroundBlur::GetApplyAlphaToBlur

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 101 · prototype

```
bool UBackgroundBlur::GetApplyAlphaToBlur() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584670)

<a id="sym-1588093"></a>

## UBackgroundBlur::SetOverrideAutoRadiusCalculation

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 103 · prototype

```
void UBackgroundBlur::SetOverrideAutoRadiusCalculation(bool InOverrideAutoRadiusCalculation)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584671)

<a id="sym-1588094"></a>

## UBackgroundBlur::GetOverrideAutoRadiusCalculation

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 105 · prototype

```
bool UBackgroundBlur::GetOverrideAutoRadiusCalculation() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584672)

<a id="sym-1588095"></a>

## UBackgroundBlur::SetBlurRadius

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 108 · prototype

```
void UBackgroundBlur::SetBlurRadius(int32 InBlurRadius)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584673)

<a id="sym-1588096"></a>

## UBackgroundBlur::GetBlurRadius

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 110 · prototype

```
int32 UBackgroundBlur::GetBlurRadius() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584674)

<a id="sym-1588097"></a>

## UBackgroundBlur::SetBlurStrength

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 113 · prototype

```
void UBackgroundBlur::SetBlurStrength(float InStrength)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584675)

<a id="sym-1588098"></a>

## UBackgroundBlur::GetBlurStrength

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 115 · prototype

```
float UBackgroundBlur::GetBlurStrength() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584676)

<a id="sym-1588099"></a>

## UBackgroundBlur::SetCornerRadius

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 118 · prototype

```
void UBackgroundBlur::SetCornerRadius(FVector4 InCornerRadius)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584677)

<a id="sym-1588100"></a>

## UBackgroundBlur::GetCornerRadius

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 120 · prototype

```
FVector4 UBackgroundBlur::GetCornerRadius() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584678)

<a id="sym-1588101"></a>

## UBackgroundBlur::SetLowQualityFallbackBrush

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 123 · prototype

```
void UBackgroundBlur::SetLowQualityFallbackBrush(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584679)

<a id="sym-1588102"></a>

## UBackgroundBlur::GetLowQualityFallbackBrush

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 125 · prototype

```
FSlateBrush UBackgroundBlur::GetLowQualityFallbackBrush() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584680)

<a id="sym-1588103"></a>

## UBackgroundBlur::Serialize

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 128 · prototype

```
void UBackgroundBlur::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584681)

Комментарий исходника

```
UObject interface
```

<a id="sym-1588104"></a>

## UBackgroundBlur::PostLoad

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 129 · prototype

```
void UBackgroundBlur::PostLoad()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584682)

<a id="sym-1588105"></a>

## UBackgroundBlur::GetSlotClass

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 133 · prototype

```
UClass * UBackgroundBlur::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584658)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588106"></a>

## UBackgroundBlur::RebuildWidget

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 134 · prototype

```
TSharedRef<SWidget> UBackgroundBlur::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584659)

<a id="sym-1588107"></a>

## UBackgroundBlur::SynchronizeProperties

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 135 · prototype

```
void UBackgroundBlur::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584660)

<a id="sym-1588108"></a>

## UBackgroundBlur::OnSlotAdded

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 138 · prototype

```
void UBackgroundBlur::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584661)

Комментарий исходника

```
UPanelWidget interface
```

<a id="sym-1588109"></a>

## UBackgroundBlur::OnSlotRemoved

Source/Runtime/UMG/Public/Components/BackgroundBlur.h, строка 139 · prototype

```
void UBackgroundBlur::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584662)

<a id="sym-1588110"></a>

## UBackgroundBlurSlot::GetPadding

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 25 · prototype

```
FMargin UBackgroundBlurSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584688)

<a id="sym-1588111"></a>

## UBackgroundBlurSlot::SetPadding

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 28 · prototype

```
void UBackgroundBlurSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584689)

<a id="sym-1588112"></a>

## UBackgroundBlurSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 30 · prototype

```
EHorizontalAlignment UBackgroundBlurSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584690)

<a id="sym-1588113"></a>

## UBackgroundBlurSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 33 · prototype

```
void UBackgroundBlurSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584691)

<a id="sym-1588114"></a>

## UBackgroundBlurSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 35 · prototype

```
EVerticalAlignment UBackgroundBlurSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584692)

<a id="sym-1588115"></a>

## UBackgroundBlurSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 38 · prototype

```
void UBackgroundBlurSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584693)

<a id="sym-1588116"></a>

## UBackgroundBlurSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 59 · prototype

```
void UBackgroundBlurSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584694)

Комментарий исходника

```
~ Begin UPanelSlot interface
```

<a id="sym-1588117"></a>

## UBackgroundBlurSlot::BuildSlot

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 63 · prototype

```
void UBackgroundBlurSlot::BuildSlot(TSharedRef<SBackgroundBlur> InBackgroundBlur)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584687)

Комментарий исходника

```
Builds the underlying slot for the slate BackgroundBlur.
```

<a id="sym-1588118"></a>

## UBackgroundBlurSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 65 · prototype

```
void UBackgroundBlurSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584686)

<a id="sym-1588119"></a>

## UBackgroundBlurSlot::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/BackgroundBlurSlot.h, строка 72 · prototype

```
void UBackgroundBlurSlot::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584695)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1588120"></a>

## UBorder::GetContentColorAndOpacity

Source/Runtime/UMG/Public/Components/Border.h, строка 110 · prototype

```
FLinearColor UBorder::GetContentColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584703)

<a id="sym-1588121"></a>

## UBorder::SetContentColorAndOpacity

Source/Runtime/UMG/Public/Components/Border.h, строка 114 · prototype

```
void UBorder::SetContentColorAndOpacity(FLinearColor InContentColorAndOpacity)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584704)

<a id="sym-1588122"></a>

## UBorder::GetPadding

Source/Runtime/UMG/Public/Components/Border.h, строка 116 · prototype

```
FMargin UBorder::GetPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584705)

<a id="sym-1588123"></a>

## UBorder::SetPadding

Source/Runtime/UMG/Public/Components/Border.h, строка 119 · prototype

```
void UBorder::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584706)

<a id="sym-1588124"></a>

## UBorder::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/Border.h, строка 121 · prototype

```
EHorizontalAlignment UBorder::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584707)

<a id="sym-1588125"></a>

## UBorder::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/Border.h, строка 124 · prototype

```
void UBorder::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584708)

<a id="sym-1588126"></a>

## UBorder::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/Border.h, строка 126 · prototype

```
EVerticalAlignment UBorder::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584709)

<a id="sym-1588127"></a>

## UBorder::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/Border.h, строка 129 · prototype

```
void UBorder::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584710)

<a id="sym-1588128"></a>

## UBorder::GetBrushColor

Source/Runtime/UMG/Public/Components/Border.h, строка 132 · prototype

```
FLinearColor UBorder::GetBrushColor() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584711)

<a id="sym-1588129"></a>

## UBorder::SetBrushColor

Source/Runtime/UMG/Public/Components/Border.h, строка 136 · prototype

```
void UBorder::SetBrushColor(FLinearColor InBrushColor)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584712)

<a id="sym-1588130"></a>

## UBorder::SetBrush

Source/Runtime/UMG/Public/Components/Border.h, строка 140 · prototype

```
void UBorder::SetBrush(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584717)

<a id="sym-1588131"></a>

## UBorder::SetBrushFromAsset

Source/Runtime/UMG/Public/Components/Border.h, строка 144 · prototype

```
void UBorder::SetBrushFromAsset(USlateBrushAsset * Asset)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584718)

<a id="sym-1588132"></a>

## UBorder::SetBrushFromTexture

Source/Runtime/UMG/Public/Components/Border.h, строка 148 · prototype

```
void UBorder::SetBrushFromTexture(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584719)

<a id="sym-1588133"></a>

## UBorder::SetBrushFromMaterial

Source/Runtime/UMG/Public/Components/Border.h, строка 152 · prototype

```
void UBorder::SetBrushFromMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584720)

<a id="sym-1588134"></a>

## UBorder::GetShowEffectWhenDisabled

Source/Runtime/UMG/Public/Components/Border.h, строка 155 · prototype

```
bool UBorder::GetShowEffectWhenDisabled() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584721)

<a id="sym-1588135"></a>

## UBorder::SetShowEffectWhenDisabled

Source/Runtime/UMG/Public/Components/Border.h, строка 159 · prototype

```
void UBorder::SetShowEffectWhenDisabled(bool bInShowEffectWhenDisabled)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584722)

<a id="sym-1588136"></a>

## UBorder::GetDynamicMaterial

Source/Runtime/UMG/Public/Components/Border.h, строка 163 · prototype

```
UMaterialInstanceDynamic * UBorder::GetDynamicMaterial()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584723)

<a id="sym-1588137"></a>

## UBorder::GetDesiredSizeScale

Source/Runtime/UMG/Public/Components/Border.h, строка 167 · prototype

```
FVector2D UBorder::GetDesiredSizeScale() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584724)

Комментарий исходника

```
Gets the DesiredSizeScale of this border.
```

<a id="sym-1588138"></a>

## UBorder::SetDesiredSizeScale

Source/Runtime/UMG/Public/Components/Border.h, строка 175 · prototype

```
void UBorder::SetDesiredSizeScale(FVector2D InScale)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584725)

Комментарий исходника

```
Sets the DesiredSizeScale of this border.

@param InScale    The X and Y multipliers for the desired size
```

<a id="sym-1588139"></a>

## UBorder::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Border.h, строка 180 · prototype

```
void UBorder::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584699)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588140"></a>

## UBorder::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Border.h, строка 184 · prototype

```
void UBorder::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584697)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588141"></a>

## UBorder::PostLoad

Source/Runtime/UMG/Public/Components/Border.h, строка 188 · prototype

```
void UBorder::PostLoad()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584727)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1588142"></a>

## UBorder::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/Border.h, строка 193 · prototype

```
void UBorder::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584728)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1588143"></a>

## UBorder::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Border.h, строка 196 · prototype

```
const FText UBorder::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584729)

<a id="sym-1588144"></a>

## UBorder::GetSlotClass

Source/Runtime/UMG/Public/Components/Border.h, строка 202 · prototype

```
UClass * UBorder::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584700)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588145"></a>

## UBorder::OnSlotAdded

Source/Runtime/UMG/Public/Components/Border.h, строка 203 · prototype

```
void UBorder::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584701)

<a id="sym-1588146"></a>

## UBorder::OnSlotRemoved

Source/Runtime/UMG/Public/Components/Border.h, строка 204 · prototype

```
void UBorder::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584702)

<a id="sym-1588147"></a>

## UBorder::RebuildWidget

Source/Runtime/UMG/Public/Components/Border.h, строка 212 · prototype

```
TSharedRef<SWidget> UBorder::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584698)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588148"></a>

## UBorder::HandleMouseButtonDown

Source/Runtime/UMG/Public/Components/Border.h, строка 215 · prototype

```
FReply UBorder::HandleMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584713)

<a id="sym-1588149"></a>

## UBorder::HandleMouseButtonUp

Source/Runtime/UMG/Public/Components/Border.h, строка 216 · prototype

```
FReply UBorder::HandleMouseButtonUp(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584714)

<a id="sym-1588150"></a>

## UBorder::HandleMouseMove

Source/Runtime/UMG/Public/Components/Border.h, строка 217 · prototype

```
FReply UBorder::HandleMouseMove(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584715)

<a id="sym-1588151"></a>

## UBorder::HandleMouseDoubleClick

Source/Runtime/UMG/Public/Components/Border.h, строка 218 · prototype

```
FReply UBorder::HandleMouseDoubleClick(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584716)

<a id="sym-1588152"></a>

## UBorder::ConvertImage

Source/Runtime/UMG/Public/Components/Border.h, строка 221 · prototype

```
const FSlateBrush * UBorder::ConvertImage(TAttribute<FSlateBrush> InImageAsset) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584726)

Комментарий исходника

```
Translates the bound brush data and assigns it to the cached brush used by this widget.
```

<a id="sym-1588153"></a>

## UBorderSlot::GetPadding

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 26 · prototype

```
FMargin UBorderSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584733)

<a id="sym-1588154"></a>

## UBorderSlot::SetPadding

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 29 · prototype

```
void UBorderSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584734)

<a id="sym-1588155"></a>

## UBorderSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 31 · prototype

```
EHorizontalAlignment UBorderSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584735)

<a id="sym-1588156"></a>

## UBorderSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 34 · prototype

```
void UBorderSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584736)

<a id="sym-1588157"></a>

## UBorderSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 36 · prototype

```
EVerticalAlignment UBorderSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584737)

<a id="sym-1588158"></a>

## UBorderSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 39 · prototype

```
void UBorderSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584738)

<a id="sym-1588159"></a>

## UBorderSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 60 · prototype

```
void UBorderSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584739)

Комментарий исходника

```
~ Begin UPanelSlot interface
```

<a id="sym-1588160"></a>

## UBorderSlot::BuildSlot

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 64 · prototype

```
void UBorderSlot::BuildSlot(TSharedRef<SBorder> InBorder)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584732)

Комментарий исходника

```
Builds the underlying slot for the slate border.
```

<a id="sym-1588161"></a>

## UBorderSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 66 · prototype

```
void UBorderSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584731)

<a id="sym-1588162"></a>

## UBorderSlot::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/BorderSlot.h, строка 73 · prototype

```
void UBorderSlot::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584740)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1588163"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Button.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnButtonClickedEvent)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonClickedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588164"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Button.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnButtonPressedEvent)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonPressedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588165"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Button.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnButtonReleasedEvent)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonReleasedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588166"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/Button.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnButtonHoverEvent)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnButtonHoverEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588167"></a>

## UButton::SetStyle

Source/Runtime/UMG/Public/Components/Button.h, строка 117 · prototype

```
void UButton::SetStyle(const FButtonStyle & InStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584748)

Комментарий исходника

```
Sets the color multiplier for the button background
```

<a id="sym-1588168"></a>

## UButton::GetStyle

Source/Runtime/UMG/Public/Components/Button.h, строка 119 · prototype

```
const FButtonStyle & UButton::GetStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584749)

<a id="sym-1588169"></a>

## UButton::SetColorAndOpacity

Source/Runtime/UMG/Public/Components/Button.h, строка 123 · prototype

```
void UButton::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584750)

Комментарий исходника

```
Sets the color multiplier for the button content
```

<a id="sym-1588170"></a>

## UButton::GetColorAndOpacity

Source/Runtime/UMG/Public/Components/Button.h, строка 125 · prototype

```
FLinearColor UButton::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584751)

<a id="sym-1588171"></a>

## UButton::SetBackgroundColor

Source/Runtime/UMG/Public/Components/Button.h, строка 129 · prototype

```
void UButton::SetBackgroundColor(FLinearColor InBackgroundColor)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584752)

Комментарий исходника

```
Sets the color multiplier for the button background
```

<a id="sym-1588172"></a>

## UButton::GetBackgroundColor

Source/Runtime/UMG/Public/Components/Button.h, строка 131 · prototype

```
FLinearColor UButton::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584753)

<a id="sym-1588173"></a>

## UButton::IsPressed

Source/Runtime/UMG/Public/Components/Button.h, строка 139 · prototype

```
bool UButton::IsPressed() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584754)

Комментарий исходника

```
Returns true if the user is actively pressing the button.  Do not use this for detecting 'Clicks', use the OnClicked event instead.

@return true if the user is actively pressing the button otherwise false.
```

<a id="sym-1588174"></a>

## UButton::SetClickMethod

Source/Runtime/UMG/Public/Components/Button.h, строка 142 · prototype

```
void UButton::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584755)

<a id="sym-1588175"></a>

## UButton::GetClickMethod

Source/Runtime/UMG/Public/Components/Button.h, строка 144 · prototype

```
EButtonClickMethod::Type UButton::GetClickMethod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584756)

<a id="sym-1588176"></a>

## UButton::SetTouchMethod

Source/Runtime/UMG/Public/Components/Button.h, строка 147 · prototype

```
void UButton::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584757)

<a id="sym-1588177"></a>

## UButton::GetTouchMethod

Source/Runtime/UMG/Public/Components/Button.h, строка 149 · prototype

```
EButtonTouchMethod::Type UButton::GetTouchMethod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584758)

<a id="sym-1588178"></a>

## UButton::SetPressMethod

Source/Runtime/UMG/Public/Components/Button.h, строка 152 · prototype

```
void UButton::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584759)

<a id="sym-1588179"></a>

## UButton::GetPressMethod

Source/Runtime/UMG/Public/Components/Button.h, строка 154 · prototype

```
EButtonPressMethod::Type UButton::GetPressMethod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584760)

<a id="sym-1588180"></a>

## UButton::GetIsFocusable

Source/Runtime/UMG/Public/Components/Button.h, строка 156 · prototype

```
bool UButton::GetIsFocusable() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584761)

<a id="sym-1588181"></a>

## UButton::SetAllowDragDrop

Source/Runtime/UMG/Public/Components/Button.h, строка 159 · prototype

```
void UButton::SetAllowDragDrop(bool bInAllowDragDrop)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584762)

<a id="sym-1588182"></a>

## UButton::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Button.h, строка 164 · prototype

```
void UButton::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584744)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588183"></a>

## UButton::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Button.h, строка 168 · prototype

```
void UButton::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584742)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588184"></a>

## UButton::PostLoad

Source/Runtime/UMG/Public/Components/Button.h, строка 172 · prototype

```
void UButton::PostLoad()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584764)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1588185"></a>

## UButton::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Button.h, строка 176 · prototype

```
const FText UButton::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584778)

<a id="sym-1588186"></a>

## UButton::GetSlotClass

Source/Runtime/UMG/Public/Components/Button.h, строка 182 · prototype

```
UClass * UButton::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584745)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588187"></a>

## UButton::OnSlotAdded

Source/Runtime/UMG/Public/Components/Button.h, строка 183 · prototype

```
void UButton::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584746)

<a id="sym-1588188"></a>

## UButton::OnSlotRemoved

Source/Runtime/UMG/Public/Components/Button.h, строка 184 · prototype

```
void UButton::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584747)

<a id="sym-1588189"></a>

## UButton::SlateHandleClicked

Source/Runtime/UMG/Public/Components/Button.h, строка 189 · prototype

```
FReply UButton::SlateHandleClicked()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584765)

Комментарий исходника

```
Handle the actual click event from slate and forward it on
```

<a id="sym-1588190"></a>

## UButton::SlateHandlePressed

Source/Runtime/UMG/Public/Components/Button.h, строка 190 · prototype

```
void UButton::SlateHandlePressed()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584766)

<a id="sym-1588191"></a>

## UButton::SlateHandleReleased

Source/Runtime/UMG/Public/Components/Button.h, строка 191 · prototype

```
void UButton::SlateHandleReleased()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584767)

<a id="sym-1588192"></a>

## UButton::SlateHandleHovered

Source/Runtime/UMG/Public/Components/Button.h, строка 192 · prototype

```
void UButton::SlateHandleHovered()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584768)

<a id="sym-1588193"></a>

## UButton::SlateHandleUnhovered

Source/Runtime/UMG/Public/Components/Button.h, строка 193 · prototype

```
void UButton::SlateHandleUnhovered()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584769)

<a id="sym-1588194"></a>

## UButton::SlateHandleOnReceivedFocus

Source/Runtime/UMG/Public/Components/Button.h, строка 194 · prototype

```
void UButton::SlateHandleOnReceivedFocus()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584770)

<a id="sym-1588195"></a>

## UButton::SlateHandleOnLostFocus

Source/Runtime/UMG/Public/Components/Button.h, строка 195 · prototype

```
void UButton::SlateHandleOnLostFocus()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584771)

<a id="sym-1588196"></a>

## UButton::SlateHandleDragDetected

Source/Runtime/UMG/Public/Components/Button.h, строка 198 · prototype

```
FReply UButton::SlateHandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584772)

Комментарий исходника

```
Drag and Drop
```

<a id="sym-1588197"></a>

## UButton::SlateHandleDragEnter

Source/Runtime/UMG/Public/Components/Button.h, строка 199 · prototype

```
void UButton::SlateHandleDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584773)

<a id="sym-1588198"></a>

## UButton::SlateHandleDragLeave

Source/Runtime/UMG/Public/Components/Button.h, строка 200 · prototype

```
void UButton::SlateHandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584774)

<a id="sym-1588199"></a>

## UButton::SlateHandleDragOver

Source/Runtime/UMG/Public/Components/Button.h, строка 201 · prototype

```
FReply UButton::SlateHandleDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584775)

<a id="sym-1588200"></a>

## UButton::SlateHandleDrop

Source/Runtime/UMG/Public/Components/Button.h, строка 202 · prototype

```
FReply UButton::SlateHandleDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584776)

<a id="sym-1588201"></a>

## UButton::InitIsFocusable

Source/Runtime/UMG/Public/Components/Button.h, строка 206 · prototype

```
void UButton::InitIsFocusable(bool InIsFocusable)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584763)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1588202"></a>

## UButton::RebuildWidget

Source/Runtime/UMG/Public/Components/Button.h, строка 209 · prototype

```
TSharedRef<SWidget> UButton::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584743)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588203"></a>

## UButton::RebuildDesignWidget

Source/Runtime/UMG/Public/Components/Button.h, строка 211 · function

```
TSharedRef<SWidget> UButton::RebuildDesignWidget(TSharedRef<SWidget> Content)
```

AST · строки 211–211

```
211 Возвращает Content
```

<a id="sym-1588204"></a>

## UButton::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/Button.h, строка 216 · prototype

```
TSharedPtr<SWidget> UButton::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584777)

<a id="sym-1588205"></a>

## UButtonSlot::GetPadding

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 40 · prototype

```
FMargin UButtonSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584782)

<a id="sym-1588206"></a>

## UButtonSlot::SetPadding

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 43 · prototype

```
void UButtonSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584783)

<a id="sym-1588207"></a>

## UButtonSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 45 · prototype

```
EHorizontalAlignment UButtonSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584784)

<a id="sym-1588208"></a>

## UButtonSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 48 · prototype

```
void UButtonSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584785)

<a id="sym-1588209"></a>

## UButtonSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 50 · prototype

```
EVerticalAlignment UButtonSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584786)

<a id="sym-1588210"></a>

## UButtonSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 53 · prototype

```
void UButtonSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584787)

<a id="sym-1588211"></a>

## UButtonSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 56 · prototype

```
void UButtonSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584788)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1588212"></a>

## UButtonSlot::BuildSlot

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 60 · prototype

```
void UButtonSlot::BuildSlot(TSharedRef<SButton> InButton)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584781)

Комментарий исходника

```
Builds the underlying slot for the slate button.
```

<a id="sym-1588213"></a>

## UButtonSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ButtonSlot.h, строка 62 · prototype

```
void UButtonSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584780)

<a id="sym-1588214"></a>

## UCanvasPanel::AddChildToCanvas

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 33 · prototype

```
UCanvasPanelSlot * UCanvasPanel::AddChildToCanvas(UWidget * Content)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584795)

<a id="sym-1588215"></a>

## UCanvasPanel::GetCanvasWidget

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 36 · prototype

```
TSharedPtr<class SConstraintCanvas> UCanvasPanel::GetCanvasWidget() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584796)

Комментарий исходника

```
Gets the underlying native canvas widget if it has been constructed
```

<a id="sym-1588216"></a>

## UCanvasPanel::GetGeometryForSlot

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 39 · prototype

```
bool UCanvasPanel::GetGeometryForSlot(int32 SlotIndex,FGeometry & ArrangedGeometry) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584797)

Комментарий исходника

```
Computes the geometry for a particular slot based on the current geometry of the canvas.
```

<a id="sym-1588217"></a>

## UCanvasPanel::GetGeometryForSlot

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 42 · prototype

```
bool UCanvasPanel::GetGeometryForSlot(UCanvasPanelSlot * Slot,FGeometry & ArrangedGeometry) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584798)

Комментарий исходника

```
Computes the geometry for a particular slot based on the current geometry of the canvas.
```

<a id="sym-1588218"></a>

## UCanvasPanel::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 44 · prototype

```
void UCanvasPanel::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584790)

<a id="sym-1588219"></a>

## UCanvasPanel::GetPaletteCategory

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 48 · prototype

```
const FText UCanvasPanel::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584799)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588220"></a>

## UCanvasPanel::LockToPanelOnDrag

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 52 · function

```
bool UCanvasPanel::LockToPanelOnDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-1588221"></a>

## UCanvasPanel::GetSlotClass

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 62 · prototype

```
UClass * UCanvasPanel::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584791)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588222"></a>

## UCanvasPanel::OnSlotAdded

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 63 · prototype

```
void UCanvasPanel::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584792)

<a id="sym-1588223"></a>

## UCanvasPanel::OnSlotRemoved

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 64 · prototype

```
void UCanvasPanel::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584793)

<a id="sym-1588224"></a>

## UCanvasPanel::RebuildWidget

Source/Runtime/UMG/Public/Components/CanvasPanel.h, строка 73 · prototype

```
TSharedRef<SWidget> UCanvasPanel::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584794)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588225"></a>

## FAnchorData::operator ==

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 46 · function

```
bool FAnchorData::operator ==(const FAnchorData & Other) const
```

AST · строки 46–51

```
48 Возвращает Offsets == Other.Offsets && Anchors == Other.Anchors && Alignment == Other.Alignment
```

<a id="sym-1588226"></a>

## FAnchorData::operator !=

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 59 · function

```
bool FAnchorData::operator !=(const FAnchorData & Other) const
```

AST · строки 59–62

```
61 Возвращает !(*this == Other)
```

<a id="sym-1588227"></a>

## UCanvasPanelSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 89 · prototype

```
bool UCanvasPanelSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584803)

<a id="sym-1588228"></a>

## UCanvasPanelSlot::DragDropPreviewByDesigner

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 90 · prototype

```
bool UCanvasPanelSlot::DragDropPreviewByDesigner(const FVector2D & LocalCursorPosition,const TOptional<int32> & XGridSnapSize,const TOptional<int32> & YGridSnapSize)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584804)

<a id="sym-1588229"></a>

## UCanvasPanelSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 91 · prototype

```
void UCanvasPanelSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584805)

<a id="sym-1588230"></a>

## UCanvasPanelSlot::SetLayout

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 96 · prototype

```
void UCanvasPanelSlot::SetLayout(const FAnchorData & InLayoutData)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584806)

Комментарий исходника

```
Sets the layout data of the slot
```

<a id="sym-1588231"></a>

## UCanvasPanelSlot::GetLayout

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 100 · prototype

```
FAnchorData UCanvasPanelSlot::GetLayout() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584807)

Комментарий исходника

```
Gets the layout data of the slot
```

<a id="sym-1588232"></a>

## UCanvasPanelSlot::SetPosition

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 104 · prototype

```
void UCanvasPanelSlot::SetPosition(FVector2D InPosition)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584808)

Комментарий исходника

```
Sets the position of the slot
```

<a id="sym-1588233"></a>

## UCanvasPanelSlot::GetPosition

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 108 · prototype

```
FVector2D UCanvasPanelSlot::GetPosition() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584809)

Комментарий исходника

```
Gets the position of the slot
```

<a id="sym-1588234"></a>

## UCanvasPanelSlot::SetSize

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 112 · prototype

```
void UCanvasPanelSlot::SetSize(FVector2D InSize)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584810)

Комментарий исходника

```
Sets the size of the slot
```

<a id="sym-1588235"></a>

## UCanvasPanelSlot::GetSize

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 116 · prototype

```
FVector2D UCanvasPanelSlot::GetSize() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584811)

Комментарий исходника

```
Gets the size of the slot
```

<a id="sym-1588236"></a>

## UCanvasPanelSlot::SetOffsets

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 120 · prototype

```
void UCanvasPanelSlot::SetOffsets(FMargin InOffset)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584812)

Комментарий исходника

```
Sets the offset data of the slot, which could be position and size, or margins depending on the anchor points
```

<a id="sym-1588237"></a>

## UCanvasPanelSlot::GetOffsets

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 124 · prototype

```
FMargin UCanvasPanelSlot::GetOffsets() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584813)

Комментарий исходника

```
Gets the offset data of the slot, which could be position and size, or margins depending on the anchor points
```

<a id="sym-1588238"></a>

## UCanvasPanelSlot::SetAnchors

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 128 · prototype

```
void UCanvasPanelSlot::SetAnchors(FAnchors InAnchors)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584814)

Комментарий исходника

```
Sets the anchors on the slot
```

<a id="sym-1588239"></a>

## UCanvasPanelSlot::GetAnchors

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 132 · prototype

```
FAnchors UCanvasPanelSlot::GetAnchors() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584815)

Комментарий исходника

```
Gets the anchors on the slot
```

<a id="sym-1588240"></a>

## UCanvasPanelSlot::SetAlignment

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 136 · prototype

```
void UCanvasPanelSlot::SetAlignment(FVector2D InAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584816)

Комментарий исходника

```
Sets the alignment on the slot
```

<a id="sym-1588241"></a>

## UCanvasPanelSlot::GetAlignment

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 140 · prototype

```
FVector2D UCanvasPanelSlot::GetAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584817)

Комментарий исходника

```
Gets the alignment on the slot
```

<a id="sym-1588242"></a>

## UCanvasPanelSlot::SetAutoSize

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 144 · prototype

```
void UCanvasPanelSlot::SetAutoSize(bool InbAutoSize)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584818)

Комментарий исходника

```
Sets if the slot to be auto-sized
```

<a id="sym-1588243"></a>

## UCanvasPanelSlot::GetAutoSize

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 148 · prototype

```
bool UCanvasPanelSlot::GetAutoSize() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584819)

Комментарий исходника

```
Gets if the slot to be auto-sized
```

<a id="sym-1588244"></a>

## UCanvasPanelSlot::SetZOrder

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 152 · prototype

```
void UCanvasPanelSlot::SetZOrder(int32 InZOrder)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584820)

Комментарий исходника

```
Sets the z-order on the slot
```

<a id="sym-1588245"></a>

## UCanvasPanelSlot::GetZOrder

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 156 · prototype

```
int32 UCanvasPanelSlot::GetZOrder() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584821)

Комментарий исходника

```
Gets the z-order on the slot
```

<a id="sym-1588246"></a>

## UCanvasPanelSlot::SetMinimum

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 162 · prototype

```
void UCanvasPanelSlot::SetMinimum(FVector2D InMinimumAnchors)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584822)

Комментарий исходника

```
Sets the anchors on the slot
```

<a id="sym-1588247"></a>

## UCanvasPanelSlot::SetMaximum

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 166 · prototype

```
void UCanvasPanelSlot::SetMaximum(FVector2D InMaximumAnchors)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584823)

Комментарий исходника

```
Sets the anchors on the slot
```

<a id="sym-1588248"></a>

## UCanvasPanelSlot::BuildSlot

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 170 · prototype

```
void UCanvasPanelSlot::BuildSlot(TSharedRef<SConstraintCanvas> Canvas)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584802)

<a id="sym-1588249"></a>

## UCanvasPanelSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 173 · prototype

```
void UCanvasPanelSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584824)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1588250"></a>

## UCanvasPanelSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 176 · prototype

```
void UCanvasPanelSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584801)

<a id="sym-1588251"></a>

## UCanvasPanelSlot::PreEditChange

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 181 · prototype

```
void UCanvasPanelSlot::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584825)

<a id="sym-1588252"></a>

## UCanvasPanelSlot::PostEditChangeChainProperty

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 182 · prototype

```
void UCanvasPanelSlot::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584826)

<a id="sym-1588253"></a>

## UCanvasPanelSlot::SaveBaseLayout

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 186 · prototype

```
void UCanvasPanelSlot::SaveBaseLayout()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584827)

Комментарий исходника

```
Stores the current layout information about the slot and parent canvas.
```

<a id="sym-1588254"></a>

## UCanvasPanelSlot::SetDesiredPosition

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 188 · prototype

```
void UCanvasPanelSlot::SetDesiredPosition(FVector2D InPosition)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584828)

<a id="sym-1588255"></a>

## UCanvasPanelSlot::RebaseLayout

Source/Runtime/UMG/Public/Components/CanvasPanelSlot.h, строка 191 · prototype

```
void UCanvasPanelSlot::RebaseLayout(bool PreserveSize=true)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584829)

Комментарий исходника

```
Compares the saved base layout against the current state.  Updates the necessary properties to maintain a stable position.
```

<a id="sym-1588256"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnCheckBoxComponentStateChanged,bool,bIsChecked)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCheckBoxComponentStateChanged,bool,bIsChecked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588257"></a>

## UCheckBox::IsPressed

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 85 · prototype

```
bool UCheckBox::IsPressed() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584836)

Комментарий исходника

```
Returns true if this button is currently pressed
```

<a id="sym-1588258"></a>

## UCheckBox::IsChecked

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 89 · prototype

```
bool UCheckBox::IsChecked() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584843)

Комментарий исходника

```
Returns true if the checkbox is currently checked
```

<a id="sym-1588259"></a>

## UCheckBox::GetCheckedState

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 93 · prototype

```
ECheckBoxState UCheckBox::GetCheckedState() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584844)

Комментарий исходника

```
Returns the full current checked state.
```

<a id="sym-1588260"></a>

## UCheckBox::SetIsChecked

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 97 · prototype

```
void UCheckBox::SetIsChecked(bool InIsChecked)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584845)

Комментарий исходника

```
Sets the checked state.
```

<a id="sym-1588261"></a>

## UCheckBox::SetCheckedState

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 101 · prototype

```
void UCheckBox::SetCheckedState(ECheckBoxState InCheckedState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584846)

Комментарий исходника

```
Sets the checked state.
```

<a id="sym-1588262"></a>

## UCheckBox::GetWidgetStyle

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 104 · prototype

```
const FCheckBoxStyle & UCheckBox::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584847)

Комментарий исходника

```
Returns the local style.
```

<a id="sym-1588263"></a>

## UCheckBox::SetWidgetStyle

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 107 · prototype

```
void UCheckBox::SetWidgetStyle(const FCheckBoxStyle & InStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584848)

Комментарий исходника

```
Sets the style.
```

<a id="sym-1588264"></a>

## UCheckBox::GetClickMethod

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 110 · prototype

```
EButtonClickMethod::Type UCheckBox::GetClickMethod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584837)

Комментарий исходника

```
Returns the click method.
```

<a id="sym-1588265"></a>

## UCheckBox::SetClickMethod

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 114 · prototype

```
void UCheckBox::SetClickMethod(EButtonClickMethod::Type InClickMethod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584838)

Комментарий исходника

```
Sets the click method.
```

<a id="sym-1588266"></a>

## UCheckBox::GetTouchMethod

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 117 · prototype

```
EButtonTouchMethod::Type UCheckBox::GetTouchMethod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584839)

Комментарий исходника

```
Returns the touch method.
```

<a id="sym-1588267"></a>

## UCheckBox::SetTouchMethod

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 121 · prototype

```
void UCheckBox::SetTouchMethod(EButtonTouchMethod::Type InTouchMethod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584840)

Комментарий исходника

```
Sets the touch method.
```

<a id="sym-1588268"></a>

## UCheckBox::GetPressMethod

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 124 · prototype

```
EButtonPressMethod::Type UCheckBox::GetPressMethod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584842)

Комментарий исходника

```
Returns the press method.
```

<a id="sym-1588269"></a>

## UCheckBox::SetPressMethod

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 128 · prototype

```
void UCheckBox::SetPressMethod(EButtonPressMethod::Type InPressMethod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584841)

Комментарий исходника

```
Sets the press method.
```

<a id="sym-1588270"></a>

## UCheckBox::GetIsFocusable

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 131 · prototype

```
bool UCheckBox::GetIsFocusable() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584849)

Комментарий исходника

```
Is the checkbox focusable.
```

<a id="sym-1588271"></a>

## UCheckBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 136 · prototype

```
void UCheckBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584833)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588272"></a>

## UCheckBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 140 · prototype

```
void UCheckBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584831)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588273"></a>

## UCheckBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 144 · prototype

```
const FText UCheckBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584854)

<a id="sym-1588274"></a>

## UCheckBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 150 · prototype

```
void UCheckBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584834)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588275"></a>

## UCheckBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 151 · prototype

```
void UCheckBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584835)

<a id="sym-1588276"></a>

## UCheckBox::InitIsFocusable

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 155 · prototype

```
void UCheckBox::InitIsFocusable(bool InIsFocusable)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584850)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1588277"></a>

## UCheckBox::InitCheckedStateDelegate

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 157 · prototype

```
void UCheckBox::InitCheckedStateDelegate(FGetCheckBoxState InCheckedStateDelegate)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584851)

<a id="sym-1588278"></a>

## UCheckBox::RebuildWidget

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 160 · prototype

```
TSharedRef<SWidget> UCheckBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584832)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588279"></a>

## UCheckBox::RebuildDesignWidget

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 162 · function

```
TSharedRef<SWidget> UCheckBox::RebuildDesignWidget(TSharedRef<SWidget> Content)
```

AST · строки 162–165

```
164 Возвращает Content
```

<a id="sym-1588280"></a>

## UCheckBox::SlateOnCheckStateChangedCallback

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 169 · prototype

```
void UCheckBox::SlateOnCheckStateChangedCallback(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584852)

<a id="sym-1588281"></a>

## UCheckBox::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 172 · prototype

```
TSharedPtr<SWidget> UCheckBox::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584853)

<a id="sym-1588282"></a>

## UWidgetCheckedStateRegistration::GetStateName

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 198 · prototype

```
FName UWidgetCheckedStateRegistration::GetStateName() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584855)

Комментарий исходника

```
~ Begin UWidgetEnumStateRegistration Interface.
```

<a id="sym-1588283"></a>

## UWidgetCheckedStateRegistration::GetRegisteredWidgetState

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 199 · prototype

```
uint8 UWidgetCheckedStateRegistration::GetRegisteredWidgetState(const UWidget * InWidget) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584856)

<a id="sym-1588284"></a>

## UWidgetCheckedStateRegistration::GetBitfieldFromValue

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 203 · prototype

```
const FWidgetStateBitfield & UWidgetCheckedStateRegistration::GetBitfieldFromValue(uint8 InValue)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584857)

Комментарий исходника

```
Convenience method to get widget state bitfield from enum value
```

<a id="sym-1588285"></a>

## UWidgetCheckedStateRegistration::InitializeStaticBitfields

Source/Runtime/UMG/Public/Components/CheckBox.h, строка 209 · prototype

```
void UWidgetCheckedStateRegistration::InitializeStaticBitfields() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584858)

Комментарий исходника

```
~ Begin UWidgetEnumStateRegistration Interface.
```

<a id="sym-1588286"></a>

## UCircularThrobber::SetNumberOfPieces

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 52 · prototype

```
void UCircularThrobber::SetNumberOfPieces(int32 InNumberOfPieces)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584863)

Комментарий исходника

```
Sets how many pieces there are.
```

<a id="sym-1588287"></a>

## UCircularThrobber::GetNumberOfPieces

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 53 · prototype

```
int32 UCircularThrobber::GetNumberOfPieces() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584864)

<a id="sym-1588288"></a>

## UCircularThrobber::SetPeriod

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 57 · prototype

```
void UCircularThrobber::SetPeriod(float InPeriod)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584865)

Комментарий исходника

```
Sets the amount of time for a full circle (in seconds).
```

<a id="sym-1588289"></a>

## UCircularThrobber::GetPeriod

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 58 · prototype

```
float UCircularThrobber::GetPeriod() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584866)

<a id="sym-1588290"></a>

## UCircularThrobber::SetRadius

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 62 · prototype

```
void UCircularThrobber::SetRadius(float InRadius)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584867)

Комментарий исходника

```
Sets the radius of the circle.
```

<a id="sym-1588291"></a>

## UCircularThrobber::GetRadius

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 63 · prototype

```
float UCircularThrobber::GetRadius() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584868)

<a id="sym-1588292"></a>

## UCircularThrobber::SetImage

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 66 · prototype

```
void UCircularThrobber::SetImage(const FSlateBrush & InRadius)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584869)

Комментарий исходника

```
Sets the throbber image.
```

<a id="sym-1588293"></a>

## UCircularThrobber::GetImage

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 67 · prototype

```
const FSlateBrush & UCircularThrobber::GetImage() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584870)

<a id="sym-1588294"></a>

## UCircularThrobber::SynchronizeProperties

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 71 · prototype

```
void UCircularThrobber::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584862)

<a id="sym-1588295"></a>

## UCircularThrobber::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 72 · prototype

```
void UCircularThrobber::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584860)

<a id="sym-1588296"></a>

## UCircularThrobber::GetPaletteCategory

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 75 · prototype

```
const FText UCircularThrobber::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584871)

<a id="sym-1588297"></a>

## UCircularThrobber::RebuildWidget

Source/Runtime/UMG/Public/Components/CircularThrobber.h, строка 79 · prototype

```
TSharedRef<SWidget> UCircularThrobber::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584861)

<a id="sym-1588298"></a>

## UComboBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ComboBox.h, строка 33 · prototype

```
void UComboBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584873)

<a id="sym-1588299"></a>

## UComboBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ComboBox.h, строка 36 · prototype

```
const FText UComboBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584876)

<a id="sym-1588300"></a>

## UComboBox::HandleGenerateWidget

Source/Runtime/UMG/Public/Components/ComboBox.h, строка 43 · prototype

```
TSharedRef<SWidget> UComboBox::HandleGenerateWidget(UObject * Item) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584875)

<a id="sym-1588301"></a>

## UComboBox::RebuildWidget

Source/Runtime/UMG/Public/Components/ComboBox.h, строка 46 · prototype

```
TSharedRef<SWidget> UComboBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584874)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588302"></a>

## UComboBoxKey::UComboBoxKey

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 23 · prototype

```
UComboBoxKey::UComboBoxKey()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584877)

<a id="sym-1588303"></a>

## UComboBoxKey::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 25 · prototype

```
UComboBoxKey::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnSelectionChangedEvent,FName,SelectedItem,ESelectInfo::Type,SelectionType)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedEvent,FName,SelectedItem,ESelectInfo::Type,SelectionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588304"></a>

## UComboBoxKey::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 26 · prototype

```
UComboBoxKey::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnOpeningEvent)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpeningEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588305"></a>

## UComboBoxKey::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 27 · prototype

```
UComboBoxKey::DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(UWidget *,FGenerateWidgetEvent,FName,Item)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (UWidget *,FGenerateWidgetEvent,FName,Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1588306"></a>

## UComboBoxKey::AddOption

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 113 · prototype

```
void UComboBoxKey::AddOption(FName Option)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584880)

Комментарий исходника

```
Add an element to the option list.
```

<a id="sym-1588307"></a>

## UComboBoxKey::RemoveOption

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 117 · prototype

```
bool UComboBoxKey::RemoveOption(FName Option)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584881)

Комментарий исходника

```
Remove an element to the option list.
```

<a id="sym-1588308"></a>

## UComboBoxKey::ClearOptions

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 121 · prototype

```
void UComboBoxKey::ClearOptions()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584882)

Комментарий исходника

```
Remove all the elements of the option list.
```

<a id="sym-1588309"></a>

## UComboBoxKey::ClearSelection

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 125 · prototype

```
void UComboBoxKey::ClearSelection()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584883)

Комментарий исходника

```
Clear the current selection.
```

<a id="sym-1588310"></a>

## UComboBoxKey::SetSelectedOption

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 129 · prototype

```
void UComboBoxKey::SetSelectedOption(FName Option)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584884)

Комментарий исходника

```
Set the current selected option.
```

<a id="sym-1588311"></a>

## UComboBoxKey::GetSelectedOption

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 133 · prototype

```
FName UComboBoxKey::GetSelectedOption() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584885)

Комментарий исходника

```
Get the current selected option
```

<a id="sym-1588312"></a>

## UComboBoxKey::IsOpen

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 137 · prototype

```
bool UComboBoxKey::IsOpen() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584886)

Комментарий исходника

```
Is the combobox menu opened.
```

<a id="sym-1588313"></a>

## UComboBoxKey::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 140 · prototype

```
void UComboBoxKey::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584878)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588314"></a>

## UComboBoxKey::SetContentPadding

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 144 · prototype

```
void UComboBoxKey::SetContentPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584887)

Комментарий исходника

```
Set the padding for content.
```

<a id="sym-1588315"></a>

## UComboBoxKey::GetContentPadding

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 147 · prototype

```
FMargin UComboBoxKey::GetContentPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584888)

Комментарий исходника

```
Get the padding for content.
```

<a id="sym-1588316"></a>

## UComboBoxKey::IsEnableGamepadNavigationMode

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 150 · prototype

```
bool UComboBoxKey::IsEnableGamepadNavigationMode() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584890)

Комментарий исходника

```
Is the combobox navigated by gamepad.
```

<a id="sym-1588317"></a>

## UComboBoxKey::SetEnableGamepadNavigationMode

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 153 · prototype

```
void UComboBoxKey::SetEnableGamepadNavigationMode(bool InEnableGamepadNavigationMode)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584889)

Комментарий исходника

```
Set whether the combobox is navigated by gamepad.
```

<a id="sym-1588318"></a>

## UComboBoxKey::IsHasDownArrow

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 156 · prototype

```
bool UComboBoxKey::IsHasDownArrow() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584891)

Комментарий исходника

```
Is the combobox arrow showing.
```

<a id="sym-1588319"></a>

## UComboBoxKey::SetHasDownArrow

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 159 · prototype

```
void UComboBoxKey::SetHasDownArrow(bool InHasDownArrow)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584892)

Комментарий исходника

```
Set whether the combobox arrow is showing.
```

<a id="sym-1588320"></a>

## UComboBoxKey::GetMaxListHeight

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 162 · prototype

```
float UComboBoxKey::GetMaxListHeight() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584893)

Комментарий исходника

```
Get the maximum height of the combobox list.
```

<a id="sym-1588321"></a>

## UComboBoxKey::SetMaxListHeight

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 165 · prototype

```
void UComboBoxKey::SetMaxListHeight(float InMaxHeight)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584894)

Комментарий исходника

```
Set the maximum height of the combobox list.
```

<a id="sym-1588322"></a>

## UComboBoxKey::GetWidgetStyle

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 168 · prototype

```
const FComboBoxStyle & UComboBoxKey::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584895)

Комментарий исходника

```
Get the style of the combobox.
```

<a id="sym-1588323"></a>

## UComboBoxKey::SetWidgetStyle

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 171 · prototype

```
void UComboBoxKey::SetWidgetStyle(const FComboBoxStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584900)

Комментарий исходника

```
Set the style of the combobox.
```

<a id="sym-1588324"></a>

## UComboBoxKey::GetItemStyle

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 174 · prototype

```
const FTableRowStyle & UComboBoxKey::GetItemStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584896)

Комментарий исходника

```
Get the style of the items.
```

<a id="sym-1588325"></a>

## UComboBoxKey::SetItemStyle

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 177 · prototype

```
void UComboBoxKey::SetItemStyle(const FTableRowStyle & InItemStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584901)

Комментарий исходника

```
Set the style of the items.
```

<a id="sym-1588326"></a>

## UComboBoxKey::GetScrollBarStyle

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 180 · prototype

```
const FScrollBarStyle & UComboBoxKey::GetScrollBarStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584897)

Комментарий исходника

```
Get the style of the scrollbar.
```

<a id="sym-1588327"></a>

## UComboBoxKey::IsFocusable

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 183 · prototype

```
bool UComboBoxKey::IsFocusable() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584898)

Комментарий исходника

```
Is the combobox focusable.
```

<a id="sym-1588328"></a>

## UComboBoxKey::GetForegroundColor

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 186 · prototype

```
FSlateColor UComboBoxKey::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584899)

Комментарий исходника

```
Get the foreground color of the button.
```

<a id="sym-1588329"></a>

## UComboBoxKey::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 189 · prototype

```
const FText UComboBoxKey::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584909)

<a id="sym-1588330"></a>

## UComboBoxKey::InitScrollBarStyle

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 195 · prototype

```
void UComboBoxKey::InitScrollBarStyle(const FScrollBarStyle & InScrollBarStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584902)

Комментарий исходника

```
Initialize the scrollbar style in the constructor before the SWidget is constructed.
```

<a id="sym-1588331"></a>

## UComboBoxKey::InitIsFocusable

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 198 · prototype

```
void UComboBoxKey::InitIsFocusable(bool InIsFocusable)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584903)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1588332"></a>

## UComboBoxKey::InitForegroundColor

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 201 · prototype

```
void UComboBoxKey::InitForegroundColor(FSlateColor InForegroundColor)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584904)

Комментарий исходника

```
Initialize ForegroundColor in the constructor before the SWidget is constructed.
```

<a id="sym-1588333"></a>

## UComboBoxKey::GenerateContent

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 205 · prototype

```
void UComboBoxKey::GenerateContent()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584905)

Комментарий исходника

```
Called by slate when it needs to generate the widget in the content box
```

<a id="sym-1588334"></a>

## UComboBoxKey::HandleGenerateItemWidget

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 208 · prototype

```
TSharedRef<SWidget> UComboBoxKey::HandleGenerateItemWidget(FName Item)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584906)

Комментарий исходника

```
Called by slate when it needs to generate a new item for the combobox
```

<a id="sym-1588335"></a>

## UComboBoxKey::HandleSelectionChanged

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 211 · prototype

```
void UComboBoxKey::HandleSelectionChanged(FName Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584907)

Комментарий исходника

```
Called by slate when the underlying combobox selection changes
```

<a id="sym-1588336"></a>

## UComboBoxKey::HandleOpening

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 214 · prototype

```
void UComboBoxKey::HandleOpening()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584908)

Комментарий исходника

```
Called by slate when the underlying combobox is opening
```

<a id="sym-1588337"></a>

## UComboBoxKey::RebuildWidget

Source/Runtime/UMG/Public/Components/ComboBoxKey.h, строка 217 · prototype

```
TSharedRef<SWidget> UComboBoxKey::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584879)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588338"></a>

## UComboBoxString::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 25 · prototype

```
UComboBoxString::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnSelectionChangedEvent,FString,SelectedItem,ESelectInfo::Type,SelectionType)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedEvent,FString,SelectedItem,ESelectInfo::Type,SelectionType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588339"></a>

## UComboBoxString::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 26 · prototype

```
UComboBoxString::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnOpeningEvent)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpeningEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588340"></a>

## UComboBoxString::AddOption

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 114 · prototype

```
void UComboBoxString::AddOption(const FString & Option)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584916)

<a id="sym-1588341"></a>

## UComboBoxString::RemoveOption

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 117 · prototype

```
bool UComboBoxString::RemoveOption(const FString & Option)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584917)

<a id="sym-1588342"></a>

## UComboBoxString::FindOptionIndex

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 120 · prototype

```
int32 UComboBoxString::FindOptionIndex(const FString & Option) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584918)

<a id="sym-1588343"></a>

## UComboBoxString::GetOptionAtIndex

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 123 · prototype

```
FString UComboBoxString::GetOptionAtIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584919)

<a id="sym-1588344"></a>

## UComboBoxString::ClearOptions

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 126 · prototype

```
void UComboBoxString::ClearOptions()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584920)

<a id="sym-1588345"></a>

## UComboBoxString::ClearSelection

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 129 · prototype

```
void UComboBoxString::ClearSelection()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584921)

<a id="sym-1588346"></a>

## UComboBoxString::RefreshOptions

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 136 · prototype

```
void UComboBoxString::RefreshOptions()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584922)

Комментарий исходника

```
Refreshes the list of options.  If you added new ones, and want to update the list even if it's
currently being displayed use this.
```

<a id="sym-1588347"></a>

## UComboBoxString::SetSelectedOption

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 139 · prototype

```
void UComboBoxString::SetSelectedOption(FString Option)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584923)

<a id="sym-1588348"></a>

## UComboBoxString::SetSelectedIndex

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 142 · prototype

```
void UComboBoxString::SetSelectedIndex(const int32 Index)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584924)

<a id="sym-1588349"></a>

## UComboBoxString::GetSelectedOption

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 145 · prototype

```
FString UComboBoxString::GetSelectedOption() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584925)

<a id="sym-1588350"></a>

## UComboBoxString::GetSelectedIndex

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 148 · prototype

```
int32 UComboBoxString::GetSelectedIndex() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584926)

<a id="sym-1588351"></a>

## UComboBoxString::GetOptionCount

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 152 · prototype

```
int32 UComboBoxString::GetOptionCount() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584927)

Комментарий исходника

```
Returns the number of options
```

<a id="sym-1588352"></a>

## UComboBoxString::IsOpen

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 155 · prototype

```
bool UComboBoxString::IsOpen() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584928)

<a id="sym-1588353"></a>

## UComboBoxString::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 158 · prototype

```
void UComboBoxString::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584912)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588354"></a>

## UComboBoxString::SetContentPadding

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 162 · prototype

```
void UComboBoxString::SetContentPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584929)

Комментарий исходника

```
Set the padding for content.
```

<a id="sym-1588355"></a>

## UComboBoxString::GetContentPadding

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 165 · prototype

```
FMargin UComboBoxString::GetContentPadding() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584930)

Комментарий исходника

```
Get the padding for content.
```

<a id="sym-1588356"></a>

## UComboBoxString::IsEnableGamepadNavigationMode

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 168 · prototype

```
bool UComboBoxString::IsEnableGamepadNavigationMode() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584932)

Комментарий исходника

```
Is the combobox navigated by gamepad.
```

<a id="sym-1588357"></a>

## UComboBoxString::SetEnableGamepadNavigationMode

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 171 · prototype

```
void UComboBoxString::SetEnableGamepadNavigationMode(bool InEnableGamepadNavigationMode)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584931)

Комментарий исходника

```
Set whether the combobox is navigated by gamepad.
```

<a id="sym-1588358"></a>

## UComboBoxString::IsHasDownArrow

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 174 · prototype

```
bool UComboBoxString::IsHasDownArrow() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584933)

Комментарий исходника

```
Is the combobox arrow showing.
```

<a id="sym-1588359"></a>

## UComboBoxString::SetHasDownArrow

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 177 · prototype

```
void UComboBoxString::SetHasDownArrow(bool InHasDownArrow)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584934)

Комментарий исходника

```
Set whether the combobox arrow is showing.
```

<a id="sym-1588360"></a>

## UComboBoxString::GetMaxListHeight

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 180 · prototype

```
float UComboBoxString::GetMaxListHeight() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584935)

Комментарий исходника

```
Get the maximum height of the combobox list.
```

<a id="sym-1588361"></a>

## UComboBoxString::SetMaxListHeight

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 183 · prototype

```
void UComboBoxString::SetMaxListHeight(float InMaxHeight)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584936)

Комментарий исходника

```
Set the maximum height of the combobox list.
```

<a id="sym-1588362"></a>

## UComboBoxString::GetFont

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 186 · prototype

```
const FSlateFontInfo & UComboBoxString::GetFont() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584937)

Комментарий исходника

```
Get the default font for Combobox if no OnGenerateWidgetEvent is specified.
```

<a id="sym-1588363"></a>

## UComboBoxString::GetWidgetStyle

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 189 · prototype

```
const FComboBoxStyle & UComboBoxString::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584938)

Комментарий исходника

```
Get the style of the combobox.
```

<a id="sym-1588364"></a>

## UComboBoxString::SetWidgetStyle

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 192 · prototype

```
void UComboBoxString::SetWidgetStyle(const FComboBoxStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584943)

Комментарий исходника

```
Set the style of the combobox.
```

<a id="sym-1588365"></a>

## UComboBoxString::GetItemStyle

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 195 · prototype

```
const FTableRowStyle & UComboBoxString::GetItemStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584939)

Комментарий исходника

```
Get the style of the items.
```

<a id="sym-1588366"></a>

## UComboBoxString::SetItemStyle

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 198 · prototype

```
void UComboBoxString::SetItemStyle(const FTableRowStyle & InItemStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584944)

Комментарий исходника

```
Set the style of the items.
```

<a id="sym-1588367"></a>

## UComboBoxString::GetScrollBarStyle

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 201 · prototype

```
const FScrollBarStyle & UComboBoxString::GetScrollBarStyle() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584940)

Комментарий исходника

```
Get the style of the scrollbar.
```

<a id="sym-1588368"></a>

## UComboBoxString::IsFocusable

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 204 · prototype

```
bool UComboBoxString::IsFocusable() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584941)

Комментарий исходника

```
Is the combobox focusable.
```

<a id="sym-1588369"></a>

## UComboBoxString::GetForegroundColor

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 207 · prototype

```
FSlateColor UComboBoxString::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584942)

Комментарий исходника

```
Get the foreground color of the button.
```

<a id="sym-1588370"></a>

## UComboBoxString::PostInitProperties

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 210 · prototype

```
void UComboBoxString::PostInitProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584911)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1588371"></a>

## UComboBoxString::Serialize

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 211 · prototype

```
void UComboBoxString::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584913)

<a id="sym-1588372"></a>

## UComboBoxString::PostLoad

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 212 · prototype

```
void UComboBoxString::PostLoad()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584914)

<a id="sym-1588373"></a>

## UComboBoxString::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 216 · prototype

```
const FText UComboBoxString::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584953)

<a id="sym-1588374"></a>

## UComboBoxString::UpdateOrGenerateWidget

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 221 · prototype

```
void UComboBoxString::UpdateOrGenerateWidget(TSharedPtr<FString> Item)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584949)

Комментарий исходника

```
Refresh ComboBoxContent with the correct widget/data when the selected option changes
```

<a id="sym-1588375"></a>

## UComboBoxString::HandleGenerateWidget

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 224 · prototype

```
TSharedRef<SWidget> UComboBoxString::HandleGenerateWidget(TSharedPtr<FString> Item) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584950)

Комментарий исходника

```
Called by slate when it needs to generate a new item for the combobox
```

<a id="sym-1588376"></a>

## UComboBoxString::HandleSelectionChanged

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 227 · prototype

```
void UComboBoxString::HandleSelectionChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584951)

Комментарий исходника

```
Called by slate when the underlying combobox selection changes
```

<a id="sym-1588377"></a>

## UComboBoxString::HandleOpening

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 230 · prototype

```
void UComboBoxString::HandleOpening()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584952)

Комментарий исходника

```
Called by slate when the underlying combobox is opening
```

<a id="sym-1588378"></a>

## UComboBoxString::RebuildWidget

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 233 · prototype

```
TSharedRef<SWidget> UComboBoxString::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584915)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588379"></a>

## UComboBoxString::InitScrollBarStyle

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 237 · prototype

```
void UComboBoxString::InitScrollBarStyle(const FScrollBarStyle & InScrollBarStyle)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584945)

Комментарий исходника

```
Initialize the scrollbar style in the constructor before the SWidget is constructed.
```

<a id="sym-1588380"></a>

## UComboBoxString::InitFont

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 240 · prototype

```
void UComboBoxString::InitFont(FSlateFontInfo InFont)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584946)

Комментарий исходника

```
Initialize the default font in the constructor before the SWidget is constructed.
```

<a id="sym-1588381"></a>

## UComboBoxString::InitIsFocusable

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 243 · prototype

```
void UComboBoxString::InitIsFocusable(bool InIsFocusable)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584947)

Комментарий исходника

```
Initialize IsFocusable in the constructor before the SWidget is constructed.
```

<a id="sym-1588382"></a>

## UComboBoxString::InitForegroundColor

Source/Runtime/UMG/Public/Components/ComboBoxString.h, строка 246 · prototype

```
void UComboBoxString::InitForegroundColor(FSlateColor InForegroundColor)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584948)

Комментарий исходника

```
Initialize ForegroundColor in the constructor before the SWidget is constructed.
```

<a id="sym-1588383"></a>

## UContentWidget::GetContentSlot

Source/Runtime/UMG/Public/Components/ContentWidget.h, строка 19 · prototype

```
UPanelSlot * UContentWidget::GetContentSlot() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584955)

<a id="sym-1588384"></a>

## UContentWidget::SetContent

Source/Runtime/UMG/Public/Components/ContentWidget.h, строка 23 · prototype

```
UPanelSlot * UContentWidget::SetContent(UWidget * Content)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584957)

<a id="sym-1588385"></a>

## UContentWidget::GetContent

Source/Runtime/UMG/Public/Components/ContentWidget.h, строка 27 · prototype

```
UWidget * UContentWidget::GetContent() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584956)

<a id="sym-1588386"></a>

## UContentWidget::GetSlotClass

Source/Runtime/UMG/Public/Components/ContentWidget.h, строка 32 · prototype

```
UClass * UContentWidget::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584958)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588387"></a>

## UDynamicEntryBox::GetEntryWidgetClass

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 22 · function

```
TSubclassOf<UUserWidget> UDynamicEntryBox::GetEntryWidgetClass() const
```

AST · строки 22–22

```
22 Возвращает EntryWidgetClass
```

<a id="sym-1588388"></a>

## UDynamicEntryBox::CreateEntry

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 25 · function

```
WidgetT * UDynamicEntryBox::CreateEntry(const TSubclassOf<WidgetT> & ExplicitEntryClass={})
```

AST · строки 25–33

```
27 Объявляет — TSubclassOf<UUserWidget> EntryClass = ExplicitEntryClass ? ExplicitEntryClass : EntryWidgetClass;
28 Если (EntryClass && EntryClass->IsChildOf(WidgetT::StaticClass()) && IsEntryClassValid(EntryClass))
30   Возвращает Cast<WidgetT>(CreateEntryInternal(EntryClass))
32 Возвращает nullptr
```

<a id="sym-1588389"></a>

## UDynamicEntryBox::Reset

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 36 · function

```
void UDynamicEntryBox::Reset(TFunctionRef<void (WidgetT &)> ResetEntryFunc,bool bDeleteWidgets=false)
```

AST · строки 36–47

```
38 Перебор — for (UUserWidget* EntryWidget : GetAllEntries())
40   Если (WidgetT* TypedEntry = Cast<WidgetT>(EntryWidget))
42     Вызывает ResetEntryFunc(*TypedEntry)
46 Вызывает Reset(bDeleteWidgets)
```

<a id="sym-1588390"></a>

## UDynamicEntryBox::Reset

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 51 · prototype

```
void UDynamicEntryBox::Reset(bool bDeleteWidgets=false)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584959)

Комментарий исходника

```
Clear out the box entries, optionally deleting the underlying Slate widgets entirely as well.
```

<a id="sym-1588391"></a>

## UDynamicEntryBox::RemoveEntry

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 54 · prototype

```
void UDynamicEntryBox::RemoveEntry(UUserWidget * EntryWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584960)

<a id="sym-1588392"></a>

## UDynamicEntryBox::ValidateCompiledDefaults

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 58 · prototype

```
void UDynamicEntryBox::ValidateCompiledDefaults(class IWidgetCompilerLog & CompileLog) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584961)

<a id="sym-1588393"></a>

## UDynamicEntryBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 73 · prototype

```
void UDynamicEntryBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584962)

<a id="sym-1588394"></a>

## UDynamicEntryBox::BP_CreateEntry

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 78 · prototype

```
UUserWidget * UDynamicEntryBox::BP_CreateEntry()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584963)

Комментарий исходника

```
Creates and establishes a new dynamic entry in the box
```

<a id="sym-1588395"></a>

## UDynamicEntryBox::BP_CreateEntryOfClass

Source/Runtime/UMG/Public/Components/DynamicEntryBox.h, строка 82 · prototype

```
UUserWidget * UDynamicEntryBox::BP_CreateEntryOfClass(TSubclassOf<UUserWidget> EntryClass)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584964)

Комментарий исходника

```
Creates and establishes a new dynamic entry in the box using the specified class instead of the default.
```

<a id="sym-1588396"></a>

## UDynamicEntryBoxBase::UDynamicEntryBoxBase

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 83 · prototype

```
UDynamicEntryBoxBase::UDynamicEntryBoxBase(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584965)

<a id="sym-1588397"></a>

## UDynamicEntryBoxBase::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 84 · prototype

```
void UDynamicEntryBoxBase::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584966)

<a id="sym-1588398"></a>

## UDynamicEntryBoxBase::GetBoxType

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 86 · prototype

```
EDynamicBoxType UDynamicEntryBoxBase::GetBoxType() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584970)

<a id="sym-1588399"></a>

## UDynamicEntryBoxBase::GetEntrySpacing

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 87 · prototype

```
const FVector2D & UDynamicEntryBoxBase::GetEntrySpacing() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584971)

<a id="sym-1588400"></a>

## UDynamicEntryBoxBase::GetAllEntries

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 90 · prototype

```
const TArray<UUserWidget * > & UDynamicEntryBoxBase::GetAllEntries() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584968)

<a id="sym-1588401"></a>

## UDynamicEntryBoxBase::GetEntrySizeRule

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 92 · prototype

```
const FSlateChildSize & UDynamicEntryBoxBase::GetEntrySizeRule() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584972)

<a id="sym-1588402"></a>

## UDynamicEntryBoxBase::GetRadialBoxSettings

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 94 · prototype

```
const FRadialBoxSettings & UDynamicEntryBoxBase::GetRadialBoxSettings() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584973)

<a id="sym-1588403"></a>

## UDynamicEntryBoxBase::GetTypedEntries

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 97 · function

```
TArray<EntryWidgetT * > UDynamicEntryBoxBase::GetTypedEntries() const
```

AST · строки 97–108

```
99 Объявляет — TArray<EntryWidgetT*> TypedEntries;
100 Перебор — for (UUserWidget* Entry : GetAllEntries())
102   Если (EntryWidgetT* TypedEntry = Cast<EntryWidgetT>(Entry))
104     Вызывает TypedEntries.Add(TypedEntry)
107 Возвращает TypedEntries
```

<a id="sym-1588404"></a>

## UDynamicEntryBoxBase::GetNumEntries

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 111 · prototype

```
int32 UDynamicEntryBoxBase::GetNumEntries() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584969)

<a id="sym-1588405"></a>

## UDynamicEntryBoxBase::SetEntrySpacing

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 114 · prototype

```
void UDynamicEntryBoxBase::SetEntrySpacing(const FVector2D & InEntrySpacing)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584975)

<a id="sym-1588406"></a>

## UDynamicEntryBoxBase::SetRadialSettings

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 117 · prototype

```
void UDynamicEntryBoxBase::SetRadialSettings(const FRadialBoxSettings & InSettings)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584976)

<a id="sym-1588407"></a>

## UDynamicEntryBoxBase::GetEntryVerticalAlignment

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 119 · prototype

```
EVerticalAlignment UDynamicEntryBoxBase::GetEntryVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584977)

<a id="sym-1588408"></a>

## UDynamicEntryBoxBase::GetEntryHorizontalAlignment

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 121 · prototype

```
EHorizontalAlignment UDynamicEntryBoxBase::GetEntryHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584978)

<a id="sym-1588409"></a>

## UDynamicEntryBoxBase::GetMaxElementSize

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 123 · prototype

```
int32 UDynamicEntryBoxBase::GetMaxElementSize() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584979)

<a id="sym-1588410"></a>

## UDynamicEntryBoxBase::RebuildWidget

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 126 · prototype

```
TSharedRef<SWidget> UDynamicEntryBoxBase::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584981)

<a id="sym-1588411"></a>

## UDynamicEntryBoxBase::SynchronizeProperties

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 127 · prototype

```
void UDynamicEntryBoxBase::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584983)

<a id="sym-1588412"></a>

## UDynamicEntryBoxBase::AddEntryChild

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 128 · prototype

```
void UDynamicEntryBoxBase::AddEntryChild(UUserWidget & ChildWidget)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584988)

<a id="sym-1588413"></a>

## UDynamicEntryBoxBase::IsEntryClassValid

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 130 · prototype

```
bool UDynamicEntryBoxBase::IsEntryClassValid(TSubclassOf<UUserWidget> InEntryClass) const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584984)

<a id="sym-1588414"></a>

## UDynamicEntryBoxBase::CreateEntryInternal

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 131 · prototype

```
UUserWidget * UDynamicEntryBoxBase::CreateEntryInternal(TSubclassOf<UUserWidget> InEntryClass)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584985)

<a id="sym-1588415"></a>

## UDynamicEntryBoxBase::RemoveEntryInternal

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 132 · prototype

```
void UDynamicEntryBoxBase::RemoveEntryInternal(UUserWidget * EntryWidget,bool bReleaseSlate=false)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584974)

<a id="sym-1588416"></a>

## UDynamicEntryBoxBase::BuildEntryPadding

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 133 · prototype

```
FMargin UDynamicEntryBoxBase::BuildEntryPadding(const FVector2D & DesiredSpacing)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584987)

<a id="sym-1588417"></a>

## UDynamicEntryBoxBase::ResetInternal

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 136 · prototype

```
void UDynamicEntryBoxBase::ResetInternal(bool bDeleteWidgets=false)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584967)

Комментарий исходника

```
Clear out the box entries, optionally deleting the underlying Slate widgets entirely as well.
```

<a id="sym-1588418"></a>

## UDynamicEntryBoxBase::ResetInternal

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 140 · function

```
void UDynamicEntryBoxBase::ResetInternal(TFunctionRef<void (WidgetT &)> ResetEntryFunc,bool bDeleteWidgets=false)
```

AST · строки 140–151

```
142 Перебор — for (UUserWidget* EntryWidget : EntryWidgetPool.GetActiveWidgets())
144   Если (WidgetT* TypedEntry = Cast<WidgetT>(EntryWidget))
146     Вызывает ResetEntryFunc(*TypedEntry)
150 Вызывает ResetInternal(bDeleteWidgets)
```

<a id="sym-1588419"></a>

## UDynamicEntryBoxBase::GetPaletteCategory

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 154 · prototype

```
const FText UDynamicEntryBoxBase::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584980)

<a id="sym-1588420"></a>

## UDynamicEntryBoxBase::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 155 · prototype

```
void UDynamicEntryBoxBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584982)

<a id="sym-1588421"></a>

## UDynamicEntryBoxBase::InitEntryBoxType

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 159 · prototype

```
void UDynamicEntryBoxBase::InitEntryBoxType(EDynamicBoxType InEntryBoxType)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584989)

Комментарий исходника

```
Initialize EntryBoxType in the constructor before the SWidget is constructed.
```

<a id="sym-1588422"></a>

## UDynamicEntryBoxBase::InitEntrySizeRule

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 162 · prototype

```
void UDynamicEntryBoxBase::InitEntrySizeRule(FSlateChildSize InEntrySizeRule)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584990)

Комментарий исходника

```
Initialize EntrySizeRule in the constructor before the SWidget is constructed.
```

<a id="sym-1588423"></a>

## UDynamicEntryBoxBase::InitEntryHorizontalAlignment

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 165 · prototype

```
void UDynamicEntryBoxBase::InitEntryHorizontalAlignment(EHorizontalAlignment InEntryHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584991)

Комментарий исходника

```
Initialize EntryHorizontalAlignment in the constructor before the SWidget is constructed.
```

<a id="sym-1588424"></a>

## UDynamicEntryBoxBase::InitEntryVerticalAlignment

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 168 · prototype

```
void UDynamicEntryBoxBase::InitEntryVerticalAlignment(EVerticalAlignment InEntryVerticalAlignment)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584992)

Комментарий исходника

```
Initialize EntryVerticalAlignment in the constructor before the SWidget is constructed.
```

<a id="sym-1588425"></a>

## UDynamicEntryBoxBase::InitMaxElementSize

Source/Runtime/UMG/Public/Components/DynamicEntryBoxBase.h, строка 171 · prototype

```
void UDynamicEntryBoxBase::InitMaxElementSize(int32 InMaxElementSize)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584993)

Комментарий исходника

```
Initialize MaxElementSize in the constructor before the SWidget is constructed.
```

<a id="sym-1588426"></a>

## UEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/EditableText.h, строка 32 · prototype

```
UEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnEditableTextChangedEvent,const FText &,Text)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditableTextChangedEvent,const FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588427"></a>

## UEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/EditableText.h, строка 33 · prototype

```
UEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnEditableTextCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditableTextCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588428"></a>

## UEditableText::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE

Source/Runtime/UMG/Public/Components/EditableText.h, строка 34 · prototype

```
UEditableText::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE(FOnAllFontFacesFinishLoading_EditableText,UEditableText,OnAllFontFacesFinishLoading)
```

[Одноимённые определения макроса](macros.md#macro-292)

<a id="sym-1588429"></a>

## UEditableText::GetText

Source/Runtime/UMG/Public/Components/EditableText.h, строка 148 · prototype

```
FText UEditableText::GetText() const
```

[Разбор связанной реализации](symbols-1585.md#sym-1584998)

Комментарий исходника

```
Gets the widget text
@return The widget text
```

<a id="sym-1588430"></a>

## UEditableText::SetText

Source/Runtime/UMG/Public/Components/EditableText.h, строка 156 · prototype

```
void UEditableText::SetText(FText InText)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584999)

Комментарий исходника

```
Directly sets the widget text.
Warning: This will wipe any binding created for the Text property!
@param InText The text to assign to the widget
```

<a id="sym-1588431"></a>

## UEditableText::GetIsPassword

Source/Runtime/UMG/Public/Components/EditableText.h, строка 158 · prototype

```
bool UEditableText::GetIsPassword() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585018)

<a id="sym-1588432"></a>

## UEditableText::SetIsPassword

Source/Runtime/UMG/Public/Components/EditableText.h, строка 161 · prototype

```
void UEditableText::SetIsPassword(bool InbIsPassword)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585001)

<a id="sym-1588433"></a>

## UEditableText::GetHintText

Source/Runtime/UMG/Public/Components/EditableText.h, строка 165 · prototype

```
FText UEditableText::GetHintText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585002)

Комментарий исходника

```
Gets the Hint text that appears when there is no text in the text box
```

<a id="sym-1588434"></a>

## UEditableText::SetHintText

Source/Runtime/UMG/Public/Components/EditableText.h, строка 168 · prototype

```
void UEditableText::SetHintText(FText InHintText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585003)

<a id="sym-1588435"></a>

## UEditableText::GetMinimumDesiredWidth

Source/Runtime/UMG/Public/Components/EditableText.h, строка 171 · prototype

```
float UEditableText::GetMinimumDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585004)

Комментарий исходника

```
@return the minimum desired width for this text box
```

<a id="sym-1588436"></a>

## UEditableText::SetMinimumDesiredWidth

Source/Runtime/UMG/Public/Components/EditableText.h, строка 179 · prototype

```
void UEditableText::SetMinimumDesiredWidth(float InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585005)

Комментарий исходника

```
Set the minimum desired width for this text box

 @param InMinDesiredWidth new minimum desired width
```

<a id="sym-1588437"></a>

## UEditableText::SetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Public/Components/EditableText.h, строка 182 · prototype

```
void UEditableText::SetIsCaretMovedWhenGainFocus(bool bIsCaretMovedWhenGainFocus)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585006)

Комментарий исходника

```
When set to true the caret is moved when gaining focus
```

<a id="sym-1588438"></a>

## UEditableText::GetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Public/Components/EditableText.h, строка 185 · prototype

```
bool UEditableText::GetIsCaretMovedWhenGainFocus() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585007)

Комментарий исходника

```
Return true when the caret is moved when gaining focus
```

<a id="sym-1588439"></a>

## UEditableText::SetSelectAllTextWhenFocused

Source/Runtime/UMG/Public/Components/EditableText.h, строка 188 · prototype

```
void UEditableText::SetSelectAllTextWhenFocused(bool bSelectAllTextWhenFocused)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585008)

Комментарий исходника

```
Set to true to select all text when the user clicks to give focus on the widget
```

<a id="sym-1588440"></a>

## UEditableText::GetSelectAllTextWhenFocused

Source/Runtime/UMG/Public/Components/EditableText.h, строка 191 · prototype

```
bool UEditableText::GetSelectAllTextWhenFocused() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585009)

Комментарий исходника

```
Whether to select all text when the user clicks to give focus on the widget
```

<a id="sym-1588441"></a>

## UEditableText::SetRevertTextOnEscape

Source/Runtime/UMG/Public/Components/EditableText.h, строка 194 · prototype

```
void UEditableText::SetRevertTextOnEscape(bool bRevertTextOnEscape)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585010)

Комментарий исходника

```
Set to true to allow the user to back out of changes when they press the escape key
```

<a id="sym-1588442"></a>

## UEditableText::GetRevertTextOnEscape

Source/Runtime/UMG/Public/Components/EditableText.h, строка 197 · prototype

```
bool UEditableText::GetRevertTextOnEscape() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585011)

Комментарий исходника

```
Whether to allow the user to back out of changes when they press the escape key
```

<a id="sym-1588443"></a>

## UEditableText::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/EditableText.h, строка 200 · prototype

```
bool UEditableText::GetClearKeyboardFocusOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585012)

Комментарий исходника

```
Whether to clear keyboard focus when pressing enter to commit changes
```

<a id="sym-1588444"></a>

## UEditableText::SetSelectAllTextOnCommit

Source/Runtime/UMG/Public/Components/EditableText.h, строка 203 · prototype

```
void UEditableText::SetSelectAllTextOnCommit(bool bSelectAllTextOnCommit)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585013)

Комментарий исходника

```
Set to true to select all text when pressing enter to commit changes
```

<a id="sym-1588445"></a>

## UEditableText::GetSelectAllTextOnCommit

Source/Runtime/UMG/Public/Components/EditableText.h, строка 206 · prototype

```
bool UEditableText::GetSelectAllTextOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585014)

Комментарий исходника

```
Whether to select all text when pressing enter to commit changes
```

<a id="sym-1588446"></a>

## UEditableText::SetWidgetStyle

Source/Runtime/UMG/Public/Components/EditableText.h, строка 209 · prototype

```
void UEditableText::SetWidgetStyle(const FEditableTextStyle & InEditableTextStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585015)

Комментарий исходника

```
Set the style and ensure the visual will be updated accordingly
```

<a id="sym-1588447"></a>

## UEditableText::GetIsReadOnly

Source/Runtime/UMG/Public/Components/EditableText.h, строка 211 · prototype

```
bool UEditableText::GetIsReadOnly() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585016)

<a id="sym-1588448"></a>

## UEditableText::SetIsReadOnly

Source/Runtime/UMG/Public/Components/EditableText.h, строка 214 · prototype

```
void UEditableText::SetIsReadOnly(bool InbIsReadyOnly)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585017)

<a id="sym-1588449"></a>

## UEditableText::GetJustification

Source/Runtime/UMG/Public/Components/EditableText.h, строка 217 · prototype

```
ETextJustify::Type UEditableText::GetJustification() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585019)

<a id="sym-1588450"></a>

## UEditableText::SetJustification

Source/Runtime/UMG/Public/Components/EditableText.h, строка 220 · prototype

```
void UEditableText::SetJustification(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585020)

<a id="sym-1588451"></a>

## UEditableText::GetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/EditableText.h, строка 223 · prototype

```
ETextOverflowPolicy UEditableText::GetTextOverflowPolicy() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585021)

Комментарий исходника

```
@return the text overflow policy for this text block.
```

<a id="sym-1588452"></a>

## UEditableText::SetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/EditableText.h, строка 226 · prototype

```
void UEditableText::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585022)

<a id="sym-1588453"></a>

## UEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/EditableText.h, строка 229 · prototype

```
void UEditableText::SetClearKeyboardFocusOnCommit(bool bInClearKeyboardFocusOnCommit)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585023)

Комментарий исходника

```
Set to true to clear keyboard focus when pressing enter to commit changes
```

<a id="sym-1588454"></a>

## UEditableText::SetKeyboardType

Source/Runtime/UMG/Public/Components/EditableText.h, строка 231 · prototype

```
void UEditableText::SetKeyboardType(EVirtualKeyboardType::Type Type)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585024)

<a id="sym-1588455"></a>

## UEditableText::GetFont

Source/Runtime/UMG/Public/Components/EditableText.h, строка 234 · prototype

```
const FSlateFontInfo & UEditableText::GetFont() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585025)

<a id="sym-1588456"></a>

## UEditableText::SetFont

Source/Runtime/UMG/Public/Components/EditableText.h, строка 237 · prototype

```
void UEditableText::SetFont(FSlateFontInfo InFontInfo)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585026)

<a id="sym-1588457"></a>

## UEditableText::SetFontMaterial

Source/Runtime/UMG/Public/Components/EditableText.h, строка 240 · prototype

```
void UEditableText::SetFontMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585027)

<a id="sym-1588458"></a>

## UEditableText::SetFontOutlineMaterial

Source/Runtime/UMG/Public/Components/EditableText.h, строка 243 · prototype

```
void UEditableText::SetFontOutlineMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585028)

<a id="sym-1588459"></a>

## UEditableText::GetEnableIntegratedKeyboard

Source/Runtime/UMG/Public/Components/EditableText.h, строка 245 · prototype

```
bool UEditableText::GetEnableIntegratedKeyboard() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585029)

<a id="sym-1588460"></a>

## UEditableText::SetEnableIntegratedKeyboard

Source/Runtime/UMG/Public/Components/EditableText.h, строка 246 · prototype

```
void UEditableText::SetEnableIntegratedKeyboard(bool InEnableIntegratedKeyboard)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585030)

<a id="sym-1588461"></a>

## UEditableText::ToggleVirtualKeyboard

Source/Runtime/UMG/Public/Components/EditableText.h, строка 250 · prototype

```
void UEditableText::ToggleVirtualKeyboard(bool bShow)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585035)

Комментарий исходника

```
Function to spawn virtual keyboard on demand
```

<a id="sym-1588462"></a>

## UEditableText::SetFontFacesLoadingPaintPolicy

Source/Runtime/UMG/Public/Components/EditableText.h, строка 252 · prototype

```
void UEditableText::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585036)

<a id="sym-1588463"></a>

## UEditableText::SynchronizeProperties

Source/Runtime/UMG/Public/Components/EditableText.h, строка 256 · prototype

```
void UEditableText::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584997)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588464"></a>

## UEditableText::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/EditableText.h, строка 260 · prototype

```
void UEditableText::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1585.md#sym-1584995)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588465"></a>

## UEditableText::GetPaletteCategory

Source/Runtime/UMG/Public/Components/EditableText.h, строка 264 · prototype

```
const FText UEditableText::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585034)

<a id="sym-1588466"></a>

## UEditableText::RebuildWidget

Source/Runtime/UMG/Public/Components/EditableText.h, строка 270 · prototype

```
TSharedRef<SWidget> UEditableText::RebuildWidget()
```

[Разбор связанной реализации](symbols-1585.md#sym-1584996)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588467"></a>

## UEditableText::HandleOnTextChanged

Source/Runtime/UMG/Public/Components/EditableText.h, строка 273 · prototype

```
void UEditableText::HandleOnTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585031)

<a id="sym-1588468"></a>

## UEditableText::HandleOnTextCommitted

Source/Runtime/UMG/Public/Components/EditableText.h, строка 274 · prototype

```
void UEditableText::HandleOnTextCommitted(const FText & Text,ETextCommit::Type CommitMethod)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585032)

<a id="sym-1588469"></a>

## UEditableText::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/EditableText.h, строка 277 · prototype

```
TSharedPtr<SWidget> UEditableText::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585033)

<a id="sym-1588470"></a>

## UEditableText::SlateHandleAllFontFacesFinishLoading

Source/Runtime/UMG/Public/Components/EditableText.h, строка 280 · function

```
void UEditableText::SlateHandleAllFontFacesFinishLoading()
```

Передаёт управление OnAllFontFacesFinishLoading.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает OnAllFontFacesFinishLoading.Broadcast()
```

<a id="sym-1588471"></a>

## UEditableText::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/EditableText.h, строка 287 · prototype

```
UEditableText::PROPERTY_BINDING_IMPLEMENTATION(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588472"></a>

## UEditableText::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/EditableText.h, строка 288 · prototype

```
UEditableText::PROPERTY_BINDING_IMPLEMENTATION(FText,HintText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588473"></a>

## UEditableText::SetTextInternal

Source/Runtime/UMG/Public/Components/EditableText.h, строка 292 · prototype

```
bool UEditableText::SetTextInternal(const FText & InText)
```

[Разбор связанной реализации](symbols-1585.md#sym-1585000)

Комментарий исходника

```
@return true if the text was changed, or false if identical.
```

<a id="sym-1588474"></a>

## UEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 33 · prototype

```
UEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnEditableTextBoxChangedEvent,const FText &,Text)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditableTextBoxChangedEvent,const FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588475"></a>

## UEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 34 · prototype

```
UEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnEditableTextBoxCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditableTextBoxCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588476"></a>

## UEditableTextBox::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 36 · prototype

```
UEditableTextBox::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEditableTextBoxCursorMovedWithSelectionEvent,const FTextLocation &,const FTextSelection &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditableTextBoxCursorMovedWithSelectionEvent,const FTextLocation &,const FTextSelection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1588477"></a>

## UEditableTextBox::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 37 · prototype

```
UEditableTextBox::DECLARE_DYNAMIC_MULTICAST_SPARSE_DELEGATE(FOnAllFontFacesFinishLoading_EditableTextBox,UEditableTextBox,OnAllFontFacesFinishLoading)
```

[Одноимённые определения макроса](macros.md#macro-292)

<a id="sym-1588478"></a>

## UEditableTextBox::GetText

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 161 · prototype

```
FText UEditableTextBox::GetText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585042)

Комментарий исходника

```
Gets the widget text
@return The widget text
```

<a id="sym-1588479"></a>

## UEditableTextBox::SetText

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 169 · prototype

```
void UEditableTextBox::SetText(FText InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585043)

Комментарий исходника

```
Directly sets the widget text.
Warning: This will wipe any binding created for the Text property!
@param InText The text to assign to the widget
```

<a id="sym-1588480"></a>

## UEditableTextBox::GetHintText

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 172 · prototype

```
FText UEditableTextBox::GetHintText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585045)

Комментарий исходника

```
Gets the Hint text that appears when there is no text in the text box
```

<a id="sym-1588481"></a>

## UEditableTextBox::SetHintText

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 179 · prototype

```
void UEditableTextBox::SetHintText(FText InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585046)

Комментарий исходника

```
Sets the Hint text that appears when there is no text in the text box
@param InHintText The text that appears when there is no text in the text box
```

<a id="sym-1588482"></a>

## UEditableTextBox::GetMinimumDesiredWidth

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 182 · prototype

```
float UEditableTextBox::GetMinimumDesiredWidth() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585047)

Комментарий исходника

```
@return the minimum desired width for this text box
```

<a id="sym-1588483"></a>

## UEditableTextBox::SetMinDesiredWidth

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 189 · prototype

```
void UEditableTextBox::SetMinDesiredWidth(float InMinDesiredWidth)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585048)

Комментарий исходника

```
Set the minimum desired width for this text box

 @param InMinDesiredWidth new minimum desired width
```

<a id="sym-1588484"></a>

## UEditableTextBox::SetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 192 · prototype

```
void UEditableTextBox::SetIsCaretMovedWhenGainFocus(bool bIsCaretMovedWhenGainFocus)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585049)

Комментарий исходника

```
When set to true the caret is moved when gaining focus
```

<a id="sym-1588485"></a>

## UEditableTextBox::GetIsCaretMovedWhenGainFocus

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 195 · prototype

```
bool UEditableTextBox::GetIsCaretMovedWhenGainFocus() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585050)

Комментарий исходника

```
Return true when the caret is moved when gaining focus
```

<a id="sym-1588486"></a>

## UEditableTextBox::SetSelectAllTextWhenFocused

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 198 · prototype

```
void UEditableTextBox::SetSelectAllTextWhenFocused(bool bSelectAllTextWhenFocused)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585051)

Комментарий исходника

```
Set to true to select all text when the user clicks to give focus on the widget
```

<a id="sym-1588487"></a>

## UEditableTextBox::GetSelectAllTextWhenFocused

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 201 · prototype

```
bool UEditableTextBox::GetSelectAllTextWhenFocused() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585052)

Комментарий исходника

```
Whether to select all text when the user clicks to give focus on the widget
```

<a id="sym-1588488"></a>

## UEditableTextBox::SetRevertTextOnEscape

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 204 · prototype

```
void UEditableTextBox::SetRevertTextOnEscape(bool bRevertTextOnEscape)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585053)

Комментарий исходника

```
Set to true to allow the user to back out of changes when they press the escape key
```

<a id="sym-1588489"></a>

## UEditableTextBox::GetRevertTextOnEscape

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 207 · prototype

```
bool UEditableTextBox::GetRevertTextOnEscape() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585054)

Комментарий исходника

```
Whether to allow the user to back out of changes when they press the escape key
```

<a id="sym-1588490"></a>

## UEditableTextBox::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 210 · prototype

```
void UEditableTextBox::SetClearKeyboardFocusOnCommit(bool bClearKeyboardFocusOnCommit)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585055)

Комментарий исходника

```
Set to true to clear keyboard focus when pressing enter to commit changes
```

<a id="sym-1588491"></a>

## UEditableTextBox::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 213 · prototype

```
bool UEditableTextBox::GetClearKeyboardFocusOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585056)

Комментарий исходника

```
Whether to clear keyboard focus when pressing enter to commit changes
```

<a id="sym-1588492"></a>

## UEditableTextBox::SetSelectAllTextOnCommit

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 216 · prototype

```
void UEditableTextBox::SetSelectAllTextOnCommit(bool bSelectAllTextOnCommit)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585057)

Комментарий исходника

```
Set to true to select all text when pressing enter to commit changes
```

<a id="sym-1588493"></a>

## UEditableTextBox::GetSelectAllTextOnCommit

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 219 · prototype

```
bool UEditableTextBox::GetSelectAllTextOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585058)

Комментарий исходника

```
Whether to select all text when pressing enter to commit changes
```

<a id="sym-1588494"></a>

## UEditableTextBox::IsAnyTextSelected

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 222 · prototype

```
bool UEditableTextBox::IsAnyTextSelected() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585059)

Комментарий исходника

```
Whether any text is selected in the text block
```

<a id="sym-1588495"></a>

## UEditableTextBox::SetError

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 225 · prototype

```
void UEditableTextBox::SetError(FText InError)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585061)

<a id="sym-1588496"></a>

## UEditableTextBox::GetIsReadOnly

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 228 · prototype

```
bool UEditableTextBox::GetIsReadOnly() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585062)

Комментарий исходника

```
Return true when this text cannot be modified interactively by the user
```

<a id="sym-1588497"></a>

## UEditableTextBox::SetIsReadOnly

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 232 · prototype

```
void UEditableTextBox::SetIsReadOnly(bool bReadOnly)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585063)

Комментарий исходника

```
Sets the Text as Readonly to prevent it from being modified interactively by the user
```

<a id="sym-1588498"></a>

## UEditableTextBox::GetIsPassword

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 234 · prototype

```
bool UEditableTextBox::GetIsPassword() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585064)

<a id="sym-1588499"></a>

## UEditableTextBox::SetIsPassword

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 237 · prototype

```
void UEditableTextBox::SetIsPassword(bool bIsPassword)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585065)

<a id="sym-1588500"></a>

## UEditableTextBox::ClearError

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 240 · prototype

```
void UEditableTextBox::ClearError()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585066)

<a id="sym-1588501"></a>

## UEditableTextBox::HasError

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 243 · prototype

```
bool UEditableTextBox::HasError() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585067)

<a id="sym-1588502"></a>

## UEditableTextBox::GetJustification

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 245 · prototype

```
ETextJustify::Type UEditableTextBox::GetJustification() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585068)

<a id="sym-1588503"></a>

## UEditableTextBox::SetJustification

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 248 · prototype

```
void UEditableTextBox::SetJustification(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585069)

<a id="sym-1588504"></a>

## UEditableTextBox::GetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 251 · prototype

```
ETextOverflowPolicy UEditableTextBox::GetTextOverflowPolicy() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585070)

Комментарий исходника

```
@return the text overflow policy for this text block.
```

<a id="sym-1588505"></a>

## UEditableTextBox::SetTextOverflowPolicy

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 259 · prototype

```
void UEditableTextBox::SetTextOverflowPolicy(ETextOverflowPolicy InOverflowPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585071)

Комментарий исходника

```
Set the text overflow policy for this text box.

@param InOverflowPolicy the new text overflow policy.
```

<a id="sym-1588506"></a>

## UEditableTextBox::SetWidgetStyle

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 261 · prototype

```
void UEditableTextBox::SetWidgetStyle(const FEditableTextBoxStyle & InStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585072)

<a id="sym-1588507"></a>

## UEditableTextBox::GetWidgetStyle

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 263 · prototype

```
const FEditableTextBoxStyle & UEditableTextBox::GetWidgetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585073)

<a id="sym-1588508"></a>

## UEditableTextBox::SetForegroundColor

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 266 · prototype

```
void UEditableTextBox::SetForegroundColor(FLinearColor color)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585060)

<a id="sym-1588509"></a>

## UEditableTextBox::SetFontFacesLoadingPaintPolicy

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 268 · prototype

```
void UEditableTextBox::SetFontFacesLoadingPaintPolicy(EFontFacesLoadingPaintPolicy InFontFacesLoadingPaintPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585079)

<a id="sym-1588510"></a>

## UEditableTextBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 270 · prototype

```
void UEditableTextBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585041)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588511"></a>

## UEditableTextBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 274 · prototype

```
void UEditableTextBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585039)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588512"></a>

## UEditableTextBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 278 · prototype

```
const FText UEditableTextBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585078)

<a id="sym-1588513"></a>

## UEditableTextBox::Serialize

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 280 · prototype

```
void UEditableTextBox::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585038)

<a id="sym-1588514"></a>

## UEditableTextBox::RebuildWidget

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 284 · prototype

```
TSharedRef<SWidget> UEditableTextBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585040)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588515"></a>

## UEditableTextBox::HandleOnTextChanged

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 287 · prototype

```
void UEditableTextBox::HandleOnTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585074)

<a id="sym-1588516"></a>

## UEditableTextBox::HandleOnTextCommitted

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 288 · prototype

```
void UEditableTextBox::HandleOnTextCommitted(const FText & Text,ETextCommit::Type CommitMethod)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585076)

<a id="sym-1588517"></a>

## UEditableTextBox::HandleOnCursorMovedWithSelection

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 289 · prototype

```
void UEditableTextBox::HandleOnCursorMovedWithSelection(const FTextLocation & InLocation,const FTextSelection & Selection)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585075)

<a id="sym-1588518"></a>

## UEditableTextBox::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 292 · prototype

```
TSharedPtr<SWidget> UEditableTextBox::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585077)

<a id="sym-1588519"></a>

## UEditableTextBox::SlateHandleAllFontFacesFinishLoading

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 295 · function

```
void UEditableTextBox::SlateHandleAllFontFacesFinishLoading()
```

Передаёт управление OnAllFontFacesFinishLoading.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает OnAllFontFacesFinishLoading.Broadcast()
```

<a id="sym-1588520"></a>

## UEditableTextBox::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 302 · prototype

```
UEditableTextBox::PROPERTY_BINDING_IMPLEMENTATION(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588521"></a>

## UEditableTextBox::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 303 · prototype

```
UEditableTextBox::PROPERTY_BINDING_IMPLEMENTATION(FText,HintText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588522"></a>

## UEditableTextBox::SetTextInternal

Source/Runtime/UMG/Public/Components/EditableTextBox.h, строка 307 · prototype

```
bool UEditableTextBox::SetTextInternal(const FText & InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585044)

Комментарий исходника

```
@return true if the text was changed, or false if identical.
```

<a id="sym-1588523"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnExpandableAreaExpansionChanged,UExpandableArea *,Area,bool,bIsExpanded)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExpandableAreaExpansionChanged,UExpandableArea *,Area,bool,bIsExpanded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588524"></a>

## UExpandableArea::GetIsExpanded

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 69 · prototype

```
bool UExpandableArea::GetIsExpanded() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585081)

<a id="sym-1588525"></a>

## UExpandableArea::SetIsExpanded

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 72 · prototype

```
void UExpandableArea::SetIsExpanded(bool IsExpanded)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585082)

<a id="sym-1588526"></a>

## UExpandableArea::SetIsExpanded_Animated

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 75 · prototype

```
void UExpandableArea::SetIsExpanded_Animated(bool IsExpanded)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585083)

<a id="sym-1588527"></a>

## UExpandableArea::GetStyle

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 77 · prototype

```
const FExpandableAreaStyle & UExpandableArea::GetStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585088)

<a id="sym-1588528"></a>

## UExpandableArea::SetStyle

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 79 · prototype

```
void UExpandableArea::SetStyle(const FExpandableAreaStyle & InStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585089)

<a id="sym-1588529"></a>

## UExpandableArea::GetBorderBrush

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 81 · prototype

```
const FSlateBrush & UExpandableArea::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585090)

<a id="sym-1588530"></a>

## UExpandableArea::SetBorderBrush

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 83 · prototype

```
void UExpandableArea::SetBorderBrush(const FSlateBrush & InBorderBrush)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585091)

<a id="sym-1588531"></a>

## UExpandableArea::GetBorderColor

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 85 · prototype

```
const FSlateColor & UExpandableArea::GetBorderColor() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585092)

<a id="sym-1588532"></a>

## UExpandableArea::SetBorderColor

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 87 · prototype

```
void UExpandableArea::SetBorderColor(const FSlateColor & InBorderColor)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585093)

<a id="sym-1588533"></a>

## UExpandableArea::GetMaxHeight

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 89 · prototype

```
float UExpandableArea::GetMaxHeight() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585094)

<a id="sym-1588534"></a>

## UExpandableArea::SetMaxHeight

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 91 · prototype

```
void UExpandableArea::SetMaxHeight(float InMaxHeight)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585095)

<a id="sym-1588535"></a>

## UExpandableArea::GetHeaderPadding

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 93 · prototype

```
FMargin UExpandableArea::GetHeaderPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585096)

<a id="sym-1588536"></a>

## UExpandableArea::SetHeaderPadding

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 95 · prototype

```
void UExpandableArea::SetHeaderPadding(FMargin InHeaderPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585097)

<a id="sym-1588537"></a>

## UExpandableArea::GetAreaPadding

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 97 · prototype

```
FMargin UExpandableArea::GetAreaPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585098)

<a id="sym-1588538"></a>

## UExpandableArea::SetAreaPadding

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 98 · prototype

```
void UExpandableArea::SetAreaPadding(FMargin InAreaPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585099)

<a id="sym-1588539"></a>

## UExpandableArea::GetSlotNames

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 101 · prototype

```
void UExpandableArea::GetSlotNames(TArray<FName> & SlotNames) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585085)

Комментарий исходника

```
Begin INamedSlotInterface
```

<a id="sym-1588540"></a>

## UExpandableArea::GetContentForSlot

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 102 · prototype

```
UWidget * UExpandableArea::GetContentForSlot(FName SlotName) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585086)

<a id="sym-1588541"></a>

## UExpandableArea::SetContentForSlot

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 103 · prototype

```
void UExpandableArea::SetContentForSlot(FName SlotName,UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585087)

<a id="sym-1588542"></a>

## UExpandableArea::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 109 · prototype

```
void UExpandableArea::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585101)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588543"></a>

## UExpandableArea::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 113 · prototype

```
void UExpandableArea::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585084)

Комментарий исходника

```
UVisual interface
```

<a id="sym-1588544"></a>

## UExpandableArea::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 117 · prototype

```
const FText UExpandableArea::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585103)

<a id="sym-1588545"></a>

## UExpandableArea::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 118 · prototype

```
void UExpandableArea::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585104)

<a id="sym-1588546"></a>

## UExpandableArea::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 119 · prototype

```
void UExpandableArea::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585105)

<a id="sym-1588547"></a>

## UExpandableArea::RebuildWidget

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 124 · prototype

```
TSharedRef<SWidget> UExpandableArea::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585100)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588548"></a>

## UExpandableArea::SlateExpansionChanged

Source/Runtime/UMG/Public/Components/ExpandableArea.h, строка 127 · prototype

```
void UExpandableArea::SlateExpansionChanged(bool NewState)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585102)

<a id="sym-1588549"></a>

## UGridPanel::AddChildToGrid

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 36 · prototype

```
UGridSlot * UGridPanel::AddChildToGrid(UWidget * Content,int32 InRow=0,int32 InColumn=0)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585112)

<a id="sym-1588550"></a>

## UGridPanel::SetColumnFill

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 39 · prototype

```
void UGridPanel::SetColumnFill(int32 ColumnIndex,float Coefficient)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585114)

<a id="sym-1588551"></a>

## UGridPanel::SetRowFill

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 42 · prototype

```
void UGridPanel::SetRowFill(int32 RowIndex,float Coefficient)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585115)

<a id="sym-1588552"></a>

## UGridPanel::ClearFill

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 45 · prototype

```
void UGridPanel::ClearFill()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585116)

<a id="sym-1588553"></a>

## UGridPanel::SynchronizeProperties

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 50 · prototype

```
void UGridPanel::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585113)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588554"></a>

## UGridPanel::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 53 · prototype

```
void UGridPanel::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585107)

<a id="sym-1588555"></a>

## UGridPanel::GetPaletteCategory

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 56 · prototype

```
const FText UGridPanel::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585117)

<a id="sym-1588556"></a>

## UGridPanel::GetSlotClass

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 62 · prototype

```
UClass * UGridPanel::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585108)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588557"></a>

## UGridPanel::OnSlotAdded

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 63 · prototype

```
void UGridPanel::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585109)

<a id="sym-1588558"></a>

## UGridPanel::OnSlotRemoved

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 64 · prototype

```
void UGridPanel::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585110)

<a id="sym-1588559"></a>

## UGridPanel::RebuildWidget

Source/Runtime/UMG/Public/Components/GridPanel.h, строка 73 · prototype

```
TSharedRef<SWidget> UGridPanel::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585111)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588560"></a>

## UGridSlot::GetPadding

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 72 · prototype

```
FMargin UGridSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585121)

<a id="sym-1588561"></a>

## UGridSlot::SetPadding

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 75 · prototype

```
void UGridSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585122)

<a id="sym-1588562"></a>

## UGridSlot::GetRow

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 78 · prototype

```
int32 UGridSlot::GetRow() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585123)

Комментарий исходника

```
Gets the row index of the slot
```

<a id="sym-1588563"></a>

## UGridSlot::SetRow

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 82 · prototype

```
void UGridSlot::SetRow(int32 InRow)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585124)

Комментарий исходника

```
Sets the row index of the slot, this determines what cell the slot is in the panel
```

<a id="sym-1588564"></a>

## UGridSlot::GetRowSpan

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 85 · prototype

```
int32 UGridSlot::GetRowSpan() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585125)

Комментарий исходника

```
Gets how many rows this this slot spans over
```

<a id="sym-1588565"></a>

## UGridSlot::SetRowSpan

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 89 · prototype

```
void UGridSlot::SetRowSpan(int32 InRowSpan)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585126)

Комментарий исходника

```
How many rows this this slot spans over
```

<a id="sym-1588566"></a>

## UGridSlot::GetColumn

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 92 · prototype

```
int32 UGridSlot::GetColumn() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585127)

Комментарий исходника

```
Gets the column index of the slot
```

<a id="sym-1588567"></a>

## UGridSlot::SetColumn

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 96 · prototype

```
void UGridSlot::SetColumn(int32 InColumn)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585128)

Комментарий исходника

```
Sets the column index of the slot, this determines what cell the slot is in the panel
```

<a id="sym-1588568"></a>

## UGridSlot::GetColumnSpan

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 99 · prototype

```
int32 UGridSlot::GetColumnSpan() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585129)

Комментарий исходника

```
Gets how many columns this slot spans over
```

<a id="sym-1588569"></a>

## UGridSlot::SetColumnSpan

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 103 · prototype

```
void UGridSlot::SetColumnSpan(int32 InColumnSpan)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585130)

Комментарий исходника

```
How many columns this slot spans over
```

<a id="sym-1588570"></a>

## UGridSlot::GetLayer

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 106 · prototype

```
int32 UGridSlot::GetLayer() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585131)

Комментарий исходника

```
Gets the offset this cell drawn on top of others.
```

<a id="sym-1588571"></a>

## UGridSlot::SetLayer

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 110 · prototype

```
void UGridSlot::SetLayer(int32 InLayer)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585132)

Комментарий исходника

```
Sets positive values offset this cell to be hit-tested and drawn on top of others.
```

<a id="sym-1588572"></a>

## UGridSlot::GetNudge

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 113 · prototype

```
FVector2D UGridSlot::GetNudge() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585133)

Комментарий исходника

```
Gets the offset for this slot's content
```

<a id="sym-1588573"></a>

## UGridSlot::SetNudge

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 117 · prototype

```
void UGridSlot::SetNudge(FVector2D InNudge)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585134)

Комментарий исходника

```
Sets the offset for this slot's content by some amount; positive values offset to lower right
```

<a id="sym-1588574"></a>

## UGridSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 120 · prototype

```
EHorizontalAlignment UGridSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585135)

<a id="sym-1588575"></a>

## UGridSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 124 · prototype

```
void UGridSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585136)

<a id="sym-1588576"></a>

## UGridSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 127 · prototype

```
EVerticalAlignment UGridSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585137)

<a id="sym-1588577"></a>

## UGridSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 131 · prototype

```
void UGridSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585138)

<a id="sym-1588578"></a>

## UGridSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 134 · prototype

```
void UGridSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585139)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1588579"></a>

## UGridSlot::BuildSlot

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 138 · prototype

```
void UGridSlot::BuildSlot(TSharedRef<SGridPanel> GridPanel)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585120)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1588580"></a>

## UGridSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 140 · prototype

```
void UGridSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585119)

<a id="sym-1588581"></a>

## UGridSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 143 · prototype

```
bool UGridSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585140)

<a id="sym-1588582"></a>

## UGridSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/GridSlot.h, строка 144 · prototype

```
void UGridSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585141)

<a id="sym-1588583"></a>

## UHorizontalBox::AddChildToHorizontalBox

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 27 · prototype

```
UHorizontalBoxSlot * UHorizontalBox::AddChildToHorizontalBox(UWidget * Content)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585147)

<a id="sym-1588584"></a>

## UHorizontalBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 31 · prototype

```
const FText UHorizontalBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585149)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588585"></a>

## UHorizontalBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 35 · prototype

```
void UHorizontalBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585143)

<a id="sym-1588586"></a>

## UHorizontalBox::GetSlotClass

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 40 · prototype

```
UClass * UHorizontalBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585144)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588587"></a>

## UHorizontalBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 41 · prototype

```
void UHorizontalBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585145)

<a id="sym-1588588"></a>

## UHorizontalBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 42 · prototype

```
void UHorizontalBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585146)

<a id="sym-1588589"></a>

## UHorizontalBox::RebuildWidget

Source/Runtime/UMG/Public/Components/HorizontalBox.h, строка 51 · prototype

```
TSharedRef<SWidget> UHorizontalBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585148)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588590"></a>

## UHorizontalBoxSlot::GetPadding

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 45 · prototype

```
FMargin UHorizontalBoxSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585153)

<a id="sym-1588591"></a>

## UHorizontalBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 48 · prototype

```
void UHorizontalBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585154)

<a id="sym-1588592"></a>

## UHorizontalBoxSlot::GetSize

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 50 · prototype

```
FSlateChildSize UHorizontalBoxSlot::GetSize() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585155)

<a id="sym-1588593"></a>

## UHorizontalBoxSlot::SetSize

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 53 · prototype

```
void UHorizontalBoxSlot::SetSize(FSlateChildSize InSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585156)

<a id="sym-1588594"></a>

## UHorizontalBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 55 · prototype

```
EHorizontalAlignment UHorizontalBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585157)

<a id="sym-1588595"></a>

## UHorizontalBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 58 · prototype

```
void UHorizontalBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585158)

<a id="sym-1588596"></a>

## UHorizontalBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 60 · prototype

```
EVerticalAlignment UHorizontalBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585159)

<a id="sym-1588597"></a>

## UHorizontalBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 63 · prototype

```
void UHorizontalBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585160)

<a id="sym-1588598"></a>

## UHorizontalBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 67 · prototype

```
void UHorizontalBoxSlot::BuildSlot(TSharedRef<SHorizontalBox> HorizontalBox)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585152)

<a id="sym-1588599"></a>

## UHorizontalBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 70 · prototype

```
void UHorizontalBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585161)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1588600"></a>

## UHorizontalBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 73 · prototype

```
void UHorizontalBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585151)

<a id="sym-1588601"></a>

## UHorizontalBoxSlot::NudgeByDesigner

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 76 · prototype

```
bool UHorizontalBoxSlot::NudgeByDesigner(const FVector2D & NudgeDirection,const TOptional<int32> & GridSnapSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585162)

<a id="sym-1588602"></a>

## UHorizontalBoxSlot::SynchronizeFromTemplate

Source/Runtime/UMG/Public/Components/HorizontalBoxSlot.h, строка 77 · prototype

```
void UHorizontalBoxSlot::SynchronizeFromTemplate(const UPanelSlot * const TemplateSlot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585163)

<a id="sym-1588603"></a>

## UImage::SetColorAndOpacity

Source/Runtime/UMG/Public/Components/Image.h, строка 68 · prototype

```
void UImage::SetColorAndOpacity(FLinearColor InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585168)

<a id="sym-1588604"></a>

## UImage::GetColorAndOpacity

Source/Runtime/UMG/Public/Components/Image.h, строка 70 · prototype

```
const FLinearColor & UImage::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585169)

<a id="sym-1588605"></a>

## UImage::SetOpacity

Source/Runtime/UMG/Public/Components/Image.h, строка 74 · prototype

```
void UImage::SetOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585170)

<a id="sym-1588606"></a>

## UImage::SetBrushSize

Source/Runtime/UMG/Public/Components/Image.h, строка 78 · prototype

```
void UImage::SetBrushSize(FVector2D DesiredSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585174)

<a id="sym-1588607"></a>

## UImage::SetDesiredSizeOverride

Source/Runtime/UMG/Public/Components/Image.h, строка 81 · prototype

```
void UImage::SetDesiredSizeOverride(FVector2D DesiredSize)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585175)

<a id="sym-1588608"></a>

## UImage::SetBrushTintColor

Source/Runtime/UMG/Public/Components/Image.h, строка 85 · prototype

```
void UImage::SetBrushTintColor(FSlateColor TintColor)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585176)

<a id="sym-1588609"></a>

## UImage::SetBrushResourceObject

Source/Runtime/UMG/Public/Components/Image.h, строка 89 · prototype

```
void UImage::SetBrushResourceObject(UObject * ResourceObject)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585177)

<a id="sym-1588610"></a>

## UImage::SetBrush

Source/Runtime/UMG/Public/Components/Image.h, строка 93 · prototype

```
void UImage::SetBrush(const FSlateBrush & InBrush)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585172)

<a id="sym-1588611"></a>

## UImage::GetBrush

Source/Runtime/UMG/Public/Components/Image.h, строка 95 · prototype

```
const FSlateBrush & UImage::GetBrush() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585173)

<a id="sym-1588612"></a>

## UImage::SetBrushFromAsset

Source/Runtime/UMG/Public/Components/Image.h, строка 99 · prototype

```
void UImage::SetBrushFromAsset(USlateBrushAsset * Asset)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585178)

<a id="sym-1588613"></a>

## UImage::SetBrushFromTexture

Source/Runtime/UMG/Public/Components/Image.h, строка 108 · prototype

```
void UImage::SetBrushFromTexture(UTexture2D * Texture,bool bMatchSize=false)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585179)

Комментарий исходника

```
Sets the Brush to the specified Texture.

  @param Texture Texture to use to set on Brush.
@param bMatchSize If true, image will change its size to texture size. If false, texture will be stretched to image size.
```

<a id="sym-1588614"></a>

## UImage::SetBrushFromAtlasInterface

Source/Runtime/UMG/Public/Components/Image.h, строка 117 · prototype

```
void UImage::SetBrushFromAtlasInterface(TScriptInterface<ISlateTextureAtlasInterface> AtlasRegion,bool bMatchSize=false)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585180)

Комментарий исходника

```
Sets the Brush to the specified Atlas Region.

  @param AtlasRegion Region of the Atlas to use to set on Brush.
@param bMatchSize If true, image will change its size to atlas region size. If false, atlas region will be stretched to image size.
```

<a id="sym-1588615"></a>

## UImage::SetBrushFromTextureDynamic

Source/Runtime/UMG/Public/Components/Image.h, строка 126 · prototype

```
void UImage::SetBrushFromTextureDynamic(UTexture2DDynamic * Texture,bool bMatchSize=false)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585181)

Комментарий исходника

```
Sets the Brush to the specified Dynamic Texture.

  @param Texture Dynamic Texture to use to set on Brush.
@param bMatchSize If true, image will change its size to texture size. If false, texture will be stretched to image size.
```

<a id="sym-1588616"></a>

## UImage::SetBrushFromMaterial

Source/Runtime/UMG/Public/Components/Image.h, строка 130 · prototype

```
void UImage::SetBrushFromMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585182)

<a id="sym-1588617"></a>

## UImage::SetBrushFromSoftTexture

Source/Runtime/UMG/Public/Components/Image.h, строка 139 · prototype

```
void UImage::SetBrushFromSoftTexture(TSoftObjectPtr<UTexture2D> SoftTexture,bool bMatchSize=false)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585191)

Комментарий исходника

```
Sets the Brush to the specified Soft Texture.

  @param SoftTexture Soft Texture to use to set on Brush.
@param bMatchSize If true, image will change its size to texture size. If false, texture will be stretched to image size.
```

<a id="sym-1588618"></a>

## UImage::SetBrushFromSoftMaterial

Source/Runtime/UMG/Public/Components/Image.h, строка 143 · prototype

```
void UImage::SetBrushFromSoftMaterial(TSoftObjectPtr<UMaterialInterface> SoftMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585193)

<a id="sym-1588619"></a>

## UImage::GetDynamicMaterial

Source/Runtime/UMG/Public/Components/Image.h, строка 147 · prototype

```
UMaterialInstanceDynamic * UImage::GetDynamicMaterial()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585195)

<a id="sym-1588620"></a>

## UImage::SetFlipForRightToLeftFlowDirection

Source/Runtime/UMG/Public/Components/Image.h, строка 149 · prototype

```
void UImage::SetFlipForRightToLeftFlowDirection(bool InbFlipForRightToLeftFlowDirection)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585183)

<a id="sym-1588621"></a>

## UImage::ShouldFlipForRightToLeftFlowDirection

Source/Runtime/UMG/Public/Components/Image.h, строка 151 · prototype

```
bool UImage::ShouldFlipForRightToLeftFlowDirection() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585184)

<a id="sym-1588622"></a>

## UImage::SynchronizeProperties

Source/Runtime/UMG/Public/Components/Image.h, строка 154 · prototype

```
void UImage::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585167)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588623"></a>

## UImage::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/Image.h, строка 158 · prototype

```
void UImage::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585165)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588624"></a>

## UImage::GetPaletteCategory

Source/Runtime/UMG/Public/Components/Image.h, строка 163 · prototype

```
const FText UImage::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585198)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588625"></a>

## UImage::RebuildWidget

Source/Runtime/UMG/Public/Components/Image.h, строка 169 · prototype

```
TSharedRef<SWidget> UImage::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585166)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588626"></a>

## UImage::ConvertImage

Source/Runtime/UMG/Public/Components/Image.h, строка 173 · prototype

```
const FSlateBrush * UImage::ConvertImage(TAttribute<FSlateBrush> InImageAsset) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585171)

Комментарий исходника

```
Translates the bound brush data and assigns it to the cached brush used by this widget.
```

<a id="sym-1588627"></a>

## UImage::RequestAsyncLoad

Source/Runtime/UMG/Public/Components/Image.h, строка 176 · prototype

```
void UImage::RequestAsyncLoad(TSoftObjectPtr<UObject> SoftObject,TFunction<void ()> && Callback)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585186)

Комментарий исходника

```
Called when we need to stream in content.
```

<a id="sym-1588628"></a>

## UImage::RequestAsyncLoad

Source/Runtime/UMG/Public/Components/Image.h, строка 177 · prototype

```
void UImage::RequestAsyncLoad(TSoftObjectPtr<UObject> SoftObject,FStreamableDelegate DelegateToCall)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585187)

<a id="sym-1588629"></a>

## UImage::CancelImageStreaming

Source/Runtime/UMG/Public/Components/Image.h, строка 180 · prototype

```
void UImage::CancelImageStreaming()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585185)

Комментарий исходника

```
Called when we need to abort the texture being streamed in.
```

<a id="sym-1588630"></a>

## UImage::OnImageStreamingStarted

Source/Runtime/UMG/Public/Components/Image.h, строка 183 · prototype

```
void UImage::OnImageStreamingStarted(TSoftObjectPtr<UObject> SoftObject)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585189)

Комментарий исходника

```
Called when the image streaming starts, after the other one was cancelled.
```

<a id="sym-1588631"></a>

## UImage::OnImageStreamingComplete

Source/Runtime/UMG/Public/Components/Image.h, строка 186 · prototype

```
void UImage::OnImageStreamingComplete(TSoftObjectPtr<UObject> LoadedSoftObject)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585190)

Комментарий исходника

```
Called when the image streaming completes.
```

<a id="sym-1588632"></a>

## UImage::HandleMouseButtonDown

Source/Runtime/UMG/Public/Components/Image.h, строка 189 · prototype

```
FReply UImage::HandleMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585196)

<a id="sym-1588633"></a>

## UImage::GetAccessibleWidget

Source/Runtime/UMG/Public/Components/Image.h, строка 192 · prototype

```
TSharedPtr<SWidget> UImage::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585197)

<a id="sym-1588634"></a>

## UImage::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/Image.h, строка 204 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UImage::PROPERTY_BINDING_IMPLEMENTATION(FSlateColor,ColorAndOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588635"></a>

## UInputKeySelector::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 26 · prototype

```
UInputKeySelector::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnKeySelected,FInputChord,SelectedKey)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnKeySelected,FInputChord,SelectedKey). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588636"></a>

## UInputKeySelector::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 27 · prototype

```
UInputKeySelector::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnIsSelectingKeyChanged)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIsSelectingKeyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588637"></a>

## UInputKeySelector::SetSelectedKey

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 88 · prototype

```
void UInputKeySelector::SetSelectedKey(const FInputChord & InSelectedKey)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585201)

Комментарий исходника

```
Sets the currently selected key.
```

<a id="sym-1588638"></a>

## UInputKeySelector::GetSelectedKey

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 91 · prototype

```
FInputChord UInputKeySelector::GetSelectedKey() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585202)

Комментарий исходника

```
Returns the currently selected key.
```

<a id="sym-1588639"></a>

## UInputKeySelector::SetKeySelectionText

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 95 · prototype

```
void UInputKeySelector::SetKeySelectionText(FText InKeySelectionText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585203)

Комментарий исходника

```
Sets the text which is displayed while selecting keys.
```

<a id="sym-1588640"></a>

## UInputKeySelector::GetKeySelectionText

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 98 · prototype

```
const FText & UInputKeySelector::GetKeySelectionText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585205)

Комментарий исходника

```
Returns the text which is displayed while selecting keys.
```

<a id="sym-1588641"></a>

## UInputKeySelector::SetNoKeySpecifiedText

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 102 · prototype

```
void UInputKeySelector::SetNoKeySpecifiedText(FText InNoKeySpecifiedText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585206)

Комментарий исходника

```
Sets the text to display when no key text is available or not selecting a key.
```

<a id="sym-1588642"></a>

## UInputKeySelector::GetNoKeySpecifiedText

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 105 · prototype

```
const FText & UInputKeySelector::GetNoKeySpecifiedText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585204)

Комментарий исходника

```
Returns the text to display when no key text is available or not selecting a key.
```

<a id="sym-1588643"></a>

## UInputKeySelector::SetAllowModifierKeys

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 109 · prototype

```
void UInputKeySelector::SetAllowModifierKeys(bool bInAllowModifierKeys)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585207)

Комментарий исходника

```
Sets whether or not modifier keys are allowed in the selected key.
```

<a id="sym-1588644"></a>

## UInputKeySelector::AllowModifierKeys

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 112 · prototype

```
bool UInputKeySelector::AllowModifierKeys() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585208)

Комментарий исходника

```
Returns true if modifier keys keys are allowed, otherwise returns false.
```

<a id="sym-1588645"></a>

## UInputKeySelector::SetAllowGamepadKeys

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 116 · prototype

```
void UInputKeySelector::SetAllowGamepadKeys(bool bInAllowGamepadKeys)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585209)

Комментарий исходника

```
Sets whether or not gamepad keys are allowed in the selected key.
```

<a id="sym-1588646"></a>

## UInputKeySelector::AllowGamepadKeys

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 119 · prototype

```
bool UInputKeySelector::AllowGamepadKeys() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585210)

Комментарий исходника

```
Returns true if gamepad keys are allowed, otherwise returns false.
```

<a id="sym-1588647"></a>

## UInputKeySelector::GetIsSelectingKey

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 123 · prototype

```
bool UInputKeySelector::GetIsSelectingKey() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585211)

Комментарий исходника

```
Returns true if the widget is currently selecting a key, otherwise returns false.
```

<a id="sym-1588648"></a>

## UInputKeySelector::SetTextBlockVisibility

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 127 · prototype

```
void UInputKeySelector::SetTextBlockVisibility(const ESlateVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585226)

Комментарий исходника

```
Sets the visibility of the text block.
```

<a id="sym-1588649"></a>

## UInputKeySelector::SetButtonStyle

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 130 · prototype

```
void UInputKeySelector::SetButtonStyle(const FButtonStyle & ButtonStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585213)

Комментарий исходника

```
Sets the style of the button used to start key selection mode.
```

<a id="sym-1588650"></a>

## UInputKeySelector::SetButtonStyle

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 134 · prototype

```
void UInputKeySelector::SetButtonStyle(const FButtonStyle * ButtonStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585212)

Комментарий исходника

```
Sets the style of the button used to start key selection mode.
```

<a id="sym-1588651"></a>

## UInputKeySelector::GetButtonStyle

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 137 · prototype

```
const FButtonStyle & UInputKeySelector::GetButtonStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585214)

Комментарий исходника

```
Returns the style of the button used to start key selection mode.
```

<a id="sym-1588652"></a>

## UInputKeySelector::SetTextStyle

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 140 · prototype

```
void UInputKeySelector::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585215)

Комментарий исходника

```
Sets the style of the text used inside the button.
```

<a id="sym-1588653"></a>

## UInputKeySelector::GetTextStyle

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 143 · prototype

```
const FTextBlockStyle & UInputKeySelector::GetTextStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585216)

Комментарий исходника

```
Returns the style of the text used inside the button.
```

<a id="sym-1588654"></a>

## UInputKeySelector::SetMargin

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 146 · prototype

```
void UInputKeySelector::SetMargin(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585218)

Комментарий исходника

```
Sets the amount of blank space around the text used to display the currently selected key.
```

<a id="sym-1588655"></a>

## UInputKeySelector::GetMargin

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 149 · prototype

```
const FMargin & UInputKeySelector::GetMargin() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585219)

Комментарий исходника

```
Returns the amount of blank space around the text used to display the currently selected key.
```

<a id="sym-1588656"></a>

## UInputKeySelector::SetEscapeKeys

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 153 · prototype

```
void UInputKeySelector::SetEscapeKeys(const TArray<FKey> & InKeys)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585217)

Комментарий исходника

```
Sets escape keys.
```

<a id="sym-1588657"></a>

## UInputKeySelector::GetPaletteCategory

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 157 · prototype

```
const FText UInputKeySelector::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585220)

<a id="sym-1588658"></a>

## UInputKeySelector::SynchronizeProperties

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 159 · prototype

```
void UInputKeySelector::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585221)

<a id="sym-1588659"></a>

## UInputKeySelector::Serialize

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 164 · prototype

```
void UInputKeySelector::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585200)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1588660"></a>

## UInputKeySelector::RebuildWidget

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 168 · prototype

```
TSharedRef<SWidget> UInputKeySelector::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585223)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588661"></a>

## UInputKeySelector::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 172 · prototype

```
void UInputKeySelector::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585222)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588662"></a>

## UInputKeySelector::HandleKeySelected

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 176 · prototype

```
void UInputKeySelector::HandleKeySelected(const FInputChord & InSelectedKey)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585224)

<a id="sym-1588663"></a>

## UInputKeySelector::HandleIsSelectingKeyChanged

Source/Runtime/UMG/Public/Components/InputKeySelector.h, строка 177 · prototype

```
void UInputKeySelector::HandleIsSelectingKeyChanged()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585225)

<a id="sym-1588664"></a>

## UInvalidationBox::InvalidateCache

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 30 · prototype

```
void UInvalidationBox::InvalidateCache()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585232)

<a id="sym-1588665"></a>

## UInvalidationBox::GetCanCache

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 37 · prototype

```
bool UInvalidationBox::GetCanCache() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585233)

Комментарий исходника

```
@returns true when the invalidation box cache the widgets.
The widgets will be updated only if they get invalidated.
```

<a id="sym-1588666"></a>

## UInvalidationBox::SetCanCache

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 44 · prototype

```
void UInvalidationBox::SetCanCache(bool CanCache)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585234)

Комментарий исходника

```
Tell the InvalidationBox to use the invalidation process.
@note the other internal flags can disable the option.
```

<a id="sym-1588667"></a>

## UInvalidationBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 46 · prototype

```
void UInvalidationBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585228)

<a id="sym-1588668"></a>

## UInvalidationBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 49 · prototype

```
const FText UInvalidationBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585235)

<a id="sym-1588669"></a>

## UInvalidationBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 55 · prototype

```
void UInvalidationBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585230)

Комментарий исходника

```
~ Begin UPanelWidget interface
```

<a id="sym-1588670"></a>

## UInvalidationBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 56 · prototype

```
void UInvalidationBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585231)

<a id="sym-1588671"></a>

## UInvalidationBox::RebuildWidget

Source/Runtime/UMG/Public/Components/InvalidationBox.h, строка 60 · prototype

```
TSharedRef<SWidget> UInvalidationBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585229)

Комментарий исходника

```
~ Begin UWidget interface
```

<a id="sym-1588672"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListView.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FSimpleListItemEventDynamic,UObject *,Item)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FSimpleListItemEventDynamic,UObject *,Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588673"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnListEntryInitializedDynamic,UObject *,Item,UUserWidget *,Widget)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListEntryInitializedDynamic,UObject *,Item,UUserWidget *,Widget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588674"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnListItemSelectionChangedDynamic,UObject *,Item,bool,bIsSelected)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListItemSelectionChangedDynamic,UObject *,Item,bool,bIsSelected). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588675"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnItemIsHoveredChangedDynamic,UObject *,Item,bool,bIsHovered)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemIsHoveredChangedDynamic,UObject *,Item,bool,bIsHovered). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588676"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnListItemScrolledIntoViewDynamic,UObject *,Item,UUserWidget *,Widget)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListItemScrolledIntoViewDynamic,UObject *,Item,UUserWidget *,Widget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588677"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnListViewScrolledDynamic,float,ItemOffset,float,DistanceRemaining)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewScrolledDynamic,float,ItemOffset,float,DistanceRemaining). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588678"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListView.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnListViewFinishedScrollingDynamic)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewFinishedScrollingDynamic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588679"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListView.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnListViewTouchStartDynamic)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewTouchStartDynamic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588680"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListView.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnListViewTouchMoveDynamic)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewTouchMoveDynamic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588681"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListView.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnListViewTouchEndDynamic)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewTouchEndDynamic). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588682"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Components/ListView.h, строка 23 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FOnIsItemSelectableOrNavigableDynamic,UObject *,Item)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsItemSelectableOrNavigableDynamic,UObject *,Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-1588683"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 25 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnItemDragDropMulticastDynamic,UObject *,Item,UDragDropOperation *,Operation)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemDragDropMulticastDynamic,UObject *,Item,UDragDropOperation *,Operation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588684"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnItemGeometryMulticastDynamic,UObject *,Item,const FGeometry &,MyGeometry)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemGeometryMulticastDynamic,UObject *,Item,const FGeometry &,MyGeometry). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588685"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/UMG/Public/Components/ListView.h, строка 27 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnItemZoneMulticastDynamic,UObject *,Item,EUMGItemDropZone,DropZone,UDragDropOperation *,Operation)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemZoneMulticastDynamic,UObject *,Item,EUMGItemDropZone,DropZone,UDragDropOperation *,Operation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1588686"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListView.h, строка 28 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnItemDragCancelledDynamic,UDragDropOperation *,Operation)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemDragCancelledDynamic,UDragDropOperation *,Operation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588687"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListView.h, строка 29 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnListViewDraggingStateChangedDynamic,bool,bIsDragging)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewDraggingStateChangedDynamic,bool,bIsDragging). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588688"></a>

## UListView::UListView

Source/Runtime/UMG/Public/Components/ListView.h, строка 48 · prototype

```
UListView::UListView(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585236)

<a id="sym-1588689"></a>

## UListView::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ListView.h, строка 50 · prototype

```
void UListView::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585237)

<a id="sym-1588690"></a>

## UListView::PostLoad

Source/Runtime/UMG/Public/Components/ListView.h, строка 51 · prototype

```
void UListView::PostLoad()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585303)

<a id="sym-1588691"></a>

## UListView::SetListItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 55 · function

```
void UListView::SetListItems(const TArray<ItemObjectT,AllocatorType> & InListItems)
```

AST · строки 55–70

```
57 Вызывает ClearListItems()
58 Вызывает ListItems.Reserve(InListItems.Num())
59 Перебор — for (const ItemObjectT ListItem : InListItems)
61   Если (ListItem != nullptr)
63     Вызывает ListItems.Add(ListItem)
67 Вызывает OnItemsChanged(ListItems, TArray<UObject*>())
69 Вызывает RequestRefresh()
```

<a id="sym-1588692"></a>

## UListView::GetSelectionMode

Source/Runtime/UMG/Public/Components/ListView.h, строка 72 · function

```
ESelectionMode::Type UListView::GetSelectionMode() const
```

AST · строки 72–72

```
72 Возвращает SelectionMode
```

<a id="sym-1588693"></a>

## UListView::GetOrientation

Source/Runtime/UMG/Public/Components/ListView.h, строка 73 · function

```
EOrientation UListView::GetOrientation() const
```

AST · строки 73–73

```
73 Возвращает Orientation
```

<a id="sym-1588694"></a>

## UListView::GetEntryWidgetFromItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 76 · function

```
RowWidgetT * UListView::GetEntryWidgetFromItem(const UObject * Item) const
```

AST · строки 76–79

```
78 Возвращает Item ? ITypedUMGListView<UObject*>::GetEntryWidgetFromItem<RowWidgetT>(const_cast<UObject*>(Item)) : nullptr
```

<a id="sym-1588695"></a>

## UListView::SetSelectedItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 80 · prototype

```
void UListView::SetSelectedItem(const UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585267)

<a id="sym-1588696"></a>

## UListView::GetSelectedItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 84 · function

```
ObjectT * UListView::GetSelectedItem() const
```

AST · строки 84–87

```
86 Возвращает Cast<ObjectT>(ITypedUMGListView<UObject*>::GetSelectedItem())
```

<a id="sym-1588697"></a>

## UListView::GetListItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 94 · function

```
const TArray<UObject * > & UListView::GetListItems() const
```

Границы Ctags · строки 94–94

```
94 Возвращает ListItems
```

<a id="sym-1588698"></a>

## UListView::AddItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 98 · prototype

```
void UListView::AddItem(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585240)

Комментарий исходника

```
Adds an the item to the end of the list
```

<a id="sym-1588699"></a>

## UListView::AddItemAt

Source/Runtime/UMG/Public/Components/ListView.h, строка 102 · prototype

```
void UListView::AddItemAt(UObject * Item,int32 Index)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585241)

Комментарий исходника

```
Adds an the item to the list at the given index
```

<a id="sym-1588700"></a>

## UListView::AddItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 106 · prototype

```
void UListView::AddItems(const TArray<UObject * > & Items)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585242)

Комментарий исходника

```
Adds multiple items to the end of the list
```

<a id="sym-1588701"></a>

## UListView::AddItemsAt

Source/Runtime/UMG/Public/Components/ListView.h, строка 110 · prototype

```
void UListView::AddItemsAt(const TArray<UObject * > & Items,int32 Index)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585243)

Комментарий исходника

```
Adds multiple items to the list starting at the given index
```

<a id="sym-1588702"></a>

## UListView::RemoveItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 114 · prototype

```
void UListView::RemoveItem(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585244)

Комментарий исходника

```
Removes an the item from the list
```

<a id="sym-1588703"></a>

## UListView::RemoveItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 118 · prototype

```
void UListView::RemoveItems(const TArray<UObject * > & Items)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585245)

Комментарий исходника

```
Removes multiple items from the list
```

<a id="sym-1588704"></a>

## UListView::GetItemAt

Source/Runtime/UMG/Public/Components/ListView.h, строка 122 · prototype

```
UObject * UListView::GetItemAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585246)

Комментарий исходника

```
Returns the item at the given index
```

<a id="sym-1588705"></a>

## UListView::GetNumItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 126 · prototype

```
int32 UListView::GetNumItems() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585247)

Комментарий исходника

```
Returns the total number of items
```

<a id="sym-1588706"></a>

## UListView::GetIndexForItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 130 · prototype

```
int32 UListView::GetIndexForItem(const UObject * Item) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585248)

Комментарий исходника

```
Returns the index that the specified item is at. Will return the first found, or -1 for not found
```

<a id="sym-1588707"></a>

## UListView::ClearListItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 134 · prototype

```
void UListView::ClearListItems()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585249)

Комментарий исходника

```
Removes all items from the list
```

<a id="sym-1588708"></a>

## UListView::SetSelectionMode

Source/Runtime/UMG/Public/Components/ListView.h, строка 138 · prototype

```
void UListView::SetSelectionMode(TEnumAsByte<ESelectionMode::Type> SelectionMode)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585250)

Комментарий исходника

```
Sets the new selection mode, preserving the current selection where possible.
```

<a id="sym-1588709"></a>

## UListView::SetScrollIntoViewAlignment

Source/Runtime/UMG/Public/Components/ListView.h, строка 142 · prototype

```
void UListView::SetScrollIntoViewAlignment(EScrollIntoViewAlignment NewScrollIntoViewAlignment)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585251)

Комментарий исходника

```
Sets ScrollIntoViewAlignment which allows to stick the selected item to either side or center
```

<a id="sym-1588710"></a>

## UListView::SetEnableProximateEntryNavigation

Source/Runtime/UMG/Public/Components/ListView.h, строка 146 · prototype

```
void UListView::SetEnableProximateEntryNavigation(bool bNewValue)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585252)

Комментарий исходника

```
Sets whether spatially proximate focus routing is enabled for this list view at runtime.
```

<a id="sym-1588711"></a>

## UListView::SetScrollBarPadding

Source/Runtime/UMG/Public/Components/ListView.h, строка 150 · prototype

```
void UListView::SetScrollBarPadding(const FMargin & InScrollBarPadding)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585253)

Комментарий исходника

```
Sets padding around the scrollbar.
```

<a id="sym-1588712"></a>

## UListView::IsRefreshPending

Source/Runtime/UMG/Public/Components/ListView.h, строка 154 · prototype

```
bool UListView::IsRefreshPending() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585265)

Комментарий исходника

```
Returns true if a refresh is pending and the list will be rebuilt on the next tick
```

<a id="sym-1588713"></a>

## UListView::ScrollIndexIntoView

Source/Runtime/UMG/Public/Components/ListView.h, строка 158 · prototype

```
void UListView::ScrollIndexIntoView(int32 Index)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585263)

Комментарий исходника

```
Requests that the item at the given index is scrolled into view
```

<a id="sym-1588714"></a>

## UListView::SetSelectedIndex

Source/Runtime/UMG/Public/Components/ListView.h, строка 162 · prototype

```
void UListView::SetSelectedIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585268)

Комментарий исходника

```
Sets the item at the given index as the sole selected item.
```

<a id="sym-1588715"></a>

## UListView::NavigateToIndex

Source/Runtime/UMG/Public/Components/ListView.h, строка 166 · prototype

```
void UListView::NavigateToIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585261)

Комментарий исходника

```
Requests that the item at the given index navigated to, scrolling it into view if needed.
```

<a id="sym-1588716"></a>

## UListView::GetListObjectFromEntry

Source/Runtime/UMG/Public/Components/ListView.h, строка 168 · prototype

```
UObject * UListView::GetListObjectFromEntry(UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585285)

<a id="sym-1588717"></a>

## UListView::OnItemsChanged

Source/Runtime/UMG/Public/Components/ListView.h, строка 171 · prototype

```
void UListView::OnItemsChanged(const TArray<UObject * > & AddedItems,const TArray<UObject * > & RemovedItems)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585271)

<a id="sym-1588718"></a>

## UListView::OnListItemEndPlayed

Source/Runtime/UMG/Public/Components/ListView.h, строка 174 · prototype

```
void UListView::OnListItemEndPlayed(AActor * Item,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585272)

<a id="sym-1588719"></a>

## UListView::OnListItemOuterEndPlayed

Source/Runtime/UMG/Public/Components/ListView.h, строка 177 · prototype

```
void UListView::OnListItemOuterEndPlayed(AActor * ItemOuter,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585273)

<a id="sym-1588720"></a>

## UListView::RebuildListWidget

Source/Runtime/UMG/Public/Components/ListView.h, строка 179 · prototype

```
TSharedRef<STableViewBase> UListView::RebuildListWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585274)

<a id="sym-1588721"></a>

## UListView::HandleListEntryHovered

Source/Runtime/UMG/Public/Components/ListView.h, строка 180 · prototype

```
void UListView::HandleListEntryHovered(UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585275)

<a id="sym-1588722"></a>

## UListView::HandleListEntryUnhovered

Source/Runtime/UMG/Public/Components/ListView.h, строка 181 · prototype

```
void UListView::HandleListEntryUnhovered(UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585276)

<a id="sym-1588723"></a>

## UListView::HandleListEntryDragDetected

Source/Runtime/UMG/Public/Components/ListView.h, строка 183 · prototype

```
UDragDropOperation * UListView::HandleListEntryDragDetected(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585277)

Комментарий исходника

```
Drag Drop handlers
```

<a id="sym-1588724"></a>

## UListView::HandleListEntryCanAcceptDrop

Source/Runtime/UMG/Public/Components/ListView.h, строка 184 · prototype

```
TOptional<EItemDropZone> UListView::HandleListEntryCanAcceptDrop(const FDragDropEvent & DropEvent,EItemDropZone DropZone,UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585278)

<a id="sym-1588725"></a>

## UListView::HandleListEntryAcceptDrop

Source/Runtime/UMG/Public/Components/ListView.h, строка 185 · prototype

```
FReply UListView::HandleListEntryAcceptDrop(const FDragDropEvent & DropEvent,EItemDropZone DropZone,UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585279)

<a id="sym-1588726"></a>

## UListView::HandleListEntryDragEnter

Source/Runtime/UMG/Public/Components/ListView.h, строка 186 · prototype

```
void UListView::HandleListEntryDragEnter(const FDragDropEvent & DropEvent,UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585280)

<a id="sym-1588727"></a>

## UListView::HandleListEntryDragLeave

Source/Runtime/UMG/Public/Components/ListView.h, строка 187 · prototype

```
void UListView::HandleListEntryDragLeave(const FDragDropEvent & DropEvent,UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585281)

<a id="sym-1588728"></a>

## UListView::HandleListEntryDragCancelled

Source/Runtime/UMG/Public/Components/ListView.h, строка 188 · prototype

```
void UListView::HandleListEntryDragCancelled(const FDragDropEvent & DropEvent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585282)

<a id="sym-1588729"></a>

## UListView::OnRefreshDesignerItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 192 · prototype

```
void UListView::OnRefreshDesignerItems()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585238)

<a id="sym-1588730"></a>

## UListView::OnGenerateEntryWidgetInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 195 · prototype

```
UUserWidget & UListView::OnGenerateEntryWidgetInternal(UObject * Item,TSubclassOf<UUserWidget> DesiredEntryClass,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585284)

<a id="sym-1588731"></a>

## UListView::GetDesiredEntryPadding

Source/Runtime/UMG/Public/Components/ListView.h, строка 196 · prototype

```
FMargin UListView::GetDesiredEntryPadding(UObject * Item) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585283)

<a id="sym-1588732"></a>

## UListView::OnItemClickedInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 198 · prototype

```
void UListView::OnItemClickedInternal(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585286)

<a id="sym-1588733"></a>

## UListView::OnItemDoubleClickedInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 199 · prototype

```
void UListView::OnItemDoubleClickedInternal(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585287)

<a id="sym-1588734"></a>

## UListView::OnSelectionChangedInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 200 · prototype

```
void UListView::OnSelectionChangedInternal(UObject * FirstSelectedItem)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585288)

<a id="sym-1588735"></a>

## UListView::OnItemScrolledIntoViewInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 201 · prototype

```
void UListView::OnItemScrolledIntoViewInternal(UObject * Item,UUserWidget & EntryWidget)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585289)

<a id="sym-1588736"></a>

## UListView::OnListViewScrolledInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 202 · prototype

```
void UListView::OnListViewScrolledInternal(float ItemOffset,float DistanceRemaining)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585290)

<a id="sym-1588737"></a>

## UListView::OnListViewFinishedScrollingInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 203 · prototype

```
void UListView::OnListViewFinishedScrollingInternal()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585291)

<a id="sym-1588738"></a>

## UListView::OnListViewTouchStartInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 204 · prototype

```
void UListView::OnListViewTouchStartInternal()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585292)

<a id="sym-1588739"></a>

## UListView::OnListViewTouchMoveInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 205 · prototype

```
void UListView::OnListViewTouchMoveInternal()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585293)

<a id="sym-1588740"></a>

## UListView::OnListViewTouchEndInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 206 · prototype

```
void UListView::OnListViewTouchEndInternal()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585294)

<a id="sym-1588741"></a>

## UListView::OnIsSelectableOrNavigableInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 207 · prototype

```
bool UListView::OnIsSelectableOrNavigableInternal(UObject * FirstSelectedItem)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585295)

<a id="sym-1588742"></a>

## UListView::HandleOnEntryInitializedInternal

Source/Runtime/UMG/Public/Components/ListView.h, строка 209 · prototype

```
void UListView::HandleOnEntryInitializedInternal(UObject * Item,const TSharedRef<ITableRow> & TableRow)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585257)

<a id="sym-1588743"></a>

## UListView::ConstructListView

Source/Runtime/UMG/Public/Components/ListView.h, строка 213 · function

```
TSharedRef<ListViewT<UObject * >> UListView::ConstructListView()
```

AST · строки 213–235

```
215 Объявляет — FListViewConstructArgs Args;
216 Записывает в Args.bAllowFocus значение bIsFocusable
217 Записывает в Args.SelectionMode значение SelectionMode
218 Записывает в Args.bClearSelectionOnClick значение bClearSelectionOnClick
219 Записывает в Args.ConsumeMouseWheel значение ConsumeMouseWheel
220 Записывает в Args.bReturnFocusToSelection значение bReturnFocusToSelection
221 Записывает в Args.bEnableProximateEntryNavigation значение bEnableProximateEntryNavigation
222 Записывает в Args.bClearScrollVelocityOnSelection значение bClearScrollVelocityOnSelection
223 Записывает в Args.Orientation значение Orientation
224 Записывает в Args.ListViewStyle значение &WidgetStyle
225 Записывает в Args.ScrollBarStyle значение &ScrollBarStyle
226 Записывает в Args.ShadowBoxStyle значение &ShadowBrushStyle
227 Записывает в Args.bEnableShadowBoxStyle значение bEnableShadowBrush
228 Записывает в Args.ScrollBarPadding значение ScrollBarPadding
229 Записывает в Args.ScrollIntoViewAlignment значение ScrollIntoViewAlignment
230 Записывает в MyListView значение ITypedUMGListView<UObject*>::ConstructListView<ListViewT>(this, ListItems, Args)
232 Вызывает MyListView->SetOnEntryInitialized(SListView<UObject*>::FOnEntryInitialized::CreateUObject(this, &UListView::HandleOnEntryInitializedInternal))
234 Возвращает StaticCastSharedRef<ListViewT<UObject*>>(MyListView.ToSharedRef())
```

<a id="sym-1588744"></a>

## UListView::GetHorizontalEntrySpacing

Source/Runtime/UMG/Public/Components/ListView.h, строка 315 · function

```
float UListView::GetHorizontalEntrySpacing() const
```

AST · строки 315–315

```
315 Возвращает HorizontalEntrySpacing
```

<a id="sym-1588745"></a>

## UListView::GetVerticalEntrySpacing

Source/Runtime/UMG/Public/Components/ListView.h, строка 319 · function

```
float UListView::GetVerticalEntrySpacing() const
```

AST · строки 319–319

```
319 Возвращает VerticalEntrySpacing
```

<a id="sym-1588746"></a>

## UListView::GetScrollBarPadding

Source/Runtime/UMG/Public/Components/ListView.h, строка 323 · function

```
FMargin UListView::GetScrollBarPadding() const
```

AST · строки 323–323

```
323 Возвращает ScrollBarPadding
```

<a id="sym-1588747"></a>

## UListView::SetReturnFocusToSelection

Source/Runtime/UMG/Public/Components/ListView.h, строка 327 · prototype

```
void UListView::SetReturnFocusToSelection(bool bEnabled)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585296)

Комментарий исходника

```
Set the return Focus to selection flag.
```

<a id="sym-1588748"></a>

## UListView::SetVerticalEntrySpacing

Source/Runtime/UMG/Public/Components/ListView.h, строка 330 · prototype

```
void UListView::SetVerticalEntrySpacing(float InVerticalEntrySpacing)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585297)

Комментарий исходника

```
Set the vertical spacing between entries.
```

<a id="sym-1588749"></a>

## UListView::SetHorizontalEntrySpacing

Source/Runtime/UMG/Public/Components/ListView.h, строка 333 · prototype

```
void UListView::SetHorizontalEntrySpacing(float InHorizontalEntrySpacing)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585298)

Комментарий исходника

```
Set the horizontal spacing between entries.
```

<a id="sym-1588750"></a>

## UListView::SetShadowBrushStyle

Source/Runtime/UMG/Public/Components/ListView.h, строка 336 · prototype

```
void UListView::SetShadowBrushStyle(const FScrollBoxStyle & NewWidgetStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585299)

Комментарий исходника

```
Sets the Shadow Brush Style when scrolling
```

<a id="sym-1588751"></a>

## UListView::GetShadowBrushStyle

Source/Runtime/UMG/Public/Components/ListView.h, строка 339 · prototype

```
const FScrollBoxStyle & UListView::GetShadowBrushStyle() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585300)

Комментарий исходника

```
Gets the Shadow Brush Style when scrolling
```

<a id="sym-1588752"></a>

## UListView::InitHorizontalEntrySpacing

Source/Runtime/UMG/Public/Components/ListView.h, строка 344 · prototype

```
void UListView::InitHorizontalEntrySpacing(float InHorizontalEntrySpacing)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585301)

<a id="sym-1588753"></a>

## UListView::InitVerticalEntrySpacing

Source/Runtime/UMG/Public/Components/ListView.h, строка 347 · prototype

```
void UListView::InitVerticalEntrySpacing(float InVerticalEntrySpacing)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585302)

<a id="sym-1588754"></a>

## UListView::BP_SetSelectedItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 354 · prototype

```
void UListView::BP_SetSelectedItem(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585266)

Комментарий исходника

```
Sets the given item as the sole selected item.
```

<a id="sym-1588755"></a>

## UListView::BP_SetItemSelection

Source/Runtime/UMG/Public/Components/ListView.h, строка 358 · prototype

```
void UListView::BP_SetItemSelection(UObject * Item,bool bSelected)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585269)

Комментарий исходника

```
Sets whether the given item is selected.
```

<a id="sym-1588756"></a>

## UListView::BP_ClearSelection

Source/Runtime/UMG/Public/Components/ListView.h, строка 362 · prototype

```
void UListView::BP_ClearSelection()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585270)

Комментарий исходника

```
Clear selection
```

<a id="sym-1588757"></a>

## UListView::BP_GetNumItemsSelected

Source/Runtime/UMG/Public/Components/ListView.h, строка 366 · prototype

```
int32 UListView::BP_GetNumItemsSelected() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585254)

Комментарий исходника

```
Gets the number of items currently selected in the list
```

<a id="sym-1588758"></a>

## UListView::BP_GetSelectedItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 370 · prototype

```
bool UListView::BP_GetSelectedItems(TArray<UObject * > & Items) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585258)

Комментарий исходника

```
Gets a list of all the currently selected items
```

<a id="sym-1588759"></a>

## UListView::BP_IsItemVisible

Source/Runtime/UMG/Public/Components/ListView.h, строка 374 · prototype

```
bool UListView::BP_IsItemVisible(UObject * Item) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585259)

Комментарий исходника

```
Gets whether the entry for the given object is currently visible in the list
```

<a id="sym-1588760"></a>

## UListView::BP_NavigateToItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 378 · prototype

```
void UListView::BP_NavigateToItem(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585260)

Комментарий исходника

```
Requests that the given item is navigated to, scrolling it into view if needed.
```

<a id="sym-1588761"></a>

## UListView::BP_ScrollItemIntoView

Source/Runtime/UMG/Public/Components/ListView.h, строка 382 · prototype

```
void UListView::BP_ScrollItemIntoView(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585262)

Комментарий исходника

```
Requests that the given item is scrolled into view
```

<a id="sym-1588762"></a>

## UListView::BP_CancelScrollIntoView

Source/Runtime/UMG/Public/Components/ListView.h, строка 386 · prototype

```
void UListView::BP_CancelScrollIntoView()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585264)

Комментарий исходника

```
Cancels a previous request to scroll and item into view.
```

<a id="sym-1588763"></a>

## UListView::BP_SetListItems

Source/Runtime/UMG/Public/Components/ListView.h, строка 390 · prototype

```
void UListView::BP_SetListItems(const TArray<UObject * > & InListItems)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585255)

Комментарий исходника

```
Sets the array of objects to display rows for in the list
```

<a id="sym-1588764"></a>

## UListView::BP_GetSelectedItem

Source/Runtime/UMG/Public/Components/ListView.h, строка 394 · prototype

```
UObject * UListView::BP_GetSelectedItem() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585256)

Комментарий исходника

```
Gets the first selected item, if any; recommended that you only use this for single selection lists.
```

<a id="sym-1588765"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnListEntryGeneratedDynamic,UUserWidget *,Widget)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListEntryGeneratedDynamic,UUserWidget *,Widget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588766"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnListEntryReleasedDynamic,UUserWidget *,Widget)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListEntryReleasedDynamic,UUserWidget *,Widget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588767"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnListEntriesGeneratedDynamic,int32,NumEntries)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListEntriesGeneratedDynamic,int32,NumEntries). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588768"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 47 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_OneParam(FSimpleListItemEvent,ItemType)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FSimpleListItemEvent,ItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1588769"></a>

## ITypedUMGListView::OnItemClicked

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 48 · prototype

```
FSimpleListItemEvent & ITypedUMGListView::OnItemClicked() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588770"></a>

## ITypedUMGListView::OnItemDoubleClicked

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 49 · prototype

```
FSimpleListItemEvent & ITypedUMGListView::OnItemDoubleClicked() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588771"></a>

## ITypedUMGListView::OnItemDragDetected

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 52 · prototype

```
FSimpleListItemEvent & ITypedUMGListView::OnItemDragDetected() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588772"></a>

## ITypedUMGListView::OnItemAcceptDrop

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 53 · prototype

```
FSimpleListItemEvent & ITypedUMGListView::OnItemAcceptDrop() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588773"></a>

## ITypedUMGListView::OnItemDragEnter

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 54 · prototype

```
FSimpleListItemEvent & ITypedUMGListView::OnItemDragEnter() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588774"></a>

## ITypedUMGListView::OnItemDragLeave

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 55 · prototype

```
FSimpleListItemEvent & ITypedUMGListView::OnItemDragLeave() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588775"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 57 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_OneParam(FOnItemDragCancelled,const FDragDropEvent &)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemDragCancelled,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1588776"></a>

## ITypedUMGListView::OnItemDragCancelled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 58 · prototype

```
FOnItemDragCancelled & ITypedUMGListView::OnItemDragCancelled() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588777"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 60 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnItemCanAcceptDrop,ItemType,bool)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemCanAcceptDrop,ItemType,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1588778"></a>

## ITypedUMGListView::OnItemCanAcceptDrop

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 61 · prototype

```
FOnItemCanAcceptDrop & ITypedUMGListView::OnItemCanAcceptDrop() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588779"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 64 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnItemIsHoveredChanged,ItemType,bool)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemIsHoveredChanged,ItemType,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1588780"></a>

## ITypedUMGListView::OnItemIsHoveredChanged

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 65 · prototype

```
FOnItemIsHoveredChanged & ITypedUMGListView::OnItemIsHoveredChanged() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588781"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 67 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_OneParam(FOnItemSelectionChanged,NullableItemType)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemSelectionChanged,NullableItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1588782"></a>

## ITypedUMGListView::OnItemSelectionChanged

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 68 · prototype

```
FOnItemSelectionChanged & ITypedUMGListView::OnItemSelectionChanged() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588783"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 70 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnListViewScrolled,float,float)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnListViewScrolled,float,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1588784"></a>

## ITypedUMGListView::OnListViewScrolled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 71 · prototype

```
FOnListViewScrolled & ITypedUMGListView::OnListViewScrolled() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588785"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 73 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE(FOnFinishedScrolling)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFinishedScrolling). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588786"></a>

## ITypedUMGListView::OnFinishedScrolling

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 74 · prototype

```
FOnFinishedScrolling & ITypedUMGListView::OnFinishedScrolling() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588787"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 76 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE(FOnTouchStart)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTouchStart). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588788"></a>

## ITypedUMGListView::OnTouchStart

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 77 · prototype

```
FOnTouchStart & ITypedUMGListView::OnTouchStart() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588789"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 79 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE(FOnTouchMove)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTouchMove). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588790"></a>

## ITypedUMGListView::OnTouchMove

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 80 · prototype

```
FOnTouchMove & ITypedUMGListView::OnTouchMove() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588791"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 82 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE(FOnTouchEnd)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTouchEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1588792"></a>

## ITypedUMGListView::OnTouchEnd

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 83 · prototype

```
FOnTouchEnd & ITypedUMGListView::OnTouchEnd() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588793"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 85 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnItemScrolledIntoView,ItemType,UUserWidget &)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemScrolledIntoView,ItemType,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1588794"></a>

## ITypedUMGListView::OnItemScrolledIntoView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 86 · prototype

```
FOnItemScrolledIntoView & ITypedUMGListView::OnItemScrolledIntoView() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588795"></a>

## ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 88 · prototype

```
ITypedUMGListView::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnItemExpansionChanged,ItemType,bool)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnItemExpansionChanged,ItemType,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1588796"></a>

## ITypedUMGListView::OnItemExpansionChanged

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 89 · prototype

```
FOnItemExpansionChanged & ITypedUMGListView::OnItemExpansionChanged() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588797"></a>

## ITypedUMGListView::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 91 · prototype

```
ITypedUMGListView::DECLARE_DELEGATE_RetVal_OneParam(TSubclassOf<UUserWidget>,FOnGetEntryClassForItem,ItemType)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (TSubclassOf<UUserWidget>,FOnGetEntryClassForItem,ItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1588798"></a>

## ITypedUMGListView::OnGetEntryClassForItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 92 · prototype

```
FOnGetEntryClassForItem & ITypedUMGListView::OnGetEntryClassForItem() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588799"></a>

## ITypedUMGListView::GetDefaultEntryClass

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 94 · prototype

```
TSubclassOf<UUserWidget> ITypedUMGListView::GetDefaultEntryClass() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588800"></a>

## ITypedUMGListView::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 96 · prototype

```
ITypedUMGListView::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsItemSelectableOrNavigable,ItemType)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsItemSelectableOrNavigable,ItemType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1588801"></a>

## ITypedUMGListView::OnIsItemSelectableOrNavigable

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 97 · prototype

```
FOnIsItemSelectableOrNavigable & ITypedUMGListView::OnIsItemSelectableOrNavigable() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588802"></a>

## ITypedUMGListView::GetMyListView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 100 · prototype

```
SListView<ItemType> * ITypedUMGListView::GetMyListView() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588803"></a>

## ITypedUMGListView::GetOwningUserIndex

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 101 · prototype

```
uint32 ITypedUMGListView::GetOwningUserIndex() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588804"></a>

## ITypedUMGListView::IsDesignerPreview

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 102 · prototype

```
bool ITypedUMGListView::IsDesignerPreview() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588805"></a>

## ITypedUMGListView::GetDesiredEntryClassForItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 110 · function

```
TSubclassOf<UUserWidget> ITypedUMGListView::GetDesiredEntryClassForItem(ItemType Item) const
```

AST · строки 110–123

```
113 Если (!IsDesignerPreview())
115   Объявляет — TSubclassOf<UUserWidget> CustomClass = OnGetEntryClassForItem().IsBound() ? OnGetEntryClassForItem().Execute(Item) : nullptr;
116   Если (CustomClass)
118     Возвращает CustomClass
122 Возвращает GetDefaultEntryClass()
```

<a id="sym-1588806"></a>

## ITypedUMGListView::GetSelectedItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 129 · function

```
NullableItemType ITypedUMGListView::GetSelectedItem() const
```

AST · строки 129–140

```
131 Если (SListView<ItemType>* MyListView = GetMyListView())
133   Объявляет — TArray<ItemType> SelectedItems = MyListView->GetSelectedItems();
134   Если (SelectedItems.Num() > 0)
136     Возвращает SelectedItems[0]
139 Возвращает TListTypeTraits<ItemType>::MakeNullPtr()
```

<a id="sym-1588807"></a>

## ITypedUMGListView::ItemFromEntryWidget

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 142 · function

```
const TObjectPtrWrapTypeOf<ItemType> * ITypedUMGListView::ItemFromEntryWidget(const UUserWidget & EntryWidget) const
```

AST · строки 142–154

```
144 Объявляет — SListView<ItemType>* MyListView = GetMyListView();
145 Если (ensure(EntryWidget.Implements<UUserListEntry>()) && MyListView)
147   Объявляет — TSharedPtr<SObjectTableRow<ItemType>> ObjectTableRow = StaticCastSharedPtr<SObjectTableRow<ItemType>>(EntryWidget.GetCachedWidget());
148   Если (ObjectTableRow.IsValid())
150     Возвращает MyListView->ItemFromWidget(ObjectTableRow.Get())
153 Возвращает nullptr
```

<a id="sym-1588808"></a>

## ITypedUMGListView::GetEntryWidgetFromItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 157 · function

```
RowWidgetT * ITypedUMGListView::GetEntryWidgetFromItem(const ItemType & Item) const
```

AST · строки 157–165

```
159 Объявляет — TSharedPtr<SObjectTableRow<ItemType>> ObjectRow = GetObjectRowFromItem(Item);
160 Если (ObjectRow.IsValid())
162   Возвращает Cast<RowWidgetT>(ObjectRow->GetWidgetObject())
164 Возвращает nullptr
```

<a id="sym-1588809"></a>

## ITypedUMGListView::GetIndexInList

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 167 · function

```
int32 ITypedUMGListView::GetIndexInList(const ItemType & Item) const
```

AST · строки 167–177

```
169 Если (SListView<ItemType>* MyListView = GetMyListView())
171   Если (TSharedPtr<ITableRow> RowWidget = MyListView->WidgetFromItem(Item))
173     Возвращает RowWidget->GetIndexInList()
176 Возвращает INDEX_NONE
```

<a id="sym-1588810"></a>

## ITypedUMGListView::GetSelectedItems

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 179 · function

```
int32 ITypedUMGListView::GetSelectedItems(TArray<ItemType> & OutSelectedItems) const
```

AST · строки 179–183

```
181 Объявляет — SListView<ItemType>* MyListView = GetMyListView();
182 Возвращает MyListView ? MyListView->GetSelectedItems(OutSelectedItems) : 0
```

<a id="sym-1588811"></a>

## ITypedUMGListView::GetNumItemsSelected

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 185 · function

```
int32 ITypedUMGListView::GetNumItemsSelected() const
```

AST · строки 185–189

```
187 Объявляет — SListView<ItemType>* MyListView = GetMyListView();
188 Возвращает MyListView ? MyListView->GetNumItemsSelected() : 0
```

<a id="sym-1588812"></a>

## ITypedUMGListView::SetSelectedItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 191 · function

```
void ITypedUMGListView::SetSelectedItem(const ItemType & SoleSelectedItem,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

AST · строки 191–197

```
193 Если (SListView<ItemType>* MyListView = GetMyListView())
195   Вызывает MyListView->SetSelection(SoleSelectedItem, SelectInfo)
```

<a id="sym-1588813"></a>

## ITypedUMGListView::SetItemSelection

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 199 · function

```
void ITypedUMGListView::SetItemSelection(const ItemType & Item,bool bIsSelected,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

AST · строки 199–205

```
201 Если (SListView<ItemType>* MyListView = GetMyListView())
203   Вызывает MyListView->SetItemSelection(Item, bIsSelected, SelectInfo)
```

<a id="sym-1588814"></a>

## ITypedUMGListView::ClearSelection

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 207 · function

```
void ITypedUMGListView::ClearSelection()
```

AST · строки 207–213

```
209 Если (SListView<ItemType>* MyListView = GetMyListView())
211   Вызывает MyListView->ClearSelection()
```

<a id="sym-1588815"></a>

## ITypedUMGListView::IsItemVisible

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 215 · function

```
bool ITypedUMGListView::IsItemVisible(const ItemType & Item) const
```

AST · строки 215–219

```
217 Объявляет — SListView<ItemType>* MyListView = GetMyListView();
218 Возвращает MyListView ? MyListView->IsItemVisible(Item) : false
```

<a id="sym-1588816"></a>

## ITypedUMGListView::IsItemSelected

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 221 · function

```
bool ITypedUMGListView::IsItemSelected(const ItemType & Item) const
```

AST · строки 221–225

```
223 Объявляет — SListView<ItemType>* MyListView = GetMyListView();
224 Возвращает MyListView ? MyListView->IsItemSelected(Item) : false
```

<a id="sym-1588817"></a>

## ITypedUMGListView::RequestNavigateToItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 227 · function

```
void ITypedUMGListView::RequestNavigateToItem(const ItemType & Item)
```

AST · строки 227–233

```
229 Если (SListView<ItemType>* MyListView = GetMyListView())
231   Вызывает MyListView->RequestNavigateToItem(Item, GetOwningUserIndex())
```

<a id="sym-1588818"></a>

## ITypedUMGListView::RequestScrollItemIntoView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 235 · function

```
void ITypedUMGListView::RequestScrollItemIntoView(const ItemType & Item)
```

AST · строки 235–241

```
237 Если (SListView<ItemType>* MyListView = GetMyListView())
239   Вызывает MyListView->RequestScrollIntoView(Item, GetOwningUserIndex())
```

<a id="sym-1588819"></a>

## ITypedUMGListView::CancelScrollIntoView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 243 · function

```
void ITypedUMGListView::CancelScrollIntoView()
```

AST · строки 243–249

```
245 Если (SListView<ItemType>* MyListView = GetMyListView())
247   Вызывает MyListView->CancelScrollIntoView()
```

<a id="sym-1588820"></a>

## ITypedUMGListView::ConstructListView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 278 · function

```
TSharedRef<ListViewT<ItemType>> ITypedUMGListView::ConstructListView(UListViewBaseT * Implementer,const TArray<ItemType> & ListItems,const FListViewConstructArgs & Args=FListViewConstructArgs ())
```

AST · строки 278–316

```
282 Операция — static_assert(TIsDerivedFrom<ListViewT<ItemType>, SListView<ItemType>>::IsDerived, "ConstructListView can only construct instances of SListView classes");
283 Объявляет — TSharedRef<ListViewT<ItemType>> ListView = SNew(ListViewT<ItemType>) .HandleGamepadEvents(true) .ListItemsSource(&ListItems) .IsFocusable(Args.bAllowFocus) .ClearSelectionOnClick(Args.bClearSelectionOnClick) .ConsumeMouseWheel(Args.ConsumeMouseWheel) .SelectionMode(Args.SelectionMode) .ReturnFocusToSelection(Args.bReturnFocusToSelection) .EnableProximateEntryNavigation(Args.bEnableProximateEntryNavigation) .ClearScrollVelocityOnSelection(Args.bClearScrollVelocityOnSelection) .Orientation(Args.Orientation) .ScrollIntoViewAlignment(Args.ScrollIntoViewAlignment) .bEnableShadowBoxStyle(Args.bEnableShadowBoxStyle) .ListViewStyle(Args.ListViewStyle) .ShadowBoxStyle(Args.ShadowBoxStyle) .ScrollBarStyle(Args.ScrollBarStyle) .ScrollBarPadding(Args.ScrollBarPadding) .PreventThrottling(Args.bPreventThrottling) .OnGenerateRow_UObject(Implementer, &UListViewBaseT::HandleGenerateRow) .OnSelectionChanged_UObject(Implementer, &UListViewBaseT::HandleSelectionChanged) .OnIsSelectableOrNavigable_UObject(Implementer, &UListViewBaseT::HandleIsSelectableOrNavigable) .OnRowReleased_UObject(Implementer, &UListViewBaseT::HandleRowReleased) .OnItemScrolledIntoView_UObject(Implementer, &UListViewBaseT::HandleItemScrolledIntoView) .OnListViewScrolled_UObject(Implementer, &UListViewBaseT::HandleListViewScrolled) .OnFinishedScrolling_UObject(Implementer, &UListViewBaseT::HandleFinishedScrolling) .OnTouchStart_UObject(Implementer, &UListViewBaseT::HandleTouchStart) .OnTouchMove_UObject(Implementer, &UListViewBaseT::HandleTouchMove) .OnTouchEnd_UObject(Implementer, &UListViewBaseT::HandleTouchEnd) .OnMouseButtonClick_UObject(Implementer, &UListViewBaseT::HandleItemClicked) .OnMouseButtonDoubleClick_UObject(Implementer, &UListViewBaseT::HandleItemDoubleClicked);
313 Вызывает ListView->BindToRefreshRow(TSlateDelegates< ItemType >::FOnRefreshRow::CreateUObject(Implementer, &UListViewBaseT::HandleRefreshRow))
315 Возвращает ListView
```

<a id="sym-1588821"></a>

## ITypedUMGListView::ConstructTileView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 329 · function

```
TSharedRef<TileViewT<ItemType>> ITypedUMGListView::ConstructTileView(UListViewBaseT * Implementer,const TArray<ItemType> & ListItems,const FTileViewConstructArgs & Args=FTileViewConstructArgs ())
```

AST · строки 329–364

```
333 Операция — static_assert(TIsDerivedFrom<TileViewT<ItemType>, STileView<ItemType>>::IsDerived, "ConstructTileView can only construct instances of STileView classes");
334 Объявляет — TSharedRef<TileViewT<ItemType>> TileView = SNew(TileViewT<ItemType>) .HandleGamepadEvents(true) .ListItemsSource(&ListItems) .IsFocusable(Args.bAllowFocus) .ClearSelectionOnClick(Args.bClearSelectionOnClick) .WrapHorizontalNavigation(Args.bWrapDirectionalNavigation) .ConsumeMouseWheel(Args.ConsumeMouseWheel) .SelectionMode(Args.SelectionMode) .EnableProximateEntryNavigation(Args.bEnableProximateEntryNavigation) .ItemHeight(Args.EntryHeight) .ItemWidth(Args.EntryWidth) .ItemAlignment(Args.TileAlignment) .Orientation(Args.Orientation) .ScrollBarStyle(Args.ScrollBarStyle) .ScrollbarDisabledVisibility(Args.ScrollbarDisabledVisibility) .OnGenerateTile_UObject(Implementer, &UListViewBaseT::HandleGenerateRow) .OnTileReleased_UObject(Implementer, &UListViewBaseT::HandleRowReleased) .OnSelectionChanged_UObject(Implementer, &UListViewBaseT::HandleSelectionChanged) .OnIsSelectableOrNavigable_UObject(Implementer, &UListViewBaseT::HandleIsSelectableOrNavigable) .OnItemScrolledIntoView_UObject(Implementer, &UListViewBaseT::HandleItemScrolledIntoView) .OnTileViewScrolled_UObject(Implementer, &UListViewBaseT::HandleListViewScrolled) .OnFinishedScrolling_UObject(Implementer, &UListViewBaseT::HandleFinishedScrolling) .OnTouchStart_UObject(Implementer, &UListViewBaseT::HandleTouchStart) .OnTouchMove_UObject(Implementer, &UListViewBaseT::HandleTouchMove) .OnTouchEnd_UObject(Implementer, &UListViewBaseT::HandleTouchEnd) .OnMouseButtonClick_UObject(Implementer, &UListViewBaseT::HandleItemClicked) .OnMouseButtonDoubleClick_UObject(Implementer, &UListViewBaseT::HandleItemDoubleClicked);
361 Вызывает TileView->BindToRefreshRow(TSlateDelegates< ItemType >::FOnRefreshRow::CreateUObject(Implementer, &UListViewBaseT::HandleRefreshRow))
363 Возвращает TileView
```

<a id="sym-1588822"></a>

## ITypedUMGListView::ConstructTreeView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 377 · function

```
TSharedRef<TreeViewT<ItemType>> ITypedUMGListView::ConstructTreeView(UListViewBaseT * Implementer,const TArray<ItemType> & ListItems,const FTreeViewConstructArgs & Args=FTreeViewConstructArgs ())
```

AST · строки 377–408

```
381 Операция — static_assert(TIsDerivedFrom<TreeViewT<ItemType>, STreeView<ItemType>>::IsDerived, "ConstructTreeView can only construct instances of STreeView classes");
382 Объявляет — TSharedRef<TreeViewT<ItemType>> TreeView = SNew(TreeViewT<ItemType>) .HandleGamepadEvents(true) .TreeItemsSource(&ListItems) .ClearSelectionOnClick(Args.bClearSelectionOnClick) .ConsumeMouseWheel(Args.ConsumeMouseWheel) .SelectionMode(Args.SelectionMode) .ReturnFocusToSelection(Args.bReturnFocusToSelection) .TreeViewStyle(Args.TreeViewStyle) .ScrollBarStyle(Args.ScrollBarStyle) .OnGenerateRow_UObject(Implementer, &UListViewBaseT::HandleGenerateRow) .OnSelectionChanged_UObject(Implementer, &UListViewBaseT::HandleSelectionChanged) .OnIsSelectableOrNavigable_UObject(Implementer, &UListViewBaseT::HandleIsSelectableOrNavigable) .OnRowReleased_UObject(Implementer, &UListViewBaseT::HandleRowReleased) .OnItemScrolledIntoView_UObject(Implementer, &UListViewBaseT::HandleItemScrolledIntoView) .OnTreeViewScrolled_UObject(Implementer, &UListViewBaseT::HandleListViewScrolled) .OnFinishedScrolling_UObject(Implementer, &UListViewBaseT::HandleFinishedScrolling) .OnTouchStart_UObject(Implementer, &UListViewBaseT::HandleTouchStart) .OnTouchMove_UObject(Implementer, &UListViewBaseT::HandleTouchMove) .OnTouchEnd_UObject(Implementer, &UListViewBaseT::HandleTouchEnd) .OnMouseButtonClick_UObject(Implementer, &UListViewBaseT::HandleItemClicked) .OnMouseButtonDoubleClick_UObject(Implementer, &UListViewBaseT::HandleItemDoubleClicked) .OnGetChildren_UObject(Implementer, &UListViewBaseT::HandleGetChildren) .OnExpansionChanged_UObject(Implementer, &UListViewBaseT::HandleExpansionChanged);
405 Вызывает TreeView->BindToRefreshRow(TSlateDelegates< ItemType >::FOnRefreshRow::CreateUObject(Implementer, &UListViewBaseT::HandleRefreshRow))
407 Возвращает TreeView
```

<a id="sym-1588823"></a>

## ITypedUMGListView::GetObjectRowFromItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 413 · function

```
TSharedPtr<ObjectRowT<ItemType>> ITypedUMGListView::GetObjectRowFromItem(const ItemType & Item) const
```

AST · строки 413–423

```
415 Операция — static_assert(TIsDerivedFrom<ObjectRowT<ItemType>, SObjectTableRow<ItemType>>::IsDerived, "All UMG table rows must be or derive from SObjectTableRow.");
417 Если (SListView<ItemType>* MyListView = GetMyListView())
419   Объявляет — TSharedPtr<ITableRow> RowWidget = MyListView->WidgetFromItem(Item);
420   Возвращает StaticCastSharedPtr<ObjectRowT<ItemType>>(RowWidget)
422 Возвращает nullptr
```

<a id="sym-1588824"></a>

## ITypedUMGListView::OnGenerateEntryWidgetInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 429 · prototype

```
UUserWidget & ITypedUMGListView::OnGenerateEntryWidgetInternal(ItemType Item,TSubclassOf<UUserWidget> DesiredEntryClass,const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1588825"></a>

## ITypedUMGListView::GetDesiredEntryPadding

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 432 · function

```
FMargin ITypedUMGListView::GetDesiredEntryPadding(ItemType Item) const
```

Возвращает результат FMargin с аргументами 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает FMargin(0.f)
```

<a id="sym-1588826"></a>

## ITypedUMGListView::OnGetChildrenInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 435 · function

```
void ITypedUMGListView::OnGetChildrenInternal(ItemType Item,TArray<ItemType> & OutChildren) const
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-1588827"></a>

## ITypedUMGListView::OnItemClickedInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 438 · function

```
void ITypedUMGListView::OnItemClickedInternal(ItemType Item)
```

AST · строки 438–438

```
438 Пустое тело функции.
```

<a id="sym-1588828"></a>

## ITypedUMGListView::OnItemDoubleClickedInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 439 · function

```
void ITypedUMGListView::OnItemDoubleClickedInternal(ItemType Item)
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-1588829"></a>

## ITypedUMGListView::OnSelectionChangedInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 440 · function

```
void ITypedUMGListView::OnSelectionChangedInternal(NullableItemType FirstSelectedItem)
```

AST · строки 440–440

```
440 Пустое тело функции.
```

<a id="sym-1588830"></a>

## ITypedUMGListView::OnIsSelectableOrNavigableInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 441 · function

```
bool ITypedUMGListView::OnIsSelectableOrNavigableInternal(ItemType FirstSelectedItem)
```

AST · строки 441–441

```
441 Возвращает OnIsItemSelectableOrNavigable().IsBound() ? OnIsItemSelectableOrNavigable().Execute(FirstSelectedItem) : true
```

<a id="sym-1588831"></a>

## ITypedUMGListView::OnItemScrolledIntoViewInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 442 · function

```
void ITypedUMGListView::OnItemScrolledIntoViewInternal(ItemType Item,UUserWidget & EntryWidget)
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1588832"></a>

## ITypedUMGListView::OnListViewScrolledInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 443 · function

```
void ITypedUMGListView::OnListViewScrolledInternal(float ItemOffset,float DistanceRemaining)
```

AST · строки 443–443

```
443 Пустое тело функции.
```

<a id="sym-1588833"></a>

## ITypedUMGListView::OnListViewFinishedScrollingInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 444 · function

```
void ITypedUMGListView::OnListViewFinishedScrollingInternal()
```

AST · строки 444–444

```
444 Пустое тело функции.
```

<a id="sym-1588834"></a>

## ITypedUMGListView::OnListViewTouchStartInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 445 · function

```
void ITypedUMGListView::OnListViewTouchStartInternal()
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-1588835"></a>

## ITypedUMGListView::OnListViewTouchMoveInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 446 · function

```
void ITypedUMGListView::OnListViewTouchMoveInternal()
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-1588836"></a>

## ITypedUMGListView::OnListViewTouchEndInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 447 · function

```
void ITypedUMGListView::OnListViewTouchEndInternal()
```

AST · строки 447–447

```
447 Пустое тело функции.
```

<a id="sym-1588837"></a>

## ITypedUMGListView::OnItemExpansionChangedInternal

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 448 · function

```
void ITypedUMGListView::OnItemExpansionChangedInternal(ItemType Item,bool bIsExpanded)
```

AST · строки 448–448

```
448 Пустое тело функции.
```

<a id="sym-1588838"></a>

## ITypedUMGListView::HandleGenerateRow

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 451 · function

```
TSharedRef<ITableRow> ITypedUMGListView::HandleGenerateRow(ItemType Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 451–464

```
453 Объявляет — TSubclassOf<UUserWidget> DesiredEntryClass = GetDesiredEntryClassForItem(Item);
455 Объявляет — UUserWidget& EntryWidget = OnGenerateEntryWidgetInternal(Item, DesiredEntryClass, OwnerTable);
458 Объявляет — const FMargin DefaultPadding = EntryWidget.GetClass()->GetDefaultObject<UUserWidget>()->GetPadding();
459 Вызывает EntryWidget.SetPadding(DefaultPadding + GetDesiredEntryPadding(Item))
461 Объявляет — TSharedPtr<SWidget> CachedWidget = EntryWidget.GetCachedWidget();
462 Вызывает CachedWidget->SetCanTick(true)
463 Возвращает StaticCastSharedPtr<SObjectTableRow<ItemType>>(CachedWidget).ToSharedRef()
```

<a id="sym-1588839"></a>

## ITypedUMGListView::HandleRefreshRow

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 466 · function

```
void ITypedUMGListView::HandleRefreshRow(ItemType Item)
```

AST · строки 466–474

```
468 Объявляет — UUserWidget* RowWidget = GetEntryWidgetFromItem(Item);
469 Если (RowWidget)
471   Объявляет — const FMargin DefaultPadding = RowWidget->GetClass()->GetDefaultObject<UUserWidget>()->GetPadding();
472   Вызывает RowWidget->SetPadding(DefaultPadding + GetDesiredEntryPadding(Item))
```

<a id="sym-1588840"></a>

## ITypedUMGListView::HandleItemClicked

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 476 · function

```
void ITypedUMGListView::HandleItemClicked(ItemType Item)
```

AST · строки 476–480

```
478 Вызывает OnItemClickedInternal(Item)
479 Вызывает OnItemClicked().Broadcast(Item)
```

<a id="sym-1588841"></a>

## ITypedUMGListView::HandleItemDoubleClicked

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 482 · function

```
void ITypedUMGListView::HandleItemDoubleClicked(ItemType Item)
```

AST · строки 482–486

```
484 Вызывает OnItemDoubleClickedInternal(Item)
485 Вызывает OnItemDoubleClicked().Broadcast(Item)
```

<a id="sym-1588842"></a>

## ITypedUMGListView::HandleSelectionChanged

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 488 · function

```
void ITypedUMGListView::HandleSelectionChanged(NullableItemType Item,ESelectInfo::Type SelectInfo)
```

AST · строки 488–494

```
492 Вызывает OnSelectionChangedInternal(Item)
493 Вызывает OnItemSelectionChanged().Broadcast(Item)
```

<a id="sym-1588843"></a>

## ITypedUMGListView::HandleIsSelectableOrNavigable

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 496 · function

```
bool ITypedUMGListView::HandleIsSelectableOrNavigable(ItemType Item)
```

Возвращает результат OnIsSelectableOrNavigableInternal с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает OnIsSelectableOrNavigableInternal(Item)
```

<a id="sym-1588844"></a>

## ITypedUMGListView::HandleListViewScrolled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 501 · function

```
void ITypedUMGListView::HandleListViewScrolled(double OffsetInItems)
```

AST · строки 501–509

```
503 Если (SListView<ItemType>* MyListView = GetMyListView())
505   Объявляет — const FVector2f DistanceRemaining = UE::Slate::CastToVector2f(MyListView->GetScrollDistanceRemaining());
506   Вызывает OnListViewScrolledInternal(static_cast<float>(OffsetInItems), DistanceRemaining.Y)
507   Вызывает OnListViewScrolled().Broadcast(static_cast<float>(OffsetInItems), DistanceRemaining.Y)
```

<a id="sym-1588845"></a>

## ITypedUMGListView::HandleFinishedScrolling

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 511 · function

```
void ITypedUMGListView::HandleFinishedScrolling()
```

AST · строки 511–515

```
513 Вызывает OnListViewFinishedScrollingInternal()
514 Вызывает OnFinishedScrolling().Broadcast()
```

<a id="sym-1588846"></a>

## ITypedUMGListView::HandleTouchStart

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 517 · function

```
void ITypedUMGListView::HandleTouchStart()
```

AST · строки 517–521

```
519 Вызывает OnListViewTouchStartInternal()
520 Вызывает OnTouchStart().Broadcast()
```

<a id="sym-1588847"></a>

## ITypedUMGListView::HandleTouchMove

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 523 · function

```
void ITypedUMGListView::HandleTouchMove()
```

AST · строки 523–527

```
525 Вызывает OnListViewTouchMoveInternal()
526 Вызывает OnTouchMove().Broadcast()
```

<a id="sym-1588848"></a>

## ITypedUMGListView::HandleTouchEnd

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 529 · function

```
void ITypedUMGListView::HandleTouchEnd()
```

AST · строки 529–533

```
531 Вызывает OnListViewTouchEndInternal()
532 Вызывает OnTouchEnd().Broadcast()
```

<a id="sym-1588849"></a>

## ITypedUMGListView::HandleItemScrolledIntoView

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 535 · function

```
void ITypedUMGListView::HandleItemScrolledIntoView(ItemType Item,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 535–543

```
537 Объявляет — UUserWidget* RowWidget = GetEntryWidgetFromItem(Item);
538 Если (ensure(RowWidget))
540   Вызывает OnItemScrolledIntoViewInternal(Item, *RowWidget)
541   Вызывает OnItemScrolledIntoView().Broadcast(Item, *RowWidget)
```

<a id="sym-1588850"></a>

## ITypedUMGListView::HandleExpansionChanged

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 545 · function

```
void ITypedUMGListView::HandleExpansionChanged(ItemType Item,bool bIsExpanded)
```

AST · строки 545–556

```
548 Объявляет — auto ObjectRow = GetObjectRowFromItem(Item);
549 Если (ObjectRow.IsValid())
551   Вызывает ObjectRow->NotifyItemExpansionChanged(bIsExpanded)
554 Вызывает OnItemExpansionChangedInternal(Item, bIsExpanded)
555 Вызывает OnItemExpansionChanged().Broadcast(Item, bIsExpanded)
```

<a id="sym-1588851"></a>

## ITypedUMGListView::HandleGetChildren

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 558 · function

```
void ITypedUMGListView::HandleGetChildren(ItemType Item,TArray<ItemType> & OutChildren) const
```

Передаёт управление OnGetChildrenInternal с аргументами Item, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает OnGetChildrenInternal(Item, OutChildren)
```

<a id="sym-1588852"></a>

## UListViewBase::UListViewBase

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 592 · prototype

```
UListViewBase::UListViewBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585304)

<a id="sym-1588853"></a>

## UListViewBase::GetPaletteCategory

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 595 · prototype

```
const FText UListViewBase::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585305)

<a id="sym-1588854"></a>

## UListViewBase::ValidateCompiledDefaults

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 596 · prototype

```
void UListViewBase::ValidateCompiledDefaults(IWidgetCompilerLog & CompileLog) const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585306)

<a id="sym-1588855"></a>

## UListViewBase::GetEntryWidgetClass

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 599 · function

```
TSubclassOf<UUserWidget> UListViewBase::GetEntryWidgetClass() const
```

AST · строки 599–599

```
599 Возвращает EntryWidgetClass
```

<a id="sym-1588856"></a>

## UListViewBase::GetDisplayedEntryWidgets

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 603 · prototype

```
const TArray<UUserWidget * > & UListViewBase::GetDisplayedEntryWidgets() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585321)

Комментарий исходника

```
Gets all of the list entry widgets currently being displayed by the list
```

<a id="sym-1588857"></a>

## UListViewBase::GetScrollOffset

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 607 · prototype

```
float UListViewBase::GetScrollOffset() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585322)

Комментарий исходника

```
Get the scroll offset of this view (in items)
```

<a id="sym-1588858"></a>

## UListViewBase::GetListObjectFromEntry

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 610 · function

```
UObject * UListViewBase::GetListObjectFromEntry(UUserWidget & EntryWidget)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 610–610

```
610 Возвращает nullptr
```

<a id="sym-1588859"></a>

## UListViewBase::GetIsDraggingListItem

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 614 · function

```
bool UListViewBase::GetIsDraggingListItem() const
```

AST · строки 614–614

```
614 Возвращает bIsDragging
```

<a id="sym-1588860"></a>

## UListViewBase::RegenerateAllEntries

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 621 · prototype

```
void UListViewBase::RegenerateAllEntries()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585307)

Комментарий исходника

```
Full regeneration of all entries in the list. Note that the entry UWidget instances will not be destroyed, but they will be released and re-generated.
In other words, entry widgets will not receive Destruct/Construct events. They will receive OnEntryReleased and IUserObjectListEntry implementations will receive OnListItemObjectSet.
```

<a id="sym-1588861"></a>

## UListViewBase::ScrollToTop

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 625 · prototype

```
void UListViewBase::ScrollToTop()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585308)

Комментарий исходника

```
Scroll the entire list up to the first item
```

<a id="sym-1588862"></a>

## UListViewBase::ScrollToBottom

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 629 · prototype

```
void UListViewBase::ScrollToBottom()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585309)

Комментарий исходника

```
Scroll the entire list down to the bottom-most item
```

<a id="sym-1588863"></a>

## UListViewBase::SetScrollOffset

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 633 · prototype

```
void UListViewBase::SetScrollOffset(const float InScrollOffset)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585310)

Комментарий исходника

```
Set the scroll offset of this view (in items)
```

<a id="sym-1588864"></a>

## UListViewBase::EndInertialScrolling

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 637 · prototype

```
void UListViewBase::EndInertialScrolling()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585311)

Комментарий исходника

```
Stops the scroll inertia
```

<a id="sym-1588865"></a>

## UListViewBase::SetWheelScrollMultiplier

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 640 · prototype

```
void UListViewBase::SetWheelScrollMultiplier(float NewWheelScrollMultiplier)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585312)

<a id="sym-1588866"></a>

## UListViewBase::SetScrollbarVisibility

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 643 · prototype

```
void UListViewBase::SetScrollbarVisibility(ESlateVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585313)

<a id="sym-1588867"></a>

## UListViewBase::GetScrollbarVisibility

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 646 · prototype

```
ESlateVisibility UListViewBase::GetScrollbarVisibility() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585314)

<a id="sym-1588868"></a>

## UListViewBase::SetAllowOverScroll

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 649 · prototype

```
void UListViewBase::SetAllowOverScroll(bool NewAllowOverscroll)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585315)

<a id="sym-1588869"></a>

## UListViewBase::GetOverscroll

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 652 · function

```
float UListViewBase::GetOverscroll() const
```

Возвращает результат MyTableViewBase->GetOverscroll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–652

```
652 Возвращает MyTableViewBase->GetOverscroll()
```

<a id="sym-1588870"></a>

## UListViewBase::SetIsPointerScrollingEnabled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 656 · prototype

```
void UListViewBase::SetIsPointerScrollingEnabled(bool bInIsPointerScrollingEnabled)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585316)

Комментарий исходника

```
Enable/Disable the ability of the list to scroll. This should be use as a temporary disable.
```

<a id="sym-1588871"></a>

## UListViewBase::SetIsTouchScrollingEnabled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 660 · prototype

```
void UListViewBase::SetIsTouchScrollingEnabled(bool bInIsTouchScrollingEnabled)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585317)

Комментарий исходника

```
Enables/Disable touch scrolling *
```

<a id="sym-1588872"></a>

## UListViewBase::SetIsGamepadScrollingEnabled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 664 · prototype

```
void UListViewBase::SetIsGamepadScrollingEnabled(bool bInIsGamepadScrollingEnabled)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585318)

Комментарий исходника

```
Enable/Disable the ability of the list to scroll via gamepad.
```

<a id="sym-1588873"></a>

## UListViewBase::CancelListViewDragDrop

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 668 · prototype

```
void UListViewBase::CancelListViewDragDrop()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585319)

Комментарий исходника

```
Cancels the drag drop operation if one is in progress
```

<a id="sym-1588874"></a>

## UListViewBase::CreateDragDropOperation

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 672 · prototype

```
UDragDropOperation * UListViewBase::CreateDragDropOperation(UObject * Item)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585320)

Комментарий исходника

```
Creates the drag drop operation for the list view.
```

<a id="sym-1588875"></a>

## UListViewBase::RequestRefresh

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 684 · prototype

```
void UListViewBase::RequestRefresh()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585327)

Комментарий исходника

```
Sets the list to refresh on the next tick.

Note that refreshing, from a list perspective, is limited to accounting for discrepancies between items and entries.
In other words, it will only release entries that no longer have items and generate entries for new items (or newly visible items).

It does NOT account for changes within existing items - that is up to the item to announce and an entry to listen to as needed.
This can be onerous to set up for simple cases, so it's also reasonable (though not ideal) to call RegenerateAllEntries when changes within N list items need to be reflected.
```

<a id="sym-1588876"></a>

## UListViewBase::DECLARE_EVENT_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 686 · prototype

```
UListViewBase::DECLARE_EVENT_OneParam(UListView,FOnListEntryGenerated,UUserWidget &)
```

Явное объявление · строки 686–686

```
Объявляет событие. Аргументы объявления — (UListView,FOnListEntryGenerated,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1588877"></a>

## UListViewBase::OnEntryWidgetGenerated

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 687 · function

```
FOnListEntryGenerated & UListViewBase::OnEntryWidgetGenerated()
```

Границы Ctags · строки 687–687

```
687 Возвращает OnListEntryGeneratedEvent
```

<a id="sym-1588878"></a>

## UListViewBase::DECLARE_EVENT_OneParam

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 689 · prototype

```
UListViewBase::DECLARE_EVENT_OneParam(UListView,FOnEntryWidgetReleased,UUserWidget &)
```

Явное объявление · строки 689–689

```
Объявляет событие. Аргументы объявления — (UListView,FOnEntryWidgetReleased,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1588879"></a>

## UListViewBase::OnEntryWidgetReleased

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 690 · function

```
FOnEntryWidgetReleased & UListViewBase::OnEntryWidgetReleased()
```

Границы Ctags · строки 690–690

```
690 Возвращает OnEntryWidgetReleasedEvent
```

<a id="sym-1588880"></a>

## UListViewBase::RebuildWidget

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 693 · prototype

```
TSharedRef<SWidget> UListViewBase::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585323)

<a id="sym-1588881"></a>

## UListViewBase::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 694 · prototype

```
void UListViewBase::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585324)

<a id="sym-1588882"></a>

## UListViewBase::SynchronizeProperties

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 695 · prototype

```
void UListViewBase::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585325)

<a id="sym-1588883"></a>

## UListViewBase::RebuildListWidget

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 698 · prototype

```
TSharedRef<STableViewBase> UListViewBase::RebuildListWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585326)

Комментарий исходника

```
Implement in child classes to construct the actual ListView Slate widget
```

<a id="sym-1588884"></a>

## UListViewBase::HandleListEntryHovered

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 701 · function

```
void UListViewBase::HandleListEntryHovered(UUserWidget & EntryWidget)
```

Границы Ctags · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-1588885"></a>

## UListViewBase::HandleListEntryUnhovered

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 702 · function

```
void UListViewBase::HandleListEntryUnhovered(UUserWidget & EntryWidget)
```

Границы Ctags · строки 702–702

```
702 Пустое тело функции.
```

<a id="sym-1588886"></a>

## UListViewBase::HandleListEntryDragDetected

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 703 · function

```
UDragDropOperation * UListViewBase::HandleListEntryDragDetected(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent,UUserWidget & EntryWidget)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 703–703

```
703 Возвращает nullptr
```

<a id="sym-1588887"></a>

## UListViewBase::HandleListEntryCanAcceptDrop

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 704 · function

```
TOptional<EItemDropZone> UListViewBase::HandleListEntryCanAcceptDrop(const FDragDropEvent & DropEvent,EItemDropZone DropZone,UUserWidget & EntryWidget)
```

AST · строки 704–704

```
704 Возвращает NullOpt
```

<a id="sym-1588888"></a>

## UListViewBase::HandleListEntryAcceptDrop

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 705 · function

```
FReply UListViewBase::HandleListEntryAcceptDrop(const FDragDropEvent & DropEvent,EItemDropZone DropZone,UUserWidget & EntryWidget)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–705

```
705 Возвращает FReply::Unhandled()
```

<a id="sym-1588889"></a>

## UListViewBase::HandleListEntryDragEnter

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 706 · function

```
void UListViewBase::HandleListEntryDragEnter(const FDragDropEvent & DropEvent,UUserWidget & EntryWidget)
```

Границы Ctags · строки 706–706

```
706 Пустое тело функции.
```

<a id="sym-1588890"></a>

## UListViewBase::HandleListEntryDragLeave

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 707 · function

```
void UListViewBase::HandleListEntryDragLeave(const FDragDropEvent & DropEvent,UUserWidget & EntryWidget)
```

Границы Ctags · строки 707–707

```
707 Пустое тело функции.
```

<a id="sym-1588891"></a>

## UListViewBase::HandleListEntryDragCancelled

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 708 · function

```
void UListViewBase::HandleListEntryDragCancelled(const FDragDropEvent & DropEvent)
```

Границы Ctags · строки 708–708

```
708 Пустое тело функции.
```

<a id="sym-1588892"></a>

## UListViewBase::FinishGeneratingEntry

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 710 · prototype

```
void UListViewBase::FinishGeneratingEntry(UUserWidget & GeneratedEntry)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585329)

<a id="sym-1588893"></a>

## UListViewBase::NativeOnEntryGenerated

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 715 · function

```
void UListViewBase::NativeOnEntryGenerated(UUserWidget * EntryWidget)
```

Границы Ctags · строки 715–715

```
715 Пустое тело функции.
```

<a id="sym-1588894"></a>

## UListViewBase::NativeOnEntriesGenerated

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 720 · function

```
void UListViewBase::NativeOnEntriesGenerated()
```

Границы Ctags · строки 720–720

```
720 Пустое тело функции.
```

<a id="sym-1588895"></a>

## UListViewBase::__anond86aa4fb0102

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 737 · function

```
UListViewBase::__anond86aa4fb0102(UUserWidget* WidgetObject, TSharedRef<SWidget> Content)
```

Лямбда AST · строки 737–753

```
736 Захват лямбды — [this, &OwnerTable]
738 Возвращает SNew(ObjectTableRowT, OwnerTable, *WidgetObject, this) .bAllowDragging(bAllowDragging) .bAllowDragDrop(bAllowDragDrop) .bAllowKeepPreselectedItems(bAllowKeepPreselectedItems) .OnHovered_UObject(this, &UListViewBase::HandleListEntryHovered) .OnUnhovered_UObject(this, &UListViewBase::HandleListEntryUnhovered) .OnRowDragDetected_UObject(this, &UListViewBase::HandleListEntryDragDetected) .OnRowCanAcceptDrop_UObject(this, &UListViewBase::HandleListEntryCanAcceptDrop) .OnRowAcceptDrop_UObject(this, &UListViewBase::HandleListEntryAcceptDrop) .OnRowDragEnter_UObject(this, &UListViewBase::HandleListEntryDragEnter) .OnRowDragLeave_UObject(this, &UListViewBase::HandleListEntryDragLeave) .OnRowDragCancelled_UObject(this, &UListViewBase::HandleListEntryDragCancelled) [ Content ]
```

<a id="sym-1588896"></a>

## UListViewBase::OnRefreshDesignerItems

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 769 · function

```
void UListViewBase::OnRefreshDesignerItems()
```

AST · строки 769–769

```
769 Пустое тело функции.
```

<a id="sym-1588897"></a>

## UListViewBase::RefreshDesignerItems

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 776 · function

```
void UListViewBase::RefreshDesignerItems(TArray<PlaceholderItemT> & ListItems,TFunctionRef<PlaceholderItemT ()> CreateItemFunc)
```

AST · строки 776–807

```
778 Записывает в bNeedsToCallRefreshDesignerItems значение false
779 Объявляет — bool bRefresh = false;
780 Если (EntryWidgetClass && NumDesignerPreviewEntries > 0 && EntryWidgetClass->ImplementsInterface(UUserListEntry::StaticClass()))
782   Если (ListItems.Num() < NumDesignerPreviewEntries)
784     Цикл с условием — while (ListItems.Num() < NumDesignerPreviewEntries)
786       Вызывает ListItems.Add(CreateItemFunc())
788     Записывает в bRefresh значение true
790   Иначе
790     Если (ListItems.Num() > NumDesignerPreviewEntries)
792       Объявляет — const int32 NumExtras = ListItems.Num() - NumDesignerPreviewEntries;
793       Вызывает ListItems.RemoveAtSwap(ListItems.Num() - (NumExtras + 1), NumExtras)
794       Записывает в bRefresh значение true
797 Иначе
799   Вызывает ListItems.Reset()
800   Записывает в bRefresh значение true
803 Если (bRefresh)
805   Вызывает RequestRefresh()
```

<a id="sym-1588898"></a>

## UListViewBase::HandleRowReleased

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 811 · prototype

```
void UListViewBase::HandleRowReleased(const TSharedRef<ITableRow> & Row)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585328)

Комментарий исходника

```
Expected to be bound to the actual ListView widget created by a child class (automatically taken care of via the construction helpers within ITypedUMGListView)
```

<a id="sym-1588899"></a>

## UListViewBase::NativeOnEntryReleased

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 911 · function

```
void UListViewBase::NativeOnEntryReleased(UUserWidget * EntryWidget)
```

Границы Ctags · строки 911–911

```
911 Пустое тело функции.
```

<a id="sym-1588900"></a>

## UListViewBase::HandleAnnounceGeneratedEntries

Source/Runtime/UMG/Public/Components/ListViewBase.h, строка 915 · prototype

```
void UListViewBase::HandleAnnounceGeneratedEntries()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585331)

<a id="sym-1588901"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMenuOpenChangedEvent,bool,bIsOpen)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMenuOpenChangedEvent,bool,bIsOpen). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588902"></a>

## UMenuAnchor::DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 29 · prototype

```
UMenuAnchor::DECLARE_DYNAMIC_DELEGATE_RetVal(UUserWidget *,FGetUserWidget)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (UUserWidget *,FGetUserWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1588903"></a>

## UMenuAnchor::SetPlacement

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 80 · prototype

```
void UMenuAnchor::SetPlacement(EMenuPlacement InPlacement)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585343)

<a id="sym-1588904"></a>

## UMenuAnchor::GetPlacement

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 82 · prototype

```
EMenuPlacement UMenuAnchor::GetPlacement() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585344)

<a id="sym-1588905"></a>

## UMenuAnchor::FitInWindow

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 85 · prototype

```
void UMenuAnchor::FitInWindow(bool bFit)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585345)

<a id="sym-1588906"></a>

## UMenuAnchor::IsFitInWindow

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 87 · prototype

```
bool UMenuAnchor::IsFitInWindow() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585346)

<a id="sym-1588907"></a>

## UMenuAnchor::IsDeferPaintingAfterWindowContent

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 89 · prototype

```
bool UMenuAnchor::IsDeferPaintingAfterWindowContent() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585347)

<a id="sym-1588908"></a>

## UMenuAnchor::IsUseApplicationMenuStack

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 91 · prototype

```
bool UMenuAnchor::IsUseApplicationMenuStack() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585348)

<a id="sym-1588909"></a>

## UMenuAnchor::IsShowMenuBackground

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 93 · prototype

```
bool UMenuAnchor::IsShowMenuBackground() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585349)

<a id="sym-1588910"></a>

## UMenuAnchor::ToggleOpen

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 103 · prototype

```
void UMenuAnchor::ToggleOpen(bool bFocusOnOpen)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585339)

Комментарий исходника

```
Toggles the menus open state.

@param bFocusOnOpen  Should we focus the popup as soon as it opens?
```

<a id="sym-1588911"></a>

## UMenuAnchor::Open

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 107 · prototype

```
void UMenuAnchor::Open(bool bFocusMenu)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585340)

Комментарий исходника

```
Opens the menu if it is not already open
```

<a id="sym-1588912"></a>

## UMenuAnchor::Close

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 111 · prototype

```
void UMenuAnchor::Close()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585341)

Комментарий исходника

```
Closes the menu if it is currently open.
```

<a id="sym-1588913"></a>

## UMenuAnchor::IsOpen

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 115 · prototype

```
bool UMenuAnchor::IsOpen() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585342)

Комментарий исходника

```
Returns true if the popup is open; false otherwise.
```

<a id="sym-1588914"></a>

## UMenuAnchor::ShouldOpenDueToClick

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 123 · prototype

```
bool UMenuAnchor::ShouldOpenDueToClick() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585353)

Комментарий исходника

```
Returns true if we should open the menu due to a click. Sometimes we should not, if
the same MouseDownEvent that just closed the menu is about to re-open it because it 
happens to land on the button.
```

<a id="sym-1588915"></a>

## UMenuAnchor::GetMenuPosition

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 127 · prototype

```
FVector2D UMenuAnchor::GetMenuPosition() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585354)

Комментарий исходника

```
Returns the current menu position
```

<a id="sym-1588916"></a>

## UMenuAnchor::HasOpenSubMenus

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 131 · prototype

```
bool UMenuAnchor::HasOpenSubMenus() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585355)

Комментарий исходника

```
Returns whether this menu has open submenus
```

<a id="sym-1588917"></a>

## UMenuAnchor::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 133 · prototype

```
void UMenuAnchor::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585333)

<a id="sym-1588918"></a>

## UMenuAnchor::GetPaletteCategory

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 136 · prototype

```
const FText UMenuAnchor::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585356)

<a id="sym-1588919"></a>

## UMenuAnchor::OnSlotAdded

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 142 · prototype

```
void UMenuAnchor::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585335)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1588920"></a>

## UMenuAnchor::OnSlotRemoved

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 143 · prototype

```
void UMenuAnchor::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585336)

<a id="sym-1588921"></a>

## UMenuAnchor::RebuildWidget

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 147 · prototype

```
TSharedRef<SWidget> UMenuAnchor::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585334)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1588922"></a>

## UMenuAnchor::InitShouldDeferPaintingAfterWindowContent

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 151 · prototype

```
void UMenuAnchor::InitShouldDeferPaintingAfterWindowContent(bool InShouldDeferPaintingAfterWindowContent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585350)

Комментарий исходника

```
Initialize ShouldDeferPaintingAfterWindowContent in the constructor before the SWidget is constructed.
```

<a id="sym-1588923"></a>

## UMenuAnchor::InitUseApplicationMenuStack

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 154 · prototype

```
void UMenuAnchor::InitUseApplicationMenuStack(bool InUseApplicationMenuStack)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585351)

Комментарий исходника

```
Initialize UseApplicationMenuStack in the constructor before the SWidget is constructed.
```

<a id="sym-1588924"></a>

## UMenuAnchor::InitShowMenuBackground

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 157 · prototype

```
void UMenuAnchor::InitShowMenuBackground(bool InShowMenuBackground)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585352)

Комментарий исходника

```
Initialize ShowMenuBackground in the constructor before the SWidget is constructed.
```

<a id="sym-1588925"></a>

## UMenuAnchor::HandleGetMenuContent

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 160 · prototype

```
TSharedRef<SWidget> UMenuAnchor::HandleGetMenuContent()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585338)

<a id="sym-1588926"></a>

## UMenuAnchor::HandleMenuOpenChanged

Source/Runtime/UMG/Public/Components/MenuAnchor.h, строка 161 · prototype

```
void UMenuAnchor::HandleMenuOpenChanged(bool bIsOpen)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585337)

<a id="sym-1588927"></a>

## UMouseHoverComponent::GetIsHovered

Source/Runtime/UMG/Public/Components/MouseHoverComponent.h, строка 19 · function

```
bool UMouseHoverComponent::GetIsHovered() const
```

AST · строки 19–19

```
19 Возвращает bIsHovered
```

<a id="sym-1588928"></a>

## UMouseHoverComponent::OnMouseHoverChanged

Source/Runtime/UMG/Public/Components/MouseHoverComponent.h, строка 21 · prototype

```
void UMouseHoverComponent::OnMouseHoverChanged(bool InbIsHovered)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585364)

<a id="sym-1588929"></a>

## UMouseHoverComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Public/Components/MouseHoverComponent.h, строка 28 · prototype

```
TSharedRef<SWidget> UMouseHoverComponent::RebuildWidgetWithContent(const TSharedRef<SWidget> OwnerContent)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585365)

<a id="sym-1588930"></a>

## UMultiLineEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 27 · prototype

```
UMultiLineEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMultiLineEditableTextChangedEvent,const FText &,Text)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMultiLineEditableTextChangedEvent,const FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588931"></a>

## UMultiLineEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 28 · prototype

```
UMultiLineEditableText::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMultiLineEditableTextCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMultiLineEditableTextCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588932"></a>

## UMultiLineEditableText::GetText

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 102 · prototype

```
FText UMultiLineEditableText::GetText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585378)

Комментарий исходника

```
Gets the widget text
@return The widget text
```

<a id="sym-1588933"></a>

## UMultiLineEditableText::SetText

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 109 · prototype

```
void UMultiLineEditableText::SetText(FText InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585379)

Комментарий исходника

```
Directly sets the widget text.
@param InText The text to assign to the widget
```

<a id="sym-1588934"></a>

## UMultiLineEditableText::GetHintText

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 113 · prototype

```
FText UMultiLineEditableText::GetHintText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585381)

Комментарий исходника

```
Returns the Hint text that appears when there is no text in the text box
```

<a id="sym-1588935"></a>

## UMultiLineEditableText::SetHintText

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 120 · prototype

```
void UMultiLineEditableText::SetHintText(FText InHintText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585382)

Комментарий исходника

```
Sets the Hint text that appears when there is no text in the text box 
@param InHintText The text that appears when there is no text in the text box
```

<a id="sym-1588936"></a>

## UMultiLineEditableText::SetSelectAllTextWhenFocused

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 123 · prototype

```
void UMultiLineEditableText::SetSelectAllTextWhenFocused(bool bSelectAllTextWhenFocused)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585383)

Комментарий исходника

```
Set to true to select all text when the user clicks to give focus on the widget
```

<a id="sym-1588937"></a>

## UMultiLineEditableText::GetSelectAllTextWhenFocused

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 126 · prototype

```
bool UMultiLineEditableText::GetSelectAllTextWhenFocused() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585384)

Комментарий исходника

```
Whether to select all text when the user clicks to give focus on the widget
```

<a id="sym-1588938"></a>

## UMultiLineEditableText::SetClearTextSelectionOnFocusLoss

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 129 · prototype

```
void UMultiLineEditableText::SetClearTextSelectionOnFocusLoss(bool bClearTextSelectionOnFocusLoss)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585385)

Комментарий исходника

```
Set to true to clear text selection when focus is lost
```

<a id="sym-1588939"></a>

## UMultiLineEditableText::GetClearTextSelectionOnFocusLoss

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 132 · prototype

```
bool UMultiLineEditableText::GetClearTextSelectionOnFocusLoss() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585386)

Комментарий исходника

```
Whether to clear text selection when focus is lost
```

<a id="sym-1588940"></a>

## UMultiLineEditableText::SetRevertTextOnEscape

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 135 · prototype

```
void UMultiLineEditableText::SetRevertTextOnEscape(bool bRevertTextOnEscape)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585387)

Комментарий исходника

```
Set to true to allow the user to back out of changes when they press the escape key
```

<a id="sym-1588941"></a>

## UMultiLineEditableText::GetRevertTextOnEscape

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 138 · prototype

```
bool UMultiLineEditableText::GetRevertTextOnEscape() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585388)

Комментарий исходника

```
Whether to allow the user to back out of changes when they press the escape key
```

<a id="sym-1588942"></a>

## UMultiLineEditableText::SetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 141 · prototype

```
void UMultiLineEditableText::SetClearKeyboardFocusOnCommit(bool bClearKeyboardFocusOnCommit)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585389)

Комментарий исходника

```
Set to true to clear keyboard focus when pressing enter to commit changes
```

<a id="sym-1588943"></a>

## UMultiLineEditableText::GetClearKeyboardFocusOnCommit

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 144 · prototype

```
bool UMultiLineEditableText::GetClearKeyboardFocusOnCommit() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585390)

Комментарий исходника

```
Whether to clear keyboard focus when pressing enter to commit changes
```

<a id="sym-1588944"></a>

## UMultiLineEditableText::GetIsReadOnly

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 147 · prototype

```
bool UMultiLineEditableText::GetIsReadOnly() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585391)

Комментарий исходника

```
Return true when this text cannot be modified interactively by the user
```

<a id="sym-1588945"></a>

## UMultiLineEditableText::SetIsReadOnly

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 151 · prototype

```
void UMultiLineEditableText::SetIsReadOnly(bool bReadOnly)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585392)

Комментарий исходника

```
Sets the Text as Readonly to prevent it from being modified interactively by the user
```

<a id="sym-1588946"></a>

## UMultiLineEditableText::SetWidgetStyle

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 154 · prototype

```
void UMultiLineEditableText::SetWidgetStyle(const FTextBlockStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585393)

<a id="sym-1588947"></a>

## UMultiLineEditableText::GetFont

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 157 · prototype

```
const FSlateFontInfo & UMultiLineEditableText::GetFont() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585394)

<a id="sym-1588948"></a>

## UMultiLineEditableText::SetFont

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 160 · prototype

```
void UMultiLineEditableText::SetFont(FSlateFontInfo InFontInfo)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585395)

<a id="sym-1588949"></a>

## UMultiLineEditableText::SetFontMaterial

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 163 · prototype

```
void UMultiLineEditableText::SetFontMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585396)

<a id="sym-1588950"></a>

## UMultiLineEditableText::SetFontOutlineMaterial

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 166 · prototype

```
void UMultiLineEditableText::SetFontOutlineMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585397)

<a id="sym-1588951"></a>

## UMultiLineEditableText::SynchronizeProperties

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 169 · prototype

```
void UMultiLineEditableText::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585369)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588952"></a>

## UMultiLineEditableText::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 173 · prototype

```
void UMultiLineEditableText::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585367)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588953"></a>

## UMultiLineEditableText::GetPaletteCategory

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 177 · prototype

```
const FText UMultiLineEditableText::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585400)

<a id="sym-1588954"></a>

## UMultiLineEditableText::OnShapedTextOptionsChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 182 · prototype

```
void UMultiLineEditableText::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585370)

Комментарий исходника

```
~ Begin UTextLayoutWidget Interface
```

<a id="sym-1588955"></a>

## UMultiLineEditableText::OnJustificationChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 183 · prototype

```
void UMultiLineEditableText::OnJustificationChanged(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585371)

<a id="sym-1588956"></a>

## UMultiLineEditableText::OnWrappingPolicyChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 184 · prototype

```
void UMultiLineEditableText::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585372)

<a id="sym-1588957"></a>

## UMultiLineEditableText::OnAutoWrapTextChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 185 · prototype

```
void UMultiLineEditableText::OnAutoWrapTextChanged(bool InAutoWrapText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585373)

<a id="sym-1588958"></a>

## UMultiLineEditableText::OnWrapTextAtChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 186 · prototype

```
void UMultiLineEditableText::OnWrapTextAtChanged(float InWrapTextAt)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585374)

<a id="sym-1588959"></a>

## UMultiLineEditableText::OnLineHeightPercentageChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 187 · prototype

```
void UMultiLineEditableText::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585375)

<a id="sym-1588960"></a>

## UMultiLineEditableText::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 188 · prototype

```
void UMultiLineEditableText::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585376)

<a id="sym-1588961"></a>

## UMultiLineEditableText::OnMarginChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 189 · prototype

```
void UMultiLineEditableText::OnMarginChanged(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585377)

<a id="sym-1588962"></a>

## UMultiLineEditableText::RebuildWidget

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 193 · prototype

```
TSharedRef<SWidget> UMultiLineEditableText::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585368)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588963"></a>

## UMultiLineEditableText::HandleOnTextChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 196 · prototype

```
void UMultiLineEditableText::HandleOnTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585398)

<a id="sym-1588964"></a>

## UMultiLineEditableText::HandleOnTextCommitted

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 197 · prototype

```
void UMultiLineEditableText::HandleOnTextCommitted(const FText & Text,ETextCommit::Type CommitMethod)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585399)

<a id="sym-1588965"></a>

## UMultiLineEditableText::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 202 · prototype

```
UMultiLineEditableText::PROPERTY_BINDING_IMPLEMENTATION(FText,HintText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588966"></a>

## UMultiLineEditableText::SetTextInternal

Source/Runtime/UMG/Public/Components/MultiLineEditableText.h, строка 206 · prototype

```
bool UMultiLineEditableText::SetTextInternal(const FText & InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585380)

Комментарий исходника

```
@return true if the text was changed, or false if identical.
```

<a id="sym-1588967"></a>

## UMultiLineEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 27 · prototype

```
UMultiLineEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMultiLineEditableTextBoxChangedEvent,const FText &,Text)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMultiLineEditableTextBoxChangedEvent,const FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1588968"></a>

## UMultiLineEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 28 · prototype

```
UMultiLineEditableTextBox::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMultiLineEditableTextBoxCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMultiLineEditableTextBoxCommittedEvent,const FText &,Text,ETextCommit::Type,CommitMethod). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1588969"></a>

## UMultiLineEditableTextBox::GetText

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 93 · prototype

```
FText UMultiLineEditableTextBox::GetText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585414)

Комментарий исходника

```
Gets the widget text
@return The widget text
```

<a id="sym-1588970"></a>

## UMultiLineEditableTextBox::SetText

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 101 · prototype

```
void UMultiLineEditableTextBox::SetText(FText InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585415)

Комментарий исходника

```
Directly sets the widget text.
Warning: This will wipe any binding created for the Text property!
@param InText The text to assign to the widget
```

<a id="sym-1588971"></a>

## UMultiLineEditableTextBox::GetHintText

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 105 · prototype

```
FText UMultiLineEditableTextBox::GetHintText() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585417)

Комментарий исходника

```
Returns the Hint text that appears when there is no text in the text box
```

<a id="sym-1588972"></a>

## UMultiLineEditableTextBox::SetHintText

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 112 · prototype

```
void UMultiLineEditableTextBox::SetHintText(FText InHintText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585418)

Комментарий исходника

```
Sets the Hint text that appears when there is no text in the text box
@param InHintText The text that appears when there is no text in the text box
```

<a id="sym-1588973"></a>

## UMultiLineEditableTextBox::SetError

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 115 · prototype

```
void UMultiLineEditableTextBox::SetError(FText InError)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585419)

<a id="sym-1588974"></a>

## UMultiLineEditableTextBox::GetIsReadOnly

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 118 · prototype

```
bool UMultiLineEditableTextBox::GetIsReadOnly() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585420)

Комментарий исходника

```
Return true when this text cannot be modified interactively by the user
```

<a id="sym-1588975"></a>

## UMultiLineEditableTextBox::SetIsReadOnly

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 122 · prototype

```
void UMultiLineEditableTextBox::SetIsReadOnly(bool bReadOnly)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585421)

Комментарий исходника

```
Sets the Text as Readonly to prevent it from being modified interactively by the user
```

<a id="sym-1588976"></a>

## UMultiLineEditableTextBox::SetTextStyle

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 125 · prototype

```
void UMultiLineEditableTextBox::SetTextStyle(const FTextBlockStyle & InTextStyle)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585422)

<a id="sym-1588977"></a>

## UMultiLineEditableTextBox::SetForegroundColor

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 128 · prototype

```
void UMultiLineEditableTextBox::SetForegroundColor(FLinearColor color)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585423)

<a id="sym-1588978"></a>

## UMultiLineEditableTextBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 136 · prototype

```
void UMultiLineEditableTextBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585405)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588979"></a>

## UMultiLineEditableTextBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 140 · prototype

```
void UMultiLineEditableTextBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585403)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1588980"></a>

## UMultiLineEditableTextBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 144 · prototype

```
const FText UMultiLineEditableTextBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585426)

<a id="sym-1588981"></a>

## UMultiLineEditableTextBox::Serialize

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 146 · prototype

```
void UMultiLineEditableTextBox::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585402)

<a id="sym-1588982"></a>

## UMultiLineEditableTextBox::OnShapedTextOptionsChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 150 · prototype

```
void UMultiLineEditableTextBox::OnShapedTextOptionsChanged(FShapedTextOptions InShapedTextOptions)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585406)

Комментарий исходника

```
~ Begin UTextLayoutWidget Interface
```

<a id="sym-1588983"></a>

## UMultiLineEditableTextBox::OnJustificationChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 151 · prototype

```
void UMultiLineEditableTextBox::OnJustificationChanged(ETextJustify::Type InJustification)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585407)

<a id="sym-1588984"></a>

## UMultiLineEditableTextBox::OnWrappingPolicyChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 152 · prototype

```
void UMultiLineEditableTextBox::OnWrappingPolicyChanged(ETextWrappingPolicy InWrappingPolicy)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585408)

<a id="sym-1588985"></a>

## UMultiLineEditableTextBox::OnAutoWrapTextChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 153 · prototype

```
void UMultiLineEditableTextBox::OnAutoWrapTextChanged(bool InAutoWrapText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585409)

<a id="sym-1588986"></a>

## UMultiLineEditableTextBox::OnWrapTextAtChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 154 · prototype

```
void UMultiLineEditableTextBox::OnWrapTextAtChanged(float InWrapTextAt)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585410)

<a id="sym-1588987"></a>

## UMultiLineEditableTextBox::OnLineHeightPercentageChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 155 · prototype

```
void UMultiLineEditableTextBox::OnLineHeightPercentageChanged(float InLineHeightPercentage)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585411)

<a id="sym-1588988"></a>

## UMultiLineEditableTextBox::OnApplyLineHeightToBottomLineChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 156 · prototype

```
void UMultiLineEditableTextBox::OnApplyLineHeightToBottomLineChanged(bool InApplyLineHeightToBottomLine)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585412)

<a id="sym-1588989"></a>

## UMultiLineEditableTextBox::OnMarginChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 157 · prototype

```
void UMultiLineEditableTextBox::OnMarginChanged(const FMargin & InMargin)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585413)

<a id="sym-1588990"></a>

## UMultiLineEditableTextBox::RebuildWidget

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 161 · prototype

```
TSharedRef<SWidget> UMultiLineEditableTextBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585404)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1588991"></a>

## UMultiLineEditableTextBox::HandleOnTextChanged

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 164 · prototype

```
void UMultiLineEditableTextBox::HandleOnTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585424)

<a id="sym-1588992"></a>

## UMultiLineEditableTextBox::HandleOnTextCommitted

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 165 · prototype

```
void UMultiLineEditableTextBox::HandleOnTextCommitted(const FText & Text,ETextCommit::Type CommitMethod)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585425)

<a id="sym-1588993"></a>

## UMultiLineEditableTextBox::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 170 · prototype

```
UMultiLineEditableTextBox::PROPERTY_BINDING_IMPLEMENTATION(FText,HintText)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1588994"></a>

## UMultiLineEditableTextBox::SetTextInternal

Source/Runtime/UMG/Public/Components/MultiLineEditableTextBox.h, строка 174 · prototype

```
bool UMultiLineEditableTextBox::SetTextInternal(const FText & InText)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585416)

Комментарий исходника

```
@return true if the text was changed, or false if identical.
```

<a id="sym-1588995"></a>

## UNamedSlot::OnSlotAdded

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 25 · prototype

```
void UNamedSlot::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585430)

Комментарий исходника

```
UPanelWidget interface
```

<a id="sym-1588996"></a>

## UNamedSlot::OnSlotRemoved

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 26 · prototype

```
void UNamedSlot::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585431)

<a id="sym-1588997"></a>

## UNamedSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 30 · prototype

```
void UNamedSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585428)

Комментарий исходника

```
UVisual interface
```

<a id="sym-1588998"></a>

## UNamedSlot::GetPaletteCategory

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 34 · prototype

```
const FText UNamedSlot::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1586.md#sym-1585432)

<a id="sym-1588999"></a>

## UNamedSlot::GetSlotGUID

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 35 · prototype

```
FGuid UNamedSlot::GetSlotGUID() const
```

[Разбор связанной реализации](symbols-1586.md#sym-1585433)

<a id="sym-1589000"></a>

## UNamedSlot::Serialize

Source/Runtime/UMG/Public/Components/NamedSlot.h, строка 50 · prototype

```
void UNamedSlot::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1586.md#sym-1585434)

