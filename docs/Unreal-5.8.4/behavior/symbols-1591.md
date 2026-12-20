# Записи 1590001–1591000

[По модулям](README.md) · [Предыдущий том](symbols-1590.md) · [Следующий том](symbols-1592.md)

<a id="sym-1590001"></a>

## UWidgetComponent::SetMaterial

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 119 · prototype

```
void UWidgetComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586362)

<a id="sym-1590002"></a>

## UWidgetComponent::GetNumMaterials

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 120 · prototype

```
int32 UWidgetComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586438)

<a id="sym-1590003"></a>

## UWidgetComponent::TickComponent

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 121 · prototype

```
void UWidgetComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586390)

<a id="sym-1590004"></a>

## UWidgetComponent::CollectPSOPrecacheData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 122 · prototype

```
void UWidgetComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586358)

<a id="sym-1590005"></a>

## UWidgetComponent::GetComponentInstanceData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 125 · prototype

```
TStructOnScope<FActorComponentInstanceData> UWidgetComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586401)

<a id="sym-1590006"></a>

## UWidgetComponent::ApplyComponentInstanceData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 126 · prototype

```
void UWidgetComponent::ApplyComponentInstanceData(struct FWidgetComponentInstanceData * ComponentInstanceData)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586402)

<a id="sym-1590007"></a>

## UWidgetComponent::GetUsedMaterials

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 127 · prototype

```
void UWidgetComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586403)

<a id="sym-1590008"></a>

## UWidgetComponent::CanEditChange

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 130 · prototype

```
bool UWidgetComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586404)

<a id="sym-1590009"></a>

## UWidgetComponent::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 131 · prototype

```
void UWidgetComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586405)

<a id="sym-1590010"></a>

## UWidgetComponent::InitWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 135 · prototype

```
void UWidgetComponent::InitWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586406)

Комментарий исходника

```
Ensures the user widget is initialized
```

<a id="sym-1590011"></a>

## UWidgetComponent::ReleaseResources

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 138 · prototype

```
void UWidgetComponent::ReleaseResources()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586387)

Комментарий исходника

```
Release resources associated with the widget.
```

<a id="sym-1590012"></a>

## UWidgetComponent::UpdateWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 141 · prototype

```
void UWidgetComponent::UpdateWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586413)

Комментарий исходника

```
Ensures the 3d window is created its size and content.
```

<a id="sym-1590013"></a>

## UWidgetComponent::UpdateRenderTarget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 144 · prototype

```
void UWidgetComponent::UpdateRenderTarget(FIntPoint DesiredRenderTargetSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586414)

Комментарий исходника

```
Ensure the render target is initialized and updates it if needed.
```

<a id="sym-1590014"></a>

## UWidgetComponent::UpdateBodySetup

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 150 · prototype

```
void UWidgetComponent::UpdateBodySetup(bool bDrawSizeChanged=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586415)

Комментарий исходника

```
Ensures the body setup is initialized and updates it if needed.
@param bDrawSizeChanged Whether the draw size of this component has changed since the last update call.
```

<a id="sym-1590015"></a>

## UWidgetComponent::OnWorldUserEntered

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 153 · prototype

```
void UWidgetComponent::OnWorldUserEntered(int32 SlateUserIndex)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586398)

Комментарий исходника

```
To be called when a SlateUser enters this world space widget.
```

<a id="sym-1590016"></a>

## UWidgetComponent::GetLocalHitLocation

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 160 · prototype

```
void UWidgetComponent::GetLocalHitLocation(FVector WorldHitLocation,FVector2D & OutLocalHitLocation) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586416)

Комментарий исходника

```
Converts a world-space hit result to a hit location on the widget
@param HitResult The hit on this widget in the world
@param (Out) The transformed 2D hit location on the widget
```

<a id="sym-1590017"></a>

## UWidgetComponent::GetCylinderHitLocation

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 168 · prototype

```
TTuple<FVector,FVector2D> UWidgetComponent::GetCylinderHitLocation(FVector WorldHitLocation,FVector WorldHitDirection) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586418)

Комментарий исходника

```
When using EWidgetGeometryMode::Cylinder, continues the trace from the front face
of the widget component into the cylindrical geometry and returns adjusted hit results information.

@returns two hit locations FVector is in world space and a FVector2D is in widget-space.
```

<a id="sym-1590018"></a>

## UWidgetComponent::GetLastLocalHitLocation

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 171 · function

```
FVector2D UWidgetComponent::GetLastLocalHitLocation() const
```

AST · строки 171–174

```
173 Возвращает LastLocalHitLocation
```

<a id="sym-1590019"></a>

## UWidgetComponent::GetWidgetClass

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 177 · function

```
TSubclassOf<UUserWidget> UWidgetComponent::GetWidgetClass() const
```

AST · строки 177–177

```
177 Возвращает WidgetClass
```

<a id="sym-1590020"></a>

## UWidgetComponent::GetUserWidgetObject

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 181 · prototype

```
UUserWidget * UWidgetComponent::GetUserWidgetObject() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586419)

Комментарий исходника

```
Returns the user widget object displayed by this component
```

<a id="sym-1590021"></a>

## UWidgetComponent::GetSlateWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 184 · prototype

```
const TSharedPtr<SWidget> & UWidgetComponent::GetSlateWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586422)

Комментарий исходника

```
Returns the Slate widget that was assigned to this component, if any
```

<a id="sym-1590022"></a>

## UWidgetComponent::GetHitWidgetPath

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 187 · prototype

```
TArray<FWidgetAndPointer> UWidgetComponent::GetHitWidgetPath(FVector WorldHitLocation,bool bIgnoreEnabledStatus,float CursorRadius=0.0f)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586423)

Комментарий исходника

```
Returns the list of widgets with their geometry and the cursor position transformed into this Widget component's space.
```

<a id="sym-1590023"></a>

## UWidgetComponent::GetHitWidgetPath

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 190 · prototype

```
TArray<FWidgetAndPointer> UWidgetComponent::GetHitWidgetPath(FVector2D WidgetSpaceHitCoordinate,bool bIgnoreEnabledStatus,float CursorRadius=0.0f)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586424)

Комментарий исходника

```
Returns the list of widgets with their geometry and the cursor position transformed into this Widget space. The widget space is expressed as a Vector2D.
```

<a id="sym-1590024"></a>

## UWidgetComponent::GetRenderTarget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 194 · prototype

```
UTextureRenderTarget2D * UWidgetComponent::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586420)

Комментарий исходника

```
Returns the render target to which the user widget is rendered
```

<a id="sym-1590025"></a>

## UWidgetComponent::GetMaterialInstance

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 198 · prototype

```
UMaterialInstanceDynamic * UWidgetComponent::GetMaterialInstance() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586421)

Комментарий исходника

```
Returns the dynamic material instance used to render the user widget
```

<a id="sym-1590026"></a>

## UWidgetComponent::GetSlateWindow

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 201 · prototype

```
TSharedPtr<SWindow> UWidgetComponent::GetSlateWindow() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586425)

Комментарий исходника

```
Returns the window containing the user widget content
```

<a id="sym-1590027"></a>

## UWidgetComponent::GetWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 207 · prototype

```
UUserWidget * UWidgetComponent::GetWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586410)

Комментарий исходника

```
Gets the widget that is used by this Widget Component. It will be null if a Slate Widget was set using SetSlateWidget function.
```

<a id="sym-1590028"></a>

## UWidgetComponent::SetWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 214 · prototype

```
void UWidgetComponent::SetWidget(UUserWidget * Widget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586411)

Комментарий исходника

```
Sets the widget to use directly. This function will keep track of the widget till the next time it's called
with either a newer widget or a nullptr
```

<a id="sym-1590029"></a>

## UWidgetComponent::SetSlateWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 220 · prototype

```
void UWidgetComponent::SetSlateWidget(const TSharedPtr<SWidget> & InSlateWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586412)

Комментарий исходника

```
Sets a Slate widget to be rendered.  You can use this to draw native Slate widgets using a WidgetComponent, instead
 of drawing user widgets.
```

<a id="sym-1590030"></a>

## UWidgetComponent::SetOwnerPlayer

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 228 · prototype

```
void UWidgetComponent::SetOwnerPlayer(ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586407)

Комментарий исходника

```
Sets the local player that owns this widget component.  Setting the owning player controls
which player's viewport the widget appears on in a split screen scenario.  Additionally it
forwards the owning player to the actual UserWidget that is spawned.
```

<a id="sym-1590031"></a>

## UWidgetComponent::GetManuallyRedraw

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 232 · function

```
bool UWidgetComponent::GetManuallyRedraw() const
```

AST · строки 232–235

```
234 Возвращает bManuallyRedraw
```

<a id="sym-1590032"></a>

## UWidgetComponent::SetManuallyRedraw

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 239 · prototype

```
void UWidgetComponent::SetManuallyRedraw(bool bUseManualRedraw)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586408)

Комментарий исходника

```
@see bManuallyRedraw
```

<a id="sym-1590033"></a>

## UWidgetComponent::GetOwnerPlayer

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 243 · prototype

```
ULocalPlayer * UWidgetComponent::GetOwnerPlayer() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586409)

Комментарий исходника

```
Gets the local player that owns this widget component.
```

<a id="sym-1590034"></a>

## UWidgetComponent::GetDrawSize

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 247 · prototype

```
FVector2D UWidgetComponent::GetDrawSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586426)

Комментарий исходника

```
Returns the "specified" draw size of the quad in the world
```

<a id="sym-1590035"></a>

## UWidgetComponent::GetCurrentDrawSize

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 251 · prototype

```
FVector2D UWidgetComponent::GetCurrentDrawSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586427)

Комментарий исходника

```
Returns the "actual" draw size of the quad in the world
```

<a id="sym-1590036"></a>

## UWidgetComponent::SetDrawSize

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 255 · prototype

```
void UWidgetComponent::SetDrawSize(FVector2D Size)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586428)

Комментарий исходника

```
Sets the draw size of the quad in the world
```

<a id="sym-1590037"></a>

## UWidgetComponent::RequestRedraw

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 259 · prototype

```
void UWidgetComponent::RequestRedraw()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586429)

Комментарий исходника

```
Requests that the widget be redrawn.
```

<a id="sym-1590038"></a>

## UWidgetComponent::RequestRenderUpdate

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 263 · prototype

```
void UWidgetComponent::RequestRenderUpdate()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586430)

Комментарий исходника

```
Requests that the widget have it's render target updated, if TickMode is disabled, this will force a tick to happen to update the render target.
```

<a id="sym-1590039"></a>

## UWidgetComponent::GetBlendMode

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 266 · function

```
EWidgetBlendMode UWidgetComponent::GetBlendMode() const
```

AST · строки 266–266

```
266 Возвращает BlendMode
```

<a id="sym-1590040"></a>

## UWidgetComponent::SetBlendMode

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 269 · prototype

```
void UWidgetComponent::SetBlendMode(const EWidgetBlendMode NewBlendMode)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586431)

Комментарий исходника

```
Sets the blend mode to use for this widget
```

<a id="sym-1590041"></a>

## UWidgetComponent::GetTwoSided

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 273 · function

```
bool UWidgetComponent::GetTwoSided() const
```

AST · строки 273–276

```
275 Возвращает bIsTwoSided
```

<a id="sym-1590042"></a>

## UWidgetComponent::SetTwoSided

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 280 · prototype

```
void UWidgetComponent::SetTwoSided(const bool bWantTwoSided)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586432)

Комментарий исходника

```
Sets whether the widget is two-sided or not
```

<a id="sym-1590043"></a>

## UWidgetComponent::GetTickWhenOffscreen

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 284 · function

```
bool UWidgetComponent::GetTickWhenOffscreen() const
```

AST · строки 284–287

```
286 Возвращает TickWhenOffscreen
```

<a id="sym-1590044"></a>

## UWidgetComponent::SetTickWhenOffscreen

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 291 · function

```
void UWidgetComponent::SetTickWhenOffscreen(const bool bWantTickWhenOffscreen)
```

Выполняет присваивание TickWhenOffscreen из bWantTickWhenOffscreen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в TickWhenOffscreen значение bWantTickWhenOffscreen
```

<a id="sym-1590045"></a>

## UWidgetComponent::SetBackgroundColor

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 298 · prototype

```
void UWidgetComponent::SetBackgroundColor(const FLinearColor NewBackgroundColor)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586433)

Комментарий исходника

```
Sets the background color and opacityscale for this widget
```

<a id="sym-1590046"></a>

## UWidgetComponent::SetTintColorAndOpacity

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 302 · prototype

```
void UWidgetComponent::SetTintColorAndOpacity(const FLinearColor NewTintColorAndOpacity)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586434)

Комментарий исходника

```
Sets the tint color and opacity scale for this widget
```

<a id="sym-1590047"></a>

## UWidgetComponent::SetOpacityFromTexture

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 305 · prototype

```
void UWidgetComponent::SetOpacityFromTexture(const float NewOpacityFromTexture)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586435)

Комментарий исходника

```
Sets how much opacity from the UI widget's texture alpha is used when rendering to the viewport (0.0-1.0)
```

<a id="sym-1590048"></a>

## UWidgetComponent::GetPivot

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 309 · function

```
FVector2D UWidgetComponent::GetPivot() const
```

AST · строки 309–309

```
309 Возвращает Pivot
```

<a id="sym-1590049"></a>

## UWidgetComponent::SetPivot

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 313 · function

```
void UWidgetComponent::SetPivot(const FVector2D & InPivot)
```

Выполняет присваивание Pivot из InPivot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–313

```
313 Записывает в Pivot значение InPivot
```

<a id="sym-1590050"></a>

## UWidgetComponent::GetDrawAtDesiredSize

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 317 · function

```
bool UWidgetComponent::GetDrawAtDesiredSize() const
```

AST · строки 317–317

```
317 Возвращает bDrawAtDesiredSize
```

<a id="sym-1590051"></a>

## UWidgetComponent::SetDrawAtDesiredSize

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 321 · function

```
void UWidgetComponent::SetDrawAtDesiredSize(bool bInDrawAtDesiredSize)
```

Выполняет присваивание bDrawAtDesiredSize из bInDrawAtDesiredSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–321

```
321 Записывает в bDrawAtDesiredSize значение bInDrawAtDesiredSize
```

<a id="sym-1590052"></a>

## UWidgetComponent::GetRedrawTime

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 325 · function

```
float UWidgetComponent::GetRedrawTime() const
```

AST · строки 325–325

```
325 Возвращает RedrawTime
```

<a id="sym-1590053"></a>

## UWidgetComponent::SetRedrawTime

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 329 · function

```
void UWidgetComponent::SetRedrawTime(float InRedrawTime)
```

Выполняет присваивание RedrawTime из InRedrawTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–329

```
329 Записывает в RedrawTime значение InRedrawTime
```

<a id="sym-1590054"></a>

## UWidgetComponent::GetVirtualWindow

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 332 · prototype

```
TSharedPtr<SWindow> UWidgetComponent::GetVirtualWindow() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586436)

Комментарий исходника

```
Get the fake window we create for widgets displayed in the world.
```

<a id="sym-1590055"></a>

## UWidgetComponent::UpdateMaterialInstanceParameters

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 335 · prototype

```
void UWidgetComponent::UpdateMaterialInstanceParameters()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586439)

Комментарий исходника

```
Updates the dynamic parameters on the material instance, without re-creating it
```

<a id="sym-1590056"></a>

## UWidgetComponent::SetWidgetClass

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 338 · prototype

```
void UWidgetComponent::SetWidgetClass(TSubclassOf<UUserWidget> InWidgetClass)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586440)

Комментарий исходника

```
Sets the widget class used to generate the widget for this component
```

<a id="sym-1590057"></a>

## UWidgetComponent::GetWidgetSpace

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 341 · function

```
EWidgetSpace UWidgetComponent::GetWidgetSpace() const
```

AST · строки 341–341

```
341 Возвращает Space
```

<a id="sym-1590058"></a>

## UWidgetComponent::SetWidgetSpace

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 344 · function

```
void UWidgetComponent::SetWidgetSpace(EWidgetSpace NewSpace)
```

Выполняет присваивание Space из NewSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–344

```
344 Записывает в Space значение NewSpace
```

<a id="sym-1590059"></a>

## UWidgetComponent::GetEditTimeUsable

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 346 · function

```
bool UWidgetComponent::GetEditTimeUsable() const
```

AST · строки 346–346

```
346 Возвращает bEditTimeUsable
```

<a id="sym-1590060"></a>

## UWidgetComponent::SetEditTimeUsable

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 348 · function

```
void UWidgetComponent::SetEditTimeUsable(bool Value)
```

Выполняет присваивание bEditTimeUsable из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–348

```
348 Записывает в bEditTimeUsable значение Value
```

<a id="sym-1590061"></a>

## UWidgetComponent::GetGeometryMode

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 352 · function

```
EWidgetGeometryMode UWidgetComponent::GetGeometryMode() const
```

AST · строки 352–355

```
354 Возвращает GeometryMode
```

<a id="sym-1590062"></a>

## UWidgetComponent::SetGeometryMode

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 358 · function

```
void UWidgetComponent::SetGeometryMode(EWidgetGeometryMode InGeometryMode)
```

Выполняет присваивание GeometryMode из InGeometryMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в GeometryMode значение InGeometryMode
```

<a id="sym-1590063"></a>

## UWidgetComponent::GetReceiveHardwareInput

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 363 · function

```
bool UWidgetComponent::GetReceiveHardwareInput() const
```

AST · строки 363–363

```
363 Возвращает bReceiveHardwareInput
```

<a id="sym-1590064"></a>

## UWidgetComponent::GetCylinderArcAngle

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 367 · function

```
double UWidgetComponent::GetCylinderArcAngle() const
```

AST · строки 367–367

```
367 Возвращает CylinderArcAngle
```

<a id="sym-1590065"></a>

## UWidgetComponent::SetCylinderArcAngle

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 371 · function

```
void UWidgetComponent::SetCylinderArcAngle(const double InCylinderArcAngle)
```

Выполняет присваивание CylinderArcAngle из InCylinderArcAngle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–374

```
373 Записывает в CylinderArcAngle значение InCylinderArcAngle
```

<a id="sym-1590066"></a>

## UWidgetComponent::SetInitialSharedLayerName

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 378 · function

```
void UWidgetComponent::SetInitialSharedLayerName(FName NewSharedLayerName)
```

Выполняет присваивание SharedLayerName из NewSharedLayerName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–378

```
378 Записывает в SharedLayerName значение NewSharedLayerName
```

<a id="sym-1590067"></a>

## UWidgetComponent::SetInitialLayerZOrder

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 381 · function

```
void UWidgetComponent::SetInitialLayerZOrder(int32 NewLayerZOrder)
```

Выполняет присваивание LayerZOrder из NewLayerZOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в LayerZOrder значение NewLayerZOrder
```

<a id="sym-1590068"></a>

## UWidgetComponent::GetWindowFocusable

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 385 · function

```
bool UWidgetComponent::GetWindowFocusable() const
```

AST · строки 385–388

```
387 Возвращает bWindowFocusable
```

<a id="sym-1590069"></a>

## UWidgetComponent::SetWindowFocusable

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 392 · prototype

```
void UWidgetComponent::SetWindowFocusable(bool bInWindowFocusable)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586376)

Комментарий исходника

```
@see bWindowFocusable
```

<a id="sym-1590070"></a>

## UWidgetComponent::GetWindowVisiblility

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 396 · function

```
EWindowVisibility UWidgetComponent::GetWindowVisiblility() const
```

AST · строки 396–399

```
398 Возвращает WindowVisibility
```

<a id="sym-1590071"></a>

## UWidgetComponent::SetWindowVisibility

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 403 · prototype

```
void UWidgetComponent::SetWindowVisibility(EWindowVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586379)

Комментарий исходника

```
Sets the visibility of the virtual window created to host the widget focusable.
```

<a id="sym-1590072"></a>

## UWidgetComponent::SetTickMode

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 407 · prototype

```
void UWidgetComponent::SetTickMode(ETickMode InTickMode)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586380)

Комментарий исходника

```
Sets the Tick mode of the Widget Component.
```

<a id="sym-1590073"></a>

## UWidgetComponent::IsWidgetVisible

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 411 · prototype

```
bool UWidgetComponent::IsWidgetVisible() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586381)

Комментарий исходника

```
Returns true if the the Slate window is visible and that the widget is also visible, false otherwise.
```

<a id="sym-1590074"></a>

## UWidgetComponent::ModifyProjectedLocalPosition

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 414 · function

```
FVector2D UWidgetComponent::ModifyProjectedLocalPosition(const FGeometry & ViewportGeometry,const FVector2D & LocalPosition)
```

AST · строки 414–414

```
414 Возвращает LocalPosition
```

<a id="sym-1590075"></a>

## UWidgetComponent::DECLARE_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 416 · prototype

```
UWidgetComponent::DECLARE_MULTICAST_DELEGATE(FOnMaterialInstanceUpdated)
```

Явное объявление · строки 416–416

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialInstanceUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1590076"></a>

## UWidgetComponent::OnLevelRemovedFromWorld

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 420 · prototype

```
void UWidgetComponent::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586361)

<a id="sym-1590077"></a>

## UWidgetComponent::CanReceiveHardwareInput

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 423 · prototype

```
bool UWidgetComponent::CanReceiveHardwareInput() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586382)

Комментарий исходника

```
Just because the user attempts to receive hardware input does not mean it's possible.
```

<a id="sym-1590078"></a>

## UWidgetComponent::RegisterHitTesterWithViewport

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 425 · prototype

```
void UWidgetComponent::RegisterHitTesterWithViewport(TSharedPtr<SViewport> ViewportWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586383)

<a id="sym-1590079"></a>

## UWidgetComponent::UnregisterHitTesterWithViewport

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 426 · prototype

```
void UWidgetComponent::UnregisterHitTesterWithViewport(TSharedPtr<SViewport> ViewportWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586384)

<a id="sym-1590080"></a>

## UWidgetComponent::RegisterWindow

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 428 · prototype

```
void UWidgetComponent::RegisterWindow()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586388)

<a id="sym-1590081"></a>

## UWidgetComponent::UnregisterWindow

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 429 · prototype

```
void UWidgetComponent::UnregisterWindow()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586389)

<a id="sym-1590082"></a>

## UWidgetComponent::RemoveWidgetFromScreen

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 430 · prototype

```
void UWidgetComponent::RemoveWidgetFromScreen()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586400)

<a id="sym-1590083"></a>

## UWidgetComponent::ShouldDrawWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 433 · prototype

```
bool UWidgetComponent::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586394)

Комментарий исходника

```
Allows subclasses to control if the widget should be drawn.  Called right before we draw the widget.
```

<a id="sym-1590084"></a>

## UWidgetComponent::DrawWidgetToRenderTarget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 436 · prototype

```
void UWidgetComponent::DrawWidgetToRenderTarget(float DeltaTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586395)

Комментарий исходника

```
Draws the current widget to the render target if possible.
```

<a id="sym-1590085"></a>

## UWidgetComponent::ComputeComponentWidth

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 439 · prototype

```
double UWidgetComponent::ComputeComponentWidth() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586396)

Комментарий исходника

```
Returns the width of the widget component taking GeometryMode into account.
```

<a id="sym-1590086"></a>

## UWidgetComponent::UpdateMaterialInstance

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 441 · prototype

```
void UWidgetComponent::UpdateMaterialInstance()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586363)

<a id="sym-1590087"></a>

## UWidgetComponent::OnHiddenInGameChanged

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 443 · prototype

```
void UWidgetComponent::OnHiddenInGameChanged()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586364)

<a id="sym-1590088"></a>

## UWidgetComponent::GetCurrentTime

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 482 · prototype

```
double UWidgetComponent::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586397)

Комментарий исходника

```
Returns current absolute time, respecting TimingPolicy.
```

<a id="sym-1590089"></a>

## UWidgetComponent::ShouldReenableComponentTickWhenWidgetBecomesVisible

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 658 · prototype

```
bool UWidgetComponent::ShouldReenableComponentTickWhenWidgetBecomesVisible() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586391)

<a id="sym-1590090"></a>

## UWidgetComponent::ConvertWindowVisibilityToVisibility

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 673 · prototype

```
EVisibility UWidgetComponent::ConvertWindowVisibilityToVisibility(EWindowVisibility visibility)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586377)

<a id="sym-1590091"></a>

## UWidgetComponent::OnWidgetVisibilityChanged

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 675 · prototype

```
void UWidgetComponent::OnWidgetVisibilityChanged(ESlateVisibility InVisibility)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586378)

<a id="sym-1590092"></a>

## UWidgetComponent::UpdateWidgetOnScreen

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 678 · prototype

```
void UWidgetComponent::UpdateWidgetOnScreen()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586392)

Комментарий исходника

```
When using Screen space, this will update the Widget on Screen. *
```

<a id="sym-1590093"></a>

## UWidgetComponent::AddWidgetToScreen

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 681 · prototype

```
void UWidgetComponent::AddWidgetToScreen(ULocalPlayer * TargetPlayer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586393)

Комментарий исходника

```
When using Screen space, this code will add the widget to the screen. *
```

<a id="sym-1590094"></a>

## UWidgetComponent::ResetWorldUserFocusOnWidget

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 684 · prototype

```
void UWidgetComponent::ResetWorldUserFocusOnWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586399)

Комментарий исходника

```
When using World space, this will reset all the users focused on the active widget.
```

<a id="sym-1590095"></a>

## FWidgetComponentInstanceData::FWidgetComponentInstanceData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 696 · function

```
FWidgetComponentInstanceData::FWidgetComponentInstanceData()
```

AST · строки 696–698

```
697 Инициализирует — : RenderTarget(nullptr)
698 Пустое тело функции.
```

<a id="sym-1590096"></a>

## FWidgetComponentInstanceData::FWidgetComponentInstanceData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 700 · function

```
FWidgetComponentInstanceData::FWidgetComponentInstanceData(const UWidgetComponent * SourceComponent)
```

AST · строки 700–704

```
701 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , WidgetClass(SourceComponent->GetWidgetClass()) , RenderTarget(SourceComponent->GetRenderTarget())
704 Пустое тело функции.
```

<a id="sym-1590097"></a>

## FWidgetComponentInstanceData::~FWidgetComponentInstanceData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 705 · prototype

```
FWidgetComponentInstanceData::~FWidgetComponentInstanceData()
```

Явное объявление · строки 705–705

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1590098"></a>

## FWidgetComponentInstanceData::ContainsData

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 707 · function

```
bool FWidgetComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 707–710

```
709 Возвращает true
```

<a id="sym-1590099"></a>

## FWidgetComponentInstanceData::ApplyToComponent

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 712 · function

```
void FWidgetComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 712–716

```
714 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
715 Вызывает CastChecked<UWidgetComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1590100"></a>

## FWidgetComponentInstanceData::AddReferencedObjects

Source/Runtime/UMG/Public/Components/WidgetComponent.h, строка 718 · function

```
void FWidgetComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 718–724

```
720 Вызывает Super::AddReferencedObjects(Collector)
722 Вызывает Collector.AddReferencedObject(WidgetClass.GetGCPtr())
723 Вызывает Collector.AddReferencedObject(RenderTarget)
```

<a id="sym-1590101"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 47 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnHoveredWidgetChanged,UWidgetComponent *,WidgetComponent,UWidgetComponent *,PreviousWidgetComponent)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHoveredWidgetChanged,UWidgetComponent *,WidgetComponent,UWidgetComponent *,PreviousWidgetComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1590102"></a>

## UWidgetInteractionComponent::UWidgetInteractionComponent

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 69 · prototype

```
UWidgetInteractionComponent::UWidgetInteractionComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1587.md#sym-1586441)

<a id="sym-1590103"></a>

## UWidgetInteractionComponent::OnComponentCreated

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 72 · prototype

```
void UWidgetInteractionComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586442)

Комментарий исходника

```
Begin ActorComponent interface
```

<a id="sym-1590104"></a>

## UWidgetInteractionComponent::Activate

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 73 · prototype

```
void UWidgetInteractionComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586443)

<a id="sym-1590105"></a>

## UWidgetInteractionComponent::Deactivate

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 74 · prototype

```
void UWidgetInteractionComponent::Deactivate()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586444)

<a id="sym-1590106"></a>

## UWidgetInteractionComponent::TickComponent

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 75 · prototype

```
void UWidgetInteractionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586445)

<a id="sym-1590107"></a>

## UWidgetInteractionComponent::PressPointerKey

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 84 · prototype

```
void UWidgetInteractionComponent::PressPointerKey(FKey Key)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586456)

Комментарий исходника

```
Presses a key as if the mouse/pointer were the source of it.  Normally you would just use
Left/Right mouse button for the Key.  However - advanced uses could also be imagined where you
send other keys to signal widgets to take special actions if they're under the cursor.
```

<a id="sym-1590108"></a>

## UWidgetInteractionComponent::ReleasePointerKey

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 92 · prototype

```
void UWidgetInteractionComponent::ReleasePointerKey(FKey Key)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586457)

Комментарий исходника

```
Releases a key as if the mouse/pointer were the source of it.  Normally you would just use
Left/Right mouse button for the Key.  However - advanced uses could also be imagined where you
send other keys to signal widgets to take special actions if they're under the cursor.
```

<a id="sym-1590109"></a>

## UWidgetInteractionComponent::PressKey

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 100 · prototype

```
bool UWidgetInteractionComponent::PressKey(FKey Key,bool bRepeat=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586458)

Комментарий исходника

```
Press a key as if it had come from the keyboard.  Avoid using this for 'a-z|A-Z', things like
the Editable Textbox in Slate expect OnKeyChar to be called to signal a specific character being
send to the widget.  So for those cases you should use SendKeyChar.
```

<a id="sym-1590110"></a>

## UWidgetInteractionComponent::ReleaseKey

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 106 · prototype

```
bool UWidgetInteractionComponent::ReleaseKey(FKey Key)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586459)

Комментарий исходника

```
Releases a key as if it had been released by the keyboard.
```

<a id="sym-1590111"></a>

## UWidgetInteractionComponent::PressAndReleaseKey

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 112 · prototype

```
bool UWidgetInteractionComponent::PressAndReleaseKey(FKey Key)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586461)

Комментарий исходника

```
Does both the press and release of a simulated keyboard key.
```

<a id="sym-1590112"></a>

## UWidgetInteractionComponent::SendKeyChar

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 119 · prototype

```
bool UWidgetInteractionComponent::SendKeyChar(FString Characters,bool bRepeat=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586462)

Комментарий исходника

```
Transmits a list of characters to a widget by simulating a OnKeyChar event for each key listed in
the string.
```

<a id="sym-1590113"></a>

## UWidgetInteractionComponent::ScrollWheel

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 125 · prototype

```
void UWidgetInteractionComponent::ScrollWheel(float ScrollDelta)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586463)

Комментарий исходника

```
Sends a scroll wheel event to the widget under the last hit result.
```

<a id="sym-1590114"></a>

## UWidgetInteractionComponent::GetHoveredWidgetComponent

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 131 · prototype

```
UWidgetComponent * UWidgetInteractionComponent::GetHoveredWidgetComponent() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586464)

Комментарий исходника

```
Get the currently hovered widget component.
```

<a id="sym-1590115"></a>

## UWidgetInteractionComponent::IsOverInteractableWidget

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 138 · prototype

```
bool UWidgetInteractionComponent::IsOverInteractableWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586465)

Комментарий исходника

```
Returns true if a widget under the hit result is interactive.  e.g. Slate widgets 
that return true for IsInteractable().
```

<a id="sym-1590116"></a>

## UWidgetInteractionComponent::IsOverFocusableWidget

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 145 · prototype

```
bool UWidgetInteractionComponent::IsOverFocusableWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586466)

Комментарий исходника

```
Returns true if a widget under the hit result is focusable.  e.g. Slate widgets that 
return true for SupportsKeyboardFocus().
```

<a id="sym-1590117"></a>

## UWidgetInteractionComponent::IsOverHitTestVisibleWidget

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 152 · prototype

```
bool UWidgetInteractionComponent::IsOverHitTestVisibleWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586467)

Комментарий исходника

```
Returns true if a widget under the hit result is has a visibility that makes it hit test 
visible.  e.g. Slate widgets that return true for GetVisibility().IsHitTestVisible().
```

<a id="sym-1590118"></a>

## UWidgetInteractionComponent::GetHoveredWidgetPath

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 157 · prototype

```
const FWeakWidgetPath & UWidgetInteractionComponent::GetHoveredWidgetPath() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586468)

Комментарий исходника

```
Gets the widget path for the slate widgets under the last hit result.
```

<a id="sym-1590119"></a>

## UWidgetInteractionComponent::GetLastHitResult

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 163 · prototype

```
const FHitResult & UWidgetInteractionComponent::GetLastHitResult() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586469)

Комментарий исходника

```
Gets the last hit result generated by the component.  Returns the custom hit result if that was set.
```

<a id="sym-1590120"></a>

## UWidgetInteractionComponent::Get2DHitLocation

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 169 · prototype

```
FVector2D UWidgetInteractionComponent::Get2DHitLocation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586470)

Комментарий исходника

```
Gets the last hit location on the widget in 2D, local pixel units of the render target.
```

<a id="sym-1590121"></a>

## UWidgetInteractionComponent::SetCustomHitResult

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 175 · prototype

```
void UWidgetInteractionComponent::SetCustomHitResult(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586447)

Комментарий исходника

```
Set custom hit result.  This is only taken into account if InteractionSource is set to EWidgetInteractionSource::Custom.
```

<a id="sym-1590122"></a>

## UWidgetInteractionComponent::SetFocus

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 181 · prototype

```
void UWidgetInteractionComponent::SetFocus(UWidget * FocusWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586448)

Комментарий исходника

```
Set the focus target of the virtual user managed by this component
```

<a id="sym-1590123"></a>

## UWidgetInteractionComponent::GetKeyAndCharCodes

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 270 · prototype

```
void UWidgetInteractionComponent::GetKeyAndCharCodes(const FKey & Key,bool & bHasKeyCode,uint32 & KeyCode,bool & bHasCharCode,uint32 & CharCode)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586460)

Комментарий исходника

```
Gets the key and char codes for sending keys for the platform.
```

<a id="sym-1590124"></a>

## UWidgetInteractionComponent::CanSendInput

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 273 · prototype

```
bool UWidgetInteractionComponent::CanSendInput()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586446)

Комментарий исходника

```
Is it safe for this interaction component to run?  Might not be in a server situation with no slate application.
```

<a id="sym-1590125"></a>

## UWidgetInteractionComponent::SimulatePointerMovement

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 276 · prototype

```
void UWidgetInteractionComponent::SimulatePointerMovement()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586455)

Комментарий исходника

```
Performs the simulation of pointer movement.  Does not run if bEnableHitTesting is set to false.
```

<a id="sym-1590126"></a>

## UWidgetInteractionComponent::FWidgetTraceResult::FWidgetTraceResult

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 280 · function

```
UWidgetInteractionComponent::FWidgetTraceResult::FWidgetTraceResult()
```

AST · строки 280–289

```
281 Инициализирует — : HitResult() , LocalHitLocation(FVector2D::ZeroVector) , HitWidgetComponent(nullptr) , HitWidgetPath() , bWasHit(false) , LineStartLocation(FVector::ZeroVector) , LineEndLocation(FVector::ZeroVector)
288 Пустое тело функции.
```

<a id="sym-1590127"></a>

## UWidgetInteractionComponent::FindHoveredWidgetPath

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 301 · prototype

```
FWidgetPath UWidgetInteractionComponent::FindHoveredWidgetPath(const FWidgetTraceResult & TraceResult) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586450)

Комментарий исходника

```
Gets the WidgetPath for the widget being hovered over based on the hit result.
```

<a id="sym-1590128"></a>

## UWidgetInteractionComponent::PerformTrace

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 304 · prototype

```
FWidgetTraceResult UWidgetInteractionComponent::PerformTrace() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586451)

Комментарий исходника

```
Performs the trace and gets the hit result under the specified InteractionSource
```

<a id="sym-1590129"></a>

## UWidgetInteractionComponent::GetRelatedComponentsToIgnoreInAutomaticHitTesting

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 310 · prototype

```
void UWidgetInteractionComponent::GetRelatedComponentsToIgnoreInAutomaticHitTesting(TArray<UPrimitiveComponent * > & IgnorePrimitives) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586452)

Комментарий исходника

```
Gets the list of components to ignore during hit testing.  Which is everything that is a parent/sibling of this 
component that's not a Widget Component.  This is so traces don't get blocked by capsules and such around the player.
```

<a id="sym-1590130"></a>

## UWidgetInteractionComponent::CanInteractWithComponent

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 313 · prototype

```
bool UWidgetInteractionComponent::CanInteractWithComponent(UWidgetComponent * Component) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586453)

Комментарий исходника

```
Returns true if the inteaction component can interact with the supplied widget component
```

<a id="sym-1590131"></a>

## UWidgetInteractionComponent::OnPIEEnded

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 366 · prototype

```
void UWidgetInteractionComponent::OnPIEEnded(class UGameInstance *)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586449)

<a id="sym-1590132"></a>

## UWidgetInteractionComponent::DetermineWidgetUnderPointer

Source/Runtime/UMG/Public/Components/WidgetInteractionComponent.h, строка 370 · prototype

```
FWidgetPath UWidgetInteractionComponent::DetermineWidgetUnderPointer()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586454)

Комментарий исходника

```
Returns the path to the widget that is currently beneath the pointer
```

<a id="sym-1590133"></a>

## UWidgetSwitcher::GetNumWidgets

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 30 · prototype

```
int32 UWidgetSwitcher::GetNumWidgets() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586473)

Комментарий исходника

```
Gets the number of widgets that this switcher manages.
```

<a id="sym-1590134"></a>

## UWidgetSwitcher::GetActiveWidgetIndex

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 34 · prototype

```
int32 UWidgetSwitcher::GetActiveWidgetIndex() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586474)

Комментарий исходника

```
Gets the slot index of the currently active widget
```

<a id="sym-1590135"></a>

## UWidgetSwitcher::SetActiveWidgetIndex

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 38 · prototype

```
void UWidgetSwitcher::SetActiveWidgetIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586475)

Комментарий исходника

```
Activates the widget at the specified index.
```

<a id="sym-1590136"></a>

## UWidgetSwitcher::SetActiveWidget

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 42 · prototype

```
void UWidgetSwitcher::SetActiveWidget(UWidget * Widget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586476)

Комментарий исходника

```
Activates the widget and makes it the active index.
```

<a id="sym-1590137"></a>

## UWidgetSwitcher::GetWidgetAtIndex

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 46 · prototype

```
UWidget * UWidgetSwitcher::GetWidgetAtIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586478)

Комментарий исходника

```
Get a widget at the provided index
```

<a id="sym-1590138"></a>

## UWidgetSwitcher::GetActiveWidget

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 50 · prototype

```
UWidget * UWidgetSwitcher::GetActiveWidget() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586479)

Комментарий исходника

```
Get the reference of the currently active widget
```

<a id="sym-1590139"></a>

## UWidgetSwitcher::SynchronizeProperties

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 53 · prototype

```
void UWidgetSwitcher::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586484)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1590140"></a>

## UWidgetSwitcher::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 54 · prototype

```
void UWidgetSwitcher::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586472)

<a id="sym-1590141"></a>

## UWidgetSwitcher::GetPaletteCategory

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 58 · prototype

```
const FText UWidgetSwitcher::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586485)

<a id="sym-1590142"></a>

## UWidgetSwitcher::OnDescendantSelectedByDesigner

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 59 · prototype

```
void UWidgetSwitcher::OnDescendantSelectedByDesigner(UWidget * DescendantWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586486)

<a id="sym-1590143"></a>

## UWidgetSwitcher::OnDescendantDeselectedByDesigner

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 60 · prototype

```
void UWidgetSwitcher::OnDescendantDeselectedByDesigner(UWidget * DescendantWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586487)

<a id="sym-1590144"></a>

## UWidgetSwitcher::PostEditChangeProperty

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 63 · prototype

```
void UWidgetSwitcher::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586488)

Комментарий исходника

```
UObject interface
```

<a id="sym-1590145"></a>

## UWidgetSwitcher::GetSlotClass

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 70 · prototype

```
UClass * UWidgetSwitcher::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586480)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1590146"></a>

## UWidgetSwitcher::OnSlotAdded

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 71 · prototype

```
void UWidgetSwitcher::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586481)

<a id="sym-1590147"></a>

## UWidgetSwitcher::OnSlotRemoved

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 72 · prototype

```
void UWidgetSwitcher::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586482)

<a id="sym-1590148"></a>

## UWidgetSwitcher::SetActiveWidgetIndexForSlateWidget

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 75 · prototype

```
void UWidgetSwitcher::SetActiveWidgetIndexForSlateWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586477)

<a id="sym-1590149"></a>

## UWidgetSwitcher::RebuildWidget

Source/Runtime/UMG/Public/Components/WidgetSwitcher.h, строка 82 · prototype

```
TSharedRef<SWidget> UWidgetSwitcher::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586483)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1590150"></a>

## UWidgetSwitcherSlot::GetPadding

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 47 · prototype

```
FMargin UWidgetSwitcherSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586493)

<a id="sym-1590151"></a>

## UWidgetSwitcherSlot::SetPadding

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 50 · prototype

```
void UWidgetSwitcherSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586494)

<a id="sym-1590152"></a>

## UWidgetSwitcherSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 52 · prototype

```
EHorizontalAlignment UWidgetSwitcherSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586495)

<a id="sym-1590153"></a>

## UWidgetSwitcherSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 55 · prototype

```
void UWidgetSwitcherSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586496)

<a id="sym-1590154"></a>

## UWidgetSwitcherSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 57 · prototype

```
EVerticalAlignment UWidgetSwitcherSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586497)

<a id="sym-1590155"></a>

## UWidgetSwitcherSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 60 · prototype

```
void UWidgetSwitcherSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586498)

<a id="sym-1590156"></a>

## UWidgetSwitcherSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 65 · prototype

```
void UWidgetSwitcherSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586499)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1590157"></a>

## UWidgetSwitcherSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 68 · prototype

```
void UWidgetSwitcherSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586490)

<a id="sym-1590158"></a>

## UWidgetSwitcherSlot::BuildSlot

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 71 · prototype

```
void UWidgetSwitcherSlot::BuildSlot(TSharedRef<SWidgetSwitcher> InWidgetSwitcher)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586491)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1590159"></a>

## UWidgetSwitcherSlot::SetContent

Source/Runtime/UMG/Public/Components/WidgetSwitcherSlot.h, строка 74 · prototype

```
void UWidgetSwitcherSlot::SetContent(UWidget * NewContent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586492)

Комментарий исходника

```
Sets the content of this slot, removing existing content if needed.
```

<a id="sym-1590160"></a>

## UWindowTitleBarArea::SetPadding

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 40 · prototype

```
void UWindowTitleBarArea::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586506)

<a id="sym-1590161"></a>

## UWindowTitleBarArea::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 43 · prototype

```
void UWindowTitleBarArea::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586507)

<a id="sym-1590162"></a>

## UWindowTitleBarArea::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 46 · prototype

```
void UWindowTitleBarArea::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586508)

<a id="sym-1590163"></a>

## UWindowTitleBarArea::SetWindowButtonsEnabled

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 48 · prototype

```
void UWindowTitleBarArea::SetWindowButtonsEnabled(bool InWindowButtonsEnabled)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586509)

<a id="sym-1590164"></a>

## UWindowTitleBarArea::IsWindowButtonsEnabled

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 50 · prototype

```
bool UWindowTitleBarArea::IsWindowButtonsEnabled() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586510)

<a id="sym-1590165"></a>

## UWindowTitleBarArea::SetDoubleClickTogglesFullscreen

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 52 · prototype

```
void UWindowTitleBarArea::SetDoubleClickTogglesFullscreen(bool InDoubleClickTogglesFullscreen)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586511)

<a id="sym-1590166"></a>

## UWindowTitleBarArea::IsDoubleClickTogglesFullscreen

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 54 · prototype

```
bool UWindowTitleBarArea::IsDoubleClickTogglesFullscreen() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586512)

<a id="sym-1590167"></a>

## UWindowTitleBarArea::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 59 · prototype

```
void UWindowTitleBarArea::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586501)

Комментарий исходника

```
~ Begin UVisual Interface
```

<a id="sym-1590168"></a>

## UWindowTitleBarArea::PostLoad

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 63 · prototype

```
void UWindowTitleBarArea::PostLoad()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586513)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1590169"></a>

## UWindowTitleBarArea::GetPaletteCategory

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 68 · prototype

```
const FText UWindowTitleBarArea::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586514)

<a id="sym-1590170"></a>

## UWindowTitleBarArea::RebuildWidget

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 74 · prototype

```
TSharedRef<SWidget> UWindowTitleBarArea::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586502)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1590171"></a>

## UWindowTitleBarArea::GetSlotClass

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 80 · prototype

```
UClass * UWindowTitleBarArea::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586503)

Комментарий исходника

```
UPanelWidget
```

<a id="sym-1590172"></a>

## UWindowTitleBarArea::OnSlotAdded

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 81 · prototype

```
void UWindowTitleBarArea::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586504)

<a id="sym-1590173"></a>

## UWindowTitleBarArea::OnSlotRemoved

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 82 · prototype

```
void UWindowTitleBarArea::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586505)

<a id="sym-1590174"></a>

## UWindowTitleBarArea::HandleWindowAction

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 91 · prototype

```
bool UWindowTitleBarArea::HandleWindowAction(const TSharedRef<FGenericWindow> & PlatformWindow,EWindowAction::Type WindowAction)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586515)

<a id="sym-1590175"></a>

## UWindowTitleBarArea::RequestToggleFullscreen

Source/Runtime/UMG/Public/Components/WindowTitleBarArea.h, строка 92 · prototype

```
void UWindowTitleBarArea::RequestToggleFullscreen()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586516)

<a id="sym-1590176"></a>

## UWindowTitleBarAreaSlot::GetPadding

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 23 · prototype

```
FMargin UWindowTitleBarAreaSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586519)

<a id="sym-1590177"></a>

## UWindowTitleBarAreaSlot::SetPadding

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 26 · prototype

```
void UWindowTitleBarAreaSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586520)

<a id="sym-1590178"></a>

## UWindowTitleBarAreaSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 28 · prototype

```
EHorizontalAlignment UWindowTitleBarAreaSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586521)

<a id="sym-1590179"></a>

## UWindowTitleBarAreaSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 31 · prototype

```
void UWindowTitleBarAreaSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586522)

<a id="sym-1590180"></a>

## UWindowTitleBarAreaSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 33 · prototype

```
EVerticalAlignment UWindowTitleBarAreaSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586523)

<a id="sym-1590181"></a>

## UWindowTitleBarAreaSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 36 · prototype

```
void UWindowTitleBarAreaSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586524)

<a id="sym-1590182"></a>

## UWindowTitleBarAreaSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 58 · prototype

```
void UWindowTitleBarAreaSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586525)

Комментарий исходника

```
~ UPanelSlot interface
```

<a id="sym-1590183"></a>

## UWindowTitleBarAreaSlot::BuildSlot

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 62 · prototype

```
void UWindowTitleBarAreaSlot::BuildSlot(TSharedRef<SWindowTitleBarArea> WindowTitleBarArea)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586518)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1590184"></a>

## UWindowTitleBarAreaSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/WindowTitleBarAreaSlot.h, строка 64 · prototype

```
void UWindowTitleBarAreaSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586526)

<a id="sym-1590185"></a>

## UWrapBox::GetInnerSlotPadding

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 54 · prototype

```
FVector2D UWrapBox::GetInnerSlotPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586535)

Комментарий исходника

```
Gets the inner slot padding goes between slots sharing borders
```

<a id="sym-1590186"></a>

## UWrapBox::SetInnerSlotPadding

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 58 · prototype

```
void UWrapBox::SetInnerSlotPadding(FVector2D InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586536)

Комментарий исходника

```
Sets the inner slot padding goes between slots sharing borders
```

<a id="sym-1590187"></a>

## UWrapBox::GetWrapSize

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 61 · prototype

```
float UWrapBox::GetWrapSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586537)

<a id="sym-1590188"></a>

## UWrapBox::SetWrapSize

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 64 · prototype

```
void UWrapBox::SetWrapSize(float InWrapSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586538)

<a id="sym-1590189"></a>

## UWrapBox::UseExplicitWrapSize

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 67 · prototype

```
bool UWrapBox::UseExplicitWrapSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586539)

<a id="sym-1590190"></a>

## UWrapBox::SetExplicitWrapSize

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 70 · prototype

```
void UWrapBox::SetExplicitWrapSize(bool bInExplicitWrapSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586540)

<a id="sym-1590191"></a>

## UWrapBox::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 73 · prototype

```
EHorizontalAlignment UWrapBox::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586541)

<a id="sym-1590192"></a>

## UWrapBox::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 77 · prototype

```
void UWrapBox::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586542)

<a id="sym-1590193"></a>

## UWrapBox::GetOrientation

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 80 · prototype

```
EOrientation UWrapBox::GetOrientation() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586543)

<a id="sym-1590194"></a>

## UWrapBox::SetOrientation

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 83 · prototype

```
void UWrapBox::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586544)

<a id="sym-1590195"></a>

## UWrapBox::AddChildToWrapBox

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 87 · prototype

```
UWrapBoxSlot * UWrapBox::AddChildToWrapBox(UWidget * Content)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586532)

<a id="sym-1590196"></a>

## UWrapBox::GetPaletteCategory

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 91 · prototype

```
const FText UWrapBox::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586545)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1590197"></a>

## UWrapBox::GetSlotClass

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 98 · prototype

```
UClass * UWrapBox::GetSlotClass() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586529)

Комментарий исходника

```
~ UPanelWidget
```

<a id="sym-1590198"></a>

## UWrapBox::OnSlotAdded

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 99 · prototype

```
void UWrapBox::OnSlotAdded(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586530)

<a id="sym-1590199"></a>

## UWrapBox::OnSlotRemoved

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 100 · prototype

```
void UWrapBox::OnSlotRemoved(UPanelSlot * Slot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586531)

<a id="sym-1590200"></a>

## UWrapBox::SynchronizeProperties

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 104 · prototype

```
void UWrapBox::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586534)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1590201"></a>

## UWrapBox::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 108 · prototype

```
void UWrapBox::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586528)

Комментарий исходника

```
~ UVisual interface
```

<a id="sym-1590202"></a>

## UWrapBox::RebuildWidget

Source/Runtime/UMG/Public/Components/WrapBox.h, строка 117 · prototype

```
TSharedRef<SWidget> UWrapBox::RebuildWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586533)

Комментарий исходника

```
~ UWidget interface
```

<a id="sym-1590203"></a>

## UWrapBoxSlot::GetPadding

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 57 · prototype

```
FMargin UWrapBoxSlot::GetPadding() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586549)

<a id="sym-1590204"></a>

## UWrapBoxSlot::SetPadding

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 60 · prototype

```
void UWrapBoxSlot::SetPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586550)

<a id="sym-1590205"></a>

## UWrapBoxSlot::DoesFillEmptySpace

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 62 · prototype

```
bool UWrapBoxSlot::DoesFillEmptySpace() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586551)

<a id="sym-1590206"></a>

## UWrapBoxSlot::SetFillEmptySpace

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 65 · prototype

```
void UWrapBoxSlot::SetFillEmptySpace(bool InbFillEmptySpace)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586552)

<a id="sym-1590207"></a>

## UWrapBoxSlot::GetFillSpanWhenLessThan

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 67 · prototype

```
float UWrapBoxSlot::GetFillSpanWhenLessThan() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586553)

<a id="sym-1590208"></a>

## UWrapBoxSlot::SetFillSpanWhenLessThan

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 70 · prototype

```
void UWrapBoxSlot::SetFillSpanWhenLessThan(float InFillSpanWhenLessThan)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586554)

<a id="sym-1590209"></a>

## UWrapBoxSlot::GetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 72 · prototype

```
EHorizontalAlignment UWrapBoxSlot::GetHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586555)

<a id="sym-1590210"></a>

## UWrapBoxSlot::SetHorizontalAlignment

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 75 · prototype

```
void UWrapBoxSlot::SetHorizontalAlignment(EHorizontalAlignment InHorizontalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586556)

<a id="sym-1590211"></a>

## UWrapBoxSlot::GetVerticalAlignment

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 77 · prototype

```
EVerticalAlignment UWrapBoxSlot::GetVerticalAlignment() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586557)

<a id="sym-1590212"></a>

## UWrapBoxSlot::SetVerticalAlignment

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 80 · prototype

```
void UWrapBoxSlot::SetVerticalAlignment(EVerticalAlignment InVerticalAlignment)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586558)

<a id="sym-1590213"></a>

## UWrapBoxSlot::DoesForceNewLine

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 82 · prototype

```
bool UWrapBoxSlot::DoesForceNewLine() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586559)

<a id="sym-1590214"></a>

## UWrapBoxSlot::SetNewLine

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 85 · prototype

```
void UWrapBoxSlot::SetNewLine(bool InForceNewLine)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586560)

<a id="sym-1590215"></a>

## UWrapBoxSlot::SynchronizeProperties

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 90 · prototype

```
void UWrapBoxSlot::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586561)

Комментарий исходника

```
UPanelSlot interface
```

<a id="sym-1590216"></a>

## UWrapBoxSlot::ReleaseSlateResources

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 93 · prototype

```
void UWrapBoxSlot::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586547)

<a id="sym-1590217"></a>

## UWrapBoxSlot::BuildSlot

Source/Runtime/UMG/Public/Components/WrapBoxSlot.h, строка 96 · prototype

```
void UWrapBoxSlot::BuildSlot(TSharedRef<SWrapBox> InWrapBox)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586548)

Комментарий исходника

```
Builds the underlying FSlot for the Slate layout panel.
```

<a id="sym-1590218"></a>

## IWidgetCompilerLog::Error

Source/Runtime/UMG/Public/Editor/WidgetCompilerLog.h, строка 18 · function

```
TSharedRef<FTokenizedMessage> IWidgetCompilerLog::Error(const FText & Message)
```

AST · строки 18–24

```
20 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Error);
21 Вызывает Line->AddToken(FTextToken::Create(Message))
22 Вызывает InternalLogMessage(Line)
23 Возвращает Line
```

<a id="sym-1590219"></a>

## IWidgetCompilerLog::Warning

Source/Runtime/UMG/Public/Editor/WidgetCompilerLog.h, строка 26 · function

```
TSharedRef<FTokenizedMessage> IWidgetCompilerLog::Warning(const FText & Message)
```

AST · строки 26–32

```
28 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Warning);
29 Вызывает Line->AddToken(FTextToken::Create(Message))
30 Вызывает InternalLogMessage(Line)
31 Возвращает Line
```

<a id="sym-1590220"></a>

## IWidgetCompilerLog::Note

Source/Runtime/UMG/Public/Editor/WidgetCompilerLog.h, строка 34 · function

```
TSharedRef<FTokenizedMessage> IWidgetCompilerLog::Note(const FText & Message)
```

AST · строки 34–40

```
36 Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Info);
37 Вызывает Line->AddToken(FTextToken::Create(Message))
38 Вызывает InternalLogMessage(Line)
39 Возвращает Line
```

<a id="sym-1590221"></a>

## IWidgetCompilerLog::GetContextClass

Source/Runtime/UMG/Public/Editor/WidgetCompilerLog.h, строка 42 · prototype

```
TSubclassOf<UUserWidget> IWidgetCompilerLog::GetContextClass() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590222"></a>

## IWidgetCompilerLog::InternalLogMessage

Source/Runtime/UMG/Public/Editor/WidgetCompilerLog.h, строка 45 · prototype

```
void IWidgetCompilerLog::InternalLogMessage(TSharedRef<FTokenizedMessage> & Message)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590223"></a>

## UContextDataWidgetExtension::FindData

Source/Runtime/UMG/Public/Extensions/ContextDataWidgetExtension.h, строка 19 · function

```
DataType * UContextDataWidgetExtension::FindData() const
```

AST · строки 19–22

```
21 Возвращает CastChecked<DataType>(FindData(DataType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-1590224"></a>

## UContextDataWidgetExtension::FindData

Source/Runtime/UMG/Public/Extensions/ContextDataWidgetExtension.h, строка 24 · function

```
UObject * UContextDataWidgetExtension::FindData(const UClass * Class) const
```

AST · строки 24–34

```
26 Перебор — for (UObject* Data : ContextData)
28   Если (Data && Data->IsA(Class))
30     Возвращает Data
33 Возвращает nullptr
```

<a id="sym-1590225"></a>

## UContextDataWidgetExtension::AddData

Source/Runtime/UMG/Public/Extensions/ContextDataWidgetExtension.h, строка 36 · function

```
void UContextDataWidgetExtension::AddData(UObject * Data)
```

AST · строки 36–43

```
39 Если (ensure(Data) && ensure(!FindData(Data->GetClass())))
41   Вызывает ContextData.Add(Data)
```

<a id="sym-1590226"></a>

## UUIComponent::FFieldNotificationClassDescriptor::ForEachField

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 32 · prototype

```
void UUIComponent::FFieldNotificationClassDescriptor::ForEachField(const UClass * Class,TFunctionRef<bool (UE::FieldNotification::FFieldId FielId)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1590227"></a>

## UUIComponent::Initialize

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 37 · prototype

```
void UUIComponent::Initialize(UWidget * Target)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586567)

Комментарий исходника

```
Called when the owner widget is initialized.
```

<a id="sym-1590228"></a>

## UUIComponent::PreConstruct

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 43 · prototype

```
void UUIComponent::PreConstruct(bool bIsDesignTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586568)

Комментарий исходника

```
Called when the owner widget is pre-constructed. Called in both Editor and runtime.
@param bIsDesignTime True when the Widget is constructed for design time
```

<a id="sym-1590229"></a>

## UUIComponent::Construct

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 48 · prototype

```
void UUIComponent::Construct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586569)

Комментарий исходника

```
Called when the owner widget is constructed.
```

<a id="sym-1590230"></a>

## UUIComponent::Destruct

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 53 · prototype

```
void UUIComponent::Destruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586570)

Комментарий исходника

```
Called when the owner widget is destructed.
```

<a id="sym-1590231"></a>

## UUIComponent::GraphRenamed

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 58 · prototype

```
void UUIComponent::GraphRenamed(UEdGraph * Graph,const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586571)

Комментарий исходника

```
Called when a graph owned by the user widget is renamed.
```

<a id="sym-1590232"></a>

## UUIComponent::GetOwner

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 64 · prototype

```
TWeakObjectPtr<UWidget> UUIComponent::GetOwner() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586572)

Комментарий исходника

```
Returns the Owner Widget this component is attached to.
 @returns The owner widget
```

<a id="sym-1590233"></a>

## UUIComponent::RebuildWidgetWithContent

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 71 · prototype

```
TSharedRef<SWidget> UUIComponent::RebuildWidgetWithContent(TSharedRef<SWidget> Content)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586578)

Комментарий исходника

```
Called when the OwnerWidget is Rebuilt to allow to build a more complex hierarchy between the owner parents and the Owner widget.
@param Content The Owner Widget Content.
@returns The SWidget that wraps the Content passed.
```

<a id="sym-1590234"></a>

## UUIComponent::AddFieldValueChangedDelegate

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 74 · prototype

```
FDelegateHandle UUIComponent::AddFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FFieldValueChangedDelegate InNewDelegate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586580)

Комментарий исходника

```
~ Begin INotifyFieldValueChanged Interface
```

<a id="sym-1590235"></a>

## UUIComponent::RemoveFieldValueChangedDelegate

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 75 · prototype

```
bool UUIComponent::RemoveFieldValueChangedDelegate(UE::FieldNotification::FFieldId InFieldId,FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586581)

<a id="sym-1590236"></a>

## UUIComponent::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 76 · prototype

```
int32 UUIComponent::RemoveAllFieldValueChangedDelegates(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586582)

<a id="sym-1590237"></a>

## UUIComponent::RemoveAllFieldValueChangedDelegates

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 77 · prototype

```
int32 UUIComponent::RemoveAllFieldValueChangedDelegates(UE::FieldNotification::FFieldId InFieldId,FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586583)

<a id="sym-1590238"></a>

## UUIComponent::BroadcastFieldValueChanged

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 78 · prototype

```
void UUIComponent::BroadcastFieldValueChanged(UE::FieldNotification::FFieldId InFieldId)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586584)

<a id="sym-1590239"></a>

## UUIComponent::GetFieldNotificationDescriptor

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 79 · prototype

```
const UE::FieldNotification::IClassDescriptor & UUIComponent::GetFieldNotificationDescriptor() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586585)

<a id="sym-1590240"></a>

## UUIComponent::IsDataValidForOwner

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 89 · prototype

```
EDataValidationResult UUIComponent::IsDataValidForOwner(const UWidget * OwnerWidget,FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586586)

Комментарий исходника

```
Called during asset validation to validate this component in the context of its owner widget.
Override to perform owner-aware validation. Calls IsDataValid by default.
@param OwnerWidget	The widget this component is attached to, or nullptr if it could not be resolved.
@param Context		The validation context to add errors/warnings to.
```

<a id="sym-1590241"></a>

## UUIComponent::OnInitialize

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 94 · prototype

```
void UUIComponent::OnInitialize()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586573)

<a id="sym-1590242"></a>

## UUIComponent::OnPreConstruct

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 95 · prototype

```
void UUIComponent::OnPreConstruct(bool bIsDesignTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586574)

<a id="sym-1590243"></a>

## UUIComponent::OnConstruct

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 96 · prototype

```
void UUIComponent::OnConstruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586575)

<a id="sym-1590244"></a>

## UUIComponent::OnDestruct

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 97 · prototype

```
void UUIComponent::OnDestruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586576)

<a id="sym-1590245"></a>

## UUIComponent::OnGraphRenamed

Source/Runtime/UMG/Public/Extensions/UIComponent.h, строка 98 · prototype

```
void UUIComponent::OnGraphRenamed(UEdGraph * Graph,const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586577)

<a id="sym-1590246"></a>

## FUIComponentTarget::FUIComponentTarget

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 25 · prototype

```
FUIComponentTarget::FUIComponentTarget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586587)

<a id="sym-1590247"></a>

## FUIComponentTarget::FUIComponentTarget

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 26 · prototype

```
FUIComponentTarget::FUIComponentTarget(UUIComponent * Component,FName InChildName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586588)

<a id="sym-1590248"></a>

## FUIComponentTarget::Resolve

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 29 · prototype

```
UE_API UWidget * FUIComponentTarget::Resolve(const class UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586589)

Комментарий исходника

```
Resolves the Widget ptr using it's name.
```

<a id="sym-1590249"></a>

## FUIComponentTarget::GetTargetName

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 30 · function

```
FName FUIComponentTarget::GetTargetName() const
```

AST · строки 30–30

```
30 Возвращает TargetName
```

<a id="sym-1590250"></a>

## FUIComponentTarget::SetTargetName

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 31 · prototype

```
void FUIComponentTarget::SetTargetName(FName NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586590)

<a id="sym-1590251"></a>

## FUIComponentTarget::GetComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 32 · function

```
UUIComponent * FUIComponentTarget::GetComponent() const
```

AST · строки 32–32

```
32 Возвращает Component
```

<a id="sym-1590252"></a>

## FUIComponentTarget::IsValid

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 33 · function

```
bool FUIComponentTarget::IsValid() const
```

AST · строки 33–33

```
33 Возвращает !TargetName.IsNone() && Component != nullptr
```

<a id="sym-1590253"></a>

## UUIComponentContainer::AddComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 56 · prototype

```
UE_API void UUIComponentContainer::AddComponent(FName TargetName,UUIComponent * Component)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586591)

<a id="sym-1590254"></a>

## UUIComponentContainer::RemoveComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 57 · prototype

```
UE_API void UUIComponentContainer::RemoveComponent(FName TargetName,UUIComponent * Component)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586592)

<a id="sym-1590255"></a>

## UUIComponentContainer::RemoveAllComponentsOfType

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 58 · prototype

```
UE_API void UUIComponentContainer::RemoveAllComponentsOfType(const UClass * ComponentClass,FName TargetName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586594)

<a id="sym-1590256"></a>

## UUIComponentContainer::RemoveAllComponentsFor

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 59 · prototype

```
UE_API void UUIComponentContainer::RemoveAllComponentsFor(FName TargetName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586596)

<a id="sym-1590257"></a>

## UUIComponentContainer::MoveComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 61 · prototype

```
UE_API void UUIComponentContainer::MoveComponent(FName TargetName,const UClass * ComponentClass,const UClass * RelativeToComponentClass,bool bMoveAfter)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586598)

<a id="sym-1590258"></a>

## UUIComponentContainer::GetComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 63 · prototype

```
UE_API UUIComponent * UUIComponentContainer::GetComponent(const UClass * ComponentClass,FName TargetName) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586599)

<a id="sym-1590259"></a>

## UUIComponentContainer::ForEachComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 65 · prototype

```
UE_API void UUIComponentContainer::ForEachComponent(TFunctionRef<void (UUIComponent *)> Predicate) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586600)

<a id="sym-1590260"></a>

## UUIComponentContainer::ForEachComponentTarget

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 66 · prototype

```
UE_API void UUIComponentContainer::ForEachComponentTarget(TFunctionRef<void (const FUIComponentTarget &)> Predicate) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586601)

<a id="sym-1590261"></a>

## UUIComponentContainer::InitializeComponents

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 68 · prototype

```
UE_API void UUIComponentContainer::InitializeComponents(const UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586602)

<a id="sym-1590262"></a>

## UUIComponentContainer::IsEmpty

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 70 · prototype

```
UE_API bool UUIComponentContainer::IsEmpty() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586603)

<a id="sym-1590263"></a>

## UUIComponentContainer::GetPropertyNameForComponent

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 72 · prototype

```
UE_API FName UUIComponentContainer::GetPropertyNameForComponent(const UUIComponent * Component,const FName & TargetName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586604)

<a id="sym-1590264"></a>

## UUIComponentContainer::RenameWidget

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 74 · prototype

```
UE_API void UUIComponentContainer::RenameWidget(const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586605)

<a id="sym-1590265"></a>

## UUIComponentContainer::CleanupUIComponents

Source/Runtime/UMG/Public/Extensions/UIComponentContainer.h, строка 75 · prototype

```
UE_API void UUIComponentContainer::CleanupUIComponents(const UWidgetTree * WidgetTree)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586607)

<a id="sym-1590266"></a>

## UUIComponentUserWidgetExtension::Initialize

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 26 · prototype

```
UE_API void UUIComponentUserWidgetExtension::Initialize()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586610)

<a id="sym-1590267"></a>

## UUIComponentUserWidgetExtension::PreConstruct

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 27 · prototype

```
UE_API void UUIComponentUserWidgetExtension::PreConstruct(bool bIsDesignTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586611)

<a id="sym-1590268"></a>

## UUIComponentUserWidgetExtension::Construct

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 28 · prototype

```
UE_API void UUIComponentUserWidgetExtension::Construct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586613)

<a id="sym-1590269"></a>

## UUIComponentUserWidgetExtension::Destruct

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 29 · prototype

```
UE_API void UUIComponentUserWidgetExtension::Destruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586615)

<a id="sym-1590270"></a>

## UUIComponentUserWidgetExtension::GetComponentsFor

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 31 · prototype

```
UE_API TArray<UUIComponent * > UUIComponentUserWidgetExtension::GetComponentsFor(UWidget * Target) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586626)

<a id="sym-1590271"></a>

## UUIComponentUserWidgetExtension::GetComponent

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 32 · prototype

```
UE_API UUIComponent * UUIComponentUserWidgetExtension::GetComponent(const UClass * ComponentClass,FName OwnerName) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586628)

<a id="sym-1590272"></a>

## UUIComponentUserWidgetExtension::InitializeContainer

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 34 · prototype

```
UE_API void UUIComponentUserWidgetExtension::InitializeContainer(UUIComponentContainer * InComponentContainer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586617)

<a id="sym-1590273"></a>

## UUIComponentUserWidgetExtension::IsContainerInitialized

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 35 · prototype

```
UE_API bool UUIComponentUserWidgetExtension::IsContainerInitialized() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586618)

<a id="sym-1590274"></a>

## UUIComponentUserWidgetExtension::InitializeInEditor

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 39 · prototype

```
UE_API void UUIComponentUserWidgetExtension::InitializeInEditor()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586620)

<a id="sym-1590275"></a>

## UUIComponentUserWidgetExtension::RenameWidget

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 41 · prototype

```
UE_API void UUIComponentUserWidgetExtension::RenameWidget(const FName & OldVarName,const FName & NewVarName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586621)

<a id="sym-1590276"></a>

## UUIComponentUserWidgetExtension::CreateAndAddComponent

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 44 · prototype

```
UE_API void UUIComponentUserWidgetExtension::CreateAndAddComponent(UUIComponent * ArchetypeComponent,FName OwnerName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586622)

Комментарий исходника

```
Used only to create a Component on the PreviewWidget in the editor, based on the Component Archetype object in the WidgetBlueprint.
```

<a id="sym-1590277"></a>

## UUIComponentUserWidgetExtension::RemoveComponent

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 46 · prototype

```
UE_API void UUIComponentUserWidgetExtension::RemoveComponent(const UClass * ComponentClass,FName OwnerName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586623)

<a id="sym-1590278"></a>

## UUIComponentUserWidgetExtension::CleanupComponents

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 48 · prototype

```
UE_API void UUIComponentUserWidgetExtension::CleanupComponents()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586624)

<a id="sym-1590279"></a>

## UUIComponentUserWidgetExtension::MoveComponent

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 50 · prototype

```
UE_API void UUIComponentUserWidgetExtension::MoveComponent(FName OwnerName,const UClass * ComponentClass,const UClass * RelativeToComponentClass,bool bMoveAfter)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586625)

<a id="sym-1590280"></a>

## UUIComponentUserWidgetExtension::InitializeComponents

Source/Runtime/UMG/Public/Extensions/UIComponentUserWidgetExtension.h, строка 55 · prototype

```
void UUIComponentUserWidgetExtension::InitializeComponents()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586619)

<a id="sym-1590281"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::Initialize

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 26 · prototype

```
UE_API void UUIComponentWidgetBlueprintGeneratedClassExtension::Initialize(UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586636)

<a id="sym-1590282"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeContainer

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 28 · prototype

```
UE_API void UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeContainer(UUIComponentContainer * InComponentContainer)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586635)

<a id="sym-1590283"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::PreConstruct

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 30 · prototype

```
UE_API void UUIComponentWidgetBlueprintGeneratedClassExtension::PreConstruct(UUserWidget * UserWidget,bool IsDesignTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586637)

<a id="sym-1590284"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeInEditor

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 33 · prototype

```
UE_API void UUIComponentWidgetBlueprintGeneratedClassExtension::InitializeInEditor(UUserWidget * UserWidget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586632)

<a id="sym-1590285"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyAllWidgetsExists

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 34 · prototype

```
UE_API bool UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyAllWidgetsExists(const UWidgetTree * WidgetTree) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586633)

<a id="sym-1590286"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::DuplicateContainer

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 38 · prototype

```
UUIComponentContainer * UUIComponentWidgetBlueprintGeneratedClassExtension::DuplicateContainer(UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586629)

<a id="sym-1590287"></a>

## UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyContainer

Source/Runtime/UMG/Public/Extensions/UIComponentWidgetBlueprintGeneratedClassExtension.h, строка 39 · prototype

```
bool UUIComponentWidgetBlueprintGeneratedClassExtension::VerifyContainer(const UUserWidget * UserWidget) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586630)

<a id="sym-1590288"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/UMG/Public/Extensions/UIComponents/NavigationUIComponent.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnNavigationTransition,EUINavigation,Type,UWidget *,OldFocusedWidget,UWidget *,NewFocusedWidget)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationTransition,EUINavigation,Type,UWidget *,OldFocusedWidget,UWidget *,NewFocusedWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1590289"></a>

## UNavigationUIComponent::OnConstruct

Source/Runtime/UMG/Public/Extensions/UIComponents/NavigationUIComponent.h, строка 26 · prototype

```
void UNavigationUIComponent::OnConstruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586642)

<a id="sym-1590290"></a>

## UNavigationUIComponent::OnDestruct

Source/Runtime/UMG/Public/Extensions/UIComponents/NavigationUIComponent.h, строка 27 · prototype

```
void UNavigationUIComponent::OnDestruct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586643)

<a id="sym-1590291"></a>

## UNavigationUIComponent::OnGraphRenamed

Source/Runtime/UMG/Public/Extensions/UIComponents/NavigationUIComponent.h, строка 28 · prototype

```
void UNavigationUIComponent::OnGraphRenamed(UEdGraph * Graph,const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586644)

<a id="sym-1590292"></a>

## UNavigationUIComponent::HandleNavigationTransition

Source/Runtime/UMG/Public/Extensions/UIComponents/NavigationUIComponent.h, строка 30 · prototype

```
void UNavigationUIComponent::HandleNavigationTransition(const FNavigationTransition & NavigationTransition)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586645)

<a id="sym-1590293"></a>

## UUserWidgetExtension::InitializeInEditor

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 27 · function

```
void UUserWidgetExtension::InitializeInEditor()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1590294"></a>

## UUserWidgetExtension::Initialize

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 31 · function

```
void UUserWidgetExtension::Initialize()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1590295"></a>

## UUserWidgetExtension::PreConstruct

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 36 · function

```
void UUserWidgetExtension::PreConstruct(bool bIsDesignTime)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1590296"></a>

## UUserWidgetExtension::Construct

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 41 · function

```
void UUserWidgetExtension::Construct()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1590297"></a>

## UUserWidgetExtension::Destruct

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 46 · function

```
void UUserWidgetExtension::Destruct()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1590298"></a>

## UUserWidgetExtension::RequiresTick

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 51 · function

```
bool UUserWidgetExtension::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1590299"></a>

## UUserWidgetExtension::Tick

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 60 · function

```
void UUserWidgetExtension::Tick(const FGeometry & MyGeometry,float InDeltaTime)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1590300"></a>

## UUserWidgetExtension::GetUserWidget

Source/Runtime/UMG/Public/Extensions/UserWidgetExtension.h, строка 65 · function

```
UUserWidget * UUserWidgetExtension::GetUserWidget() const
```

Возвращает результат GetOuterUUserWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает GetOuterUUserWidget()
```

<a id="sym-1590301"></a>

## UWidgetBlueprintGeneratedClassExtension::InitializeInEditor

Source/Runtime/UMG/Public/Extensions/WidgetBlueprintGeneratedClassExtension.h, строка 23 · function

```
void UWidgetBlueprintGeneratedClassExtension::InitializeInEditor(UUserWidget * UserWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1590302"></a>

## UWidgetBlueprintGeneratedClassExtension::Initialize

Source/Runtime/UMG/Public/Extensions/WidgetBlueprintGeneratedClassExtension.h, строка 29 · function

```
void UWidgetBlueprintGeneratedClassExtension::Initialize(UUserWidget * UserWidget)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1590303"></a>

## UWidgetBlueprintGeneratedClassExtension::PreConstruct

Source/Runtime/UMG/Public/Extensions/WidgetBlueprintGeneratedClassExtension.h, строка 31 · function

```
void UWidgetBlueprintGeneratedClassExtension::PreConstruct(UUserWidget * UserWidget,bool IsDesignTime)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1590304"></a>

## UWidgetBlueprintGeneratedClassExtension::Construct

Source/Runtime/UMG/Public/Extensions/WidgetBlueprintGeneratedClassExtension.h, строка 36 · function

```
void UWidgetBlueprintGeneratedClassExtension::Construct(UUserWidget * UserWidget)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1590305"></a>

## UWidgetBlueprintGeneratedClassExtension::Destruct

Source/Runtime/UMG/Public/Extensions/WidgetBlueprintGeneratedClassExtension.h, строка 41 · function

```
void UWidgetBlueprintGeneratedClassExtension::Destruct(UUserWidget * UserWidget)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1590306"></a>

## FieldIdHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldId.h, строка 9 · function

```
void FieldIdHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590307"></a>

## TriggerFieldIdHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldId.h, строка 13 · function

```
void TriggerFieldIdHeaderDeprecatedWarning()
```

Передаёт управление FieldIdHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FieldIdHeaderDeprecatedWarning()
```

<a id="sym-1590308"></a>

## FieldMulticastDelegateHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldMulticastDelegate.h, строка 9 · function

```
void FieldMulticastDelegateHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590309"></a>

## TriggerFieldMulticastDelegateHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldMulticastDelegate.h, строка 13 · function

```
void TriggerFieldMulticastDelegateHeaderDeprecatedWarning()
```

Передаёт управление FieldMulticastDelegateHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FieldMulticastDelegateHeaderDeprecatedWarning()
```

<a id="sym-1590310"></a>

## FieldNotificationDeclarationHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldNotificationDeclaration.h, строка 9 · function

```
void FieldNotificationDeclarationHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590311"></a>

## TriggerFieldNotificationDeclarationHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldNotificationDeclaration.h, строка 13 · function

```
void TriggerFieldNotificationDeclarationHeaderDeprecatedWarning()
```

Передаёт управление FieldNotificationDeclarationHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FieldNotificationDeclarationHeaderDeprecatedWarning()
```

<a id="sym-1590312"></a>

## FieldNotificationHelpersHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldNotificationHelpers.h, строка 9 · function

```
void FieldNotificationHelpersHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590313"></a>

## TriggerFieldNotificationHelpersHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldNotificationHelpers.h, строка 13 · function

```
void TriggerFieldNotificationHelpersHeaderDeprecatedWarning()
```

Передаёт управление FieldNotificationHelpersHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FieldNotificationHelpersHeaderDeprecatedWarning()
```

<a id="sym-1590314"></a>

## FieldVariantHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldVariant.h, строка 9 · function

```
void FieldVariantHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590315"></a>

## TriggerFieldVariantHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/FieldVariant.h, строка 13 · function

```
void TriggerFieldVariantHeaderDeprecatedWarning()
```

Передаёт управление FieldVariantHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FieldVariantHeaderDeprecatedWarning()
```

<a id="sym-1590316"></a>

## IClassDescriptorHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/IClassDescriptor.h, строка 9 · function

```
void IClassDescriptorHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590317"></a>

## TriggerIClassDescriptorHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/IClassDescriptor.h, строка 13 · function

```
void TriggerIClassDescriptorHeaderDeprecatedWarning()
```

Передаёт управление IClassDescriptorHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает IClassDescriptorHeaderDeprecatedWarning()
```

<a id="sym-1590318"></a>

## IFieldValueChangedHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/IFieldValueChanged.h, строка 9 · function

```
void IFieldValueChangedHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1590319"></a>

## TriggerIFieldValueChangedHeaderDeprecatedWarning

Source/Runtime/UMG/Public/FieldNotification/IFieldValueChanged.h, строка 13 · function

```
void TriggerIFieldValueChangedHeaderDeprecatedWarning()
```

Передаёт управление IFieldValueChangedHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает IFieldValueChangedHeaderDeprecatedWarning()
```

<a id="sym-1590320"></a>

## SMeshWidget::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 26 · function

```
SMeshWidget::SLATE_BEGIN_ARGS(SMeshWidget)
```

AST · строки 26–28

```
27 Инициализирует — : _MeshData(nullptr)
28 Пустое тело функции.
```

<a id="sym-1590321"></a>

## SMeshWidget::SLATE_ARGUMENT

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 30 · prototype

```
SMeshWidget::SLATE_ARGUMENT(USlateVectorArtData *,MeshData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The StaticMesh asset that should be drawn.
```

<a id="sym-1590322"></a>

## SMeshWidget::AddMesh

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 40 · prototype

```
uint32 SMeshWidget::AddMesh(USlateVectorArtData & InMeshData)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586648)

Комментарий исходника

```
Draw the InStaticMesh when this widget paints.

@return the Index of the mesh data that was added; cache this value for use with @see FRenderRun.
```

<a id="sym-1590323"></a>

## SMeshWidget::AddMeshWithInstancing

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 43 · prototype

```
uint32 SMeshWidget::AddMeshWithInstancing(USlateVectorArtData & InMeshData,int32 InitialBufferSize=1)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586649)

Комментарий исходника

```
Much like AddMesh, but also enables instancing support for this MeshId.
```

<a id="sym-1590324"></a>

## SMeshWidget::ConvertToMID

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 52 · prototype

```
UMaterialInstanceDynamic * SMeshWidget::ConvertToMID(uint32 MeshId)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586650)

Комментарий исходника

```
Switch from static material to material instance dynamic.

@param MeshId    The index of the mesh; returned from AddMesh.

@return The MID for this Asset on which parameters can be set.
```

<a id="sym-1590325"></a>

## SMeshWidget::ClearRuns

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 55 · prototype

```
void SMeshWidget::ClearRuns(int32 NumRuns)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586651)

Комментарий исходника

```
Discard any previous runs and reserve space for new render runs if needed.
```

<a id="sym-1590326"></a>

## SMeshWidget::AddRenderRun

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 65 · function

```
void SMeshWidget::AddRenderRun(uint32 InMeshIndex,uint32 InInstanceOffset,uint32 InNumInstances)
```

AST · строки 65–68

```
67 Вызывает RenderRuns.Add(FRenderRun(InMeshIndex, InInstanceOffset, InNumInstances))
```

<a id="sym-1590327"></a>

## SMeshWidget::EnableInstancing

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 71 · prototype

```
void SMeshWidget::EnableInstancing(uint32 MeshId,int32 InitialSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586652)

Комментарий исходника

```
Enable hardware instancing
```

<a id="sym-1590328"></a>

## SMeshWidget::UpdatePerInstanceBuffer

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 74 · prototype

```
void SMeshWidget::UpdatePerInstanceBuffer(uint32 MeshId,FSlateInstanceBufferData & Data)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586653)

Комментарий исходника

```
Updates the per instance buffer. Automatically enables hardware instancing.
```

<a id="sym-1590329"></a>

## SMeshWidget::OnPaint

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 78 · prototype

```
int32 SMeshWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586654)

Комментарий исходника

```
BEGIN SLeafWidget interface
```

<a id="sym-1590330"></a>

## SMeshWidget::ComputeDesiredSize

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 79 · prototype

```
FVector2D SMeshWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586655)

<a id="sym-1590331"></a>

## SMeshWidget::AddReferencedObjects

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 83 · prototype

```
void SMeshWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586656)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-1590332"></a>

## SMeshWidget::GetReferencerName

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 84 · prototype

```
FString SMeshWidget::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586657)

<a id="sym-1590333"></a>

## SMeshWidget::PushUpdate

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 88 · prototype

```
void SMeshWidget::PushUpdate(uint32 VectorArtId,SMeshWidget & Widget,const FVector2D & Position,float Scale,uint32 BaseAddress)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586658)

<a id="sym-1590334"></a>

## SMeshWidget::PushUpdate

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 89 · prototype

```
void SMeshWidget::PushUpdate(uint32 VectorArtId,SMeshWidget & Widget,const FVector2D & Position,float Scale,float OptionalFloat=0)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586659)

<a id="sym-1590335"></a>

## SMeshWidget::FRenderRun::FRenderRun

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 111 · function

```
SMeshWidget::FRenderRun::FRenderRun(uint32 InMeshIndex,uint32 InInstanceOffset,uint32 InNumInstances)
```

AST · строки 111–116

```
112 Инициализирует — : MeshIndex(InMeshIndex) , InstanceOffset(InInstanceOffset) , NumInstances(InNumInstances)
115 Пустое тело функции.
```

<a id="sym-1590336"></a>

## SMeshWidget::FRenderRun::GetMeshIndex

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 118 · function

```
uint32 SMeshWidget::FRenderRun::GetMeshIndex() const
```

AST · строки 118–118

```
118 Возвращает MeshIndex
```

<a id="sym-1590337"></a>

## SMeshWidget::FRenderRun::GetInstanceOffset

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 119 · function

```
uint32 SMeshWidget::FRenderRun::GetInstanceOffset() const
```

AST · строки 119–119

```
119 Возвращает InstanceOffset
```

<a id="sym-1590338"></a>

## SMeshWidget::FRenderRun::GetNumInstances

Source/Runtime/UMG/Public/Slate/SMeshWidget.h, строка 120 · function

```
uint32 SMeshWidget::FRenderRun::GetNumInstances() const
```

AST · строки 120–120

```
120 Возвращает NumInstances
```

<a id="sym-1590339"></a>

## IObjectTableRow::GetOwningListView

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 20 · prototype

```
UListViewBase * IObjectTableRow::GetOwningListView() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590340"></a>

## IObjectTableRow::GetUserWidget

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 21 · prototype

```
UUserWidget * IObjectTableRow::GetUserWidget() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590341"></a>

## IObjectTableRow::ObjectRowFromUserWidget

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 23 · function

```
TSharedPtr<const IObjectTableRow> IObjectTableRow::ObjectRowFromUserWidget(const UUserWidget * RowUserWidget)
```

AST · строки 23–31

```
25 Объявляет — TWeakPtr<const IObjectTableRow>* ObjectRow = ObjectRowsByUserWidget.Find(RowUserWidget);
26 Если (ObjectRow && ObjectRow->IsValid())
28   Возвращает ObjectRow->Pin()
30 Возвращает nullptr
```

<a id="sym-1590342"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 39 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRowHovered,UUserWidget &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRowHovered,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1590343"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 40 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(TOptional<EItemDropZone>,FOnObjectRowCanAcceptDrop,const FDragDropEvent &,EItemDropZone,UUserWidget &)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FOnObjectRowCanAcceptDrop,const FDragDropEvent &,EItemDropZone,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1590344"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnObjectRowAcceptDrop,const FDragDropEvent &,EItemDropZone,UUserWidget &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnObjectRowAcceptDrop,const FDragDropEvent &,EItemDropZone,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1590345"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 42 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(UDragDropOperation *,FOnObjectRowDragDetected,const FGeometry &,const FPointerEvent &,UUserWidget &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (UDragDropOperation *,FOnObjectRowDragDetected,const FGeometry &,const FPointerEvent &,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1590346"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 43 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnObjectRowDragEnter,FDragDropEvent const &,UUserWidget &)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectRowDragEnter,FDragDropEvent const &,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1590347"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 44 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnObjectRowDragLeave,FDragDropEvent const &,UUserWidget &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectRowDragLeave,FDragDropEvent const &,UUserWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1590348"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 45 · prototype

```
DECLARE_DELEGATE_OneParam(FOnObjectRowDragCancelled,const FDragDropEvent &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectRowDragCancelled,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1590349"></a>

## SObjectTableRow::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 63 · function

```
SObjectTableRow::SLATE_BEGIN_ARGS(SObjectTableRow<ItemType>)
```

AST · строки 63–66

```
64 Инициализирует — :_bAllowDragging(true) ,_bAllowDragDrop(false)
66 Пустое тело функции.
```

<a id="sym-1590350"></a>

## SObjectTableRow::Construct

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 84 · function

```
void SObjectTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,UUserWidget & InWidgetObject,UListViewBase * InOwnerListView=nullptr)
```

AST · строки 84–125

```
86 Объявляет — TSharedPtr<SWidget> ContentWidget;
88 Если (ensureMsgf(InWidgetObject.Implements<UUserListEntry>(), TEXT("Any UserWidget generated as a table row must implement the IUserListEntry interface")))
90   Вызывает ObjectRowsByUserWidget.Add(&InWidgetObject, SharedThis(this))
92   Записывает в OwnerListView значение InOwnerListView
93   Записывает в OwnerTablePtr значение StaticCastSharedRef<SListView<ItemType>>(InOwnerTableView)
95   Записывает в bAllowDragging значение InArgs._bAllowDragging
96   Записывает в bAllowDragDrop значение InArgs._bAllowDragDrop
97   Записывает в bAllowKeepPreselectedItems значение InArgs._bAllowKeepPreselectedItems
98   Записывает в OnHovered значение InArgs._OnHovered
99   Записывает в OnUnhovered значение InArgs._OnUnhovered
100   Записывает в OnRowCanAcceptDrop значение InArgs._OnRowCanAcceptDrop
101   Записывает в OnRowAcceptDrop значение InArgs._OnRowAcceptDrop
102   Записывает в OnRowDragDetected значение InArgs._OnRowDragDetected
103   Записывает в OnRowDragLeave значение InArgs._OnRowDragLeave
104   Записывает в OnRowDragEnter значение InArgs._OnRowDragEnter
105   Записывает в OnRowDragCancelled значение InArgs._OnRowDragCancelled
106   Записывает в ContentWidget значение InArgs._Content.Widget
108 Иначе
110   Записывает в ContentWidget значение SNew(STextBlock) .Text(NSLOCTEXT("SObjectTableRow", "InvalidWidgetClass", "Any UserWidget generated as a table row must implement the IUserListEntry interface"))
114 Вызывает SObjectWidget::Construct( SObjectWidget::FArguments() .Content() [ ContentWidget.ToSharedRef() ], &InWidgetObject)
124 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SObjectTableRow::DetectItemSelectionChanged))
```

<a id="sym-1590351"></a>

## SObjectTableRow::~SObjectTableRow

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 127 · function

```
SObjectTableRow::~SObjectTableRow()
```

Передаёт управление ObjectRowsByUserWidget.Remove с аргументами WidgetObject. Сам вызов записан как отдельная инструкция.

AST · строки 127–131

```
130 Вызывает ObjectRowsByUserWidget.Remove(WidgetObject)
```

<a id="sym-1590352"></a>

## SObjectTableRow::GetUserWidget

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 133 · function

```
UUserWidget * SObjectTableRow::GetUserWidget() const
```

AST · строки 133–136

```
135 Возвращает WidgetObject
```

<a id="sym-1590353"></a>

## SObjectTableRow::GetOwningListView

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 138 · function

```
UListViewBase * SObjectTableRow::GetOwningListView() const
```

AST · строки 138–145

```
140 Если (OwnerListView.IsValid())
142   Возвращает OwnerListView.Get()
144 Возвращает nullptr
```

<a id="sym-1590354"></a>

## SObjectTableRow::DetectItemSelectionChanged

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 147 · function

```
EActiveTimerReturnType SObjectTableRow::DetectItemSelectionChanged(double InCurrentTime,float InDeltaTime)
```

AST · строки 147–151

```
149 Вызывает DetectItemSelectionChanged()
150 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1590355"></a>

## SObjectTableRow::NotifyItemExpansionChanged

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 153 · function

```
void SObjectTableRow::NotifyItemExpansionChanged(bool bIsExpanded)
```

AST · строки 153–159

```
155 Если (WidgetObject)
157   Вызывает IUserListEntry::UpdateItemExpansion(*WidgetObject, bIsExpanded)
```

<a id="sym-1590356"></a>

## SObjectTableRow::InitializeRow

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 162 · function

```
void SObjectTableRow::InitializeRow()
```

AST · строки 162–169

```
165 Если (WidgetObject && !WidgetObject->IsDesignTime())
167   Вызывает InitializeObjectRow()
```

<a id="sym-1590357"></a>

## SObjectTableRow::ResetRow

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 171 · function

```
void SObjectTableRow::ResetRow()
```

AST · строки 171–177

```
173 Если (WidgetObject && !WidgetObject->IsDesignTime())
175   Вызывает ResetObjectRow()
```

<a id="sym-1590358"></a>

## SObjectTableRow::AsWidget

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 179 · function

```
TSharedRef<SWidget> SObjectTableRow::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает SharedThis(this)
```

<a id="sym-1590359"></a>

## SObjectTableRow::SetIndexInList

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 183 · function

```
void SObjectTableRow::SetIndexInList(int32 InIndexInList)
```

Выполняет присваивание IndexInList из InIndexInList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в IndexInList значение InIndexInList
```

<a id="sym-1590360"></a>

## SObjectTableRow::GetIndexInList

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 187 · function

```
int32 SObjectTableRow::GetIndexInList()
```

AST · строки 187–190

```
189 Возвращает IndexInList
```

<a id="sym-1590361"></a>

## SObjectTableRow::GetContent

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 191 · function

```
TSharedPtr<SWidget> SObjectTableRow::GetContent()
```

Возвращает результат ChildSlot.GetChildAt с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает ChildSlot.GetChildAt(0)
```

<a id="sym-1590362"></a>

## SObjectTableRow::GetIndentLevel

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 195 · function

```
int32 SObjectTableRow::GetIndentLevel() const
```

AST · строки 195–199

```
197 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
198 Возвращает OwnerTable ? OwnerTable->Private_GetNestingDepth(IndexInList) : 0
```

<a id="sym-1590363"></a>

## SObjectTableRow::DoesItemHaveChildren

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 200 · function

```
int32 SObjectTableRow::DoesItemHaveChildren() const
```

AST · строки 200–204

```
202 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
203 Возвращает OwnerTable ? OwnerTable->Private_DoesItemHaveChildren(IndexInList) : 0
```

<a id="sym-1590364"></a>

## SObjectTableRow::Private_OnExpanderArrowShiftClicked

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 205 · function

```
void SObjectTableRow::Private_OnExpanderArrowShiftClicked()
```

AST · строки 205–208

```
206 Пустое тело функции.
```

<a id="sym-1590365"></a>

## SObjectTableRow::GetSelectionMode

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 209 · function

```
ESelectionMode::Type SObjectTableRow::GetSelectionMode() const
```

AST · строки 209–213

```
211 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
212 Возвращает OwnerTable ? OwnerTable->Private_GetSelectionMode() : ESelectionMode::None
```

<a id="sym-1590366"></a>

## SObjectTableRow::GetRowSizeForColumn

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 214 · function

```
FVector2D SObjectTableRow::GetRowSizeForColumn(const FName & InColumnName) const
```

AST · строки 214–217

```
216 Возвращает FVector2D::ZeroVector
```

<a id="sym-1590367"></a>

## SObjectTableRow::IsItemExpanded

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 219 · function

```
bool SObjectTableRow::IsItemExpanded() const
```

AST · строки 219–229

```
221 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
222 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
223 Если (MyItemPtr)
225   Возвращает OwnerTable->Private_IsItemExpanded(*MyItemPtr)
228 Возвращает false
```

<a id="sym-1590368"></a>

## SObjectTableRow::ToggleExpansion

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 231 · function

```
void SObjectTableRow::ToggleExpansion()
```

AST · строки 231–241

```
233 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
234 Если (OwnerTable && OwnerTable->Private_DoesItemHaveChildren(IndexInList))
236   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable.ToSharedRef()))
238     Вызывает OwnerTable->Private_SetItemExpansion(*MyItemPtr, !OwnerTable->Private_IsItemExpanded(*MyItemPtr))
```

<a id="sym-1590369"></a>

## SObjectTableRow::IsItemSelected

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 243 · function

```
bool SObjectTableRow::IsItemSelected() const
```

AST · строки 243–253

```
245 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
246 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
247 Если (MyItemPtr)
249   Возвращает OwnerTable->Private_IsItemSelected(*MyItemPtr)
252 Возвращает false
```

<a id="sym-1590370"></a>

## SObjectTableRow::GetWiresNeededByDepth

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 255 · function

```
TBitArray<> SObjectTableRow::GetWiresNeededByDepth() const
```

AST · строки 255–259

```
257 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
258 Возвращает OwnerTable ? OwnerTable->Private_GetWiresNeededByDepth(IndexInList) : TBitArray<>()
```

<a id="sym-1590371"></a>

## SObjectTableRow::IsLastChild

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 261 · function

```
bool SObjectTableRow::IsLastChild() const
```

AST · строки 261–265

```
263 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
264 Возвращает OwnerTable ? OwnerTable->Private_IsLastChild(IndexInList) : true
```

<a id="sym-1590372"></a>

## SObjectTableRow::SupportsKeyboardFocus

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 270 · function

```
bool SObjectTableRow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 270–273

```
272 Возвращает true
```

<a id="sym-1590373"></a>

## SObjectTableRow::OnMouseEnter

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 275 · function

```
void SObjectTableRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 275–282

```
277 Вызывает SObjectWidget::OnMouseEnter(MyGeometry, MouseEvent)
278 Если (WidgetObject && OnHovered.IsBound())
280   Вызывает OnHovered.ExecuteIfBound(*WidgetObject)
```

<a id="sym-1590374"></a>

## SObjectTableRow::OnMouseLeave

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 284 · function

```
void SObjectTableRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 284–291

```
286 Вызывает SObjectWidget::OnMouseLeave(MouseEvent)
287 Если (WidgetObject && OnUnhovered.IsBound())
289   Вызывает OnUnhovered.ExecuteIfBound(*WidgetObject)
```

<a id="sym-1590375"></a>

## SObjectTableRow::OnMouseButtonDoubleClick

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 293 · function

```
FReply SObjectTableRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 293–306

```
295 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
297   Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
298   Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
299   Если (MyItemPtr)
301     Вызывает OwnerTable->Private_OnItemDoubleClicked(*MyItemPtr)
302     Возвращает FReply::Handled()
305 Возвращает FReply::Unhandled()
```

<a id="sym-1590376"></a>

## SObjectTableRow::OnTouchStarted

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 308 · function

```
FReply SObjectTableRow::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 308–315

```
311 Записывает в bProcessingSelectionTouch значение true
313 Возвращает FReply::Handled() .DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1590377"></a>

## SObjectTableRow::OnTouchEnded

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 317 · function

```
FReply SObjectTableRow::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 317–363

```
319 Объявляет — FReply Reply = SObjectWidget::OnTouchEnded(MyGeometry, InTouchEvent);
321 Если (bProcessingSelectionTouch)
323   Записывает в bProcessingSelectionTouch значение false
324   Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
325   Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
326   Если (MyItemPtr)
328     Если (IsItemSelectable())
330       Объявляет — ESelectionMode::Type SelectionMode = GetSelectionMode();
331       Если (SelectionMode != ESelectionMode::None)
333         Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(*MyItemPtr);
334         Если (!bIsSelected)
336           Если (SelectionMode != ESelectionMode::Multi)
338             Вызывает OwnerTable->Private_ClearSelection()
340           Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
341           Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
343           Записывает в Reply значение FReply::Handled()
345         Иначе
345           Если (SelectionMode == ESelectionMode::SingleToggle || SelectionMode == ESelectionMode::Multi)
347             Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
348             Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
350             Записывает в Reply значение FReply::Handled()
355     Если (OwnerTable->Private_OnItemClicked(*MyItemPtr))
357       Записывает в Reply значение FReply::Handled()
362 Возвращает Reply
```

<a id="sym-1590378"></a>

## SObjectTableRow::OnDragDetected

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 365 · function

```
FReply SObjectTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 365–425

```
367 Объявляет — FReply Reply = FReply::Unhandled();
369 Если (bAllowDragging || bAllowDragDrop)
371   Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
373   Если (bProcessingSelectionTouch)
375     Записывает в bProcessingSelectionTouch значение false
376     Возвращает OwnerTable ? FReply::Handled().CaptureMouse(OwnerTable->AsWidget()) : FReply::Unhandled()
379   Иначе
379     Если (HasMouseCapture() && bChangedSelectionOnMouseDown)
382       Записывает в bDragWasDetected значение true
384       Если (OwnerTable)
386         Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
390   Записывает в Reply значение SObjectWidget::OnDragDetected(MyGeometry, MouseEvent)
391   Если (!Reply.IsEventHandled() && bAllowDragDrop)
393     Если (OnRowDragDetected.IsBound() && WidgetObject)
396       Объявляет — UDragDropOperation* Operation = OnRowDragDetected.Execute(MyGeometry, MouseEvent, *WidgetObject);
397       Если (Operation)
400         Вызывает IUserListEntry::UpdateEntryDragOverState(*WidgetObject, true)
402         Объявляет — FVector2D ScreenCursorPos = MouseEvent.GetScreenSpacePosition();
403         Объявляет — FVector2D ScreenDragPosition = MyGeometry.GetAbsolutePosition();
404         Объявляет — float DPIScale = UWidgetLayoutLibrary::GetViewportScale(WidgetObject);
405         Объявляет — uint32 PointerIndex = MouseEvent.GetPointerIndex();
407         Объявляет — TSharedRef<FUMGDragDropOp> DragDropOp = FUMGDragDropOp::New(Operation, PointerIndex, ScreenCursorPos, ScreenDragPosition, DPIScale, SharedThis(this));
411         Объявляет — UUserWidget* DragVisualWidget = Cast<UUserWidget>(Operation->DefaultDragVisual.Get());
412         Если (DragVisualWidget && DragVisualWidget->Implements<UUserObjectListEntry>())
414           Вызывает IUserObjectListEntry::SetListItemObject(*DragVisualWidget, Operation->Payload)
417         Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
419       Возвращает FReply::Unhandled()
423 Записывает в bProcessingSelectionTouch значение false
424 Возвращает Reply
```

<a id="sym-1590379"></a>

## SObjectTableRow::OnDragEnter

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 427 · function

```
void SObjectTableRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 427–436

```
429 Вызывает SObjectWidget::OnDragEnter(MyGeometry, DragDropEvent)
431 Если (WidgetObject && OnRowDragEnter.IsBound())
433   Вызывает IUserListEntry::UpdateEntryDragOverState(*WidgetObject, true)
434   Вызывает OnRowDragEnter.Execute(DragDropEvent, *WidgetObject)
```

<a id="sym-1590380"></a>

## SObjectTableRow::OnDragLeave

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 438 · function

```
void SObjectTableRow::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

AST · строки 438–450

```
440 Вызывает SObjectWidget::OnDragLeave(DragDropEvent)
443 Записывает в ItemDropZone значение NullOpt
445 Если (WidgetObject && OnRowDragLeave.IsBound())
447   Вызывает IUserListEntry::UpdateEntryDragOverState(*WidgetObject, false)
448   Вызывает OnRowDragLeave.Execute(DragDropEvent, *WidgetObject)
```

<a id="sym-1590381"></a>

## SObjectTableRow::ZoneFromPointerPosition

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 453 · function

```
EItemDropZone SObjectTableRow::ZoneFromPointerPosition(UE::Slate::FDeprecateVector2DParameter LocalPointerPos,UE::Slate::FDeprecateVector2DParameter LocalSize,EOrientation Orientation)
```

AST · строки 453–471

```
455 Объявляет — const float PointerPos = Orientation == EOrientation::Orient_Horizontal ? LocalPointerPos.X : LocalPointerPos.Y;
456 Объявляет — const float Size = Orientation == EOrientation::Orient_Horizontal ? LocalSize.X : LocalSize.Y;
458 Объявляет — const float ZoneBoundarySu = FMath::Clamp(Size * 0.25f, 3.0f, 10.0f);
459 Если (PointerPos < ZoneBoundarySu)
461   Возвращает EItemDropZone::AboveItem
463 Иначе
463   Если (PointerPos > Size - ZoneBoundarySu)
465     Возвращает EItemDropZone::BelowItem
467   Иначе
469     Возвращает EItemDropZone::OntoItem
```

<a id="sym-1590382"></a>

## SObjectTableRow::OnDragOver

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 473 · function

```
FReply SObjectTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 473–499

```
475 Объявляет — FReply Reply = SObjectWidget::OnDragOver(MyGeometry, DragDropEvent);
477 Если (OnRowCanAcceptDrop.IsBound() && !Reply.IsEventHandled())
479   Объявляет — const TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
480   Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
481   Объявляет — const EItemDropZone ItemHoverZone = ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize(), OwnerTable->Private_GetOrientation());
483   Записывает в ItemDropZone значение [ItemHoverZone, DragDropEvent, this]() { if (WidgetObject) { return OnRowCanAcceptDrop.Execute(DragDropEvent, ItemHoverZone, *WidgetObject); } return TOptional<EItemDropZone>(); }()
492   Если (WidgetObject)
494     Вызывает IUserListEntry::UpdateEntryDropIndicator(*WidgetObject, ItemDropZone)
498 Возвращает Reply
```

<a id="sym-1590383"></a>

## SObjectTableRow::OnDragOver::__anon7cac7c660102

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 484 · function

```
SObjectTableRow::OnDragOver::__anon7cac7c660102()
```

Лямбда AST · строки 484–490

```
483 Захват лямбды — [ItemHoverZone, DragDropEvent, this]
485 Если (WidgetObject)
487   Возвращает OnRowCanAcceptDrop.Execute(DragDropEvent, ItemHoverZone, *WidgetObject)
489 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1590384"></a>

## SObjectTableRow::OnDrop

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 501 · function

```
FReply SObjectTableRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 501–569

```
503 Если (!bAllowDragDrop)
505   Возвращает FReply::Unhandled()
508 Объявляет — FReply Reply = SObjectWidget::OnDrop(MyGeometry, DragDropEvent);
510 Если (OnRowAcceptDrop.IsBound() && !Reply.IsEventHandled())
512   Объявляет — const TSharedRef< ITypedTableView<ItemType> > OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
515   Записывает в ItemDropZone значение TOptional<EItemDropZone>()
518   Если (const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable))
521     Объявляет — const FVector2f LocalPointerPos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
522     Объявляет — EItemDropZone HoveredZone = ZoneFromPointerPosition(LocalPointerPos, MyGeometry.GetLocalSize(), OwnerTable->Private_GetOrientation());
525     Объявляет — TOptional<EItemDropZone> ReportedZone;
526     Если (WidgetObject && OnRowCanAcceptDrop.IsBound())
528       Записывает в ReportedZone значение OnRowCanAcceptDrop.Execute(DragDropEvent, HoveredZone, *WidgetObject)
530     Иначе
532       Записывает в ReportedZone значение HoveredZone
535     Если (ReportedZone.IsSet())
537       Записывает в Reply значение FReply::Unhandled()
538       Если (WidgetObject)
540         Записывает в Reply значение OnRowAcceptDrop.Execute(DragDropEvent, ReportedZone.GetValue(), *WidgetObject)
541         Объявляет — bool DropReplyHandled = false;
542         Если (Reply.IsEventHandled())
544           Записывает в DropReplyHandled значение true
546         Вызывает IUserListEntry::EndEntryDropOperation(*WidgetObject, DropReplyHandled)
549       Если (Reply.IsEventHandled() && ReportedZone.GetValue() == EItemDropZone::OntoItem)
552         Вызывает OwnerTable->Private_SetItemExpansion(*MyItemPtr, true)
555       Возвращает Reply
557     Иначе
560       Вызывает OnDragCancelled(DragDropEvent, nullptr)
561       Возвращает FReply::Handled().EndDragDrop()
565   Возвращает FReply::Unhandled()
568 Возвращает Reply
```

<a id="sym-1590385"></a>

## SObjectTableRow::OnDragCancelled

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 571 · function

```
void SObjectTableRow::OnDragCancelled(const FDragDropEvent & DragDropEvent,UDragDropOperation * Operation)
```

AST · строки 571–580

```
573 Вызывает SObjectWidget::OnDragCancelled(DragDropEvent, Operation)
575 Если (WidgetObject && OnRowDragCancelled.IsBound())
577   Вызывает IUserListEntry::EndEntryDropOperation(*WidgetObject, false)
578   Вызывает OnRowDragCancelled.Execute(DragDropEvent)
```

<a id="sym-1590386"></a>

## SObjectTableRow::HandleEntryDropped

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 582 · function

```
void SObjectTableRow::HandleEntryDropped(UDragDropOperation * Operation)
```

AST · строки 582–588

```
584 Если (WidgetObject)
586   Вызывает IUserListEntry::HandleEntryDropped(*WidgetObject, Operation)
```

<a id="sym-1590387"></a>

## SObjectTableRow::HandleEntryDragged

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 590 · function

```
void SObjectTableRow::HandleEntryDragged(UDragDropOperation * Operation)
```

AST · строки 590–596

```
592 Если (WidgetObject)
594   Вызывает IUserListEntry::HandleEntryDragged(*WidgetObject, Operation)
```

<a id="sym-1590388"></a>

## SObjectTableRow::OnMouseButtonDown

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 598 · function

```
FReply SObjectTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 598–662

```
600 Записывает в bChangedSelectionOnMouseDown значение false
601 Записывает в bDragWasDetected значение false
603 Объявляет — FReply Reply = SObjectWidget::OnMouseButtonDown(MyGeometry, MouseEvent);
604 Если (!Reply.IsEventHandled())
606   Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
607   Если (OwnerTable)
609     Объявляет — const ESelectionMode::Type SelectionMode = GetSelectionMode();
610     Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && SelectionMode != ESelectionMode::None)
612       Если (IsItemSelectable())
614         Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = GetItemForThis(OwnerTable.ToSharedRef());
616         Если (MyItemPtr)
618           Объявляет — const ItemType& MyItem = *MyItemPtr;
619           Объявляет — const bool bIsSelected = OwnerTable->Private_IsItemSelected(MyItem);
621           Если (SelectionMode == ESelectionMode::Multi)
623             Если (MouseEvent.IsShiftDown())
625               Вызывает OwnerTable->Private_SelectRangeFromCurrentTo(MyItem)
626               Записывает в bChangedSelectionOnMouseDown значение true
629             Иначе
629               Если (MouseEvent.IsControlDown())
631                 Вызывает OwnerTable->Private_SetItemSelection(MyItem, !bIsSelected, true)
632                 Записывает в bChangedSelectionOnMouseDown значение true
636           Если (!bIsSelected && !bChangedSelectionOnMouseDown)
638             Если (SelectionMode != ESelectionMode::Multi || !bAllowKeepPreselectedItems)
640               Вызывает OwnerTable->Private_ClearSelection()
642             Вызывает OwnerTable->Private_SetItemSelection(MyItem, true, true)
643             Записывает в bChangedSelectionOnMouseDown значение true
647         Записывает в Reply значение FReply::Handled() .DetectDrag(SharedThis(this), EKeys::LeftMouseButton) .CaptureMouse(SharedThis(this))
652         Если (!MyItemPtr || !OwnerTable->Private_IsItemSelectableOrNavigable(*MyItemPtr))
654           Вызывает Reply.SetUserFocus(OwnerTable->AsWidget(), EFocusCause::Mouse)
661 Возвращает Reply
```

<a id="sym-1590389"></a>

## SObjectTableRow::OnMouseButtonUp

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 664 · function

```
FReply SObjectTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 664–737

```
666 Объявляет — FReply Reply = SObjectWidget::OnMouseButtonUp(MyGeometry, MouseEvent);
668 Если (!Reply.IsEventHandled())
670   Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
671   Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
672   Если (MyItemPtr)
674     Объявляет — const ESelectionMode::Type SelectionMode = GetSelectionMode();
676     Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture())
678       Объявляет — bool bSignalSelectionChanged = bChangedSelectionOnMouseDown;
681       Если (!bChangedSelectionOnMouseDown && IsItemSelectable() && MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()) && !bDragWasDetected)
683         Если (SelectionMode == ESelectionMode::SingleToggle)
685           Вызывает OwnerTable->Private_ClearSelection()
686           Записывает в bSignalSelectionChanged значение true
688         Иначе
688           Если (SelectionMode == ESelectionMode::Multi && OwnerTable->Private_GetNumSelectedItems() > 1 && OwnerTable->Private_IsItemSelected(*MyItemPtr))
692             Если (!MouseEvent.IsControlDown() && !MouseEvent.IsShiftDown())
695               Вызывает OwnerTable->Private_ClearSelection()
696               Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
697               Записывает в bSignalSelectionChanged значение true
702       Если (bSignalSelectionChanged)
704         Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
705         Записывает в Reply значение FReply::Handled()
708       Если (OwnerTable->Private_OnItemClicked(*MyItemPtr))
710         Записывает в Reply значение FReply::Handled()
713       Записывает в Reply значение Reply.ReleaseMouseCapture()
715     Иначе
715       Если (SelectionMode != ESelectionMode::None && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
718         Объявляет — TSharedPtr<STableViewBase> OwnerTableViewBase = StaticCastSharedPtr<SListView<ItemType>>(OwnerTable);
719         Если (!OwnerTableViewBase->IsRightClickScrolling())
721           Если (IsItemSelectable() && !OwnerTable->Private_IsItemSelected(*MyItemPtr))
724             Вызывает OwnerTable->Private_ClearSelection()
725             Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
726             Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
729           Вызывает OwnerTable->Private_OnItemRightClicked(*MyItemPtr, MouseEvent)
731           Записывает в Reply значение FReply::Handled()
736 Возвращает Reply
```

<a id="sym-1590390"></a>

## SObjectTableRow::GetAllowDragDrop

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 740 · function

```
bool SObjectTableRow::GetAllowDragDrop() const
```

AST · строки 740–743

```
742 Возвращает bAllowDragDrop
```

<a id="sym-1590391"></a>

## SObjectTableRow::InitializeObjectRow

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 746 · function

```
void SObjectTableRow::InitializeObjectRow()
```

AST · строки 746–760

```
748 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
749 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
750 Если (MyItemPtr)
752   Вызывает InitObjectRowInternal(*WidgetObject, *MyItemPtr)
755   Если (!ensure(!OwnerTable->Private_IsItemSelected(*MyItemPtr) || IsItemSelectable()))
757     Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, false, false)
```

<a id="sym-1590392"></a>

## SObjectTableRow::ResetObjectRow

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 762 · function

```
void SObjectTableRow::ResetObjectRow()
```

AST · строки 762–769

```
764 Записывает в bIsAppearingSelected значение false
765 Если (WidgetObject)
767   Вызывает IUserListEntry::ReleaseEntry(*WidgetObject)
```

<a id="sym-1590393"></a>

## SObjectTableRow::DetectItemSelectionChanged

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 771 · function

```
void SObjectTableRow::DetectItemSelectionChanged()
```

AST · строки 771–787

```
777 Объявляет — TSharedPtr<ITypedTableView<ItemType>> OwnerTable = OwnerTablePtr.Pin();
778 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable ? GetItemForThis(OwnerTable.ToSharedRef()) : nullptr;
779 Если (MyItemPtr)
781   Если (bIsAppearingSelected != OwnerTable->Private_IsItemSelected(*MyItemPtr))
783     Записывает в bIsAppearingSelected значение !bIsAppearingSelected
784     Вызывает OnItemSelectionChanged(bIsAppearingSelected)
```

<a id="sym-1590394"></a>

## SObjectTableRow::OnItemSelectionChanged

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 789 · function

```
void SObjectTableRow::OnItemSelectionChanged(bool bIsItemSelected)
```

AST · строки 789–795

```
791 Если (WidgetObject)
793   Вызывает IUserListEntry::UpdateItemSelection(*WidgetObject, bIsItemSelected)
```

<a id="sym-1590395"></a>

## SObjectTableRow::IsItemSelectable

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 797 · function

```
bool SObjectTableRow::IsItemSelectable() const
```

AST · строки 797–801

```
799 Объявляет — IUserListEntry* NativeListEntryImpl = Cast<IUserListEntry>(WidgetObject);
800 Возвращает NativeListEntryImpl ? NativeListEntryImpl->IsListItemSelectable() : true
```

<a id="sym-1590396"></a>

## SObjectTableRow::GetItemForThis

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 803 · function

```
const TObjectPtrWrapTypeOf<ItemType> * SObjectTableRow::GetItemForThis(const TSharedRef<ITypedTableView<ItemType>> & OwnerTable) const
```

AST · строки 803–816

```
805 Объявляет — const TObjectPtrWrapTypeOf<ItemType>* MyItemPtr = OwnerTable->Private_ItemFromWidget(this);
806 Если (MyItemPtr)
808   Возвращает MyItemPtr
810 Иначе
812   Вызывает checkf(OwnerTable->Private_IsPendingRefresh(), TEXT("We were unable to find the item for this widget. If it was removed from the source collection, the list should be pending a refresh. %s"), *FReflectionMetaData::GetWidgetPath(this, false, false))
815 Возвращает nullptr
```

<a id="sym-1590397"></a>

## SObjectTableRow::InitObjectRowInternal

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 831 · function

```
void SObjectTableRow::InitObjectRowInternal(UUserWidget & ListEntryWidget,ItemType ListItemObject)
```

AST · строки 831–831

```
831 Пустое тело функции.
```

<a id="sym-1590398"></a>

## SObjectTableRow::InitObjectRowInternal

Source/Runtime/UMG/Public/Slate/SObjectTableRow.h, строка 856 · function

```
void SObjectTableRow::InitObjectRowInternal(UUserWidget & ListEntryWidget,UObject * ListItemObject)
```

AST · строки 856–862

```
858 Если (ListEntryWidget.Implements<UUserObjectListEntry>())
860   Вызывает IUserObjectListEntry::SetListItemObject(*WidgetObject, ListItemObject)
```

<a id="sym-1590399"></a>

## SObjectWidget::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 33 · function

```
SObjectWidget,SCompoundWidget, SObjectWidget::SLATE_BEGIN_ARGS(SObjectWidget)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1590400"></a>

## SObjectWidget::SLATE_DEFAULT_SLOT

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 38 · prototype

```
SObjectWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1590401"></a>

## SObjectWidget::~SObjectWidget

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 42 · prototype

```
SObjectWidget::~SObjectWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586663)

<a id="sym-1590402"></a>

## SObjectWidget::Construct

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 44 · prototype

```
void SObjectWidget::Construct(const FArguments & InArgs,UUserWidget * InWidgetObject)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586661)

<a id="sym-1590403"></a>

## SObjectWidget::ResetWidget

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 46 · prototype

```
void SObjectWidget::ResetWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586664)

<a id="sym-1590404"></a>

## SObjectWidget::GetReferencerName

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 49 · prototype

```
FString SObjectWidget::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586665)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1590405"></a>

## SObjectWidget::AddReferencedObjects

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 50 · prototype

```
void SObjectWidget::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586666)

<a id="sym-1590406"></a>

## SObjectWidget::GetWidgetObject

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 53 · function

```
UUserWidget * SObjectWidget::GetWidgetObject() const
```

AST · строки 53–53

```
53 Возвращает WidgetObject
```

<a id="sym-1590407"></a>

## SObjectWidget::SetPadding

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 55 · prototype

```
void SObjectWidget::SetPadding(const TAttribute<FMargin> & InMargin)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586667)

<a id="sym-1590408"></a>

## SObjectWidget::Tick

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 58 · prototype

```
void SObjectWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586668)

Комментарий исходника

```
SWidget Tick override.  Note this will not be called if bCanTick is set to false by the UserWidget
```

<a id="sym-1590409"></a>

## SObjectWidget::OnPaint

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 59 · prototype

```
int32 SObjectWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586669)

<a id="sym-1590410"></a>

## SObjectWidget::ComputeDesiredSize

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 61 · prototype

```
FVector2D SObjectWidget::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586670)

<a id="sym-1590411"></a>

## SObjectWidget::IsInteractable

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 63 · prototype

```
bool SObjectWidget::IsInteractable() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586671)

<a id="sym-1590412"></a>

## SObjectWidget::SupportsKeyboardFocus

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 64 · prototype

```
bool SObjectWidget::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586672)

<a id="sym-1590413"></a>

## SObjectWidget::OnFocusReceived

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 66 · prototype

```
FReply SObjectWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586673)

<a id="sym-1590414"></a>

## SObjectWidget::OnFocusLost

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 67 · prototype

```
void SObjectWidget::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586674)

<a id="sym-1590415"></a>

## SObjectWidget::OnFocusChanging

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 68 · prototype

```
void SObjectWidget::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586675)

<a id="sym-1590416"></a>

## SObjectWidget::OnKeyChar

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 70 · prototype

```
FReply SObjectWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586676)

<a id="sym-1590417"></a>

## SObjectWidget::OnPreviewKeyDown

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 71 · prototype

```
FReply SObjectWidget::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586677)

<a id="sym-1590418"></a>

## SObjectWidget::OnKeyDown

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 72 · prototype

```
FReply SObjectWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586678)

<a id="sym-1590419"></a>

## SObjectWidget::OnKeyUp

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 73 · prototype

```
FReply SObjectWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586679)

<a id="sym-1590420"></a>

## SObjectWidget::OnAnalogValueChanged

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 74 · prototype

```
FReply SObjectWidget::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586680)

<a id="sym-1590421"></a>

## SObjectWidget::OnMouseButtonDown

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 76 · prototype

```
FReply SObjectWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586681)

<a id="sym-1590422"></a>

## SObjectWidget::OnPreviewMouseButtonDown

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 77 · prototype

```
FReply SObjectWidget::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586682)

<a id="sym-1590423"></a>

## SObjectWidget::OnMouseButtonUp

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 78 · prototype

```
FReply SObjectWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586683)

<a id="sym-1590424"></a>

## SObjectWidget::OnMouseMove

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 79 · prototype

```
FReply SObjectWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586684)

<a id="sym-1590425"></a>

## SObjectWidget::OnMouseEnter

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 80 · prototype

```
void SObjectWidget::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586685)

<a id="sym-1590426"></a>

## SObjectWidget::OnMouseLeave

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 81 · prototype

```
void SObjectWidget::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586686)

<a id="sym-1590427"></a>

## SObjectWidget::OnMouseWheel

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 82 · prototype

```
FReply SObjectWidget::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586687)

<a id="sym-1590428"></a>

## SObjectWidget::OnCursorQuery

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 83 · prototype

```
FCursorReply SObjectWidget::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586688)

<a id="sym-1590429"></a>

## SObjectWidget::OnMouseButtonDoubleClick

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 84 · prototype

```
FReply SObjectWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586689)

<a id="sym-1590430"></a>

## SObjectWidget::OnDragDetected

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 86 · prototype

```
FReply SObjectWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586690)

<a id="sym-1590431"></a>

## SObjectWidget::OnDragEnter

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 87 · prototype

```
void SObjectWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586691)

<a id="sym-1590432"></a>

## SObjectWidget::OnDragLeave

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 88 · prototype

```
void SObjectWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586692)

<a id="sym-1590433"></a>

## SObjectWidget::OnDragOver

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 89 · prototype

```
FReply SObjectWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586693)

<a id="sym-1590434"></a>

## SObjectWidget::OnDrop

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 90 · prototype

```
FReply SObjectWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586694)

<a id="sym-1590435"></a>

## SObjectWidget::OnDragCancelled

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 92 · prototype

```
void SObjectWidget::OnDragCancelled(const FDragDropEvent & DragDropEvent,UDragDropOperation * Operation)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586695)

<a id="sym-1590436"></a>

## SObjectWidget::OnTouchGesture

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 94 · prototype

```
FReply SObjectWidget::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586696)

<a id="sym-1590437"></a>

## SObjectWidget::OnTouchStarted

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 95 · prototype

```
FReply SObjectWidget::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586697)

<a id="sym-1590438"></a>

## SObjectWidget::OnTouchMoved

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 96 · prototype

```
FReply SObjectWidget::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586698)

<a id="sym-1590439"></a>

## SObjectWidget::OnTouchEnded

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 97 · prototype

```
FReply SObjectWidget::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586699)

<a id="sym-1590440"></a>

## SObjectWidget::OnMotionDetected

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 98 · prototype

```
FReply SObjectWidget::OnMotionDetected(const FGeometry & MyGeometry,const FMotionEvent & InMotionEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586700)

<a id="sym-1590441"></a>

## SObjectWidget::OnTouchForceChanged

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 99 · prototype

```
FReply SObjectWidget::OnTouchForceChanged(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586701)

<a id="sym-1590442"></a>

## SObjectWidget::OnTouchFirstMove

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 100 · prototype

```
FReply SObjectWidget::OnTouchFirstMove(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586702)

<a id="sym-1590443"></a>

## SObjectWidget::OnFinishedPointerInput

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 101 · prototype

```
void SObjectWidget::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586703)

<a id="sym-1590444"></a>

## SObjectWidget::OnNavigation

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 103 · prototype

```
FNavigationReply SObjectWidget::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586704)

<a id="sym-1590445"></a>

## SObjectWidget::OnMouseCaptureLost

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 105 · prototype

```
void SObjectWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586705)

<a id="sym-1590446"></a>

## SObjectWidget::CanRouteEvent

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 112 · function

```
bool SObjectWidget::CanRouteEvent() const
```

AST · строки 112–115

```
114 Возвращает WidgetObject && WidgetObject->CanSafelyRouteEvent()
```

<a id="sym-1590447"></a>

## SObjectWidget::CanRoutePaint

Source/Runtime/UMG/Public/Slate/SObjectWidget.h, строка 117 · function

```
bool SObjectWidget::CanRoutePaint() const
```

AST · строки 117–120

```
119 Возвращает WidgetObject && WidgetObject->CanSafelyRoutePaint()
```

<a id="sym-1590448"></a>

## FSlatePostProcessorUpdaterProxy::~FSlatePostProcessorUpdaterProxy

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 34 · prototype

```
FSlatePostProcessorUpdaterProxy::~FSlatePostProcessorUpdaterProxy()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1590449"></a>

## FSlatePostProcessorUpdaterProxy::UpdateProcessor_RenderThread

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 36 · prototype

```
void FSlatePostProcessorUpdaterProxy::UpdateProcessor_RenderThread(TSharedPtr<FSlateRHIPostBufferProcessorProxy>) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590450"></a>

## SPostBufferUpdate::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 48 · function

```
SPostBufferUpdate::SLATE_BEGIN_ARGS(SPostBufferUpdate)
```

AST · строки 48–50

```
49 Инициализирует — : _bUsePaintGeometry(false)
50 Пустое тело функции.
```

<a id="sym-1590451"></a>

## SPostBufferUpdate::SLATE_ARGUMENT

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 53 · prototype

```
SPostBufferUpdate::SLATE_ARGUMENT(bool,bUsePaintGeometry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
True if we should perform the default post buffer update
```

<a id="sym-1590452"></a>

## SPostBufferUpdate::Construct

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 64 · prototype

```
void SPostBufferUpdate::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586712)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1590453"></a>

## SPostBufferUpdate::SetUsePaintGeometry

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 68 · prototype

```
void SPostBufferUpdate::SetUsePaintGeometry(bool bInUsePaintGeometry)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586713)

Комментарий исходника

```
Set if we should use paint geometry
```

<a id="sym-1590454"></a>

## SPostBufferUpdate::SetBuffersToUpdate

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 76 · prototype

```
void SPostBufferUpdate::SetBuffersToUpdate(const TArrayView<ESlatePostRT> InBuffersToUpdate)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586715)

Комментарий исходника

```
Set buffers to, this method only affects the 'FPostBufferUpdater' custom drawer once during initialization. 
Afterwards it will be a no-op due to the custom drawer having update buffers initialized.
This set-once behavior is done to avoid renderthread race conditions, & since you shouldn't need to modify
the buffers to update at runtime since we only draw if used anyway.
```

<a id="sym-1590455"></a>

## SPostBufferUpdate::SetProcessorUpdaters

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 81 · prototype

```
void SPostBufferUpdate::SetProcessorUpdaters(TMap<ESlatePostRT,TSharedPtr<FSlatePostProcessorUpdaterProxy>> InProcessorUpdaters)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586716)

Комментарий исходника

```
Set processsor updaters for the given buffers by index.
```

<a id="sym-1590456"></a>

## SPostBufferUpdate::GetBuffersToUpdate

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 84 · prototype

```
const TArrayView<const ESlatePostRT> SPostBufferUpdate::GetBuffersToUpdate() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586717)

Комментарий исходника

```
Get buffers to update
```

<a id="sym-1590457"></a>

## SPostBufferUpdate::ReleasePostBufferUpdater

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 87 · prototype

```
void SPostBufferUpdate::ReleasePostBufferUpdater()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586718)

Комментарий исходника

```
Release Post Buffer Updater, called out of caution in case of reuse during 'ReleaseSlateResources' in UWidget
```

<a id="sym-1590458"></a>

## SPostBufferUpdate::OnPaint

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 92 · prototype

```
int32 SPostBufferUpdate::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586720)

Комментарий исходника

```
~Begin Widget Interface
```

<a id="sym-1590459"></a>

## SPostBufferUpdate::ComputeDesiredSize

Source/Runtime/UMG/Public/Slate/SPostBufferUpdate.h, строка 98 · prototype

```
FVector2D SPostBufferUpdate::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586722)

Комментарий исходника

```
~Begin Widget Interface
```

<a id="sym-1590460"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 28 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnRetainedModeChanged)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRetainedModeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1590461"></a>

## SRetainerWidget::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 45 · function

```
SRetainerWidget::SLATE_BEGIN_ARGS(SRetainerWidget)
```

AST · строки 45–52

```
47 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
48 Записывает в _Phase значение 0
49 Записывает в _PhaseCount значение 1
50 Записывает в _RenderOnPhase значение true
51 Записывает в _RenderOnInvalidation значение false
```

<a id="sym-1590462"></a>

## SRetainerWidget::SLATE_DEFAULT_SLOT

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 53 · prototype

```
SRetainerWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1590463"></a>

## SRetainerWidget::~SRetainerWidget

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 66 · prototype

```
SRetainerWidget::~SRetainerWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586730)

<a id="sym-1590464"></a>

## SRetainerWidget::Construct

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 69 · prototype

```
void SRetainerWidget::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586732)

Комментарий исходника

```
Constructor
```

<a id="sym-1590465"></a>

## SRetainerWidget::SetRenderingPhase

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 71 · prototype

```
void SRetainerWidget::SetRenderingPhase(int32 Phase,int32 PhaseCount)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586747)

<a id="sym-1590466"></a>

## SRetainerWidget::RequestRender

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 74 · prototype

```
void SRetainerWidget::RequestRender()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586748)

Комментарий исходника

```
Requests that the retainer redraw the hosted content next time it's painted.
```

<a id="sym-1590467"></a>

## SRetainerWidget::SetIsDesignTime

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 77 · prototype

```
void SRetainerWidget::SetIsDesignTime(bool bInIsDesignTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586749)

<a id="sym-1590468"></a>

## SRetainerWidget::SetShowEffectsInDesigner

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 78 · prototype

```
void SRetainerWidget::SetShowEffectsInDesigner(bool bInShowEffectsInDesigner)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586750)

<a id="sym-1590469"></a>

## SRetainerWidget::SetRetainedRendering

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 81 · prototype

```
void SRetainerWidget::SetRetainedRendering(bool bRetainRendering)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586738)

<a id="sym-1590470"></a>

## SRetainerWidget::SetContent

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 83 · prototype

```
void SRetainerWidget::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586740)

<a id="sym-1590471"></a>

## SRetainerWidget::GetEffectMaterial

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 85 · prototype

```
UMaterialInstanceDynamic * SRetainerWidget::GetEffectMaterial() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586741)

<a id="sym-1590472"></a>

## SRetainerWidget::SetEffectMaterial

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 87 · prototype

```
void SRetainerWidget::SetEffectMaterial(UMaterialInterface * EffectMaterial)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586742)

<a id="sym-1590473"></a>

## SRetainerWidget::SetTextureParameter

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 89 · prototype

```
void SRetainerWidget::SetTextureParameter(FName TextureParameter)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586743)

<a id="sym-1590474"></a>

## SRetainerWidget::GetChildren

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 92 · prototype

```
FChildren * SRetainerWidget::GetChildren()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586745)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-1590475"></a>

## SRetainerWidget::Debug_GetChildrenForReflector

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 94 · prototype

```
FChildren * SRetainerWidget::Debug_GetChildrenForReflector()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586746)

<a id="sym-1590476"></a>

## SRetainerWidget::SetWorld

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 97 · prototype

```
void SRetainerWidget::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586744)

<a id="sym-1590477"></a>

## SRetainerWidget::OnPaint

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 101 · prototype

```
int32 SRetainerWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586752)

Комментарий исходника

```
SCompoundWidget interface
```

<a id="sym-1590478"></a>

## SRetainerWidget::ComputeDesiredSize

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 102 · prototype

```
FVector2D SRetainerWidget::ComputeDesiredSize(float Scale) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586753)

<a id="sym-1590479"></a>

## SRetainerWidget::Advanced_IsInvalidationRoot

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 103 · function

```
bool SRetainerWidget::Advanced_IsInvalidationRoot() const
```

AST · строки 103–103

```
103 Возвращает bEnableRetainedRendering
```

<a id="sym-1590480"></a>

## SRetainerWidget::Advanced_AsInvalidationRoot

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 104 · function

```
const FSlateInvalidationRoot * SRetainerWidget::Advanced_AsInvalidationRoot() const
```

Выбирает возвращаемое выражение по условию bEnableRetainedRendering. При истинном условии вычисляется this, при ложном — nullptr.

AST · строки 104–104

```
104 Возвращает bEnableRetainedRendering ? this : nullptr
```

<a id="sym-1590481"></a>

## SRetainerWidget::CustomPrepass

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 105 · prototype

```
bool SRetainerWidget::CustomPrepass(float LayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586755)

<a id="sym-1590482"></a>

## SRetainerWidget::GetRootWidget

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 108 · prototype

```
TSharedRef<SWidget> SRetainerWidget::GetRootWidget()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586756)

Комментарий исходника

```
~ Begin FSlateInvalidationRoot interface
```

<a id="sym-1590483"></a>

## SRetainerWidget::PaintSlowPath

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 109 · prototype

```
int32 SRetainerWidget::PaintSlowPath(const FSlateInvalidationContext & Context)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586757)

<a id="sym-1590484"></a>

## SRetainerWidget::PaintRetainedContentImpl

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 119 · prototype

```
EPaintRetainedContentResult SRetainerWidget::PaintRetainedContentImpl(const FSlateInvalidationContext & Context,const FGeometry & AllottedGeometry,int32 LayerId)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586751)

<a id="sym-1590485"></a>

## SRetainerWidget::RefreshRenderingMode

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 122 · prototype

```
void SRetainerWidget::RefreshRenderingMode()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586739)

<a id="sym-1590486"></a>

## SRetainerWidget::ShouldBeRenderingOffscreen

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 123 · prototype

```
bool SRetainerWidget::ShouldBeRenderingOffscreen() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586733)

<a id="sym-1590487"></a>

## SRetainerWidget::IsAnythingVisibleToRender

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 124 · prototype

```
bool SRetainerWidget::IsAnythingVisibleToRender() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586734)

<a id="sym-1590488"></a>

## SRetainerWidget::OnRetainerModeChanged

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 125 · prototype

```
void SRetainerWidget::OnRetainerModeChanged()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586735)

<a id="sym-1590489"></a>

## SRetainerWidget::OnRootInvalidated

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 126 · prototype

```
void SRetainerWidget::OnRootInvalidated()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586736)

<a id="sym-1590490"></a>

## SRetainerWidget::OnGlobalInvalidationToggled

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 129 · prototype

```
void SRetainerWidget::OnGlobalInvalidationToggled(bool bGlobalInvalidationEnabled)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586754)

<a id="sym-1590491"></a>

## SRetainerWidget::OnRetainerModeCVarChanged

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 131 · prototype

```
void SRetainerWidget::OnRetainerModeCVarChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586737)

<a id="sym-1590492"></a>

## SRetainerWidget::UpdateWidgetRenderer

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 144 · prototype

```
void SRetainerWidget::UpdateWidgetRenderer()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586731)

<a id="sym-1590493"></a>

## SRetainerWidget::STAT

Source/Runtime/UMG/Public/Slate/SRetainerWidget.h, строка 181 · prototype

```
SRetainerWidget::STAT(TStatId MyStatId;)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 187](symbols-1587.md#sym-1586732)

<a id="sym-1590494"></a>

## SWorldWidgetScreenLayer::SLATE_BEGIN_ARGS

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 17 · function

```
SWorldWidgetScreenLayer::SLATE_BEGIN_ARGS(SWorldWidgetScreenLayer)
```

Выполняет присваивание _Visibility из EVisibility::SelfHitTestInvisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1590495"></a>

## SWorldWidgetScreenLayer::Construct

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 24 · prototype

```
void SWorldWidgetScreenLayer::Construct(const FArguments & InArgs,const FLocalPlayerContext & InPlayerContext)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586760)

<a id="sym-1590496"></a>

## SWorldWidgetScreenLayer::Tick

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 26 · prototype

```
void SWorldWidgetScreenLayer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586765)

<a id="sym-1590497"></a>

## SWorldWidgetScreenLayer::ComputeDesiredSize

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 27 · prototype

```
FVector2D SWorldWidgetScreenLayer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586768)

<a id="sym-1590498"></a>

## SWorldWidgetScreenLayer::SetWidgetDrawSize

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 29 · prototype

```
void SWorldWidgetScreenLayer::SetWidgetDrawSize(FVector2D DrawSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586761)

<a id="sym-1590499"></a>

## SWorldWidgetScreenLayer::SetWidgetPivot

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 31 · prototype

```
void SWorldWidgetScreenLayer::SetWidgetPivot(FVector2D Pivot)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586762)

<a id="sym-1590500"></a>

## SWorldWidgetScreenLayer::AddComponent

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 33 · prototype

```
void SWorldWidgetScreenLayer::AddComponent(USceneComponent * Component,TSharedRef<SWidget> Widget)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586763)

<a id="sym-1590501"></a>

## SWorldWidgetScreenLayer::RemoveComponent

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 35 · prototype

```
void SWorldWidgetScreenLayer::RemoveComponent(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586764)

<a id="sym-1590502"></a>

## SWorldWidgetScreenLayer::FComponentEntry::FComponentEntry

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 46 · prototype

```
SWorldWidgetScreenLayer::FComponentEntry::FComponentEntry()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586758)

<a id="sym-1590503"></a>

## SWorldWidgetScreenLayer::FComponentEntry::~FComponentEntry

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 47 · prototype

```
SWorldWidgetScreenLayer::FComponentEntry::~FComponentEntry()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586759)

<a id="sym-1590504"></a>

## SWorldWidgetScreenLayer::RemoveEntryFromCanvas

Source/Runtime/UMG/Public/Slate/SWorldWidgetScreenLayer.h, строка 60 · prototype

```
void SWorldWidgetScreenLayer::RemoveEntryFromCanvas(SWorldWidgetScreenLayer::FComponentEntry & Entry)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586767)

<a id="sym-1590505"></a>

## FSlateMeshVertex::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 17 · prototype

```
FSlateMeshVertex::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1590506"></a>

## FSlateMeshVertex::FSlateMeshVertex

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 21 · function

```
FSlateMeshVertex::FSlateMeshVertex()
```

AST · строки 21–32

```
22 Инициализирует — : Position(FVector2f::ZeroVector) , Color(ForceInitToZero) , UV0(FVector2f::ZeroVector) , UV1(FVector2f::ZeroVector) , UV2(FVector2f::ZeroVector) , UV3(FVector2f::ZeroVector) , UV4(FVector2f::ZeroVector) , UV5(FVector2f::ZeroVector)
31 Пустое тело функции.
```

<a id="sym-1590507"></a>

## FSlateMeshVertex::FSlateMeshVertex

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 34 · function

```
FSlateMeshVertex::FSlateMeshVertex(FVector2f InPos,FColor InColor,FVector2f InUV0,FVector2f InUV1,FVector2f InUV2,FVector2f InUV3,FVector2f InUV4,FVector2f InUV5)
```

AST · строки 34–53

```
44 Инициализирует — : Position(InPos) , Color(InColor) , UV0(InUV0) , UV1(InUV1) , UV2(InUV2) , UV3(InUV3) , UV4(InUV4) , UV5(InUV5)
52 Пустое тело функции.
```

<a id="sym-1590508"></a>

## USlateVectorArtData::GetVertexData

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 90 · prototype

```
const TArray<FSlateMeshVertex> & USlateVectorArtData::GetVertexData() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586771)

Комментарий исходника

```
Access the slate vertexes.
```

<a id="sym-1590509"></a>

## USlateVectorArtData::GetIndexData

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 93 · prototype

```
const TArray<uint32> & USlateVectorArtData::GetIndexData() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586772)

Комментарий исходника

```
Access the indexes for the order in which to draw the vertexes.
```

<a id="sym-1590510"></a>

## USlateVectorArtData::GetMaterial

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 96 · prototype

```
UMaterialInterface * USlateVectorArtData::GetMaterial() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586773)

Комментарий исходника

```
Material to be used with the specified vector art data.
```

<a id="sym-1590511"></a>

## USlateVectorArtData::ConvertToMaterialInstanceDynamic

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 99 · prototype

```
UMaterialInstanceDynamic * USlateVectorArtData::ConvertToMaterialInstanceDynamic()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586774)

Комментарий исходника

```
Convert the material into an MID and get a pointer to the MID so that parameters can be set on it.
```

<a id="sym-1590512"></a>

## USlateVectorArtData::EnsureValidData

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 102 · prototype

```
void USlateVectorArtData::EnsureValidData()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586775)

Комментарий исходника

```
Convert the static mesh data into slate vector art on demand. Does nothing in a cooked build.
```

<a id="sym-1590513"></a>

## USlateVectorArtData::GetDesiredSize

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 104 · prototype

```
FVector2D USlateVectorArtData::GetDesiredSize() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586778)

<a id="sym-1590514"></a>

## USlateVectorArtData::GetExtentMin

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 106 · prototype

```
FVector2D USlateVectorArtData::GetExtentMin() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586779)

<a id="sym-1590515"></a>

## USlateVectorArtData::GetExtentMax

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 108 · prototype

```
FVector2D USlateVectorArtData::GetExtentMax() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586780)

<a id="sym-1590516"></a>

## USlateVectorArtData::PreSave

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 112 · prototype

```
void USlateVectorArtData::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586776)

Комментарий исходника

```
~ UObject Interface
```

<a id="sym-1590517"></a>

## USlateVectorArtData::InitFromStaticMesh

Source/Runtime/UMG/Public/Slate/SlateVectorArtData.h, строка 117 · prototype

```
void USlateVectorArtData::InitFromStaticMesh(const UStaticMesh & InSourceMesh)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586777)

Комментарий исходника

```
Does the actual work of converting mesh data into slate vector art
```

<a id="sym-1590518"></a>

## FSlateVectorArtInstanceData::GetData

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 14 · function

```
const FVector4 & FSlateVectorArtInstanceData::GetData() const
```

Границы Ctags · строки 14–14

```
14 Возвращает Data
```

<a id="sym-1590519"></a>

## FSlateVectorArtInstanceData::GetData

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 15 · function

```
FVector4 & FSlateVectorArtInstanceData::GetData()
```

Границы Ctags · строки 15–15

```
15 Возвращает Data
```

<a id="sym-1590520"></a>

## FSlateVectorArtInstanceData::SetPositionFixedPoint16

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 17 · prototype

```
void FSlateVectorArtInstanceData::SetPositionFixedPoint16(FVector2D Position)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586781)

<a id="sym-1590521"></a>

## FSlateVectorArtInstanceData::SetScaleFixedPoint16

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 18 · prototype

```
void FSlateVectorArtInstanceData::SetScaleFixedPoint16(float Scale)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586782)

<a id="sym-1590522"></a>

## FSlateVectorArtInstanceData::SetPosition

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 20 · prototype

```
void FSlateVectorArtInstanceData::SetPosition(FVector2D Position)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586783)

<a id="sym-1590523"></a>

## FSlateVectorArtInstanceData::SetScale

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 21 · prototype

```
void FSlateVectorArtInstanceData::SetScale(float Scale)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586784)

<a id="sym-1590524"></a>

## FSlateVectorArtInstanceData::SetBaseAddress

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 22 · prototype

```
void FSlateVectorArtInstanceData::SetBaseAddress(float Address)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586785)

<a id="sym-1590525"></a>

## FSlateVectorArtInstanceData::PackFloatIntoByte

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 25 · function

```
void FSlateVectorArtInstanceData::PackFloatIntoByte(float InValue)
```

AST · строки 25–28

```
27 Вызывает PackByteIntoByte<Component, ByteIndex>(static_cast<uint8>(FMath::RoundToInt(InValue * 0xFFu)))
```

<a id="sym-1590526"></a>

## FSlateVectorArtInstanceData::PackByteIntoByte

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 31 · function

```
void FSlateVectorArtInstanceData::PackByteIntoByte(uint8 InValue)
```

AST · строки 31–44

```
38 Объявляет — static const uint32 Mask = ~(0xFF << ByteIndex * 8);
41 Объявляет — uint32 CurrentData = static_cast<uint32>(Data[Component]) & Mask;
43 Записывает в Data[Component] значение CurrentData | (InValue << ByteIndex * 8)
```

<a id="sym-1590527"></a>

## FSlateVectorArtInstanceData::PackByteIntoByte

Source/Runtime/UMG/Public/Slate/SlateVectorArtInstanceData.h, строка 47 · function

```
void FSlateVectorArtInstanceData::PackByteIntoByte(float InValue)
```

AST · строки 47–50

```
49 Вызывает checkf(false, TEXT("PackByteIntoByte() being used with a float value. This is almost definitely an error. Use PackFloatIntoByte()."))
```

<a id="sym-1590528"></a>

## FUMGDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 22 · prototype

```
FUMGDragDropOp::DRAG_DROP_OPERATOR_TYPE(FUMGDragDropOp,FGameDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1590529"></a>

## FUMGDragDropOp::FUMGDragDropOp

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 26 · prototype

```
FUMGDragDropOp::FUMGDragDropOp()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586786)

<a id="sym-1590530"></a>

## FUMGDragDropOp::AddReferencedObjects

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 29 · prototype

```
void FUMGDragDropOp::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586787)

Комментарий исходника

```
Begin FGCObject
```

<a id="sym-1590531"></a>

## FUMGDragDropOp::GetReferencerName

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 30 · prototype

```
FString FUMGDragDropOp::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586788)

<a id="sym-1590532"></a>

## FUMGDragDropOp::AffectedByPointerEvent

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 33 · prototype

```
bool FUMGDragDropOp::AffectedByPointerEvent(const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586790)

<a id="sym-1590533"></a>

## FUMGDragDropOp::OnDrop

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 34 · prototype

```
void FUMGDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586791)

<a id="sym-1590534"></a>

## FUMGDragDropOp::OnDragged

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 35 · prototype

```
void FUMGDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586792)

<a id="sym-1590535"></a>

## FUMGDragDropOp::OnCursorQuery

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 36 · prototype

```
FCursorReply FUMGDragDropOp::OnCursorQuery()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586794)

<a id="sym-1590536"></a>

## FUMGDragDropOp::GetDefaultDecorator

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 37 · prototype

```
TSharedPtr<SWidget> FUMGDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1587.md#sym-1586793)

<a id="sym-1590537"></a>

## FUMGDragDropOp::GetOperation

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 39 · function

```
UDragDropOperation * FUMGDragDropOp::GetOperation() const
```

AST · строки 39–39

```
39 Возвращает DragOperation
```

<a id="sym-1590538"></a>

## FUMGDragDropOp::Construct

Source/Runtime/UMG/Public/Slate/UMGDragDropOp.h, строка 42 · prototype

```
void FUMGDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586789)

<a id="sym-1590539"></a>

## FWidgetRenderer::FWidgetRenderer

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 31 · prototype

```
FWidgetRenderer::FWidgetRenderer(bool bUseGammaCorrection=false,bool bInClearTarget=true)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586796)

<a id="sym-1590540"></a>

## FWidgetRenderer::~FWidgetRenderer

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 32 · prototype

```
FWidgetRenderer::~FWidgetRenderer()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586797)

<a id="sym-1590541"></a>

## FWidgetRenderer::GetIsPrepassNeeded

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 34 · function

```
bool FWidgetRenderer::GetIsPrepassNeeded() const
```

AST · строки 34–34

```
34 Возвращает bPrepassNeeded
```

<a id="sym-1590542"></a>

## FWidgetRenderer::SetIsPrepassNeeded

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 35 · function

```
void FWidgetRenderer::SetIsPrepassNeeded(bool bInPrepassNeeded)
```

Выполняет присваивание bPrepassNeeded из bInPrepassNeeded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bPrepassNeeded значение bInPrepassNeeded
```

<a id="sym-1590543"></a>

## FWidgetRenderer::GetClearHitTestGrid

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 37 · function

```
bool FWidgetRenderer::GetClearHitTestGrid() const
```

AST · строки 37–37

```
37 Возвращает bClearHitTestGrid
```

<a id="sym-1590544"></a>

## FWidgetRenderer::SetClearHitTestGrid

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 38 · function

```
void FWidgetRenderer::SetClearHitTestGrid(bool bInClearHitTestGrid)
```

Выполняет присваивание bClearHitTestGrid из bInClearHitTestGrid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bClearHitTestGrid значение bInClearHitTestGrid
```

<a id="sym-1590545"></a>

## FWidgetRenderer::SetShouldClearTarget

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 40 · function

```
void FWidgetRenderer::SetShouldClearTarget(bool bShouldClear)
```

Выполняет присваивание bClearTarget из bShouldClear. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bClearTarget значение bShouldClear
```

<a id="sym-1590546"></a>

## FWidgetRenderer::GetUseGammaCorrection

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 42 · function

```
bool FWidgetRenderer::GetUseGammaCorrection() const
```

AST · строки 42–42

```
42 Возвращает bUseGammaSpace
```

<a id="sym-1590547"></a>

## FWidgetRenderer::SetUseGammaCorrection

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 43 · prototype

```
void FWidgetRenderer::SetUseGammaCorrection(bool bInUseGammaSpace)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586799)

<a id="sym-1590548"></a>

## FWidgetRenderer::SetApplyColorDeficiencyCorrection

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 45 · prototype

```
void FWidgetRenderer::SetApplyColorDeficiencyCorrection(bool bInApplyColorCorrection)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586800)

<a id="sym-1590549"></a>

## FWidgetRenderer::GetSlateRenderer

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 47 · prototype

```
ISlate3DRenderer * FWidgetRenderer::GetSlateRenderer()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586798)

<a id="sym-1590550"></a>

## FWidgetRenderer::CreateTargetFor

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 49 · prototype

```
UTextureRenderTarget2D * FWidgetRenderer::CreateTargetFor(FVector2D DrawSize,TextureFilter InFilter,bool bUseGammaCorrection)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586802)

<a id="sym-1590551"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 51 · prototype

```
UTextureRenderTarget2D * FWidgetRenderer::DrawWidget(const TSharedRef<SWidget> & Widget,FVector2D DrawSize)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586801)

<a id="sym-1590552"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 53 · prototype

```
void FWidgetRenderer::DrawWidget(FRenderTarget * RenderTarget,const TSharedRef<SWidget> & Widget,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586803)

<a id="sym-1590553"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 60 · prototype

```
void FWidgetRenderer::DrawWidget(UTextureRenderTarget2D * RenderTarget,const TSharedRef<SWidget> & Widget,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586804)

<a id="sym-1590554"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 67 · prototype

```
void FWidgetRenderer::DrawWidget(FRenderTarget * RenderTarget,const TSharedRef<SWidget> & Widget,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586805)

<a id="sym-1590555"></a>

## FWidgetRenderer::DrawWidget

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 75 · prototype

```
void FWidgetRenderer::DrawWidget(UTextureRenderTarget2D * RenderTarget,const TSharedRef<SWidget> & Widget,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586806)

<a id="sym-1590556"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 83 · prototype

```
void FWidgetRenderer::DrawWindow(FRenderTarget * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586807)

<a id="sym-1590557"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 92 · prototype

```
void FWidgetRenderer::DrawWindow(UTextureRenderTarget2D * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,float Scale,FVector2D DrawSize,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586808)

<a id="sym-1590558"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 101 · prototype

```
void FWidgetRenderer::DrawWindow(FRenderTarget * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586809)

<a id="sym-1590559"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 110 · prototype

```
void FWidgetRenderer::DrawWindow(UTextureRenderTarget2D * RenderTarget,FHittestGrid & HitTestGrid,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586810)

<a id="sym-1590560"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 119 · prototype

```
void FWidgetRenderer::DrawWindow(const FPaintArgs & PaintArgs,FRenderTarget * RenderTarget,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586811)

<a id="sym-1590561"></a>

## FWidgetRenderer::DrawWindow

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 128 · prototype

```
void FWidgetRenderer::DrawWindow(const FPaintArgs & PaintArgs,UTextureRenderTarget2D * RenderTarget,TSharedRef<SWindow> Window,FGeometry WindowGeometry,FSlateRect WindowClipRect,float DeltaTime,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586812)

<a id="sym-1590562"></a>

## FWidgetRenderer::DrawInvalidationRoot

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 137 · prototype

```
bool FWidgetRenderer::DrawInvalidationRoot(TSharedRef<SVirtualWindow> & VirtualWindow,UTextureRenderTarget2D * RenderTarget,FSlateInvalidationRoot & Root,const FSlateInvalidationContext & Context,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586813)

<a id="sym-1590563"></a>

## FWidgetRenderer::DrawInvalidationRoot

Source/Runtime/UMG/Public/Slate/WidgetRenderer.h, строка 144 · prototype

```
bool FWidgetRenderer::DrawInvalidationRoot(TSharedRef<SVirtualWindow> & VirtualWindow,UTextureRenderTarget2D * RenderTarget,FPaintArgs PaintArgs,float DrawScale,FVector2D DrawSize,bool bDeferRenderTargetUpdate=false)
```

[Разбор связанной реализации](symbols-1587.md#sym-1586814)

<a id="sym-1590564"></a>

## FWidgetTransform::GENERATED_USTRUCT_BODY

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 17 · prototype

```
FWidgetTransform::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1590565"></a>

## FWidgetTransform::FWidgetTransform

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 39 · function

```
FWidgetTransform::FWidgetTransform()
```

AST · строки 39–45

```
40 Инициализирует — : Translation(FVector2D::ZeroVector) , Scale(FVector2D::UnitVector) , Shear(FVector2D::ZeroVector) , Angle(0)
44 Пустое тело функции.
```

<a id="sym-1590566"></a>

## FWidgetTransform::FWidgetTransform

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 47 · function

```
FWidgetTransform::FWidgetTransform(const FVector2D & InTranslation,const FVector2D & InScale,const FVector2D & InShear,float InAngle)
```

AST · строки 47–53

```
48 Инициализирует — : Translation(InTranslation) , Scale(InScale) , Shear(InShear) , Angle(InAngle)
52 Пустое тело функции.
```

<a id="sym-1590567"></a>

## FWidgetTransform::IsIdentity

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 55 · function

```
bool FWidgetTransform::IsIdentity() const
```

AST · строки 55–60

```
57 Объявляет — const static FWidgetTransform Identity;
59 Возвращает Identity == *this
```

<a id="sym-1590568"></a>

## FWidgetTransform::operator ==

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 62 · function

```
bool FWidgetTransform::operator ==(const FWidgetTransform & Other) const
```

AST · строки 62–65

```
64 Возвращает Scale == Other.Scale && Shear == Other.Shear && Angle == Other.Angle && Translation == Other.Translation
```

<a id="sym-1590569"></a>

## FWidgetTransform::operator !=

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 67 · function

```
bool FWidgetTransform::operator !=(const FWidgetTransform & Other) const
```

AST · строки 67–70

```
69 Возвращает !( *this == Other )
```

<a id="sym-1590570"></a>

## FWidgetTransform::ToSlateRenderTransform

Source/Runtime/UMG/Public/Slate/WidgetTransform.h, строка 72 · function

```
FSlateRenderTransform FWidgetTransform::ToSlateRenderTransform() const
```

AST · строки 72–79

```
74 Возвращает ::Concatenate( FScale2D(Scale), FShear2D::FromShearAngles(Shear), FQuat2D(FMath::DegreesToRadians(Angle)), FVector2D(Translation))
```

<a id="sym-1590571"></a>

## FUMGStyle::Initialize

Source/Runtime/UMG/Public/UMGStyle.h, строка 13 · prototype

```
void FUMGStyle::Initialize()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586842)

<a id="sym-1590572"></a>

## FUMGStyle::Shutdown

Source/Runtime/UMG/Public/UMGStyle.h, строка 15 · prototype

```
void FUMGStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586843)

<a id="sym-1590573"></a>

## FUMGStyle::ReloadTextures

Source/Runtime/UMG/Public/UMGStyle.h, строка 18 · prototype

```
void FUMGStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586846)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-1590574"></a>

## FUMGStyle::Get

Source/Runtime/UMG/Public/UMGStyle.h, строка 21 · prototype

```
const ISlateStyle & FUMGStyle::Get()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586847)

Комментарий исходника

```
@return The Slate style set for the UMG Style
```

<a id="sym-1590575"></a>

## FUMGStyle::GetStyleSetName

Source/Runtime/UMG/Public/UMGStyle.h, строка 23 · prototype

```
FName FUMGStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586844)

<a id="sym-1590576"></a>

## FUMGStyle::Create

Source/Runtime/UMG/Public/UMGStyle.h, строка 27 · prototype

```
TSharedRef<class FSlateStyleSet> FUMGStyle::Create()
```

[Разбор связанной реализации](symbols-1587.md#sym-1586845)

<a id="sym-1590577"></a>

## FDirectPathObjectLocator::Resolve

Source/Runtime/UniversalObjectLocator/Private/DirectPathObjectLocator.cpp, строка 14 · function

```
UE::UniversalObjectLocator::FResolveResult FDirectPathObjectLocator::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 14–33

```
16 Объявляет — using namespace UE::UniversalObjectLocator;
18 Если (UObject* Object = Path.ResolveObject())
20   Возвращает FResolveResultData(Object)
23 Если (EnumHasAnyFlags(Params.Flags, ELocatorResolveFlags::Load))
25   Объявляет — UObject* Object = Path.TryLoad();
27   Объявляет — FResolveResultData Result(Object);
28   Записывает в Result.Flags.bWasLoaded значение Object != nullptr
29   Возвращает Result
32 Возвращает FResolveResult()
```

<a id="sym-1590578"></a>

## FDirectPathObjectLocator::Initialize

Source/Runtime/UniversalObjectLocator/Private/DirectPathObjectLocator.cpp, строка 35 · function

```
UE::UniversalObjectLocator::FInitializeResult FDirectPathObjectLocator::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 35–41

```
37 Объявляет — using namespace UE::UniversalObjectLocator;
39 Вызывает Path.SetPath(InParams.Object->GetPathName())
40 Возвращает FInitializeResult::Absolute()
```

<a id="sym-1590579"></a>

## FDirectPathObjectLocator::ToString

Source/Runtime/UniversalObjectLocator/Private/DirectPathObjectLocator.cpp, строка 43 · function

```
void FDirectPathObjectLocator::ToString(FStringBuilderBase & OutStringBuilder) const
```

Передаёт управление Path.AppendString с аргументами OutStringBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Path.AppendString(OutStringBuilder)
```

<a id="sym-1590580"></a>

## FDirectPathObjectLocator::TryParseString

Source/Runtime/UniversalObjectLocator/Private/DirectPathObjectLocator.cpp, строка 48 · function

```
UE::UniversalObjectLocator::FParseStringResult FDirectPathObjectLocator::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 48–52

```
50 Записывает в Path значение InString
51 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-1590581"></a>

## FDirectPathObjectLocator::ComputePriority

Source/Runtime/UniversalObjectLocator/Private/DirectPathObjectLocator.cpp, строка 54 · function

```
uint32 FDirectPathObjectLocator::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 54–58

```
57 Возвращает 0
```

<a id="sym-1590582"></a>

## FSubObjectLocator::Resolve

Source/Runtime/UniversalObjectLocator/Private/SubObjectLocator.cpp, строка 14 · function

```
UE::UniversalObjectLocator::FResolveResult FSubObjectLocator::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 14–28

```
16 Объявляет — using namespace UE::UniversalObjectLocator;
18 Если (UObject* NonConstContext = const_cast<UObject*>(Params.Context))
20   Объявляет — UObject* Result = nullptr;
21   Если (!NonConstContext->ResolveSubobject(*PathWithinContext, Result, false))
23     Записывает в Result значение FindObject<UObject>(NonConstContext, *PathWithinContext)
25   Возвращает FResolveResultData(Result)
27 Возвращает FResolveResult()
```

<a id="sym-1590583"></a>

## FSubObjectLocator::Initialize

Source/Runtime/UniversalObjectLocator/Private/SubObjectLocator.cpp, строка 30 · function

```
UE::UniversalObjectLocator::FInitializeResult FSubObjectLocator::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 30–47

```
32 Объявляет — using namespace UE::UniversalObjectLocator;
34 Вызывает PathWithinContext.Reset()
35 Если (ensureMsgf(InParams.Context && InParams.Object->IsIn(InParams.Context), TEXT("Unable to create a reference to %s from context %s since the object does not exist within the context"), *InParams.Object->GetName(), InParams.Context ? *InParams.Context->GetName() : TEXT("<<none>>")) )
41   Вызывает InParams.Object->GetPathName(InParams.Context, PathWithinContext)
43   Возвращает FInitializeResult::Relative(InParams.Context)
46 Возвращает FInitializeResult::Failure()
```

<a id="sym-1590584"></a>

## FSubObjectLocator::ToString

Source/Runtime/UniversalObjectLocator/Private/SubObjectLocator.cpp, строка 49 · function

```
void FSubObjectLocator::ToString(FStringBuilderBase & OutStringBuilder) const
```

Передаёт управление OutStringBuilder.Append с аргументами PathWithinContext. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает OutStringBuilder.Append(PathWithinContext)
```

<a id="sym-1590585"></a>

## FSubObjectLocator::TryParseString

Source/Runtime/UniversalObjectLocator/Private/SubObjectLocator.cpp, строка 54 · function

```
UE::UniversalObjectLocator::FParseStringResult FSubObjectLocator::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 54–59

```
56 Вызывает PathWithinContext.Reset(InString.Len())
57 Вызывает PathWithinContext.Append(InString.GetData(), InString.Len())
58 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-1590586"></a>

## FSubObjectLocator::ComputePriority

Source/Runtime/UniversalObjectLocator/Private/SubObjectLocator.cpp, строка 61 · function

```
uint32 FSubObjectLocator::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 61–71

```
64 Если (Context && ObjectToReference->IsIn(Context))
66   Возвращает 1000
70 Возвращает 0
```

<a id="sym-1590587"></a>

## UE::UniversalObjectLocator::FindBestFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 19 · prototype

```
const FFragmentType * UE::UniversalObjectLocator::FindBestFragmentType(const UObject * Object,UObject * Context)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590623)

<a id="sym-1590588"></a>

## operator ==

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 23 · function

```
bool operator ==(const FUniversalObjectLocator & A,const FUniversalObjectLocator & B)
```

Результат определяет оператор == для левого операнда A.Fragments и правого операнда B.Fragments.

AST · строки 23–26

```
25 Возвращает A.Fragments == B.Fragments
```

<a id="sym-1590589"></a>

## operator !=

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 28 · function

```
bool operator !=(const FUniversalObjectLocator & A,const FUniversalObjectLocator & B)
```

Результат определяет оператор != для левого операнда A.Fragments и правого операнда B.Fragments.

AST · строки 28–31

```
30 Возвращает A.Fragments != B.Fragments
```

<a id="sym-1590590"></a>

## GetTypeHash

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 33 · function

```
uint32 GetTypeHash(const FUniversalObjectLocator & Locator)
```

Возвращает результат GetTypeHash с аргументами Locator.Fragments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetTypeHash(Locator.Fragments)
```

<a id="sym-1590591"></a>

## FUniversalObjectLocator::FUniversalObjectLocator

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 38 · function

```
FUniversalObjectLocator::FUniversalObjectLocator()
```

AST · строки 38–41

```
39 Пустое тело функции.
```

<a id="sym-1590592"></a>

## FUniversalObjectLocator::FUniversalObjectLocator

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 43 · function

```
FUniversalObjectLocator::FUniversalObjectLocator(UObject * Object,UObject * Context,UObject * StopAtContext)
```

Передаёт управление Reset с аргументами Object, Context, StopAtContext. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Reset(Object, Context, StopAtContext)
```

<a id="sym-1590593"></a>

## FUniversalObjectLocator::Resolve

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 48 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocator::Resolve(const FResolveParams & Params) const
```

AST · строки 48–70

```
50 Объявляет — using namespace UE::UniversalObjectLocator;
52 Если (UE::IsSavingPackage(nullptr) || IsGarbageCollecting())
54   Возвращает FResolveResult()
58 Вызывает check(!EnumHasAllFlags(Params.Flags, ELocatorResolveFlags::Load | ELocatorResolveFlags::Unload))
60 Вызывает check(!EnumHasAllFlags(Params.Flags, ELocatorResolveFlags::WillWait) || EnumHasAllFlags(Params.Flags, ELocatorResolveFlags::Async))
62 Если (EnumHasAnyFlags(Params.Flags, ELocatorResolveFlags::Async))
64   Возвращает ResolveAsyncImpl(Params)
66 Иначе
68   Возвращает ResolveSyncImpl(Params)
```

<a id="sym-1590594"></a>

## FUniversalObjectLocator::ResolveSyncImpl

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 72 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocator::ResolveSyncImpl(const FResolveParams & Params) const
```

AST · строки 72–138

```
74 Объявляет — using namespace UE::UniversalObjectLocator;
76 Вызывает check(!EnumHasAnyFlags(Params.Flags, ELocatorResolveFlags::Async))
78 Объявляет — FResolveResult EmptyResult;
80 Если (Fragments.Num() == 0)
82   Возвращает EmptyResult
85 Если (Fragments.Num() == 1)
87   Возвращает Fragments[0].Resolve(Params)
90 Объявляет — bool bLoadedIndirectly = false;
92 Объявляет — FResolveResult LastResult;
94 Объявляет — UObject* CurrentContext = Params.Context;
95 Объявляет — const int32 Num = Fragments.Num();
96 Цикл — for (int32 Index = 0; Index < Num; ++Index)
98   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Fragments[Index];
100   Объявляет — const bool bLastFragment = Index == (Num-1);
103   Объявляет — FResolveParams RelativeParams(CurrentContext, Params.Flags);
104   Если (!bLastFragment)
106     Обновляет RelativeParams.Flags операцией &= с ~ELocatorResolveFlags::Unload
109   Записывает в LastResult значение Fragment.Resolve(RelativeParams)
111   Если (EnumHasAnyFlags(RelativeParams.Flags, ELocatorResolveFlags::Unload))
113     Возвращает LastResult
116   Объявляет — FResolveResultData ResultData = LastResult.SyncGet();
117   Если (ResultData.Object == nullptr)
120     Возвращает EmptyResult
123   Записывает в CurrentContext значение ResultData.Object
127   Если (bLastFragment)
129     Записывает в ResultData.Flags.bWasLoadedIndirectly значение bLoadedIndirectly
131   Иначе
133     Обновляет bLoadedIndirectly операцией |= с ResultData.Flags.bWasLoaded
137 Возвращает LastResult
```

<a id="sym-1590595"></a>

## FUniversalObjectLocator::ResolveAsyncImpl

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 140 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocator::ResolveAsyncImpl(const FResolveParams & Params) const
```

AST · строки 140–241

```
142 Объявляет — using namespace UE::UniversalObjectLocator;
144 Вызывает check(EnumHasAnyFlags(Params.Flags, ELocatorResolveFlags::Async))
146 Если (Fragments.Num() == 0)
148   Возвращает FResolveResult()
151 Операция — struct FState : TSharedFromThis<FState> { FState(const TArray<FUniversalObjectLocatorFragment>& InFragments, ELocatorResolveFlags InInputResolveFlags) : FragmentsCopy(InFragments) , CurrentIndex(-1) , InputResolveFlags(InInputResolveFlags) {} void ProcessNext(FResolveResultData LastResult) { const int32 Index = ++CurrentIndex; const bool bFinished = Index == FragmentsCopy.Num(); const bool bLastFragment = Index == (FragmentsCopy.Num()-1); UObject* Context = LastResult.Object; // If the previous one was loaded or created, any subsequent operations are loaded indirectly if (!bLastFragment) { bLoadedIndirectly = LastResult.Flags.bWasLoaded; } const bool bCannotContinue = Context == nullptr && Index != 0; if (bFinished || bCannotContinue) { if (AsyncResult.IsSet()) { LastResult.Flags.bWasLoadedIndirectly = bLoadedIndirectly; AsyncResult->SetValue(LastResult); } else { FinalResult = FResolveResult(LastResult); } return; } // Try and resolve this one FResolveParams RelativeParams(Context, InputResolveFlags); // Only unload the last one if (!bLastFragment) { RelativeParams.Flags &= ~ELocatorResolveFlags::Unload; } FResolveResult Result = FragmentsCopy[Index].Resolve(RelativeParams); // If we don't need to wait, call the next one immediately if (!Result.NeedsWait()) { ProcessNext(Result.SyncGet()); return; } // We need to wait for something to complete... // If the currently held FinalResult is not async, we need to make it so if (!FinalResult.IsAsync()) { check(!AsyncResult.IsSet()); AsyncResult.Emplace(); FinalResult = FResolveResult(AsyncResult->GetFuture()); } // Set the continuation Result.AsyncGet( [State = AsShared()](const FResolveResultData& InValue) { State->ProcessNext(InValue); } ); } TArray<FUniversalObjectLocatorFragment> FragmentsCopy; TOptional< TPromise<FResolveResultData> > AsyncResult; FResolveResult FinalResult; int32 CurrentIndex; ELocatorResolveFlags InputResolveFlags; bool bLoadedIndirectly = false; }
238 Объявляет — TSharedPtr<FState> SharedState = MakeShared<FState>(this->Fragments, Params.Flags);
239 Вызывает SharedState->ProcessNext(nullptr)
240 Возвращает MoveTemp(SharedState->FinalResult)
```

<a id="sym-1590596"></a>

## FUniversalObjectLocator::ResolveAsyncImpl::FState::FState

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 153 · function

```
FUniversalObjectLocator::ResolveAsyncImpl::FState::FState(const TArray<FUniversalObjectLocatorFragment> & InFragments,ELocatorResolveFlags InInputResolveFlags)
```

AST · строки 153–157

```
154 Инициализирует — : FragmentsCopy(InFragments) , CurrentIndex(-1) , InputResolveFlags(InInputResolveFlags)
157 Пустое тело функции.
```

<a id="sym-1590597"></a>

## FUniversalObjectLocator::ResolveAsyncImpl::FState::ProcessNext

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 159 · function

```
void FUniversalObjectLocator::ResolveAsyncImpl::FState::ProcessNext(FResolveResultData LastResult)
```

AST · строки 159–223

```
161 Объявляет — const int32 Index = ++CurrentIndex;
163 Объявляет — const bool bFinished = Index == FragmentsCopy.Num();
164 Объявляет — const bool bLastFragment = Index == (FragmentsCopy.Num()-1);
166 Объявляет — UObject* Context = LastResult.Object;
169 Если (!bLastFragment)
171   Записывает в bLoadedIndirectly значение LastResult.Flags.bWasLoaded
174 Объявляет — const bool bCannotContinue = Context == nullptr && Index != 0;
175 Если (bFinished || bCannotContinue)
177   Если (AsyncResult.IsSet())
179     Записывает в LastResult.Flags.bWasLoadedIndirectly значение bLoadedIndirectly
180     Вызывает AsyncResult->SetValue(LastResult)
182   Иначе
184     Записывает в FinalResult значение FResolveResult(LastResult)
186   Завершает вызов без значения
190 Объявляет — FResolveParams RelativeParams(Context, InputResolveFlags);
193 Если (!bLastFragment)
195   Обновляет RelativeParams.Flags операцией &= с ~ELocatorResolveFlags::Unload
198 Объявляет — FResolveResult Result = FragmentsCopy[Index].Resolve(RelativeParams);
201 Если (!Result.NeedsWait())
203   Вызывает ProcessNext(Result.SyncGet())
204   Завершает вызов без значения
209 Если (!FinalResult.IsAsync())
211   Вызывает check(!AsyncResult.IsSet())
212   Вызывает AsyncResult.Emplace()
213   Записывает в FinalResult значение FResolveResult(AsyncResult->GetFuture())
217 Вызывает Result.AsyncGet( [State = AsShared()](const FResolveResultData& InValue) { State->ProcessNext(InValue); } )
```

<a id="sym-1590598"></a>

## FUniversalObjectLocator::ResolveAsyncImpl::FState::ProcessNext::__anona3b02a2a0102

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 219 · function

```
FUniversalObjectLocator::ResolveAsyncImpl::FState::ProcessNext::__anona3b02a2a0102(const FResolveResultData& InValue)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [State = AsShared()]
220 Вызывает State->ProcessNext(InValue)
```

<a id="sym-1590599"></a>

## FUniversalObjectLocator::SyncFind

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 243 · function

```
UObject * FUniversalObjectLocator::SyncFind(UObject * Context) const
```

AST · строки 243–246

```
245 Возвращает Resolve(FResolveParams::SyncFind(Context)).SyncGet().Object
```

<a id="sym-1590600"></a>

## FUniversalObjectLocator::SyncLoad

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 248 · function

```
UObject * FUniversalObjectLocator::SyncLoad(UObject * Context) const
```

AST · строки 248–251

```
250 Возвращает Resolve(FResolveParams::SyncLoad(Context)).SyncGet().Object
```

<a id="sym-1590601"></a>

## FUniversalObjectLocator::SyncUnload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 253 · function

```
void FUniversalObjectLocator::SyncUnload(UObject * Context) const
```

AST · строки 253–256

```
255 Вызывает Resolve(FResolveParams::SyncUnload(Context)).SyncGet()
```

<a id="sym-1590602"></a>

## FUniversalObjectLocator::AsyncFind

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 258 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocator::AsyncFind(UObject * Context) const
```

AST · строки 258–261

```
260 Возвращает Resolve(FResolveParams::AsyncFind(Context))
```

<a id="sym-1590603"></a>

## FUniversalObjectLocator::AsyncLoad

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 263 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocator::AsyncLoad(UObject * Context) const
```

AST · строки 263–266

```
265 Возвращает Resolve(FResolveParams::AsyncLoad(Context))
```

<a id="sym-1590604"></a>

## FUniversalObjectLocator::AsyncUnload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 268 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocator::AsyncUnload(UObject * Context) const
```

AST · строки 268–271

```
270 Возвращает Resolve(FResolveParams::AsyncUnload(Context))
```

<a id="sym-1590605"></a>

## FUniversalObjectLocator::Reset

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 273 · function

```
void FUniversalObjectLocator::Reset()
```

Передаёт управление Fragments.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Fragments.Empty()
```

<a id="sym-1590606"></a>

## FUniversalObjectLocator::Reset

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 278 · function

```
void FUniversalObjectLocator::Reset(UObject * InObject,UObject * Context,UObject * StopAtContext)
```

AST · строки 278–286

```
280 Вызывает Fragments.Reset()
281 Если (!InObject || !AddFragment(InObject, Context, StopAtContext))
284   Вызывает Fragments.Empty()
```

<a id="sym-1590607"></a>

## FUniversalObjectLocator::AddFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 288 · function

```
void FUniversalObjectLocator::AddFragment(FUniversalObjectLocatorFragment && InFragment)
```

AST · строки 288–291

```
290 Вызывает Fragments.Emplace(MoveTemp(InFragment))
```

<a id="sym-1590608"></a>

## FUniversalObjectLocator::GetLastFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 293 · function

```
const UE::UniversalObjectLocator::FFragmentType * FUniversalObjectLocator::GetLastFragmentType() const
```

AST · строки 293–296

```
295 Возвращает Fragments.Num() != 0 ? Fragments.Last().GetFragmentType() : nullptr
```

<a id="sym-1590609"></a>

## FUniversalObjectLocator::GetLastFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 298 · function

```
UE::UniversalObjectLocator::FFragmentTypeHandle FUniversalObjectLocator::GetLastFragmentTypeHandle() const
```

AST · строки 298–301

```
300 Возвращает Fragments.Num() != 0 ? Fragments.Last().GetFragmentTypeHandle() : UE::UniversalObjectLocator::FFragmentTypeHandle()
```

<a id="sym-1590610"></a>

## FUniversalObjectLocator::GetLastFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 303 · function

```
FUniversalObjectLocatorFragment * FUniversalObjectLocator::GetLastFragment()
```

AST · строки 303–306

```
305 Возвращает Fragments.Num() != 0 ? &Fragments.Last() : nullptr
```

<a id="sym-1590611"></a>

## FUniversalObjectLocator::GetLastFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 308 · function

```
const FUniversalObjectLocatorFragment * FUniversalObjectLocator::GetLastFragment() const
```

AST · строки 308–311

```
310 Возвращает Fragments.Num() != 0 ? &Fragments.Last() : nullptr
```

<a id="sym-1590612"></a>

## FUniversalObjectLocator::ForEachFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 313 · function

```
bool FUniversalObjectLocator::ForEachFragment(TFunctionRef<bool (int32,int32,const FUniversalObjectLocatorFragment &)> InFunction) const
```

AST · строки 313–324

```
315 Цикл — for (int32 FragmentIndex = 0, NumFragments = Fragments.Num(); FragmentIndex < NumFragments; ++FragmentIndex)
317   Если (!InFunction(FragmentIndex, NumFragments, Fragments[FragmentIndex]))
319     Возвращает false
323 Возвращает true
```

<a id="sym-1590613"></a>

## FUniversalObjectLocator::GetDefaultFlags

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 326 · function

```
UE::UniversalObjectLocator::EFragmentTypeFlags FUniversalObjectLocator::GetDefaultFlags() const
```

AST · строки 326–339

```
328 Объявляет — using namespace UE::UniversalObjectLocator;
329 Объявляет — EFragmentTypeFlags Flags = EFragmentTypeFlags::None;
331 Перебор — for (const FUniversalObjectLocatorFragment& Fragment : Fragments)
333   Если (const FFragmentType* FragmentTypePtr = Fragment.GetFragmentType())
335     Вызывает EnumAddFlags(Flags, FragmentTypePtr->Flags)
338 Возвращает Flags
```

<a id="sym-1590614"></a>

## FUniversalObjectLocator::ToString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 341 · function

```
void FUniversalObjectLocator::ToString(FStringBuilderBase & OutString) const
```

AST · строки 341–405

```
343 Объявляет — using namespace UE::UniversalObjectLocator;
348 Объявляет — TStringBuilder<128> PayloadScratchSpace;
350 Обновляет OutString операцией += с MagicLeadingString
352 Объявляет — int32 NumPrintedTypes = 0;
353 Объявляет — int32 NumPrintedPayloads = 0;
356 Цикл — for (int32 Index = 0; Index < Fragments.Num(); ++Index)
358   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Fragments[Index];
359   Если (const FFragmentType* FragmentTypePtr = Fragment.GetFragmentType())
361     Если (NumPrintedTypes != 0)
363       Обновляет OutString операцией += с '/'
366     Вызывает FragmentTypePtr->FragmentTypeID.AppendString(OutString)
367     Операция — ++NumPrintedTypes
371 Если (NumPrintedTypes == 0)
373   Обновляет OutString операцией += с TEXT("none")
374   Завершает вызов без значения
377 Обновляет OutString операцией += с TEXT("?")
380 Цикл — for (int32 Index = 0; Index < Fragments.Num(); ++Index)
382   Объявляет — const FUniversalObjectLocatorFragment& Fragment = Fragments[Index];
384   Объявляет — const FFragmentType* FragmentTypePtr = Fragment.GetFragmentType();
385   Объявляет — const UStruct* FragmentStruct = FragmentTypePtr ? FragmentTypePtr->GetStruct() : nullptr;
387   Если (FragmentStruct)
389     Если (NumPrintedPayloads != 0)
391       Обновляет OutString операцией += с '&'
394     Вызывает PayloadScratchSpace.Reset()
395     Вызывает FragmentTypePtr->ToString(Fragment.GetPayload(), PayloadScratchSpace)
396     Если (PayloadScratchSpace.Len() != 0)
398       Вызывает OutString.Appendf(TEXT("payload%i="), Index)
399       Вызывает OutString.Append(PayloadScratchSpace.ToView())
402     Операция — ++NumPrintedPayloads
```

<a id="sym-1590615"></a>

## FUniversalObjectLocator::TryParseString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 407 · function

```
UE::UniversalObjectLocator::FParseStringResult FUniversalObjectLocator::TryParseString(FStringView InString,const FParseStringParams & InParams)
```

AST · строки 407–598

```
409 Объявляет — using namespace UE::UniversalObjectLocator;
411 Объявляет — FParseStringResult Result;
413 Если (!InString.StartsWith(MagicLeadingString, ESearchCase::IgnoreCase))
415   Возвращает Result.Failure(UE_UOL_PARSE_ERROR(InParams, LOCTEXT("Error_MissingScheme", "String does not start with uobj://")))
418 Записывает в InString значение Result.Progress(InString, MagicLeadingString.Len())
419 Если (InString.Len() == 0)
421   Возвращает Result.Failure(UE_UOL_PARSE_ERROR(InParams, LOCTEXT("Error_EmptyPath", "Path is empty.")))
424 Если (InString.Compare(TEXTVIEW("none"), ESearchCase::IgnoreCase) == 0)
426   Вызывает Reset()
427   Возвращает Result.Success()
430 Объявляет — FUniversalObjectLocator Tmp;
433 Объявляет — bool bFinishedParsingFragments = false;
434 Цикл с условием — while (InString.Len() != 0 && !bFinishedParsingFragments)
437   Объявляет — const int32 NextDelimiter = UE::String::FindFirstOfAnyChar(InString, TEXTVIEW("/?#"));
439   Объявляет — FStringView ThisFragment = InString;
440   Если (NextDelimiter != INDEX_NONE)
444     Записывает в bFinishedParsingFragments значение (InString[NextDelimiter] == '?')
448     Записывает в ThisFragment значение InString.Left(NextDelimiter)
452     Если (InString[NextDelimiter] == '#')
456       Обновляет Result.NumCharsParsed операцией += с NextDelimiter
457       Вызывает InString.Reset()
459     Иначе
462       Записывает в InString значение Result.Progress(InString, NextDelimiter + 1)
466     Если (ThisFragment.Len() == 0)
468       Переходит к следующей итерации — continue;
471   Иначе
474     Обновляет Result.NumCharsParsed операцией += с InString.Len()
475     Вызывает InString.Reset()
478   Объявляет — FUniversalObjectLocatorFragment& NewFragment = Tmp.Fragments.Emplace_GetRef();
480   Объявляет — FParseStringResult TypeResult = NewFragment.TryParseFragmentType(ThisFragment, InParams);
481   Обновляет Result.NumCharsParsed операцией += с TypeResult.NumCharsParsed
482   Если (!TypeResult)
484     Возвращает Result.Failure( UE_UOL_PARSE_ERROR( InParams, FText::Format( LOCTEXT("Error_InvalidFragmentType", "Fragment Type specifier is invalid: {0}."), FText::FromStringView(ThisFragment) ) ) )
497 Объявляет — bool bFinishedParsingPayloads = false;
498 Цикл с условием — while (InString.Len() != 0 && !bFinishedParsingPayloads)
501   Объявляет — const int32 NextDelimiter = UE::String::FindFirstOfAnyChar(InString, TEXTVIEW("&#"));
503   Объявляет — FStringView ThisPayload = InString;
504   Если (NextDelimiter != INDEX_NONE)
508     Записывает в bFinishedParsingFragments значение (InString[NextDelimiter] == '#')
512     Записывает в ThisPayload значение InString.Left(NextDelimiter)
515     Записывает в InString значение Result.Progress(InString, NextDelimiter + 1)
518     Если (ThisPayload.Len() == 0)
520       Переходит к следующей итерации — continue;
523   Иначе
526     Обновляет Result.NumCharsParsed операцией += с InString.Len()
527     Вызывает InString.Reset()
530   Объявляет — static constexpr FStringView PayloadString = TEXTVIEW("payload");
533   Объявляет — const int32 EqualsDelimiter = UE::String::FindFirstChar(ThisPayload, '=');
534   Если (EqualsDelimiter != INDEX_NONE && ThisPayload.StartsWith(PayloadString, ESearchCase::IgnoreCase) && ThisPayload.Len() > 8)
536     Объявляет — int32 NumChars = 0;
537     Объявляет — uint32 ParsedIndex = 0;
539     Если (!ParseUnsignedInteger(ThisPayload.RightChop(PayloadString.Len()), ParsedIndex, &NumChars) || ParsedIndex > static_cast<uint32>(std::numeric_limits<int32>::max()))
542       Обновляет Result.NumCharsParsed операцией += с ThisPayload.Len()
543       Переходит к следующей итерации — continue;
545     Иначе
545       Если (ParsedIndex >= static_cast<uint32>(Tmp.Fragments.Num()))
548         Обновляет Result.NumCharsParsed операцией += с ThisPayload.Len()
549         Переходит к следующей итерации — continue;
553     Если (PayloadString.Len() + NumChars != EqualsDelimiter)
555       Обновляет Result.NumCharsParsed операцией += с ThisPayload.Len()
556       Переходит к следующей итерации — continue;
560     Записывает в ThisPayload значение Result.Progress(ThisPayload, PayloadString.Len() + NumChars + 1)
562     Если (ThisPayload.Len() == 0)
565       Переходит к следующей итерации — continue;
568     Объявляет — const int32 FragmentIndex = static_cast<int32>(ParsedIndex);
569     Если (!Tmp.Fragments.IsValidIndex(FragmentIndex))
572       Переходит к следующей итерации — continue;
575     Объявляет — FUniversalObjectLocatorFragment& Fragment = Tmp.Fragments[FragmentIndex];
577     Объявляет — FParseStringResult PayloadResult = Fragment.TryParseFragmentPayload(ThisPayload, InParams);
578     Обновляет Result.NumCharsParsed операцией += с PayloadResult.NumCharsParsed
579     Если (!PayloadResult)
581       Объявляет — const FFragmentType* Type = Fragment.GetFragmentType();
583       Возвращает Result.Failure( UE_UOL_PARSE_ERROR(InParams, FText::Format( LOCTEXT("Error_InvalidPayload", "Payload is invalid for fragment type {0}: {1}."), FText::FromName(Type ? Type->FragmentTypeID : NAME_None), FText::FromStringView(ThisPayload) ) ) )
596 Записывает в *this значение MoveTemp(Tmp)
597 Возвращает Result.Success()
```

<a id="sym-1590616"></a>

## FUniversalObjectLocator::FromString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 600 · function

```
FUniversalObjectLocator FUniversalObjectLocator::FromString(FStringView InString,const FParseStringParams & InParams)
```

AST · строки 600–605

```
602 Объявляет — FUniversalObjectLocator Locator;
603 Вызывает Locator.TryParseString(InString, InParams)
604 Возвращает Locator
```

<a id="sym-1590617"></a>

## FUniversalObjectLocator::AddFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 607 · function

```
bool FUniversalObjectLocator::AddFragment(const UObject * Object,UObject * Context,UObject * StopAtContext)
```

AST · строки 607–641

```
609 Объявляет — using namespace UE::UniversalObjectLocator;
611 Объявляет — const FFragmentType* FragmentType = FindBestFragmentType(Object, Context);
612 Если (!FragmentType)
614   Возвращает false
618 Объявляет — FUniversalObjectLocatorFragment NewLocator(*FragmentType);
619 Объявляет — FInitializeResult Result = FragmentType->InitializePayload(NewLocator.GetPayload(), FInitializeParams { Object, Context });
621 Если (Result.Type == ELocatorType::Undefined)
623   Возвращает false
627 Если (Result.Type == ELocatorType::Relative && Result.RelativeToContext != Context)
629   Если (ensureMsgf(Result.RelativeToContext, TEXT("Payload initialization reported a relative locator but did not specify what it is relative to.")))
631     Если (StopAtContext != Result.RelativeToContext)
633       Вызывает AddFragment(Result.RelativeToContext, nullptr, StopAtContext)
639 Вызывает Fragments.Emplace(MoveTemp(NewLocator))
640 Возвращает true
```

<a id="sym-1590618"></a>

## FUniversalObjectLocator::SerializeFromMismatchedTag

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 643 · function

```
bool FUniversalObjectLocator::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 643–667

```
645 Объявляет — static const FName NAME_SoftObjectPath = "SoftObjectPath";
647 Если (Tag.Type == NAME_SoftObjectProperty)
649   Объявляет — FSoftObjectPtr OldProperty;
650   Операция — Slot << OldProperty
652   Вызывает Fragments.Reset(1)
653   Вызывает Fragments.Emplace(TUniversalObjectLocatorFragment<FDirectPathObjectLocator>(OldProperty.ToSoftObjectPath()))
654   Возвращает true
656 Иначе
656   Если (Tag.GetType().IsStruct(NAME_SoftObjectPath))
658     Объявляет — FSoftObjectPath OldPath;
659     Операция — Slot << OldPath
661     Вызывает Fragments.Reset(1)
662     Вызывает Fragments.Emplace(TUniversalObjectLocatorFragment<FDirectPathObjectLocator>(MoveTemp(OldPath)))
663     Возвращает true
666 Возвращает false
```

<a id="sym-1590619"></a>

## FUniversalObjectLocator::ExportTextItem

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 669 · function

```
bool FUniversalObjectLocator::ExportTextItem(FString & ValueStr,const FUniversalObjectLocator & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 669–678

```
671 Объявляет — TStringBuilder<128> String;
672 Вызывает ToString(String)
674 Вызывает ValueStr.AppendChar('(')
675 Вызывает ValueStr.Append(String.ToString(), String.Len())
676 Вызывает ValueStr.AppendChar(')')
677 Возвращает true
```

<a id="sym-1590620"></a>

## FUniversalObjectLocator::ImportTextItem

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocator.cpp, строка 680 · function

```
bool FUniversalObjectLocator::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST · строки 680–709

```
682 Объявляет — using namespace UE::UniversalObjectLocator;
684 Если (Buffer && *Buffer == '(')
686   Объявляет — const TCHAR* BufferEnd = FCString::Strchr(Buffer, ')');
687   Если (Buffer != BufferEnd && (BufferEnd - Buffer) < std::numeric_limits<int32>::max())
689     Объявляет — FStringView View(Buffer + 1, int32(BufferEnd - Buffer) - 1);
690     Если (TryParseString(View, FParseStringParams()))
693       Записывает в Buffer значение BufferEnd + 1
694       Возвращает true
700 Объявляет — FSoftObjectPath Path;
701 Если (Path.ImportTextItem(Buffer, PortFlags, Parent, ErrorText, InSerializingArchive))
703   Объявляет — UObject* Object = Path.ResolveObject();
704   Вызывает Reset(Object)
705   Возвращает true
708 Возвращает false
```

<a id="sym-1590621"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUniversalObjectLocator,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1590622"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogUniversalObjectLocator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1590623"></a>

## UE::UniversalObjectLocator::FindBestFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 28 · function

```
const FFragmentType * UE::UniversalObjectLocator::FindBestFragmentType(const UObject * Object,UObject * Context)
```

AST · строки 28–50

```
31 Объявляет — uint32 BestFragmentTypePriority = 0;
32 Объявляет — const FFragmentType* BestFragmentType = nullptr;
34 Перебор — for (const FFragmentType& FragmentType : FRegistry::Get().FragmentTypes)
36   Объявляет — const uint32 ThisFragmentTypePriority = FragmentType.ComputePriority(Object, Context);
37   Если (ThisFragmentTypePriority > BestFragmentTypePriority)
39     Записывает в BestFragmentTypePriority значение ThisFragmentTypePriority
40     Записывает в BestFragmentType значение &FragmentType
44 Если (BestFragmentType && BestFragmentType->PayloadType != nullptr)
46   Возвращает BestFragmentType
49 Возвращает nullptr
```

<a id="sym-1590624"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::Resolve

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 52 · function

```
FFragmentType * UE::UniversalObjectLocator::FFragmentTypeHandle::Resolve() const
```

AST · строки 52–55

```
54 Возвращает Handle == 0xff ? nullptr : &FRegistry::Get().FragmentTypes[Handle]
```

<a id="sym-1590625"></a>

## UE::UniversalObjectLocator::MakeFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 57 · function

```
FFragmentTypeHandle UE::UniversalObjectLocator::MakeFragmentTypeHandle(const FFragmentType * FragmentType)
```

AST · строки 57–65

```
59 Вызывает check(FragmentType)
61 Объявляет — const uint64 FragmentTypeOffset = static_cast<uint64>(FragmentType - FRegistry::Get().FragmentTypes.GetData());
62 Вызывает checkf(FragmentTypeOffset < std::numeric_limits<uint8>::max(), TEXT("Maximum number of UOL FragmentTypes reached"))
64 Возвращает FFragmentTypeHandle(static_cast<uint8>(FragmentTypeOffset))
```

<a id="sym-1590626"></a>

## UE::UniversalObjectLocator::ComputeDebugHeaderLog2

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 83 · function

```
uint8 UE::UniversalObjectLocator::ComputeDebugHeaderLog2(size_t Alignment)
```

AST · строки 83–98

```
85 Ветка препроцессора — #if UE_UNIVERSALOBJECTLOCATOR_DEBUG
86   Операция — static_assert(alignof(IFragmentPayload) == 8 && sizeof(IFragmentPayload) == 8, "Unexpected alignment/size of IFragmentPayload!");
88   Объявляет — const uint32 HeaderCapacityLog2 = FMath::CeilLogTwo((uint32)FMath::Max(Alignment, sizeof(IFragmentPayload)));
92   Вызывает check(HeaderCapacityLog2 <= 63)
94   Возвращает static_cast<uint8>(HeaderCapacityLog2)
95   Ветка препроцессора — #else
96     Возвращает 0
```

<a id="sym-1590627"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 103 · function

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(const UObject * InObject,UObject * Context)
```

AST · строки 103–109

```
104 Инициализирует — : bIsInitialized(0) , bIsInline(0) , DebugHeaderSizeLog2(0)
108 Вызывает Reset(InObject, Context)
```

<a id="sym-1590628"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 111 · function

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(const UE::UniversalObjectLocator::FFragmentType & InFragmentType)
```

AST · строки 111–118

```
112 Инициализирует — : FragmentType(MakeFragmentTypeHandle(&InFragmentType)) , bIsInitialized(0) , bIsInline(0) , DebugHeaderSizeLog2(0)
117 Вызывает this->DefaultConstructPayload(InFragmentType)
```

<a id="sym-1590629"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 120 · function

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment()
```

AST · строки 120–127

```
121 Инициализирует — : bIsInitialized(0) , bIsInline(0) , DebugHeaderSizeLog2(0)
125 Операция — static_assert(sizeof(FUniversalObjectLocatorFragment) == FUniversalObjectLocatorFragment::SizeInMemory, "Unexpected size for FUniversalObjectLocatorFragment");
126 Операция — static_assert(offsetof(FUniversalObjectLocatorFragment, Data) == 0, "FUniversalObjectLocatorFragment inline data is not aligned properly");
```

<a id="sym-1590630"></a>

## FUniversalObjectLocatorFragment::~FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 129 · function

```
FUniversalObjectLocatorFragment::~FUniversalObjectLocatorFragment()
```

AST · строки 129–135

```
131 Если (bIsInitialized && !IsEngineExitRequested())
133   Вызывает DestroyPayload()
```

<a id="sym-1590631"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 137 · function

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(const FUniversalObjectLocatorFragment & RHS)
```

AST · строки 137–158

```
138 Инициализирует — : FragmentType(RHS.FragmentType) , bIsInitialized(0) , bIsInline(0) , DebugHeaderSizeLog2(0)
143 Объявляет — using namespace UE::UniversalObjectLocator;
145 Если (RHS.bIsInitialized)
147   Объявляет — const FFragmentType* ResolvedFragmentType = GetFragmentType();
148   Вызывает check(ResolvedFragmentType)
150   Вызывает this->DefaultConstructPayload(*ResolvedFragmentType)
152   Вызывает ResolvedFragmentType->PayloadType->CopyScriptStruct(this->GetPayload(), RHS.GetPayload())
154 Иначе
156   Записывает в this->bIsInitialized значение false
```

<a id="sym-1590632"></a>

## FUniversalObjectLocatorFragment::operator =

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 160 · function

```
FUniversalObjectLocatorFragment & FUniversalObjectLocatorFragment::operator =(const FUniversalObjectLocatorFragment & RHS)
```

Границы Ctags · строки 160–183

```
162 Объявляет — using namespace UE::UniversalObjectLocator;
164 Вызывает this->DestroyPayload()
166 Если (RHS.bIsInitialized)
168   Объявляет — const FFragmentType* ResolvedFragmentType = GetFragmentType();
169   Вызывает check(ResolvedFragmentType)
172   Записывает в this->FragmentType значение RHS.FragmentType
173   Вызывает this->DefaultConstructPayload(*ResolvedFragmentType)
174   Вызывает ResolvedFragmentType->PayloadType->CopyScriptStruct(this->GetPayload(), RHS.GetPayload())
176 Иначе
178   Записывает в this->bIsInitialized значение false
179   Записывает в this->FragmentType значение FFragmentTypeHandle()
182 Возвращает *this
```

<a id="sym-1590633"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 185 · function

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(FUniversalObjectLocatorFragment && RHS)
```

AST · строки 185–199

```
186 Инициализирует — : FragmentType(RHS.FragmentType) , bIsInitialized(RHS.bIsInitialized) , bIsInline(RHS.bIsInline) , DebugHeaderSizeLog2(RHS.DebugHeaderSizeLog2)
191 Объявляет — using namespace UE::UniversalObjectLocator;
193 Вызывает FMemory::Memcpy(this->Data, RHS.Data, sizeof(Data))
195 Записывает в RHS.bIsInitialized значение false
196 Записывает в RHS.bIsInline значение false
197 Записывает в RHS.DebugHeaderSizeLog2 значение 0
198 Записывает в RHS.FragmentType значение FFragmentTypeHandle()
```

<a id="sym-1590634"></a>

## FUniversalObjectLocatorFragment::operator =

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 201 · function

```
FUniversalObjectLocatorFragment & FUniversalObjectLocatorFragment::operator =(FUniversalObjectLocatorFragment && RHS)
```

Границы Ctags · строки 201–220

```
203 Объявляет — using namespace UE::UniversalObjectLocator;
205 Вызывает this->DestroyPayload()
207 Записывает в this->bIsInitialized значение RHS.bIsInitialized
208 Записывает в this->bIsInline значение RHS.bIsInline
209 Записывает в this->DebugHeaderSizeLog2 значение RHS.DebugHeaderSizeLog2
210 Записывает в this->FragmentType значение RHS.FragmentType
212 Вызывает FMemory::Memcpy(this->Data, RHS.Data, sizeof(Data))
214 Записывает в RHS.bIsInitialized значение false
215 Записывает в RHS.bIsInline значение false
216 Записывает в RHS.DebugHeaderSizeLog2 значение 0
217 Записывает в RHS.FragmentType значение FFragmentTypeHandle()
219 Возвращает *this
```

<a id="sym-1590635"></a>

## operator ==

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 222 · function

```
bool operator ==(const FUniversalObjectLocatorFragment & A,const FUniversalObjectLocatorFragment & B)
```

AST · строки 222–251

```
224 Объявляет — using namespace UE::UniversalObjectLocator;
226 Если (A.bIsInitialized != B.bIsInitialized)
228   Возвращает false
230 Иначе
230   Если (!A.bIsInitialized)
233     Возвращает true
235   Иначе
235     Если (A.FragmentType != B.FragmentType)
238       Возвращает false
240     Иначе
242       Объявляет — const UScriptStruct* FragmentStruct = A.GetFragmentStruct();
243       Вызывает check(FragmentStruct)
246       Объявляет — const void* PayloadA = A.GetPayload();
247       Объявляет — const void* PayloadB = B.GetPayload();
249       Возвращает FragmentStruct->CompareScriptStruct(PayloadA, PayloadB, 0)
```

<a id="sym-1590636"></a>

## operator !=

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 253 · function

```
bool operator !=(const FUniversalObjectLocatorFragment & A,const FUniversalObjectLocatorFragment & B)
```

AST · строки 253–256

```
255 Возвращает !(A == B)
```

<a id="sym-1590637"></a>

## GetTypeHash

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 258 · function

```
uint32 GetTypeHash(const FUniversalObjectLocatorFragment & Fragment)
```

AST · строки 258–280

```
260 Объявляет — using namespace UE::UniversalObjectLocator;
262 Если (!Fragment.bIsInitialized)
264   Возвращает 0
267 Объявляет — uint32 Hash = GetTypeHash(Fragment.FragmentType);
269 Если (const FFragmentType* FragmentTypePtr = Fragment.GetFragmentType())
271   Объявляет — UScriptStruct* Struct = FragmentTypePtr->GetStruct();
272   Если (Struct)
274     Объявляет — const uint32 PayloadHash = Struct->GetStructTypeHash(Fragment.GetPayload());
275     Записывает в Hash значение HashCombineFast(Hash, PayloadHash)
279 Возвращает Hash
```

<a id="sym-1590638"></a>

## FUniversalObjectLocatorFragment::CheckPayloadType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 283 · function

```
void FUniversalObjectLocatorFragment::CheckPayloadType(UScriptStruct * TypeToCompare) const
```

AST · строки 283–292

```
285 Объявляет — using namespace UE::UniversalObjectLocator;
287 Объявляет — const FFragmentType* FragmentTypePtr = GetFragmentType();
288 Вызывает checkf(FragmentTypePtr == nullptr || FragmentTypePtr->PayloadType == TypeToCompare, TEXT("Type mismatch when accessing payload data! Attempting to access a stored %s payload as %s."), FragmentTypePtr->PayloadType ? *FragmentTypePtr->PayloadType->GetName() : TEXT("<expired>"), TypeToCompare ? *TypeToCompare->GetName() : TEXT("<nullptr>"))
```

<a id="sym-1590639"></a>

## FUniversalObjectLocatorFragment::ToString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 295 · function

```
void FUniversalObjectLocatorFragment::ToString(FStringBuilderBase & OutString) const
```

AST · строки 295–312

```
297 Объявляет — using namespace UE::UniversalObjectLocator;
299 Объявляет — const FFragmentType* FragmentTypePtr = FragmentType.Resolve();
300 Если (FragmentTypePtr && FragmentTypePtr->PayloadType)
302   Вызывает FragmentTypePtr->FragmentTypeID.AppendString(OutString)
304   Объявляет — TStringBuilder<128> PayloadString;
305   Вызывает FragmentTypePtr->ToString(GetPayload(), PayloadString)
306   Если (PayloadString.Len() != 0)
308     Обновляет OutString операцией += с '='
309     Вызывает OutString.Append(PayloadString.ToView())
```

<a id="sym-1590640"></a>

## FUniversalObjectLocatorFragment::TryParseString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 314 · function

```
UE::UniversalObjectLocator::FParseStringResult FUniversalObjectLocatorFragment::TryParseString(FStringView InString,const FParseStringParams & InParams)
```

AST · строки 314–359

```
316 Объявляет — using namespace UE::UniversalObjectLocator;
318 Если (InString.Len() == 0)
320   Вызывает Reset()
321   Возвращает FParseStringResult().Success()
325 Объявляет — static constexpr FStringView NoneString = TEXTVIEW("none");
326 Если (InString.Compare(NoneString, ESearchCase::IgnoreCase) == 0)
328   Вызывает Reset()
329   Возвращает FParseStringResult().Success(NoneString.Len())
332 Объявляет — FStringView FragmentTypeString = InString;
333 Объявляет — FStringView FragmentPayloadString;
335 Объявляет — const int32 Delimiter = UE::String::FindFirstChar(InString, '=');
336 Если (Delimiter != INDEX_NONE)
339   Записывает в FragmentTypeString значение InString.Left(Delimiter)
340   Записывает в FragmentPayloadString значение InString.RightChop(Delimiter + 1)
342   Если (FragmentTypeString.Len() == 0)
344     Возвращает FParseStringResult().Failure(UE_UOL_PARSE_ERROR(InParams, LOCTEXT("Error_UnexpectedEquals", "Unexpected '='' when expecting a fragment type.")))
348 Объявляет — FParseStringResult TypeResult = TryParseFragmentType(FragmentTypeString, InParams);
349 Если (!TypeResult)
351   Возвращает TypeResult
354 Объявляет — FParseStringResult PayloadResult = TryParseFragmentPayload(FragmentPayloadString, InParams);
357 Обновляет PayloadResult.NumCharsParsed операцией += с TypeResult.NumCharsParsed + 1
358 Возвращает PayloadResult
```

<a id="sym-1590641"></a>

## FUniversalObjectLocatorFragment::TryParseFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 361 · function

```
UE::UniversalObjectLocator::FParseStringResult FUniversalObjectLocatorFragment::TryParseFragmentType(FStringView InString,const FParseStringParams & InParams)
```

AST · строки 361–403

```
363 Объявляет — using namespace UE::UniversalObjectLocator;
365 Если (InString.Len() == 0)
367   Возвращает FParseStringResult().Failure(UE_UOL_PARSE_ERROR(InParams, LOCTEXT("Error_EmptyFragmentType", "Fragment type specifier is empty.")))
371 Объявляет — static constexpr FStringView NoneString = TEXTVIEW("none");
372 Если (InString.Compare(NoneString, ESearchCase::IgnoreCase) == 0)
374   Вызывает Reset()
375   Возвращает FParseStringResult().Success(NoneString.Len())
379 Объявляет — FName FragmentTypeID(InString.Len(), InString.GetData(), FNAME_Find);
380 Если (FragmentTypeID != NAME_None)
383   Объявляет — const FFragmentType* SerializedFragmentType = FRegistry::Get().FindFragmentType(FragmentTypeID);
384   Если (SerializedFragmentType != nullptr && SerializedFragmentType->PayloadType != nullptr)
386     Вызывает this->DestroyPayload()
387     Записывает в this->FragmentType значение MakeFragmentTypeHandle(SerializedFragmentType)
388     Вызывает this->DefaultConstructPayload(*SerializedFragmentType)
390     Возвращает FParseStringResult().Success(InString.Len())
395 Возвращает FParseStringResult().Failure( UE_UOL_PARSE_ERROR(InParams, FText::Format( LOCTEXT("Error_UnknownFragmentType", "Unknown fragment type specifier {0}."), FText::FromStringView(InString) ) ) )
```

<a id="sym-1590642"></a>

## FUniversalObjectLocatorFragment::TryParseFragmentPayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 405 · function

```
UE::UniversalObjectLocator::FParseStringResult FUniversalObjectLocatorFragment::TryParseFragmentPayload(FStringView InString,const FParseStringParams & InParams)
```

AST · строки 405–431

```
407 Объявляет — using namespace UE::UniversalObjectLocator;
409 Если (!bIsInitialized)
411   Возвращает FParseStringResult().Failure(UE_UOL_PARSE_ERROR(InParams, LOCTEXT("Error_Uninitialized", "Unable to parse a payload for an uninitialized fragment.")))
414 Объявляет — const FFragmentType* FragmentTypePtr = GetFragmentType();
415 Объявляет — const UScriptStruct* FragmentStruct = FragmentTypePtr ? FragmentTypePtr->GetStruct() : nullptr;
417 Если (!FragmentStruct)
419   Возвращает FParseStringResult().Failure(UE_UOL_PARSE_ERROR(InParams, LOCTEXT("Error_Expired", "Unable to parse a payload for a fragment whose type has expired.")))
422 Объявляет — void* Payload = GetPayload();
423 Если (InString.Len() == 0)
426   Вызывает FragmentStruct->ClearScriptStruct(Payload)
427   Возвращает FParseStringResult().Success()
430 Возвращает FragmentTypePtr->TryParseString(Payload, InString, InParams)
```

<a id="sym-1590643"></a>

## FUniversalObjectLocatorFragment::GetFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 433 · function

```
const UE::UniversalObjectLocator::FFragmentType * FUniversalObjectLocatorFragment::GetFragmentType() const
```

Возвращает результат FragmentType.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает FragmentType.Resolve()
```

<a id="sym-1590644"></a>

## FUniversalObjectLocatorFragment::GetFragmentStruct

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 438 · function

```
UScriptStruct * FUniversalObjectLocatorFragment::GetFragmentStruct() const
```

AST · строки 438–446

```
440 Объявляет — using namespace UE::UniversalObjectLocator;
441 Если (const FFragmentType* Type = GetFragmentType())
443   Возвращает Type->GetStruct()
445 Возвращает nullptr
```

<a id="sym-1590645"></a>

## FUniversalObjectLocatorFragment::GetFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 448 · function

```
UE::UniversalObjectLocator::FFragmentTypeHandle FUniversalObjectLocatorFragment::GetFragmentTypeHandle() const
```

AST · строки 448–458

```
450 Объявляет — using namespace UE::UniversalObjectLocator;
452 Объявляет — const FFragmentType* FragmentTypePtr = GetFragmentType();
453 Если (FragmentTypePtr)
455   Возвращает MakeFragmentTypeHandle(FragmentTypePtr)
457 Возвращает FFragmentTypeHandle()
```

<a id="sym-1590646"></a>

## FUniversalObjectLocatorFragment::DestroyPayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 460 · function

```
void FUniversalObjectLocatorFragment::DestroyPayload()
```

AST · строки 460–484

```
462 Объявляет — using namespace UE::UniversalObjectLocator;
464 Если (!bIsInitialized)
466   Завершает вызов без значения
469 Объявляет — uint8* Payload = (uint8*)GetPayload();
471 Объявляет — const UScriptStruct* FragmentStruct = GetFragmentStruct();
472 Если (ensureMsgf(FragmentStruct, TEXT("FUniversalObjectLocatorFragment has outlived its FragmentType's payload type struct! This could leak memory if the type allocated it.")))
474   Вызывает FragmentStruct->DestroyStruct(Payload)
477 Если (!bIsInline)
479   Обновляет Payload операцией -= с GetDebugHeaderOffset()
480   Вызывает FMemory::Free(Payload)
483 Записывает в bIsInitialized значение false
```

<a id="sym-1590647"></a>

## FUniversalObjectLocatorFragment::GetPayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 486 · function

```
void * FUniversalObjectLocatorFragment::GetPayload()
```

AST · строки 486–492

```
488 Вызывает check(bIsInitialized)
490 Объявляет — uint8* Payload = bIsInline ? Data : *((uint8**)Data);
491 Возвращает Payload + GetDebugHeaderOffset()
```

<a id="sym-1590648"></a>

## FUniversalObjectLocatorFragment::GetPayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 494 · function

```
const void * FUniversalObjectLocatorFragment::GetPayload() const
```

AST · строки 494–500

```
496 Вызывает check(bIsInitialized)
498 Объявляет — const uint8* Payload = bIsInline ? Data : *((const uint8* const *)Data);
499 Возвращает Payload + GetDebugHeaderOffset()
```

<a id="sym-1590649"></a>

## FUniversalObjectLocatorFragment::AllocatePayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 502 · function

```
FUniversalObjectLocatorFragment::FAllocatedPayload FUniversalObjectLocatorFragment::AllocatePayload(size_t Size,size_t Alignment)
```

AST с фрагментами · строки 502–539

```
504 Объявляет — using namespace UE::UniversalObjectLocator;
506 Вызывает check(!bIsInitialized)
508 Записывает в bIsInitialized значение true
510 Ветка препроцессора — #if UE_UNIVERSALOBJECTLOCATOR_DEBUG
511   Записывает в DebugHeaderSizeLog2 значение ComputeDebugHeaderLog2(Alignment)
512   Записывает в Alignment значение FMath::Max(Alignment, alignof(IFragmentPayload))
513   Обновляет Size операцией += с GetDebugHeaderOffset()
514   Ветка препроцессора — #else
515     Записывает в DebugHeaderSizeLog2 значение 0
518 Объявляет — uint8* Payload = nullptr;
519 Если (Size <= sizeof(FUniversalObjectLocatorFragment::Data) && Alignment <= alignof(FUniversalObjectLocatorFragment))
522   Записывает в bIsInline значение true
523   Записывает в Payload значение Data
525 Иначе
528   Записывает в Payload значение (uint8*)FMemory::Malloc(Size, Alignment)
529   Записывает в *reinterpret_cast<void**>(Data) значение Payload
530   Записывает в bIsInline значение false
533 Фрагмент с неоднозначным синтаксисом — return FAllocatedPayload{
534 Ветка препроцессора — #if UE_UNIVERSALOBJECTLOCATOR_DEBUG
535   Операция — Payload + GetDebugHeaderOffset() - sizeof(IFragmentPayload), #endif Payload + GetDebugHeaderOffset()
```

<a id="sym-1590650"></a>

## FUniversalObjectLocatorFragment::DefaultConstructPayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 541 · function

```
void FUniversalObjectLocatorFragment::DefaultConstructPayload(const UE::UniversalObjectLocator::FFragmentType & InFragmentType)
```

AST · строки 541–554

```
543 Объявляет — using namespace UE::UniversalObjectLocator;
545 Объявляет — const UScriptStruct* PayloadType = InFragmentType.PayloadType.Get();
547 Объявляет — FAllocatedPayload Allocation = AllocatePayload((size_t)PayloadType->GetStructureSize(), (size_t)PayloadType->GetMinAlignment());
549 Ветка препроцессора — #if UE_UNIVERSALOBJECTLOCATOR_DEBUG
550   Вызывает InFragmentType.StaticBindings.FragmentDebugInitializer(Allocation.DebugVFTablePtr)
553 Вызывает PayloadType->InitializeStruct(Allocation.Payload)
```

<a id="sym-1590651"></a>

## FUniversalObjectLocatorFragment::Reset

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 556 · function

```
void FUniversalObjectLocatorFragment::Reset()
```

AST · строки 556–562

```
558 Объявляет — using namespace UE::UniversalObjectLocator;
560 Вызывает DestroyPayload()
561 Записывает в FragmentType значение FFragmentTypeHandle()
```

<a id="sym-1590652"></a>

## FUniversalObjectLocatorFragment::Reset

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 564 · function

```
void FUniversalObjectLocatorFragment::Reset(const UObject * InObject,UObject * Context)
```

AST · строки 564–577

```
566 Объявляет — using namespace UE::UniversalObjectLocator;
568 Вызывает Reset()
570 Если (const FFragmentType* BestFragmentType = FindBestFragmentType(InObject, Context))
572   Записывает в FragmentType значение MakeFragmentTypeHandle(BestFragmentType)
573   Вызывает DefaultConstructPayload(*BestFragmentType)
575   Вызывает BestFragmentType->InitializePayload(GetPayload(), FInitializeParams{ InObject, Context })
```

<a id="sym-1590653"></a>

## FUniversalObjectLocatorFragment::Reset

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 579 · function

```
void FUniversalObjectLocatorFragment::Reset(const UObject * InObject,UObject * Context,TFunctionRef<bool (UE::UniversalObjectLocator::FFragmentTypeHandle)> CanUseFragmentType)
```

AST · строки 579–619

```
581 Объявляет — using namespace UE::UniversalObjectLocator;
583 Вызывает Reset()
586 Объявляет — uint32 BestFragmentTypePriority = 0;
587 Объявляет — const FFragmentType* BestFragmentType = nullptr;
589 Объявляет — TArray<FFragmentType>& FragmentTypes = FRegistry::Get().FragmentTypes;
590 Если (!ensure(FragmentTypes.Num() < 255))
592   Завершает вызов без значения
595 Объявляет — const uint8 Num = static_cast<uint8>(FragmentTypes.Num());
596 Цикл — for (uint8 Index = 0; Index < Num; ++Index)
598   Если (!CanUseFragmentType(FFragmentTypeHandle(Index)))
600     Переходит к следующей итерации — continue;
603   Объявляет — const FFragmentType& ThisFragmentType = FragmentTypes[Index];
604   Объявляет — const uint32 ThisFragmentTypePriority = ThisFragmentType.ComputePriority(InObject, Context);
605   Если (ThisFragmentTypePriority > BestFragmentTypePriority)
607     Записывает в BestFragmentTypePriority значение ThisFragmentTypePriority
608     Записывает в BestFragmentType значение &ThisFragmentType
612 Если (BestFragmentType && BestFragmentType->PayloadType != nullptr)
614   Записывает в FragmentType значение MakeFragmentTypeHandle(BestFragmentType)
615   Вызывает DefaultConstructPayload(*BestFragmentType)
617   Вызывает BestFragmentType->InitializePayload(GetPayload(), FInitializeParams{ InObject, Context })
```

<a id="sym-1590654"></a>

## FUniversalObjectLocatorFragment::Resolve

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 621 · function

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 621–633

```
623 Объявляет — using namespace UE::UniversalObjectLocator;
626 Объявляет — const FFragmentType* FragmentTypePtr = FragmentType.Resolve();
627 Если (FragmentTypePtr && bIsInitialized)
629   Возвращает FragmentTypePtr->ResolvePayload(GetPayload(), Params)
632 Возвращает FResolveResult()
```

<a id="sym-1590655"></a>

## FUniversalObjectLocatorFragment::Serialize

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 635 · function

```
bool FUniversalObjectLocatorFragment::Serialize(FArchive & Ar)
```

AST · строки 635–715

```
637 Объявляет — using namespace UE::UniversalObjectLocator;
639 Если (Ar.IsLoading())
641   Объявляет — FName FragmentTypeID;
642   Операция — Ar << FragmentTypeID
644   Если (FragmentTypeID == NAME_None)
646     Вызывает Reset()
648   Иначе
651     Объявляет — const FFragmentType* SerializedFragmentType = FRegistry::Get().FindFragmentType(FragmentTypeID);
652     Если (!SerializedFragmentType || !SerializedFragmentType->PayloadType)
654       Вызывает Reset()
657       Объявляет — FMessageLog Log("UOL");
658       Объявляет — TSharedRef<FTokenizedMessage> Message = Log.Error(FText::Format(LOCTEXT("DataLossWarning", "WARNING: POTENTIAL DATA LOSS! Universal Object Reference FragmentType {0}! This reference will be lost if re-saved."), FText::FromString(FragmentTypeID.ToString())));
660       Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
661       Если (SerializeContext && SerializeContext->SerializedObject)
663         Вызывает Message->AddToken(FUObjectToken::Create(SerializeContext->SerializedObject))
666       Вызывает Log.Open(EMessageSeverity::Error)
669       Объявляет — FUniversalObjectLocatorEmptyPayload Empty;
670       Вызывает FUniversalObjectLocatorEmptyPayload::StaticStruct()->SerializeItem(Ar, &Empty, nullptr)
671       Возвращает true
674     Записывает в FragmentType значение MakeFragmentTypeHandle(SerializedFragmentType)
676     Объявляет — UScriptStruct* Struct = SerializedFragmentType->GetStruct();
677     Вызывает Ar.Preload(Struct)
679     Вызывает DefaultConstructPayload(*SerializedFragmentType)
680     Вызывает Struct->SerializeItem(Ar, GetPayload(), nullptr)
683 Иначе
683   Если (Ar.IsSaving() || Ar.IsTransacting())
685     Объявляет — const FFragmentType* FragmentTypePtr = FragmentType.Resolve();
687     Если (FragmentTypePtr == nullptr)
689       Объявляет — FName None;
692       Операция — Ar << None
694     Иначе
696       Объявляет — FName FragmentTypeID = FragmentTypePtr->FragmentTypeID;
699       Операция — Ar << FragmentTypeID
702       Вызывает FragmentTypePtr->GetStruct()->SerializeItem(Ar, GetPayload(), nullptr)
705   Иначе
705     Если (Ar.IsModifyingWeakAndStrongReferences())
707       Объявляет — UScriptStruct* FragmentStruct = GetFragmentStruct();
708       Если (FragmentStruct && bIsInitialized)
710         Вызывает FragmentStruct->SerializeItem(Ar, GetPayload(), nullptr)
714 Возвращает true
```

<a id="sym-1590656"></a>

## FUniversalObjectLocatorFragment::AddStructReferencedObjects

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 717 · function

```
void FUniversalObjectLocatorFragment::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 717–729

```
719 Объявляет — using namespace UE::UniversalObjectLocator;
721 Если (FFragmentType* FragmentTypePtr = FragmentType.Resolve())
723   Вызывает Collector.AddReferencedObject(FragmentTypePtr->PayloadType)
724   Если (bIsInitialized && FragmentTypePtr->PayloadType)
726     Вызывает Collector.AddReferencedObjects(FragmentTypePtr->PayloadType, GetPayload())
```

<a id="sym-1590657"></a>

## FUniversalObjectLocatorFragment::ExportTextItem

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 731 · function

```
bool FUniversalObjectLocatorFragment::ExportTextItem(FString & ValueStr,const FUniversalObjectLocatorFragment & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 731–741

```
733 Объявляет — TStringBuilder<32> PayloadString;
734 Вызывает ToString(PayloadString)
736 Вызывает ValueStr.AppendChar('(')
737 Вызывает ValueStr.Append(PayloadString.ToString(), PayloadString.Len())
738 Вызывает ValueStr.AppendChar(')')
740 Возвращает true
```

<a id="sym-1590658"></a>

## FUniversalObjectLocatorFragment::ImportTextItem

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 743 · function

```
bool FUniversalObjectLocatorFragment::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST · строки 743–761

```
745 Объявляет — using namespace UE::UniversalObjectLocator;
747 Если (Buffer && *Buffer == '(')
749   Объявляет — const TCHAR* BufferEnd = FCString::Strchr(Buffer, ')');
750   Если (Buffer != BufferEnd && (BufferEnd - Buffer) < std::numeric_limits<int32>::max())
752     Объявляет — FStringView View(Buffer+1, int32(BufferEnd-Buffer)-1);
753     Если (TryParseString(View, FParseStringParams()))
755       Возвращает true
760 Возвращает false
```

<a id="sym-1590659"></a>

## FUniversalObjectLocatorFragment::SerializeFromMismatchedTag

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 763 · function

```
bool FUniversalObjectLocatorFragment::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 763–766

```
765 Возвращает false
```

<a id="sym-1590660"></a>

## FUniversalObjectLocatorFragment::GetPreloadDependencies

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragment.cpp, строка 768 · function

```
void FUniversalObjectLocatorFragment::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 768–771

```
769 Пустое тело функции.
```

<a id="sym-1590661"></a>

## UE::UniversalObjectLocator::FFragmentType::ResolvePayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragmentType.cpp, строка 14 · function

```
FResolveResult UE::UniversalObjectLocator::FFragmentType::ResolvePayload(const void * Payload,const FResolveParams & Params) const
```

AST · строки 14–17

```
16 Возвращает (*InstanceBindings.Resolve)(Payload, Params)
```

<a id="sym-1590662"></a>

## UE::UniversalObjectLocator::FFragmentType::InitializePayload

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragmentType.cpp, строка 18 · function

```
FInitializeResult UE::UniversalObjectLocator::FFragmentType::InitializePayload(void * Payload,const FInitializeParams & InParams) const
```

AST · строки 18–21

```
20 Возвращает (*InstanceBindings.Initialize)(Payload, InParams)
```

<a id="sym-1590663"></a>

## UE::UniversalObjectLocator::FFragmentType::ToString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragmentType.cpp, строка 22 · function

```
void UE::UniversalObjectLocator::FFragmentType::ToString(const void * Payload,FStringBuilderBase & OutStringBuilder) const
```

AST · строки 22–67

```
26 Цикл с условием — while (OutStringBuilder.Len() != 0 && OutStringBuilder.LastChar() == '\0')
28   Вызывает OutStringBuilder.RemoveSuffix(1)
31 Вызывает (*InstanceBindings.ToString)(Payload, OutStringBuilder)
33 Объявляет — const FStringView StringToEncode = OutStringBuilder.ToString();
34 Объявляет — FString EncodedString = FGenericPlatformHttp::UrlEncode(StringToEncode);
35 Записывает в OutStringBuilder значение EncodedString
37 Объявляет — const int32 StartPos = OutStringBuilder.Len();
39 Ветка препроцессора — #if DO_CHECK
41   Объявляет — static constexpr FAsciiSet InvalidChars = ~FUniversalObjectLocatorFragment::ValidFragmentPayloadCharacters;
43   Объявляет — auto MakeErrorString = [](FStringView StringView){ FString String; for (TCHAR Char : StringView) { if (InvalidChars.Test(Char)) { String.AppendChar('^'); } else { String.AppendChar(' '); } } return String; };
60   Объявляет — FStringView StringRepresentation = FStringView(OutStringBuilder).RightChop(StartPos);
61   Вызывает ensureMsgf(!FAsciiSet::HasAny(StringRepresentation, InvalidChars), TEXT("F%s::ToString resulted in an invalid character usage:\n\t%s\n\t%s"), *PayloadType->GetName(), *FString(StringRepresentation.Len(), StringRepresentation.GetData()), *MakeErrorString(StringRepresentation))
```

<a id="sym-1590664"></a>

## UE::UniversalObjectLocator::FFragmentType::ToString::__anonaa67c4000102

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragmentType.cpp, строка 43 · function

```
UE::UniversalObjectLocator::FFragmentType::ToString::__anonaa67c4000102(FStringView StringView)
```

Лямбда AST · строки 43–58

```
43 Захват лямбды — []
45 Объявляет — FString String;
46 Перебор — for (TCHAR Char : StringView)
48   Если (InvalidChars.Test(Char))
50     Вызывает String.AppendChar('^')
52   Иначе
54     Вызывает String.AppendChar(' ')
57 Возвращает String
```

<a id="sym-1590665"></a>

## UE::UniversalObjectLocator::FFragmentType::TryParseString

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragmentType.cpp, строка 68 · function

```
FParseStringResult UE::UniversalObjectLocator::FFragmentType::TryParseString(void * Payload,FStringView InString,const FParseStringParams & Params) const
```

AST · строки 68–72

```
70 Объявляет — FString DecodedString = FGenericPlatformHttp::UrlDecode(InString);
71 Возвращает (*InstanceBindings.TryParseString)(Payload, DecodedString, Params)
```

<a id="sym-1590666"></a>

## UE::UniversalObjectLocator::FFragmentType::ComputePriority

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorFragmentType.cpp, строка 74 · function

```
uint32 UE::UniversalObjectLocator::FFragmentType::ComputePriority(const UObject * Object,const UObject * Context) const
```

AST · строки 74–77

```
76 Возвращает (*StaticBindings.Priority)(Object, Context)
```

<a id="sym-1590667"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::StartupModule

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 25 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorModule::StartupModule()
```

AST · строки 25–43

```
28 Вызывает FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase::ObjectSystemReady, [this] { { FFragmentTypeParameters FragmentTypeParams("subobj", NSLOCTEXT("SubObjectLocator", "Object", "Object")); FragmentTypeParams.PrimaryEditorType = "SubObject"; FSubObjectLocator::FragmentType = this->RegisterFragmentType<FSubObjectLocator>(FragmentTypeParams); } { FFragmentTypeParameters FragmentTypeParams("uobj", NSLOCTEXT("DirectPathObjectLocator", "Object", "Object")); FDirectPathObjectLocator::FragmentType = this->RegisterFragmentType<FDirectPathObjectLocator>(FragmentTypeParams); } } )
```

<a id="sym-1590668"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::StartupModule::__anonbacb72300102

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 30 · function

```
UE::UniversalObjectLocator::FUniversalObjectLocatorModule::StartupModule::__anonbacb72300102
```

Лямбда AST · строки 30–41

```
29 Захват лямбды — [this]
32 Объявляет — FFragmentTypeParameters FragmentTypeParams("subobj", NSLOCTEXT("SubObjectLocator", "Object", "Object"));
33 Записывает в FragmentTypeParams.PrimaryEditorType значение "SubObject"
34 Записывает в FSubObjectLocator::FragmentType значение this->RegisterFragmentType<FSubObjectLocator>(FragmentTypeParams)
38 Объявляет — FFragmentTypeParameters FragmentTypeParams("uobj", NSLOCTEXT("DirectPathObjectLocator", "Object", "Object"));
39 Записывает в FDirectPathObjectLocator::FragmentType значение this->RegisterFragmentType<FDirectPathObjectLocator>(FragmentTypeParams)
```

<a id="sym-1590669"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::ShutdownModule

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 45 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorModule::ShutdownModule()
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-1590670"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::RegisterFragmentTypeImpl

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 50 · function

```
FFragmentTypeHandle UE::UniversalObjectLocator::FUniversalObjectLocatorModule::RegisterFragmentTypeImpl(const FFragmentType & FragmentType)
```

AST · строки 50–64

```
52 Объявляет — using namespace UE::Core;
54 Объявляет — FRegistry& Registry = FRegistry::Get();
56 Объявляет — const int32 Index = Registry.FragmentTypes.Num();
57 Вызывает Registry.FragmentTypes.Add(FragmentType)
58 Вызывает checkf(Index < static_cast<int32>(std::numeric_limits<uint8>::max()), TEXT("Maximum number of UOL FragmentTypes reached"))
61 Объявляет — EVisualizerDebuggingStateResult Result = FVisualizerDebuggingState::Assign(DebugVisualizerID, Registry.FragmentTypes.GetData());
63 Возвращает FFragmentTypeHandle(static_cast<uint8>(Index))
```

<a id="sym-1590671"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::UnregisterFragmentTypeImpl

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 66 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorModule::UnregisterFragmentTypeImpl(FFragmentTypeHandle FragmentType)
```

AST · строки 66–69

```
68 Записывает в FRegistry::Get().FragmentTypes[FragmentType.GetIndex()] значение FFragmentType{}
```

<a id="sym-1590672"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::RegisterParameterTypeImpl

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 71 · function

```
FParameterTypeHandle UE::UniversalObjectLocator::FUniversalObjectLocatorModule::RegisterParameterTypeImpl(UScriptStruct * Struct)
```

AST · строки 71–81

```
73 Объявляет — FRegistry& Registry = FRegistry::Get();
75 Объявляет — const int32 Index = Registry.ParameterTypes.Num();
76 Вызывает Registry.ParameterTypes.Add(Struct)
78 Вызывает checkf(Index < FResolveParameterBuffer::MaxNumParameters, TEXT("Maximum number of UOL ParameterTypes reached"))
80 Возвращает FParameterTypeHandle(static_cast<uint8>(Index))
```

<a id="sym-1590673"></a>

## UE::UniversalObjectLocator::FUniversalObjectLocatorModule::UnregisterParameterTypeImpl

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 83 · function

```
void UE::UniversalObjectLocator::FUniversalObjectLocatorModule::UnregisterParameterTypeImpl(FParameterTypeHandle ParameterType)
```

AST · строки 83–88

```
85 Объявляет — FRegistry& Registry = FRegistry::Get();
86 Вызывает check(ParameterType.IsValid())
87 Записывает в Registry.ParameterTypes[ParameterType.GetIndex()] значение nullptr
```

<a id="sym-1590674"></a>

## IMPLEMENT_MODULE

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorModule.cpp, строка 93 · prototype

```
IMPLEMENT_MODULE(UE::UniversalObjectLocator::FUniversalObjectLocatorModule,UniversalObjectLocator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1590675"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::Resolve

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorParameterTypeHandle.cpp, строка 10 · function

```
UScriptStruct * UE::UniversalObjectLocator::FParameterTypeHandle::Resolve(UScriptStruct * Expected) const
```

AST · строки 10–20

```
12 Если (Handle == 0xff)
14   Возвращает nullptr
17 Объявляет — UScriptStruct* Result = FRegistry::Get().ParameterTypes[Handle];
18 Вызывает check(!Expected || Result == Expected)
19 Возвращает Result
```

<a id="sym-1590676"></a>

## UE::UniversalObjectLocator::FRegistry::Get

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.cpp, строка 11 · function

```
FRegistry & UE::UniversalObjectLocator::FRegistry::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FRegistry Registry;
14 Возвращает Registry
```

<a id="sym-1590677"></a>

## UE::UniversalObjectLocator::FRegistry::FindFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.cpp, строка 17 · function

```
const FFragmentType * UE::UniversalObjectLocator::FRegistry::FindFragmentType(FName ID) const
```

Возвращает результат Algo::FindBy с аргументами FragmentTypes, ID, &FFragmentType::FragmentTypeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Algo::FindBy(FragmentTypes, ID, &FFragmentType::FragmentTypeID)
```

<a id="sym-1590678"></a>

## UE::UniversalObjectLocator::FRegistry::AddReferencedObjects

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.cpp, строка 22 · function

```
void UE::UniversalObjectLocator::FRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 22–30

```
24 Вызывает Collector.AddReferencedObjects(ParameterTypes)
26 Перебор — for (FFragmentType& FragmentType : FragmentTypes)
28   Вызывает Collector.AddReferencedObject(FragmentType.PayloadType)
```

<a id="sym-1590679"></a>

## UE::UniversalObjectLocator::FRegistry::GetReferencerName

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.cpp, строка 32 · function

```
FString UE::UniversalObjectLocator::FRegistry::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UE::UniversalObjectLocator::FRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("UE::UniversalObjectLocator::FRegistry")
```

<a id="sym-1590680"></a>

## UE::UniversalObjectLocator::FRegistry::Get

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.h, строка 17 · prototype

```
FRegistry & UE::UniversalObjectLocator::FRegistry::Get()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590676)

<a id="sym-1590681"></a>

## UE::UniversalObjectLocator::FRegistry::FindFragmentType

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.h, строка 19 · prototype

```
const FFragmentType * UE::UniversalObjectLocator::FRegistry::FindFragmentType(FName ID) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590677)

<a id="sym-1590682"></a>

## UE::UniversalObjectLocator::FRegistry::AddReferencedObjects

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.h, строка 21 · prototype

```
void UE::UniversalObjectLocator::FRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590678)

<a id="sym-1590683"></a>

## UE::UniversalObjectLocator::FRegistry::GetReferencerName

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorRegistry.h, строка 22 · prototype

```
FString UE::UniversalObjectLocator::FRegistry::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590679)

<a id="sym-1590684"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorResolveParams.cpp, строка 12 · function

```
UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer()
```

AST · строки 12–18

```
13 Инициализирует — : Memory(nullptr) , AllParameters(0u) , Capacity(0u) , Num(0u)
17 Пустое тело функции.
```

<a id="sym-1590685"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::~FResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorResolveParams.cpp, строка 20 · function

```
UE::UniversalObjectLocator::FResolveParameterBuffer::~FResolveParameterBuffer()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Destroy()
```

<a id="sym-1590686"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::Destroy

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorResolveParams.cpp, строка 25 · function

```
void UE::UniversalObjectLocator::FResolveParameterBuffer::Destroy()
```

AST · строки 25–55

```
27 Вызывает check((Memory == nullptr) == (Num == 0))
29 Если (Memory)
31   Объявляет — uint8 Index = 0;
32   Объявляет — uint32 RemainingParameters = AllParameters;
33   Цикл с условием — while (RemainingParameters != 0)
36     Объявляет — const uint8 BitIndex = static_cast<uint8>(FMath::CountTrailingZeros(RemainingParameters));
37     Объявляет — UScriptStruct* Type = FParameterTypeHandle(BitIndex).Resolve();
39     Объявляет — void* Ptr = GetHeader(Index).Resolve(Memory);
40     Операция — ++Index
42     Если (ensure(Type))
44       Вызывает Type->DestroyStruct(Ptr)
47     Записывает в RemainingParameters значение RemainingParameters & ~(1u << BitIndex)
50   Если (bCanFreeMemory)
52     Вызывает FMemory::Free(Memory)
```

<a id="sym-1590687"></a>

## UE::UniversalObjectLocator::FParseStringResult::Progress

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorStringParams.cpp, строка 9 · function

```
FStringView UE::UniversalObjectLocator::FParseStringResult::Progress(FStringView CurrentString,int32 NumToProgress)
```

AST · строки 9–15

```
11 Вызывает checkf(NumToProgress <= CurrentString.Len(), TEXT("Attempting to progress past the end of the current string!"))
13 Обновляет NumCharsParsed операцией += с NumToProgress
14 Возвращает CurrentString.RightChop(NumToProgress)
```

<a id="sym-1590688"></a>

## UE::UniversalObjectLocator::ParseUnsignedInteger

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorStringUtils.cpp, строка 10 · function

```
bool UE::UniversalObjectLocator::ParseUnsignedInteger(FStringView InString,uint32 & OutResult,int32 * OutNumCharsParsed)
```

AST · строки 10–64

```
12 Если (InString.Len() == 0)
14   Возвращает false
17 Объявляет — uint32 Parsed = 0;
18 Объявляет — uint32 Factor = 1;
19 Объявляет — int32 Index = 0;
21 Цикл — for (; Index < InString.Len(); ++Index)
24   Объявляет — const TCHAR Current = InString[Index];
25   Если (!FChar::IsDigit(Current))
27     Выходит из ближайшего цикла или switch — break;
30   Объявляет — const uint32 ThisNumber = (Current - '0');
33   Если (Parsed == 0 && ThisNumber == 0)
35     Переходит к следующей итерации — continue;
38   Объявляет — auto IsValidOperation = [](uint32 Start, uint32 Now) { return Now >= Start && Now < static_cast<uint32>(std::numeric_limits<int32>::max()); };
41   Объявляет — const uint32 Value = ThisNumber * Factor;
42   Объявляет — const uint32 Shifted = Parsed * 10;
44   Обновляет Factor операцией *= с 10
46   Если (Shifted < Parsed || Shifted+Value < Parsed)
49     Возвращает false
52   Записывает в Parsed значение Shifted+Value
55 Если (Index != 0)
57   Записывает в OutResult значение Parsed
58   Если (OutNumCharsParsed)
60     Записывает в *OutNumCharsParsed значение Index
63 Возвращает Index != 0
```

<a id="sym-1590689"></a>

## UE::UniversalObjectLocator::ParseUnsignedInteger::__anonfba4b1d20102

Source/Runtime/UniversalObjectLocator/Private/UniversalObjectLocatorStringUtils.cpp, строка 38 · function

```
UE::UniversalObjectLocator::ParseUnsignedInteger::__anonfba4b1d20102(uint32 Start, uint32 Now)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает Now >= Start && Now < static_cast<uint32>(std::numeric_limits<int32>::max())
```

<a id="sym-1590690"></a>

## GetTypeHash

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 25 · function

```
uint32 GetTypeHash(const FDirectPathObjectLocator & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetTypeHash(A.Path)
```

<a id="sym-1590691"></a>

## operator ==

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 30 · function

```
bool operator ==(const FDirectPathObjectLocator & A,const FDirectPathObjectLocator & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 30–33

```
32 Возвращает A.Path == B.Path
```

<a id="sym-1590692"></a>

## FDirectPathObjectLocator::Resolve

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 35 · prototype

```
UE::UniversalObjectLocator::FResolveResult FDirectPathObjectLocator::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590577)

<a id="sym-1590693"></a>

## FDirectPathObjectLocator::Initialize

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 36 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FDirectPathObjectLocator::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590578)

<a id="sym-1590694"></a>

## FDirectPathObjectLocator::ToString

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 38 · prototype

```
void FDirectPathObjectLocator::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590579)

<a id="sym-1590695"></a>

## FDirectPathObjectLocator::TryParseString

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 39 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FDirectPathObjectLocator::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590580)

<a id="sym-1590696"></a>

## FDirectPathObjectLocator::ComputePriority

Source/Runtime/UniversalObjectLocator/Public/DirectPathObjectLocator.h, строка 41 · prototype

```
uint32 FDirectPathObjectLocator::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590581)

<a id="sym-1590697"></a>

## UE::UniversalObjectLocator::FFragmentTypeParameters::FFragmentTypeParameters

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 24 · function

```
UE::UniversalObjectLocator::FFragmentTypeParameters::FFragmentTypeParameters(FName InFragmentTypeID,FText InDisplayText)
```

AST · строки 24–29

```
25 Инициализирует — : DisplayText(InDisplayText) , FragmentTypeID(InFragmentTypeID) , Flags(EFragmentTypeFlags::None)
28 Пустое тело функции.
```

<a id="sym-1590698"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 70 · function

```
TFragmentTypeHandle<PayloadStructType> UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType(FFragmentTypeParameters & FragmentTypeParameters)
```

AST · строки 70–108

```
72 Вызывает checkf(FragmentTypeParameters.FragmentTypeID != NAME_None, TEXT("'None' is not a valid Fragment Type ID for type %s"), GetGeneratedTypeName<PayloadStructType>())
73 Вызывает checkf(!FAsciiSet::HasAny(*FragmentTypeParameters.FragmentTypeID.ToString(), ~FUniversalObjectLocatorFragment::ValidFragmentTypeCharacters), TEXT("Fragment Type ID '%s' contains invalid characters"), *FragmentTypeParameters.FragmentTypeID.ToString())
75 Объявляет — FFragmentType NewFragmentType;
76 Записывает в NewFragmentType.FragmentTypeID значение FragmentTypeParameters.FragmentTypeID
77 Записывает в NewFragmentType.PrimaryEditorType значение FragmentTypeParameters.PrimaryEditorType
78 Записывает в NewFragmentType.Flags значение FragmentTypeParameters.Flags
79 Записывает в NewFragmentType.PayloadType значение PayloadStructType::StaticStruct()
82 Записывает в NewFragmentType.StaticBindings.Priority значение PayloadStructType::ComputePriority
85 Записывает в NewFragmentType.InstanceBindings.Resolve значение [](const void* Payload, const FResolveParams& Params) -> FResolveResult { return static_cast<const PayloadStructType*>(Payload)->Resolve(Params); }
89 Записывает в NewFragmentType.InstanceBindings.Initialize значение [](void* Payload, const FInitializeParams& InParams) -> FInitializeResult { return static_cast<PayloadStructType*>(Payload)->Initialize(InParams); }
93 Записывает в NewFragmentType.InstanceBindings.ToString значение [](const void* Payload, FStringBuilderBase& OutStringBuilder) { return static_cast<const PayloadStructType*>(Payload)->ToString(OutStringBuilder); }
97 Записывает в NewFragmentType.InstanceBindings.TryParseString значение [](void* Payload, FStringView InString, const FParseStringParams& Params) -> FParseStringResult { return static_cast<PayloadStructType*>(Payload)->TryParseString(InString, Params); }
101 Ветка препроцессора — #if UE_UNIVERSALOBJECTLOCATOR_DEBUG
102   Записывает в NewFragmentType.StaticBindings.FragmentDebugInitializer значение [](void* Payload) { new (Payload) TFragmentPayload<PayloadStructType>; }
107 Возвращает TFragmentTypeHandle<PayloadStructType>(RegisterFragmentTypeImpl(NewFragmentType))
```

<a id="sym-1590699"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20102

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 86 · function

```
FResolveResult UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20102(const void* Payload, const FResolveParams& Params)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Возвращает static_cast<const PayloadStructType*>(Payload)->Resolve(Params)
```

<a id="sym-1590700"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20202

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 90 · function

```
FInitializeResult UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20202(void* Payload, const FInitializeParams& InParams)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Возвращает static_cast<PayloadStructType*>(Payload)->Initialize(InParams)
```

<a id="sym-1590701"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20302

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 94 · function

```
UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20302(const void* Payload, FStringBuilderBase& OutStringBuilder)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — []
95 Возвращает static_cast<const PayloadStructType*>(Payload)->ToString(OutStringBuilder)
```

<a id="sym-1590702"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20402

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 98 · function

```
FParseStringResult UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20402(void* Payload, FStringView InString, const FParseStringParams& Params)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает static_cast<PayloadStructType*>(Payload)->TryParseString(InString, Params)
```

<a id="sym-1590703"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20502

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 103 · function

```
UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentType::__anon94f66cc20502(void* Payload)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Операция — new (Payload) TFragmentPayload<PayloadStructType>
```

<a id="sym-1590704"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterParameterType

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 111 · function

```
TParameterTypeHandle<ParameterType> UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterParameterType()
```

AST · строки 111–114

```
113 Возвращает TParameterTypeHandle<ParameterType>(RegisterParameterTypeImpl(ParameterType::StaticStruct()))
```

<a id="sym-1590705"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterParameterType

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 116 · function

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterParameterType(FParameterTypeHandle InHandle)
```

Передаёт управление UnregisterParameterTypeImpl с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает UnregisterParameterTypeImpl(InHandle)
```

<a id="sym-1590706"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterFragmentType

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 122 · function

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterFragmentType(TFragmentTypeHandle<PayloadStructType> FragmentType)
```

Передаёт управление UnregisterFragmentTypeImpl с аргументами FragmentType. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает UnregisterFragmentTypeImpl(FragmentType)
```

<a id="sym-1590707"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentTypeImpl

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 129 · prototype

```
FFragmentTypeHandle UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterFragmentTypeImpl(const FFragmentType & FragmentType)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590708"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterFragmentTypeImpl

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 130 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterFragmentTypeImpl(FFragmentTypeHandle FragmentType)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590709"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterParameterTypeImpl

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 132 · prototype

```
FParameterTypeHandle UE::UniversalObjectLocator::IUniversalObjectLocatorModule::RegisterParameterTypeImpl(UScriptStruct * Struct)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590710"></a>

## UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterParameterTypeImpl

Source/Runtime/UniversalObjectLocator/Public/IUniversalObjectLocatorModule.h, строка 133 · prototype

```
void UE::UniversalObjectLocator::IUniversalObjectLocatorModule::UnregisterParameterTypeImpl(FParameterTypeHandle ParameterType)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1590711"></a>

## GetTypeHash

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 22 · function

```
uint32 GetTypeHash(const FSubObjectLocator & A)
```

Возвращает результат GetTypeHash с аргументами A.PathWithinContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает GetTypeHash(A.PathWithinContext)
```

<a id="sym-1590712"></a>

## operator ==

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 27 · function

```
bool operator ==(const FSubObjectLocator & A,const FSubObjectLocator & B)
```

Результат определяет оператор == для левого операнда A.PathWithinContext и правого операнда B.PathWithinContext.

AST · строки 27–30

```
29 Возвращает A.PathWithinContext == B.PathWithinContext
```

<a id="sym-1590713"></a>

## FSubObjectLocator::Resolve

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 32 · prototype

```
UE::UniversalObjectLocator::FResolveResult FSubObjectLocator::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590582)

<a id="sym-1590714"></a>

## FSubObjectLocator::Initialize

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 33 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FSubObjectLocator::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590583)

<a id="sym-1590715"></a>

## FSubObjectLocator::ToString

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 34 · prototype

```
void FSubObjectLocator::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590584)

<a id="sym-1590716"></a>

## FSubObjectLocator::TryParseString

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 35 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FSubObjectLocator::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590585)

<a id="sym-1590717"></a>

## FSubObjectLocator::ComputePriority

Source/Runtime/UniversalObjectLocator/Public/SubObjectLocator.h, строка 37 · prototype

```
uint32 FSubObjectLocator::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590586)

<a id="sym-1590718"></a>

## FUniversalObjectLocator::FUniversalObjectLocator

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 44 · prototype

```
FUniversalObjectLocator::FUniversalObjectLocator()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590591)

Комментарий исходника

```
Default constructor
```

<a id="sym-1590719"></a>

## FUniversalObjectLocator::FUniversalObjectLocator

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 54 · prototype

```
FUniversalObjectLocator::FUniversalObjectLocator(UObject * Object,UObject * Context=nullptr,UObject * StopAtContext=nullptr)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590592)

Комментарий исходника

```
Attempt to construct this locator from a given object.
May result in an empty locator if no suitable address could be created.

@param Object           The object that this locator should represent
@param Context          (Optional) Constrain this universal reference based on the specified context. This context should be passed to Resolve otherwise the resolution may fail.
@param StopAtContext    (Optional) Stop constructing this universal reference when we reach the following context (can be used if that context is always passed to Resolve to keep this type smaller)
```

<a id="sym-1590720"></a>

## FUniversalObjectLocator::IsEmpty

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 59 · function

```
bool FUniversalObjectLocator::IsEmpty() const
```

AST · строки 59–62

```
61 Возвращает Fragments.Num() == 0
```

<a id="sym-1590721"></a>

## FUniversalObjectLocator::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 70 · prototype

```
FResolveResult FUniversalObjectLocator::Resolve(const FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590593)

Комментарий исходника

```
Attempt to resolve this locator by invoking the payload's 'Resolve' function

@param Params           Resolution parameters defining the type of resolution to perform
@return A result structure defining the resolved object pointer, and associated flags
```

<a id="sym-1590722"></a>

## FUniversalObjectLocator::AsyncFind

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 79 · prototype

```
FResolveResult FUniversalObjectLocator::AsyncFind(UObject * Context=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590602)

Комментарий исходника

```
Attempt to find the object this locator points to.
Shorthand for Resolve(FResolveParams::AsyncFind(Context)).AsObject().ReleaseFuture().

@param Context          (Optional) An optional context to use for finding the object - should match what was specified in Reset() or in construction
@return A result structure that may or may not already have a result populated
```

<a id="sym-1590723"></a>

## FUniversalObjectLocator::AsyncLoad

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 88 · prototype

```
FResolveResult FUniversalObjectLocator::AsyncLoad(UObject * Context=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590603)

Комментарий исходника

```
Attempt to find the object this locator points to, loading it if necessary (and possible).
Shorthand for Resolve(FResolveParams::AsyncLoad(Context)).AsObject().ReleaseFuture().

@param Context          (Optional) An optional context to use for finding/loading the object - should match what was specified in Reset()
@return A result structure that may or may not already have a result populated
```

<a id="sym-1590724"></a>

## FUniversalObjectLocator::AsyncUnload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 97 · prototype

```
FResolveResult FUniversalObjectLocator::AsyncUnload(UObject * Context=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590604)

Комментарий исходника

```
Attempt to unload the object this locator points to if possible.
Shorthand for Resolve(FResolveParams::AsyncUnload(Context)).AsVoid().ReleaseFuture().

@param Context          (Optional) An optional context to use for finding/loading the object - should match what was specified in Reset()
@return A result structure that may or may not already have a result populated
```

<a id="sym-1590725"></a>

## FUniversalObjectLocator::SyncFind

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 106 · prototype

```
UObject * FUniversalObjectLocator::SyncFind(UObject * Context=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590599)

Комментарий исходника

```
Attempt to find the object this locator points to.
Shorthand for Resolve(FResolveParams::SyncFind(Context)).AsObject().SyncGet().Object.

@param Context          (Optional) An optional context to use for finding the object - should match what was specified in Reset() or in construction
@return The located object, or nullptr on failure
```

<a id="sym-1590726"></a>

## FUniversalObjectLocator::SyncLoad

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 115 · prototype

```
UObject * FUniversalObjectLocator::SyncLoad(UObject * Context=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590600)

Комментарий исходника

```
Attempt to find the object this locator points to, loading it if necessary (and possible), and blocking until it is loaded.
Shorthand for Resolve(FResolveParams::SyncLoad(Context)).AsObject().SyncGet().Object.

@param Context          (Optional) An optional context to use for finding/loading the object - should match what was specified in Reset()
@return The located object, or nullptr on failure
```

<a id="sym-1590727"></a>

## FUniversalObjectLocator::SyncUnload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 124 · prototype

```
void FUniversalObjectLocator::SyncUnload(UObject * Context=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590601)

Комментарий исходника

```
Attempt to unload the object this locator points to if possible.
Shorthand for Resolve(FResolveParams::SyncUnload(Context)).AsVoid().SyncGet().

@param Context          (Optional) An optional context to use for finding/loading the object - should match what was specified in Reset()
@return The located object, or nullptr on failure
```

<a id="sym-1590728"></a>

## FUniversalObjectLocator::GetLastFragmentType

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 129 · prototype

```
const UE::UniversalObjectLocator::FFragmentType * FUniversalObjectLocator::GetLastFragmentType() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590608)

Комментарий исходника

```
Retrieve the fragment type relating to the last locator in this address
```

<a id="sym-1590729"></a>

## FUniversalObjectLocator::GetLastFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 134 · prototype

```
UE::UniversalObjectLocator::FFragmentTypeHandle FUniversalObjectLocator::GetLastFragmentTypeHandle() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590609)

Комментарий исходника

```
Retrieve the fragment type handle relating to the last locator in this address
```

<a id="sym-1590730"></a>

## FUniversalObjectLocator::ToString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 141 · prototype

```
void FUniversalObjectLocator::ToString(FStringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590614)

Комментарий исходника

```
Convert this locator to its string representation

@param OutString        String builder to populate
```

<a id="sym-1590731"></a>

## FUniversalObjectLocator::TryParseString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 150 · prototype

```
FParseStringResult FUniversalObjectLocator::TryParseString(FStringView InString,const FParseStringParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590615)

Комментарий исходника

```
Attempt to deserialize this locator from a string

@param InString         The string to parse
@param InParams         Additional string parameters
@return Parse result, specifying success or failure, and number of characters that were parsed
```

<a id="sym-1590732"></a>

## FUniversalObjectLocator::FromString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 160 · prototype

```
FUniversalObjectLocator FUniversalObjectLocator::FromString(FStringView InString,const FParseStringParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590616)

Комментарий исходника

```
Attempt to deserialize a new locator from a string.
Shorthand for FUniversalObjectLocator L; L.TryParseString(InString, InParams);.

@param InString         The string to parse
@param InParams         Additional string parameters
@return A (perhaps empty) object locator
```

<a id="sym-1590733"></a>

## FUniversalObjectLocator::Reset

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 167 · prototype

```
void FUniversalObjectLocator::Reset()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590605)

Комментарий исходника

```
Reset this locator back to its default-constructed, empty state
```

<a id="sym-1590734"></a>

## FUniversalObjectLocator::Reset

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 177 · prototype

```
void FUniversalObjectLocator::Reset(UObject * Object,UObject * Context=nullptr,UObject * StopAtContext=nullptr)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590606)

Комментарий исходника

```
Attempt to reset this locator to point at a different object.
May result in an empty locator if no suitable address could be created.

@param Object           The object that this locator should represent
@param Context          (Optional) Constrain this universal reference based on the specified context. This context should be passed to Resolve otherwise the resolution may fail.
@param StopAtContext    (Optional) Stop constructing this universal reference when we reach the following context (can be used if that context is always passed to Resolve to keep this type smaller)
```

<a id="sym-1590735"></a>

## FUniversalObjectLocator::AddFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 184 · prototype

```
void FUniversalObjectLocator::AddFragment(FUniversalObjectLocatorFragment && InFragment)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590607)

Комментарий исходника

```
Add a fragment to the end of this locator

@param InFragment       The fragment to add
```

<a id="sym-1590736"></a>

## FUniversalObjectLocator::AddFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 192 · prototype

```
void FUniversalObjectLocator::AddFragment(ArgTypes &&...FragmentArgs)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590747)

Комментарий исходника

```
Templated helper for AddFragment

@param InFragment       The fragment to add
```

<a id="sym-1590737"></a>

## FUniversalObjectLocator::GetLastFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 197 · prototype

```
FUniversalObjectLocatorFragment * FUniversalObjectLocator::GetLastFragment()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590610)

Комментарий исходника

```
Retrieve the last fragment in this address
```

<a id="sym-1590738"></a>

## FUniversalObjectLocator::GetLastFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 202 · prototype

```
const FUniversalObjectLocatorFragment * FUniversalObjectLocator::GetLastFragment() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590611)

Комментарий исходника

```
Retrieve the last fragment in this address
```

<a id="sym-1590739"></a>

## FUniversalObjectLocator::ForEachFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 209 · prototype

```
bool FUniversalObjectLocator::ForEachFragment(TFunctionRef<bool (int32,int32,const FUniversalObjectLocatorFragment &)> InFunction) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590612)

Комментарий исходника

```
Iterate the fragments in this address
@param InFunction       The visitor function to call for each fragment in this address. Function should return false to stop iteration.
@return false if the iteration was stopped early, true if the iteration succeeded (or if empty)
```

<a id="sym-1590740"></a>

## FUniversalObjectLocator::GetDefaultFlags

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 214 · prototype

```
UE::UniversalObjectLocator::EFragmentTypeFlags FUniversalObjectLocator::GetDefaultFlags() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590613)

Комментарий исходника

```
Iterates over all fragments and combines their types' default flags.
```

<a id="sym-1590741"></a>

## FUniversalObjectLocator::ExportTextItem

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 234 · prototype

```
bool FUniversalObjectLocator::ExportTextItem(FString & ValueStr,const FUniversalObjectLocator & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590619)

Комментарий исходника

```
~ Begin TStructOpsTypeTraits implementation
```

<a id="sym-1590742"></a>

## FUniversalObjectLocator::ImportTextItem

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 235 · prototype

```
bool FUniversalObjectLocator::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590620)

<a id="sym-1590743"></a>

## FUniversalObjectLocator::SerializeFromMismatchedTag

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 236 · prototype

```
bool FUniversalObjectLocator::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590618)

<a id="sym-1590744"></a>

## FUniversalObjectLocator::AddFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 241 · prototype

```
bool FUniversalObjectLocator::AddFragment(const UObject * Object,UObject * Context,UObject * StopAtContext)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590617)

Комментарий исходника

```
Adds the 'best' fragment according to the input object and context, as well as any potential required relative fragments
```

<a id="sym-1590745"></a>

## FUniversalObjectLocator::ResolveSyncImpl

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 243 · prototype

```
FResolveResult FUniversalObjectLocator::ResolveSyncImpl(const FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590594)

<a id="sym-1590746"></a>

## FUniversalObjectLocator::ResolveAsyncImpl

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 244 · prototype

```
FResolveResult FUniversalObjectLocator::ResolveAsyncImpl(const FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590595)

<a id="sym-1590747"></a>

## FUniversalObjectLocator::AddFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocator.h, строка 257 · function

```
void FUniversalObjectLocator::AddFragment(ArgTypes &&...FragmentArgs)
```

AST · строки 257–261

```
259 Объявляет — TUniversalObjectLocatorFragment<FragmentType> NewFragment(Forward<ArgTypes>(FragmentArgs)...);
260 Вызывает AddFragment(MoveTemp(NewFragment))
```

<a id="sym-1590748"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 63 · prototype

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InHandle,ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590786)

Комментарий исходника

```
Construct a new fragment with a specific fragment type and data.
Used when a specific type of relative fragment is required.

@param InHandle    A typed handle to the fragment type to use for construction. Retrieved from IUniversalObjectLocatorModule::RegisterFragmentType.
@param InArgs      (Optional) Payload construction arguments to be passed to T on construction. Omission implies default construction.
```

<a id="sym-1590749"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 72 · prototype

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(const UE::UniversalObjectLocator::FFragmentType & InFragmentType)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590628)

Комментарий исходника

```
Construct a new fragment with a specific fragment type and default-constructed payload.
Used when a specific type of relative fragment is required.

@param InFragmentType  The fragment type to use with this fragment
```

<a id="sym-1590750"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 78 · prototype

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(const UObject * InObject,UObject * Context)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590627)

Комментарий исходника

```
Construct this fragment by binding it to an object within a given context.
@note: This constructor can 'fail' and result in an Empty fragment if no suitable fragment type could be found for the object
```

<a id="sym-1590751"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 81 · prototype

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590629)

Комментарий исходника

```
Default constructor: initializes to an empty fragment with no fragment type
```

<a id="sym-1590752"></a>

## FUniversalObjectLocatorFragment::~FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 84 · prototype

```
FUniversalObjectLocatorFragment::~FUniversalObjectLocatorFragment()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590630)

Комментарий исходника

```
Destructor - destructs the payload, and frees any heap allocation as necessary
```

<a id="sym-1590753"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 87 · prototype

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(const FUniversalObjectLocatorFragment & RHS)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590631)

Комментарий исходника

```
Copy construction/assignment
```

<a id="sym-1590754"></a>

## FUniversalObjectLocatorFragment::operator =

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 88 · prototype

```
FUniversalObjectLocatorFragment & FUniversalObjectLocatorFragment::operator =(const FUniversalObjectLocatorFragment & RHS)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590632)

<a id="sym-1590755"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 91 · prototype

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(FUniversalObjectLocatorFragment && RHS)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590633)

Комментарий исходника

```
Move construction/assignment
```

<a id="sym-1590756"></a>

## FUniversalObjectLocatorFragment::operator =

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 92 · prototype

```
FUniversalObjectLocatorFragment & FUniversalObjectLocatorFragment::operator =(FUniversalObjectLocatorFragment && RHS)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590634)

<a id="sym-1590757"></a>

## FUniversalObjectLocatorFragment::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 108 · prototype

```
UE::UniversalObjectLocator::FResolveResult FUniversalObjectLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590654)

Комментарий исходника

```
Attempt to resolve this fragment by invoking the payload's 'Resolve' function

@param Params           Resolution parameters, defining the context to resolve within, and the type of resolution to perform
@return A result structure defining the resolved object pointer, and associated flags
```

<a id="sym-1590758"></a>

## FUniversalObjectLocatorFragment::IsEmpty

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 114 · function

```
bool FUniversalObjectLocatorFragment::IsEmpty() const
```

AST · строки 114–117

```
116 Возвращает !FragmentType.IsValid()
```

<a id="sym-1590759"></a>

## FUniversalObjectLocatorFragment::Reset

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 124 · prototype

```
void FUniversalObjectLocatorFragment::Reset()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590651)

Комментарий исходника

```
Reset this fragment back to its default-constructed, empty state
```

<a id="sym-1590760"></a>

## FUniversalObjectLocatorFragment::Reset

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 130 · prototype

```
void FUniversalObjectLocatorFragment::Reset(const UObject * InObject,UObject * Context)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590652)

Комментарий исходника

```
Reset this fragment to point to a new object from the specified context
@note: If no suitable fragment type could be found for the object and context, results in an Empty fragment
```

<a id="sym-1590761"></a>

## FUniversalObjectLocatorFragment::Reset

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 136 · prototype

```
void FUniversalObjectLocatorFragment::Reset(const UObject * InObject,UObject * Context,TFunctionRef<bool (UE::UniversalObjectLocator::FFragmentTypeHandle)> CanUseFragmentType)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590653)

Комментарий исходника

```
Reset this fragment to point to a new object from the specified context using a filtered set of fragment types
@note: If no suitable fragment type could be found for the object and context, results in an Empty fragment
```

<a id="sym-1590762"></a>

## FUniversalObjectLocatorFragment::ToString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 145 · prototype

```
void FUniversalObjectLocatorFragment::ToString(FStringBuilderBase & OutString) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590639)

Комментарий исходника

```
Convert this fragment to a string of the form fragment-id[=fragment-payload]

@param OutString        String builder to populate
```

<a id="sym-1590763"></a>

## FUniversalObjectLocatorFragment::TryParseString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 155 · prototype

```
FParseStringResult FUniversalObjectLocatorFragment::TryParseString(FStringView InString,const FParseStringParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590640)

Комментарий исходника

```
Attempt to initialize this fragment from a string of the form fragment-type-id[=payload]
The state of this instance will not be changed if this function returns false.

@param InString         The string to parse.
@param InParams         Additional string parameters
@return Parse result, specifying success or failure, and number of characters that were parsed
```

<a id="sym-1590764"></a>

## FUniversalObjectLocatorFragment::TryParseFragmentType

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 165 · prototype

```
FParseStringResult FUniversalObjectLocatorFragment::TryParseFragmentType(FStringView InString,const FParseStringParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590641)

Комментарий исходника

```
Attempt to default initialize this fragment using a string that defines the type
The state of this instance will not be changed if this function returns false.

@param InString         The string to parse.
@param InParams         Additional string parameters
@return Parse result, specifying success or failure, and number of characters that were parsed
```

<a id="sym-1590765"></a>

## FUniversalObjectLocatorFragment::TryParseFragmentPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 175 · prototype

```
FParseStringResult FUniversalObjectLocatorFragment::TryParseFragmentPayload(FStringView InString,const FParseStringParams & InParams)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590642)

Комментарий исходника

```
Attempt to deserialize this fragment's payload from a string, based on its currently assigned type
The state of this instance will not be changed if this function returns false.

@param InString         The string to parse.
@param InParams         Additional string parameters
@return Parse result, specifying success or failure, and number of characters that were parsed
```

<a id="sym-1590766"></a>

## FUniversalObjectLocatorFragment::GetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 186 · prototype

```
T * FUniversalObjectLocatorFragment::GetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590787)

Комментарий исходника

```
Try and retrieve this fragment's payload as a specific type using its fragment type handle

@param InType           The handle of the fragment type to this payload to. This is returned from IUniversalObjectLocatorModule::RegisterFragmentType on registration.
@return A mutable pointer to the payload, or nullptr if this fragment is empty or of a different type.
```

<a id="sym-1590767"></a>

## FUniversalObjectLocatorFragment::GetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 195 · prototype

```
const T * FUniversalObjectLocatorFragment::GetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590788)

Комментарий исходника

```
Try and retrieve this fragment's payload as a specific type using its fragment type handle

@param InType           The handle of the fragment type to this payload to. This is returned from IUniversalObjectLocatorModule::RegisterFragmentType on registration.
@return A mutable pointer to the payload, or nullptr if this fragment is empty or of a different type.
```

<a id="sym-1590768"></a>

## FUniversalObjectLocatorFragment::TryGetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 205 · prototype

```
bool FUniversalObjectLocatorFragment::TryGetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType,T * & OutData)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590789)

Комментарий исходника

```
Try and retrieve this fragment's payload as a specific type using its fragment type handle

@param InType           The handle of the fragment type to this payload to. This is returned from IUniversalObjectLocatorModule::RegisterFragmentType on registration.
@param OutData          Pointer to retrieve the resulting payload ptr
@return true on success, false if this fragment is empty or of a different type.
```

<a id="sym-1590769"></a>

## FUniversalObjectLocatorFragment::TryGetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 215 · prototype

```
bool FUniversalObjectLocatorFragment::TryGetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType,const T * & OutData) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590790)

Комментарий исходника

```
Try and retrieve this fragment's payload as a specific type using its fragment type handle

@param InType           The handle of the fragment type to this payload to. This is returned from IUniversalObjectLocatorModule::RegisterFragmentType on registration.
@param OutData          Pointer to retrieve the resulting payload ptr
@return true on success, false if this fragment is empty or of a different type.
```

<a id="sym-1590770"></a>

## FUniversalObjectLocatorFragment::GetPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 222 · prototype

```
void * FUniversalObjectLocatorFragment::GetPayload()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590647)

Комментарий исходника

```
Retrieve this fragment's payload data

@return The payload data or nullptr if this fragment is empty
```

<a id="sym-1590771"></a>

## FUniversalObjectLocatorFragment::GetPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 229 · prototype

```
const void * FUniversalObjectLocatorFragment::GetPayload() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590648)

Комментарий исходника

```
Retrieve this fragment's payload data

@return The payload data or nullptr if this fragment is empty
```

<a id="sym-1590772"></a>

## FUniversalObjectLocatorFragment::GetFragmentType

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 236 · prototype

```
const UE::UniversalObjectLocator::FFragmentType * FUniversalObjectLocatorFragment::GetFragmentType() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590643)

Комментарий исходника

```
Retrieve this fragment's fragment type

@return The fragment type or nullptr if this fragment is empty
```

<a id="sym-1590773"></a>

## FUniversalObjectLocatorFragment::GetFragmentStruct

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 243 · prototype

```
UScriptStruct * FUniversalObjectLocatorFragment::GetFragmentStruct() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590644)

Комментарий исходника

```
Retrieve this fragment's fragment struct type

@return The fragment struct type or nullptr if this fragment is empty
```

<a id="sym-1590774"></a>

## FUniversalObjectLocatorFragment::GetFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 250 · prototype

```
UE::UniversalObjectLocator::FFragmentTypeHandle FUniversalObjectLocatorFragment::GetFragmentTypeHandle() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590645)

Комментарий исходника

```
Retrieve this fragment's fragment type handle

@return The fragment type handle (possibly invalid if this fragment is empty)
```

<a id="sym-1590775"></a>

## FUniversalObjectLocatorFragment::Serialize

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 255 · prototype

```
bool FUniversalObjectLocatorFragment::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590655)

Комментарий исходника

```
~ Begin TStructOpsTypeTraits implementation
```

<a id="sym-1590776"></a>

## FUniversalObjectLocatorFragment::AddStructReferencedObjects

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 256 · prototype

```
void FUniversalObjectLocatorFragment::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590656)

<a id="sym-1590777"></a>

## FUniversalObjectLocatorFragment::ExportTextItem

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 257 · prototype

```
bool FUniversalObjectLocatorFragment::ExportTextItem(FString & ValueStr,const FUniversalObjectLocatorFragment & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590657)

<a id="sym-1590778"></a>

## FUniversalObjectLocatorFragment::ImportTextItem

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 258 · prototype

```
bool FUniversalObjectLocatorFragment::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590658)

<a id="sym-1590779"></a>

## FUniversalObjectLocatorFragment::SerializeFromMismatchedTag

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 259 · prototype

```
bool FUniversalObjectLocatorFragment::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590659)

<a id="sym-1590780"></a>

## FUniversalObjectLocatorFragment::GetPreloadDependencies

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 260 · prototype

```
void FUniversalObjectLocatorFragment::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590660)

<a id="sym-1590781"></a>

## FUniversalObjectLocatorFragment::CheckPayloadType

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 269 · prototype

```
void FUniversalObjectLocatorFragment::CheckPayloadType(UScriptStruct * TypeToCompare) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590638)

Комментарий исходника

```
Runtime type-checking against a specific struct type. Compiled out if checks are not enabled.
```

<a id="sym-1590782"></a>

## FUniversalObjectLocatorFragment::AllocatePayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 304 · prototype

```
FAllocatedPayload FUniversalObjectLocatorFragment::AllocatePayload(size_t Size,size_t Alignment)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590649)

Комментарий исходника

```
Allocate (but do not initialize) the fragment payload using the specified size and alignment,
    accounting for enough space to fit a debug vftable ptr whern UE_UNIVERSALOBJECTLOCATOR_DEBUG is enabled.

@return Structure identifying the payload
```

<a id="sym-1590783"></a>

## FUniversalObjectLocatorFragment::DefaultConstructPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 309 · prototype

```
void FUniversalObjectLocatorFragment::DefaultConstructPayload(const UE::UniversalObjectLocator::FFragmentType & InFragmentType)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590650)

Комментарий исходника

```
Default-initialize the fragment payload using the specified type
```

<a id="sym-1590784"></a>

## FUniversalObjectLocatorFragment::DestroyPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 314 · prototype

```
void FUniversalObjectLocatorFragment::DestroyPayload()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590646)

Комментарий исходника

```
Destroy the payload (if valid) by calling its destructor and freeing the memory (if necessary)
```

<a id="sym-1590785"></a>

## FUniversalObjectLocatorFragment::GetDebugHeaderOffset

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 318 · function

```
uint32 FUniversalObjectLocatorFragment::GetDebugHeaderOffset() const
```

AST · строки 318–323

```
322 Возвращает (1ul << DebugHeaderSizeLog2) & (~1ul)
```

<a id="sym-1590786"></a>

## FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 373 · function

```
FUniversalObjectLocatorFragment::FUniversalObjectLocatorFragment(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InHandle,ArgTypes &&...InArgs)
```

AST · строки 373–391

```
374 Инициализирует — : FragmentType(InHandle) , bIsInitialized(0) , DebugHeaderSizeLog2(0)
378 Объявляет — using namespace UE::UniversalObjectLocator;
380 Вызывает checkf(InHandle, TEXT("Attempting to construct a new fragment from an invalid fragment type handle - was it registered?"))
382 Объявляет — FAllocatedPayload Allocation = AllocatePayload(sizeof(T), alignof(T));
384 Ветка препроцессора — #if UE_UNIVERSALOBJECTLOCATOR_DEBUG
386   Операция — new (Allocation.DebugVFTablePtr) TFragmentPayload<T>
390 Операция — new (Allocation.Payload) T{ Forward<ArgTypes>(InArgs)... }
```

<a id="sym-1590787"></a>

## FUniversalObjectLocatorFragment::GetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 394 · function

```
T * FUniversalObjectLocatorFragment::GetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType)
```

AST · строки 394–401

```
396 Если (FragmentType.IsValid() && ensureMsgf(FragmentType == InType, TEXT("Type mismatch when accessing payload data!")))
398   Возвращает static_cast<T*>(GetPayload())
400 Возвращает nullptr
```

<a id="sym-1590788"></a>

## FUniversalObjectLocatorFragment::GetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 404 · function

```
const T * FUniversalObjectLocatorFragment::GetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType) const
```

AST · строки 404–407

```
406 Возвращает const_cast<FUniversalObjectLocatorFragment*>(this)->GetPayloadAs(InType)
```

<a id="sym-1590789"></a>

## FUniversalObjectLocatorFragment::TryGetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 410 · function

```
bool FUniversalObjectLocatorFragment::TryGetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType,T * & OutData)
```

AST · строки 410–418

```
412 Если (FragmentType.IsValid() && FragmentType == InType)
414   Записывает в OutData значение static_cast<T*>(GetPayload())
415   Возвращает true
417 Возвращает false
```

<a id="sym-1590790"></a>

## FUniversalObjectLocatorFragment::TryGetPayloadAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 421 · function

```
bool FUniversalObjectLocatorFragment::TryGetPayloadAs(UE::UniversalObjectLocator::TFragmentTypeHandle<T> InType,const T * & OutData) const
```

AST · строки 421–429

```
423 Если (FragmentType.IsValid() && FragmentType == InType)
425   Записывает в OutData значение static_cast<const T*>(GetPayload())
426   Возвращает true
428 Возвращает false
```

<a id="sym-1590791"></a>

## TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 443 · function

```
TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment()
```

AST · строки 443–446

```
444 Инициализирует — : FUniversalObjectLocatorFragment(PayloadType::FragmentType)
445 Пустое тело функции.
```

<a id="sym-1590792"></a>

## TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 448 · function

```
TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment(UE::UniversalObjectLocator::TFragmentTypeHandle<PayloadType> InHandle)
```

AST · строки 448–451

```
449 Инициализирует — : FUniversalObjectLocatorFragment(InHandle)
450 Пустое тело функции.
```

<a id="sym-1590793"></a>

## TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 454 · function

```
TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment(ArgTypes &&...InArgs)
```

AST · строки 454–457

```
455 Инициализирует — : FUniversalObjectLocatorFragment(PayloadType::FragmentType, Forward<ArgTypes>(InArgs)...)
456 Пустое тело функции.
```

<a id="sym-1590794"></a>

## TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 460 · function

```
TUniversalObjectLocatorFragment::TUniversalObjectLocatorFragment(UE::UniversalObjectLocator::TFragmentTypeHandle<PayloadType> InHandle,ArgTypes &&...InArgs)
```

AST · строки 460–463

```
461 Инициализирует — : FUniversalObjectLocatorFragment(InHandle, Forward<ArgTypes>(InArgs)...)
462 Пустое тело функции.
```

<a id="sym-1590795"></a>

## TUniversalObjectLocatorFragment::GetPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 465 · function

```
PayloadType * TUniversalObjectLocatorFragment::GetPayload()
```

AST · строки 465–469

```
467 Вызывает CheckPayloadType(PayloadType::StaticStruct())
468 Возвращает static_cast<PayloadType*>(FUniversalObjectLocatorFragment::GetPayload())
```

<a id="sym-1590796"></a>

## TUniversalObjectLocatorFragment::GetPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragment.h, строка 471 · function

```
const PayloadType * TUniversalObjectLocatorFragment::GetPayload() const
```

AST · строки 471–475

```
473 Вызывает CheckPayloadType(PayloadType::StaticStruct())
474 Возвращает static_cast<const PayloadType*>(FUniversalObjectLocatorFragment::GetPayload())
```

<a id="sym-1590797"></a>

## UE::UniversalObjectLocator::IFragmentPayload::~IFragmentPayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentDebugging.h, строка 24 · function

```
UE::UniversalObjectLocator::IFragmentPayload::~IFragmentPayload()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1590798"></a>

## UE::UniversalObjectLocator::FFragmentType::ResolvePayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentType.h, строка 71 · prototype

```
FResolveResult UE::UniversalObjectLocator::FFragmentType::ResolvePayload(const void * Payload,const FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590661)

<a id="sym-1590799"></a>

## UE::UniversalObjectLocator::FFragmentType::InitializePayload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentType.h, строка 72 · prototype

```
FInitializeResult UE::UniversalObjectLocator::FFragmentType::InitializePayload(void * Payload,const FInitializeParams & InParams) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590662)

<a id="sym-1590800"></a>

## UE::UniversalObjectLocator::FFragmentType::ToString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentType.h, строка 73 · prototype

```
void UE::UniversalObjectLocator::FFragmentType::ToString(const void * Payload,FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590663)

<a id="sym-1590801"></a>

## UE::UniversalObjectLocator::FFragmentType::TryParseString

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentType.h, строка 74 · prototype

```
FParseStringResult UE::UniversalObjectLocator::FFragmentType::TryParseString(void * Payload,FStringView InString,const FParseStringParams & Params) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590665)

<a id="sym-1590802"></a>

## UE::UniversalObjectLocator::FFragmentType::ComputePriority

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentType.h, строка 76 · prototype

```
uint32 UE::UniversalObjectLocator::FFragmentType::ComputePriority(const UObject * Object,const UObject * Context) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590666)

<a id="sym-1590803"></a>

## UE::UniversalObjectLocator::FFragmentType::GetStruct

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentType.h, строка 128 · function

```
UScriptStruct * UE::UniversalObjectLocator::FFragmentType::GetStruct() const
```

AST · строки 128–131

```
130 Возвращает const_cast<UScriptStruct*>(PayloadType.Get())
```

<a id="sym-1590804"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::FFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 20 · function

```
UE::UniversalObjectLocator::FFragmentTypeHandle::FFragmentTypeHandle()
```

AST · строки 20–23

```
21 Инициализирует — : Handle(0xff)
22 Пустое тело функции.
```

<a id="sym-1590805"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::FFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 25 · function

```
UE::UniversalObjectLocator::FFragmentTypeHandle::FFragmentTypeHandle(uint8 InHandleOffset)
```

AST · строки 25–29

```
26 Инициализирует — : Handle(InHandleOffset)
28 Вызывает check(InHandleOffset != 0xff)
```

<a id="sym-1590806"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::operator bool

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 31 · function

```
UE::UniversalObjectLocator::FFragmentTypeHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает IsValid()
```

<a id="sym-1590807"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::IsValid

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 36 · function

```
bool UE::UniversalObjectLocator::FFragmentTypeHandle::IsValid() const
```

AST · строки 36–39

```
38 Возвращает Handle != 0xff
```

<a id="sym-1590808"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::GetIndex

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 41 · function

```
uint8 UE::UniversalObjectLocator::FFragmentTypeHandle::GetIndex() const
```

AST · строки 41–44

```
43 Возвращает Handle
```

<a id="sym-1590809"></a>

## UE::UniversalObjectLocator::GetTypeHash

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 46 · function

```
uint32 UE::UniversalObjectLocator::GetTypeHash(FFragmentTypeHandle In)
```

Возвращает результат GetTypeHash с аргументами In.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetTypeHash(In.Handle)
```

<a id="sym-1590810"></a>

## UE::UniversalObjectLocator::operator ==

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 51 · function

```
bool UE::UniversalObjectLocator::operator ==(FFragmentTypeHandle A,FFragmentTypeHandle B)
```

Результат определяет оператор == для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 51–54

```
53 Возвращает A.Handle == B.Handle
```

<a id="sym-1590811"></a>

## UE::UniversalObjectLocator::operator !=

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 56 · function

```
bool UE::UniversalObjectLocator::operator !=(FFragmentTypeHandle A,FFragmentTypeHandle B)
```

Результат определяет оператор != для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 56–59

```
58 Возвращает A.Handle != B.Handle
```

<a id="sym-1590812"></a>

## UE::UniversalObjectLocator::operator <

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 61 · function

```
bool UE::UniversalObjectLocator::operator <(FFragmentTypeHandle A,FFragmentTypeHandle B)
```

Результат определяет оператор < для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 61–64

```
63 Возвращает A.Handle < B.Handle
```

<a id="sym-1590813"></a>

## UE::UniversalObjectLocator::operator >

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 66 · function

```
bool UE::UniversalObjectLocator::operator >(FFragmentTypeHandle A,FFragmentTypeHandle B)
```

Результат определяет оператор > для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 66–69

```
68 Возвращает A.Handle > B.Handle
```

<a id="sym-1590814"></a>

## UE::UniversalObjectLocator::FFragmentTypeHandle::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 71 · prototype

```
FFragmentType * UE::UniversalObjectLocator::FFragmentTypeHandle::Resolve() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590624)

<a id="sym-1590815"></a>

## UE::UniversalObjectLocator::TFragmentTypeHandle::TFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 85 · function

```
UE::UniversalObjectLocator::TFragmentTypeHandle::TFragmentTypeHandle()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1590816"></a>

## UE::UniversalObjectLocator::TFragmentTypeHandle::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 89 · function

```
TFragmentType<T> * UE::UniversalObjectLocator::TFragmentTypeHandle::Resolve() const
```

AST · строки 89–92

```
91 Возвращает static_cast<TFragmentType<T>*>(FFragmentTypeHandle::Resolve())
```

<a id="sym-1590817"></a>

## UE::UniversalObjectLocator::TFragmentTypeHandle::TFragmentTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorFragmentTypeHandle.h, строка 99 · function

```
UE::UniversalObjectLocator::TFragmentTypeHandle::TFragmentTypeHandle(FFragmentTypeHandle InHandle)
```

AST · строки 99–102

```
100 Инициализирует — : FFragmentTypeHandle(InHandle)
101 Пустое тело функции.
```

<a id="sym-1590818"></a>

## UE::UniversalObjectLocator::FInitializeParams::GetObjectAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorInitializeParams.h, строка 25 · function

```
const T * UE::UniversalObjectLocator::FInitializeParams::GetObjectAs() const
```

AST · строки 25–28

```
27 Возвращает Cast<T>(Object)
```

<a id="sym-1590819"></a>

## UE::UniversalObjectLocator::FInitializeParams::GetContextAs

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorInitializeParams.h, строка 32 · function

```
const T * UE::UniversalObjectLocator::FInitializeParams::GetContextAs() const
```

AST · строки 32–35

```
34 Возвращает Cast<const T>(Context)
```

<a id="sym-1590820"></a>

## UE::UniversalObjectLocator::FInitializeResult::Absolute

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorInitializeResult.h, строка 31 · function

```
FInitializeResult UE::UniversalObjectLocator::FInitializeResult::Absolute()
```

AST · строки 31–36

```
33 Объявляет — FInitializeResult Result;
34 Записывает в Result.Type значение ELocatorType::Absolute
35 Возвращает Result
```

<a id="sym-1590821"></a>

## UE::UniversalObjectLocator::FInitializeResult::Relative

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorInitializeResult.h, строка 38 · function

```
FInitializeResult UE::UniversalObjectLocator::FInitializeResult::Relative(const UObject * InRelativeToContext)
```

AST · строки 38–46

```
40 Вызывает check(InRelativeToContext)
42 Объявляет — FInitializeResult Result;
43 Записывает в Result.RelativeToContext значение InRelativeToContext
44 Записывает в Result.Type значение ELocatorType::Relative
45 Возвращает Result
```

<a id="sym-1590822"></a>

## UE::UniversalObjectLocator::FInitializeResult::Failure

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorInitializeResult.h, строка 48 · function

```
FInitializeResult UE::UniversalObjectLocator::FInitializeResult::Failure()
```

AST · строки 48–53

```
50 Объявляет — FInitializeResult Result;
51 Записывает в Result.Type значение ELocatorType::Undefined
52 Возвращает Result
```

<a id="sym-1590823"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::FParameterTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 20 · function

```
UE::UniversalObjectLocator::FParameterTypeHandle::FParameterTypeHandle()
```

AST · строки 20–23

```
21 Инициализирует — : Handle(0xff)
22 Пустое тело функции.
```

<a id="sym-1590824"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::FParameterTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 25 · function

```
UE::UniversalObjectLocator::FParameterTypeHandle::FParameterTypeHandle(uint8 InHandleOffset)
```

AST · строки 25–29

```
26 Инициализирует — : Handle(InHandleOffset)
28 Вызывает check(InHandleOffset != 0xff)
```

<a id="sym-1590825"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::operator bool

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 31 · function

```
UE::UniversalObjectLocator::FParameterTypeHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает IsValid()
```

<a id="sym-1590826"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::IsValid

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 36 · function

```
bool UE::UniversalObjectLocator::FParameterTypeHandle::IsValid() const
```

AST · строки 36–39

```
38 Возвращает Handle != 0xff
```

<a id="sym-1590827"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::GetIndex

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 41 · function

```
uint8 UE::UniversalObjectLocator::FParameterTypeHandle::GetIndex() const
```

AST · строки 41–44

```
43 Возвращает Handle
```

<a id="sym-1590828"></a>

## UE::UniversalObjectLocator::GetTypeHash

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 46 · function

```
uint32 UE::UniversalObjectLocator::GetTypeHash(FParameterTypeHandle In)
```

Возвращает результат GetTypeHash с аргументами In.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetTypeHash(In.Handle)
```

<a id="sym-1590829"></a>

## UE::UniversalObjectLocator::operator ==

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 51 · function

```
bool UE::UniversalObjectLocator::operator ==(FParameterTypeHandle A,FParameterTypeHandle B)
```

Результат определяет оператор == для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 51–54

```
53 Возвращает A.Handle == B.Handle
```

<a id="sym-1590830"></a>

## UE::UniversalObjectLocator::operator !=

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 56 · function

```
bool UE::UniversalObjectLocator::operator !=(FParameterTypeHandle A,FParameterTypeHandle B)
```

Результат определяет оператор != для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 56–59

```
58 Возвращает A.Handle != B.Handle
```

<a id="sym-1590831"></a>

## UE::UniversalObjectLocator::operator <

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 61 · function

```
bool UE::UniversalObjectLocator::operator <(FParameterTypeHandle A,FParameterTypeHandle B)
```

Результат определяет оператор < для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 61–64

```
63 Возвращает A.Handle < B.Handle
```

<a id="sym-1590832"></a>

## UE::UniversalObjectLocator::operator >

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 66 · function

```
bool UE::UniversalObjectLocator::operator >(FParameterTypeHandle A,FParameterTypeHandle B)
```

Результат определяет оператор > для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 66–69

```
68 Возвращает A.Handle > B.Handle
```

<a id="sym-1590833"></a>

## UE::UniversalObjectLocator::FParameterTypeHandle::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 71 · prototype

```
UScriptStruct * UE::UniversalObjectLocator::FParameterTypeHandle::Resolve(UScriptStruct * Expected=nullptr) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590675)

<a id="sym-1590834"></a>

## UE::UniversalObjectLocator::TParameterTypeHandle::TParameterTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 85 · function

```
UE::UniversalObjectLocator::TParameterTypeHandle::TParameterTypeHandle()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1590835"></a>

## UE::UniversalObjectLocator::TParameterTypeHandle::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 89 · function

```
UScriptStruct * UE::UniversalObjectLocator::TParameterTypeHandle::Resolve() const
```

AST · строки 89–92

```
91 Возвращает FParameterTypeHandle::Resolve(T::StaticStruct())
```

<a id="sym-1590836"></a>

## UE::UniversalObjectLocator::TParameterTypeHandle::TParameterTypeHandle

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorParameterTypeHandle.h, строка 99 · function

```
UE::UniversalObjectLocator::TParameterTypeHandle::TParameterTypeHandle(FParameterTypeHandle InHandle)
```

AST · строки 99–102

```
100 Инициализирует — : FParameterTypeHandle(InHandle)
101 Пустое тело функции.
```

<a id="sym-1590837"></a>

## UE::UniversalObjectLocator::FResolveParameterHeader::Resolve

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 31 · function

```
void * UE::UniversalObjectLocator::FResolveParameterHeader::Resolve(void * InMemory) const
```

AST · строки 31–34

```
33 Возвращает static_cast<uint8*>(InMemory) + ParameterOffset
```

<a id="sym-1590838"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 50 · prototype

```
UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590684)

Комментарий исходника

```
Default constructor
```

<a id="sym-1590839"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::~FResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 55 · prototype

```
UE::UniversalObjectLocator::FResolveParameterBuffer::~FResolveParameterBuffer()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590685)

Комментарий исходника

```
Destructor that calls each parameter's destructor, and frees the memory if necessary
```

<a id="sym-1590840"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 60 · prototype

```
UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer(const FResolveParameterBuffer &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1590841"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::operator =

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 61 · prototype

```
FResolveParameterBuffer & UE::UniversalObjectLocator::FResolveParameterBuffer::operator =(const FResolveParameterBuffer &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1590842"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 66 · prototype

```
UE::UniversalObjectLocator::FResolveParameterBuffer::FResolveParameterBuffer(FResolveParameterBuffer && RHS)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1590843"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::operator =

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 67 · prototype

```
FResolveParameterBuffer & UE::UniversalObjectLocator::FResolveParameterBuffer::operator =(FResolveParameterBuffer && RHS)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1590844"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 78 · prototype

```
const T * UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter() const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590854)

Комментарий исходника

```
Find a parameter of the specified type.
Relies upon the struct type defining a static TParameterTypeHandle<T> called ParameterType that was previously registered through RegisterParameterType.

@return A pointer to the parameter if present, nullptr otherwise
```

<a id="sym-1590845"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 87 · prototype

```
const T * UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter(TParameterTypeHandle<T> ParameterTypeHandle) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590855)

Комментарий исходника

```
Find a parameter within this container that was added with the specified handle.

@return A pointer to the parameter if present, nullptr otherwise
```

<a id="sym-1590846"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 99 · prototype

```
T * UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameter(TParameterTypeHandle<T> ParameterTypeHandle,ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590860)

Комментарий исходника

```
Add a new parameter to this container using its preregistered type handle.
This function is accepts 0 or more additional construction arguments which are passed to the parameter's constructor.

@note: The definition of this function is located in UniversalObjectLocatorResolveParameterBuffer.inl

@return A pointer to the parameter if present, nullptr otherwise
```

<a id="sym-1590847"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::HasParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 106 · prototype

```
bool UE::UniversalObjectLocator::FResolveParameterBuffer::HasParameter(uint32 ParameterBit) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590856)

Комментарий исходника

```
Check whether the parameter for the specified parameter bit is present
```

<a id="sym-1590848"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameterImpl

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 111 · prototype

```
const void * UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameterImpl(uint32 ParameterBit) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590857)

Комментарий исходника

```
Implementation function for finding a parameter ptr by its bit
```

<a id="sym-1590849"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameterImpl

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 120 · prototype

```
ParameterType * UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameterImpl(uint32 ParameterBit,ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590861)

Комментарий исходника

```
Creates and stores a new Parameter object at the given bit.

@note: The definition of this function is located in UniversalObjectLocatorResolveParameterBuffer.inl
```

<a id="sym-1590850"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::GetHeader

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 126 · prototype

```
const FResolveParameterHeader & UE::UniversalObjectLocator::FResolveParameterBuffer::GetHeader(uint8 Index) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590858)

Комментарий исходника

```
Retrieve the header at the specified index
```

<a id="sym-1590851"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::GetParameterIndex

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 132 · prototype

```
int32 UE::UniversalObjectLocator::FResolveParameterBuffer::GetParameterIndex(uint32 ParameterBit) const
```

[Разбор связанной реализации](symbols-1591.md#sym-1590859)

Комментарий исходника

```
Compute the index of the parameter that relates to the specified bit
```

<a id="sym-1590852"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::Destroy

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 138 · prototype

```
void UE::UniversalObjectLocator::FResolveParameterBuffer::Destroy()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590686)

Комментарий исходника

```
Destroy this buffer and all its parameters
```

<a id="sym-1590853"></a>

## UE::UniversalObjectLocator::TInlineResolveParameterBuffer::TInlineResolveParameterBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 168 · function

```
UE::UniversalObjectLocator::TInlineResolveParameterBuffer::TInlineResolveParameterBuffer()
```

AST · строки 168–174

```
170 Записывает в Memory значение InlineBuffer
171 Записывает в Capacity значение InlineByteSize
173 Записывает в bCanFreeMemory значение false
```

<a id="sym-1590854"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 184 · function

```
const T * UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter() const
```

Возвращает результат FindParameter с аргументами T::ParameterType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FindParameter(T::ParameterType)
```

<a id="sym-1590855"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 190 · function

```
const T * UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameter(TParameterTypeHandle<T> ParameterTypeHandle) const
```

AST · строки 190–196

```
192 Объявляет — const uint8 ParameterIndex = ParameterTypeHandle.GetIndex();
194 Объявляет — const uint32 ParameterBit = 1 << ParameterIndex;
195 Возвращает static_cast<const T*>(FindParameterImpl(ParameterBit))
```

<a id="sym-1590856"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::HasParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 198 · function

```
bool UE::UniversalObjectLocator::FResolveParameterBuffer::HasParameter(uint32 ParameterBit) const
```

AST · строки 198–201

```
200 Возвращает (AllParameters & ParameterBit) != 0
```

<a id="sym-1590857"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameterImpl

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 203 · function

```
const void * UE::UniversalObjectLocator::FResolveParameterBuffer::FindParameterImpl(uint32 ParameterBit) const
```

AST · строки 203–213

```
205 Если (HasParameter(ParameterBit))
207   Объявляет — const int32 Index = GetParameterIndex(ParameterBit);
208   Вызывает check(Index >= 0 && Index < 255)
209   Возвращает GetHeader(static_cast<uint8>(Index)).Resolve(Memory)
212 Возвращает nullptr
```

<a id="sym-1590858"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::GetHeader

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 215 · function

```
const FResolveParameterHeader & UE::UniversalObjectLocator::FResolveParameterBuffer::GetHeader(uint8 Index) const
```

Границы Ctags · строки 215–219

```
217 Вызывает check(Index < Num)
218 Возвращает reinterpret_cast<FResolveParameterHeader*>(Memory)[Index]
```

<a id="sym-1590859"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::GetParameterIndex

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.h, строка 221 · function

```
int32 UE::UniversalObjectLocator::FResolveParameterBuffer::GetParameterIndex(uint32 ParameterBit) const
```

AST · строки 221–228

```
223 Если ( (AllParameters & ParameterBit) == 0)
225   Возвращает INDEX_NONE
227 Возвращает FMath::CountBits(AllParameters & (ParameterBit-1u))
```

<a id="sym-1590860"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.inl, строка 12 · function

```
T * UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameter(TParameterTypeHandle<T> ParameterTypeHandle,ArgTypes &&...InArgs)
```

AST · строки 12–24

```
14 Объявляет — const UScriptStruct* ParameterStruct = ParameterTypeHandle.Resolve();
15 Если (!ensureMsgf(ParameterStruct, TEXT("Parameter struct is no longer registered!")))
17   Возвращает nullptr
20 Объявляет — const uint8 ParameterIndex = ParameterTypeHandle.GetIndex();
22 Объявляет — const uint32 ParameterBit = 1 << ParameterIndex;
23 Возвращает static_cast<T*>(AddParameterImpl<T>(ParameterBit, Forward<ArgTypes>(InArgs)...))
```

<a id="sym-1590861"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameterImpl

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.inl, строка 28 · function

```
ParameterType * UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameterImpl(uint32 ParameterBit,ArgTypes &&...InArgs)
```

AST · строки 28–185

```
30 Вызывает checkf((AllParameters & ParameterBit) == 0, TEXT("Parameter already exists!"))
33 Обновляет AllParameters операцией |= с ParameterBit
40 Объявляет — const int32 NewParameterIndex = static_cast<int32>(FMath::CountBits(AllParameters & (ParameterBit-1u)));
42 Объявляет — FResolveParameterHeader* ExistingHeaders = reinterpret_cast<FResolveParameterHeader*>(Memory);
44 Объявляет — uint64 RequiredAlignment = FMath::Max(alignof(ParameterType), alignof(FResolveParameterHeader));
46 Объявляет — const int32 ExistingNum = static_cast<int32>(Num);
50 Цикл — for (int32 Index = 0; Index < ExistingNum; ++Index)
52   Записывает в RequiredAlignment значение FMath::Max(RequiredAlignment, (uint64)ExistingHeaders[Index].Alignment)
56 Объявляет — uint64 RequiredSizeof = 0u;
61 Обновляет RequiredSizeof операцией += с (ExistingNum+1) * sizeof(FResolveParameterHeader)
63 Объявляет — int32 Index = 0;
66 Цикл — for (; Index < NewParameterIndex; ++Index)
68   Записывает в RequiredSizeof значение Align(RequiredSizeof, (uint64)ExistingHeaders[Index].Alignment)
69   Обновляет RequiredSizeof операцией += с ExistingHeaders[Index].Sizeof
73 Записывает в RequiredSizeof значение Align(RequiredSizeof, alignof(ParameterType))
74 Обновляет RequiredSizeof операцией += с sizeof(ParameterType)
75 Операция — ++Index
78 Цикл — for (; Index < ExistingNum+1; ++Index)
80   Записывает в RequiredSizeof значение Align(RequiredSizeof, (uint64)ExistingHeaders[Index-1].Alignment)
81   Обновляет RequiredSizeof операцией += с ExistingHeaders[Index-1].Sizeof
85 Вызывает check( RequiredAlignment <= 0XFF )
89 Объявляет — uint8* OldAllocation = Memory;
91 Объявляет — const bool bShouldFreeMemory = bCanFreeMemory;
94 Объявляет — const bool bNeedsReallocation = !IsAligned(Memory, RequiredAlignment) || RequiredSizeof > Capacity;
95 Если (bNeedsReallocation)
97   Объявляет — const uint64 RequiredCapacity = FMath::Max(RequiredSizeof, uint64(Capacity)*2);
98   Вызывает check(RequiredCapacity <= std::numeric_limits<uint16>::max())
101   Записывает в Capacity значение static_cast<uint16>(FMath::Max(RequiredSizeof, uint64(Capacity)*2))
102   Записывает в Memory значение reinterpret_cast<uint8*>(FMemory::Malloc(Capacity, RequiredAlignment))
104   Записывает в bCanFreeMemory значение true
108 Операция — ++Num
110 Объявляет — uint8* ParameterPtr = Memory + RequiredSizeof;
112 Объявляет — auto RelocateParameter = [this, ExistingHeaders, OldAllocation, &ParameterPtr](int32 OldIndex) { // Go back ParameterPtr -= ExistingHeaders[OldIndex].Sizeof; ParameterPtr = AlignDown(ParameterPtr, ExistingHeaders[OldIndex].Alignment); void* OldParameter = ExistingHeaders[OldIndex].Resolve(OldAllocation); FMemory::Memmove(ParameterPtr, OldParameter, ExistingHeaders[OldIndex].Sizeof); // Overwrite the old header with its new position for error checking when we write the new header ExistingHeaders[OldIndex].ParameterOffset = static_cast<uint16>(ParameterPtr-Memory); };
126 Цикл — for (int32 Index = static_cast<int32>(Num) - 1; Index > NewParameterIndex; --Index)
128   Вызывает RelocateParameter(Index-1)
133 Обновляет ParameterPtr операцией -= с sizeof(ParameterType)
134 Записывает в ParameterPtr значение AlignDown(ParameterPtr, alignof(ParameterType))
136 Объявляет — ParameterType* NewParameterPtr = reinterpret_cast<ParameterType*>(ParameterPtr);
139 Операция — new (NewParameterPtr) ParameterType { Forward<ArgTypes>(InArgs)... }
141 Операция — static_assert(alignof(ParameterType) < 0x7F, "Required alignment of parameter must fit in 7 bytes");
144 Объявляет — FResolveParameterHeader NewHeader = { static_cast<uint16>(ParameterPtr-Memory), sizeof(ParameterType), alignof(ParameterType) };
151 Цикл — for (int32 Index = NewParameterIndex-1; Index >= 0; --Index)
153   Вызывает RelocateParameter(Index)
157 Вызывает check(ParameterPtr >= Memory + sizeof(FResolveParameterHeader)*Num)
159 Объявляет — FResolveParameterHeader* NewHeaders = reinterpret_cast<FResolveParameterHeader*>(Memory);
161 Цикл — for (int32 Index = static_cast<int32>(Num)-1; Index > NewParameterIndex; --Index)
163   Операция — new (&NewHeaders[Index]) FResolveParameterHeader(ExistingHeaders[Index-1])
164 Операция — ;
167 Операция — new (&NewHeaders[NewParameterIndex]) FResolveParameterHeader(NewHeader)
170 Если (Memory != OldAllocation)
172   Цикл — for (int32 Index = NewParameterIndex-1; Index >= 0; --Index)
174     Операция — new (&NewHeaders[Index]) FResolveParameterHeader(ExistingHeaders[Index])
175   Операция — ;
179 Если (bNeedsReallocation && OldAllocation && bShouldFreeMemory)
181   Вызывает FMemory::Free(OldAllocation)
184 Возвращает static_cast<ParameterType*>(NewHeaders[NewParameterIndex].Resolve(Memory))
```

<a id="sym-1590862"></a>

## UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameterImpl::__anonfccd3b290102

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParameterBuffer.inl, строка 113 · function

```
UE::UniversalObjectLocator::FResolveParameterBuffer::AddParameterImpl::__anonfccd3b290102(int32 OldIndex)
```

Лямбда AST · строки 113–123

```
112 Захват лямбды — [this, ExistingHeaders, OldAllocation, &ParameterPtr]
115 Обновляет ParameterPtr операцией -= с ExistingHeaders[OldIndex].Sizeof
116 Записывает в ParameterPtr значение AlignDown(ParameterPtr, ExistingHeaders[OldIndex].Alignment)
118 Объявляет — void* OldParameter = ExistingHeaders[OldIndex].Resolve(OldAllocation);
119 Вызывает FMemory::Memmove(ParameterPtr, OldParameter, ExistingHeaders[OldIndex].Sizeof)
122 Записывает в ExistingHeaders[OldIndex].ParameterOffset значение static_cast<uint16>(ParameterPtr-Memory)
```

<a id="sym-1590863"></a>

## UE::UniversalObjectLocator::FResolveParams::FResolveParams

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 48 · function

```
UE::UniversalObjectLocator::FResolveParams::FResolveParams()
```

AST · строки 48–53

```
49 Инициализирует — : Context(nullptr) , ParameterBuffer(nullptr) , Flags(ELocatorResolveFlags::None)
52 Пустое тело функции.
```

<a id="sym-1590864"></a>

## UE::UniversalObjectLocator::FResolveParams::FResolveParams

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 55 · function

```
UE::UniversalObjectLocator::FResolveParams::FResolveParams(UObject * InContext)
```

AST · строки 55–60

```
56 Инициализирует — : Context(InContext) , ParameterBuffer(nullptr) , Flags(ELocatorResolveFlags::None)
59 Пустое тело функции.
```

<a id="sym-1590865"></a>

## UE::UniversalObjectLocator::FResolveParams::FResolveParams

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 62 · function

```
UE::UniversalObjectLocator::FResolveParams::FResolveParams(UObject * InContext,ELocatorResolveFlags InFlags)
```

AST · строки 62–67

```
63 Инициализирует — : Context(InContext) , ParameterBuffer(nullptr) , Flags(InFlags)
66 Пустое тело функции.
```

<a id="sym-1590866"></a>

## UE::UniversalObjectLocator::FResolveParams::FindParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 70 · function

```
const T * UE::UniversalObjectLocator::FResolveParams::FindParameter() const
```

Возвращает результат FindParameter с аргументами T::ParameterType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FindParameter(T::ParameterType)
```

<a id="sym-1590867"></a>

## UE::UniversalObjectLocator::FResolveParams::FindParameter

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 76 · function

```
const T * UE::UniversalObjectLocator::FResolveParams::FindParameter(TParameterTypeHandle<T> ParameterType) const
```

AST · строки 76–79

```
78 Возвращает ParameterBuffer ? ParameterBuffer->FindParameter(ParameterType) : nullptr
```

<a id="sym-1590868"></a>

## UE::UniversalObjectLocator::FResolveParams::AsyncFind

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 84 · function

```
FResolveParams UE::UniversalObjectLocator::FResolveParams::AsyncFind(UObject * InContext=nullptr)
```

Возвращает результат FResolveParams с аргументами InContext, ELocatorResolveFlags::Async. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FResolveParams(InContext, ELocatorResolveFlags::Async)
```

<a id="sym-1590869"></a>

## UE::UniversalObjectLocator::FResolveParams::AsyncLoad

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 92 · function

```
FResolveParams UE::UniversalObjectLocator::FResolveParams::AsyncLoad(UObject * InContext=nullptr)
```

Возвращает результат FResolveParams с аргументами InContext, ELocatorResolveFlags::Async | ELocatorResolveFlags::Load. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FResolveParams(InContext, ELocatorResolveFlags::Async | ELocatorResolveFlags::Load)
```

<a id="sym-1590870"></a>

## UE::UniversalObjectLocator::FResolveParams::AsyncUnload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 100 · function

```
FResolveParams UE::UniversalObjectLocator::FResolveParams::AsyncUnload(UObject * InContext)
```

Возвращает результат FResolveParams с аргументами InContext, ELocatorResolveFlags::Async | ELocatorResolveFlags::Unload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FResolveParams(InContext, ELocatorResolveFlags::Async | ELocatorResolveFlags::Unload)
```

<a id="sym-1590871"></a>

## UE::UniversalObjectLocator::FResolveParams::SyncFind

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 108 · function

```
FResolveParams UE::UniversalObjectLocator::FResolveParams::SyncFind(UObject * InContext=nullptr)
```

Возвращает результат FResolveParams с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FResolveParams(InContext)
```

<a id="sym-1590872"></a>

## UE::UniversalObjectLocator::FResolveParams::SyncLoad

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 116 · function

```
FResolveParams UE::UniversalObjectLocator::FResolveParams::SyncLoad(UObject * InContext=nullptr)
```

Возвращает результат FResolveParams с аргументами InContext, ELocatorResolveFlags::Load. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает FResolveParams(InContext, ELocatorResolveFlags::Load)
```

<a id="sym-1590873"></a>

## UE::UniversalObjectLocator::FResolveParams::SyncUnload

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 124 · function

```
FResolveParams UE::UniversalObjectLocator::FResolveParams::SyncUnload(UObject * InContext)
```

Возвращает результат FResolveParams с аргументами InContext, ELocatorResolveFlags::Unload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FResolveParams(InContext, ELocatorResolveFlags::Unload)
```

<a id="sym-1590874"></a>

## UE::UniversalObjectLocator::TResolveParamsWithBuffer::TResolveParamsWithBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 142 · function

```
UE::UniversalObjectLocator::TResolveParamsWithBuffer::TResolveParamsWithBuffer()
```

Выполняет присваивание ParameterBuffer из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в ParameterBuffer значение this
```

<a id="sym-1590875"></a>

## UE::UniversalObjectLocator::TResolveParamsWithBuffer::TResolveParamsWithBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 147 · function

```
UE::UniversalObjectLocator::TResolveParamsWithBuffer::TResolveParamsWithBuffer(UObject * InContext)
```

AST · строки 147–151

```
148 Инициализирует — : FResolveParams(InContext)
150 Записывает в ParameterBuffer значение this
```

<a id="sym-1590876"></a>

## UE::UniversalObjectLocator::TResolveParamsWithBuffer::TResolveParamsWithBuffer

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 153 · function

```
UE::UniversalObjectLocator::TResolveParamsWithBuffer::TResolveParamsWithBuffer(UObject * InContext,ELocatorResolveFlags InFlags)
```

AST · строки 153–157

```
154 Инициализирует — : FResolveParams(InContext, InFlags)
156 Записывает в ParameterBuffer значение this
```

<a id="sym-1590877"></a>

## UE::UniversalObjectLocator::FResolveResultFlags::FResolveResultFlags

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 168 · function

```
UE::UniversalObjectLocator::FResolveResultFlags::FResolveResultFlags()
```

AST · строки 168–172

```
169 Инициализирует — : bWasLoaded(0) , bWasLoadedIndirectly(0)
171 Пустое тело функции.
```

<a id="sym-1590878"></a>

## UE::UniversalObjectLocator::FResolveResultData::FResolveResultData

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 182 · function

```
UE::UniversalObjectLocator::FResolveResultData::FResolveResultData()
```

AST · строки 182–185

```
183 Инициализирует — : Object(nullptr)
184 Пустое тело функции.
```

<a id="sym-1590879"></a>

## UE::UniversalObjectLocator::FResolveResultData::FResolveResultData

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 187 · function

```
UE::UniversalObjectLocator::FResolveResultData::FResolveResultData(UObject * InObject,FResolveResultFlags InFlags=FResolveResultFlags ())
```

AST · строки 187–191

```
188 Инициализирует — : Object(InObject) , Flags(InFlags)
190 Пустое тело функции.
```

<a id="sym-1590880"></a>

## UE::UniversalObjectLocator::FResolveResult::FResolveResult

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 206 · function

```
UE::UniversalObjectLocator::FResolveResult::FResolveResult()
```

AST · строки 206–209

```
207 Инициализирует — : Value(TInPlaceType<FResolveResultData>())
208 Пустое тело функции.
```

<a id="sym-1590881"></a>

## UE::UniversalObjectLocator::FResolveResult::FResolveResult

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 211 · function

```
UE::UniversalObjectLocator::FResolveResult::FResolveResult(FResolveResultData InValue)
```

AST · строки 211–214

```
212 Инициализирует — : Value(TInPlaceType<FResolveResultData>(), MoveTemp(InValue))
213 Пустое тело функции.
```

<a id="sym-1590882"></a>

## UE::UniversalObjectLocator::FResolveResult::FResolveResult

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 216 · function

```
UE::UniversalObjectLocator::FResolveResult::FResolveResult(TFuture<FResolveResultData> && InFuture)
```

AST · строки 216–219

```
217 Инициализирует — : Value(TInPlaceType<TFuture<FResolveResultData>>(), MoveTemp(InFuture))
218 Пустое тело функции.
```

<a id="sym-1590883"></a>

## UE::UniversalObjectLocator::FResolveResult::FResolveResult

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 221 · prototype

```
UE::UniversalObjectLocator::FResolveResult::FResolveResult(const FResolveResult &)
```

Явное объявление · строки 221–221

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1590884"></a>

## UE::UniversalObjectLocator::FResolveResult::operator =

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 222 · prototype

```
void UE::UniversalObjectLocator::FResolveResult::operator =(const FResolveResult &)
```

Явное объявление · строки 222–222

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1590885"></a>

## UE::UniversalObjectLocator::FResolveResult::FResolveResult

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 224 · prototype

```
UE::UniversalObjectLocator::FResolveResult::FResolveResult(FResolveResult &&)
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1590886"></a>

## UE::UniversalObjectLocator::FResolveResult::operator =

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 225 · prototype

```
FResolveResult & UE::UniversalObjectLocator::FResolveResult::operator =(FResolveResult &&)
```

Явное объявление · строки 225–225

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1590887"></a>

## UE::UniversalObjectLocator::FResolveResult::IsAsync

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 232 · function

```
bool UE::UniversalObjectLocator::FResolveResult::IsAsync() const
```

AST · строки 232–235

```
234 Возвращает Value.IsType<TFuture<FResolveResultData>>()
```

<a id="sym-1590888"></a>

## UE::UniversalObjectLocator::FResolveResult::ReleaseFuture

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 242 · function

```
TFuture<FResolveResultData> UE::UniversalObjectLocator::FResolveResult::ReleaseFuture()
```

AST · строки 242–249

```
244 Если (TFuture<FResolveResultData>* Future = Value.TryGet<TFuture<FResolveResultData>>())
246   Возвращает MoveTemp(*Future)
248 Возвращает TFuture<FResolveResultData>()
```

<a id="sym-1590889"></a>

## UE::UniversalObjectLocator::FResolveResult::NeedsWait

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 255 · function

```
bool UE::UniversalObjectLocator::FResolveResult::NeedsWait() const
```

AST · строки 255–262

```
257 Если (const TFuture<FResolveResultData>* Future = Value.TryGet<TFuture<FResolveResultData>>())
259   Возвращает !Future->IsReady()
261 Возвращает false
```

<a id="sym-1590890"></a>

## UE::UniversalObjectLocator::FResolveResult::SyncGetNoWait

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 267 · function

```
const FResolveResultData * UE::UniversalObjectLocator::FResolveResult::SyncGetNoWait()
```

AST · строки 267–282

```
269 Объявляет — const TFuture<FResolveResultData>* Future = Value.TryGet<TFuture<FResolveResultData>>();
270 Если (Future)
272   Если (!Future->IsReady())
274     Возвращает nullptr
277   Объявляет — FResolveResultData Data = Future->Get();
278   Вызывает Value.Emplace<FResolveResultData>(Data)
281 Возвращает &Value.Get<FResolveResultData>()
```

<a id="sym-1590891"></a>

## UE::UniversalObjectLocator::FResolveResult::SyncGet

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 287 · function

```
FResolveResultData UE::UniversalObjectLocator::FResolveResult::SyncGet() const
```

AST · строки 287–298

```
289 Объявляет — const TFuture<FResolveResultData>* Future = Value.TryGet<TFuture<FResolveResultData>>();
290 Если (Future)
292   Возвращает Future->Get()
294 Иначе
296   Возвращает Value.Get<FResolveResultData>()
```

<a id="sym-1590892"></a>

## UE::UniversalObjectLocator::FResolveResult::AsyncGet

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 304 · function

```
void UE::UniversalObjectLocator::FResolveResult::AsyncGet(TUniqueFunction<void (const FResolveResultData &)> && OnComplete)
```

AST · строки 304–327

```
306 Объявляет — TFuture<FResolveResultData>* Future = Value.TryGet<TFuture<FResolveResultData>>();
307 Если (Future)
309   Если (Future->IsReady())
311     Вызывает OnComplete(Future->Get())
313   Иначе
315     Вызывает Future->Then( [OnComplete = MoveTemp(OnComplete)](TFuture<FResolveResultData>&& InValue) { OnComplete(InValue.Get()); } )
323 Иначе
325   Вызывает OnComplete(MoveTemp(Value.Get<FResolveResultData>()))
```

<a id="sym-1590893"></a>

## UE::UniversalObjectLocator::FResolveResult::AsyncGet::__anon58ffb8170102

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorResolveParams.h, строка 317 · function

```
UE::UniversalObjectLocator::FResolveResult::AsyncGet::__anon58ffb8170102(TFuture<FResolveResultData>&& InValue)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [OnComplete = MoveTemp(OnComplete)]
318 Вызывает OnComplete(InValue.Get())
```

<a id="sym-1590894"></a>

## UE::UniversalObjectLocator::FParseStringParams::NeedsErrorMessaging

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorStringParams.h, строка 30 · function

```
bool UE::UniversalObjectLocator::FParseStringParams::NeedsErrorMessaging() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EParseStringFlags::ErrorMessaging. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает EnumHasAnyFlags(Flags, EParseStringFlags::ErrorMessaging)
```

<a id="sym-1590895"></a>

## UE::UniversalObjectLocator::FParseStringResult::operator bool

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorStringParams.h, строка 55 · function

```
UE::UniversalObjectLocator::FParseStringResult::operator bool() const
```

Границы Ctags · строки 55–58

```
57 Возвращает bSuccess
```

<a id="sym-1590896"></a>

## UE::UniversalObjectLocator::FParseStringResult::Success

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorStringParams.h, строка 60 · function

```
FParseStringResult & UE::UniversalObjectLocator::FParseStringResult::Success(int32 AdditionalNumCharsParsed=0)
```

Границы Ctags · строки 60–65

```
62 Обновляет NumCharsParsed операцией += с AdditionalNumCharsParsed
63 Записывает в bSuccess значение true
64 Возвращает *this
```

<a id="sym-1590897"></a>

## UE::UniversalObjectLocator::FParseStringResult::Failure

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorStringParams.h, строка 67 · function

```
FParseStringResult & UE::UniversalObjectLocator::FParseStringResult::Failure(const FText & InFailureText)
```

Границы Ctags · строки 67–76

```
69 Если (!InFailureText.IsEmpty())
72   Записывает в ErrorMessage значение InFailureText
74 Записывает в bSuccess значение false
75 Возвращает *this
```

<a id="sym-1590898"></a>

## UE::UniversalObjectLocator::FParseStringResult::Progress

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorStringParams.h, строка 78 · prototype

```
FStringView UE::UniversalObjectLocator::FParseStringResult::Progress(FStringView CurrentString,int32 NumToProgress)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590687)

<a id="sym-1590899"></a>

## UE::UniversalObjectLocator::ParseUnsignedInteger

Source/Runtime/UniversalObjectLocator/Public/UniversalObjectLocatorStringUtils.h, строка 11 · prototype

```
bool UE::UniversalObjectLocator::ParseUnsignedInteger(FStringView InString,uint32 & OutResult,int32 * OutNumCharsParsed=nullptr)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590688)

<a id="sym-1590900"></a>

## GuardedMain

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 21 · prototype

```
int32 GuardedMain(const TCHAR * CmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1590901"></a>

## LaunchStaticShutdownAfterError

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 22 · prototype

```
void LaunchStaticShutdownAfterError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1590902"></a>

## UnixStdinTerminal::Tick

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 29 · function

```
bool UnixStdinTerminal::Tick(float DeltaTime)
```

AST · строки 29–63

```
31 Объявляет — static bool bInited = false;
33 Если (!bInited)
35   Записывает в bInited значение true
36   Объявляет — int flags = fcntl(STDIN_FILENO, F_GETFL);
37   Обновляет flags операцией |= с O_NONBLOCK
38   Вызывает fcntl(STDIN_FILENO, F_SETFL, flags)
41 Объявляет — int c = getchar();
42 Если (c != EOF)
44   Объявляет — int CmdBufferLen = 0;
45   Объявляет — char CmdBuffer[4096];
47   Записывает в CmdBuffer[CmdBufferLen++] значение c
48   Цикл с условием — while (((c = getchar()) != EOF) && (CmdBufferLen < 4094))
50     Если (c == '\n' || c == '\r')
51       Выходит из ближайшего цикла или switch — break;
53     Записывает в CmdBuffer[CmdBufferLen++] значение c
56   Записывает в CmdBuffer[CmdBufferLen] значение 0
58   Вызывает UE_LOGF(LogCore, Log, "Execute Command:'%ls'\n", ANSI_TO_TCHAR(CmdBuffer))
59   Вызывает GEngine->DeferredCommands.Add(ANSI_TO_TCHAR(CmdBuffer))
62 Возвращает true
```

<a id="sym-1590903"></a>

## CommonUnixCrashHandler

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 70 · function

```
void CommonUnixCrashHandler(const FGenericCrashContext & GenericContext)
```

AST · строки 70–98

```
74 Объявляет — const FUnixCrashContext& Context = static_cast< const FUnixCrashContext& >( GenericContext );
75 Вызывает printf("CommonUnixCrashHandler: Signal=%d\n", Context.Signal)
78 Вызывает FGenericCrashContext::SetMemoryStats(FPlatformMemory::GetStats())
81 Вызывает const_cast< FUnixCrashContext& >(Context).CaptureStackTrace(Context.ErrorFrame)
82 Вызывает const_cast< FUnixCrashContext& >(Context).CaptureAllThreadContexts()
83 Если (GLog)
85   Вызывает GLog->Panic()
87 Если (GWarn)
89   Вызывает GWarn->Flush()
91 Если (GError)
93   Вызывает GError->Flush()
94   Вызывает GError->HandleError()
97 Возвращает Context.GenerateCrashInfoAndLaunchReporter()
```

<a id="sym-1590904"></a>

## SetResourceLimit

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 108 · function

```
bool SetResourceLimit(int Resource,rlim_t DesiredLimit,bool bIncreaseOnly)
```

AST · строки 108–146

```
110 Объявляет — rlimit Limit;
111 Если (getrlimit(Resource, &Limit) != 0)
113   Вызывает fprintf(stderr, "getrlimit() failed with error %d (%s)\n", errno, strerror(errno))
114   Возвращает false
117 Если (bIncreaseOnly && (Limit.rlim_cur == RLIM_INFINITY || Limit.rlim_cur >= DesiredLimit))
119   Если (!UE_BUILD_SHIPPING)
121     Вызывает printf("- Existing per-process limit (soft=%lu, hard=%lu) is enough for us (need only %lu)\n", Limit.rlim_cur, Limit.rlim_max, DesiredLimit)
123   Возвращает true
126 Записывает в Limit.rlim_cur значение DesiredLimit
127 Если (setrlimit(Resource, &Limit) != 0)
129   Вызывает fprintf(stderr, "setrlimit() failed with error %d (%s)\n", errno, strerror(errno))
131   Если (errno == EINVAL)
133     Если (DesiredLimit == RLIM_INFINITY)
135       Вызывает fprintf(stderr, "- Max per-process value allowed is %lu (we wanted infinity).\n", Limit.rlim_max)
137     Иначе
139       Вызывает fprintf(stderr, "- Max per-process value allowed is %lu (we wanted %lu).\n", Limit.rlim_max, DesiredLimit)
142   Возвращает false
145 Возвращает true
```

<a id="sym-1590905"></a>

## SetResourceMaxHardLimit

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 153 · function

```
bool SetResourceMaxHardLimit(int Resource)
```

AST · строки 153–163

```
155 Объявляет — rlimit Limit;
156 Если (getrlimit(Resource, &Limit) != 0)
158   Вызывает fprintf(stderr, "getrlimit() failed with error %d (%s)\n", errno, strerror(errno))
159   Возвращает false
162 Возвращает SetResourceLimit(Resource, Limit.rlim_max, true)
```

<a id="sym-1590906"></a>

## IncreasePerProcessLimits

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 171 · function

```
bool IncreasePerProcessLimits()
```

AST · строки 171–240

```
174 Объявляет — int32 FileHandlesToReserve = -1;
175 Если (FParse::Value(*GSavedCommandLine, TEXT("numopenfiles="), FileHandlesToReserve) && FileHandlesToReserve > 0)
177   Если (!UE_BUILD_SHIPPING)
179     Вызывает printf("Increasing per-process limit of open file handles to %d\n", FileHandlesToReserve)
182   Если (!SetResourceLimit(RLIMIT_NOFILE, FileHandlesToReserve, true))
184     Вызывает fprintf(stderr, "Could not adjust number of file handles, consider changing \"nofile\" in /etc/security/limits.conf and relogin.\nerror(%d): %s\n", errno, strerror(errno))
185     Возвращает false
188 Иначе
191   Вызывает SetResourceMaxHardLimit(RLIMIT_NOFILE)
200 Объявляет — bool bFailIfUnableToChange = false;
201 Объявляет — bool bDisableCore = (UE_BUILD_SHIPPING != 0);
202 Если (FParse::Param(*GSavedCommandLine, TEXT("nocore")))
204   Записывает в bDisableCore значение true
205   Записывает в bFailIfUnableToChange значение true
207 Если (FParse::Param(*GSavedCommandLine, TEXT("core")))
209   Записывает в bDisableCore значение false
210   Записывает в bFailIfUnableToChange значение true
213 Если (bDisableCore)
215   Вызывает printf("Disabling core dumps.\n")
216   Если (!SetResourceLimit(RLIMIT_CORE, 0, false) && bFailIfUnableToChange)
218     Вызывает fprintf(stderr, "Could not set core file size to 0, error(%d): %s\n", errno, strerror(errno))
219     Возвращает false
222 Иначе
224   Вызывает printf("Increasing per-process limit of core file size to infinity.\n")
225   Если (!SetResourceLimit(RLIMIT_CORE, RLIM_INFINITY, true) && bFailIfUnableToChange)
227     Вызывает fprintf(stderr, "Could not adjust core file size, consider changing \"core\" in /etc/security/limits.conf and relogin.\nerror(%d): %s\n", errno, strerror(errno))
228     Вызывает fprintf(stderr, "Alternatively, pass -nocore if you are unable or unwilling to do that.\n")
229     Возвращает false
233 Если (WITH_PROCESS_PRIORITY_CONTROL)
235   Вызывает printf("Increasing per-process limit for scheduling priority.\n")
236   Вызывает SetResourceMaxHardLimit(RLIMIT_NICE)
239 Возвращает true
```

<a id="sym-1590907"></a>

## CommonUnixMain

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 242 · function

```
int CommonUnixMain(int argc,char * argv[],int (* RealMain)(const TCHAR * CommandLine),void (* AppExitCallback)())
```

AST с фрагментами · строки 242–361

```
244 Объявляет — FString EarlyInitCommandLine;
245 Вызывает FPlatformApplicationMisc::EarlyUnixInitialization(EarlyInitCommandLine)
246 Обновляет GSavedCommandLine операцией += с EarlyInitCommandLine
248 Вызывает FPlatformMisc::SetGracefulTerminationHandler()
250 Если (UE_BUILD_SHIPPING)
253   Вызывает printf("%s %d %d\n", StringCast<ANSICHAR>(*FEngineVersion::Current().ToString()).Get(), GPackageFileUEVersion.ToValue(), GPackageFileLicenseeUEVersion)
256 Объявляет — int ErrorLevel = 0;
258 Если (setenv("LC_NUMERIC", "en_US", 1) != 0)
260   Объявляет — int ErrNo = errno;
261   Вызывает fprintf(stderr, "Unable to setenv(LC_NUMERIC): errno=%d (%s)", ErrNo, strerror(ErrNo))
264 Цикл — for (int32 Option = 1; Option < argc; Option++)
266   Обновляет GSavedCommandLine операцией += с TEXT(" ")
268   Объявляет — FString Temp = UTF8_TO_TCHAR(argv[Option]);
269   Если (Temp.Contains(TEXT(" ")))
271     Объявляет — int32 Quote = 0;
272     Если (Temp.StartsWith(TEXT("-")))
274       Объявляет — int32 Separator;
275       Если (Temp.FindChar('=', Separator))
277         Записывает в Quote значение Separator + 1
280     Записывает в Temp значение Temp.Left(Quote) + TEXT("\"") + Temp.Mid(Quote) + TEXT("\"")
282   Обновляет GSavedCommandLine операцией += с Temp
285 Если (!UE_BUILD_SHIPPING)
287   Записывает в GAlwaysReportCrash значение true
288   Если ( FParse::Param( *GSavedCommandLine,TEXT("nocrashreports") ) || FParse::Param( *GSavedCommandLine,TEXT("no-crashreports") ) )
290     Записывает в GAlwaysReportCrash значение false
294 Если (FPlatformApplicationMisc::ShouldIncreaseProcessLimits() && !IncreasePerProcessLimits())
296   Вызывает fprintf(stderr, "Could not set desired per-process limits, consider changing system limits.\n")
297   Записывает в ErrorLevel значение 1
299 Иначе
301   Ветка препроцессора — #if UE_BUILD_DEBUG
302     Если ( true && !GAlwaysReportCrash )
304       Если ( FPlatformMisc::IsDebuggerPresent() && !GAlwaysReportCrash )
309         Записывает в ErrorLevel значение RealMain( *GSavedCommandLine )
311       Иначе
313         Ветка препроцессора — #if !UE_BUILD_SHIPPING && WITH_ENGINE
314           Объявляет — bool bReadCommandsFromStdin = FParse::Param(*GSavedCommandLine, TEXT("cmdstdin"));
315           Если (bReadCommandsFromStdin)
317             Записывает в UnixStdinTerminal::CurrentTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&UnixStdinTerminal::Tick), 1.0f)
321         Вызывает FPlatformMisc::SetCrashHandler(CommonUnixCrashHandler)
322         Записывает в GIsGuarded значение 1
324         Записывает в ErrorLevel значение RealMain( *GSavedCommandLine )
325         Записывает в GIsGuarded значение 0
327         Ветка препроцессора — #if !UE_BUILD_SHIPPING && WITH_ENGINE
328           Если (bReadCommandsFromStdin)
330             Вызывает FTSTicker::RemoveTicker(UnixStdinTerminal::CurrentTicker)
337 Если (AppExitCallback)
346   Вызывает AppExitCallback()
350 Объявляет — uint8 OverriddenErrorLevel = 0;
351 Если (FPlatformMisc::HasOverriddenReturnCode(&OverriddenErrorLevel))
353   Записывает в ErrorLevel значение OverriddenErrorLevel
356 Если (ErrorLevel)
358   Вызывает printf("Exiting abnormally (error code: %d)\n", ErrorLevel)
360 Возвращает ErrorLevel
```

<a id="sym-1590908"></a>

## FUnixCommonStartupModule::StartupModule

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 367 · function

```
void FUnixCommonStartupModule::StartupModule()
```

Границы Ctags · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-1590909"></a>

## FUnixCommonStartupModule::ShutdownModule

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 368 · function

```
void FUnixCommonStartupModule::ShutdownModule()
```

Границы Ctags · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1590910"></a>

## IMPLEMENT_MODULE

Source/Runtime/Unix/UnixCommonStartup/Private/UnixCommonStartup.cpp, строка 371 · prototype

```
IMPLEMENT_MODULE(FUnixCommonStartupModule,UnixCommonStartup)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1590911"></a>

## CommonUnixMain

Source/Runtime/Unix/UnixCommonStartup/Public/UnixCommonStartup.h, строка 16 · prototype

```
int CommonUnixMain(int argc,char * argv[],int (* RealMain)(const TCHAR * CommandLine),void (* AppExitCallback)()=nullptr)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590907)

Комментарий исходника

```
@brief CommonUnixMain - executes common startup code for Unix programs/engine
@param argc - number of arguments in argv[]
@param argv - array of arguments
@param RealMain - the next main routine to call in chain
@param AppExitCallback - workaround for Launch module that needs to call FEngineLoop::AppExit() at certain point
@return error code to return to the OS
```

<a id="sym-1590912"></a>

## IMPLEMENT_MODULE

Source/Runtime/UnrealGame/Private/UnrealGame.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,UnrealGame)
```

[Одноимённые определения макроса](macros.md#macro-656)

Комментарий исходника

```
Implement the modules
```

<a id="sym-1590913"></a>

## VVM_floatToHalf

Source/Runtime/VectorVM/Private/Platforms/VectorVMPlatformARM.h, строка 11 · function

```
VM_FORCEINLINE void VVM_floatToHalf(void * output,float const * input)
```

AST · строки 11–15

```
13 Объявляет — float16x4_t out0 = vcvt_f16_f32(vld1q_f32(input + 0));
14 Вызывает vst1_s16((int16_t*)((char*)output + 0), out0)
```

<a id="sym-1590914"></a>

## VVMIntRShift

Source/Runtime/VectorVM/Private/Platforms/VectorVMPlatformARM.h, строка 18 · function

```
VM_FORCEINLINE VectorRegister4i VVMIntRShift(VectorRegister4i v0,VectorRegister4i v1)
```

AST · строки 18–22

```
20 Объявляет — VectorRegister4i res = vshlq_u32(v0, vmulq_s32(v1, vdupq_n_s32(-1)));
21 Возвращает res
```

<a id="sym-1590915"></a>

## VVMIntLShift

Source/Runtime/VectorVM/Private/Platforms/VectorVMPlatformARM.h, строка 24 · function

```
VM_FORCEINLINE VectorRegister4i VVMIntLShift(VectorRegister4i v0,VectorRegister4i v1)
```

AST · строки 24–28

```
26 Объявляет — VectorRegister4i res = vshlq_u32(v0, v1);
27 Возвращает res
```

<a id="sym-1590916"></a>

## VVM_floatToHalf

Source/Runtime/VectorVM/Private/Platforms/VectorVMPlatformGeneric.h, строка 11 · function

```
void VVM_floatToHalf(void * output,float const * input)
```

AST с фрагментами · строки 11–59

```
13 Объявляет — static const MS_ALIGN(16) unsigned int mask_sign[4] GCC_ALIGN(16) = { 0x80000000u, 0x80000000u, 0x80000000u, 0x80000000u };
14 Объявляет — static const MS_ALIGN(16) int c_f16max[4] GCC_ALIGN(16) = { (127 + 16) << 23, (127 + 16) << 23, (127 + 16) << 23, (127 + 16) << 23 };
15 Объявляет — static const MS_ALIGN(16) int c_nanbit[4] GCC_ALIGN(16) = { 0x200, 0x200, 0x200, 0x200 };
16 Объявляет — static const MS_ALIGN(16) int c_infty_as_fp16[4] GCC_ALIGN(16) = { 0x7c00, 0x7c00, 0x7c00, 0x7c00 };
17 Объявляет — static const MS_ALIGN(16) int c_min_normal[4] GCC_ALIGN(16) = { (127 - 14) << 23, (127 - 14) << 23, (127 - 14) << 23, (127 - 14) << 23 };
18 Объявляет — static const MS_ALIGN(16) int c_subnorm_magic[4] GCC_ALIGN(16) = { ((127 - 15) + (23 - 10) + 1) << 23, ((127 - 15) + (23 - 10) + 1) << 23, ((127 - 15) + (23 - 10) + 1) << 23, ((127 - 15) + (23 - 10) + 1) << 23 };
19 Объявляет — static const MS_ALIGN(16) int c_normal_bias[4] GCC_ALIGN(16) = { 0xfff - ((127 - 15) << 23), 0xfff - ((127 - 15) << 23), 0xfff - ((127 - 15) << 23), 0xfff - ((127 - 15) << 23) };
22 Объявляет — __m128 f = _mm_loadu_ps(input);
23 Объявляет — __m128 msign = _mm_castsi128_ps(*(VectorRegister4i*)mask_sign);
24 Объявляет — __m128 justsign = _mm_and_ps(msign, f);
25 Объявляет — __m128 absf = _mm_xor_ps(f, justsign);
26 Объявляет — __m128i absf_int = _mm_castps_si128(absf);
27 Объявляет — __m128i f16max = *(VectorRegister4i*)c_f16max;
28 Объявляет — __m128 b_isnan = _mm_cmpunord_ps(absf, absf);
29 Объявляет — __m128i b_isregular = _mm_cmpgt_epi32(f16max, absf_int);
30 Объявляет — __m128i nanbit = _mm_and_si128(_mm_castps_si128(b_isnan), *(VectorRegister4i*)c_nanbit);
31 Объявляет — __m128i inf_or_nan = _mm_or_si128(nanbit, *(VectorRegister4i*)c_infty_as_fp16);
33 Объявляет — __m128i min_normal = *(VectorRegister4i*)c_min_normal;
34 Объявляет — __m128i b_issub = _mm_cmpgt_epi32(min_normal, absf_int);
37 Объявляет — __m128 subnorm1 = _mm_add_ps(absf, _mm_castsi128_ps(*(VectorRegister4i*)c_subnorm_magic));
38 Объявляет — __m128i subnorm2 = _mm_sub_epi32(_mm_castps_si128(subnorm1), *(VectorRegister4i*)c_subnorm_magic);
41 Объявляет — __m128i mantoddbit = _mm_slli_epi32(absf_int, 31 - 13);
42 Объявляет — __m128i mantodd = _mm_srai_epi32(mantoddbit, 31);
44 Объявляет — __m128i round1 = _mm_add_epi32(absf_int, *(VectorRegister4i*)c_normal_bias);
45 Объявляет — __m128i round2 = _mm_sub_epi32(round1, mantodd);
46 Объявляет — __m128i normal = _mm_srli_epi32(round2, 13);
49 Объявляет — __m128i nonspecial = _mm_or_si128(_mm_and_si128(subnorm2, b_issub), _mm_andnot_si128(b_issub, normal));
52 Объявляет — __m128i joined = _mm_or_si128(_mm_and_si128(nonspecial, b_isregular), _mm_andnot_si128(b_isregular, inf_or_nan));
54 Объявляет — __m128i sign_shift = _mm_srai_epi32(_mm_castps_si128(justsign), 16);
55 Объявляет — __m128i res = _mm_or_si128(joined, sign_shift);
57 Записывает в res значение _mm_packs_epi32(res, res)
58 Вызывает _mm_storeu_si64(output, res)
```

<a id="sym-1590917"></a>

## VVMIntRShift

Source/Runtime/VectorVM/Private/Platforms/VectorVMPlatformGeneric.h, строка 61 · function

```
VM_FORCEINLINE VectorRegister4i VVMIntRShift(VectorRegister4i v0,VectorRegister4i v1)
```

AST · строки 61–74

```
63 Объявляет — uint32* v0_4 = (uint32*)&v0;
64 Объявляет — uint32* v1_4 = (uint32*)&v1;
66 Объявляет — FVVM_VUI4 res;
68 Записывает в res.u4[0] значение v0_4[0] >> v1_4[0]
69 Записывает в res.u4[1] значение v0_4[1] >> v1_4[1]
70 Записывает в res.u4[2] значение v0_4[2] >> v1_4[2]
71 Записывает в res.u4[3] значение v0_4[3] >> v1_4[3]
73 Возвращает res.v
```

<a id="sym-1590918"></a>

## VVMIntLShift

Source/Runtime/VectorVM/Private/Platforms/VectorVMPlatformGeneric.h, строка 76 · function

```
VM_FORCEINLINE VectorRegister4i VVMIntLShift(VectorRegister4i v0,VectorRegister4i v1)
```

AST · строки 76–89

```
78 Объявляет — uint32* v0_4 = (uint32*)&v0;
79 Объявляет — uint32* v1_4 = (uint32*)&v1;
81 Объявляет — FVVM_VUI4 res;
83 Записывает в res.u4[0] значение v0_4[0] << v1_4[0]
84 Записывает в res.u4[1] значение v0_4[1] << v1_4[1]
85 Записывает в res.u4[2] значение v0_4[2] << v1_4[2]
86 Записывает в res.u4[3] значение v0_4[3] << v1_4[3]
88 Возвращает res.v
```

<a id="sym-1590919"></a>

## IMPLEMENT_MODULE

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,VectorVM)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1590920"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVectorVM,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1590921"></a>

## VectorVM::GetNumOpCodes

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 21 · function

```
uint8 VectorVM::GetNumOpCodes()
```

AST · строки 21–24

```
23 Возвращает (uint8)EVectorVMOp::NumOpcodes
```

<a id="sym-1590922"></a>

## VectorVM::GetOpName

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 36 · function

```
FString VectorVM::GetOpName(EVectorVMOp Op)
```

AST · строки 36–45

```
38 Если (VVM_OP_NAMES.IsEmpty())
40   Возвращает FString()
43 Объявляет — const int32 OpIndex = static_cast<int32>(Op);
44 Возвращает VVM_OP_NAMES.IsValidIndex(OpIndex) ? VVM_OP_NAMES[OpIndex] : VVM_OP_NAMES[0]
```

<a id="sym-1590923"></a>

## VectorVM::GetOperandLocationName

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 47 · function

```
FString VectorVM::GetOperandLocationName(EVectorVMOperandLocation Location)
```

AST · строки 47–55

```
49 Вызывает check(VectorVMOperandEnum)
51 Объявляет — FString LocStr = VectorVMOperandEnum->GetNameByValue((uint8)Location).ToString();
52 Объявляет — int32 LastIdx = 0;
53 Вызывает LocStr.FindLastChar(TEXT(':'), LastIdx)
54 Возвращает LocStr.RightChop(LastIdx + 1)
```

<a id="sym-1590924"></a>

## VectorVM::CreateSrcOperandMask

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 58 · function

```
uint8 VectorVM::CreateSrcOperandMask(EVectorVMOperandLocation Type0,EVectorVMOperandLocation Type1,EVectorVMOperandLocation Type2)
```

AST · строки 58–69

```
60 Объявляет — constexpr uint8 OP_REGISTER = 0;
61 Объявляет — constexpr uint8 OP0_CONST = (1 << 0);
62 Объявляет — constexpr uint8 OP1_CONST = (1 << 1);
63 Объявляет — constexpr uint8 OP2_CONST = (1 << 2);
65 Возвращает (Type0 == EVectorVMOperandLocation::Constant ? OP0_CONST : OP_REGISTER) | (Type1 == EVectorVMOperandLocation::Constant ? OP1_CONST : OP_REGISTER) | (Type2 == EVectorVMOperandLocation::Constant ? OP2_CONST : OP_REGISTER)
```

<a id="sym-1590925"></a>

## VectorVM::Init

Source/Runtime/VectorVM/Private/VectorVM.cpp, строка 71 · function

```
void VectorVM::Init()
```

AST · строки 71–82

```
73 Объявляет — static bool Inited = false;
74 Если (Inited == false)
76   Ветка препроцессора — #if WITH_EDITOR
77     Записывает в VectorVMOperandEnum значение StaticEnum<EVectorVMOperandLocation>()
80   Записывает в Inited значение true
```

<a id="sym-1590926"></a>

## VectorVM::Bridge::FRuntimeContextData::FRuntimeContextData

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 16 · function

```
VectorVM::Bridge::FRuntimeContextData::FRuntimeContextData(const Runtime::FVectorVMRuntimeContext & Context)
```

AST · строки 16–33

```
17 Инициализирует — : NumBytecodeBytes(Context.NumBytecodeBytes) , MaxOutputDataSet(Context.MaxOutputDataSet) , NumConstsAlloced(Context.NumConstsAlloced) , NumTempRegisters(Context.NumTempRegisters) , NumConstsRemapped(Context.NumConstsRemapped) , NumInputsRemapped(Context.NumInputsRemapped) , NumNoAdvanceInputs(Context.NumNoAdvanceInputs) , NumInputDataSets(Context.NumInputDataSets) , NumOutputsRemapped(Context.NumOutputsRemapped) , NumOutputInstructions(Context.NumOutputInstructions) , NumExtFns(Context.NumExtFns) , MaxExtFnRegisters(Context.MaxExtFnRegisters) , NumDummyRegsReq(Context.NumDummyRegsReq) , MaxExtFnUsed(Context.MaxExtFnUsed) , Flags(Context.Flags) , HashId(Context.HashId)
33 Пустое тело функции.
```

<a id="sym-1590927"></a>

## VectorVM::Bridge::FRuntimeContextData::FRuntimeContextData

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 35 · function

```
VectorVM::Bridge::FRuntimeContextData::FRuntimeContextData(TConstArrayView<uint8> ContextData)
```

AST · строки 35–39

```
37 Объявляет — FMemoryReaderView Ar(ContextData);
38 Операция — Ar << *this
```

<a id="sym-1590928"></a>

## VectorVM::Bridge::FRuntimeContextData::CopyToContext

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 41 · function

```
void VectorVM::Bridge::FRuntimeContextData::CopyToContext(Runtime::FVectorVMRuntimeContext & Context) const
```

AST · строки 41–59

```
43 Записывает в Context.NumBytecodeBytes значение NumBytecodeBytes
44 Записывает в Context.MaxOutputDataSet значение MaxOutputDataSet
45 Записывает в Context.NumConstsAlloced значение NumConstsAlloced
46 Записывает в Context.NumTempRegisters значение NumTempRegisters
47 Записывает в Context.NumConstsRemapped значение NumConstsRemapped
48 Записывает в Context.NumInputsRemapped значение NumInputsRemapped
49 Записывает в Context.NumNoAdvanceInputs значение NumNoAdvanceInputs
50 Записывает в Context.NumInputDataSets значение NumInputDataSets
51 Записывает в Context.NumOutputsRemapped значение NumOutputsRemapped
52 Записывает в Context.NumOutputInstructions значение NumOutputInstructions
53 Записывает в Context.NumExtFns значение NumExtFns
54 Записывает в Context.MaxExtFnRegisters значение MaxExtFnRegisters
55 Записывает в Context.NumDummyRegsReq значение NumDummyRegsReq
56 Записывает в Context.MaxExtFnUsed значение MaxExtFnUsed
57 Записывает в Context.Flags значение Flags
58 Записывает в Context.HashId значение HashId
```

<a id="sym-1590929"></a>

## VectorVM::Bridge::operator <<

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 81 · function

```
FArchive & VectorVM::Bridge::operator <<(FArchive & Ar,FRuntimeContextData & ContextInfo)
```

Границы Ctags · строки 81–101

```
83 Операция — Ar << ContextInfo.NumBytecodeBytes
84 Операция — Ar << ContextInfo.MaxOutputDataSet
85 Операция — Ar << ContextInfo.NumConstsAlloced
86 Операция — Ar << ContextInfo.NumTempRegisters
87 Операция — Ar << ContextInfo.NumConstsRemapped
88 Операция — Ar << ContextInfo.NumInputsRemapped
89 Операция — Ar << ContextInfo.NumNoAdvanceInputs
90 Операция — Ar << ContextInfo.NumInputDataSets
91 Операция — Ar << ContextInfo.NumOutputsRemapped
92 Операция — Ar << ContextInfo.NumOutputInstructions
93 Операция — Ar << ContextInfo.NumExtFns
94 Операция — Ar << ContextInfo.MaxExtFnRegisters
95 Операция — Ar << ContextInfo.NumDummyRegsReq
96 Операция — Ar << ContextInfo.MaxExtFnUsed
97 Операция — Ar << ContextInfo.Flags
98 Операция — Ar << ContextInfo.HashId
100 Возвращает Ar
```

<a id="sym-1590930"></a>

## VectorVM::Bridge::FContextInfoLayout::FContextInfoLayout

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 105 · function

```
VectorVM::Bridge::FContextInfoLayout::FContextInfoLayout(const FRuntimeContextData & Context)
```

AST · строки 105–126

```
106 Инициализирует — : PropertySize(sizeof(Context)) , BytecodeSize(Context.NumBytecodeBytes) , ConstRemapSize(Context.NumConstsRemapped * sizeof(uint16)) , InputRemapSize(Context.NumInputsRemapped * sizeof(uint16)) , InputDataSetOffsetsSize(Context.NumInputDataSets * 8 * sizeof(uint16)) , OutputRemapDataSetIdxSize(Context.NumOutputsRemapped * sizeof(uint8)) , OutputRemapDataTypeSize(Context.NumOutputsRemapped * sizeof(uint16)) , OutputRemapDstSize(Context.NumOutputsRemapped * sizeof(uint16)) , ExtFnSize(Context.NumExtFns * sizeof(FVectorVMExtFunctionData)) , PropertyOffset(0) , BytecodeOffset(Align(PropertyOffset + PropertySize, 16)) , ConstRemapOffset(Align(BytecodeOffset + BytecodeSize, 16)) , InputRemapOffset(Align(ConstRemapOffset + ConstRemapSize, 16)) , InputDataSetOffsetsOffset(Align(InputRemapOffset + InputRemapSize, 16)) , OutputRemapDataSetIdxOffset(Align(InputDataSetOffsetsOffset + InputDataSetOffsetsSize, 16)) , OutputRemapDataTypeOffset(Align(OutputRemapDataSetIdxOffset + OutputRemapDataSetIdxSize, 16)) , OutputRemapDstOffset(Align(OutputRemapDataTypeOffset + OutputRemapDataTypeSize, 16)) , ExtFnOffset(Align(OutputRemapDstOffset + OutputRemapDstSize, 16)) , TotalSize(Align(ExtFnOffset + ExtFnSize, 16))
125 Пустое тело функции.
```

<a id="sym-1590931"></a>

## VectorVM::Bridge::FreezeOptimizerContext

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 151 · function

```
void VectorVM::Bridge::FreezeOptimizerContext(const Optimizer::FVectorVMOptimizerContext & Context,TArray<uint8> & ContextData)
```

AST · строки 151–178

```
153 Объявляет — FRuntimeContextData RuntimeData(Context);
154 Объявляет — FContextInfoLayout Layout(RuntimeData);
156 Вызывает ContextData.SetNumZeroed(Layout.TotalSize)
157 Объявляет — uint8* BufferData = ContextData.GetData();
159 Объявляет — FMemoryWriter Ar(ContextData);
160 Операция — Ar << RuntimeData
162 Вызывает FMemory::Memcpy(BufferData + Layout.BytecodeOffset, Context.OutputBytecode, Layout.BytecodeSize)
163 Вызывает FMemory::Memcpy(BufferData + Layout.ConstRemapOffset, Context.ConstRemap[1], Layout.ConstRemapSize)
164 Вызывает FMemory::Memcpy(BufferData + Layout.InputRemapOffset, Context.InputRemapTable, Layout.InputRemapSize)
165 Вызывает FMemory::Memcpy(BufferData + Layout.InputDataSetOffsetsOffset, Context.InputDataSetOffsets, Layout.InputDataSetOffsetsSize)
166 Вызывает FMemory::Memcpy(BufferData + Layout.OutputRemapDataSetIdxOffset, Context.OutputRemapDataSetIdx, Layout.OutputRemapDataSetIdxSize)
167 Вызывает FMemory::Memcpy(BufferData + Layout.OutputRemapDataTypeOffset, Context.OutputRemapDataType, Layout.OutputRemapDataTypeSize)
168 Вызывает FMemory::Memcpy(BufferData + Layout.OutputRemapDstOffset, Context.OutputRemapDst, Layout.OutputRemapDstSize)
169 Вызывает FMemory::Memcpy(BufferData + Layout.ExtFnOffset, Context.ExtFnTable, Layout.ExtFnSize)
172 Объявляет — FVectorVMExtFunctionData* ExtFunctionTable = reinterpret_cast<FVectorVMExtFunctionData*>(BufferData + Layout.ExtFnOffset);
173 Цикл — for (uint32 ExtFunctionIt = 0; ExtFunctionIt < Context.NumExtFns; ++ExtFunctionIt)
175   Записывает в ExtFunctionTable[ExtFunctionIt].Function значение nullptr
```

<a id="sym-1590932"></a>

## VectorVM::Bridge::ThawRuntimeContext

Source/Runtime/VectorVM/Private/VectorVMBridge.cpp, строка 181 · function

```
void VectorVM::Bridge::ThawRuntimeContext(TConstArrayView<uint8> ContextData,Runtime::FVectorVMRuntimeContext & Context)
```

AST · строки 181–199

```
183 Вызывает FMemory::Memzero(Context)
185 Объявляет — FRuntimeContextData RuntimeData(ContextData);
187 Объявляет — FContextInfoLayout Layout(RuntimeData);
189 Вызывает RuntimeData.CopyToContext(Context)
190 Объявляет — const uint8* BufferData = ContextData.GetData();
191 Записывает в Context.OutputBytecode значение const_cast<uint8*>(reinterpret_cast<const uint8*>(BufferData + Layout.BytecodeOffset))
192 Записывает в Context.ConstRemap[1] значение const_cast<uint16*>(reinterpret_cast<const uint16*>(BufferData + Layout.ConstRemapOffset))
193 Записывает в Context.InputRemapTable значение const_cast<uint16*>(reinterpret_cast<const uint16*>(BufferData + Layout.InputRemapOffset))
194 Записывает в Context.InputDataSetOffsets значение const_cast<uint16*>(reinterpret_cast<const uint16*>(BufferData + Layout.InputDataSetOffsetsOffset))
195 Записывает в Context.OutputRemapDataSetIdx значение const_cast<uint8*>(reinterpret_cast<const uint8*>(BufferData + Layout.OutputRemapDataSetIdxOffset))
196 Записывает в Context.OutputRemapDataType значение const_cast<uint16*>(reinterpret_cast<const uint16*>(BufferData + Layout.OutputRemapDataTypeOffset))
197 Записывает в Context.OutputRemapDst значение const_cast<uint16*>(reinterpret_cast<const uint16*>(BufferData + Layout.OutputRemapDstOffset))
198 Записывает в Context.ExtFnTable значение const_cast<FVectorVMExtFunctionData*>(reinterpret_cast<const FVectorVMExtFunctionData*>(BufferData + Layout.ExtFnOffset))
```

<a id="sym-1590933"></a>

## VectorVM::Optimizer::FVectorVMOptimizerContext::~FVectorVMOptimizerContext

Source/Runtime/VectorVM/Private/VectorVMEditor.h, строка 127 · prototype

```
VectorVM::Optimizer::FVectorVMOptimizerContext::~FVectorVMOptimizerContext()
```

[Разбор связанной реализации](symbols-1591.md#sym-1590961)

<a id="sym-1590934"></a>

## VectorVM::Optimizer::VVMDefaultRealloc

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 14 · function

```
void * VectorVM::Optimizer::VVMDefaultRealloc(void * Ptr,size_t NumBytes,const char * Filename,int LineNumber)
```

Возвращает результат FMemory::Realloc с аргументами Ptr, NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FMemory::Realloc(Ptr, NumBytes)
```

<a id="sym-1590935"></a>

## VectorVM::Optimizer::VVMDefaultFree

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 19 · function

```
void VectorVM::Optimizer::VVMDefaultFree(void * Ptr,const char * Filename,int LineNumber)
```

Возвращает результат FMemory::Free с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FMemory::Free(Ptr)
```

<a id="sym-1590936"></a>

## VectorVM::Optimizer::VVMDefaultRealloc

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 26 · prototype

```
void * VectorVM::Optimizer::VVMDefaultRealloc(void * Ptr,size_t NumBytes,const char * Filename,int LineNumber)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590934)

<a id="sym-1590937"></a>

## VectorVM::Optimizer::VVMDefaultFree

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 27 · prototype

```
void VectorVM::Optimizer::VVMDefaultFree(void * Ptr,const char * Filename,int LineNumber)
```

[Разбор связанной реализации](symbols-1591.md#sym-1590935)

<a id="sym-1590938"></a>

## VectorVM::Optimizer::VVMIOReg::SortOutputReg_Fn

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 37 · function

```
int VectorVM::Optimizer::VVMIOReg::SortOutputReg_Fn(const void * a,const void * b)
```

AST · строки 37–56

```
39 Объявляет — VVMIOReg *R0 = (VVMIOReg *)a;
40 Объявляет — VVMIOReg *R1 = (VVMIOReg *)b;
43 Объявляет — uint32 OutputType0 = (uint32)R0->OutputIns->OpCode - (uint32)EVectorVMOp::outputdata_float;
44 Объявляет — uint32 OutputType1 = (uint32)R1->OutputIns->OpCode - (uint32)EVectorVMOp::outputdata_float;
46 Вызывает check(R0->OutputIns->Output.DataSetIdx < 255)
47 Вызывает check(R1->OutputIns->Output.DataSetIdx < 255)
48 Вызывает check(OutputType0 < 16)
49 Вызывает check(OutputType1 < 16)
51 Объявляет — uint32 V0 = ((uint32)R0->OutputIns->Output.DataSetIdx << 24) | (OutputType0 << 20) | ((uint32)R0->OutputIns->Output.SerialIdx);
52 Объявляет — uint32 V1 = ((uint32)R1->OutputIns->Output.DataSetIdx << 24) | (OutputType1 << 20) | ((uint32)R1->OutputIns->Output.SerialIdx);
53 Вызывает check(V0 < (1 << 30))
54 Вызывает check(V1 < (1 << 30))
55 Возвращает (int)V0 - (int)V1
```

<a id="sym-1590939"></a>

## VectorVM::Optimizer::VVMIOReg::SortInputReg_Fn

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 57 · function

```
int VectorVM::Optimizer::VVMIOReg::SortInputReg_Fn(const void * a,const void * b)
```

AST · строки 57–75

```
59 Объявляет — VVMIOReg *R0 = (VVMIOReg *)a;
60 Объявляет — VVMIOReg *R1 = (VVMIOReg *)b;
62 Объявляет — uint32 InputType0 = (uint32)R0->InputIns->OpCode - (uint32)EVectorVMOp::inputdata_float;
63 Объявляет — uint32 InputType1 = (uint32)R1->InputIns->OpCode - (uint32)EVectorVMOp::inputdata_float;
65 Вызывает check(R0->InputIns->Input.DataSetIdx < 255)
66 Вызывает check(R1->InputIns->Input.DataSetIdx < 255)
67 Вызывает check(InputType0 < 16)
68 Вызывает check(InputType1 < 16)
70 Объявляет — uint32 V0 = ((uint32)R0->InputIns->Input.DataSetIdx << 24) | (InputType0 << 20) | ((uint32)R0->InputIns->Input.InputIdx);
71 Объявляет — uint32 V1 = ((uint32)R1->InputIns->Input.DataSetIdx << 24) | (InputType1 << 20) | ((uint32)R1->InputIns->Input.InputIdx);
72 Вызывает check(V0 < (1 << 30))
73 Вызывает check(V1 < (1 << 30))
74 Возвращает (int)V0 - (int)V1
```

<a id="sym-1590940"></a>

## VectorVM::Optimizer::VectorVMFreeOptimizerIntermediateData

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 79 · function

```
void VectorVM::Optimizer::VectorVMFreeOptimizerIntermediateData(FVectorVMOptimizerContext * OptContext)
```

AST · строки 79–96

```
81 Если (OptContext->Init.FreeFn)
83   Вызывает OptContext->Init.FreeFn(OptContext->Intermediate.Instructions , __FILE__, __LINE__)
84   Вызывает OptContext->Init.FreeFn(OptContext->Intermediate.RegisterUsageType , __FILE__, __LINE__)
85   Вызывает OptContext->Init.FreeFn(OptContext->Intermediate.RegisterUsageBuffer , __FILE__, __LINE__)
86   Вызывает OptContext->Init.FreeFn(OptContext->Intermediate.SSARegisterUsageBuffer , __FILE__, __LINE__)
87   Вызывает FMemory::Memset(&OptContext->Intermediate, 0, sizeof(OptContext->Intermediate))
89 Иначе
91   Вызывает check(OptContext->Intermediate.Instructions == nullptr)
92   Вызывает check(OptContext->Intermediate.RegisterUsageType == nullptr)
93   Вызывает check(OptContext->Intermediate.RegisterUsageBuffer == nullptr)
94   Вызывает check(OptContext->Intermediate.SSARegisterUsageBuffer == nullptr)
```

<a id="sym-1590941"></a>

## VectorVM::Optimizer::GenerateConstantTableString

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 98 · function

```
void VectorVM::Optimizer::GenerateConstantTableString(const FVectorVMOptimizerContext & Context,FString & OpsConstantTable)
```

AST · строки 98–105

```
99 Пустое тело функции.
```

<a id="sym-1590942"></a>

## VectorVM::Optimizer::GenerateInstructionString

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 110 · function

```
bool VectorVM::Optimizer::GenerateInstructionString(const FVectorVMOptimizerContext & Context,uint32 InstrIndex,FString & InstructionString)
```

AST · строки 110–218

```
112 Объявляет — const FVectorVMOptimizeInstruction& Instruction = Context.Intermediate.Instructions[InstrIndex];
114 Объявляет — TStringBuilder<128> OpName;
115 Объявляет — TStringBuilder<256> InstString;
117 Ветка препроцессора — #if WITH_EDITOR
118   Операция — OpName << VectorVM::GetOpName(Instruction.OpCode)
119   Ветка препроцессора — #else
120     Операция — OpName << TEXT("__OP__") << (int32)Instruction.OpCode
123 Объявляет — auto WriteRegisterList = [&](int32 RegOffset, int32 Count, FStringBuilderBase& StringBuilder) -> void { for (int32 RegIt = 0; RegIt < Count; ++RegIt) { if (RegIt) { StringBuilder << TEXT(", "); } switch (Context.Intermediate.RegisterUsageType[RegOffset + RegIt]) { case VVM_RT_TEMPREG: StringBuilder << TEXT("R"); break; case VVM_RT_CONST: StringBuilder << TEXT("C"); break; case VVM_RT_INPUT: StringBuilder << TEXT("I"); break; case VVM_RT_OUTPUT: StringBuilder << TEXT("O"); break; } StringBuilder << TEXT("["); StringBuilder << Context.Intermediate.RegisterUsageBuffer[RegOffset + RegIt]; StringBuilder << TEXT("]"); } };
145 Выбор ветви — switch (Instruction.OpCat)
147   Ветка EVectorVMOpCategory::Input
149     Вызывает check(Instruction.NumOutputRegisters == 1)
150     Вызывает WriteRegisterList(Instruction.RegPtrOffset + Instruction.NumInputRegisters, 1, InstString)
151     Операция — InstString << TEXT(" = ")
152     Операция — InstString << OpName
153     Операция — InstString << TEXT("(")
154     Операция — InstString << TEXT(")")
155     Выходит из ближайшего цикла или switch — break;
157   Ветка EVectorVMOpCategory::Output
159     Операция — InstString << OpName
160     Операция — InstString << TEXT("(")
161     Операция — InstString << Instruction.Output.DataSetIdx
162     Операция — InstString << TEXT(", ")
163     Операция — InstString << Instruction.Output.DstRegIdx
164     Операция — InstString << TEXT(", ")
165     Вызывает WriteRegisterList(Instruction.RegPtrOffset, Instruction.NumInputRegisters, InstString)
166     Операция — InstString << TEXT(")")
167     Выходит из ближайшего цикла или switch — break;
169   Ветка EVectorVMOpCategory::Op
171     Вызывает check(Instruction.NumOutputRegisters == 1)
172     Вызывает WriteRegisterList(Instruction.RegPtrOffset + Instruction.NumInputRegisters, 1, InstString)
173     Операция — InstString << TEXT(" = ")
174     Ветка препроцессора — #if WITH_EDITOR
175       Операция — InstString << VectorVM::GetOpName(Instruction.OpCode)
176       Ветка препроцессора — #else
177         Операция — InstString << TEXT("__OP__") << (int32) Instruction.OpCode
179     Операция — InstString << TEXT("(")
180     Вызывает WriteRegisterList(Instruction.RegPtrOffset, Instruction.NumInputRegisters, InstString)
181     Операция — InstString << TEXT(")")
182     Выходит из ближайшего цикла или switch — break;
184   Ветка EVectorVMOpCategory::ExtFnCall
186     Операция — InstString << OpName
187     Операция — InstString << TEXT("(")
188     Вызывает WriteRegisterList(Instruction.RegPtrOffset, Instruction.NumInputRegisters, InstString)
189     Вызывает WriteRegisterList(Instruction.RegPtrOffset + Instruction.NumInputRegisters, Instruction.NumOutputRegisters, InstString)
190     Операция — InstString << TEXT(")")
191     Выходит из ближайшего цикла или switch — break;
193   Ветка EVectorVMOpCategory::IndexGen
195     Вызывает check(Instruction.NumOutputRegisters == 1)
196     Вызывает WriteRegisterList(Instruction.RegPtrOffset + Instruction.NumInputRegisters, 1, InstString)
197     Операция — InstString << TEXT(" = ")
198     Операция — InstString << OpName
199     Операция — InstString << TEXT("(")
200     Вызывает WriteRegisterList(Instruction.RegPtrOffset, Instruction.NumInputRegisters, InstString)
201     Операция — InstString << TEXT(")")
202     Выходит из ближайшего цикла или switch — break;
204   Ветка EVectorVMOpCategory::RWBuffer
205   Ветка EVectorVMOpCategory::Stat
206   Ветка EVectorVMOpCategory::Other
208     Операция — InstString << OpName
209     Операция — InstString << TEXT("(")
210     Вызывает WriteRegisterList(Instruction.RegPtrOffset, Instruction.NumInputRegisters, InstString)
211     Операция — InstString << TEXT(")")
212     Выходит из ближайшего цикла или switch — break;
215 Записывает в InstructionString значение InstString.ToString()
217 Возвращает Instruction.InsMergedIdx == INDEX_NONE
```

<a id="sym-1590943"></a>

## VectorVM::Optimizer::GenerateInstructionString::__anone7e105110202

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 124 · function

```
void VectorVM::Optimizer::GenerateInstructionString::__anone7e105110202(int32 RegOffset, int32 Count, FStringBuilderBase& StringBuilder)
```

Лямбда AST · строки 124–143

```
123 Захват лямбды — [&]
125 Цикл — for (int32 RegIt = 0; RegIt < Count; ++RegIt)
127   Если (RegIt)
129     Операция — StringBuilder << TEXT(", ")
131   Выбор ветви — switch (Context.Intermediate.RegisterUsageType[RegOffset + RegIt])
133     Ветка VVM_RT_TEMPREG
133       Операция — StringBuilder << TEXT("R")
133       Выходит из ближайшего цикла или switch — break;
134     Ветка VVM_RT_CONST
134       Операция — StringBuilder << TEXT("C")
134       Выходит из ближайшего цикла или switch — break;
135     Ветка VVM_RT_INPUT
135       Операция — StringBuilder << TEXT("I")
135       Выходит из ближайшего цикла или switch — break;
136     Ветка VVM_RT_OUTPUT
136       Операция — StringBuilder << TEXT("O")
136       Выходит из ближайшего цикла или switch — break;
139   Операция — StringBuilder << TEXT("[")
140   Операция — StringBuilder << Context.Intermediate.RegisterUsageBuffer[RegOffset + RegIt]
141   Операция — StringBuilder << TEXT("]")
```

<a id="sym-1590944"></a>

## VectorVM::Optimizer::GenerateHumanReadableScript

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 220 · function

```
void VectorVM::Optimizer::GenerateHumanReadableScript(const FVectorVMOptimizerContext & Context,FString & VMScript)
```

AST · строки 220–253

```
222 Объявляет — FString OpsConstantTable;
223 Вызывает GenerateConstantTableString(Context, OpsConstantTable)
225 Обновляет VMScript операцией += с TEXT("\n-------------------------------\n")
226 Обновляет VMScript операцией += с TEXT("Summary\n")
227 Обновляет VMScript операцией += с TEXT("-------------------------------\n")
228 Обновляет VMScript операцией += с FString::Printf(TEXT("Num Byte Code Ops: %d\n"), Context.Intermediate.NumInstructions)
229 Обновляет VMScript операцией += с FString::Printf(TEXT("Num Constants: %d\n"), Context.NumConstsRemapped)
232 Обновляет VMScript операцией += с TEXT("\n-------------------------------\n")
233 Обновляет VMScript операцией += с TEXT("Constant Table\n")
234 Обновляет VMScript операцией += с TEXT("-------------------------------\n")
235 Обновляет VMScript операцией += с OpsConstantTable
237 Обновляет VMScript операцией += с TEXT("-------------------------------\n")
238 Обновляет VMScript операцией += с FString::Printf(TEXT("Byte Code (%d Ops)\n"), Context.Intermediate.NumInstructions)
239 Обновляет VMScript операцией += с TEXT("-------------------------------\n")
242 Цикл — for (uint32 op_idx = 0; op_idx < Context.Intermediate.NumInstructions; ++op_idx)
244   Объявляет — FString InstructionString;
245   Если (GenerateInstructionString(Context, op_idx, InstructionString))
247     Обновляет VMScript операцией += с FString::Printf(TEXT("%d\t| "), op_idx) + InstructionString
248     Обновляет VMScript операцией += с TEXT(";\n")
252 Обновляет VMScript операцией += с TEXT("-------------------------------\n")
```

<a id="sym-1590945"></a>

## VectorVM::Optimizer::FreeVectorVMOptimizeContext

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 255 · function

```
void VectorVM::Optimizer::FreeVectorVMOptimizeContext(FVectorVMOptimizerContext * OptContext)
```

AST · строки 255–304

```
258 Объявляет — VectorVMReallocFn* ReallocFn = OptContext->Init.ReallocFn;
259 Объявляет — VectorVMFreeFn* FreeFn = OptContext->Init.FreeFn;
260 Объявляет — const char * ScriptName = OptContext->Init.ScriptName;
262 Объявляет — uint32 ErrorFlags = OptContext->Error.Flags;
263 Объявляет — uint32 ErrorLine = OptContext->Error.Line;
264 Объявляет — VectorVMOptimizerErrorCallback* ErrorCallbackFn = OptContext->Error.CallbackFn;
266 Объявляет — uint64 HashId = OptContext->HashId;
268 Если (FreeFn)
270   Вызывает FreeFn(OptContext->OutputBytecode , __FILE__, __LINE__)
271   Вызывает FreeFn(OptContext->ConstRemap[0] , __FILE__, __LINE__)
272   Вызывает FreeFn(OptContext->ConstRemap[1] , __FILE__, __LINE__)
273   Вызывает FreeFn(OptContext->InputRemapTable , __FILE__, __LINE__)
274   Вызывает FreeFn(OptContext->InputDataSetOffsets , __FILE__, __LINE__)
275   Вызывает FreeFn(OptContext->OutputRemapDataSetIdx , __FILE__, __LINE__)
276   Вызывает FreeFn(OptContext->OutputRemapDataType , __FILE__, __LINE__)
277   Вызывает FreeFn(OptContext->OutputRemapDst , __FILE__, __LINE__)
278   Вызывает FreeFn(OptContext->ExtFnTable , __FILE__, __LINE__)
280 Иначе
282   Вызывает check(OptContext->OutputBytecode == nullptr)
283   Вызывает check(OptContext->ConstRemap[0] == nullptr)
284   Вызывает check(OptContext->ConstRemap[1] == nullptr)
285   Вызывает check(OptContext->InputRemapTable == nullptr)
286   Вызывает check(OptContext->InputDataSetOffsets == nullptr)
287   Вызывает check(OptContext->OutputRemapDataSetIdx == nullptr)
288   Вызывает check(OptContext->OutputRemapDataType == nullptr)
289   Вызывает check(OptContext->OutputRemapDst == nullptr)
290   Вызывает check(OptContext->ExtFnTable == nullptr)
292 Вызывает VectorVMFreeOptimizerIntermediateData(OptContext)
293 Вызывает FMemory::Memset(OptContext, 0, sizeof(FVectorVMOptimizerContext))
295 Записывает в OptContext->Init.ReallocFn значение ReallocFn
296 Записывает в OptContext->Init.FreeFn значение FreeFn
297 Записывает в OptContext->Init.ScriptName значение ScriptName
299 Записывает в OptContext->Error.Flags значение ErrorFlags
300 Записывает в OptContext->Error.Line значение ErrorLine
301 Записывает в OptContext->Error.CallbackFn значение ErrorCallbackFn
303 Записывает в OptContext->HashId значение HashId
```

<a id="sym-1590946"></a>

## VectorVM::Optimizer::VectorVMOptimizerSetError_

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 306 · function

```
uint32 VectorVM::Optimizer::VectorVMOptimizerSetError_(FVectorVMOptimizerContext * OptContext,uint32 Flags,uint32 LineNum)
```

AST · строки 306–323

```
308 Записывает в OptContext->Error.Line значение LineNum
309 Если (OptContext->Error.CallbackFn)
311   Записывает в OptContext->Error.Flags значение OptContext->Error.CallbackFn(OptContext, OptContext->Error.Flags | Flags)
313 Иначе
315   Обновляет OptContext->Error.Flags операцией |= с Flags
317 Если (OptContext->Error.Flags & VVMOptErr_Fatal)
319   Вызывает check(false)
320   Вызывает FreeVectorVMOptimizeContext(OptContext)
322 Возвращает OptContext->Error.Flags
```

<a id="sym-1590947"></a>

## VectorVM::Optimizer::VectorVMOptimizeRemapConst

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 327 · function

```
uint16 VectorVM::Optimizer::VectorVMOptimizeRemapConst(FVectorVMOptimizerContext * OptContext,uint16 ConstIdx)
```

AST · строки 327–367

```
329 Вызывает check((ConstIdx & 3) == 0)
330 Обновляет ConstIdx операцией >>= с 2
331 Если (ConstIdx >= OptContext->NumConstsAlloced)
333   Объявляет — uint16 NumConstsToAlloc = (ConstIdx + 1 + 511) & ~511;
334   Объявляет — uint16 *ConstRemap0 = (uint16 *)OptContext->Init.ReallocFn(OptContext->ConstRemap[0], sizeof(uint16) * NumConstsToAlloc, __FILE__, __LINE__);
335   Если (ConstRemap0 == nullptr)
337     Вызывает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ConstRemap | VVMOptErr_Fatal)
338     Возвращает 0
340   Записывает в OptContext->ConstRemap[0] значение ConstRemap0
341   Объявляет — uint16 *ConstRemap1 = (uint16 *)OptContext->Init.ReallocFn(OptContext->ConstRemap[1], sizeof(uint16) * NumConstsToAlloc, __FILE__, __LINE__);
342   Если (ConstRemap1 == nullptr)
344     Вызывает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ConstRemap | VVMOptErr_Fatal)
345     Возвращает 0
347   Записывает в OptContext->ConstRemap[1] значение ConstRemap1
348   Если (NumConstsToAlloc > OptContext->NumConstsAlloced)
350     Вызывает FMemory::Memset(OptContext->ConstRemap[0] + OptContext->NumConstsAlloced, 0xFF, sizeof(uint16) * (NumConstsToAlloc - OptContext->NumConstsAlloced))
351     Вызывает FMemory::Memset(OptContext->ConstRemap[1] + OptContext->NumConstsAlloced, 0xFF, sizeof(uint16) * (NumConstsToAlloc - OptContext->NumConstsAlloced))
353   Записывает в OptContext->NumConstsAlloced значение NumConstsToAlloc
355 Если (OptContext->ConstRemap[0][ConstIdx] == 0xFFFF)
357   Записывает в OptContext->ConstRemap[0][ConstIdx] значение OptContext->NumConstsRemapped
358   Записывает в OptContext->ConstRemap[1][OptContext->NumConstsRemapped] значение ConstIdx
359   Операция — OptContext->NumConstsRemapped++
360   Вызывает check(OptContext->NumConstsRemapped <= OptContext->NumConstsAlloced)
362 Иначе
364   Вызывает check(OptContext->ConstRemap[1][OptContext->ConstRemap[0][ConstIdx]] == ConstIdx)
366 Возвращает OptContext->ConstRemap[0][ConstIdx]
```

<a id="sym-1590948"></a>

## VectorVM::Optimizer::VVMOutputInsGetSortKey

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 370 · function

```
uint64 VectorVM::Optimizer::VVMOutputInsGetSortKey(uint16 * SSARegisters,FVectorVMOptimizeInstruction * OutputIns)
```

AST · строки 370–380

```
372 Вызывает check(OutputIns->OpCat == EVectorVMOpCategory::Output)
373 Вызывает check(OutputIns->Output.DataSetIdx < (1 << 14))
374 Вызывает check((int)OutputIns->OpCode >= (int)EVectorVMOp::outputdata_float)
375 Объявляет — uint64 key = (((uint64)OutputIns->OpCode - (uint64)EVectorVMOp::outputdata_float) << 62ULL) + ((uint64)OutputIns->Output.DataSetIdx << 48ULL) + ((uint64)SSARegisters[OutputIns->RegPtrOffset] << 16ULL) + ((uint64)OutputIns->Output.DstRegIdx) ;
379 Возвращает key
```

<a id="sym-1590949"></a>

## VectorVM::Optimizer::VVMEnsureInstructionAlloced

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 382 · function

```
void VectorVM::Optimizer::VVMEnsureInstructionAlloced(FVectorVMOptimizerContext * OptContext,uint32 NumInstructions)
```

AST · строки 382–410

```
383 Объявляет — uint32 NewNumInstructionsAlloced = OptContext->Intermediate.NumInstructionsAlloced;
384 Цикл с условием — while (OptContext->Intermediate.NumRegistersUsed + NumInstructions >= NewNumInstructionsAlloced)
386   Если (NewNumInstructionsAlloced == 0)
388     Записывает в NewNumInstructionsAlloced значение 16384
390   Иначе
392     Обновляет NewNumInstructionsAlloced операцией <<= с 1
395 Если (NewNumInstructionsAlloced != OptContext->Intermediate.NumInstructionsAlloced)
397   Объявляет — FVectorVMOptimizeInstruction *NewInstructions = (FVectorVMOptimizeInstruction *)OptContext->Init.ReallocFn(OptContext->Intermediate.Instructions, sizeof(FVectorVMOptimizeInstruction) * NewNumInstructionsAlloced, __FILE__, __LINE__);
398   Если (NewInstructions == nullptr)
400     Если (OptContext->Intermediate.Instructions)
402       Вызывает FMemory::Free(OptContext->Intermediate.Instructions)
403       Записывает в OptContext->Intermediate.Instructions значение nullptr
405     Завершает вызов без значения
407   Записывает в OptContext->Intermediate.Instructions значение NewInstructions
408   Записывает в OptContext->Intermediate.NumInstructionsAlloced значение NewNumInstructionsAlloced
```

<a id="sym-1590950"></a>

## VectorVM::Optimizer::VVMPushNewInstruction

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 412 · function

```
FVectorVMOptimizeInstruction * VectorVM::Optimizer::VVMPushNewInstruction(FVectorVMOptimizerContext * OptContext,EVectorVMOp OpCode)
```

AST · строки 412–430

```
414 Вызывает VVMEnsureInstructionAlloced(OptContext, 32)
415 Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + OptContext->Intermediate.NumInstructions;
416 Записывает в Ins->Index значение OptContext->Intermediate.NumInstructions++
417 Записывает в Ins->OpCode значение OpCode
418 Записывает в Ins->OpCat значение VVM_OP_CATEGORIES[(int)OpCode]
419 Записывает в Ins->InsMergedIdx значение -1
420 Записывает в Ins->OutputMergeIdx[0] значение -1
421 Записывает в Ins->OutputMergeIdx[1] значение -1
422 Записывает в Ins->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
423 Записывает в Ins->NumInputRegisters значение 0
424 Записывает в Ins->NumOutputRegisters значение 0
425 Если (Ins->OpCat == EVectorVMOpCategory::Output)
427   Записывает в Ins->Output.MergeIdx значение -1
429 Возвращает Ins
```

<a id="sym-1590951"></a>

## VectorVM::Optimizer::RegDupeCheck

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 432 · function

```
bool VectorVM::Optimizer::RegDupeCheck(FVectorVMOptimizerContext * OptContext,FVectorVMOptimizeInstruction * Ins0,int Ins0OutputRegIdx,FVectorVMOptimizeInstruction * Ins1,int FirstRegIdx,int LastRegIdx)
```

AST · строки 432–452

```
433 Объявляет — uint16 Ins0OutputSSA = OptContext->Intermediate.SSARegisterUsageBuffer[Ins0->RegPtrOffset + Ins0OutputRegIdx];
435 Объявляет — uint16 *SSA = OptContext->Intermediate.SSARegisterUsageBuffer + Ins1->RegPtrOffset;
436 Объявляет — uint8 *Type = OptContext->Intermediate.RegisterUsageType + Ins1->RegPtrOffset;
438 Цикл — for (int i = FirstRegIdx; i < LastRegIdx; ++i)
440   Если (SSA[i] == Ins0OutputSSA && Type[i] == VVM_RT_TEMPREG)
442     Цикл — for (int j = i + 1; j <= LastRegIdx; ++j)
444       Если (SSA[i] == SSA[j] && Type[i] == Type[j])
446         Возвращает true
451 Возвращает false
```

<a id="sym-1590952"></a>

## VectorVM::Optimizer::VVMEnsureRegAlloced

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 454 · function

```
void VectorVM::Optimizer::VVMEnsureRegAlloced(FVectorVMOptimizerContext * OptContext,bool AllocSSA,uint32 * NumRegisterUsageAlloced,uint32 NumRegisters)
```

AST · строки 454–490

```
456 Объявляет — uint32 NewNumRegisterUsageAlloced = *NumRegisterUsageAlloced;
457 Цикл с условием — while (OptContext->Intermediate.NumRegistersUsed + NumRegisters >= NewNumRegisterUsageAlloced)
459   Если (NewNumRegisterUsageAlloced == 0)
461     Записывает в NewNumRegisterUsageAlloced значение 16384
463   Иначе
465     Обновляет NewNumRegisterUsageAlloced операцией <<= с 1
468 Если (NewNumRegisterUsageAlloced != *NumRegisterUsageAlloced)
470   Записывает в *NumRegisterUsageAlloced значение NewNumRegisterUsageAlloced
471   Объявляет — uint16 *NewRegisters = (uint16 *)OptContext->Init.ReallocFn(OptContext->Intermediate.RegisterUsageBuffer, sizeof(uint16) * NewNumRegisterUsageAlloced, __FILE__, __LINE__);
472   Объявляет — uint8 *NewRegType = (uint8 *)OptContext->Init.ReallocFn(OptContext->Intermediate.RegisterUsageType , sizeof(uint8 ) * NewNumRegisterUsageAlloced, __FILE__, __LINE__);
473   Объявляет — uint16 *NewSSA = NULL;
474   Если (AllocSSA)
476     Записывает в NewSSA значение (uint16 *)OptContext->Init.ReallocFn(OptContext->Intermediate.SSARegisterUsageBuffer, sizeof(uint16) * NewNumRegisterUsageAlloced, __FILE__, __LINE__)
478   Если (NewRegisters == nullptr || NewRegType == nullptr || (AllocSSA && NewSSA == nullptr))
480     Вызывает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_RegisterUsage | VVMOptErr_Fatal)
481     Завершает вызов без значения
483   Записывает в OptContext->Intermediate.RegisterUsageBuffer значение NewRegisters
484   Записывает в OptContext->Intermediate.RegisterUsageType значение NewRegType
485   Если (AllocSSA)
487     Записывает в OptContext->Intermediate.SSARegisterUsageBuffer значение NewSSA
```

<a id="sym-1590953"></a>

## VectorVM::Optimizer::VVMPushRegUsage_

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 492 · function

```
uint32 VectorVM::Optimizer::VVMPushRegUsage_(FVectorVMOptimizerContext * OptContext,FVectorVMOptimizeInstruction * Instruction,uint16 RegIdx,uint32 Type,uint32 IOFlag,uint32 * NumRegisterUsageAlloced)
```

AST · строки 492–519

```
494 Если (Type == VVM_RT_CONST)
496   Объявляет — uint16 RemappedIdx = VectorVMOptimizeRemapConst(OptContext, RegIdx);
497   Если (OptContext->Error.Flags & VVMOptErr_Fatal)
499     Возвращает OptContext->Error.Flags
501   Записывает в OptContext->Intermediate.RegisterUsageBuffer[OptContext->Intermediate.NumRegistersUsed] значение RemappedIdx
503 Иначе
505   Записывает в OptContext->Intermediate.RegisterUsageBuffer[OptContext->Intermediate.NumRegistersUsed] значение RegIdx
508 Записывает в OptContext->Intermediate.RegisterUsageType [OptContext->Intermediate.NumRegistersUsed] значение Type
509 Если (IOFlag)
511   Операция — ++Instruction->NumOutputRegisters
513 Иначе
515   Операция — ++Instruction->NumInputRegisters
517 Операция — ++OptContext->Intermediate.NumRegistersUsed
518 Возвращает 0
```

<a id="sym-1590954"></a>

## VectorVM::Optimizer::VVMRemoveAvailableOutput

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 521 · function

```
int VectorVM::Optimizer::VVMRemoveAvailableOutput(uint16 * AvailableOutputs,int NumAvailableOutputs,uint16 OutputInsSerialIdx)
```

AST · строки 521–532

```
523 Цикл — for (int i = 0; i < NumAvailableOutputs; ++i)
525   Если (AvailableOutputs[i] == OutputInsSerialIdx)
527     Вызывает FMemory::Memmove(AvailableOutputs + i, AvailableOutputs + i + 1, sizeof(uint16) * (NumAvailableOutputs - i - 1))
528     Операция — --NumAvailableOutputs
531 Возвращает NumAvailableOutputs
```

<a id="sym-1590955"></a>

## VectorVM::Optimizer::VVMOptWriteReg_

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 534 · function

```
void VectorVM::Optimizer::VVMOptWriteReg_(FVectorVMOptimizerContext * OptContext,uint16 Idx,uint16 * FinalTempRegRemap,uint8 * OptimizedBytecode,int NumOptimizedBytesWritten)
```

AST · строки 534–564

```
536 Объявляет — uint16 Reg = OptContext->Intermediate.RegisterUsageBuffer[Idx];
537 Объявляет — uint8 Type = OptContext->Intermediate.RegisterUsageType[Idx];
538 Если (Reg == 0xFFFF || Type == VVM_RT_INVALID)
540   Записывает в OptimizedBytecode[NumOptimizedBytesWritten + 0] значение 0xFF
541   Записывает в OptimizedBytecode[NumOptimizedBytesWritten + 1] значение 0xFF
543 Иначе
545   Если (Type == VVM_RT_CONST)
547     Обновляет Reg операцией += с OptContext->NumTempRegisters
549   Иначе
549     Если (Type == VVM_RT_INPUT)
551       Обновляет Reg операцией += с OptContext->NumTempRegisters + OptContext->NumConstsRemapped
553     Иначе
553       Если (Type == VVM_RT_OUTPUT)
555         Обновляет Reg операцией += с OptContext->NumTempRegisters + OptContext->NumConstsRemapped + OptContext->NumInputsRemapped * 2
557       Иначе
559         Записывает в Reg значение FinalTempRegRemap[Reg]
561   Записывает в OptimizedBytecode[NumOptimizedBytesWritten + 0] значение (uint8)(Reg & 0xFF)
562   Записывает в OptimizedBytecode[NumOptimizedBytesWritten + 1] значение (uint8)(Reg >> 8)
```

<a id="sym-1590956"></a>

## VectorVM::Optimizer::VVMSetParentInstructionIndices

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 566 · function

```
void VectorVM::Optimizer::VVMSetParentInstructionIndices(FVectorVMOptimizerContext * OptContext)
```

AST · строки 566–580

```
568 Цикл — for (int i = 0; i < (int)OptContext->Intermediate.NumInstructions; ++i)
570   Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
571   Цикл — for (int j = 0; j < Ins->NumOutputRegisters; ++j)
573     Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + Ins->NumInputRegisters + j];
574     Если (SSAReg != 0xFFFF)
576       Записывает в OptContext->Intermediate.ParentInstructionIdx[SSAReg] значение i
```

<a id="sym-1590957"></a>

## VectorVM::Optimizer::VVMIsInstructionDependentOnInstruction

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 582 · function

```
bool VectorVM::Optimizer::VVMIsInstructionDependentOnInstruction(FVectorVMOptimizerContext * OptContext,FVectorVMOptimizeInstruction * Ins,uint16 * InstructionIdxStack,int DependentIdx)
```

AST · строки 582–618

```
584 Объявляет — int NumInstructions = 0;
585 Объявляет — int NumInstructionsChecked = 0;
586 Тело цикла — do
588   Цикл — for (int i = 0; i < Ins->NumInputRegisters; ++i)
590     Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + i];
591     Объявляет — uint16 RegType = OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + i];
592     Если (SSAReg != 0xFFFF && (RegType == VVM_RT_TEMPREG || RegType == VVM_RT_OUTPUT))
594       Объявляет — uint16 ParentInsIdx = OptContext->Intermediate.ParentInstructionIdx[SSAReg];
595       Вызывает check(ParentInsIdx != 0xFFFF)
596       Если (ParentInsIdx == DependentIdx)
598         Возвращает true
600       Объявляет — bool InsAlreadyInStack = false;
601       Цикл — for (int j = 0; j < NumInstructions; ++j)
603         Если (ParentInsIdx == InstructionIdxStack[j])
605           Записывает в InsAlreadyInStack значение true
606           Выходит из ближайшего цикла или switch — break;
609       Если (!InsAlreadyInStack)
611         Записывает в InstructionIdxStack[NumInstructions++] значение ParentInsIdx
615   Записывает в Ins значение OptContext->Intermediate.Instructions + InstructionIdxStack[NumInstructionsChecked++]
586 Условие продолжения — (NumInstructionsChecked <= NumInstructions)
617 Возвращает false
```

<a id="sym-1590958"></a>

## VectorVM::Optimizer::VVMGetInstructionDependencyChain

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 620 · function

```
int VectorVM::Optimizer::VVMGetInstructionDependencyChain(FVectorVMOptimizerContext * OptContext,FVectorVMOptimizeInstruction * Ins,uint16 * InstructionIdxStack)
```

AST с фрагментами · строки 620–671

```
622 Объявляет — int NumInstructions = 0;
623 Объявляет — int NumInstructionsChecked = 0;
624 Объявляет — uint16 *UnSortedInstructionIdxStack = InstructionIdxStack + OptContext->Intermediate.NumRegistersUsed;
625 Тело цикла — do
627   Цикл — for (int i = 0; i < Ins->NumInputRegisters; ++i)
629     Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + i];
630     Объявляет — uint16 RegType = OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + i];
631     Если (SSAReg != 0xFFFF && (RegType == VVM_RT_TEMPREG || RegType == VVM_RT_OUTPUT))
633       Объявляет — uint16 ParentInsIdx = OptContext->Intermediate.ParentInstructionIdx[SSAReg];
634       Вызывает check(ParentInsIdx != 0xFFFF)
635       Объявляет — bool InsAlreadyInStack = false;
636       Цикл — for (int j = 0; j < NumInstructions; ++j)
638         Если (ParentInsIdx == UnSortedInstructionIdxStack[j])
640           Записывает в InsAlreadyInStack значение true
641           Выходит из ближайшего цикла или switch — break;
644       Если (!InsAlreadyInStack)
647         Объявляет — int InsertionSlot = NumInstructions;
648         Цикл — for (int k = 0; k < NumInstructions; ++k)
650           Если (ParentInsIdx < InstructionIdxStack[k])
652             Записывает в InsertionSlot значение k
653             Операция — uint16 *RESTRICT s = InstructionIdxStack + NumInstructions - 1
654             Операция — uint16 *RESTRICT e = InstructionIdxStack + InsertionSlot
655             Цикл с условием — while (s >= e)
656               Записывает в s[1] значение s[0]
657               Операция — --s
659             Выходит из ближайшего цикла или switch — break;
662         Записывает в InstructionIdxStack[InsertionSlot] значение ParentInsIdx
663         Записывает в UnSortedInstructionIdxStack[NumInstructions++] значение ParentInsIdx
668   Записывает в Ins значение OptContext->Intermediate.Instructions + UnSortedInstructionIdxStack[NumInstructionsChecked++]
625 Условие продолжения — (NumInstructionsChecked <= NumInstructions)
670 Возвращает NumInstructions
```

<a id="sym-1590959"></a>

## VectorVM::Optimizer::VVMDoesInstructionHaveDependencies

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 673 · function

```
bool VectorVM::Optimizer::VVMDoesInstructionHaveDependencies(FVectorVMOptimizerContext * OptContext,FVectorVMOptimizeInstruction * Ins)
```

AST · строки 673–685

```
675 Цикл — for (int i = 0; i < Ins->NumInputRegisters; ++i)
677   Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + i];
678   Объявляет — uint16 RegType = OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + i];
679   Если (SSAReg != 0xFFFF && (RegType == VVM_RT_TEMPREG || RegType == VVM_RT_OUTPUT))
681     Возвращает true
684 Возвращает false
```

<a id="sym-1590960"></a>

## VectorVM::Optimizer::OptimizeVectorVMScript

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 700 · function

```
uint32 VectorVM::Optimizer::OptimizeVectorVMScript(const uint8 * InBytecode,int InBytecodeLen,FVectorVMExtFunctionData * ExtFnIOData,int NumExtFns,FVectorVMOptimizerContext * OptContext,uint64 HashId,uint32 Flags)
```

AST с фрагментами · строки 700–3179

```
702 Вызывает FreeVectorVMOptimizeContext(OptContext)
703 Если (InBytecode == nullptr || InBytecodeLen <= 1)
705   Возвращает 0
709 Если ((InBytecodeLen == 1) && (EVectorVMOp(InBytecode[0]) == EVectorVMOp::done))
711   Возвращает 0
714 Если (OptContext->Init.ReallocFn == nullptr)
716   Записывает в OptContext->Init.ReallocFn значение VVMDefaultRealloc
718 Если (OptContext->Init.FreeFn == nullptr)
720   Записывает в OptContext->Init.FreeFn значение VVMDefaultFree
722 Записывает в OptContext->HashId значение HashId
723 Записывает в OptContext->Flags значение Flags
724 Записывает в OptContext->MaxExtFnUsed значение -1
726 Объявляет — uint32 NumBytecodeBytesAlloced = 0;
727 Объявляет — uint32 NumRegisterUsageAlloced = 0;
728 Объявляет — uint16 NumOutputInstructions = 0;
729 Объявляет — int32 MaxDataSetIdx = 0;
731 Объявляет — const uint8 *OpPtrIn = InBytecode;
732 Объявляет — const uint8 *OpPtrInEnd = InBytecode + InBytecodeLen;
736 Объявляет — const TArray<EVectorVMOp> RandInstructionSet = { EVectorVMOp::random, EVectorVMOp::randomi, EVectorVMOp::random_add, EVectorVMOp::random_2x };
745 Цикл с условием — while (OpPtrIn < OpPtrInEnd)
747   Объявляет — uint16 *VecIndices = (uint16 *)(OpPtrIn + 2);
748   Объявляет — EVectorVMOp OpCode = (EVectorVMOp)*OpPtrIn;
750   Объявляет — FVectorVMOptimizeInstruction *Instruction = VVMPushNewInstruction(OptContext, OpCode);
751   Если (Instruction == nullptr)
753     Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_Instructions | VVMOptErr_Fatal)
755   Записывает в Instruction->PtrOffsetInOrigBytecode значение (uint32)(OpPtrIn - InBytecode)
756   Операция — OpPtrIn++
757   Вызывает VVMEnsureRegAlloced(OptContext, false, &NumRegisterUsageAlloced, 8)
758   Выбор ветви — switch (OpCode)
760     Ветка EVectorVMOp::done
760       Выходит из ближайшего цикла или switch — break;
761     Ветка EVectorVMOp::add
761       Операция — VVMOptimizeVecIns2
761       Вызывает UE_UNREACHABLE_CODE(break;)
762     Ветка EVectorVMOp::sub
762       Операция — VVMOptimizeVecIns2
762       Вызывает UE_UNREACHABLE_CODE(break;)
763     Ветка EVectorVMOp::mul
763       Операция — VVMOptimizeVecIns2
763       Вызывает UE_UNREACHABLE_CODE(break;)
764     Ветка EVectorVMOp::div
764       Операция — VVMOptimizeVecIns2
764       Вызывает UE_UNREACHABLE_CODE(break;)
765     Ветка EVectorVMOp::mad
765       Операция — VVMOptimizeVecIns3
765       Вызывает UE_UNREACHABLE_CODE(break;)
766     Ветка EVectorVMOp::lerp
766       Операция — VVMOptimizeVecIns3
766       Вызывает UE_UNREACHABLE_CODE(break;)
767     Ветка EVectorVMOp::rcp
767       Операция — VVMOptimizeVecIns1
767       Вызывает UE_UNREACHABLE_CODE(break;)
768     Ветка EVectorVMOp::rsq
768       Операция — VVMOptimizeVecIns1
768       Вызывает UE_UNREACHABLE_CODE(break;)
769     Ветка EVectorVMOp::sqrt
769       Операция — VVMOptimizeVecIns1
769       Вызывает UE_UNREACHABLE_CODE(break;)
770     Ветка EVectorVMOp::neg
770       Операция — VVMOptimizeVecIns1
770       Вызывает UE_UNREACHABLE_CODE(break;)
771     Ветка EVectorVMOp::abs
771       Операция — VVMOptimizeVecIns1
771       Вызывает UE_UNREACHABLE_CODE(break;)
772     Ветка EVectorVMOp::exp
772       Операция — VVMOptimizeVecIns1
772       Вызывает UE_UNREACHABLE_CODE(break;)
773     Ветка EVectorVMOp::exp2
773       Операция — VVMOptimizeVecIns1
773       Вызывает UE_UNREACHABLE_CODE(break;)
774     Ветка EVectorVMOp::log
774       Операция — VVMOptimizeVecIns1
774       Вызывает UE_UNREACHABLE_CODE(break;)
775     Ветка EVectorVMOp::log2
775       Операция — VVMOptimizeVecIns1
775       Вызывает UE_UNREACHABLE_CODE(break;)
776     Ветка EVectorVMOp::sin
776       Операция — VVMOptimizeVecIns1
776       Вызывает UE_UNREACHABLE_CODE(break;)
777     Ветка EVectorVMOp::cos
777       Операция — VVMOptimizeVecIns1
777       Вызывает UE_UNREACHABLE_CODE(break;)
778     Ветка EVectorVMOp::tan
778       Операция — VVMOptimizeVecIns1
778       Вызывает UE_UNREACHABLE_CODE(break;)
779     Ветка EVectorVMOp::asin
779       Операция — VVMOptimizeVecIns1
779       Вызывает UE_UNREACHABLE_CODE(break;)
780     Ветка EVectorVMOp::acos
780       Операция — VVMOptimizeVecIns1
780       Вызывает UE_UNREACHABLE_CODE(break;)
781     Ветка EVectorVMOp::atan
781       Операция — VVMOptimizeVecIns1
781       Вызывает UE_UNREACHABLE_CODE(break;)
782     Ветка EVectorVMOp::atan2
782       Операция — VVMOptimizeVecIns2
782       Вызывает UE_UNREACHABLE_CODE(break;)
783     Ветка EVectorVMOp::ceil
783       Операция — VVMOptimizeVecIns1
783       Вызывает UE_UNREACHABLE_CODE(break;)
784     Ветка EVectorVMOp::floor
784       Операция — VVMOptimizeVecIns1
784       Вызывает UE_UNREACHABLE_CODE(break;)
785     Ветка EVectorVMOp::fmod
785       Операция — VVMOptimizeVecIns2
785       Вызывает UE_UNREACHABLE_CODE(break;)
786     Ветка EVectorVMOp::frac
786       Операция — VVMOptimizeVecIns1
786       Вызывает UE_UNREACHABLE_CODE(break;)
787     Ветка EVectorVMOp::trunc
787       Операция — VVMOptimizeVecIns1
787       Вызывает UE_UNREACHABLE_CODE(break;)
788     Ветка EVectorVMOp::clamp
788       Операция — VVMOptimizeVecIns3
788       Вызывает UE_UNREACHABLE_CODE(break;)
789     Ветка EVectorVMOp::min
789       Операция — VVMOptimizeVecIns2
789       Вызывает UE_UNREACHABLE_CODE(break;)
790     Ветка EVectorVMOp::max
790       Операция — VVMOptimizeVecIns2
790       Вызывает UE_UNREACHABLE_CODE(break;)
791     Ветка EVectorVMOp::pow
791       Операция — VVMOptimizeVecIns2
791       Вызывает UE_UNREACHABLE_CODE(break;)
792     Ветка EVectorVMOp::round
792       Операция — VVMOptimizeVecIns1
792       Вызывает UE_UNREACHABLE_CODE(break;)
793     Ветка EVectorVMOp::sign
793       Операция — VVMOptimizeVecIns1
793       Вызывает UE_UNREACHABLE_CODE(break;)
794     Ветка EVectorVMOp::step
794       Операция — VVMOptimizeVecIns2
794       Вызывает UE_UNREACHABLE_CODE(break;)
795     Ветка EVectorVMOp::random
795       Операция — VVMOptimizeVecIns1
795       Вызывает UE_UNREACHABLE_CODE(break;)
796     Ветка EVectorVMOp::noise
796       Операция — VVMOptimizeVecIns1
796       Вызывает UE_UNREACHABLE_CODE(break;)
797     Ветка EVectorVMOp::cmplt
797       Операция — VVMOptimizeVecIns2
797       Вызывает UE_UNREACHABLE_CODE(break;)
798     Ветка EVectorVMOp::cmple
798       Операция — VVMOptimizeVecIns2
798       Вызывает UE_UNREACHABLE_CODE(break;)
799     Ветка EVectorVMOp::cmpgt
799       Операция — VVMOptimizeVecIns2
799       Вызывает UE_UNREACHABLE_CODE(break;)
800     Ветка EVectorVMOp::cmpge
800       Операция — VVMOptimizeVecIns2
800       Вызывает UE_UNREACHABLE_CODE(break;)
801     Ветка EVectorVMOp::cmpeq
801       Операция — VVMOptimizeVecIns2
801       Вызывает UE_UNREACHABLE_CODE(break;)
802     Ветка EVectorVMOp::cmpneq
802       Операция — VVMOptimizeVecIns2
802       Вызывает UE_UNREACHABLE_CODE(break;)
803     Ветка EVectorVMOp::select
803       Операция — VVMOptimizeVecIns3
803       Вызывает UE_UNREACHABLE_CODE(break;)
804     Ветка EVectorVMOp::addi
804       Операция — VVMOptimizeVecIns2
804       Вызывает UE_UNREACHABLE_CODE(break;)
805     Ветка EVectorVMOp::subi
805       Операция — VVMOptimizeVecIns2
805       Вызывает UE_UNREACHABLE_CODE(break;)
806     Ветка EVectorVMOp::muli
806       Операция — VVMOptimizeVecIns2
806       Вызывает UE_UNREACHABLE_CODE(break;)
807     Ветка EVectorVMOp::divi
807       Операция — VVMOptimizeVecIns2
807       Вызывает UE_UNREACHABLE_CODE(break;)
808     Ветка EVectorVMOp::clampi
808       Операция — VVMOptimizeVecIns3
808       Вызывает UE_UNREACHABLE_CODE(break;)
809     Ветка EVectorVMOp::mini
809       Операция — VVMOptimizeVecIns2
809       Вызывает UE_UNREACHABLE_CODE(break;)
810     Ветка EVectorVMOp::maxi
810       Операция — VVMOptimizeVecIns2
810       Вызывает UE_UNREACHABLE_CODE(break;)
811     Ветка EVectorVMOp::absi
811       Операция — VVMOptimizeVecIns1
811       Вызывает UE_UNREACHABLE_CODE(break;)
812     Ветка EVectorVMOp::negi
812       Операция — VVMOptimizeVecIns1
812       Вызывает UE_UNREACHABLE_CODE(break;)
813     Ветка EVectorVMOp::signi
813       Операция — VVMOptimizeVecIns1
813       Вызывает UE_UNREACHABLE_CODE(break;)
814     Ветка EVectorVMOp::randomi
814       Операция — VVMOptimizeVecIns1
814       Вызывает UE_UNREACHABLE_CODE(break;)
815     Ветка EVectorVMOp::cmplti
815       Операция — VVMOptimizeVecIns2
815       Вызывает UE_UNREACHABLE_CODE(break;)
816     Ветка EVectorVMOp::cmplei
816       Операция — VVMOptimizeVecIns2
816       Вызывает UE_UNREACHABLE_CODE(break;)
817     Ветка EVectorVMOp::cmpgti
817       Операция — VVMOptimizeVecIns2
817       Вызывает UE_UNREACHABLE_CODE(break;)
818     Ветка EVectorVMOp::cmpgei
818       Операция — VVMOptimizeVecIns2
818       Вызывает UE_UNREACHABLE_CODE(break;)
819     Ветка EVectorVMOp::cmpeqi
819       Операция — VVMOptimizeVecIns2
819       Вызывает UE_UNREACHABLE_CODE(break;)
820     Ветка EVectorVMOp::cmpneqi
820       Операция — VVMOptimizeVecIns2
820       Вызывает UE_UNREACHABLE_CODE(break;)
821     Ветка EVectorVMOp::bit_and
821       Операция — VVMOptimizeVecIns2
821       Вызывает UE_UNREACHABLE_CODE(break;)
822     Ветка EVectorVMOp::bit_or
822       Операция — VVMOptimizeVecIns2
822       Вызывает UE_UNREACHABLE_CODE(break;)
823     Ветка EVectorVMOp::bit_xor
823       Операция — VVMOptimizeVecIns2
823       Вызывает UE_UNREACHABLE_CODE(break;)
824     Ветка EVectorVMOp::bit_not
824       Операция — VVMOptimizeVecIns1
824       Вызывает UE_UNREACHABLE_CODE(break;)
825     Ветка EVectorVMOp::bit_lshift
825       Операция — VVMOptimizeVecIns2
825       Вызывает UE_UNREACHABLE_CODE(break;)
826     Ветка EVectorVMOp::bit_rshift
826       Операция — VVMOptimizeVecIns2
826       Вызывает UE_UNREACHABLE_CODE(break;)
827     Ветка EVectorVMOp::logic_and
827       Операция — VVMOptimizeVecIns2
827       Вызывает UE_UNREACHABLE_CODE(break;)
828     Ветка EVectorVMOp::logic_or
828       Операция — VVMOptimizeVecIns2
828       Вызывает UE_UNREACHABLE_CODE(break;)
829     Ветка EVectorVMOp::logic_xor
829       Операция — VVMOptimizeVecIns2
829       Вызывает UE_UNREACHABLE_CODE(break;)
830     Ветка EVectorVMOp::logic_not
830       Операция — VVMOptimizeVecIns1
830       Вызывает UE_UNREACHABLE_CODE(break;)
831     Ветка EVectorVMOp::f2i
831       Операция — VVMOptimizeVecIns1
831       Вызывает UE_UNREACHABLE_CODE(break;)
832     Ветка EVectorVMOp::i2f
832       Операция — VVMOptimizeVecIns1
832       Вызывает UE_UNREACHABLE_CODE(break;)
833     Ветка EVectorVMOp::f2b
833       Операция — VVMOptimizeVecIns1
833       Вызывает UE_UNREACHABLE_CODE(break;)
834     Ветка EVectorVMOp::b2f
834       Операция — VVMOptimizeVecIns1
834       Вызывает UE_UNREACHABLE_CODE(break;)
835     Ветка EVectorVMOp::i2b
835       Операция — VVMOptimizeVecIns1
835       Вызывает UE_UNREACHABLE_CODE(break;)
836     Ветка EVectorVMOp::b2i
836       Операция — VVMOptimizeVecIns1
836       Вызывает UE_UNREACHABLE_CODE(break;)
837     Ветка EVectorVMOp::fasi
837       Операция — VVMOptimizeVecIns1
837       Вызывает UE_UNREACHABLE_CODE(break;)
838     Ветка EVectorVMOp::iasf
838       Операция — VVMOptimizeVecIns1
838       Вызывает UE_UNREACHABLE_CODE(break;)
839     Ветка EVectorVMOp::inputdata_float
840     Ветка EVectorVMOp::inputdata_int32
841     Ветка EVectorVMOp::inputdata_half
842     Ветка EVectorVMOp::inputdata_noadvance_float
843     Ветка EVectorVMOp::inputdata_noadvance_int32
844     Ветка EVectorVMOp::inputdata_noadvance_half
846       Объявляет — uint16 DataSetIdx = *(uint16 *)(OpPtrIn );
847       Объявляет — uint16 InputRegIdx = *(uint16 *)(OpPtrIn + 2);
848       Объявляет — uint16 DstRegIdx = *(uint16 *)(OpPtrIn + 4);
850       Если (DataSetIdx > MaxDataSetIdx)
852         Записывает в MaxDataSetIdx значение DataSetIdx
855       Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
856       Записывает в Instruction->Input.DataSetIdx значение DataSetIdx
857       Записывает в Instruction->Input.InputIdx значение InputRegIdx
859       Вызывает VVMPushRegUsage(DstRegIdx, VVM_RT_TEMPREG, 1)
860       Если (OpCode == EVectorVMOp::inputdata_noadvance_float || OpCode == EVectorVMOp::inputdata_noadvance_int32 || OpCode == EVectorVMOp::inputdata_noadvance_half)
862         Операция — ++OptContext->NumNoAdvanceInputs
865       Обновляет OpPtrIn операцией += с 6
867       Выходит из ближайшего цикла или switch — break;
868     Ветка EVectorVMOp::outputdata_float
869     Ветка EVectorVMOp::outputdata_int32
870     Ветка EVectorVMOp::outputdata_half
872       Объявляет — uint8 OpType = *OpPtrIn & 1;
873       Объявляет — uint16 DataSetIdx = VecIndices[0];
874       Объявляет — uint16 DstIdxRegIdx = VecIndices[1];
875       Объявляет — uint16 SrcReg = VecIndices[2];
876       Объявляет — uint16 DstRegIdx = VecIndices[3];
877       Вызывает check(DataSetIdx < 0xFF)
878       Записывает в OptContext->MaxOutputDataSet значение FMath::Max(OptContext->MaxOutputDataSet, (uint32)(DataSetIdx + 1))
879       Если (DataSetIdx > MaxDataSetIdx)
881         Записывает в MaxDataSetIdx значение DataSetIdx
884       Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
885       Записывает в Instruction->Output.DataSetIdx значение DataSetIdx
886       Записывает в Instruction->Output.DstRegIdx значение DstRegIdx
887       Записывает в Instruction->Output.SerialIdx значение NumOutputInstructions++
888       Вызывает VVMPushRegUsage(DstIdxRegIdx, VVM_RT_TEMPREG, 0)
889       Вызывает VVMPushRegUsage(SrcReg, OpType == 0 ? VVM_RT_TEMPREG : VVM_RT_CONST, 0)
890       Обновляет OpPtrIn операцией += с 9
892       Выходит из ближайшего цикла или switch — break;
893     Ветка EVectorVMOp::acquireindex
895       Объявляет — uint8 OpType = *OpPtrIn & 1;
896       Объявляет — uint16 DataSetIdx = VecIndices[0];
897       Объявляет — uint16 OutputReg = VecIndices[2];
898       Объявляет — uint16 InputRegIdx = VecIndices[1];
899       Объявляет — uint8 InputRegType = VVM_RT_TEMPREG;
900       Если (DataSetIdx > MaxDataSetIdx)
902         Записывает в MaxDataSetIdx значение DataSetIdx
905       Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
906       Записывает в Instruction->IndexGen.DataSetIdx значение DataSetIdx
908       Вызывает VVMPushRegUsage(InputRegIdx, OpType == 0 ? VVM_RT_TEMPREG : VVM_RT_CONST, 0)
909       Вызывает VVMPushRegUsage(OutputReg, VVM_RT_TEMPREG, 1)
910       Обновляет OpPtrIn операцией += с 7
912       Выходит из ближайшего цикла или switch — break;
913     Ветка EVectorVMOp::external_func_call
915       Объявляет — uint16 ExtFnIdx = *reinterpret_cast<const uint16*>(OpPtrIn);
916       Вызывает check(ExtFnIdx < NumExtFns)
918       Объявляет — const uint16* ExtFuncVecIndices = reinterpret_cast<const uint16*>(OpPtrIn + sizeof(ExtFnIdx));
920       Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
921       Записывает в Instruction->ExtFnCall.ExtFnIdx значение ExtFnIdx
922       Записывает в Instruction->ExtFnCall.NumInputs значение ExtFnIOData[ExtFnIdx].NumInputs
923       Записывает в Instruction->ExtFnCall.NumOutputs значение ExtFnIOData[ExtFnIdx].NumOutputs
925       Цикл — for (int i = 0; i < ExtFnIOData[ExtFnIdx].NumInputs; ++i)
927         Если (ExtFuncVecIndices[i] == 0xFFFF)
929           Вызывает VVMPushRegUsage(0xFFFF, VVM_RT_INVALID, 0)
931         Иначе
933           Если (ExtFuncVecIndices[i] & 0x8000)
935             Вызывает VVMPushRegUsage(ExtFuncVecIndices[i] & 0x7FFF, VVM_RT_TEMPREG, 0)
937           Иначе
939             Вызывает VVMPushRegUsage(ExtFuncVecIndices[i], VVM_RT_CONST, 0)
943       Цикл — for (int i = 0; i < ExtFnIOData[ExtFnIdx].NumOutputs; ++i)
945         Объявляет — int Idx = ExtFnIOData[ExtFnIdx].NumInputs + i;
946         Вызывает check((ExtFuncVecIndices[Idx] & 0x8000) == 0 || ExtFuncVecIndices[Idx] == 0xFFFF)
947         Вызывает VVMPushRegUsage(ExtFuncVecIndices[Idx], VVM_RT_TEMPREG, 1)
949       Записывает в OptContext->MaxExtFnUsed значение FMath::Max(OptContext->MaxExtFnUsed, (int32)ExtFnIdx)
950       Записывает в OptContext->MaxExtFnRegisters значение FMath::Max(OptContext->MaxExtFnRegisters, (uint32)(ExtFnIOData[ExtFnIdx].NumInputs + ExtFnIOData[ExtFnIdx].NumOutputs))
951       Обновляет OpPtrIn операцией += с sizeof(ExtFnIdx) + (ExtFnIOData[ExtFnIdx].NumInputs + ExtFnIOData[ExtFnIdx].NumOutputs) * 2
953       Выходит из ближайшего цикла или switch — break;
954     Ветка EVectorVMOp::exec_index
955       Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
956       Вызывает VVMPushRegUsage(*OpPtrIn, VVM_RT_TEMPREG, 1)
957       Обновляет OpPtrIn операцией += с 2
958       Выходит из ближайшего цикла или switch — break;
959     Ветка EVectorVMOp::noise2D
959       Операция — VVMOptimizeVecIns2
959       Вызывает UE_UNREACHABLE_CODE(break;)
960     Ветка EVectorVMOp::noise3D
960       Операция — VVMOptimizeVecIns3
960       Вызывает UE_UNREACHABLE_CODE(break;)
961     Ветка EVectorVMOp::enter_stat_scope
962       Записывает в Instruction->Stat.ID значение *OpPtrIn
962       Обновляет OpPtrIn операцией += с 2
962       Выходит из ближайшего цикла или switch — break;
963     Ветка EVectorVMOp::exit_stat_scope
963       Выходит из ближайшего цикла или switch — break;
964     Ветка EVectorVMOp::update_id
965     Ветка EVectorVMOp::acquire_id
967       Объявляет — uint16 DataSetIdx = ((uint16 *)OpPtrIn)[0];
968       Объявляет — uint16 IDIdxReg = ((uint16 *)OpPtrIn)[1];
969       Объявляет — uint16 IDTagReg = ((uint16 *)OpPtrIn)[2];
971       Если (DataSetIdx > MaxDataSetIdx)
973         Записывает в MaxDataSetIdx значение DataSetIdx
976       Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
977       Записывает в Instruction->RWBuffer.DataSetIdx значение DataSetIdx
979       Объявляет — uint32 RegIOFlag = Instruction->OpCode == EVectorVMOp::update_id ? 0 : 1;
980       Вызывает VVMPushRegUsage(IDIdxReg, VVM_RT_TEMPREG, RegIOFlag)
981       Вызывает VVMPushRegUsage(IDTagReg, VVM_RT_TEMPREG, RegIOFlag)
982       Обновляет OpPtrIn операцией += с 6
983       Выходит из ближайшего цикла или switch — break;
984     Ветка default
984       Вызывает check(false)
984       Выходит из ближайшего цикла или switch — break;
987   Переходит к следующей итерации — continue;
988   Операция — handle_op_ins: { uint8 ConstRegFlags = *OpPtrIn; VecIndices = (uint16 *)(OpPtrIn + 1); OpPtrIn += 1 + ((Instruction->NumInputRegisters + Instruction->NumOutputRegisters) << 1); uint16 *RegUseBuff = OptContext->Intermediate.RegisterUsageBuffer + OptContext->Intermediate.NumRegistersUsed; uint8 *RegTypeBuff = OptContext->Intermediate.RegisterUsageType + OptContext->Intermediate.NumRegistersUsed; RegUseBuff[0] = VecIndices[0]; RegUseBuff[1] = VecIndices[1]; RegUseBuff[2] = VecIndices[2]; RegUseBuff[3] = VecIndices[3]; RegTypeBuff[0] = VVM_RT_TEMPREG; RegTypeBuff[1] = VVM_RT_TEMPREG; RegTypeBuff[2] = VVM_RT_TEMPREG; RegTypeBuff[3] = VVM_RT_TEMPREG; if (ConstRegFlags & 1) { RegUseBuff[0] = VectorVMOptimizeRemapConst(OptContext, VecIndices[0]); RegTypeBuff[0] = VVM_RT_CONST; } if (Instruction->NumInputRegisters > 1 && (ConstRegFlags & 2)) { RegUseBuff[1] = VectorVMOptimizeRemapConst(OptContext, VecIndices[1]); RegTypeBuff[1] = VVM_RT_CONST; } if (Instruction->NumInputRegisters > 2 && (ConstRegFlags & 4)) { RegUseBuff[2] = VectorVMOptimizeRemapConst(OptContext, VecIndices[2]); RegTypeBuff[2] = VVM_RT_CONST; } //outputs are common RegUseBuff[Instruction->NumInputRegisters] = VecIndices[Instruction->NumInputRegisters]; RegTypeBuff[Instruction->NumInputRegisters] = VVM_RT_TEMPREG; OptContext->Intermediate.NumRegistersUsed += Instruction->NumInputRegisters + Instruction->NumOutputRegisters; }
1030 Если (NumExtFns > 0)
1032   Записывает в OptContext->ExtFnTable значение (FVectorVMExtFunctionData *)OptContext->Init.ReallocFn(nullptr, sizeof(FVectorVMExtFunctionData) * NumExtFns, __FILE__, __LINE__)
1033   Если (OptContext->ExtFnTable == nullptr)
1035     Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ExternalFunction | VVMOptErr_Fatal)
1037   Цикл — for (int i = 0; i < NumExtFns; ++i)
1039     Записывает в OptContext->ExtFnTable[i].NumInputs значение ExtFnIOData[i].NumInputs
1040     Записывает в OptContext->ExtFnTable[i].NumOutputs значение ExtFnIOData[i].NumOutputs
1042   Записывает в OptContext->NumExtFns значение NumExtFns
1044 Иначе
1046   Записывает в OptContext->ExtFnTable значение nullptr
1047   Записывает в OptContext->NumExtFns значение 0
1048   Записывает в OptContext->MaxExtFnRegisters значение 0
1054 Если (OptContext->NumConstsRemapped > OptContext->NumConstsAlloced)
1056   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ConstRemap | VVMOptErr_Fatal)
1058 Если (OptContext->NumConstsRemapped < OptContext->NumConstsAlloced && OptContext->ConstRemap[1][OptContext->NumConstsRemapped] != 0xFFFF)
1060   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ConstRemap | VVMOptErr_Fatal)
1062 Цикл — for (int i = 0; i < OptContext->NumConstsRemapped; ++i)
1064   Если (OptContext->ConstRemap[1][i] >= OptContext->NumConstsAlloced)
1066     Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ConstRemap | VVMOptErr_Fatal)
1068   Если (OptContext->ConstRemap[0][OptContext->ConstRemap[1][i]] != i)
1070     Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_ConstRemap | VVMOptErr_Fatal)
1074 Если (OptContext->Intermediate.NumRegistersUsed >= 0xFFFF)
1076   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_RegisterUsage | VVMOptErr_Fatal)
1081 Записывает в OptContext->Intermediate.SSARegisterUsageBuffer значение (uint16 *)OptContext->Init.ReallocFn(nullptr, sizeof(uint16) * NumRegisterUsageAlloced, __FILE__, __LINE__)
1082 Если (OptContext->Intermediate.SSARegisterUsageBuffer == nullptr)
1084   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_InputMergeBuffer | VVMOptErr_Fatal)
1088 Объявляет — uint16 NumSSARegistersUsed = 0;
1089 Объявляет — bool Step6_InstructionsRemovedRun = false;
1092 Операция — Step5_SSA: FMemory::Memcpy(OptContext->Intermediate.SSARegisterUsageBuffer, OptContext->Intermediate.RegisterUsageBuffer, sizeof(uint16) * OptContext->Intermediate.NumRegistersUsed);
1095 Записывает в NumSSARegistersUsed значение 0
1096 Объявляет — uint16 SSARegCount = 0;
1097 Цикл — for (uint32 OutputInsIdx = 0; OutputInsIdx < OptContext->Intermediate.NumInstructions; ++OutputInsIdx)
1099   Объявляет — FVectorVMOptimizeInstruction *OutputIns = OptContext->Intermediate.Instructions + OutputInsIdx;
1101   Цикл — for (int j = 0; j < OutputIns->NumOutputRegisters; ++j)
1103     Объявляет — uint16 RegIdx = OutputIns->RegPtrOffset + OutputIns->NumInputRegisters + j;
1104     Объявляет — uint16 OutReg = OptContext->Intermediate.RegisterUsageBuffer[RegIdx];
1105     Объявляет — uint8 RegType = OptContext->Intermediate.RegisterUsageType[RegIdx];
1106     Если (OutReg != 0xFFFF && RegType == VVM_RT_TEMPREG)
1108       Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[OutputIns->RegPtrOffset + OutputIns->NumInputRegisters + j] значение SSARegCount
1109       Объявляет — int LastUsedAsInputInsIdx = -1;
1111       Цикл — for (uint32 InputInsIdx = OutputInsIdx + 1; InputInsIdx < OptContext->Intermediate.NumInstructions; ++InputInsIdx)
1113         Объявляет — FVectorVMOptimizeInstruction *InputIns = OptContext->Intermediate.Instructions + InputInsIdx;
1116         Цикл — for (int ii = 0; ii < InputIns->NumOutputRegisters; ++ii)
1118           Если (OptContext->Intermediate.RegisterUsageBuffer[InputIns->RegPtrOffset + InputIns->NumInputRegisters + ii] == OutReg)
1121             Операция — ++SSARegCount
1122             Вызывает check(SSARegCount <= OptContext->Intermediate.NumRegistersUsed)
1123             Переходит к метке — goto DoneThisOutput;
1128         Цикл — for (int ii = 0; ii < InputIns->NumInputRegisters; ++ii)
1130           Если (OptContext->Intermediate.RegisterUsageBuffer[InputIns->RegPtrOffset + ii] == OutReg)
1132             Если (InputIns->OpCat == EVectorVMOpCategory::Output)
1134               Если (OutputIns->OpCode == EVectorVMOp::acquireindex)
1136                 Если (j == ii)
1138                   Вызывает check(j == 0)
1144                   Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[InputIns->RegPtrOffset + j] значение SSARegCount
1145                   Записывает в LastUsedAsInputInsIdx значение InputInsIdx
1148               Иначе
1150                 Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[InputIns->RegPtrOffset + 1] значение SSARegCount
1151                 Записывает в LastUsedAsInputInsIdx значение InputInsIdx
1154             Иначе
1156               Записывает в LastUsedAsInputInsIdx значение InputInsIdx
1157               Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[InputIns->RegPtrOffset + ii] значение SSARegCount
1162       Если (LastUsedAsInputInsIdx != -1)
1164         Операция — ++SSARegCount
1166       Иначе
1170         Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[OutputIns->RegPtrOffset + OutputIns->NumInputRegisters + j] значение 0xFFFF
1173     Иначе
1175       Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[OutputIns->RegPtrOffset + OutputIns->NumInputRegisters + j] значение 0xFFFF
1177     Операция — DoneThisOutput: ;
1180 Если (SSARegCount >= 0xFFFF)
1182   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_SSARemap | VVMOptErr_Overflow)
1184 Записывает в NumSSARegistersUsed значение SSARegCount
1188 Если (!Step6_InstructionsRemovedRun)
1190   Объявляет — int NumRemovedInstructions = 0;
1191   Объявляет — int NumRemovedInstructionsThisTime;
1192   Объявляет — int SanityCount = 0;
1193   Тело цикла — do
1196     Записывает в NumRemovedInstructionsThisTime значение 0
1197     Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
1199       Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
1200       Если (Ins->OpCat == EVectorVMOpCategory::Op)
1202         Цикл — for (int OutputIdx = 0; OutputIdx < Ins->NumOutputRegisters; ++OutputIdx)
1204           Объявляет — uint16 RegIdx = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + Ins->NumInputRegisters + OutputIdx];
1205           Цикл — for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j)
1207             Объявляет — FVectorVMOptimizeInstruction *Ins2 = OptContext->Intermediate.Instructions + j;
1208             Цикл — for (int k = 0; k < Ins2->NumInputRegisters; ++k)
1210               Если (OptContext->Intermediate.RegisterUsageType[Ins2->RegPtrOffset + k] == VVM_RT_TEMPREG)
1212                 Объявляет — uint16 RegIdx2 = OptContext->Intermediate.SSARegisterUsageBuffer[Ins2->RegPtrOffset + k];
1213                 Если (RegIdx == RegIdx2)
1215                   Переходит к метке — goto InstructionRequired;
1222         Вызывает FMemory::Memmove(OptContext->Intermediate.Instructions + i, OptContext->Intermediate.Instructions + i + 1, sizeof(FVectorVMOptimizeInstruction) * (OptContext->Intermediate.NumInstructions - i - 1))
1223         Операция — ++NumRemovedInstructionsThisTime
1224         Операция — ++NumRemovedInstructions
1225         Операция — --OptContext->Intermediate.NumInstructions
1226         Записывает в i значение 0
1228         Операция — InstructionRequired: ;
1231     Если (++SanityCount >= 16384)
1233       Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_RedundantInstruction)
1193   Условие продолжения — (NumRemovedInstructionsThisTime > 0)
1237   Записывает в Step6_InstructionsRemovedRun значение true
1238   Если (NumRemovedInstructions > 0)
1241     Переходит к метке — goto Step5_SSA;
1247 Цикл — for (uint32 CastInsIdx = 0; CastInsIdx < OptContext->Intermediate.NumInstructions; ++CastInsIdx)
1249   Объявляет — FVectorVMOptimizeInstruction *CastIns = OptContext->Intermediate.Instructions + CastInsIdx;
1250   Если (CastIns->OpCode == EVectorVMOp::iasf || CastIns->OpCode == EVectorVMOp::fasi)
1252     Объявляет — uint16 CastInputSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[CastIns->RegPtrOffset + 0];
1253     Объявляет — uint16 CastOutputSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[CastIns->RegPtrOffset + 1];
1254     Объявляет — uint16 CastInputReg = OptContext->Intermediate.RegisterUsageBuffer[CastIns->RegPtrOffset + 0];
1255     Объявляет — uint16 CastOutputReg = OptContext->Intermediate.RegisterUsageBuffer[CastIns->RegPtrOffset + 1];
1256     Объявляет — uint8 CastInputRegType = OptContext->Intermediate.RegisterUsageType[CastIns->RegPtrOffset + 0];
1257     Объявляет — uint8 CastOutputRegType = OptContext->Intermediate.RegisterUsageType[CastIns->RegPtrOffset + 1];
1258     Цикл — for (uint32 InsIdx = CastInsIdx + 1; InsIdx < OptContext->Intermediate.NumInstructions; ++InsIdx)
1260       Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + InsIdx;
1261       Цикл — for (int i = 0; i < Ins->NumInputRegisters; ++i)
1263         Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + i];
1264         Объявляет — uint16 Reg = OptContext->Intermediate.RegisterUsageBuffer [Ins->RegPtrOffset + i];
1265         Объявляет — uint8 RegType = OptContext->Intermediate.RegisterUsageType [Ins->RegPtrOffset + i];
1266         Если (SSAReg == CastOutputSSAReg && RegType == CastOutputRegType)
1268           Вызывает check(RegType == VVM_RT_TEMPREG)
1269           Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + i] значение CastInputSSAReg
1270           Записывает в OptContext->Intermediate.RegisterUsageBuffer [Ins->RegPtrOffset + i] значение CastInputReg
1271           Записывает в OptContext->Intermediate.RegisterUsageType [Ins->RegPtrOffset + i] значение CastInputRegType
1276     Вызывает FMemory::Memmove(OptContext->Intermediate.Instructions + CastInsIdx, OptContext->Intermediate.Instructions + CastInsIdx + 1, sizeof(FVectorVMOptimizeInstruction) * (OptContext->Intermediate.NumInstructions - CastInsIdx - 1))
1277     Операция — --OptContext->Intermediate.NumInstructions
1278     Операция — --CastInsIdx
1282 Объявляет — int OnePastLastInputIdx = -1;
1284 Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
1286   Объявляет — FVectorVMOptimizeInstruction *InputIns = OptContext->Intermediate.Instructions + i;
1287   Если (InputIns->OpCat != EVectorVMOpCategory::Input)
1289     Переходит к следующей итерации — continue;
1291   Записывает в OnePastLastInputIdx значение i + 1
1292   Объявляет — uint16 InputSSARegIdx = OptContext->Intermediate.SSARegisterUsageBuffer[InputIns->RegPtrOffset];
1294   Цикл — for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j)
1296     Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + j;
1297     Выбор ветви — switch (Ins->OpCat)
1299       Ветка EVectorVMOpCategory::Input
1300       Ветка EVectorVMOpCategory::Other
1301       Ветка EVectorVMOpCategory::Stat
1302         Выходит из ближайшего цикла или switch — break;
1303       Ветка EVectorVMOpCategory::Output
1304         Если (OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + 1] == VVM_RT_TEMPREG && OptContext->Intermediate.SSARegisterUsageBuffer[InputIns->RegPtrOffset] == OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + 1])
1307           Вызывает check(InputIns->Index == i)
1308           Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + 1] значение InputIns->Index
1309           Записывает в OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + 1] значение VVM_RT_INPUT
1312           Если (InputIns->OpCode == EVectorVMOp::inputdata_half && Ins->OpCode == EVectorVMOp::outputdata_float)
1314             Записывает в Ins->OpCode значение EVectorVMOp::outputdata_float_from_half
1316           Иначе
1316             Если (InputIns->OpCode == EVectorVMOp::inputdata_half && Ins->OpCode == EVectorVMOp::outputdata_half)
1318               Записывает в Ins->OpCode значение EVectorVMOp::outputdata_half_from_half
1321         Выходит из ближайшего цикла или switch — break;
1322       Ветка default
1324         Цикл — for (int k = 0; k < Ins->NumInputRegisters; ++k)
1326           Объявляет — uint16 RegPtrOffset = Ins->RegPtrOffset + k;
1327           Объявляет — uint16 SSAIdx = OptContext->Intermediate.SSARegisterUsageBuffer[RegPtrOffset];
1328           Если (SSAIdx == InputSSARegIdx && OptContext->Intermediate.RegisterUsageType[RegPtrOffset] == VVM_RT_TEMPREG)
1330             Если (InputIns->OpCode == EVectorVMOp::inputdata_half || InputIns->OpCode == EVectorVMOp::inputdata_noadvance_half)
1333               Объявляет — bool FoundExistingHalfToFloatInstruction = false;
1334               Цикл — for (int ii = (int)j - 1; ii >= 0; --ii)
1336                 Объявляет — FVectorVMOptimizeInstruction *HalfToFloatIns = OptContext->Intermediate.Instructions + ii;
1337                 Если (HalfToFloatIns->OpCode == EVectorVMOp::half_to_float)
1339                   Вызывает check(OptContext->Intermediate.RegisterUsageType[HalfToFloatIns->RegPtrOffset + 1] == VVM_RT_TEMPREG)
1340                   Объявляет — uint16 HalfFloatOutputSSA = OptContext->Intermediate.SSARegisterUsageBuffer[HalfToFloatIns->RegPtrOffset + 1];
1341                   Если (SSAIdx == HalfFloatOutputSSA)
1343                     Записывает в FoundExistingHalfToFloatInstruction значение true
1344                     Выходит из ближайшего цикла или switch — break;
1348               Если (!FoundExistingHalfToFloatInstruction)
1350                 Объявляет — FVectorVMOptimizeInstruction *Instruction = VVMPushNewInstruction(OptContext, EVectorVMOp::half_to_float);
1351                 Вызывает VVMEnsureRegAlloced(OptContext, true, &NumRegisterUsageAlloced, 8)
1353                 Если (Instruction == nullptr)
1354                   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_Instructions | VVMOptErr_Fatal)
1356                 Записывает в Instruction->RegPtrOffset значение OptContext->Intermediate.NumRegistersUsed
1357                 Объявляет — uint32 PrevNumRegistersAlloced = NumRegisterUsageAlloced;
1359                 Вызывает VVMPushRegUsage(InputIns->Index, VVM_RT_INPUT, 0)
1360                 Вызывает VVMPushRegUsage(OptContext->Intermediate.RegisterUsageBuffer[RegPtrOffset], VVM_RT_TEMPREG, 1)
1362                 Если (NumRegisterUsageAlloced > PrevNumRegistersAlloced)
1364                   Записывает в OptContext->Intermediate.SSARegisterUsageBuffer значение (uint16 *)OptContext->Init.ReallocFn(OptContext->Intermediate.SSARegisterUsageBuffer, sizeof(uint16) * NumRegisterUsageAlloced, __FILE__, __LINE__)
1365                   Если (OptContext->Intermediate.SSARegisterUsageBuffer == nullptr)
1367                     Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_Instructions | VVMOptErr_Fatal)
1370                 Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[Instruction->RegPtrOffset] значение InputIns->Index
1371                 Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[Instruction->RegPtrOffset + 1] значение OptContext->Intermediate.SSARegisterUsageBuffer[RegPtrOffset]
1373                 Объявляет — FVectorVMOptimizeInstruction TempIns = *Instruction;
1376                 Вызывает FMemory::Memmove(Ins + 1, Ins, sizeof(FVectorVMOptimizeInstruction) * (OptContext->Intermediate.NumInstructions - j))
1377                 Записывает в *Ins значение TempIns
1378                 Операция — ++j
1381             Иначе
1383               Записывает в OptContext->Intermediate.SSARegisterUsageBuffer[RegPtrOffset] значение InputIns->Index
1384               Записывает в OptContext->Intermediate.RegisterUsageType[RegPtrOffset] значение VVM_RT_INPUT
1388         Выходит из ближайшего цикла или switch — break;
1392 Если (OnePastLastInputIdx == -1)
1394   Записывает в OnePastLastInputIdx значение 0
1396 Цикл с условием — while (OnePastLastInputIdx != -1 && OptContext->Intermediate.NumInstructions != 0 && (uint32)OnePastLastInputIdx < OptContext->Intermediate.NumInstructions - 1 && OptContext->Intermediate.Instructions[OnePastLastInputIdx].OpCat == EVectorVMOpCategory::Stat)
1398   Операция — ++OnePastLastInputIdx
1403 Объявляет — int NumParentInstructions = FMath::Max(NumSSARegistersUsed, (uint16)OptContext->Intermediate.NumRegistersUsed);
1404 Объявляет — int NumParentInstructions4Aligned = (int)(((uint32)NumParentInstructions + 3) & ~3);
1406 Записывает в OptContext->Intermediate.ParentInstructionIdx значение (uint16 *)OptContext->Init.ReallocFn(nullptr, sizeof(uint16) * (NumParentInstructions4Aligned + OptContext->Intermediate.NumRegistersUsed * 2 + 4), __FILE__, __LINE__)
1407 Вызывает VVMSetParentInstructionIndices(OptContext)
1409 Объявляет — uint16 *InstructionIdxStack = OptContext->Intermediate.ParentInstructionIdx + NumParentInstructions4Aligned;
1411 Объявляет — int LowestInstructionIdxForAcquireIdx = OnePastLastInputIdx;
1414 Объявляет — int NumAcquireIndexInstructions = 0;
1415 Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
1417   Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
1418   Если (Ins->OpCode == EVectorVMOp::acquireindex)
1420     Операция — ++NumAcquireIndexInstructions
1421     Объявляет — int AcquireIndexInstructionIdx = i;
1422     Объявляет — int NumInstructions = VVMGetInstructionDependencyChain(OptContext, OptContext->Intermediate.Instructions + AcquireIndexInstructionIdx, InstructionIdxStack);
1425     Цикл — for (int j = 0; j < NumInstructions; ++j)
1427       Если (InstructionIdxStack[j] > LowestInstructionIdxForAcquireIdx)
1429         Объявляет — FVectorVMOptimizeInstruction TempIns = OptContext->Intermediate.Instructions[InstructionIdxStack[j]];
1430         Если (TempIns.OpCode == EVectorVMOp::external_func_call)
1432           Цикл — for (int k = LowestInstructionIdxForAcquireIdx; k < InstructionIdxStack[j]; ++k)
1434             Если (OptContext->Intermediate.Instructions[k].OpCode == EVectorVMOp::external_func_call)
1436               Записывает в LowestInstructionIdxForAcquireIdx значение k + 1
1440         Вызывает FMemory::Memmove(OptContext->Intermediate.Instructions + LowestInstructionIdxForAcquireIdx + 1, OptContext->Intermediate.Instructions + LowestInstructionIdxForAcquireIdx, sizeof(FVectorVMOptimizeInstruction) * (InstructionIdxStack[j] - LowestInstructionIdxForAcquireIdx))
1441         Записывает в OptContext->Intermediate.Instructions[LowestInstructionIdxForAcquireIdx] значение TempIns
1442         Вызывает VVMSetParentInstructionIndices(OptContext)
1444       Записывает в LowestInstructionIdxForAcquireIdx значение LowestInstructionIdxForAcquireIdx + 1
1447     Если (LowestInstructionIdxForAcquireIdx < AcquireIndexInstructionIdx)
1449       Объявляет — FVectorVMOptimizeInstruction TempIns = OptContext->Intermediate.Instructions[AcquireIndexInstructionIdx];
1450       Вызывает FMemory::Memmove(OptContext->Intermediate.Instructions + LowestInstructionIdxForAcquireIdx + 1, OptContext->Intermediate.Instructions + LowestInstructionIdxForAcquireIdx, sizeof(FVectorVMOptimizeInstruction) * (AcquireIndexInstructionIdx - LowestInstructionIdxForAcquireIdx))
1451       Записывает в OptContext->Intermediate.Instructions[LowestInstructionIdxForAcquireIdx++] значение TempIns
1452       Вызывает VVMSetParentInstructionIndices(OptContext)
1459 Цикл — for (uint32 OutputInsIdx = 0; OutputInsIdx < OptContext->Intermediate.NumInstructions; ++OutputInsIdx)
1461   Объявляет — FVectorVMOptimizeInstruction *OutputIns = OptContext->Intermediate.Instructions + OutputInsIdx;
1462   Если (OutputIns->OpCat == EVectorVMOpCategory::Output)
1464     Объявляет — uint32 OutputInsertionIdx = 0xFFFFFFFF;
1465     Объявляет — uint16 IdxReg = OptContext->Intermediate.SSARegisterUsageBuffer[OutputIns->RegPtrOffset];
1466     Объявляет — uint16 SrcReg = OptContext->Intermediate.SSARegisterUsageBuffer[OutputIns->RegPtrOffset + 1];
1467     Объявляет — uint16 SrcType = OptContext->Intermediate.RegisterUsageType[OutputIns->RegPtrOffset + 1];
1469     Объявляет — int AcquireIdxIns = OptContext->Intermediate.ParentInstructionIdx[IdxReg];
1470     Цикл — for (int i = (int)OutputInsIdx - 1; i >= AcquireIdxIns; --i)
1472       Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
1473       Цикл — for (int j = 0; j < Ins->NumInputRegisters + Ins->NumOutputRegisters; ++j)
1475         Если (OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + j] == SrcReg)
1477           Записывает в OutputInsertionIdx значение i + 1
1478           Переходит к метке — goto done_finding_output_src_instruction;
1482     Операция — done_finding_output_src_instruction: if (OutputInsertionIdx != 0xFFFFFFFF && OutputInsertionIdx < OptContext->Intermediate.NumInstructions - 1) { if (OutputInsIdx > OutputInsertionIdx) { uint32 NumInstructionsToMove = OutputInsIdx - OutputInsertionIdx; FVectorVMOptimizeInstruction TempIns = *OutputIns; FMemory::Memmove(OptContext->Intermediate.Instructions + OutputInsertionIdx + 1, OptContext->Intermediate.Instructions + OutputInsertionIdx, sizeof(FVectorVMOptimizeInstruction) * NumInstructionsToMove); OptContext->Intermediate.Instructions[OutputInsertionIdx] = TempIns; VVMSetParentInstructionIndices(OptContext); } }
1499 Объявляет — uint16 LastSwapInstructionIdx = 0xFFFF;
1500 Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
1502   Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
1503   Объявляет — uint16 SkipInstructionSwap = LastSwapInstructionIdx;
1504   Записывает в LastSwapInstructionIdx значение 0xFFFF
1505   Если (Ins->OpCat == EVectorVMOpCategory::Op)
1507     Если (!VVMDoesInstructionHaveDependencies(OptContext, OptContext->Intermediate.Instructions + i))
1510       Цикл — for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j)
1512         Если (VVMIsInstructionDependentOnInstruction(OptContext, OptContext->Intermediate.Instructions + j, InstructionIdxStack, i))
1514           Если (j > i + 1 && j != SkipInstructionSwap)
1516             Вызывает check(i == OptContext->Intermediate.ParentInstructionIdx[OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + Ins->NumInputRegisters]])
1517             Объявляет — FVectorVMOptimizeInstruction TempIns = *Ins;
1518             Вызывает FMemory::Memmove(Ins, Ins + 1, sizeof(FVectorVMOptimizeInstruction) * (j - i - 1))
1519             Записывает в OptContext->Intermediate.Instructions[j - 1] значение TempIns
1520             Записывает в LastSwapInstructionIdx значение j
1521             Операция — --i
1522             Вызывает VVMSetParentInstructionIndices(OptContext)
1524           Выходит из ближайшего цикла или switch — break;
1534 Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
1536   Объявляет — FVectorVMOptimizeInstruction *InsStart = OptContext->Intermediate.Instructions + i;
1537   Если (InsStart->OpCat == EVectorVMOpCategory::Output)
1539     Цикл — for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j)
1541       Объявляет — FVectorVMOptimizeInstruction *InsEnd = OptContext->Intermediate.Instructions + j;
1542       Если (InsEnd->OpCat != EVectorVMOpCategory::Output)
1544         Если (j - i > 1)
1547           Объявляет — int StartInstructionIdx = i;
1548           Объявляет — int LastInstructionIdx = j - 1;
1549           Объявляет — int NumInstructions = j - i;
1550           Объявляет — FVectorVMOptimizeInstruction *StartInstruction = OptContext->Intermediate.Instructions + StartInstructionIdx;
1552           Объявляет — bool sorted = false;
1553           Цикл с условием — while (!sorted)
1555             Записывает в sorted значение true
1556             Цикл — for (int k = 0; k < NumInstructions - 1; ++k)
1558               Объявляет — FVectorVMOptimizeInstruction *Ins0 = StartInstruction + k;
1559               Объявляет — FVectorVMOptimizeInstruction *Ins1 = Ins0 + 1;
1560               Объявляет — uint64 Key0 = VVMOutputInsGetSortKey(OptContext->Intermediate.SSARegisterUsageBuffer, Ins0);
1561               Объявляет — uint64 Key1 = VVMOutputInsGetSortKey(OptContext->Intermediate.SSARegisterUsageBuffer, Ins1);
1563               Если (Key1 < Key0)
1565                 Объявляет — FVectorVMOptimizeInstruction Temp = *Ins0;
1566                 Записывает в *Ins0 значение *Ins1
1567                 Записывает в *Ins1 значение Temp
1568                 Записывает в sorted значение false
1573           Записывает в i значение j
1575         Выходит из ближайшего цикла или switch — break;
1582 Объявляет — bool ChangedMergedIns = false;
1585 Операция — struct FMergableOp { uint32 InsIdx0; uint32 InsIdx1; int Type; }
1591 Объявляет — TArray<FMergableOp> MergableOps;
1592 Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
1594   Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
1595   Объявляет — int InsMergeIdx = -1;
1596   Если (Ins->OpCode == EVectorVMOp::exec_index)
1599     Объявляет — uint16 ExecSSARegIdx = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset];
1600     Цикл — for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j)
1602       Объявляет — FVectorVMOptimizeInstruction *Ins2 = OptContext->Intermediate.Instructions + j;
1603       Цикл — for (int k = 0; k < Ins2->NumInputRegisters; ++k)
1606         Если (OptContext->Intermediate.RegisterUsageType[Ins2->RegPtrOffset + k] != VVM_RT_TEMPREG)
1608           Переходит к следующей итерации — continue;
1610         Объявляет — uint16 InputSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins2->RegPtrOffset + k];
1611         Если (InputSSAReg == ExecSSARegIdx)
1613           Если (Ins2->OpCode == EVectorVMOp::i2f || Ins2->OpCode == EVectorVMOp::addi)
1615             Если (InsMergeIdx == -1)
1617               Записывает в InsMergeIdx значение (int)j
1618               Выходит из ближайшего цикла или switch — break;
1620             Иначе
1622               Записывает в InsMergeIdx значение -1
1623               Переходит к метке — goto ExecIdxCannotMerge;
1626           Иначе
1628             Записывает в InsMergeIdx значение -1
1629             Переходит к метке — goto ExecIdxCannotMerge;
1634     Если (InsMergeIdx != -1)
1636       Объявляет — FMergableOp MergableOp;
1637       Записывает в MergableOp.InsIdx0 значение i
1638       Записывает в MergableOp.InsIdx1 значение InsMergeIdx
1639       Записывает в MergableOp.Type значение 0
1640       Вызывает MergableOps.Add(MergableOp)
1642     Операция — ExecIdxCannotMerge: ;
1644   Иначе
1644     Если (Ins->OpCat == EVectorVMOpCategory::Op)
1647       Объявляет — FVectorVMOptimizeInstruction *Ins2 = OptContext->Intermediate.Instructions + 1;
1648       Если (Ins2->OpCat == EVectorVMOpCategory::Op)
1650         Если (Ins->NumInputRegisters == Ins2->NumInputRegisters)
1652           Цикл — for (int k = 0; k < Ins->NumInputRegisters; ++k)
1654             Если (OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + k] == VVM_RT_TEMPREG && OptContext->Intermediate.RegisterUsageType[Ins2->RegPtrOffset + k] == VVM_RT_TEMPREG)
1656               Если (OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + k] != OptContext->Intermediate.SSARegisterUsageBuffer[Ins2->RegPtrOffset + k])
1658                 Записывает в InsMergeIdx значение -1
1659                 Переходит к метке — goto SameInputOpCannotMerge;
1663           Записывает в InsMergeIdx значение i + 1
1664           Выходит из ближайшего цикла или switch — break;
1668       Если (InsMergeIdx != -1)
1670         Объявляет — FMergableOp MergableOp;
1671         Записывает в MergableOp.InsIdx0 значение InsMergeIdx
1672         Записывает в MergableOp.InsIdx1 значение i
1673         Записывает в MergableOp.Type значение -1
1674         Вызывает MergableOps.Add(MergableOp)
1675         Переходит к следующей итерации — continue;
1677       Операция — SameInputOpCannotMerge: //loop for ops where the output of one is the input of another for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j) { FVectorVMOptimizeInstruction *Ins2 = OptContext->Intermediate.Instructions + j; if (Ins2->OpCat == EVectorVMOpCategory::Op) { if (Ins2->NumInputRegisters < 4) { bool InputRegMatches[4] = { }; int RegMatchCount = 0; for (int k = 0; k < Ins->NumOutputRegisters; ++k) { uint16 OutSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + Ins->NumInputRegisters + k]; if (OptContext->Intermediate.RegisterUsageType[Ins->RegPtrOffset + Ins->NumInputRegisters + k] == VVM_RT_TEMPREG) { for (int ii = 0; ii < Ins2->NumInputRegisters; ++ii) { if (OptContext->Intermediate.RegisterUsageType[Ins2->RegPtrOffset + ii] == VVM_RT_TEMPREG) { uint16 InSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins2->RegPtrOffset + ii]; if (OutSSAReg == InSSAReg) { InputRegMatches[ii] = true; if (RegMatchCount == 0) { RegMatchCount = (1 << ii); } else { //could be something like mul(a, a), and we can't merge
													//with the previous instruction since the two inputs
													//are the same and need to be computed.  This case is very
													//rare so there's no reason to create a specific instruction //to deal with it. goto CannotMergeInstructions; } } } } } } if (RegMatchCount > 0) { bool CanMergeInstructions = true; //first check to make sure the output of the first instruction isn't used elsewhere
								for (uint32 k = j + 1; k < OptContext->Intermediate.NumInstructions; ++k)
								{
									FVectorVMOptimizeInstruction *Ins3 = OptContext->Intermediate.Instructions + k;
									for (int ii = 0; ii < Ins->NumOutputRegisters; ++ii)
									{
										uint16 OutSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + Ins->NumInputRegisters + ii];
										for (int jj = 0; jj < Ins3->NumInputRegisters; ++jj)
										{
											uint16 InSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins3->RegPtrOffset + jj];
											uint16 InSSAType = OptContext->Intermediate.RegisterUsageType[Ins3->RegPtrOffset + jj];
											//these instruction may be technically mergable, but there's no reason to do it given //the output of the first instruction is used again. if (InSSAType == VVM_RT_TEMPREG && OutSSAReg == InSSAReg) { CanMergeInstructions = false; goto CannotMergeInstructions; } } } } if (j == i + 1) { //easy mode, the instructions follow each other so they can be merged } else { //if the instructions in between the two we're trying to merge require the first one as //input, or if the second instruction requires one of the in-between instructions as //input then we cannot merge these instructions for (uint32 k = i + 1; k < j; ++k) { FVectorVMOptimizeInstruction *Ins_InBetween = OptContext->Intermediate.Instructions + k; //check to see if the output from the first instruction is needed for this in-between instruction for (int oi = 0; oi < Ins_InBetween->NumOutputRegisters; ++oi) { uint16 OutSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset + Ins->NumInputRegisters + oi]; for (int ii = 0; ii < Ins_InBetween->NumInputRegisters; ++ii) { uint16 InSSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[Ins_InBetween->RegPtrOffset + ii]; if (OutSSAReg == InSSAReg) { CanMergeInstructions = false; goto CannotMergeInstructions; } } } } } if (CanMergeInstructions) { FMergableOp MergableOp; MergableOp.InsIdx0 = i; MergableOp.InsIdx1 = j; MergableOp.Type = RegMatchCount; MergableOps.Add(MergableOp); } } CannotMergeInstructions: ; } } }
1789 Операция — # define VVMDeclareRegs() uint16* Ins0Regs = OptContext->Intermediate.RegisterUsageBuffer + Ins0->RegPtrOffset; \ uint16* Ins1Regs = OptContext->Intermediate.RegisterUsageBuffer + Ins1->RegPtrOffset; \ uint16* Ins0SSA = OptContext->Intermediate.SSARegisterUsageBuffer + Ins0->RegPtrOffset; \ uint16* Ins1SSA = OptContext->Intermediate.SSARegisterUsageBuffer + Ins1->RegPtrOffset; \ uint8* Ins0Type = OptContext->Intermediate.RegisterUsageType + Ins0->RegPtrOffset; \ uint8* Ins1Type = OptContext->Intermediate.RegisterUsageType + Ins1->RegPtrOffset;
1795 Операция — # define VVMCreateNewRegVars(NumNewRegs) VVMEnsureRegAlloced(OptContext, true, &NumRegisterUsageAlloced, (NumNewRegs)); \ VVMDeclareRegs(); \ uint16 *NewRegs = OptContext->Intermediate.RegisterUsageBuffer + OptContext->Intermediate.NumRegistersUsed; \ uint16 *NewSSA = OptContext->Intermediate.SSARegisterUsageBuffer + OptContext->Intermediate.NumRegistersUsed; \ uint8 *NewType = OptContext->Intermediate.RegisterUsageType + OptContext->Intermediate.NumRegistersUsed; \ uint16 NewRegPtrOffset = OptContext->Intermediate.NumRegistersUsed; \ OptContext->Intermediate.NumRegistersUsed += (NumNewRegs);
1802 Операция — # define VVMSetRegsFrom0(NewIdx, OrigIdx) NewSSA[NewIdx] = Ins0SSA[OrigIdx]; \ NewRegs[NewIdx] = Ins0Regs[OrigIdx]; \ NewType[NewIdx] = Ins0Type[OrigIdx];
1805 Операция — # define VVMSetRegsFrom1(NewIdx, OrigIdx) NewSSA[NewIdx] = Ins1SSA[OrigIdx]; \ NewRegs[NewIdx] = Ins1Regs[OrigIdx]; \ NewType[NewIdx] = Ins1Type[OrigIdx];
1808 Операция — # define VVMRegMatch(Ins0RegIdx, Ins1RegIdx) (Ins0SSA[Ins0RegIdx] == Ins1SSA[Ins1RegIdx] && Ins0Type[Ins0RegIdx] == Ins1Type[Ins1RegIdx])
1812 Операция — # define VVMSetMergedIns(NewIns, NumInputs_, NumOutputs_) Ins0->InsMergedIdx = MergableOps[i].InsIdx1; \ Ins1->NumInputRegisters = NumInputs_; \ Ins1->NumOutputRegisters = NumOutputs_; \ Ins1->OpCode = NewIns; \ Ins1->RegPtrOffset = NewRegPtrOffset;
1817 Цикл — for (int i = 0; i < MergableOps.Num(); ++i)
1819   Объявляет — FVectorVMOptimizeInstruction *Ins0 = OptContext->Intermediate.Instructions + MergableOps[i].InsIdx0;
1820   Объявляет — FVectorVMOptimizeInstruction *Ins1 = OptContext->Intermediate.Instructions + MergableOps[i].InsIdx1;
1821   Если (Ins0->InsMergedIdx != -1 || Ins1->InsMergedIdx != -1)
1823     Переходит к следующей итерации — continue;
1825   Если (MergableOps[i].Type == 0)
1827     Если (Ins0->OpCode == EVectorVMOp::exec_index && Ins1->OpCode == EVectorVMOp::i2f)
1829       Вызывает VVMCreateNewRegVars(1)
1830       Вызывает VVMSetRegsFrom1(0, 1)
1831       Вызывает VVMSetMergedIns(EVectorVMOp::exec_indexf, 0, 1)
1833     Иначе
1833       Если (Ins0->OpCode == EVectorVMOp::exec_index && Ins1->OpCode == EVectorVMOp::addi)
1835         Вызывает VVMCreateNewRegVars(2)
1836         Если (!(VVMRegMatch(1, 0) && VVMRegMatch(1, 1)))
1838           Если (VVMRegMatch(0, 0))
1840             Вызывает VVMSetRegsFrom1(0, 1)
1842           Иначе
1844             Вызывает VVMSetRegsFrom1(0, 0)
1846           Вызывает VVMSetRegsFrom1(1, 2)
1847           Вызывает VVMSetMergedIns(EVectorVMOp::exec_index_addi, 1, 1)
1851   Иначе
1851     Если (MergableOps[i].Type == 1 && Ins1->OpCode == EVectorVMOp::select)
1853       Объявляет — EVectorVMOp NewOpCode = EVectorVMOp::done;
1854       Объявляет — bool ReverseInputs = false;
1855       Выбор ветви — switch (Ins0->OpCode)
1857         Ветка EVectorVMOp::cmplt
1857           Записывает в NewOpCode значение EVectorVMOp::cmplt_select
1857           Выходит из ближайшего цикла или switch — break;
1858         Ветка EVectorVMOp::cmple
1858           Записывает в NewOpCode значение EVectorVMOp::cmple_select
1858           Выходит из ближайшего цикла или switch — break;
1859         Ветка EVectorVMOp::cmpgt
1859           Записывает в NewOpCode значение EVectorVMOp::cmple_select
1859           Записывает в ReverseInputs значение true
1859           Выходит из ближайшего цикла или switch — break;
1860         Ветка EVectorVMOp::cmpge
1860           Записывает в NewOpCode значение EVectorVMOp::cmplt_select
1860           Записывает в ReverseInputs значение true
1860           Выходит из ближайшего цикла или switch — break;
1861         Ветка EVectorVMOp::cmpeq
1861           Записывает в NewOpCode значение EVectorVMOp::cmpeq_select
1861           Выходит из ближайшего цикла или switch — break;
1862         Ветка EVectorVMOp::cmpneq
1862           Записывает в NewOpCode значение EVectorVMOp::cmpeq_select
1862           Записывает в ReverseInputs значение true
1862           Выходит из ближайшего цикла или switch — break;
1863         Ветка EVectorVMOp::cmplti
1863           Записывает в NewOpCode значение EVectorVMOp::cmplti_select
1863           Выходит из ближайшего цикла или switch — break;
1864         Ветка EVectorVMOp::cmplei
1864           Записывает в NewOpCode значение EVectorVMOp::cmplei_select
1864           Выходит из ближайшего цикла или switch — break;
1865         Ветка EVectorVMOp::cmpgti
1865           Записывает в NewOpCode значение EVectorVMOp::cmplei_select
1865           Записывает в ReverseInputs значение true
1865           Выходит из ближайшего цикла или switch — break;
1866         Ветка EVectorVMOp::cmpgei
1866           Записывает в NewOpCode значение EVectorVMOp::cmplti_select
1866           Записывает в ReverseInputs значение true
1866           Выходит из ближайшего цикла или switch — break;
1867         Ветка EVectorVMOp::cmpeqi
1867           Записывает в NewOpCode значение EVectorVMOp::cmpeqi_select
1867           Выходит из ближайшего цикла или switch — break;
1868         Ветка EVectorVMOp::cmpneqi
1868           Записывает в NewOpCode значение EVectorVMOp::cmpeqi_select
1868           Записывает в ReverseInputs значение true
1868           Выходит из ближайшего цикла или switch — break;
1870       Если (NewOpCode != EVectorVMOp::done)
1872         Вызывает VVMCreateNewRegVars(5)
1873         Вызывает VVMSetRegsFrom0(0, 0)
1874         Вызывает VVMSetRegsFrom0(1, 1)
1875         Если (ReverseInputs)
1877           Вызывает VVMSetRegsFrom1(2, 2)
1878           Вызывает VVMSetRegsFrom1(3, 1)
1880         Иначе
1882           Вызывает VVMSetRegsFrom1(2, 1)
1883           Вызывает VVMSetRegsFrom1(3, 2)
1885         Вызывает VVMSetRegsFrom1(4, 3)
1886         Вызывает VVMSetMergedIns(NewOpCode, 4, 1)
1889     Иначе
1889       Если (MergableOps[i].Type >= 1 && (Ins1->OpCode == EVectorVMOp::logic_and || Ins1->OpCode == EVectorVMOp::logic_or))
1891         Объявляет — EVectorVMOp NewOpCode = EVectorVMOp::done;
1892         Выбор ветви — switch (Ins0->OpCode)
1894           Ветка EVectorVMOp::cmplt
1894             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmplt_logic_and : EVectorVMOp::cmplt_logic_or )
1894             Выходит из ближайшего цикла или switch — break;
1895           Ветка EVectorVMOp::cmple
1895             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmple_logic_and : EVectorVMOp::cmple_logic_or )
1895             Выходит из ближайшего цикла или switch — break;
1896           Ветка EVectorVMOp::cmpgt
1896             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpgt_logic_and : EVectorVMOp::cmpgt_logic_or )
1896             Выходит из ближайшего цикла или switch — break;
1897           Ветка EVectorVMOp::cmpge
1897             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpge_logic_and : EVectorVMOp::cmpge_logic_or )
1897             Выходит из ближайшего цикла или switch — break;
1898           Ветка EVectorVMOp::cmpeq
1898             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpeq_logic_and : EVectorVMOp::cmpeq_logic_or )
1898             Выходит из ближайшего цикла или switch — break;
1899           Ветка EVectorVMOp::cmpneq
1899             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpne_logic_and : EVectorVMOp::cmpne_logic_or )
1899             Выходит из ближайшего цикла или switch — break;
1900           Ветка EVectorVMOp::cmplti
1900             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmplti_logic_and : EVectorVMOp::cmplti_logic_or)
1900             Выходит из ближайшего цикла или switch — break;
1901           Ветка EVectorVMOp::cmplei
1901             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmplei_logic_and : EVectorVMOp::cmplei_logic_or)
1901             Выходит из ближайшего цикла или switch — break;
1902           Ветка EVectorVMOp::cmpgti
1902             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpgti_logic_and : EVectorVMOp::cmpgti_logic_or)
1902             Выходит из ближайшего цикла или switch — break;
1903           Ветка EVectorVMOp::cmpgei
1903             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpgei_logic_and : EVectorVMOp::cmpgei_logic_or)
1903             Выходит из ближайшего цикла или switch — break;
1904           Ветка EVectorVMOp::cmpeqi
1904             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpeqi_logic_and : EVectorVMOp::cmpeqi_logic_or)
1904             Выходит из ближайшего цикла или switch — break;
1905           Ветка EVectorVMOp::cmpneqi
1905             Записывает в NewOpCode значение (Ins1->OpCode == EVectorVMOp::logic_and ? EVectorVMOp::cmpnei_logic_and : EVectorVMOp::cmpnei_logic_or)
1905             Выходит из ближайшего цикла или switch — break;
1907         Если (NewOpCode != EVectorVMOp::done)
1909           Вызывает VVMCreateNewRegVars(4)
1910           Вызывает VVMSetRegsFrom0(0, 0)
1911           Вызывает VVMSetRegsFrom0(1, 1)
1912           Если (VVMRegMatch(2, 0))
1914             Вызывает VVMSetRegsFrom1(2, 1)
1916           Иначе
1918             Вызывает VVMSetRegsFrom1(2, 0)
1920           Вызывает VVMSetRegsFrom1(3, 2)
1921           Вызывает VVMSetMergedIns(NewOpCode, 3, 1)
1924       Иначе
1924         Если (MergableOps[i].Type >= 1 && Ins0->OpCode == EVectorVMOp::mad)
1926           Объявляет — EVectorVMOp NewOpCode = EVectorVMOp::done;
1927           Выбор ветви — switch (Ins1->OpCode)
1929             Ветка EVectorVMOp::mad
1931               Если (!RegDupeCheck(OptContext, Ins0, 3, Ins1, 0, 3))
1933                 Вызывает VVMCreateNewRegVars(6)
1934                 Вызывает VVMSetRegsFrom0(0, 0)
1935                 Вызывает VVMSetRegsFrom0(1, 1)
1936                 Вызывает VVMSetRegsFrom0(2, 2)
1937                 Если (VVMRegMatch(3, 2))
1940                   Записывает в NewOpCode значение EVectorVMOp::mad_mad0
1941                   Вызывает VVMSetRegsFrom1(3, 0)
1942                   Вызывает VVMSetRegsFrom1(4, 1)
1944                 Иначе
1947                   Записывает в NewOpCode значение EVectorVMOp::mad_mad1
1948                   Если (VVMRegMatch(3, 0))
1950                     Вызывает VVMSetRegsFrom1(3, 1)
1952                   Иначе
1954                     Вызывает VVMSetRegsFrom1(3, 0)
1956                   Вызывает VVMSetRegsFrom1(4, 2)
1958                 Вызывает VVMSetRegsFrom1(5, 3)
1959                 Если (NewOpCode != EVectorVMOp::done)
1961                   Вызывает VVMSetMergedIns(NewOpCode, 5, 1)
1965               Выходит из ближайшего цикла или switch — break;
1966             Ветка EVectorVMOp::add
1967               Записывает в NewOpCode значение EVectorVMOp::mad_add
1968               Переходит к метке — goto vvm_mad_add_sub_mul;
1969             Ветка EVectorVMOp::mul
1970               Записывает в NewOpCode значение EVectorVMOp::mad_mul
1971               Переходит к метке — goto vvm_mad_add_sub_mul;
1972             Ветка EVectorVMOp::sub
1973               Записывает в NewOpCode значение EVectorVMOp::mad_sub0
1974               Операция — vvm_mad_add_sub_mul: { VVMCreateNewRegVars(5); VVMSetRegsFrom0(0, 0); VVMSetRegsFrom0(1, 1); VVMSetRegsFrom0(2, 2); if (VVMRegMatch(3, 0)) { VVMSetRegsFrom1(3, 1); } else { if (NewOpCode == EVectorVMOp::mad_sub0) { NewOpCode = EVectorVMOp::mad_sub1; } VVMSetRegsFrom1(3, 0); } VVMSetRegsFrom1(4, 2); VVMSetMergedIns(NewOpCode, 4, 1); }
1995               Выходит из ближайшего цикла или switch — break;
1996             Ветка EVectorVMOp::sqrt
1998               Вызывает VVMCreateNewRegVars(4)
1999               Вызывает VVMSetRegsFrom0(0, 0)
2000               Вызывает VVMSetRegsFrom0(1, 1)
2001               Вызывает VVMSetRegsFrom0(2, 2)
2002               Вызывает VVMSetRegsFrom1(3, 1)
2003               Вызывает VVMSetMergedIns(EVectorVMOp::mad_sqrt, 3, 1)
2005               Выходит из ближайшего цикла или switch — break;
2008         Иначе
2008           Если (Ins0->OpCode == EVectorVMOp::mul)
2010             Если (MergableOps[i].Type >= 1)
2012               Объявляет — EVectorVMOp NewOpCode = EVectorVMOp::done;
2013               Выбор ветви — switch (Ins1->OpCode)
2015                 Ветка EVectorVMOp::mad
2017                   Вызывает VVMCreateNewRegVars(5)
2018                   Вызывает VVMSetRegsFrom0(0, 0)
2019                   Вызывает VVMSetRegsFrom0(1, 1)
2020                   Если (VVMRegMatch(2, 0))
2022                     Записывает в NewOpCode значение EVectorVMOp::mul_mad0
2023                     Вызывает VVMSetRegsFrom1(2, 1)
2024                     Вызывает VVMSetRegsFrom1(3, 2)
2026                   Иначе
2026                     Если (VVMRegMatch(2, 1))
2028                       Записывает в NewOpCode значение EVectorVMOp::mul_mad0
2029                       Вызывает VVMSetRegsFrom1(2, 0)
2030                       Вызывает VVMSetRegsFrom1(3, 2)
2032                     Иначе
2032                       Если (VVMRegMatch(2, 2))
2034                         Записывает в NewOpCode значение EVectorVMOp::mul_mad1
2035                         Вызывает VVMSetRegsFrom1(2, 0)
2036                         Вызывает VVMSetRegsFrom1(3, 1)
2038                   Вызывает VVMSetRegsFrom1(4, 3)
2039                   Если (NewOpCode != EVectorVMOp::done)
2041                     Вызывает VVMSetMergedIns(NewOpCode, 4, 1)
2043                   Выходит из ближайшего цикла или switch — break;
2044                 Ветка EVectorVMOp::add
2045                   Записывает в NewOpCode значение EVectorVMOp::mul_add
2046                   Переходит к метке — goto vvm_mul_add_sub_mul_max;
2047                 Ветка EVectorVMOp::sub
2048                   Записывает в NewOpCode значение EVectorVMOp::mul_sub0
2049                   Переходит к метке — goto vvm_mul_add_sub_mul_max;
2050                 Ветка EVectorVMOp::mul
2051                   Записывает в NewOpCode значение EVectorVMOp::mul_mul
2052                   Переходит к метке — goto vvm_mul_add_sub_mul_max;
2053                 Ветка EVectorVMOp::max
2054                   Записывает в NewOpCode значение EVectorVMOp::mul_max
2055                   Операция — vvm_mul_add_sub_mul_max: if (NewOpCode != EVectorVMOp::done && !RegDupeCheck(OptContext, Ins0, 2, Ins1, 0, 1)) { VVMCreateNewRegVars(4); VVMSetRegsFrom0(0, 0); VVMSetRegsFrom0(1, 1); if (VVMRegMatch(2, 0)) { VVMSetRegsFrom1(2, 1); } else { VVMSetRegsFrom1(2, 0); if (NewOpCode == EVectorVMOp::mul_sub0) { NewOpCode = EVectorVMOp::mul_sub1; } } VVMSetRegsFrom1(3, 2); VVMSetMergedIns(NewOpCode, 3, 1); }
2076                   Выходит из ближайшего цикла или switch — break;
2079             Иначе
2079               Если (MergableOps[i].Type == -1 && Ins1->OpCode == EVectorVMOp::mul)
2082                 Вызывает VVMCreateNewRegVars(4)
2083                 Вызывает VVMSetRegsFrom0(0, 0)
2084                 Вызывает VVMSetRegsFrom0(1, 1)
2085                 Вызывает VVMSetRegsFrom0(2, 2)
2086                 Вызывает VVMSetRegsFrom1(3, 2)
2087                 Вызывает VVMSetMergedIns(EVectorVMOp::mul_2x, 2, 2)
2090           Иначе
2090             Если (MergableOps[i].Type >= 1 && Ins0->OpCode == EVectorVMOp::add)
2092               Если (Ins1->OpCode == EVectorVMOp::mad)
2096                 Вызывает VVMDeclareRegs()
2097                 Если (!VVMRegMatch(2 /*Output of the add*/, 2 /*add operand*/))
2099                   Выходит из ближайшего цикла или switch — break;
2102                 Если (!RegDupeCheck(OptContext, Ins0, 2, Ins1, 0, 2))
2104                   Вызывает VVMCreateNewRegVars(5)
2105                   Вызывает VVMSetRegsFrom0(0, 0)
2106                   Вызывает VVMSetRegsFrom0(1, 1)
2107                   Вызывает VVMSetRegsFrom1(2, 0)
2108                   Вызывает VVMSetRegsFrom1(3, 1)
2109                   Вызывает VVMSetRegsFrom1(4, 3)
2110                   Вызывает VVMSetMergedIns(EVectorVMOp::add_mad1, 4, 1)
2113               Иначе
2113                 Если (Ins1->OpCode == EVectorVMOp::add)
2115                   Вызывает VVMCreateNewRegVars(4)
2116                   Вызывает VVMSetRegsFrom0(0, 0)
2117                   Вызывает VVMSetRegsFrom0(1, 1)
2118                   Если (VVMRegMatch(2, 0))
2120                     Вызывает VVMSetRegsFrom1(2, 1)
2122                   Иначе
2124                     Вызывает VVMSetRegsFrom1(2, 0)
2126                   Вызывает VVMSetRegsFrom1(3, 2)
2127                   Вызывает VVMSetMergedIns(EVectorVMOp::add_add, 3, 1)
2130             Иначе
2130               Если (MergableOps[i].Type >= 1 && Ins0->OpCode == EVectorVMOp::sub)
2132                 Если (Ins1->OpCode == EVectorVMOp::cmplt && MergableOps[i].Type == 2)
2134                   Вызывает VVMCreateNewRegVars(4)
2135                   Вызывает VVMSetRegsFrom0(0, 0)
2136                   Вызывает VVMSetRegsFrom0(1, 1)
2137                   Вызывает VVMSetRegsFrom1(2, 0)
2138                   Вызывает VVMSetRegsFrom1(3, 2)
2139                   Вызывает VVMSetMergedIns(EVectorVMOp::sub_cmplt1, 3, 1)
2141                 Иначе
2141                   Если (Ins1->OpCode == EVectorVMOp::neg)
2143                     Вызывает VVMCreateNewRegVars(3)
2144                     Вызывает VVMSetRegsFrom0(0, 0)
2145                     Вызывает VVMSetRegsFrom0(1, 1)
2146                     Вызывает VVMSetRegsFrom1(2, 1)
2147                     Вызывает VVMSetMergedIns(EVectorVMOp::sub_neg, 2, 1)
2149                   Иначе
2149                     Если (Ins1->OpCode == EVectorVMOp::mul)
2151                       Вызывает VVMCreateNewRegVars(4)
2152                       Вызывает VVMSetRegsFrom0(0, 0)
2153                       Вызывает VVMSetRegsFrom0(1, 1)
2154                       Если (VVMRegMatch(2, 0))
2156                         Вызывает VVMSetRegsFrom1(2, 1)
2158                       Иначе
2160                         Вызывает VVMSetRegsFrom1(2, 0)
2162                       Вызывает VVMSetRegsFrom1(3, 2)
2163                       Вызывает VVMSetMergedIns(EVectorVMOp::sub_mul, 3, 1)
2166               Иначе
2166                 Если (Ins0->OpCode == EVectorVMOp::div && MergableOps[i].Type >= 1)
2168                   Выбор ветви — switch (Ins1->OpCode)
2170                     Ветка EVectorVMOp::mad
2174                       Вызывает VVMDeclareRegs()
2175                       Если (!(VVMRegMatch(2 /*Output of the div*/, 0 /*mul operand 0*/) || VVMRegMatch(2 /*Output of the div*/, 1 /*mul operand 1*/)))
2177                         Выходит из ближайшего цикла или switch — break;
2180                       Вызывает VVMCreateNewRegVars(5)
2181                       Вызывает VVMSetRegsFrom0(0, 0)
2182                       Вызывает VVMSetRegsFrom0(1, 1)
2183                       Если (VVMRegMatch(2, 0))
2185                         Вызывает VVMSetRegsFrom1(2, 1)
2187                       Иначе
2189                         Вызывает VVMSetRegsFrom1(2, 0)
2191                       Вызывает VVMSetRegsFrom1(3, 2)
2192                       Вызывает VVMSetRegsFrom1(4, 3)
2193                       Вызывает VVMSetMergedIns(EVectorVMOp::div_mad0, 4, 1)
2195                       Выходит из ближайшего цикла или switch — break;
2196                     Ветка EVectorVMOp::f2i
2198                       Вызывает VVMCreateNewRegVars(3)
2199                       Вызывает VVMSetRegsFrom0(0, 0)
2200                       Вызывает VVMSetRegsFrom0(1, 1)
2201                       Вызывает VVMSetRegsFrom1(2, 1)
2202                       Вызывает VVMSetMergedIns(EVectorVMOp::div_f2i, 2, 1)
2204                       Выходит из ближайшего цикла или switch — break;
2205                     Ветка EVectorVMOp::mul
2207                       Вызывает VVMCreateNewRegVars(4)
2208                       Вызывает VVMSetRegsFrom0(0, 0)
2209                       Вызывает VVMSetRegsFrom0(1, 1)
2210                       Если (VVMRegMatch(2, 0))
2212                         Вызывает VVMSetRegsFrom1(2, 1)
2214                       Иначе
2216                         Вызывает VVMSetRegsFrom1(2, 0)
2218                       Вызывает VVMSetRegsFrom1(3, 2)
2219                       Вызывает VVMSetMergedIns(EVectorVMOp::div_mul, 3, 1)
2221                       Выходит из ближайшего цикла или switch — break;
2222                     Ветка default
2222                       Выходит из ближайшего цикла или switch — break;
2225                 Иначе
2225                   Если (Ins0->OpCode == EVectorVMOp::muli && Ins1->OpCode == EVectorVMOp::addi)
2227                     Вызывает VVMCreateNewRegVars(4)
2228                     Вызывает VVMSetRegsFrom0(0, 0)
2229                     Вызывает VVMSetRegsFrom0(1, 1)
2230                     Если (VVMRegMatch(2, 0))
2232                       Вызывает VVMSetRegsFrom1(2, 1)
2234                     Иначе
2236                       Вызывает VVMSetRegsFrom1(2, 0)
2238                     Вызывает VVMSetRegsFrom1(3, 2)
2239                     Вызывает VVMSetMergedIns(EVectorVMOp::muli_addi, 3, 1)
2241                   Иначе
2241                     Если (Ins0->OpCode == EVectorVMOp::addi && (Ins1->OpCode == EVectorVMOp::bit_rshift || Ins1->OpCode == EVectorVMOp::muli))
2243                       Объявляет — EVectorVMOp NewOpCode = Ins1->OpCode == EVectorVMOp::bit_rshift ? EVectorVMOp::addi_bit_rshift : EVectorVMOp::addi_muli;
2244                       Вызывает VVMCreateNewRegVars(4)
2245                       Вызывает VVMSetRegsFrom0(0, 0)
2246                       Вызывает VVMSetRegsFrom0(1, 1)
2247                       Если (VVMRegMatch(2, 0))
2249                         Вызывает VVMSetRegsFrom1(2, 1)
2251                       Иначе
2253                         Вызывает VVMSetRegsFrom1(2, 0)
2255                       Вызывает VVMSetRegsFrom1(3, 2)
2256                       Вызывает VVMSetMergedIns(NewOpCode, 3, 1)
2258                     Иначе
2258                       Если (Ins0->OpCode == EVectorVMOp::b2i && Ins1->OpCode == EVectorVMOp::b2i && MergableOps[i].Type == -1)
2260                         Вызывает VVMCreateNewRegVars(3)
2261                         Вызывает VVMSetRegsFrom0(0, 0)
2262                         Вызывает VVMSetRegsFrom0(1, 1)
2263                         Вызывает VVMSetRegsFrom1(2, 1)
2264                         Вызывает VVMSetMergedIns(EVectorVMOp::b2i_2x, 1, 2)
2266                       Иначе
2266                         Если (Ins0->OpCode == EVectorVMOp::i2f && MergableOps[i].Type >= 1)
2268                           Если (Ins1->OpCode == EVectorVMOp::div)
2270                             Объявляет — EVectorVMOp NewOpCode;
2271                             Вызывает VVMCreateNewRegVars(3)
2272                             Вызывает VVMSetRegsFrom0(0, 0)
2273                             Если (VVMRegMatch(1, 0))
2275                               Вызывает VVMSetRegsFrom1(1, 1)
2276                               Записывает в NewOpCode значение EVectorVMOp::i2f_div0
2278                             Иначе
2280                               Вызывает VVMSetRegsFrom1(1, 0)
2281                               Записывает в NewOpCode значение EVectorVMOp::i2f_div1
2283                             Вызывает VVMSetRegsFrom1(2, 2)
2284                             Вызывает VVMSetMergedIns(NewOpCode, 2, 1)
2286                           Иначе
2286                             Если (Ins1->OpCode == EVectorVMOp::mul)
2288                               Вызывает VVMCreateNewRegVars(3)
2289                               Вызывает VVMSetRegsFrom0(0, 0)
2290                               Если (VVMRegMatch(1, 0))
2292                                 Вызывает VVMSetRegsFrom1(1, 1)
2294                               Иначе
2296                                 Вызывает VVMSetRegsFrom1(1, 0)
2298                               Вызывает VVMSetRegsFrom1(2, 2)
2299                               Вызывает VVMSetMergedIns(EVectorVMOp::i2f_mul, 2, 1)
2301                             Иначе
2301                               Если (Ins1->OpCode == EVectorVMOp::mad)
2303                                 Объявляет — EVectorVMOp NewOpCode = EVectorVMOp::i2f_mad0;
2304                                 Вызывает VVMCreateNewRegVars(4)
2305                                 Если (VVMRegMatch(1, 0))
2307                                   Вызывает VVMSetRegsFrom0(0, 0)
2308                                   Вызывает VVMSetRegsFrom1(1, 1)
2309                                   Вызывает VVMSetRegsFrom1(2, 2)
2311                                 Иначе
2311                                   Если (VVMRegMatch(1, 1))
2313                                     Вызывает VVMSetRegsFrom0(0, 0)
2314                                     Вызывает VVMSetRegsFrom1(1, 0)
2315                                     Вызывает VVMSetRegsFrom1(2, 2)
2317                                   Иначе
2319                                     Записывает в NewOpCode значение EVectorVMOp::i2f_mad1
2320                                     Вызывает VVMSetRegsFrom1(0, 0)
2321                                     Вызывает VVMSetRegsFrom1(1, 1)
2322                                     Вызывает VVMSetRegsFrom0(2, 0)
2324                                 Вызывает VVMSetRegsFrom1(3, 3)
2325                                 Вызывает VVMSetMergedIns(NewOpCode, 3, 1)
2328                         Иначе
2328                           Если (Ins0->OpCode == EVectorVMOp::f2i && MergableOps[i].Type >= 1)
2330                             Если (Ins1->OpCode == EVectorVMOp::select && MergableOps[i].Type == 2)
2332                               Вызывает VVMCreateNewRegVars(4)
2333                               Вызывает VVMSetRegsFrom1(0, 0)
2334                               Вызывает VVMSetRegsFrom0(1, 0)
2335                               Вызывает VVMSetRegsFrom1(2, 2)
2336                               Вызывает VVMSetRegsFrom1(3, 3)
2337                               Вызывает VVMSetMergedIns(EVectorVMOp::f2i_select1, 3, 1)
2339                             Иначе
2339                               Если (Ins1->OpCode == EVectorVMOp::maxi)
2341                                 Вызывает VVMCreateNewRegVars(3)
2342                                 Вызывает VVMSetRegsFrom0(0, 0)
2343                                 Если (VVMRegMatch(1, 0))
2345                                   Вызывает VVMSetRegsFrom1(1, 1)
2347                                 Иначе
2349                                   Вызывает VVMSetRegsFrom1(1, 0)
2351                                 Вызывает VVMSetRegsFrom1(2, 2)
2352                                 Вызывает VVMSetMergedIns(EVectorVMOp::f2i_maxi, 2, 1)
2354                               Иначе
2354                                 Если (Ins1->OpCode == EVectorVMOp::addi)
2356                                   Вызывает VVMCreateNewRegVars(3)
2357                                   Вызывает VVMSetRegsFrom0(0, 0)
2358                                   Если (VVMRegMatch(1, 0))
2360                                     Вызывает VVMSetRegsFrom1(1, 1)
2362                                   Иначе
2364                                     Вызывает VVMSetRegsFrom1(1, 0)
2366                                   Вызывает VVMSetRegsFrom1(2, 2)
2367                                   Вызывает VVMSetMergedIns(EVectorVMOp::f2i_addi, 2, 1)
2370                           Иначе
2370                             Если (Ins0->OpCode == EVectorVMOp::bit_and && Ins1->OpCode == EVectorVMOp::i2f)
2372                               Вызывает VVMCreateNewRegVars(3)
2373                               Вызывает VVMSetRegsFrom0(0, 0)
2374                               Вызывает VVMSetRegsFrom0(1, 1)
2375                               Вызывает VVMSetRegsFrom1(2, 1)
2376                               Вызывает VVMSetMergedIns(EVectorVMOp::bit_and_i2f, 2, 1)
2378                             Иначе
2378                               Если (Ins0->OpCode == EVectorVMOp::random && Ins1->OpCode == EVectorVMOp::random && MergableOps[i].Type == -1)
2380                                 Вызывает VVMCreateNewRegVars(3)
2381                                 Вызывает VVMSetRegsFrom0(0, 0)
2382                                 Вызывает VVMSetRegsFrom0(1, 1)
2383                                 Вызывает VVMSetRegsFrom1(2, 1)
2384                                 Вызывает VVMSetMergedIns(EVectorVMOp::random_2x, 1, 2)
2386                               Иначе
2386                                 Если (Ins0->OpCode == EVectorVMOp::select && Ins1->OpCode == EVectorVMOp::mul)
2388                                   Вызывает VVMCreateNewRegVars(5)
2389                                   Вызывает VVMSetRegsFrom0(0, 0)
2390                                   Вызывает VVMSetRegsFrom0(1, 1)
2391                                   Вызывает VVMSetRegsFrom0(2, 2)
2393                                   Если (VVMRegMatch(3, 0))
2395                                     Вызывает VVMSetRegsFrom1(3, 1)
2397                                   Иначе
2399                                     Вызывает VVMSetRegsFrom1(3, 0)
2401                                   Вызывает VVMSetRegsFrom1(4, 2)
2402                                   Вызывает VVMSetMergedIns(EVectorVMOp::select_mul, 4, 1)
2404                                 Иначе
2404                                   Если (Ins0->OpCode == EVectorVMOp::select && Ins1->OpCode == EVectorVMOp::add)
2406                                     Вызывает VVMCreateNewRegVars(5)
2407                                     Вызывает VVMSetRegsFrom0(0, 0)
2408                                     Вызывает VVMSetRegsFrom0(1, 1)
2409                                     Вызывает VVMSetRegsFrom0(2, 2)
2410                                     Если (VVMRegMatch(3, 0))
2412                                       Вызывает VVMSetRegsFrom1(3, 1)
2414                                     Иначе
2416                                       Вызывает VVMSetRegsFrom1(3, 0)
2418                                     Вызывает VVMSetRegsFrom1(4, 2)
2419                                     Вызывает VVMSetMergedIns(EVectorVMOp::select_add, 4, 1)
2421                                   Иначе
2421                                     Если (((Ins0->OpCode == EVectorVMOp::cos && Ins1->OpCode == EVectorVMOp::sin) || (Ins0->OpCode == EVectorVMOp::sin && Ins1->OpCode == EVectorVMOp::cos)) && MergableOps[i].Type == -1)
2423                                       Вызывает VVMCreateNewRegVars(3)
2424                                       Вызывает VVMSetRegsFrom0(0, 0)
2425                                       Если (Ins0->OpCode == EVectorVMOp::sin)
2427                                         Вызывает VVMSetRegsFrom0(1, 1)
2428                                         Вызывает VVMSetRegsFrom1(2, 1)
2430                                       Иначе
2432                                         Вызывает VVMSetRegsFrom1(1, 1)
2433                                         Вызывает VVMSetRegsFrom0(2, 1)
2435                                       Вызывает VVMSetMergedIns(EVectorVMOp::sin_cos, 1, 2)
2437                                     Иначе
2437                                       Если (Ins0->OpCode == EVectorVMOp::neg && Ins1->OpCode == EVectorVMOp::cmplt && MergableOps[i].Type >= 1)
2439                                         Вызывает VVMCreateNewRegVars(3)
2440                                         Вызывает VVMSetRegsFrom0(0, 0)
2441                                         Если (MergableOps[i].Type == 1)
2443                                           Вызывает VVMSetRegsFrom1(1, 1)
2445                                         Иначе
2447                                           Вызывает VVMSetRegsFrom1(1, 0)
2449                                         Вызывает VVMSetRegsFrom1(2, 2)
2450                                         Вызывает VVMSetMergedIns(EVectorVMOp::neg_cmplt, 2, 1)
2452                                       Иначе
2452                                         Если (Ins0->OpCode == EVectorVMOp::random && Ins1->OpCode == EVectorVMOp::add && MergableOps[i].Type >= 1)
2454                                           Вызывает VVMCreateNewRegVars(3)
2455                                           Вызывает VVMSetRegsFrom0(0, 0)
2456                                           Если (MergableOps[i].Type == 1)
2458                                             Вызывает VVMSetRegsFrom1(1, 1)
2460                                           Иначе
2462                                             Вызывает VVMSetRegsFrom1(1, 0)
2464                                           Вызывает VVMSetRegsFrom1(2, 2)
2465                                           Вызывает VVMSetMergedIns(EVectorVMOp::random_add, 2, 1)
2467                                         Иначе
2467                                           Если (Ins0->OpCode == EVectorVMOp::max && Ins1->OpCode == EVectorVMOp::f2i && MergableOps[i].Type == 1)
2469                                             Вызывает VVMCreateNewRegVars(3)
2470                                             Вызывает VVMSetRegsFrom0(0, 0)
2471                                             Вызывает VVMSetRegsFrom0(1, 1)
2472                                             Вызывает VVMSetRegsFrom1(2, 1)
2473                                             Вызывает VVMSetMergedIns(EVectorVMOp::max_f2i, 2, 1)
2475                                           Иначе
2478                                             Объявляет — EVectorVMOp NewOpCode = EVectorVMOp::done;
2479                                             Если (Ins0->OpCode == EVectorVMOp::bit_rshift && Ins1->OpCode == EVectorVMOp::bit_and)
2481                                               Записывает в NewOpCode значение EVectorVMOp::bit_rshift_bit_and
2483                                             Иначе
2483                                               Если (Ins0->OpCode == EVectorVMOp::fmod && Ins1->OpCode == EVectorVMOp::add)
2485                                                 Записывает в NewOpCode значение EVectorVMOp::fmod_add
2487                                               Иначе
2487                                                 Если (Ins0->OpCode == EVectorVMOp::bit_or && Ins1->OpCode == EVectorVMOp::muli)
2489                                                   Записывает в NewOpCode значение EVectorVMOp::bit_or_muli
2491                                                 Иначе
2491                                                   Если (Ins0->OpCode == EVectorVMOp::bit_lshift && Ins1->OpCode == EVectorVMOp::bit_or)
2493                                                     Записывает в NewOpCode значение EVectorVMOp::bit_lshift_bit_or
2495                                             Если (NewOpCode != EVectorVMOp::done)
2497                                               Вызывает VVMCreateNewRegVars(4)
2498                                               Вызывает VVMSetRegsFrom0(0, 0)
2499                                               Вызывает VVMSetRegsFrom0(1, 1)
2500                                               Если (VVMRegMatch(2, 0))
2502                                                 Вызывает VVMSetRegsFrom1(2, 1)
2504                                               Иначе
2506                                                 Вызывает VVMSetRegsFrom1(2, 0)
2508                                               Вызывает VVMSetRegsFrom1(3, 2)
2509                                               Вызывает VVMSetMergedIns(NewOpCode, 3, 1)
2514 Операция — # undef VVMDeclareRegs
2515 Операция — # undef VVMCreateNewRegVars
2516 Операция — # undef VVMSetRegsFrom0
2517 Операция — # undef VVMSetRegsFrom1
2518 Операция — # undef VVMRegMatch
2519 Операция — # undef VVMSetMergedIns
2522 Объявляет — VVMIOReg *InputRegs = nullptr;
2523 Объявляет — VVMIOReg *OutputRegs = nullptr;
2524 Объявляет — int NumInputRegisters = 0;
2525 Объявляет — int NumOutputRegisters = 0;
2528 Объявляет — int NumInputRegistersAlloced = 256;
2529 Объявляет — int NumOutputRegistersAlloced = 256;
2531 Записывает в InputRegs значение (VVMIOReg *)OptContext->Init.ReallocFn(NULL, sizeof(VVMIOReg) * NumInputRegistersAlloced , __FILE__, __LINE__)
2532 Записывает в OutputRegs значение (VVMIOReg *)OptContext->Init.ReallocFn(NULL, sizeof(VVMIOReg) * NumOutputRegistersAlloced, __FILE__, __LINE__)
2534 Объявляет — int MaxInputIdx = 0;
2535 Объявляет — int MaxOutputIdx = 0;
2536 Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i)
2538   Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
2539   Если (Ins->OpCat == EVectorVMOpCategory::Input)
2541     Объявляет — int FoundInputIdx = -1;
2542     Цикл — for (int j = 0; j < NumInputRegisters; ++j)
2544       Если (Ins->OpCode == InputRegs[j].InputIns->OpCode && Ins->Input.DataSetIdx == InputRegs[j].InputIns->Input.DataSetIdx && Ins->Input.InputIdx == InputRegs[j].InputIns->Input.InputIdx)
2548         Записывает в FoundInputIdx значение j
2549         Выходит из ближайшего цикла или switch — break;
2552     Если (FoundInputIdx == -1)
2554       Если (NumInputRegisters >= NumInputRegistersAlloced)
2556         Обновляет NumInputRegistersAlloced операцией <<= с 1
2557         Записывает в InputRegs значение (VVMIOReg *)OptContext->Init.ReallocFn(InputRegs, sizeof(VVMIOReg) * NumInputRegistersAlloced, __FILE__, __LINE__)
2559       Объявляет — VVMIOReg *Reg = InputRegs + NumInputRegisters;
2560       Записывает в Reg->InputIns значение Ins
2561       Операция — ++NumInputRegisters
2563       Если (Ins->Index > MaxInputIdx)
2565         Записывает в MaxInputIdx значение Ins->Index
2569   Иначе
2569     Если (Ins->OpCat == EVectorVMOpCategory::Output)
2571       Объявляет — int FoundOutputIdx = -1;
2572       Цикл — for (int j = 0; j < NumOutputRegisters; ++j)
2574         Если (Ins->OpCode == OutputRegs[j].OutputIns->OpCode && Ins->Output.DataSetIdx == OutputRegs[j].OutputIns->Output.DataSetIdx && Ins->Output.DstRegIdx == OutputRegs[j].OutputIns->Output.DstRegIdx)
2578           Записывает в FoundOutputIdx значение j
2579           Выходит из ближайшего цикла или switch — break;
2582       Если (FoundOutputIdx == -1)
2584         Если (NumOutputRegisters >= NumOutputRegistersAlloced)
2586           Обновляет NumOutputRegistersAlloced операцией <<= с 1
2587           Записывает в OutputRegs значение (VVMIOReg *)OptContext->Init.ReallocFn(OutputRegs, sizeof(VVMIOReg) * NumOutputRegistersAlloced, __FILE__, __LINE__)
2589         Объявляет — VVMIOReg *Reg = OutputRegs + NumOutputRegisters;
2590         Записывает в Reg->OutputIns значение Ins
2591         Операция — ++NumOutputRegisters
2592         Если (Ins->Index > MaxOutputIdx)
2594           Записывает в MaxOutputIdx значение Ins->Index
2600 Если (NumInputRegisters > 0)
2602   Вызывает qsort(InputRegs, NumInputRegisters, sizeof(VVMIOReg), VVMIOReg::SortInputReg_Fn)
2603   Объявляет — int MaxInputDataSet = 0;
2604   Цикл — for (int i = 0; i < NumInputRegisters; ++i)
2606     Если (InputRegs[i].InputIns->Input.DataSetIdx > MaxInputDataSet)
2608       Записывает в MaxInputDataSet значение InputRegs[i].InputIns->Input.DataSetIdx
2611   Вызывает check(MaxInputDataSet < 0xFFFE)
2613   Объявляет — uint16 *SSAInputMap = (uint16 *)OptContext->Init.ReallocFn(NULL, sizeof(uint16) * (MaxInputIdx + 1), __FILE__, __LINE__);
2614   Записывает в OptContext->NumInputDataSets значение (uint16)MaxInputDataSet + 1
2615   Записывает в OptContext->InputDataSetOffsets значение (uint16 *)OptContext->Init.ReallocFn(NULL, sizeof(uint16) * OptContext->NumInputDataSets * 8, __FILE__, __LINE__)
2628   Объявляет — EVectorVMOp PrevInputOpcode = EVectorVMOp::inputdata_float;
2629   Объявляет — int PrevInputDataSet = 0;
2630   Записывает в OptContext->InputDataSetOffsets[0] значение 0
2631   Цикл — for (uint16 i = 0; i < NumInputRegisters; ++i)
2633     Объявляет — FVectorVMOptimizeInstruction *InputIns = InputRegs[i].InputIns;
2634     Вызывает check(InputIns->Index <= MaxInputIdx)
2635     Записывает в SSAInputMap[InputIns->Index] значение i
2636     Если (InputIns->Input.DataSetIdx != PrevInputDataSet)
2639       Цикл — for (int j = 0; j <= (int)EVectorVMOp::inputdata_noadvance_half - (int)PrevInputOpcode; ++j)
2641         Записывает в OptContext->InputDataSetOffsets[PrevInputDataSet * 8 + j + (int)PrevInputOpcode - (int)EVectorVMOp::inputdata_float + 1] значение i
2644       Цикл — for (int j = PrevInputDataSet + 1; j < InputIns->Input.DataSetIdx; ++j)
2646         Цикл — for (int k = 0; k < 8; ++k)
2648           Записывает в OptContext->InputDataSetOffsets[j * 8 + k] значение i
2652       Цикл — for (int j = 0; j <= (int)InputIns->OpCode - (int)EVectorVMOp::inputdata_float; ++j)
2654         Записывает в OptContext->InputDataSetOffsets[InputIns->Input.DataSetIdx * 8 + j] значение i
2656       Записывает в PrevInputOpcode значение InputIns->OpCode
2657       Записывает в PrevInputDataSet значение InputIns->Input.DataSetIdx
2659     Иначе
2659       Если (InputIns->OpCode != PrevInputOpcode)
2661         Цикл — for (int j = (int)PrevInputOpcode + 1; j <= (int)InputIns->OpCode; ++j)
2663           Записывает в OptContext->InputDataSetOffsets[InputIns->Input.DataSetIdx * 8 + j - (int)EVectorVMOp::inputdata_float] значение i
2665         Записывает в PrevInputOpcode значение InputIns->OpCode
2666         Записывает в PrevInputDataSet значение InputIns->Input.DataSetIdx
2670   Цикл — for (int j = 0; j <= (int)EVectorVMOp::inputdata_noadvance_half - (int)PrevInputOpcode; ++j)
2672     Записывает в OptContext->InputDataSetOffsets[PrevInputDataSet * 8 + j + (int)PrevInputOpcode - (int)EVectorVMOp::inputdata_float + 1] значение NumInputRegisters
2674   Цикл — for (int i = 0; i < OptContext->NumInputDataSets; ++i)
2677     Записывает в OptContext->InputDataSetOffsets[i * 8 + 7] значение OptContext->InputDataSetOffsets[i * 8 + 6] - OptContext->InputDataSetOffsets[i * 8 + 3]
2681   Записывает в OptContext->InputRemapTable значение (uint16 *)OptContext->Init.ReallocFn(NULL, sizeof(uint16) * NumInputRegisters, __FILE__, __LINE__)
2682   Цикл — for (uint16 i = 0; i < NumInputRegisters; ++i)
2684     Записывает в OptContext->InputRemapTable[i] значение InputRegs[i].InputIns->Input.InputIdx
2686   Записывает в OptContext->NumInputsRemapped значение NumInputRegisters
2689   Цикл — for (uint32 i = 0; i < OptContext->Intermediate.NumRegistersUsed; ++i)
2691     Если (OptContext->Intermediate.RegisterUsageType[i] == VVM_RT_INPUT)
2693       Записывает в OptContext->Intermediate.RegisterUsageBuffer[i] значение SSAInputMap[OptContext->Intermediate.SSARegisterUsageBuffer[i]]
2696   Вызывает OptContext->Init.FreeFn(SSAInputMap, __FILE__, __LINE__)
2698 Иначе
2700   Записывает в OptContext->NumInputDataSets значение 0
2701   Записывает в OptContext->InputDataSetOffsets значение NULL
2702   Записывает в OptContext->NumInputsRemapped значение 0
2706 Если (NumOutputRegisters > 0)
2708   Объявляет — int LargestSerialIdx = 0;
2710   Объявляет — EVectorVMOp PrevOutputOpcode = EVectorVMOp::outputdata_float;
2711   Объявляет — int PrevOutputDataSet = 0;
2712   Цикл — for (int i = 0; i < NumOutputRegisters; ++i)
2714     Объявляет — FVectorVMOptimizeInstruction *OutputIns = OutputRegs[i].OutputIns;
2715     Если (OutputIns->Output.SerialIdx > LargestSerialIdx)
2717       Записывает в LargestSerialIdx значение OutputIns->Output.SerialIdx
2719     Вызывает check(OutputIns->Index <= MaxOutputIdx)
2721     Если (OutputIns->Output.DataSetIdx != PrevOutputDataSet)
2723       Записывает в PrevOutputOpcode значение OutputIns->OpCode
2724       Записывает в PrevOutputDataSet значение OutputIns->Output.DataSetIdx
2726     Иначе
2726       Если (OutputIns->OpCode != PrevOutputOpcode)
2728         Записывает в PrevOutputOpcode значение OutputIns->OpCode
2729         Записывает в PrevOutputDataSet значение OutputIns->Output.DataSetIdx
2734   Записывает в OptContext->OutputRemapDataSetIdx значение (uint8 *)OptContext->Init.ReallocFn(NULL, sizeof(uint8) * (LargestSerialIdx + 1), __FILE__, __LINE__)
2735   Записывает в OptContext->OutputRemapDataType значение (uint16 *)OptContext->Init.ReallocFn(NULL, sizeof(uint16) * (LargestSerialIdx + 1), __FILE__, __LINE__)
2736   Записывает в OptContext->OutputRemapDst значение (uint16 *)OptContext->Init.ReallocFn(NULL, sizeof(uint16) * (LargestSerialIdx + 1), __FILE__, __LINE__)
2737   Вызывает FMemory::Memset(OptContext->OutputRemapDst, 0xFF, sizeof(uint16) * (LargestSerialIdx + 1))
2738   Цикл — for (uint16 i = 0; i < NumOutputRegisters; ++i)
2740     Объявляет — uint16 SerialIdx = OutputRegs[i].OutputIns->Output.SerialIdx;
2741     Вызывает check(OutputRegs[i].OutputIns->Output.DataSetIdx < 0xFF)
2742     Записывает в OptContext->OutputRemapDataSetIdx[SerialIdx] значение (uint8)OutputRegs[i].OutputIns->Output.DataSetIdx
2743     Выбор ветви — switch (OutputRegs[i].OutputIns->OpCode)
2745       Ветка EVectorVMOp::outputdata_float
2746       Ветка EVectorVMOp::outputdata_float_from_half
2747         Записывает в OptContext->OutputRemapDataType[SerialIdx] значение 0
2748         Выходит из ближайшего цикла или switch — break;
2750       Ветка EVectorVMOp::outputdata_int32
2751         Записывает в OptContext->OutputRemapDataType[SerialIdx] значение 1
2752         Выходит из ближайшего цикла или switch — break;
2754       Ветка EVectorVMOp::outputdata_half
2755       Ветка EVectorVMOp::outputdata_half_from_half
2756         Записывает в OptContext->OutputRemapDataType[SerialIdx] значение 2
2757         Выходит из ближайшего цикла или switch — break;
2759       Ветка default
2760         Выходит из ближайшего цикла или switch — break;
2762     Записывает в OptContext->OutputRemapDst[SerialIdx] значение OutputRegs[i].OutputIns->Output.DstRegIdx
2765   Записывает в OptContext->NumOutputsRemapped значение LargestSerialIdx + 1
2766   Записывает в OptContext->NumOutputInstructions значение NumOutputRegisters
2768 Иначе
2770   Записывает в OptContext->OutputRemapDataSetIdx значение NULL
2771   Записывает в OptContext->OutputRemapDataType значение NULL
2772   Записывает в OptContext->OutputRemapDst значение NULL
2773   Записывает в OptContext->NumOutputsRemapped значение 0
2774   Записывает в OptContext->NumOutputInstructions значение 0
2779 Объявляет — uint16 *SSAUseMap2 = (uint16 *)OptContext->Init.ReallocFn(nullptr, sizeof(uint16) * NumSSARegistersUsed * 2, __FILE__, __LINE__);
2780 Если (SSAUseMap2 == nullptr)
2782   Возвращает VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_SSARemap | VVMOptErr_Fatal)
2784 Вызывает FMemory::Memset(SSAUseMap2, 0xFF, sizeof(uint16) * NumSSARegistersUsed * 2)
2785 Объявляет — uint16 *SSAUseMap2Inv = SSAUseMap2 + NumSSARegistersUsed;
2787 Объявляет — int NumSSARegistersUsed2 = 0;
2788 Объявляет — int MaxLiveRegisters2 = 0;
2789 Цикл — for (int i = (int)OptContext->Intermediate.NumInstructions - 1; i >= 0; --i)
2791   Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
2792   Если (Ins->OpCat == EVectorVMOpCategory::Input || Ins->InsMergedIdx != -1 || (Ins->NumInputRegisters == 0 && Ins->NumOutputRegisters == 0))
2794     Переходит к следующей итерации — continue;
2796   Цикл — for (int j = 0; j < Ins->NumOutputRegisters; ++j)
2797     Объявляет — uint16 RegIdx = Ins->RegPtrOffset + Ins->NumInputRegisters + j;
2798     Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[RegIdx];
2799     Объявляет — uint8 RegType = OptContext->Intermediate.RegisterUsageType[RegIdx];
2800     Если (RegType == VVM_RT_TEMPREG)
2802       Если (SSAReg != 0xFFFF && SSAUseMap2Inv[SSAReg] != 0xFFFF)
2804         Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx] значение SSAUseMap2Inv[SSAReg]
2805         Операция — --NumSSARegistersUsed2
2806         Записывает в SSAUseMap2[SSAUseMap2Inv[SSAReg]] значение 0xFFFF
2807         Записывает в SSAUseMap2Inv[SSAReg] значение 0xFFFF
2809       Иначе
2811         Вызывает check(Ins->OpCode == EVectorVMOp::external_func_call)
2812         Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx] значение 0xFFFF
2817   Цикл — for (int j = 0; j < Ins->NumInputRegisters; ++j)
2818     Объявляет — uint16 RegIdx = Ins->RegPtrOffset + j;
2819     Объявляет — uint16 SSAReg = OptContext->Intermediate.SSARegisterUsageBuffer[RegIdx];
2820     Объявляет — uint8 RegType = OptContext->Intermediate.RegisterUsageType[RegIdx];
2821     Если (RegType == VVM_RT_TEMPREG)
2823       Если (SSAUseMap2Inv[SSAReg] == 0xFFFF)
2825         Цикл — for (uint16 k = 0; k < NumSSARegistersUsed; ++k)
2827           Если (SSAUseMap2[k] == 0xFFFF)
2829             Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx] значение k
2830             Записывает в SSAUseMap2[k] значение SSAReg
2831             Записывает в SSAUseMap2Inv[SSAReg] значение k
2832             Операция — ++NumSSARegistersUsed2
2833             Выходит из ближайшего цикла или switch — break;
2837       Иначе
2839         Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx] значение SSAUseMap2Inv[SSAReg]
2845   Если (NumSSARegistersUsed2 > MaxLiveRegisters2)
2847     Записывает в MaxLiveRegisters2 значение NumSSARegistersUsed2
2851 Объявляет — int MaxLiveRegisters = MaxLiveRegisters2;
2852 Вызывает check(MaxLiveRegisters == MaxLiveRegisters2)
2853 Записывает в OptContext->NumTempRegisters значение (uint32)MaxLiveRegisters
2854 Вызывает OptContext->Init.FreeFn(SSAUseMap2, __FILE__, __LINE__)
2858 Объявляет — int NumRemappedOutputRegs = FMath::Max(OptContext->NumOutputsRemapped, (uint16)OptContext->NumTempRegisters);
2859 Объявляет — uint16 *FinalTempRegRemap = (uint16 *)OptContext->Init.ReallocFn(nullptr, sizeof(uint16) * NumRemappedOutputRegs, __FILE__, __LINE__);
2860 Цикл — for (int i = 0; i < NumRemappedOutputRegs; ++i)
2862   Записывает в FinalTempRegRemap[i] значение i
2866 Если (OptContext->NumOutputsRemapped > 0)
2868   Объявляет — uint8 * KeepTempReg = (uint8 *)OptContext->Init.ReallocFn(nullptr, sizeof(uint8) * OptContext->NumTempRegisters, __FILE__, __LINE__);
2869   Объявляет — uint16 *AvailableOutputs = (uint16 *)OptContext->Init.ReallocFn(nullptr, sizeof(uint16) * NumRemappedOutputRegs , __FILE__, __LINE__);
2870   Объявляет — int NumAvailableOutputs = 0;
2871   Вызывает FMemory::Memset(KeepTempReg , 0 , sizeof(uint8) * OptContext->NumTempRegisters)
2873   Цикл — for (int i = (int)OptContext->Intermediate.NumInstructions - 1; i >= 0; --i)
2875     Объявляет — FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i;
2876     Если (Ins->InsMergedIdx != -1)
2878       Переходит к следующей итерации — continue;
2880     Если (Ins->OpCode == EVectorVMOp::outputdata_float || Ins->OpCode == EVectorVMOp::outputdata_int32)
2882       Объявляет — uint16 RegIdx = Ins->RegPtrOffset + 1;
2883       Объявляет — uint16 Reg = OptContext->Intermediate.RegisterUsageBuffer[RegIdx];
2884       Объявляет — uint16 RegType = OptContext->Intermediate.RegisterUsageType[RegIdx];
2885       Если (RegType == VVM_RT_TEMPREG)
2887         Вызывает check(Reg < OptContext->NumTempRegisters)
2888         Если (Reg != 0xFFFF && !KeepTempReg[Reg])
2890           Записывает в OptContext->Intermediate.RegisterUsageType[RegIdx] значение VVM_RT_OUTPUT
2891           Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx] значение Ins->Output.SerialIdx
2892           Цикл — for (int ii = i - 1; ii >= 0; --ii)
2894             Объявляет — FVectorVMOptimizeInstruction *Ins2 = OptContext->Intermediate.Instructions + ii;
2895             Цикл — for (int j = 0; j < Ins2->NumInputRegisters + Ins2->NumOutputRegisters; ++j)
2897               Объявляет — uint16 RegIdx2 = Ins2->RegPtrOffset + j;
2898               Объявляет — uint16 Reg2 = OptContext->Intermediate.RegisterUsageBuffer[RegIdx2];
2899               Объявляет — uint16 RegType2 = OptContext->Intermediate.RegisterUsageType[RegIdx2];
2900               Если (Reg2 == Reg && RegType2 == RegType)
2902                 Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx2] значение Ins->Output.SerialIdx
2903                 Записывает в OptContext->Intermediate.RegisterUsageType[RegIdx2] значение VVM_RT_OUTPUT
2909       Иначе
2911         Объявляет — bool OutputAlreadyInAvailableList = false;
2912         Цикл — for (int k = 0; k < NumAvailableOutputs; ++k)
2914           Если (AvailableOutputs[k] == Ins->Output.SerialIdx)
2916             Записывает в OutputAlreadyInAvailableList значение true
2917             Выходит из ближайшего цикла или switch — break;
2920         Если (!OutputAlreadyInAvailableList)
2922           Вызывает check(NumAvailableOutputs < OptContext->NumOutputsRemapped)
2923           Записывает в AvailableOutputs[NumAvailableOutputs++] значение Ins->Output.SerialIdx
2927     Иначе
2927       Если (Ins->OpCat != EVectorVMOpCategory::Input)
2929         Объявляет — int NumRegs = Ins->NumInputRegisters + Ins->NumOutputRegisters;
2930         Если (Ins->OpCode == EVectorVMOp::acquireindex)
2932           Операция — --NumRegs
2934         Цикл — for (int j = 0; j < NumRegs; ++j)
2936           Объявляет — uint16 RegIdx = Ins->RegPtrOffset + j;
2937           Объявляет — uint16 Reg = OptContext->Intermediate.RegisterUsageBuffer[RegIdx];
2938           Объявляет — uint16 RegType = OptContext->Intermediate.RegisterUsageType[RegIdx];
2939           Если (Reg != 0xFFFF && RegType == VVM_RT_TEMPREG && !KeepTempReg[Reg])
2941             Если (NumAvailableOutputs > 0)
2943               Объявляет — uint16 OutputIdx = AvailableOutputs[--NumAvailableOutputs];
2944               Цикл — for (int ii = i; ii >= 0; --ii)
2946                 Объявляет — FVectorVMOptimizeInstruction *Ins2 = OptContext->Intermediate.Instructions + ii;
2947                 Цикл — for (int jj = 0; jj < Ins2->NumInputRegisters + Ins2->NumOutputRegisters; ++jj)
2949                   Объявляет — uint16 RegIdx2 = Ins2->RegPtrOffset + jj;
2950                   Объявляет — uint16 Reg2 = OptContext->Intermediate.RegisterUsageBuffer[RegIdx2];
2951                   Объявляет — uint16 RegType2 = OptContext->Intermediate.RegisterUsageType[RegIdx2];
2952                   Если (Reg2 == Reg && RegType2 == RegType)
2954                     Записывает в OptContext->Intermediate.RegisterUsageBuffer[RegIdx2] значение OutputIdx
2955                     Записывает в OptContext->Intermediate.RegisterUsageType[RegIdx2] значение VVM_RT_OUTPUT
2960             Иначе
2962               Записывает в KeepTempReg[Reg] значение true
2969   Объявляет — int NumTempRegsAfterOutputAlias = 0;
2970   Цикл — for (uint32 i = 0; i < OptContext->NumTempRegisters; ++i)
2972     Если (KeepTempReg[i])
2974       Записывает в FinalTempRegRemap[i] значение NumTempRegsAfterOutputAlias++
2977   Записывает в OptContext->NumTempRegisters значение NumTempRegsAfterOutputAlias
2978   Вызывает OptContext->Init.FreeFn(KeepTempReg, __FILE__, __LINE__)
2979   Вызывает OptContext->Init.FreeFn(AvailableOutputs, __FILE__, __LINE__)
2984 Объявляет — uint8 *OptimizedBytecode = nullptr;
2985 Объявляет — int NumOptimizedBytesRequired = 0;
2986 Объявляет — int NumOptimizedBytesWritten = 0;
2988 Операция — # define VVMOptWriteOpCode(Opcode) if (OptimizedBytecode) \ { \ check(NumOptimizedBytesWritten <= NumOptimizedBytesRequired); \ OptimizedBytecode[NumOptimizedBytesWritten++] = (uint8)Opcode; \ } \ else \ { \ ++NumOptimizedBytesRequired; \ }
2998 Операция — # define VVMOptWriteIdx(Idx) if (OptimizedBytecode) \ { \ OptimizedBytecode[NumOptimizedBytesWritten++] = (uint8)((Idx) & 0xFF); \ OptimizedBytecode[NumOptimizedBytesWritten++] = (uint8)((Idx) >> 8); \ } \ else \ { \ NumOptimizedBytesRequired += 2; \ }
3008 Операция — # define VVMOptWriteByte(b) if (OptimizedBytecode) \ { \ OptimizedBytecode[NumOptimizedBytesWritten++] = (uint8)(b); \ } \ else \ { \ ++NumOptimizedBytesRequired; \ }
3017 Операция — # define VVMOptWriteReg(Idx) \ if (OptimizedBytecode) \ { \ VVMOptWriteReg_(OptContext, Idx, FinalTempRegRemap, OptimizedBytecode, NumOptimizedBytesWritten); \ NumOptimizedBytesWritten += 2; \ } \ else \ { \ NumOptimizedBytesRequired += 2; \ }
3028 Операция — WriteOptimizedBytecode: for (uint32 i = 0; i < OptContext->Intermediate.NumInstructions; ++i) { FVectorVMOptimizeInstruction *Ins = OptContext->Intermediate.Instructions + i; if (Ins->InsMergedIdx != -1) { continue; //this instruction is merged with another and is no longer needed } if (OptimizedBytecode) { Ins->PtrOffsetInOptimizedBytecode = (uint32)NumOptimizedBytesWritten; if (RandInstructionSet.Contains(Ins->OpCode)) { OptContext->Flags |= VectorVM::VVMFlag_HasRandInstruction; } } switch (Ins->OpCat) { case EVectorVMOpCategory::Input: Ins->PtrOffsetInOptimizedBytecode = -1; break; case EVectorVMOpCategory::Output: { int NumOutputInstructionsToWrite = 1; //figure out how we can batch these for (uint32 j = i + 1; j < OptContext->Intermediate.NumInstructions; ++j) { FVectorVMOptimizeInstruction *NextIns = OptContext->Intermediate.Instructions + j; if (NextIns->OpCode == Ins->OpCode && NextIns->Output.DataSetIdx == Ins->Output.DataSetIdx && OptContext->Intermediate.SSARegisterUsageBuffer[NextIns->RegPtrOffset] == OptContext->Intermediate.SSARegisterUsageBuffer[Ins->RegPtrOffset]) { ++NumOutputInstructionsToWrite; if (NumOutputInstructionsToWrite >= 0xFF) { break; //we only write 1 byte so we can't group anymore } } else { break; } } VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteByte(NumOutputInstructionsToWrite); //0: Num Output Loops VVMOptWriteByte(Ins->Output.DataSetIdx); //1: DataSet index for (int j = 0; j < NumOutputInstructionsToWrite; ++j) { VVMOptWriteReg(Ins[j].RegPtrOffset + 1); //3; Input Src } for (int j = 0; j < NumOutputInstructionsToWrite; ++j) { VVMOptWriteIdx(OptContext->NumTempRegisters + OptContext->NumConstsRemapped + OptContext->NumInputsRemapped * 2 + Ins[j].Output.SerialIdx); //4: Remapped Output Register Idx } i += NumOutputInstructionsToWrite - 1; } break; case EVectorVMOpCategory::Op: VVMOptWriteOpCode(Ins->OpCode); for (int j = 0; j < Ins->NumInputRegisters + Ins->NumOutputRegisters; ++j) { VVMOptWriteReg(Ins->RegPtrOffset + j); } break; case EVectorVMOpCategory::IndexGen: VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteReg(Ins->RegPtrOffset + 0); //0: Input Register VVMOptWriteByte(Ins->IndexGen.DataSetIdx); //1: DataSetIdx break; case EVectorVMOpCategory::ExtFnCall: { uint32 NumDummyRegs = 0; VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteIdx(Ins->ExtFnCall.ExtFnIdx); for (int j = 0; j < ExtFnIOData[Ins->ExtFnCall.ExtFnIdx].NumInputs + ExtFnIOData[Ins->ExtFnCall.ExtFnIdx].NumOutputs; ++j) { if (OptContext->Intermediate.RegisterUsageBuffer[Ins->RegPtrOffset + j] == 0xFFFF) { ++NumDummyRegs; } VVMOptWriteReg(Ins->RegPtrOffset + j); } if (NumDummyRegs > OptContext->NumDummyRegsReq) { OptContext->NumDummyRegsReq = NumDummyRegs; } } break; case EVectorVMOpCategory::Stat: break; case EVectorVMOpCategory::RWBuffer: check(Ins->OpCode == EVectorVMOp::update_id || Ins->OpCode == EVectorVMOp::acquire_id); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteReg(Ins->RegPtrOffset + 0); VVMOptWriteReg(Ins->RegPtrOffset + 1); VVMOptWriteByte(Ins->RWBuffer.DataSetIdx); break; case EVectorVMOpCategory::Other: if (Ins->OpCode == EVectorVMOp::done) { //write 8 bytes because the exec loop can read upto 6 bytes ahead. VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); VVMOptWriteOpCode(Ins->OpCode); goto GotDoneInsWhileWritingByecode; } break; } }
3140 Операция — GotDoneInsWhileWritingByecode: if (OptimizedBytecode == nullptr) { check(NumOptimizedBytesWritten == 0); if (NumOptimizedBytesRequired > 0) { ++NumOptimizedBytesRequired; OptimizedBytecode = (uint8 *)OptContext->Init.ReallocFn(nullptr, NumOptimizedBytesRequired, __FILE__, __LINE__); if (OptimizedBytecode == nullptr) { return VectorVMOptimizerSetError(OptContext, VVMOptErr_OutOfMemory | VVMOptErr_OptimizedBytecode | VVMOptErr_Fatal); } goto WriteOptimizedBytecode; } } else { OptimizedBytecode[NumOptimizedBytesWritten++] = 0; }
3159 Вызывает check(NumOptimizedBytesWritten == NumOptimizedBytesRequired)
3160 Записывает в OptContext->OutputBytecode значение OptimizedBytecode
3161 Записывает в OptContext->NumBytecodeBytes значение NumOptimizedBytesWritten
3164 Вызывает OptContext->Init.FreeFn(InputRegs, __FILE__, __LINE__)
3165 Вызывает OptContext->Init.FreeFn(OutputRegs, __FILE__, __LINE__)
3166 Вызывает OptContext->Init.FreeFn(FinalTempRegRemap, __FILE__, __LINE__)
3168 Если (!(Flags & VectorVM::VVMFlag_OptSaveIntermediateState))
3170   Вызывает VectorVMFreeOptimizerIntermediateData(OptContext)
3173 Операция — #undef VVMOptimizeVecIns3
3174 Операция — #undef VVMOptimizeVecIns2
3175 Операция — #undef VVMOptimizeVecIns1
3176 Операция — #undef VVMPushRegUsage
3177 Операция — #undef VectorVMOptimizerSetError
3178 Возвращает 0
```

<a id="sym-1590961"></a>

## VectorVM::Optimizer::FVectorVMOptimizerContext::~FVectorVMOptimizerContext

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 3184 · function

```
VectorVM::Optimizer::FVectorVMOptimizerContext::~FVectorVMOptimizerContext()
```

AST · строки 3184–3201

```
3186 Если (Init.FreeFn)
3188   Вызывает Init.FreeFn(Intermediate.Instructions, __FILE__, __LINE__)
3189   Вызывает Init.FreeFn(Intermediate.RegisterUsageType, __FILE__, __LINE__)
3190   Вызывает Init.FreeFn(Intermediate.RegisterUsageBuffer, __FILE__, __LINE__)
3191   Вызывает Init.FreeFn(Intermediate.SSARegisterUsageBuffer, __FILE__, __LINE__)
3192   Вызывает FMemory::Memset(&Intermediate, 0, sizeof(Intermediate))
3194 Иначе
3196   Вызывает check(Intermediate.Instructions == nullptr)
3197   Вызывает check(Intermediate.RegisterUsageType == nullptr)
3198   Вызывает check(Intermediate.RegisterUsageBuffer == nullptr)
3199   Вызывает check(Intermediate.SSARegisterUsageBuffer == nullptr)
```

<a id="sym-1590962"></a>

## VectorVM::Optimizer::AllocOptimizerContext

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 3203 · function

```
FVectorVMOptimizerContext * VectorVM::Optimizer::AllocOptimizerContext()
```

AST · строки 3203–3206

```
3205 Возвращает new FVectorVMOptimizerContext()
```

<a id="sym-1590963"></a>

## VectorVM::Optimizer::FreeOptimizerContext

Source/Runtime/VectorVM/Private/VectorVMOptimizer.cpp, строка 3208 · function

```
void VectorVM::Optimizer::FreeOptimizerContext(FVectorVMOptimizerContext * Context)
```

AST · строки 3208–3211

```
3210 Операция — delete Context
```

<a id="sym-1590964"></a>

## VectorVM::Runtime::VVMDefaultRealloc

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 33 · function

```
void * VectorVM::Runtime::VVMDefaultRealloc(void * Ptr,size_t NumBytes,const char * Filename,int LineNumber)
```

Возвращает результат FMemory::Realloc с аргументами Ptr, NumBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FMemory::Realloc(Ptr, NumBytes)
```

<a id="sym-1590965"></a>

## VectorVM::Runtime::VVMDefaultFree

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 38 · function

```
void VectorVM::Runtime::VVMDefaultFree(void * Ptr,const char * Filename,int LineNumber)
```

Возвращает результат FMemory::Free с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FMemory::Free(Ptr)
```

<a id="sym-1590966"></a>

## VectorVM::Runtime::VVMf2i

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 188 · function

```
VM_FORCEINLINE VectorRegister4i VectorVM::Runtime::VVMf2i(VectorRegister4i v0)
```

AST · строки 188–194

```
190 Объявляет — FVecReg u;
191 Записывает в u.i значение v0
192 Объявляет — VectorRegister4i res = VectorFloatToInt(u.v);
193 Возвращает res
```

<a id="sym-1590967"></a>

## VectorVM::Runtime::VVMi2f

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 196 · function

```
VM_FORCEINLINE VectorRegister4f VectorVM::Runtime::VVMi2f(VectorRegister4f v0)
```

AST · строки 196–202

```
198 Объявляет — FVecReg u;
199 Записывает в u.v значение v0
200 Объявляет — VectorRegister4f res = VectorIntToFloat(u.i);
201 Возвращает res
```

<a id="sym-1590968"></a>

## VectorVM::Runtime::float_to_half_fast3_rtne

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 205 · function

```
VM_FORCEINLINE uint16 VectorVM::Runtime::float_to_half_fast3_rtne(uint32 f_in)
```

AST · строки 205–211

```
207 Объявляет — uint16 h_out;
208 Вызывает FPlatformMath::StoreHalf(&h_out, *reinterpret_cast<float*>(&f_in))
210 Возвращает h_out
```

<a id="sym-1590969"></a>

## VectorVM::Runtime::VVMMemCpy

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 213 · function

```
void VectorVM::Runtime::VVMMemCpy(void * dst,void * src,size_t bytes)
```

AST с фрагментами · строки 213–246

```
215 Объявляет — unsigned char *RESTRICT d = (unsigned char *)dst;
216 Объявляет — unsigned char *RESTRICT s = (unsigned char *)src;
217 Объявляет — unsigned char *RESTRICT s_end = s + bytes;
218 Объявляет — ptrdiff_t ofs_to_dest = d - s;
219 Если (bytes < 16)
221   Если (bytes)
223     Тело цикла — do
225       Записывает в s[ofs_to_dest] значение s[0]
226       Операция — ++s
223     Условие продолжения — (s < s_end)
230 Иначе
233   Объявляет — VectorRegister4i i0 = VectorIntLoad(s);
234   Вызывает VectorIntStore(i0, d)
235   Обновляет s операцией += с 16 + 16 - ((size_t)d & 15)
236   Цикл с условием — while (s <= s_end)
238     Записывает в i0 значение VectorIntLoad(s - 16)
239     Вызывает VectorIntStoreAligned(i0, s - 16 + ofs_to_dest)
240     Обновляет s операцией += с 16
243   Записывает в i0 значение VectorIntLoad(s_end - 16)
244   Вызывает VectorIntStore(i0, s_end + ofs_to_dest - 16)
```

<a id="sym-1590970"></a>

## VectorVM::Runtime::VVMMemSet32

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 248 · function

```
void VectorVM::Runtime::VVMMemSet32(void * dst,uint32 val,size_t num_vals)
```

AST с фрагментами · строки 248–273

```
250 Если (num_vals <= 4)
252   Объявляет — uint32 *dst32 = (uint32 *)dst;
253   Выбор ветви — switch (num_vals)
255     Ветка 4
255       Вызывает VectorIntStore(VectorIntSet1(val), dst)
255       Выходит из ближайшего цикла или switch — break;
256     Ветка 3
256       Записывает в dst32[2] значение val
257     Ветка 2
257       Записывает в dst32[1] значение val
258     Ветка 1
258       Записывает в dst32[0] значение val
259     Ветка 0
259       Выходит из ближайшего цикла или switch — break;
262 Иначе
264   Объявляет — VectorRegister4i v4 = VectorIntSet1(val);
265   Объявляет — char *RESTRICT ptr = (char *)dst;
266   Объявляет — char *RESTRICT end_ptr = ptr + num_vals * sizeof(val) - sizeof(v4);
267   Цикл с условием — while (ptr < end_ptr)
268     Вызывает VectorIntStore(v4, ptr)
269     Обновляет ptr операцией += с sizeof(v4)
271   Вызывает VectorIntStore(v4, end_ptr)
```

<a id="sym-1590971"></a>

## VectorVM::Runtime::VVMMemSet16

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 275 · function

```
void VectorVM::Runtime::VVMMemSet16(void * dst,uint16 val,size_t num_vals)
```

AST с фрагментами · строки 275–313

```
277 Объявляет — VectorRegister4i Val4 = VectorIntLoad1_16(&val);
278 Если (num_vals <= 8)
280   Объявляет — uint16 *dst16 = (uint16 *)dst;
281   Выбор ветви — switch (num_vals)
283     Ветка 8
283       Вызывает VectorIntStore(Val4, dst16)
284       Выходит из ближайшего цикла или switch — break;
285     Ветка 7
285       Вызывает VectorIntStore_16(Val4, dst16)
286       Вызывает VectorIntStore_16(Val4, dst16 + 3)
287       Выходит из ближайшего цикла или switch — break;
288     Ветка 6
288       Вызывает VectorIntStore_16(Val4, dst16)
289       Вызывает VectorIntStore_16(Val4, dst16 + 2)
290       Выходит из ближайшего цикла или switch — break;
291     Ветка 5
291       Вызывает VectorIntStore_16(Val4, dst16)
292       Вызывает VectorIntStore_16(Val4, dst16 + 1)
293       Выходит из ближайшего цикла или switch — break;
294     Ветка 4
294       Вызывает VectorIntStore_16(Val4, dst16)
295       Выходит из ближайшего цикла или switch — break;
296     Ветка 3
296       Записывает в dst16[2] значение val
297     Ветка 2
297       Записывает в dst16[1] значение val
298     Ветка 1
298       Записывает в dst16[0] значение val
299     Ветка 0
299       Выходит из ближайшего цикла или switch — break;
302 Иначе
304   Объявляет — char *RESTRICT ptr = (char *)dst;
305   Объявляет — char *RESTRICT end_ptr = ptr + num_vals * sizeof(val) - sizeof(Val4);
306   Цикл с условием — while (ptr < end_ptr)
308     Вызывает VectorIntStore(Val4, ptr)
309     Обновляет ptr операцией += с sizeof(Val4)
311   Вызывает VectorIntStore(Val4, end_ptr)
```

<a id="sym-1590972"></a>

## VectorVM::Runtime::SetupBatchStatePtrs

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 315 · function

```
void VectorVM::Runtime::SetupBatchStatePtrs(FVectorVMExecContext * ExecCtx,FVectorVMBatchState * BatchState)
```

AST · строки 315–443

```
317 Объявляет — uint8 *BatchDataPtr = (uint8 *) VVM_ALIGN_64((size_t)BatchState + sizeof(FVectorVMBatchState));
318 Объявляет — size_t NumPtrRegsInTable = ExecCtx->VVMState->NumTempRegisters + ExecCtx->VVMState->NumConstBuffers + ExecCtx->VVMState->NumInputBuffers * 2 + ExecCtx->VVMState->NumOutputBuffers;
319 Объявляет — uint32 NumLoops = ExecCtx->Internal.MaxInstancesPerChunk >> 2;
320 Записывает в BatchState->RegisterData значение (FVecReg *)BatchDataPtr
320 Обновляет BatchDataPtr операцией += с VVM_REG_SIZE * ExecCtx->VVMState->NumTempRegisters * NumLoops
321 Записывает в BatchState->RegPtrTable значение (uint8 **) BatchDataPtr
321 Обновляет BatchDataPtr операцией += с NumPtrRegsInTable * sizeof(uint32 *)
322 Записывает в BatchState->RegIncTable значение (uint8 *) BatchDataPtr
322 Обновляет BatchDataPtr операцией += с NumPtrRegsInTable
323 Записывает в BatchState->OutputMaskIdx значение (uint8 *) BatchDataPtr
323 Обновляет BatchDataPtr операцией += с ExecCtx->VVMState->MaxOutputDataSet * NumLoops
324 Записывает в BatchState->ChunkLocalData.StartingOutputIdxPerDataSet значение (uint32 *) BatchDataPtr
324 Обновляет BatchDataPtr операцией += с ExecCtx->VVMState->ChunkLocalDataOutputIdxNumBytes
325 Записывает в BatchState->ChunkLocalData.NumOutputPerDataSet значение (uint32 *) BatchDataPtr
325 Обновляет BatchDataPtr операцией += с ExecCtx->VVMState->ChunkLocalNumOutputNumBytes
326 Записывает в BatchState->ChunkLocalData.OutputMaskIdx значение (uint8 **) BatchDataPtr
326 Обновляет BatchDataPtr операцией += с ExecCtx->VVMState->ChunkLocalOutputMaskIdxNumBytes
327 Записывает в BatchState->ChunkLocalData.RandCounters значение nullptr
329 Цикл — for (uint32 i = 0; i < ExecCtx->VVMState->MaxOutputDataSet; ++i)
331   Записывает в BatchState->ChunkLocalData.OutputMaskIdx[i] значение BatchState->OutputMaskIdx + i * NumLoops
335 Объявляет — size_t PtrBeforeExtFnDecodeReg = (size_t)BatchDataPtr;
336 Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.RegData значение (uint32 **)BatchDataPtr
336 Обновляет BatchDataPtr операцией += с sizeof(FVecReg *) * ExecCtx->VVMState->MaxExtFnRegisters
337 Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.RegInc значение (uint8 *)BatchDataPtr
337 Обновляет BatchDataPtr операцией += с sizeof(uint8) * ExecCtx->VVMState->MaxExtFnRegisters
338 Записывает в BatchDataPtr значение (uint8 *)VVM_PTR_ALIGN(BatchDataPtr)
339 Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.DummyRegs значение (FVecReg *)BatchDataPtr
339 Обновляет BatchDataPtr операцией += с sizeof(FVecReg) * ExecCtx->VVMState->NumDummyRegsRequired
341 Объявляет — size_t PtrStart = (size_t)BatchState;
342 Объявляет — size_t PtrAfterExtFnDecodeReg = (size_t)BatchDataPtr;
343 Вызывает check(PtrAfterExtFnDecodeReg - PtrStart <= ExecCtx->VVMState->BatchOverheadSize + ExecCtx->Internal.PerBatchRegisterDataBytesRequired)
346 Объявляет — uint32 **TempRegPtr = (uint32 **)BatchState->RegPtrTable;
347 Объявляет — uint32 **ConstBuffPtr = TempRegPtr + ExecCtx->VVMState->NumTempRegisters;
348 Объявляет — uint32 **InputPtr = ConstBuffPtr + ExecCtx->VVMState->NumConstBuffers;
349 Объявляет — uint32 **OutputPtr = InputPtr + ExecCtx->VVMState->NumInputBuffers * 2;
351 Операция — static_assert(sizeof(FVecReg) == 16);
352 Вызывает FMemory::Memset(BatchState->RegIncTable, sizeof(FVecReg), NumPtrRegsInTable)
355 Цикл — for (uint32 i = 0; i < ExecCtx->VVMState->NumTempRegisters; ++i)
357   Записывает в TempRegPtr[i] значение (uint32 *)(BatchState->RegisterData + i * NumLoops)
360 Цикл — for (uint32 i = 0; i < ExecCtx->VVMState->NumConstBuffers; ++i)
362   Записывает в ConstBuffPtr[i] значение (uint32 *)(ExecCtx->VVMState->ConstantBuffers + i)
363   Записывает в BatchState->RegIncTable[ExecCtx->VVMState->NumTempRegisters + i] значение 0
366 Объявляет — int NoAdvCounter = 0;
367 Цикл — for (uint32 i = 0; i < ExecCtx->VVMState->NumInputBuffers; ++i)
369   Объявляет — uint8 DataSetIdx = ExecCtx->VVMState->InputMapCacheIdx[i];
370   Объявляет — uint16 InputMapSrcIdx = ExecCtx->VVMState->InputMapCacheSrc[i];
372   Объявляет — uint32 **DataSetInputBuffers = (uint32 **)ExecCtx->DataSets[DataSetIdx].InputRegisters.GetData();
373   Объявляет — int32 InstanceOffset = ExecCtx->DataSets[DataSetIdx].InstanceOffset;
375   Объявляет — const bool bNoAdvanceInput = InputMapSrcIdx & 0x8000;
376   Объявляет — const bool bHalfInput = InputMapSrcIdx & 0x4000;
377   Записывает в InputMapSrcIdx значение InputMapSrcIdx & 0x3FFF
379   Объявляет — const int32 InputRegisterIndex = ExecCtx->VVMState->NumTempRegisters + ExecCtx->VVMState->NumConstBuffers + i;
381   Если (bNoAdvanceInput)
383     Записывает в InputPtr[i] значение (uint32 *)(ExecCtx->VVMState->ConstantBuffers + ExecCtx->VVMState->NumConstBuffers + NoAdvCounter)
384     Операция — ++NoAdvCounter
386     Записывает в BatchState->RegIncTable[InputRegisterIndex] значение 0
388     Если (bHalfInput)
390       Объявляет — uint16 *Ptr = (uint16 *)DataSetInputBuffers[InputMapSrcIdx] + InstanceOffset;
391       Объявляет — float val = FPlatformMath::LoadHalf(Ptr);
392       Объявляет — VectorRegister4f InputVal = VectorSet1(val);
393       Вызывает VectorStore(InputVal, (float *)InputPtr[i])
395     Иначе
397       Объявляет — uint32 *Ptr = (uint32 *)DataSetInputBuffers[InputMapSrcIdx] + InstanceOffset;
398       Объявляет — VectorRegister4i InputVal4 = VectorIntSet1(*Ptr);
399       Вызывает VectorIntStore(InputVal4, InputPtr[i])
402   Иначе
404     Объявляет — const uint32 DataTypeStride = bHalfInput ? 2 : 4;
405     Объявляет — const uint32 OffsetBytes = InstanceOffset * DataTypeStride;
410     Записывает в InputPtr[i] значение reinterpret_cast<uint32*>( reinterpret_cast<uint8*>(DataSetInputBuffers[InputMapSrcIdx]) + OffsetBytes)
415   Записывает в InputPtr[i + ExecCtx->VVMState->NumInputBuffers] значение InputPtr[i]
418 Цикл — for (uint32 i = 0; i < ExecCtx->VVMState->NumOutputBuffers; ++i)
420   Объявляет — const uint8 DataSetIdx = ExecCtx->VVMState->OutputRemapDataSetIdx[i];
421   Вызывает check(DataSetIdx < ExecCtx->DataSets.Num())
423   Объявляет — const uint16 OutputDataType = ExecCtx->VVMState->OutputRemapDataType[i];
424   Вызывает check(OutputDataType < UE_ARRAY_COUNT(FDataSetMeta::OutputRegisterTypeOffsets))
426   Объявляет — const uint16 OutputMapDst = ExecCtx->VVMState->OutputRemapDst[i];
428   Если (OutputMapDst == 0xFFFF)
430     Записывает в OutputPtr[i] значение nullptr
432   Иначе
434     Объявляет — const uint32 TypeOffset = ExecCtx->DataSets[DataSetIdx].OutputRegisterTypeOffsets[OutputDataType];
435     Объявляет — const uint32 OutputBufferIdx = TypeOffset + OutputMapDst;
436     Объявляет — const uint32 DataTypeStride = OutputDataType == 2 ? 2 : 4;
437     Объявляет — const uint32 InstanceOffsetBytes = ExecCtx->DataSets[DataSetIdx].InstanceOffset * DataTypeStride;
439     Записывает в OutputPtr[i] значение reinterpret_cast<uint32*>(ExecCtx->DataSets[DataSetIdx].OutputRegisters[OutputBufferIdx] + InstanceOffsetBytes)
```

<a id="sym-1590973"></a>

## VectorVM::Runtime::SetupRandStateForBatch

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 445 · function

```
void VectorVM::Runtime::SetupRandStateForBatch(FVectorVMBatchState * BatchState)
```

AST с фрагментами · строки 445–466

```
447 Объявляет — uint64 pcg_state = FPlatformTime::Cycles64();
448 Объявляет — uint64 pcg_inc = (((uint64)BatchState << 32) ^ 0XCAFEF00DD15EA5E5U) | 1;
449 Обновляет pcg_state операцией ^= с (FPlatformTime::Cycles64() << 32ULL)
451 Цикл — for (int i = 0; i < 5; ++i) //loop for xorwow internal state
453   Вызывает MS_ALIGN(16)
453   Объявляет — uint32 Values[4] GCC_ALIGN(16);
454   Цикл — for (int j = 0; j < 4; ++j)
456     Объявляет — uint64 old_state = pcg_state;
457     Записывает в pcg_state значение old_state * 6364136223846793005ULL + pcg_inc
458     Объявляет — uint32 xor_shifted = (uint32)(((old_state >> 18U) ^ old_state) >> 27U);
459     Объявляет — uint32 rot = old_state >> 59U;
460     Записывает в Values[j] значение (xor_shifted >> rot) | (xor_shifted << ((0U - rot) & 31))
462   Вызывает VectorIntStore(*(VectorRegister4i *)Values, BatchState->RandState.State + i)
464 Записывает в BatchState->RandState.Counters значение MakeVectorRegisterInt64(pcg_inc, pcg_state)
465 Вызывает BatchState->RandStream.GenerateNewSeed()
```

<a id="sym-1590974"></a>

## VectorVM::Runtime::VVMXorwowStep

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 468 · function

```
VM_FORCEINLINE VectorRegister4i VectorVM::Runtime::VVMXorwowStep(FVectorVMBatchState * BatchState)
```

AST · строки 468–483

```
470 Объявляет — VectorRegister4i t = BatchState->RandState.State[4];
471 Объявляет — VectorRegister4i s = BatchState->RandState.State[0];
472 Записывает в BatchState->RandState.State[4] значение BatchState->RandState.State[3]
473 Записывает в BatchState->RandState.State[3] значение BatchState->RandState.State[2]
474 Записывает в BatchState->RandState.State[2] значение BatchState->RandState.State[1]
475 Записывает в BatchState->RandState.State[1] значение s
476 Записывает в t значение VectorIntXor(t, VectorShiftRightImmLogical(t, 2))
477 Записывает в t значение VectorIntXor(t, VectorShiftLeftImm(t, 1))
478 Записывает в t значение VectorIntXor(t, VectorIntXor(s, VectorIntXor(s, VectorShiftLeftImm(s, 4))))
479 Записывает в BatchState->RandState.State[0] значение t
480 Записывает в BatchState->RandState.Counters значение VectorIntAdd(BatchState->RandState.Counters, VectorIntSet1(362437))
481 Объявляет — VectorRegister4i Result = VectorIntAdd(t, VectorIntLoad(&BatchState->RandState.Counters));
482 Возвращает Result
```

<a id="sym-1590975"></a>

## VectorVM::Runtime::VVMBuildMapTableCaches

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 485 · function

```
void VectorVM::Runtime::VVMBuildMapTableCaches(FVectorVMExecContext * ExecCtx)
```

AST · строки 485–553

```
488 Вызывает check(ExecCtx->ConstantTableCount <= 0xFF)
489 Вызывает check(ExecCtx->VVMState->NumConstBuffers <= 0xFFFF)
490 Цикл — for (uint32 i = 0; i < ExecCtx->VVMState->NumConstBuffers; ++i)
492   Объявляет — uint32 RemappedIdx = ExecCtx->VVMState->ConstRemapTable[i];
493   Объявляет — uint32 ConstCountAcc = 0;
494   Цикл — for (int j = 0; j < ExecCtx->ConstantTableCount; ++j)
496     Объявляет — const uint32 NumDWords = (uint32)ExecCtx->ConstantTableNumBytes[j] >> 2;
497     Если (ConstCountAcc + NumDWords > RemappedIdx)
499       Объявляет — const uint32 *SrcConstArray = (uint32 *)ExecCtx->ConstantTableData[j];
500       Объявляет — uint32 Idx = RemappedIdx - ConstCountAcc;
501       Вызывает check(Idx < 0xFFFF)
502       Записывает в ExecCtx->VVMState->ConstMapCacheIdx[i] значение j
503       Записывает в ExecCtx->VVMState->ConstMapCacheSrc[i] значение (uint16)(Idx)
504       Выходит из ближайшего цикла или switch — break;
506     Обновляет ConstCountAcc операцией += с NumDWords
511 Если (ExecCtx->VVMState->NumInputDataSets > 0)
513   Объявляет — int InputCounter = 0;
514   Объявляет — int NumInputDataSets = VVM_MIN(ExecCtx->VVMState->NumInputDataSets, (uint32)ExecCtx->DataSets.Num());
515   Цикл — for (int i = 0; i < NumInputDataSets; ++i)
517     Объявляет — uint32 **DataSetInputBuffers = (uint32 **)ExecCtx->DataSets[i].InputRegisters.GetData();
520     Цикл — for (int j = 0; j < 3; ++j)
522       Объявляет — int NumInputsThisType = ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + j + 1] - ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + j];
523       Объявляет — int TypeOffset = ExecCtx->DataSets[i].InputRegisterTypeOffsets[j];
524       Цикл — for (int k = 0; k < NumInputsThisType; ++k)
526         Объявляет — int RemapIdx = ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + j] + k;
527         Записывает в ExecCtx->VVMState->InputMapCacheIdx[InputCounter] значение i
528         Записывает в ExecCtx->VVMState->InputMapCacheSrc[InputCounter] значение TypeOffset + ExecCtx->VVMState->InputRemapTable[RemapIdx] | (((j & 2) << 13))
529         Операция — ++InputCounter
533     Если (ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + 7] > 0)
537       Цикл — for (int j = 0; j < 3; ++j)
539         Объявляет — int NumInputsThisType = ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + j + 4] - ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + j + 3];
540         Объявляет — int TypeOffset = ExecCtx->DataSets[i].InputRegisterTypeOffsets[j];
541         Цикл — for (int k = 0; k < NumInputsThisType; ++k)
543           Объявляет — int RemapIdx = ExecCtx->VVMState->InputDataSetOffsets[(i << 3) + j + 3] + k;
544           Записывает в ExecCtx->VVMState->InputMapCacheIdx[InputCounter] значение i
545           Записывает в ExecCtx->VVMState->InputMapCacheSrc[InputCounter] значение (TypeOffset + ExecCtx->VVMState->InputRemapTable[RemapIdx]) | 0x8000 | (((j & 2) << 13))
546           Операция — ++InputCounter
551   Вызывает check(InputCounter == ExecCtx->VVMState->NumInputBuffers)
```

<a id="sym-1590976"></a>

## VectorVM::Runtime::VVM_Output32_from_16

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 573 · function

```
const uint8 * VectorVM::Runtime::VVM_Output32_from_16(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx)
```

AST · строки 573–577

```
575 Вызывает VVM_OUTPUT_FUNCTION_HEADER(EVectorVMOp::outputdata_float)
576 Операция — VVM_OUTPUT_FUNCTION_FOOTER
```

<a id="sym-1590977"></a>

## VectorVM::Runtime::VVM_Output16_from_16

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 579 · function

```
const uint8 * VectorVM::Runtime::VVM_Output16_from_16(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx)
```

AST с фрагментами · строки 579–657

```
581 Вызывает VVM_OUTPUT_FUNCTION_HEADER(EVectorVMOp::outputdata_half)
582 Если (CT_MultipleLoops)
584   Если (NumOutputInstances == BatchState->ChunkLocalData.NumInstancesThisChunk)
586     Цикл — for (int j = 0; j < NumOutputLoops; ++j)
588       Объявляет — int SrcInc = RegIncTable[SrcIndices[j]];
589       Объявляет — uint32 * SrcReg = (uint32 *)RegPtrTable[SrcIndices[j]];
590       Объявляет — uint32 * DstReg = (uint32 *)RegPtrTable[DstIndices[j]];
591       Если (SrcReg != DstReg)
593         Если (SrcInc == 0)
595           Вызывает VVMMemSet16(DstReg, *SrcReg, NumOutputInstances)
597         Иначе
599           Вызывает VVMMemCpy(DstReg, SrcReg, sizeof(uint16) * NumOutputInstances)
604   Иначе
604     Если (NumOutputInstances > 0)
606       Цикл — for (int j = 0; j < NumOutputLoops; ++j)
608         Объявляет — int SrcInc = RegIncTable[SrcIndices[j]];
609         Объявляет — uint64 *DstReg = (uint64 *)RegPtrTable[DstIndices[j]];
611         Если (SrcInc == 0)
613           Объявляет — uint64 Val = *(uint64 *)RegPtrTable[SrcIndices[j]];
614           Операция — uint64 *RESTRICT DstEnd = DstReg + NumOutputInstances
615           Операция — uint64 *RESTRICT Ptr = DstReg
616           Цикл с условием — while (Ptr < DstEnd)
618             Записывает в *Ptr значение Val
619             Операция — Ptr++
622         Иначе
624           Объявляет — int NumLoops = (int)((BatchState->ChunkLocalData.NumInstancesThisChunk + 3) & ~3) >> 2;
625           Объявляет — char * SrcPtr = (char *)RegPtrTable[SrcIndices[j]];
626           Объявляет — char * DstPtr = (char *)DstReg;
627           Операция — uint8 * RESTRICT TblIdxPtr = OutputMaskIdx[DataSetIdx]
628           Операция — uint8 * RESTRICT TblIdxEndPtr = TblIdxPtr + NumLoops
629           Цикл с условием — while (TblIdxPtr < TblIdxEndPtr)
631             Объявляет — uint8 TblIdx = *TblIdxPtr++;
632             Объявляет — VectorRegister4i Mask = ((VectorRegister4i *)VVM_PSHUFB_OUTPUT_TABLE16)[TblIdx];
633             Объявляет — VectorRegister4i Src = VectorIntLoad_16(SrcPtr);
634             Объявляет — VectorRegister4i Val = VVM_pshufb(Src, Mask);
635             Вызывает VectorIntStore_16(Val, DstPtr)
636             Обновляет SrcPtr операцией += с sizeof(uint16) * 4
637             Обновляет DstPtr операцией += с VVM_OUTPUT_ADVANCE_TABLE16[TblIdx]
643 Иначе
645   Объявляет — uint8 OutputMask = OutputMaskIdx[DataSetIdx][0];
646   Цикл — for (int j = 0; j < NumOutputLoops; ++j)
648     Объявляет — uint32 *SrcReg = (uint32 *)RegPtrTable[SrcIndices[j]];
649     Объявляет — uint32 *DstReg = (uint32 *)RegPtrTable[DstIndices[j]];
650     Объявляет — VectorRegister4i Mask = ((VectorRegister4i *)VVM_PSHUFB_OUTPUT_TABLE16)[OutputMask];
651     Объявляет — VectorRegister4i Src = VectorIntLoad(SrcReg);
652     Объявляет — VectorRegister4i Val = VVM_pshufb(Src, Mask);
653     Вызывает VectorIntStore_16(Val, DstReg)
656 Операция — VVM_OUTPUT_FUNCTION_FOOTER
```

<a id="sym-1590978"></a>

## VectorVM::Runtime::VVM_Output16

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 659 · function

```
const uint8 * VectorVM::Runtime::VVM_Output16(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx)
```

AST с фрагментами · строки 659–742

```
661 Вызывает VVM_OUTPUT_FUNCTION_HEADER(EVectorVMOp::outputdata_half)
663 Если (CT_MultipleLoops)
665   Если (NumOutputInstances == BatchState->ChunkLocalData.NumInstancesThisChunk)
667     Цикл — for (int j = 0; j < NumOutputLoops; ++j)
669       Объявляет — int SrcInc = RegIncTable[SrcIndices[j]];
670       Операция — uint32 * RESTRICT SrcReg = (uint32 *)RegPtrTable[SrcIndices[j]]
671       Операция — uint16 * RESTRICT DstReg = (uint16 *)RegPtrTable[DstIndices[j]]
672       Вызывает check((void *)SrcReg != (void *)DstReg)
673       Если (SrcInc == 0)
676         Объявляет — uint16 Val[8];
677         Вызывает VVM_floatToHalf(&Val, (float *)SrcReg)
678         Вызывает VVMMemSet16(DstReg, Val[0], NumOutputInstances)
680       Иначе
682         Операция — uint16 * RESTRICT DstEnd = DstReg + NumOutputInstances
683         Цикл с условием — while (DstReg < DstEnd)
685           Вызывает VVM_floatToHalf(DstReg, (float *)SrcReg)
686           Обновляет SrcReg операцией += с 4
687           Обновляет DstReg операцией += с 4
692   Иначе
692     Если (NumOutputInstances > 0)
694       Цикл — for (int j = 0; j < NumOutputLoops; ++j)
696         Объявляет — int SrcInc = RegIncTable[SrcIndices[j]];
697         Объявляет — char *DstReg = (char *)RegPtrTable[DstIndices[j]];
698         Если (SrcInc == 0)
700           Объявляет — uint16 Val[8];
701           Вызывает VVM_floatToHalf(&Val, (float *)RegPtrTable[SrcIndices[j]])
702           Вызывает VVMMemSet16(DstReg, Val[0], NumOutputInstances)
704         Иначе
706           Объявляет — int NumLoops = (int)((BatchState->ChunkLocalData.NumInstancesThisChunk + 3) & ~3) >> 2;
707           Объявляет — char * SrcPtr = (char *)RegPtrTable[SrcIndices[j]];
708           Объявляет — char * DstPtr = DstReg;
709           Операция — uint8 * RESTRICT TblIdxPtr = OutputMaskIdx[DataSetIdx]
710           Операция — uint8 * RESTRICT TblIdxEndPtr = TblIdxPtr + NumLoops
712           Цикл с условием — while (TblIdxPtr < TblIdxEndPtr)
714             Объявляет — uint8 TblIdx = *TblIdxPtr++;
715             Объявляет — VectorRegister4i Mask = ((VectorRegister4i *)VVM_PSHUFB_OUTPUT_TABLE16)[TblIdx];
716             Объявляет — VectorRegister4i Src = VectorIntLoad((VectorRegister4i *)SrcPtr);
717             Объявляет — VectorRegister4i Val;
718             Вызывает FPlatformMath::VectorStoreHalf((uint16*) &Val, (float*)SrcPtr)
719             Вызывает VectorIntStore_16(VVM_pshufb(Val, Mask), DstPtr)
720             Обновляет SrcPtr операцией += с sizeof(VectorRegister4i)
721             Обновляет DstPtr операцией += с VVM_OUTPUT_ADVANCE_TABLE16[TblIdx]
727 Иначе
729   Объявляет — uint8 OutputMask = OutputMaskIdx[DataSetIdx][0];
730   Цикл — for (int j = 0; j < NumOutputLoops; ++j)
732     Объявляет — float * SrcReg = (float *) RegPtrTable[SrcIndices[j]];
733     Объявляет — uint16 *DstReg = (uint16 *)RegPtrTable[DstIndices[j]];
735     Объявляет — VectorRegister4i Mask = ((VectorRegister4i *)VVM_PSHUFB_OUTPUT_TABLE16)[OutputMask];
736     Объявляет — VectorRegister4i HalfVals;
737     Вызывает FPlatformMath::VectorStoreHalf((uint16*) &HalfVals, SrcReg)
738     Вызывает VectorIntStore_16(VVM_pshufb(HalfVals, Mask), DstReg)
741 Операция — VVM_OUTPUT_FUNCTION_FOOTER
```

<a id="sym-1590979"></a>

## VectorVM::Runtime::VVM_Output32

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 744 · function

```
const uint8 * VectorVM::Runtime::VVM_Output32(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx)
```

AST с фрагментами · строки 744–822

```
746 Вызывает VVM_OUTPUT_FUNCTION_HEADER(InsPtr[-1])
747 Если (CT_MultipleLoops)
749   Если (NumOutputInstances == BatchState->ChunkLocalData.NumInstancesThisChunk)
751     Цикл — for (int j = 0; j < NumOutputLoops; ++j)
753       Объявляет — int SrcInc = RegIncTable[SrcIndices[j]];
754       Объявляет — uint32 * SrcReg = (uint32 *)RegPtrTable[SrcIndices[j]];
755       Объявляет — uint32 * DstReg = (uint32 *)RegPtrTable[DstIndices[j]];
756       Если (SrcReg != DstReg)
758         Если (SrcInc == 0)
760           Вызывает VVMMemSet32(DstReg, *SrcReg, NumOutputInstances)
762         Иначе
764           Вызывает VVMMemCpy(DstReg, SrcReg, sizeof(uint32) * NumOutputInstances)
769   Иначе
769     Если (NumOutputInstances > 0)
771       Цикл — for (int j = 0; j < NumOutputLoops; ++j)
773         Объявляет — int SrcInc = RegIncTable[SrcIndices[j]];
774         Объявляет — char *DstReg = (char *)RegPtrTable[DstIndices[j]];
775         Если (SrcInc == 0)
777           Объявляет — VectorRegister4i Val = *(VectorRegister4i *)RegPtrTable[SrcIndices[j]];
778           Объявляет — char * RESTRICT PtrEnd = DstReg + sizeof(uint32) * NumOutputInstances;
779           Объявляет — char * RESTRICT Ptr = DstReg;
780           Цикл с условием — while (Ptr < PtrEnd)
782             Вызывает VectorIntStore(Val, Ptr)
783             Обновляет Ptr операцией += с sizeof(VectorRegister4i)
786         Иначе
788           Объявляет — int NumLoops = (int)((BatchState->ChunkLocalData.NumInstancesThisChunk + 3) & ~3) >> 2;
789           Объявляет — char * SrcPtr = (char *)RegPtrTable[SrcIndices[j]];
790           Объявляет — char * DstPtr = DstReg;
791           Операция — uint8 * RESTRICT TblIdxPtr = OutputMaskIdx[DataSetIdx]
792           Операция — uint8 * RESTRICT TblIdxEndPtr = TblIdxPtr + NumLoops
793           Цикл с условием — while (TblIdxPtr < TblIdxEndPtr)
796             Объявляет — uint8 TblIdx = *TblIdxPtr++;
797             Объявляет — VectorRegister4i Mask = ((VectorRegister4i *)VVM_PSHUFB_OUTPUT_TABLE)[TblIdx];
798             Объявляет — VectorRegister4i Src = VectorIntLoad(SrcPtr);
799             Объявляет — VectorRegister4i Val = VVM_pshufb(Src, Mask);
800             Вызывает VectorIntStore(Val, DstPtr)
801             Обновляет SrcPtr операцией += с sizeof(VectorRegister4i)
802             Обновляет DstPtr операцией += с VVM_OUTPUT_ADVANCE_TABLE[TblIdx]
808 Иначе
810   Объявляет — uint8 OutputMask = OutputMaskIdx[DataSetIdx][0];
811   Цикл — for (int j = 0; j < NumOutputLoops; ++j)
813     Объявляет — uint32 *SrcReg = (uint32 *)RegPtrTable[SrcIndices[j]];
814     Объявляет — uint32 *DstReg = (uint32 *)RegPtrTable[DstIndices[j]];
815     Объявляет — VectorRegister4i Mask = ((VectorRegister4i *)VVM_PSHUFB_OUTPUT_TABLE)[OutputMask];
816     Объявляет — VectorRegister4i Src = VectorIntLoad(SrcReg);
817     Объявляет — VectorRegister4i Val = VVM_pshufb(Src, Mask);
818     Вызывает VectorIntStore(Val, DstReg)
821 Операция — VVM_OUTPUT_FUNCTION_FOOTER
```

<a id="sym-1590980"></a>

## VectorVM::Runtime::VVM_acquireindex

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 824 · function

```
const uint8 * VectorVM::Runtime::VVM_acquireindex(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx)
```

AST · строки 824–878

```
826 Объявляет — uint32 *InputPtr = (uint32 *)BatchState->RegPtrTable[((uint16 *)InsPtr)[0]];
827 Объявляет — uint32 InputInc = ((uint32)BatchState->RegIncTable[((uint16 *)InsPtr)[0]]) >> 2;
828 Объявляет — uint8 DataSetIdx = InsPtr[2];
829 Объявляет — uint8 *OutputPtr = BatchState->ChunkLocalData.OutputMaskIdx[DataSetIdx];
830 Объявляет — uint32 NumOutputInstances = 0;
831 Если (CT_MultipleLoops)
833   Объявляет — int NumFullLoops = BatchState->ChunkLocalData.NumInstancesThisChunk >> 2;
834   Объявляет — int NumLeftoverInstances = BatchState->ChunkLocalData.NumInstancesThisChunk - (NumFullLoops << 2);
836   Цикл — for (int i = 0; i < NumFullLoops; ++i)
838     Объявляет — uint32 idx = ((InputPtr[0] & (1 << 31)) >> 31) | ((InputPtr[1] & (1 << 31)) >> 30) | ((InputPtr[2] & (1 << 31)) >> 29) | ((InputPtr[3] & (1 << 31)) >> 28);
842     Обновляет InputPtr операцией += с InputInc
843     Записывает в OutputPtr[i] значение (uint8)idx
844     Обновляет NumOutputInstances операцией += с VVM_OUTPUT_ADVANCE_TABLE[idx]
846   Если (NumLeftoverInstances > 0)
848     Объявляет — uint32 Index = 0;
849     Выбор ветви — switch (NumLeftoverInstances)
851       Ветка 1
851         Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31)
851         Выходит из ближайшего цикла или switch — break;
852       Ветка 2
852         Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31) | ((InputPtr[1] & (1 << 31)) >> 30)
852         Выходит из ближайшего цикла или switch — break;
853       Ветка 3
853         Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31) | ((InputPtr[1] & (1 << 31)) >> 30) | ((InputPtr[2] & (1 << 31)) >> 29)
853         Выходит из ближайшего цикла или switch — break;
855     Записывает в OutputPtr[NumFullLoops] значение Index
856     Обновляет NumOutputInstances операцией += с VVM_OUTPUT_ADVANCE_TABLE[Index]
858   Обновляет NumOutputInstances операцией >>= с 2
860 Иначе
862   Объявляет — uint32 Index = 0;
863   Выбор ветви — switch (BatchState->ChunkLocalData.NumInstancesThisChunk)
865     Ветка 1
865       Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31)
865       Выходит из ближайшего цикла или switch — break;
866     Ветка 2
866       Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31) | ((InputPtr[1] & (1 << 31)) >> 30)
866       Выходит из ближайшего цикла или switch — break;
867     Ветка 3
867       Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31) | ((InputPtr[1] & (1 << 31)) >> 30) | ((InputPtr[2] & (1 << 31)) >> 29)
867       Выходит из ближайшего цикла или switch — break;
868     Ветка 4
868       Записывает в Index значение ((InputPtr[0] & (1 << 31)) >> 31) | ((InputPtr[1] & (1 << 31)) >> 30) | ((InputPtr[2] & (1 << 31)) >> 29) | ((InputPtr[3] & (1 << 31)) >> 28)
868       Выходит из ближайшего цикла или switch — break;
870   Записывает в OutputPtr[0] значение Index
871   Обновляет NumOutputInstances операцией += с VVM_OUTPUT_ADVANCE_TABLE[Index] >> 2
874 Записывает в BatchState->ChunkLocalData.StartingOutputIdxPerDataSet[DataSetIdx] значение ExecCtx->DataSets[DataSetIdx].InstanceOffset + FPlatformAtomics::InterlockedAdd(ExecCtx->VVMState->NumOutputPerDataSet + DataSetIdx, NumOutputInstances)
875 Обновляет BatchState->ChunkLocalData.NumOutputPerDataSet[DataSetIdx] операцией += с NumOutputInstances
877 Возвращает InsPtr + 4
```

<a id="sym-1590981"></a>

## VectorVM::Runtime::VVM_exec_index

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 880 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_exec_index(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,int NumLoops)
```

AST · строки 880–900

```
882 Если (CT_MultipleLoops)
884   Объявляет — uint8 *P0 = BatchState->RegPtrTable[((uint16 *)InsPtr)[0]];
885   Объявляет — VectorRegister4i Val = VectorIntAdd(VectorIntSet1(BatchState->ChunkLocalData.StartInstanceThisChunk), VVM_m128iConst(ZeroOneTwoThree));
886   Объявляет — VectorRegister4i Four = VectorIntSet1(4);
887   Объявляет — uint8 *End = P0 + sizeof(FVecReg) * NumLoops;
888   Тело цикла — do
890     Вызывает VectorIntStore(Val, P0)
891     Записывает в Val значение VectorIntAdd(Val, Four)
892     Обновляет P0 операцией += с sizeof(FVecReg)
888   Условие продолжения — (P0 < End)
895 Иначе
897   Вызывает VectorIntStore(VVM_m128iConst(ZeroOneTwoThree), BatchState->RegPtrTable[((uint16 *)InsPtr)[0]])
899 Возвращает InsPtr + 3
```

<a id="sym-1590982"></a>

## VectorVM::Runtime::VVM_exec_indexf

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 902 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_exec_indexf(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,int NumLoops)
```

AST · строки 902–923

```
904 Если (CT_MultipleLoops)
906   Объявляет — uint8 *P0 = BatchState->RegPtrTable[((uint16 *)InsPtr)[0]];
907   Объявляет — VectorRegister4i Val = VectorIntAdd(VectorIntSet1(BatchState->ChunkLocalData.StartInstanceThisChunk), VVM_m128iConst(ZeroOneTwoThree));
908   Объявляет — VectorRegister4i Four = VectorIntSet1(4);
909   Объявляет — uint8 *End = P0 + sizeof(FVecReg) * NumLoops;
910   Тело цикла — do
913     Вызывает VectorStore(VectorIntToFloat(Val), (float *)P0)
914     Записывает в Val значение VectorIntAdd(Val, Four)
915     Обновляет P0 операцией += с sizeof(FVecReg)
910   Условие продолжения — (P0 < End)
918 Иначе
920   Вызывает VectorStore(VVM_m128Const(ZeroOneTwoThree), (float *)BatchState->RegPtrTable[((uint16 *)InsPtr)[0]])
922 Возвращает InsPtr + 3
```

<a id="sym-1590983"></a>

## VectorVM::Runtime::VVM_exec_index_addi

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 925 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_exec_index_addi(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,int NumLoops)
```

AST · строки 925–951

```
927 Если (CT_MultipleLoops)
929   Объявляет — uint8 *P0 = BatchState->RegPtrTable[((uint16 *)InsPtr)[0]];
930   Объявляет — uint8 *P1 = BatchState->RegPtrTable[((uint16 *)InsPtr)[1]];
931   Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[((uint16 *)InsPtr)[0]];
932   Объявляет — VectorRegister4i Val = VectorIntAdd(VectorIntSet1(BatchState->ChunkLocalData.StartInstanceThisChunk), VVM_m128iConst(ZeroOneTwoThree));
933   Объявляет — VectorRegister4i Four = VectorIntSet1(4);
934   Объявляет — uint8 *End = P1 + sizeof(FVecReg) * NumLoops;
935   Тело цикла — do
937     Объявляет — VectorRegister4i R0 = VectorIntLoad(P0);
938     Обновляет P0 операцией += с Inc0
939     Вызывает VectorIntStore(VectorIntAdd(Val, R0), P1)
940     Записывает в Val значение VectorIntAdd(Val, Four)
941     Обновляет P1 операцией += с sizeof(FVecReg)
935   Условие продолжения — (P1 < End)
944 Иначе
946   Объявляет — VectorRegister4i R0 = VectorIntLoad(BatchState->RegPtrTable[((uint16 *)InsPtr)[0]]);
947   Объявляет — VectorRegister4i Res = VectorIntAdd(R0, VVM_m128iConst(ZeroOneTwoThree));
948   Вызывает VectorIntStore(Res, BatchState->RegPtrTable[((uint16 *)InsPtr)[1]])
950 Возвращает InsPtr + 5
```

<a id="sym-1590984"></a>

## VectorVM::Runtime::VVM_nextRandom

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 953 · function

```
VM_FORCEINLINE VectorRegister4f VectorVM::Runtime::VVM_nextRandom(FVectorVMBatchState * BatchState,VectorRegister4f a)
```

AST · строки 953–956

```
955 Возвращает VectorMultiply(VectorSubtract(VectorRegister4f(VectorCastIntToFloat(VectorIntOr(VectorShiftRightImmLogical(VVMXorwowStep(BatchState), 9), VectorIntSet1(0x3F800000)))), VVM_m128Const(One)), a)
```

<a id="sym-1590985"></a>

## VectorVM::Runtime::VVM_SafeIntDivide

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 958 · function

```
VM_FORCEINLINE int32 VectorVM::Runtime::VVM_SafeIntDivide(int32 Numerator,int32 Denominator)
```

AST · строки 958–973

```
960 Объявляет — static constexpr int32 MinIntValue = std::numeric_limits<int32>::min();
961 Объявляет — static constexpr int32 MaxIntValue = std::numeric_limits<int32>::max();
963 Если (Denominator == 0)
965   Возвращает 0
967 Иначе
967   Если ((Denominator == -1) && (Numerator == MinIntValue))
969     Возвращает MaxIntValue
972 Возвращает Numerator / Denominator
```

<a id="sym-1590986"></a>

## VectorVM::Runtime::VVMIntDiv

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 975 · function

```
VM_FORCEINLINE VectorRegister4i VectorVM::Runtime::VVMIntDiv(VectorRegister4i v0,VectorRegister4i v1)
```

AST · строки 975–987

```
977 Объявляет — const int32 *v0_4 = reinterpret_cast<const int32*>(&v0);
978 Объявляет — const int32 *v1_4 = reinterpret_cast<const int32*>(&v1);
980 Объявляет — FVVM_VUI4 res;
981 Записывает в res.i4[0] значение VVM_SafeIntDivide(v0_4[0], v1_4[0])
982 Записывает в res.i4[1] значение VVM_SafeIntDivide(v0_4[1], v1_4[1])
983 Записывает в res.i4[2] значение VVM_SafeIntDivide(v0_4[2], v1_4[2])
984 Записывает в res.i4[3] значение VVM_SafeIntDivide(v0_4[3], v1_4[3])
986 Возвращает res.v
```

<a id="sym-1590987"></a>

## VectorVM::Runtime::VVM_random

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 990 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_random(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 990–1016

```
992 Объявляет — uint16* RegIndices = (uint16*)InsPtr;
993 Объявляет — uint8 *P0 = BatchState->RegPtrTable[RegIndices[0]];
994 Объявляет — uint8 *P1 = BatchState->RegPtrTable[RegIndices[1]];
995 Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[RegIndices[0]];
996 Если (CT_MultipleLoops)
998   Объявляет — uint8 *End = P1 + sizeof(FVecReg) * NumLoops;
999   Тело цикла — do
1001     Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1002     Обновляет P0 операцией += с Inc0
1003     Объявляет — VectorRegister4f Res = VVM_nextRandom(BatchState, R0);
1004     Вызывает VectorStore(Res, (float *)P1)
1005     Обновляет P1 операцией += с sizeof(FVecReg)
999   Условие продолжения — (P1 < End)
1008 Иначе
1010   Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1011   Объявляет — VectorRegister4f Res = VVM_nextRandom(BatchState, R0);
1012   Вызывает VectorStore(Res, (float *)P1)
1015 Возвращает InsPtr + 5
```

<a id="sym-1590988"></a>

## VectorVM::Runtime::VVM_randomi

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1018 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_randomi(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 1018–1043

```
1020 Объявляет — uint16* RegIndices = (uint16*)InsPtr;
1021 Объявляет — uint8 *P0 = BatchState->RegPtrTable[RegIndices[0]];
1022 Объявляет — uint8 *P1 = BatchState->RegPtrTable[RegIndices[1]];
1023 Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[RegIndices[0]];
1024 Если (CT_MultipleLoops)
1026   Объявляет — uint8 *End = P1 + sizeof(FVecReg) * NumLoops;
1027   Тело цикла — do
1029     Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1030     Обновляет P0 операцией += с Inc0
1031     Объявляет — VectorRegister4f Res = VVM_nextRandom(BatchState, R0);
1032     Вызывает VectorIntStore(VectorFloatToInt(Res), P0)
1033     Обновляет P1 операцией += с sizeof(FVecReg)
1027   Условие продолжения — (P1 < End)
1036 Иначе
1038   Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1039   Объявляет — VectorRegister4f Res = VVM_nextRandom(BatchState, R0);
1040   Вызывает VectorIntStore(VectorFloatToInt(Res), P0)
1042 Возвращает InsPtr + 5
```

<a id="sym-1590989"></a>

## VectorVM::Runtime::VVM_random_add

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1045 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_random_add(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 1045–1077

```
1047 Объявляет — uint16* RegIndices = (uint16*)InsPtr;
1048 Объявляет — uint8 *P0 = BatchState->RegPtrTable[RegIndices[0]];
1049 Объявляет — uint8 *P1 = BatchState->RegPtrTable[RegIndices[1]];
1050 Объявляет — uint8 *P2 = BatchState->RegPtrTable[RegIndices[2]];
1051 Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[RegIndices[0]];
1052 Объявляет — uint32 Inc1 = (uint32)BatchState->RegIncTable[RegIndices[1]];
1054 Если (CT_MultipleLoops)
1056   Объявляет — uint8 *End = P2 + sizeof(FVecReg) * NumLoops;
1057   Тело цикла — do
1059     Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1060     Объявляет — VectorRegister4f R1 = VectorLoad((float *)P1);
1061     Обновляет P0 операцией += с Inc0
1062     Обновляет P1 операцией += с Inc1
1063     Объявляет — VectorRegister4f Res = VectorAdd(VVM_nextRandom(BatchState, R0), R1);
1064     Вызывает VectorStore(Res, (float *)P2)
1065     Обновляет P2 операцией += с sizeof(FVecReg)
1057   Условие продолжения — (P2 < End)
1068 Иначе
1070   Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1071   Объявляет — VectorRegister4f R1 = VectorLoad((float *)P1);
1072   Объявляет — VectorRegister4f Res = VectorAdd(VVM_nextRandom(BatchState, R0), R1);
1073   Вызывает VectorStore(Res, (float *)P2)
1076 Возвращает InsPtr + 7
```

<a id="sym-1590990"></a>

## VectorVM::Runtime::VVM_random_2x

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1079 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_random_2x(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 1079–1111

```
1081 Объявляет — uint16* RegIndices = (uint16*)InsPtr;
1082 Объявляет — uint8* P0 = BatchState->RegPtrTable[RegIndices[0]];
1083 Объявляет — uint8* P1 = BatchState->RegPtrTable[RegIndices[1]];
1084 Объявляет — uint8* P2 = BatchState->RegPtrTable[RegIndices[2]];
1085 Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[RegIndices[0]];
1086 Если (CT_MultipleLoops)
1088   Объявляет — uint8* End = P1 + sizeof(FVecReg) * NumLoops;
1089   Тело цикла — do
1091     Объявляет — VectorRegister4f R0 = VectorLoad((float*)P0);
1092     Обновляет P0 операцией += с Inc0
1093     Объявляет — VectorRegister4f Res0 = VVM_nextRandom(BatchState, R0);
1094     Объявляет — VectorRegister4f Res1 = VVM_nextRandom(BatchState, R0);
1095     Вызывает VectorStore(Res0, (float*)P1)
1096     Вызывает VectorStore(Res1, (float*)P2)
1097     Обновляет P1 операцией += с sizeof(FVecReg)
1098     Обновляет P2 операцией += с sizeof(FVecReg)
1089   Условие продолжения — (P1 < End)
1101 Иначе
1103   Объявляет — VectorRegister4f R0 = VectorLoad((float*)P0);
1104   Объявляет — VectorRegister4f Res0 = VVM_nextRandom(BatchState, R0);
1105   Объявляет — VectorRegister4f Res1 = VVM_nextRandom(BatchState, R0);
1106   Вызывает VectorStore(Res0, (float*)P1)
1107   Вызывает VectorStore(Res1, (float*)P2)
1110 Возвращает InsPtr + 7
```

<a id="sym-1590991"></a>

## VectorVM::Runtime::VVM_noise

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1113 · function

```
VM_FORCEINLINE VectorRegister4f VectorVM::Runtime::VVM_noise(VectorRegister4f a)
```

AST · строки 1113–1116

```
1115 Возвращает GlobalVectorConstants::FloatZero
```

<a id="sym-1590992"></a>

## VectorVM::Runtime::VVM_noise

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1118 · function

```
VM_FORCEINLINE VectorRegister4f VectorVM::Runtime::VVM_noise(VectorRegister4f x,VectorRegister4f y)
```

AST · строки 1118–1121

```
1120 Возвращает GlobalVectorConstants::FloatZero
```

<a id="sym-1590993"></a>

## VectorVM::Runtime::VVM_noise

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1123 · function

```
VM_FORCEINLINE VectorRegister4f VectorVM::Runtime::VVM_noise(VectorRegister4f x,VectorRegister4f y,VectorRegister4f z)
```

AST · строки 1123–1126

```
1125 Возвращает GlobalVectorConstants::FloatZero
```

<a id="sym-1590994"></a>

## VectorVM::Runtime::VVM_half_to_float

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1128 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_half_to_float(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,int NumLoops)
```

AST · строки 1128–1142

```
1130 Объявляет — uint16* RegIndices = (uint16*)InsPtr;
1131 Объявляет — uint8 *P0 = BatchState->RegPtrTable[RegIndices[0]];
1132 Объявляет — uint8 *P1 = BatchState->RegPtrTable[RegIndices[1]];
1133 Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[RegIndices[0]] >> 1;
1134 Объявляет — uint8 *End = P1 + sizeof(FVecReg) * NumLoops;
1135 Тело цикла — do
1137   Вызывает FPlatformMath::VectorLoadHalf((float *)P1, (uint16 *)P0)
1138   Обновляет P0 операцией += с Inc0
1139   Обновляет P1 операцией += с sizeof(FVecReg)
1135 Условие продолжения — (P1 < End)
1141 Возвращает InsPtr + 5
```

<a id="sym-1590995"></a>

## VectorVM::Runtime::VVM_update_id

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1144 · function

```
const uint8 * VectorVM::Runtime::VVM_update_id(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 1144–1417

```
1146 Объявляет — uint16* RegIndices = (uint16*)InsPtr;
1147 Объявляет — int32 *R1 = (int32 *)BatchState->RegPtrTable[RegIndices[0]];
1148 Объявляет — int32 *R2 = (int32 *)BatchState->RegPtrTable[RegIndices[1]];
1149 Объявляет — uint8 DataSetIdx = InsPtr[4];
1150 Объявляет — FDataSetMeta *DataSet = &ExecCtx->DataSets[DataSetIdx];
1151 Вызывает check(DataSetIdx < (uint32)ExecCtx->DataSets.Num())
1152 Вызывает check(DataSet->IDTable)
1153 Вызывает check(DataSet->IDTable->Num() >= DataSet->InstanceOffset + BatchState->ChunkLocalData.StartInstanceThisChunk + BatchState->ChunkLocalData.NumInstancesThisChunk)
1154 Объявляет — int NumOutputInstances = BatchState->ChunkLocalData.NumOutputPerDataSet[DataSetIdx];
1155 Объявляет — int NumFreed = BatchState->ChunkLocalData.NumInstancesThisChunk - BatchState->ChunkLocalData.NumOutputPerDataSet[DataSetIdx];
1158 Объявляет — int MaxID = -1;
1159 Если (NumOutputInstances > 4)
1161   Объявляет — int NumOutput4 = (int)(((((uint32)NumOutputInstances + 3U) & ~3U) - 1) >> 2);
1162   Объявляет — VectorRegister4i Max4 = VectorIntSet1(-1);
1163   Цикл — for (int i = 0; i < NumOutput4; ++i)
1165     Объявляет — VectorRegister4i R4 = VectorIntLoad(R1 + (uint64)((uint64)i << 2ULL));
1166     Записывает в Max4 значение VectorIntMax(Max4, R4)
1168   Объявляет — VectorRegister4i Last4 = VectorIntLoad(R1 + NumOutputInstances - 4);
1169   Записывает в Max4 значение VectorIntMax(Last4, Max4)
1170   Объявляет — int M4[4];
1171   Вызывает VectorIntStore(Max4, M4)
1172   Объявляет — int m0 = M4[0] > M4[1] ? M4[0] : M4[1];
1173   Объявляет — int m1 = M4[2] > M4[3] ? M4[2] : M4[3];
1174   Объявляет — int m = m0 > m1 ? m0 : m1;
1175   Если (m > MaxID)
1177     Записывает в MaxID значение m
1180 Иначе
1182   Цикл — for (int i = 0; i < NumOutputInstances; ++i)
1184     Если (R1[i] > MaxID)
1186       Записывает в MaxID значение R1[i]
1190 Объявляет — int StartNumFreed = FPlatformAtomics::InterlockedAdd((volatile int32 *)DataSet->NumFreeIDs, NumFreed);
1191 Объявляет — int NumFullLoops = BatchState->ChunkLocalData.NumInstancesThisChunk >> 2;
1192 Объявляет — int NumLeftoverInstances = BatchState->ChunkLocalData.NumInstancesThisChunk - (NumFullLoops << 2);
1193 Объявляет — uint8 *OutputMaskIdx = BatchState->ChunkLocalData.OutputMaskIdx[DataSetIdx];
1195 Объявляет — int *IDTable = DataSet->IDTable->GetData();
1196 Объявляет — int *FreeTable = DataSet->FreeIDTable->GetData() + StartNumFreed;
1198 Объявляет — int NumInstancesCounted = 0;
1199 Объявляет — int NumInstancesFreed = 0;
1200 Записывает в NumInstancesCounted значение 0
1202 Цикл — for (int i = 0; i < NumFullLoops; ++i)
1204   Объявляет — int LoopCount = i << 2;
1205   Объявляет — uint8 Idx = OutputMaskIdx[i];
1206   Объявляет — int InsCnt = VVM_OUTPUT_ADVANCE_TABLE[Idx] >> 2;
1207   Объявляет — int StartingOutputIdx = BatchState->ChunkLocalData.StartingOutputIdxPerDataSet[DataSetIdx] + NumInstancesCounted;
1208   Объявляет — int StartingNumFreed = NumInstancesFreed;
1210   Обновляет NumInstancesCounted операцией += с InsCnt
1211   Обновляет NumInstancesFreed операцией += с 4 - InsCnt
1213   Выбор ветви — switch (Idx)
1215     Ветка 0
1215       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1216       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 1]
1217       Записывает в FreeTable[StartingNumFreed + 2] значение R1[LoopCount + 2]
1218       Записывает в FreeTable[StartingNumFreed + 3] значение R1[LoopCount + 3]
1219       Выходит из ближайшего цикла или switch — break;
1220     Ветка 1
1220       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1221       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 1]
1222       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 2]
1223       Записывает в FreeTable[StartingNumFreed + 2] значение R1[LoopCount + 3]
1224       Выходит из ближайшего цикла или switch — break;
1225     Ветка 2
1225       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1226       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1227       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 2]
1228       Записывает в FreeTable[StartingNumFreed + 2] значение R1[LoopCount + 3]
1229       Выходит из ближайшего цикла или switch — break;
1230     Ветка 3
1230       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1231       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1232       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 2]
1233       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 3]
1234       Выходит из ближайшего цикла или switch — break;
1235     Ветка 4
1235       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 0
1236       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1237       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 1]
1238       Записывает в FreeTable[StartingNumFreed + 2] значение R1[LoopCount + 3]
1239       Выходит из ближайшего цикла или switch — break;
1240     Ветка 5
1240       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1241       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 1
1242       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 1]
1243       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 3]
1244       Выходит из ближайшего цикла или switch — break;
1245     Ветка 6
1245       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1246       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 1
1247       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1248       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 3]
1249       Выходит из ближайшего цикла или switch — break;
1250     Ветка 7
1250       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1251       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1252       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 2
1253       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 3]
1254       Выходит из ближайшего цикла или switch — break;
1255     Ветка 8
1255       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 0
1256       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1257       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 1]
1258       Записывает в FreeTable[StartingNumFreed + 2] значение R1[LoopCount + 2]
1259       Выходит из ближайшего цикла или switch — break;
1260     Ветка 9
1260       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1261       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 1
1262       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 1]
1263       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 2]
1264       Выходит из ближайшего цикла или switch — break;
1265     Ветка 10
1265       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1266       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 1
1267       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1268       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 2]
1269       Выходит из ближайшего цикла или switch — break;
1270     Ветка 11
1270       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1271       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1272       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 2
1273       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 2]
1274       Выходит из ближайшего цикла или switch — break;
1275     Ветка 12
1275       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 0
1276       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 1
1277       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1278       Записывает в FreeTable[StartingNumFreed + 1] значение R1[LoopCount + 1]
1279       Выходит из ближайшего цикла или switch — break;
1280     Ветка 13
1280       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1281       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 1
1282       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 2
1283       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 1]
1284       Выходит из ближайшего цикла или switch — break;
1285     Ветка 14
1285       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1286       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 1
1287       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 2
1288       Записывает в FreeTable[StartingNumFreed + 0] значение R1[LoopCount + 0]
1289       Выходит из ближайшего цикла или switch — break;
1290     Ветка 15
1290       Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1291       Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1292       Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 2
1293       Записывает в IDTable[R1[LoopCount + 3]] значение StartingOutputIdx + 3
1294       Выходит из ближайшего цикла или switch — break;
1301 Объявляет — int StartingOutputIdx = BatchState->ChunkLocalData.StartingOutputIdxPerDataSet[DataSetIdx] + NumInstancesCounted;
1302 Объявляет — int LoopCount = NumFullLoops << 2;
1303 Объявляет — uint8 Idx = OutputMaskIdx[NumFullLoops];
1304 Выбор ветви — switch (NumLeftoverInstances)
1306   Ветка 0
1306     Выходит из ближайшего цикла или switch — break;
1307   Ветка 1
1308     Если (Idx & 1)
1310       Записывает в IDTable[R1[LoopCount]] значение StartingOutputIdx
1311       Операция — ++NumInstancesCounted
1313     Иначе
1315       Записывает в FreeTable[NumInstancesFreed] значение R1[LoopCount]
1316       Операция — ++NumInstancesFreed
1318     Выходит из ближайшего цикла или switch — break;
1319   Ветка 2
1320     Выбор ветви — switch (Idx & 3)
1322       Ветка 0
1322         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 0]
1323         Записывает в FreeTable[NumInstancesFreed + 1] значение R1[LoopCount + 1]
1324         Обновляет NumInstancesFreed операцией += с 2
1325         Выходит из ближайшего цикла или switch — break;
1326       Ветка 1
1326         Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1327         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 1]
1328         Операция — ++NumInstancesCounted
1329         Операция — ++NumInstancesFreed
1330         Выходит из ближайшего цикла или switch — break;
1331       Ветка 2
1331         Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1332         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 0]
1333         Операция — ++NumInstancesCounted
1334         Операция — ++NumInstancesFreed
1335         Выходит из ближайшего цикла или switch — break;
1336       Ветка 3
1336         Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1337         Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1338         Обновляет NumInstancesCounted операцией += с 2
1339         Выходит из ближайшего цикла или switch — break;
1341     Выходит из ближайшего цикла или switch — break;
1342   Ветка 3
1343     Выбор ветви — switch (Idx & 7)
1345       Ветка 0
1345         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 0]
1346         Записывает в FreeTable[NumInstancesFreed + 1] значение R1[LoopCount + 1]
1347         Записывает в FreeTable[NumInstancesFreed + 2] значение R1[LoopCount + 2]
1348         Обновляет NumInstancesFreed операцией += с 3
1349         Выходит из ближайшего цикла или switch — break;
1350       Ветка 1
1350         Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1351         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 1]
1352         Записывает в FreeTable[NumInstancesFreed + 1] значение R1[LoopCount + 2]
1353         Операция — ++NumInstancesCounted
1354         Обновляет NumInstancesFreed операцией += с 2
1355         Выходит из ближайшего цикла или switch — break;
1356       Ветка 2
1356         Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1357         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 0]
1358         Записывает в FreeTable[NumInstancesFreed + 1] значение R1[LoopCount + 2]
1359         Операция — ++NumInstancesCounted
1360         Обновляет NumInstancesFreed операцией += с 2
1361         Выходит из ближайшего цикла или switch — break;
1362       Ветка 3
1362         Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1363         Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1364         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 2]
1365         Обновляет NumInstancesCounted операцией += с 2
1366         Операция — ++NumInstancesFreed
1367         Выходит из ближайшего цикла или switch — break;
1368       Ветка 4
1368         Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 0
1369         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 0]
1370         Записывает в FreeTable[NumInstancesFreed + 1] значение R1[LoopCount + 1]
1371         Операция — ++NumInstancesCounted
1372         Обновляет NumInstancesFreed операцией += с 2
1373         Выходит из ближайшего цикла или switch — break;
1374       Ветка 5
1374         Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1375         Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 1
1376         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 1]
1377         Обновляет NumInstancesCounted операцией += с 2
1378         Операция — ++NumInstancesFreed
1379         Выходит из ближайшего цикла или switch — break;
1380       Ветка 6
1380         Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 0
1381         Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 1
1382         Записывает в FreeTable[NumInstancesFreed + 0] значение R1[LoopCount + 0]
1383         Обновляет NumInstancesCounted операцией += с 2
1384         Операция — ++NumInstancesFreed
1385         Выходит из ближайшего цикла или switch — break;
1386       Ветка 7
1386         Записывает в IDTable[R1[LoopCount + 0]] значение StartingOutputIdx + 0
1387         Записывает в IDTable[R1[LoopCount + 1]] значение StartingOutputIdx + 1
1388         Записывает в IDTable[R1[LoopCount + 2]] значение StartingOutputIdx + 2
1389         Обновляет NumInstancesCounted операцией += с 3
1390         Выходит из ближайшего цикла или switch — break;
1392     Выходит из ближайшего цикла или switch — break;
1398 Если (MaxID != -1)
1400   Объявляет — int SanityCount = 0;
1401   Тело цикла — do
1403     Объявляет — int OldMaxID = FPlatformAtomics::AtomicRead(DataSet->MaxUsedID);
1404     Если (MaxID <= OldMaxID)
1406       Выходит из ближайшего цикла или switch — break;
1408     Объявляет — int NewMaxID = FPlatformAtomics::InterlockedCompareExchange((volatile int32 *)DataSet->MaxUsedID, MaxID, OldMaxID);
1409     Если (NewMaxID == OldMaxID)
1411       Выходит из ближайшего цикла или switch — break;
1401   Условие продолжения — (SanityCount++ < (1 << 30))
1414   Вызывает VVMDebugBreakIf(SanityCount > (1 << 30) - 1)
1416 Возвращает InsPtr + 6
```

<a id="sym-1590996"></a>

## VectorVM::Runtime::VVM_acquire_id

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1419 · function

```
const uint8 * VectorVM::Runtime::VVM_acquire_id(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 1419–1455

```
1421 Объявляет — uint8 DataSetIdx = InsPtr[4];
1422 Вызывает check(DataSetIdx < (uint32)ExecCtx->DataSets.Num())
1423 Объявляет — FDataSetMeta *DataSet = &ExecCtx->DataSets[DataSetIdx];
1426 Объявляет — int SanityCount = 0;
1427 Тело цикла — do
1429   Объявляет — int OldNumFreeIDs = FPlatformAtomics::AtomicRead(DataSet->NumFreeIDs);
1430   Вызывает check(OldNumFreeIDs >= BatchState->ChunkLocalData.NumInstancesThisChunk)
1431   Объявляет — int *OutPtr = (int *)BatchState->RegPtrTable[((uint16 *)InsPtr)[0]];
1432   Объявляет — int *InPtr = DataSet->FreeIDTable->GetData() + OldNumFreeIDs - BatchState->ChunkLocalData.NumInstancesThisChunk;
1433   Цикл — for (int i = 0; i < BatchState->ChunkLocalData.NumInstancesThisChunk; ++i)
1435     Записывает в OutPtr[i] значение InPtr[BatchState->ChunkLocalData.NumInstancesThisChunk - i - 1]
1437   Объявляет — int NewNumFreeIDs = FPlatformAtomics::InterlockedCompareExchange((volatile int32 *)DataSet->NumFreeIDs, OldNumFreeIDs - BatchState->ChunkLocalData.NumInstancesThisChunk, OldNumFreeIDs);
1438   Если (NewNumFreeIDs == OldNumFreeIDs)
1440     Выходит из ближайшего цикла или switch — break;
1427 Условие продолжения — (SanityCount++ < (1 << 30))
1443 Вызывает VVMDebugBreakIf(SanityCount >= (1 << 30) - 1)
1448 Объявляет — int StartNumSpawned = FPlatformAtomics::InterlockedAdd(DataSet->NumSpawnedIDs, BatchState->ChunkLocalData.NumInstancesThisChunk) + BatchState->ChunkLocalData.NumInstancesThisChunk;
1449 Вызывает check(StartNumSpawned <= DataSet->FreeIDTable->Max())
1450 Вызывает VVMMemCpy(DataSet->FreeIDTable->GetData() + DataSet->FreeIDTable->Max() - StartNumSpawned, BatchState->RegPtrTable[((uint16 *)InsPtr)[0]], sizeof(int32) * BatchState->ChunkLocalData.NumInstancesThisChunk)
1453 Вызывает VVMMemSet32(BatchState->RegPtrTable[((uint16 *)InsPtr)[1]], DataSet->IDAcquireTag, BatchState->ChunkLocalData.NumInstancesThisChunk)
1454 Возвращает InsPtr + 6
```

<a id="sym-1590997"></a>

## VectorVM::Runtime::VVM_external_func_call

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1457 · function

```
const uint8 * VectorVM::Runtime::VVM_external_func_call(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,int NumLoops)
```

AST · строки 1457–1504

```
1459 Объявляет — int FnIdx = (int)*(uint16 *)(InsPtr);
1460 Объявляет — FVectorVMExtFunctionData *ExtFnData = ExecCtx->VVMState->ExtFunctionTable + FnIdx;
1463 Вызывает check(*InsPtr < ExecCtx->VVMState->NumExtFunctions)
1464 Вызывает check((uint32)(ExtFnData->NumInputs + ExtFnData->NumOutputs) <= ExecCtx->VVMState->MaxExtFnRegisters)
1465 Объявляет — const uint16 *RegIndices = ((uint16 *)InsPtr) + 1;
1466 Объявляет — uint32 DummyRegCount = 0;
1467 Цикл — for (int i = 0; i < ExtFnData->NumInputs + ExtFnData->NumOutputs; ++i)
1469   Если (RegIndices[i] != 0xFFFF)
1471     Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.RegData[i] значение (uint32 *)BatchState->RegPtrTable[RegIndices[i]]
1472     Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.RegInc[i] значение BatchState->RegIncTable[RegIndices[i]] >> 4
1474   Иначе
1476     Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.RegData[i] значение (uint32 *)(BatchState->ChunkLocalData.ExtFnDecodedReg.DummyRegs + DummyRegCount++)
1477     Записывает в BatchState->ChunkLocalData.ExtFnDecodedReg.RegInc[i] значение 0
1480 Вызывает check(DummyRegCount <= ExecCtx->VVMState->NumDummyRegsRequired)
1482 Объявляет — FVectorVMExternalFunctionContext ExtFnCtx;
1484 Записывает в ExtFnCtx.RegisterData значение BatchState->ChunkLocalData.ExtFnDecodedReg.RegData
1485 Записывает в ExtFnCtx.RegInc значение BatchState->ChunkLocalData.ExtFnDecodedReg.RegInc
1487 Записывает в ExtFnCtx.RegReadCount значение 0
1488 Записывает в ExtFnCtx.NumRegisters значение ExtFnData->NumInputs + ExtFnData->NumOutputs
1490 Записывает в ExtFnCtx.StartInstance значение BatchState->ChunkLocalData.StartInstanceThisChunk
1491 Записывает в ExtFnCtx.NumInstances значение BatchState->ChunkLocalData.NumInstancesThisChunk
1492 Записывает в ExtFnCtx.NumLoops значение NumLoops
1493 Записывает в ExtFnCtx.PerInstanceFnInstanceIdx значение 0
1495 Записывает в ExtFnCtx.UserPtrTable значение ExecCtx->UserPtrTable.GetData()
1496 Записывает в ExtFnCtx.NumUserPtrs значение ExecCtx->UserPtrTable.Num()
1497 Записывает в ExtFnCtx.RandStream значение &BatchState->RandStream
1499 Записывает в ExtFnCtx.RandCounters значение &BatchState->ChunkLocalData.RandCounters
1500 Записывает в ExtFnCtx.DataSets значение ExecCtx->DataSets
1501 Вызывает ExtFnData->Function->Execute(ExtFnCtx)
1503 Возвращает InsPtr + 3 + 2 * (ExtFnData->NumInputs + ExtFnData->NumOutputs)
```

<a id="sym-1590998"></a>

## VectorVM::Runtime::VVM_sincos

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1506 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_sincos(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,int NumLoops)
```

AST · строки 1506–1531

```
1508 Объявляет — uint16 *RegIndices = (uint16 *)InsPtr;
1509 Если (CT_MultipleLoops)
1511   Объявляет — uint8 *P0 = BatchState->RegPtrTable[RegIndices[0]];
1512   Объявляет — uint8 *P1 = BatchState->RegPtrTable[RegIndices[1]];
1513   Объявляет — uint8 *P2 = BatchState->RegPtrTable[RegIndices[2]];
1514   Объявляет — uint32 Inc0 = (uint32)BatchState->RegIncTable[RegIndices[0]];
1515   Объявляет — uint8 *End = P1 + sizeof(FVecReg) * NumLoops;
1516   Тело цикла — do
1518     Объявляет — VectorRegister4f R0 = VectorLoad((float *)P0);
1519     Обновляет P0 операцией += с Inc0
1520     Вызывает VectorSinCos((VectorRegister4f *)P1, (VectorRegister4f *)P2, &R0)
1521     Обновляет P1 операцией += с sizeof(FVecReg)
1522     Обновляет P2 операцией += с sizeof(FVecReg)
1516   Условие продолжения — (P1 < End)
1525 Иначе
1527   Объявляет — VectorRegister4f r0 = VectorLoad((float *)BatchState->RegPtrTable[RegIndices[0]]);
1528   Вызывает VectorSinCos((VectorRegister4f *)BatchState->RegPtrTable[RegIndices[1]], (VectorRegister4f *)BatchState->RegPtrTable[RegIndices[2]], &r0)
1530 Возвращает InsPtr + 7
```

<a id="sym-1590999"></a>

## VectorVM::Runtime::VVM_Dispatch_execFn0null_0null

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1548 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_Dispatch_execFn0null_0null(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,VVMFn_null fn,int NumLoops)
```

Возвращает результат fn с аргументами CT_MultipleLoops, InsPtr, BatchState, ExecCtx, NumLoops. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1548–1551

```
1550 Возвращает fn(CT_MultipleLoops, InsPtr, BatchState, ExecCtx, NumLoops)
```

<a id="sym-1591000"></a>

## VectorVM::Runtime::VVM_Dispatch_execFn1null_0null

Source/Runtime/VectorVM/Private/VectorVMRuntime.cpp, строка 1553 · function

```
VM_FORCEINLINE const uint8 * VectorVM::Runtime::VVM_Dispatch_execFn1null_0null(const bool CT_MultipleLoops,const uint8 * InsPtr,FVectorVMBatchState * BatchState,FVectorVMExecContext * ExecCtx,VVMFn_null fn,int NumLoops)
```

Возвращает результат fn с аргументами CT_MultipleLoops, InsPtr, BatchState, ExecCtx, NumLoops. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1553–1556

```
1555 Возвращает fn(CT_MultipleLoops, InsPtr, BatchState, ExecCtx, NumLoops)
```

