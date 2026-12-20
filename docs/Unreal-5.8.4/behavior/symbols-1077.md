# Записи 1076001–1077000

[По модулям](README.md) · [Предыдущий том](symbols-1076.md) · [Следующий том](symbols-1078.md)

<a id="sym-1076001"></a>

## FPhysicsAssetEditorEditMode::IsGroupSelectionActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1277 · function

```
bool FPhysicsAssetEditorEditMode::IsGroupSelectionActive() const
```

AST · строки 1277–1280

```
1279 Возвращает SharedData && SharedData->IsGroupSelectionActive()
```

<a id="sym-1076002"></a>

## FPhysicsAssetEditorEditMode::HitNothing

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.cpp, строка 1282 · function

```
void FPhysicsAssetEditorEditMode::HitNothing(FEditorViewportClient * InViewportClient,const bool bGroupSelect)
```

AST · строки 1282–1292

```
1284 Если (!bGroupSelect)
1286   Вызывает SharedData->ClearSelectedBody()
1287   Вызывает SharedData->ClearSelectedConstraints()
1290 Вызывает InViewportClient->Invalidate()
1291 Вызывает PhysicsAssetEditorPtr.Pin()->RefreshHierarchyTree()
```

<a id="sym-1076003"></a>

## FPhysicsAssetEditorEditMode::FPhysicsAssetEditorEditMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 25 · prototype

```
FPhysicsAssetEditorEditMode::FPhysicsAssetEditorEditMode()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075956)

<a id="sym-1076004"></a>

## FPhysicsAssetEditorEditMode::SetSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 28 · function

```
void FPhysicsAssetEditorEditMode::SetSharedData(const TSharedRef<FPhysicsAssetEditor> & InPhysicsAssetEditor,FPhysicsAssetEditorSharedData & InSharedData)
```

AST · строки 28–28

```
28 Записывает в PhysicsAssetEditorPtr значение InPhysicsAssetEditor
28 Записывает в SharedData значение &InSharedData
```

<a id="sym-1076005"></a>

## FPhysicsAssetEditorEditMode::GetCameraTarget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 31 · prototype

```
bool FPhysicsAssetEditorEditMode::GetCameraTarget(FSphere & OutTarget) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075960)

Комментарий исходника

```
IPersonaEditMode interface
```

<a id="sym-1076006"></a>

## FPhysicsAssetEditorEditMode::GetAnimPreviewScene

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 32 · prototype

```
class:IPersonaPreviewScene & FPhysicsAssetEditorEditMode::GetAnimPreviewScene() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075961)

<a id="sym-1076007"></a>

## FPhysicsAssetEditorEditMode::GetOnScreenDebugInfo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 33 · prototype

```
void FPhysicsAssetEditorEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075962)

<a id="sym-1076008"></a>

## FPhysicsAssetEditorEditMode::StartTracking

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 36 · prototype

```
bool FPhysicsAssetEditorEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075963)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-1076009"></a>

## FPhysicsAssetEditorEditMode::EndTracking

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 37 · prototype

```
bool FPhysicsAssetEditorEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075964)

<a id="sym-1076010"></a>

## FPhysicsAssetEditorEditMode::InputKey

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 38 · prototype

```
bool FPhysicsAssetEditorEditMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075969)

<a id="sym-1076011"></a>

## FPhysicsAssetEditorEditMode::InputAxis

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 39 · prototype

```
bool FPhysicsAssetEditorEditMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075970)

<a id="sym-1076012"></a>

## FPhysicsAssetEditorEditMode::InputDelta

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 40 · prototype

```
bool FPhysicsAssetEditorEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075971)

<a id="sym-1076013"></a>

## FPhysicsAssetEditorEditMode::Tick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 41 · prototype

```
void FPhysicsAssetEditorEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075974)

<a id="sym-1076014"></a>

## FPhysicsAssetEditorEditMode::Render

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 42 · prototype

```
void FPhysicsAssetEditorEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075975)

<a id="sym-1076015"></a>

## FPhysicsAssetEditorEditMode::DrawHUD

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 43 · prototype

```
void FPhysicsAssetEditorEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075976)

<a id="sym-1076016"></a>

## FPhysicsAssetEditorEditMode::AllowWidgetMove

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 44 · prototype

```
bool FPhysicsAssetEditorEditMode::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075977)

<a id="sym-1076017"></a>

## FPhysicsAssetEditorEditMode::ShouldDrawWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 45 · prototype

```
bool FPhysicsAssetEditorEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075978)

<a id="sym-1076018"></a>

## FPhysicsAssetEditorEditMode::UsesTransformWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 46 · prototype

```
bool FPhysicsAssetEditorEditMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075979)

<a id="sym-1076019"></a>

## FPhysicsAssetEditorEditMode::UsesTransformWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 47 · prototype

```
bool FPhysicsAssetEditorEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075980)

<a id="sym-1076020"></a>

## FPhysicsAssetEditorEditMode::GetWidgetLocation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 48 · prototype

```
FVector FPhysicsAssetEditorEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075984)

<a id="sym-1076021"></a>

## FPhysicsAssetEditorEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 49 · prototype

```
bool FPhysicsAssetEditorEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075982)

<a id="sym-1076022"></a>

## FPhysicsAssetEditorEditMode::GetCustomInputCoordinateSystem

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 50 · prototype

```
bool FPhysicsAssetEditorEditMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075983)

<a id="sym-1076023"></a>

## FPhysicsAssetEditorEditMode::HandleClick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 51 · prototype

```
bool FPhysicsAssetEditorEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075985)

<a id="sym-1076024"></a>

## FPhysicsAssetEditorEditMode::IsCompatibleWith

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 52 · function

```
bool FPhysicsAssetEditorEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1076025"></a>

## FPhysicsAssetEditorEditMode::ReceivedFocus

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 53 · prototype

```
bool FPhysicsAssetEditorEditMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075986)

<a id="sym-1076026"></a>

## FPhysicsAssetEditorEditMode::LostFocus

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 54 · prototype

```
bool FPhysicsAssetEditorEditMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075987)

<a id="sym-1076027"></a>

## FPhysicsAssetEditorEditMode::RequiresLegacyViewportInteractions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 55 · function

```
bool FPhysicsAssetEditorEditMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1076028"></a>

## FPhysicsAssetEditorEditMode::Enter

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 56 · prototype

```
void FPhysicsAssetEditorEditMode::Enter()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075957)

<a id="sym-1076029"></a>

## FPhysicsAssetEditorEditMode::Exit

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 57 · prototype

```
void FPhysicsAssetEditorEditMode::Exit()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075959)

<a id="sym-1076030"></a>

## FPhysicsAssetEditorEditMode::BeginTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 60 · prototype

```
bool FPhysicsAssetEditorEditMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075965)

Комментарий исходника

```
Start IGizmoEdModeInterface overrides
```

<a id="sym-1076031"></a>

## FPhysicsAssetEditorEditMode::EndTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 61 · prototype

```
bool FPhysicsAssetEditorEditMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075966)

<a id="sym-1076032"></a>

## FPhysicsAssetEditorEditMode::GetSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 65 · function

```
FPhysicsAssetEditorSharedData * FPhysicsAssetEditorEditMode::GetSharedData() const
```

AST · строки 65–65

```
65 Возвращает SharedData
```

<a id="sym-1076033"></a>

## FPhysicsAssetEditorEditMode::SimMousePress

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 69 · prototype

```
bool FPhysicsAssetEditorEditMode::SimMousePress(FEditorViewportClient * InViewportClient,FKey Key)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075995)

Комментарий исходника

```
Simulation mouse forces
```

<a id="sym-1076034"></a>

## FPhysicsAssetEditorEditMode::SimMouseMove

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 70 · prototype

```
void FPhysicsAssetEditorEditMode::SimMouseMove(FEditorViewportClient * InViewportClient,float DeltaX,float DeltaY)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075996)

<a id="sym-1076035"></a>

## FPhysicsAssetEditorEditMode::SimMouseRelease

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 71 · prototype

```
bool FPhysicsAssetEditorEditMode::SimMouseRelease()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075997)

<a id="sym-1076036"></a>

## FPhysicsAssetEditorEditMode::SimMouseWheelUp

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 72 · prototype

```
bool FPhysicsAssetEditorEditMode::SimMouseWheelUp(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075998)

<a id="sym-1076037"></a>

## FPhysicsAssetEditorEditMode::SimMouseWheelDown

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 73 · prototype

```
bool FPhysicsAssetEditorEditMode::SimMouseWheelDown(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075999)

<a id="sym-1076038"></a>

## FPhysicsAssetEditorEditMode::CycleSelectedConstraintOrientation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 76 · prototype

```
void FPhysicsAssetEditorEditMode::CycleSelectedConstraintOrientation()
```

Комментарий исходника

```
Changes the orientation of a constraint
```

<a id="sym-1076039"></a>

## FPhysicsAssetEditorEditMode::ModifyPrimitiveSize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 79 · prototype

```
void FPhysicsAssetEditorEditMode::ModifyPrimitiveSize(int32 BodyIndex,EAggCollisionShape::Type PrimType,int32 PrimIndex,FVector DeltaSize)
```

[Разбор связанной реализации](symbols-1076.md#sym-1076000)

Комментарий исходника

```
Scales a collision body
```

<a id="sym-1076040"></a>

## FPhysicsAssetEditorEditMode::IsGroupSelectionActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 82 · prototype

```
bool FPhysicsAssetEditorEditMode::IsGroupSelectionActive() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076001)

Комментарий исходника

```
Returns true if input events should be considered part of a group selection operation.
```

<a id="sym-1076041"></a>

## FPhysicsAssetEditorEditMode::HitNothing

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 85 · prototype

```
void FPhysicsAssetEditorEditMode::HitNothing(FEditorViewportClient * InViewportClient,const bool bGroupSelect=false)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076002)

Комментарий исходника

```
Called when no scene proxy is hit, deselects everything
```

<a id="sym-1076042"></a>

## FPhysicsAssetEditorEditMode::CycleTransformMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 87 · prototype

```
void FPhysicsAssetEditorEditMode::CycleTransformMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076043"></a>

## FPhysicsAssetEditorEditMode::OpenBodyMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 89 · prototype

```
void FPhysicsAssetEditorEditMode::OpenBodyMenu(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075989)

<a id="sym-1076044"></a>

## FPhysicsAssetEditorEditMode::OpenConstraintMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 91 · prototype

```
void FPhysicsAssetEditorEditMode::OpenConstraintMenu(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075991)

<a id="sym-1076045"></a>

## FPhysicsAssetEditorEditMode::OpenSelectionMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 93 · prototype

```
void FPhysicsAssetEditorEditMode::OpenSelectionMenu(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1076.md#sym-1075993)

<a id="sym-1076046"></a>

## FPhysicsAssetEditorEditMode::GetConstraintFrameForWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 96 · prototype

```
EConstraintFrame::Type FPhysicsAssetEditorEditMode::GetConstraintFrameForWidget() const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075981)

Комментарий исходника

```
Returns the identifier for the constraint frame (child or parent) in which the manipulator widget should be drawn.
```

<a id="sym-1076047"></a>

## FPhysicsAssetEditorEditMode::HandleBeginTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 99 · prototype

```
bool FPhysicsAssetEditorEditMode::HandleBeginTransform()
```

[Разбор связанной реализации](symbols-1076.md#sym-1075967)

Комментарий исходника

```
Manage the start and end of a transform action in the viewport.
```

<a id="sym-1076048"></a>

## FPhysicsAssetEditorEditMode::HandleEndTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorEditMode.h, строка 100 · prototype

```
bool FPhysicsAssetEditorEditMode::HandleEndTransform(FEditorViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-1076.md#sym-1075968)

<a id="sym-1076049"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.cpp, строка 5 · prototype

```
IMPLEMENT_HIT_PROXY(HPhysicsAssetEditorEdBoneProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1076050"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.cpp, строка 6 · prototype

```
IMPLEMENT_HIT_PROXY(HPhysicsAssetEditorEdCoMProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1076051"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.cpp, строка 7 · prototype

```
IMPLEMENT_HIT_PROXY(HPhysicsAssetEditorEdConstraintProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1076052"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.cpp, строка 8 · prototype

```
IMPLEMENT_HIT_PROXY(HPhysicsAssetEditorEdBoneNameProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-1076053"></a>

## HPhysicsAssetEditorEdBoneProxy::DECLARE_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 16 · prototype

```
HPhysicsAssetEditorEdBoneProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1076054"></a>

## HPhysicsAssetEditorEdBoneProxy::HPhysicsAssetEditorEdBoneProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 22 · function

```
HPhysicsAssetEditorEdBoneProxy::HPhysicsAssetEditorEdBoneProxy(int32 InBodyIndex,EAggCollisionShape::Type InPrimType,int32 InPrimIndex)
```

AST · строки 22–26

```
23 Инициализирует — : HHitProxy(HPP_World) , BodyIndex(InBodyIndex) , PrimType(InPrimType) , PrimIndex(InPrimIndex)
26 Пустое тело функции.
```

<a id="sym-1076055"></a>

## HPhysicsAssetEditorEdBoneProxy::GetMouseCursor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 28 · function

```
EMouseCursor::Type HPhysicsAssetEditorEdBoneProxy::GetMouseCursor()
```

AST · строки 28–31

```
30 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1076056"></a>

## HPhysicsAssetEditorEdBoneProxy::AlwaysAllowsTranslucentPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 33 · function

```
bool HPhysicsAssetEditorEdBoneProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-1076057"></a>

## HPhysicsAssetEditorEdCoMProxy::DECLARE_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 41 · prototype

```
HPhysicsAssetEditorEdCoMProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1076058"></a>

## HPhysicsAssetEditorEdCoMProxy::HPhysicsAssetEditorEdCoMProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 45 · function

```
HPhysicsAssetEditorEdCoMProxy::HPhysicsAssetEditorEdCoMProxy(const int32 InBodyIndex)
```

AST · строки 45–48

```
46 Инициализирует — : HHitProxy(HPP_World) , BodyIndex(InBodyIndex)
48 Пустое тело функции.
```

<a id="sym-1076059"></a>

## HPhysicsAssetEditorEdCoMProxy::GetMouseCursor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 50 · function

```
EMouseCursor::Type HPhysicsAssetEditorEdCoMProxy::GetMouseCursor()
```

AST · строки 50–53

```
52 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1076060"></a>

## HPhysicsAssetEditorEdCoMProxy::AlwaysAllowsTranslucentPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 55 · function

```
bool HPhysicsAssetEditorEdCoMProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-1076061"></a>

## HPhysicsAssetEditorEdConstraintProxy::DECLARE_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 63 · prototype

```
HPhysicsAssetEditorEdConstraintProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1076062"></a>

## HPhysicsAssetEditorEdConstraintProxy::HPhysicsAssetEditorEdConstraintProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 67 · function

```
HPhysicsAssetEditorEdConstraintProxy::HPhysicsAssetEditorEdConstraintProxy(int32 InConstraintIndex)
```

AST · строки 67–69

```
68 Инициализирует — : HHitProxy(HPP_Foreground) , ConstraintIndex(InConstraintIndex)
69 Пустое тело функции.
```

<a id="sym-1076063"></a>

## HPhysicsAssetEditorEdConstraintProxy::GetMouseCursor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 71 · function

```
EMouseCursor::Type HPhysicsAssetEditorEdConstraintProxy::GetMouseCursor()
```

AST · строки 71–74

```
73 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-1076064"></a>

## HPhysicsAssetEditorEdConstraintProxy::AlwaysAllowsTranslucentPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 76 · function

```
bool HPhysicsAssetEditorEdConstraintProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-1076065"></a>

## HPhysicsAssetEditorEdBoneNameProxy::DECLARE_HIT_PROXY

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 84 · prototype

```
HPhysicsAssetEditorEdBoneNameProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1076066"></a>

## HPhysicsAssetEditorEdBoneNameProxy::HPhysicsAssetEditorEdBoneNameProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 88 · function

```
HPhysicsAssetEditorEdBoneNameProxy::HPhysicsAssetEditorEdBoneNameProxy(int32 InBoneIndex)
```

AST · строки 88–90

```
89 Инициализирует — : HHitProxy(HPP_Foreground) , BoneIndex(InBoneIndex)
90 Пустое тело функции.
```

<a id="sym-1076067"></a>

## HPhysicsAssetEditorEdBoneNameProxy::AlwaysAllowsTranslucentPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorHitProxies.h, строка 92 · function

```
bool HPhysicsAssetEditorEdBoneNameProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–95

```
94 Возвращает true
```

<a id="sym-1076068"></a>

## BuildPhysicsAssetShapeTypeCountText

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 40 · function

```
FText BuildPhysicsAssetShapeTypeCountText(const UPhysicsAsset * const PhysicsAsset)
```

AST · строки 40–108

```
43 Если (PhysicsAsset)
46   Объявляет — TMap<EAggCollisionShape::Type, int32> ShapeCount;
47   Вызывает ShapeCount.Add(EAggCollisionShape::Sphere, 0)
48   Вызывает ShapeCount.Add(EAggCollisionShape::Box, 0)
49   Вызывает ShapeCount.Add(EAggCollisionShape::Sphyl, 0)
50   Вызывает ShapeCount.Add(EAggCollisionShape::Convex, 0)
51   Вызывает ShapeCount.Add(EAggCollisionShape::TaperedCapsule, 0)
53   Объявляет — int32 TotalShapeCount = 0;
55   Перебор — for (const TObjectPtr <USkeletalBodySetup>& SkeletalBodySetup : PhysicsAsset->SkeletalBodySetups)
57     Если (SkeletalBodySetup)
59       Перебор — for (auto& Element : ShapeCount)
61         Объявляет — const int32 Count = SkeletalBodySetup->AggGeom.GetElementCount(Element.Key);
62         Обновляет Element.Value операцией += с Count
63         Обновляет TotalShapeCount операцией += с Count
69   Объявляет — FFormatOrderedArguments FormatArgs;
71   Объявляет — auto AddToFormatArgs = [&ShapeCount, &FormatArgs](const EAggCollisionShape::Type InShapeType, const FTextFormat& InTextFormat) { if (const int32 CurrentShapeTypeCount = ShapeCount[InShapeType]) { FormatArgs.Add(FText::Format(InTextFormat, CurrentShapeTypeCount)); } };
79   Вызывает FormatArgs.Add(FText::Format(LOCTEXT("PrimitiveShapeCount", "{0} {0}|plural(one=Primitive,other=Primitives)"), TotalShapeCount))
81   Вызывает AddToFormatArgs(EAggCollisionShape::Sphere, LOCTEXT("PrimitiveSphereCount", "{0} {0}|plural(one=Sphere,other=Spheres)"))
82   Вызывает AddToFormatArgs(EAggCollisionShape::Box, LOCTEXT("PrimitiveBoxCount", "{0} {0}|plural(one=Box,other=Boxes)"))
83   Вызывает AddToFormatArgs(EAggCollisionShape::Sphyl, LOCTEXT("PrimitiveSphylCount", "{0} {0}|plural(one=Capsule,other=Capsules)"))
84   Вызывает AddToFormatArgs(EAggCollisionShape::Convex, LOCTEXT("PrimitiveConvexCount", "{0} {0}|plural(one=Convex Element,other=Convex Elements)"))
85   Вызывает AddToFormatArgs(EAggCollisionShape::TaperedCapsule, LOCTEXT("PrimitiveTaperedCapsuleCount", "{0} {0}|plural(one=Tapered Capsule,other=Tapered Capsules)"))
88   Объявляет — FString FormatStr = "{0}";
90   Если (FormatArgs.Num() > 1)
92     Обновляет FormatStr операцией += с ": ("
94     Цикл — for (uint32 Index = 1, Max = FormatArgs.Num(); Index < Max; ++Index)
96       Обновляет FormatStr операцией += с "{" + FString::FromInt(Index) + "}, "
99     Вызывает FormatStr.RemoveFromEnd(" ")
100     Вызывает FormatStr.RemoveFromEnd(",")
101     Обновляет FormatStr операцией += с ")"
104   Возвращает FText::Format(FText::FromString(FormatStr), FormatArgs)
107 Возвращает FText()
```

<a id="sym-1076069"></a>

## BuildPhysicsAssetShapeTypeCountText::__anon02aa085e0102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 72 · function

```
BuildPhysicsAssetShapeTypeCountText::__anon02aa085e0102(const EAggCollisionShape::Type InShapeType, const FTextFormat& InTextFormat)
```

Лямбда AST · строки 72–77

```
71 Захват лямбды — [&ShapeCount, &FormatArgs]
73 Если (const int32 CurrentShapeTypeCount = ShapeCount[InShapeType])
75   Вызывает FormatArgs.Add(FText::Format(InTextFormat, CurrentShapeTypeCount))
```

<a id="sym-1076070"></a>

## BuildCrossConstraintCountText

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 110 · function

```
FText BuildCrossConstraintCountText(const UPhysicsAsset * const PhysicsAsset)
```

AST · строки 110–144

```
113 Если (PhysicsAsset)
115   Объявляет — uint32 CrossConstraintCount = 0;
117   Объявляет — const USkeletalMesh* const SkeletalMesh = PhysicsAsset->GetPreviewMesh();
118   Если (SkeletalMesh)
120     Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
122     Перебор — for (const TObjectPtr<UPhysicsConstraintTemplate>& CurrentConstraintSetup : PhysicsAsset->ConstraintSetup)
124       Если (CurrentConstraintSetup)
126         Объявляет — const int32 ChildBoneIndex = RefSkeleton.FindBoneIndex(CurrentConstraintSetup->DefaultInstance.GetChildBoneName());
127         Объявляет — const int32 ParentBoneIndex = RefSkeleton.FindBoneIndex(CurrentConstraintSetup->DefaultInstance.GetParentBoneName());
129         Если (RefSkeleton.IsValidIndex(ChildBoneIndex) && (ParentBoneIndex != RefSkeleton.GetParentIndex(ChildBoneIndex)))
131           Операция — ++CrossConstraintCount
137   Если (CrossConstraintCount > 0)
139     Возвращает FText::Format(LOCTEXT("CrossConstraintCount", "({0} {0}|plural(one=Cross Constraint,other=Cross Constraints))"), CrossConstraintCount)
143 Возвращает FText()
```

<a id="sym-1076071"></a>

## CalculateTotalNumberOfCollisionIteractions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 146 · function

```
uint32 CalculateTotalNumberOfCollisionIteractions(const UPhysicsAsset * const PhysicsAsset)
```

AST · строки 146–160

```
148 Объявляет — uint32 Result = 0;
151 Если (PhysicsAsset)
153   Объявляет — const uint32 BodyCount = PhysicsAsset->SkeletalBodySetups.Num();
154   Объявляет — const uint32 PotentialCollisionCount = (BodyCount * (BodyCount - 1)) / 2;
155   Объявляет — const uint32 IgnoredCollisionCount = PhysicsAsset->CollisionDisableTable.Num();
156   Записывает в Result значение PotentialCollisionCount - IgnoredCollisionCount
159 Возвращает Result
```

<a id="sym-1076072"></a>

## FPhysicsAssetEditorMode::FPhysicsAssetEditorMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 163 · function

```
FPhysicsAssetEditorMode::FPhysicsAssetEditorMode(TSharedRef<FWorkflowCentricApplication> InHostingApp,TSharedRef<ISkeletonTree> InSkeletonTree,TSharedRef<IPersonaPreviewScene> InPreviewScene)
```

AST · строки 163–305

```
164 Инициализирует — : FApplicationMode(PhysicsAssetEditorModes::PhysicsAssetEditorMode)
166 Записывает в PhysicsAssetEditorPtr значение StaticCastSharedRef<FPhysicsAssetEditor>(InHostingApp)
167 Объявляет — TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(InHostingApp);
169 Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
170 Вызывает TabFactories.RegisterFactory(SkeletonEditorModule.CreateSkeletonTreeTabFactory(InHostingApp, InSkeletonTree))
172 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
173 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InHostingApp, FOnDetailsCreated::CreateSP(&PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::HandleDetailsCreated)))
175 Объявляет — TArray<TSharedPtr<FExtender>> ViewportExtenders;
176 Вызывает ViewportExtenders.Add(MakeShared<FExtender>())
178 Объявляет — FPersonaViewportArgs ViewportArgs(InPreviewScene);
179 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
180 Записывает в ViewportArgs.bShowStats значение false
181 Записывает в ViewportArgs.bShowTurnTable значение false
182 Записывает в ViewportArgs.bShowPhysicsMenu значение GetDefault<UPhysicsAssetEditorOptions>()->bExposeLegacyMenuSimulationControls
183 Записывает в ViewportArgs.Extenders значение ViewportExtenders
184 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateLambda([this](const TSharedRef<IPersonaViewport>& InViewport) { // Setup bindings with the recent commands bar TWeakPtr<IPersonaViewport> WeakViewport = InViewport; InViewport->GetPinnedCommandList()->BindCommandList(PhysicsAssetEditorPtr.Pin()->GetViewportCommandList().ToSharedRef()); InViewport->GetPinnedCommandList()->RegisterCustomWidget(IPinnedCommandList::FOnGenerateCustomWidget::CreateSP(PhysicsAssetEditorPtr.Pin().Get(), &FPhysicsAssetEditor::MakeConstraintScaleWidget), TEXT("ConstraintScaleWidget"), LOCTEXT("ConstraintScaleLabel", "Constraint Scale")); InViewport->GetPinnedCommandList()->RegisterCustomWidget(IPinnedCommandList::FOnGenerateCustomWidget::CreateSP(PhysicsAssetEditorPtr.Pin().Get(), &FPhysicsAssetEditor::MakeCollisionOpacityWidget), TEXT("CollisionOpacityWidget"), LOCTEXT("CollisionOpacityLabel", "Collision Opacity")); // Store viewport reference on the editor for overlay widget forwarding. PhysicsAssetEditorPtr.Pin()->HandleViewportCreated(InViewport); // we need the viewport client to start out focused, or else it won't get ticked until we click inside it. InViewport->GetViewportClient().ReceivedFocus(InViewport->GetViewportClient().Viewport); })
198 Записывает в ViewportArgs.OnGetViewportText значение FOnGetViewportText::CreateLambda([this](EViewportCorner InViewportCorner) { if(InViewportCorner == EViewportCorner::TopLeft) { TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData(); FString BodiesConsideredForBoundsText; const int32 TotalBodyCount = SharedData->PhysicsAsset->SkeletalBodySetups.Num(); if (TotalBodyCount > 0) { BodiesConsideredForBoundsText += " ("; BodiesConsideredForBoundsText += FString::FromInt(SharedData->PhysicsAsset->BoundsBodies.Num()); BodiesConsideredForBoundsText += " Considered For Bounds, "; BodiesConsideredForBoundsText += FString::FromInt((SharedData->PhysicsAsset->BoundsBodies.Num() * 100) / TotalBodyCount); BodiesConsideredForBoundsText += "%)"; } // Write physics asset summary at the top of the view port. return FText::Format( NSLOCTEXT("UnrealEd", "BodiesConstraints_F", "{0} Bodies{1}\n{2}\n{3} Constraints{4}\n{5} Collision Interactions"), FText::AsNumber(SharedData->PhysicsAsset->SkeletalBodySetups.Num()), FText::FromString(BodiesConsideredForBoundsText), BuildPhysicsAssetShapeTypeCountText(SharedData->PhysicsAsset), FText::AsNumber(SharedData->PhysicsAsset->ConstraintSetup.Num()), BuildCrossConstraintCountText(SharedData->PhysicsAsset), FText::AsNumber(CalculateTotalNumberOfCollisionIteractions(SharedData->PhysicsAsset))); } return FText(); })
229 Записывает в ViewportArgs.ContextName значение TEXT("PhysicsAssetEditor.Viewport")
231 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePersonaViewportTabFactory(InHostingApp, ViewportArgs))
233 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InHostingApp, InPreviewScene))
235 Вызывает TabFactories.RegisterFactory(MakeShared<FPhysicsAssetGraphSummoner>(InHostingApp, CastChecked<UPhysicsAsset>((*PhysicsAssetEditor->GetObjectsCurrentlyBeingEdited())[0]), InSkeletonTree->GetEditableSkeleton(), FOnPhysicsAssetGraphCreated::CreateSP(&PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::HandlePhysicsAssetGraphCreated), FOnGraphObjectsSelected::CreateSP(&PhysicsAssetEditor.Get(), &FPhysicsAssetEditor::HandleGraphObjectsSelected)))
237 Вызывает TabFactories.RegisterFactory(MakeShared<FPhysicsAssetEditorProfilesSummoner>(InHostingApp, CastChecked<UPhysicsAsset>((*PhysicsAssetEditor->GetObjectsCurrentlyBeingEdited())[0])))
239 Вызывает TabFactories.RegisterFactory(MakeShared<FPhysicsAssetEditorToolsSummoner>(InHostingApp))
241 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_PhysicsAssetEditor_Layout_v5.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(PhysicsAssetEditorHierarchyName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(PhysicsAssetEditorGraphName, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->SetHideTabWell(true) ->AddTab(PhysicsAssetEditorPreviewViewportName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(PhysicsAssetEditorPropertiesName, ETabState::OpenedTab) ->AddTab(PhysicsAssetEditorAdvancedPreviewName, ETabState::OpenedTab) ->SetForegroundTab(PhysicsAssetEditorPropertiesName) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(PhysicsAssetEditorToolsName, ETabState::OpenedTab) ->AddTab(PhysicsAssetEditorProfilesName, ETabState::OpenedTab) ->SetForegroundTab(PhysicsAssetEditorToolsName) ) ) ) )
301 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InHostingApp)
302 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
303 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
304 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-1076073"></a>

## FPhysicsAssetEditorMode::FPhysicsAssetEditorMode::__anon02aa085e0202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 185 · function

```
FPhysicsAssetEditorMode::FPhysicsAssetEditorMode::__anon02aa085e0202(const TSharedRef<IPersonaViewport>& InViewport)
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — [this]
187 Объявляет — TWeakPtr<IPersonaViewport> WeakViewport = InViewport;
188 Вызывает InViewport->GetPinnedCommandList()->BindCommandList(PhysicsAssetEditorPtr.Pin()->GetViewportCommandList().ToSharedRef())
189 Вызывает InViewport->GetPinnedCommandList()->RegisterCustomWidget(IPinnedCommandList::FOnGenerateCustomWidget::CreateSP(PhysicsAssetEditorPtr.Pin().Get(), &FPhysicsAssetEditor::MakeConstraintScaleWidget), TEXT("ConstraintScaleWidget"), LOCTEXT("ConstraintScaleLabel", "Constraint Scale"))
190 Вызывает InViewport->GetPinnedCommandList()->RegisterCustomWidget(IPinnedCommandList::FOnGenerateCustomWidget::CreateSP(PhysicsAssetEditorPtr.Pin().Get(), &FPhysicsAssetEditor::MakeCollisionOpacityWidget), TEXT("CollisionOpacityWidget"), LOCTEXT("CollisionOpacityLabel", "Collision Opacity"))
193 Вызывает PhysicsAssetEditorPtr.Pin()->HandleViewportCreated(InViewport)
196 Вызывает InViewport->GetViewportClient().ReceivedFocus(InViewport->GetViewportClient().Viewport)
```

<a id="sym-1076074"></a>

## FPhysicsAssetEditorMode::FPhysicsAssetEditorMode::__anon02aa085e0302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 199 · function

```
FPhysicsAssetEditorMode::FPhysicsAssetEditorMode::__anon02aa085e0302(EViewportCorner InViewportCorner)
```

Лямбда AST · строки 199–228

```
198 Захват лямбды — [this]
200 Если (InViewportCorner == EViewportCorner::TopLeft)
202   Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetEditorPtr.Pin()->GetSharedData();
204   Объявляет — FString BodiesConsideredForBoundsText;
206   Объявляет — const int32 TotalBodyCount = SharedData->PhysicsAsset->SkeletalBodySetups.Num();
207   Если (TotalBodyCount > 0)
209     Обновляет BodiesConsideredForBoundsText операцией += с " ("
210     Обновляет BodiesConsideredForBoundsText операцией += с FString::FromInt(SharedData->PhysicsAsset->BoundsBodies.Num())
211     Обновляет BodiesConsideredForBoundsText операцией += с " Considered For Bounds, "
212     Обновляет BodiesConsideredForBoundsText операцией += с FString::FromInt((SharedData->PhysicsAsset->BoundsBodies.Num() * 100) / TotalBodyCount)
213     Обновляет BodiesConsideredForBoundsText операцией += с "%)"
217   Возвращает FText::Format( NSLOCTEXT("UnrealEd", "BodiesConstraints_F", "{0} Bodies{1}\n{2}\n{3} Constraints{4}\n{5} Collision Interactions"), FText::AsNumber(SharedData->PhysicsAsset->SkeletalBodySetups.Num()), FText::FromString(BodiesConsideredForBoundsText), BuildPhysicsAssetShapeTypeCountText(SharedData->PhysicsAsset), FText::AsNumber(SharedData->PhysicsAsset->ConstraintSetup.Num()), BuildCrossConstraintCountText(SharedData->PhysicsAsset), FText::AsNumber(CalculateTotalNumberOfCollisionIteractions(SharedData->PhysicsAsset)))
227 Возвращает FText()
```

<a id="sym-1076075"></a>

## FPhysicsAssetEditorMode::RegisterTabFactories

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.cpp, строка 307 · function

```
void FPhysicsAssetEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 307–312

```
309 Объявляет — TSharedPtr<FPhysicsAssetEditor> PhysicsAssetEditor = PhysicsAssetEditorPtr.Pin();
310 Вызывает PhysicsAssetEditor->RegisterTabSpawners(InTabManager.ToSharedRef())
311 Вызывает PhysicsAssetEditor->PushTabFactories(TabFactories)
```

<a id="sym-1076076"></a>

## FPhysicsAssetEditorMode::FPhysicsAssetEditorMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.h, строка 14 · prototype

```
FPhysicsAssetEditorMode::FPhysicsAssetEditorMode(TSharedRef<class FWorkflowCentricApplication> InHostingApp,TSharedRef<class ISkeletonTree> InSkeletonTree,TSharedRef<class IPersonaPreviewScene> InPreviewScene)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076072)

<a id="sym-1076077"></a>

## FPhysicsAssetEditorMode::RegisterTabFactories

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorMode.h, строка 17 · prototype

```
void FPhysicsAssetEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076075)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1076078"></a>

## FPhysicsAssetEditorModule::FPhysicsAssetEditorModule

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 24 · function

```
FPhysicsAssetEditorModule::FPhysicsAssetEditorModule()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1076079"></a>

## FPhysicsAssetEditorModule::StartupModule

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 29 · function

```
void FPhysicsAssetEditorModule::StartupModule()
```

AST · строки 29–42

```
31 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
32 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
34 Записывает в PhysicsAssetGraphPanelNodeFactory значение MakeShareable(new FPhysicsAssetGraphPanelNodeFactory())
35 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(PhysicsAssetGraphPanelNodeFactory)
37 Вызывает FEditorModeRegistry::Get().RegisterMode<FPhysicsAssetEditorEditMode>(FPhysicsAssetEditorEditMode::ModeName, LOCTEXT("PhysicsAssetEditorEditMode", "Physics Asset Editor"), FSlateIcon(), false)
40 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
41 Вызывает PropertyEditorModule.RegisterCustomClassLayout("BodySetup", FOnGetDetailCustomizationInstance::CreateStatic(&FPhysicsAssetEditorBodySetupDetailsCustomization::MakeInstance))
```

<a id="sym-1076080"></a>

## FPhysicsAssetEditorModule::ShutdownModule

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 45 · function

```
void FPhysicsAssetEditorModule::ShutdownModule()
```

AST · строки 45–58

```
48 Вызывает FEditorModeRegistry::Get().UnregisterMode(FPhysicsAssetEditorEditMode::ModeName)
50 Если (PhysicsAssetGraphPanelNodeFactory.IsValid())
52   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(PhysicsAssetGraphPanelNodeFactory)
53   Вызывает PhysicsAssetGraphPanelNodeFactory.Reset()
56 Вызывает MenuExtensibilityManager.Reset()
57 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1076081"></a>

## FPhysicsAssetEditorModule::CreatePhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 60 · function

```
TSharedRef<IPhysicsAssetEditor> FPhysicsAssetEditorModule::CreatePhysicsAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPhysicsAsset * PhysicsAsset)
```

AST · строки 60–66

```
62 Объявляет — TSharedRef<FPhysicsAssetEditor> NewPhysicsAssetEditor(new FPhysicsAssetEditor());
63 Вызывает NewPhysicsAssetEditor->InitPhysicsAssetEditor(Mode, InitToolkitHost, PhysicsAsset)
64 Вызывает OnPhysicsAssetEditorCreatedDelegate.Broadcast(NewPhysicsAssetEditor)
65 Возвращает NewPhysicsAssetEditor
```

<a id="sym-1076082"></a>

## FPhysicsAssetEditorModule::OnPhysicsAssetEditorCreated

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 68 · function

```
FOnPhysicsAssetEditorCreated & FPhysicsAssetEditorModule::OnPhysicsAssetEditorCreated()
```

Границы Ctags · строки 68–71

```
70 Возвращает OnPhysicsAssetEditorCreatedDelegate
```

<a id="sym-1076083"></a>

## FPhysicsAssetEditorModule::OpenNewBodyDlg

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 73 · function

```
void FPhysicsAssetEditorModule::OpenNewBodyDlg(EAppReturnType::Type * NewBodyResponse)
```

Передаёт управление FPhysicsAssetEditorSharedData::OpenNewBodyDlg с аргументами NewBodyResponse. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает FPhysicsAssetEditorSharedData::OpenNewBodyDlg(NewBodyResponse)
```

<a id="sym-1076084"></a>

## FPhysicsAssetEditorModule::GetMenuExtensibilityManager

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 79 · function

```
TSharedPtr<FExtensibilityManager> FPhysicsAssetEditorModule::GetMenuExtensibilityManager()
```

AST · строки 79–79

```
79 Возвращает MenuExtensibilityManager
```

<a id="sym-1076085"></a>

## FPhysicsAssetEditorModule::GetToolBarExtensibilityManager

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 80 · function

```
TSharedPtr<FExtensibilityManager> FPhysicsAssetEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 80–80

```
80 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1076086"></a>

## IMPLEMENT_MODULE

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorModule.cpp, строка 93 · prototype

```
IMPLEMENT_MODULE(FPhysicsAssetEditorModule,PhysicsAssetEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1076087"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::UPhysicsAssetEditorPhysicsHandleComponent

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.cpp, строка 8 · function

```
UPhysicsAssetEditorPhysicsHandleComponent::UPhysicsAssetEditorPhysicsHandleComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer) , bAnimInstanceMode(false)
11 Пустое тело функции.
```

<a id="sym-1076088"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.cpp, строка 14 · function

```
void UPhysicsAssetEditorPhysicsHandleComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 14–26

```
16 Вызывает Super::UpdateHandleTransform(NewTransform)
18 Если (bAnimInstanceMode)
20   Объявляет — UPhysicsAssetEditorSkeletalMeshComponent* PhatComponent = Cast<UPhysicsAssetEditorSkeletalMeshComponent>(GrabbedComponent);
21   Если (PhatComponent != nullptr)
23     Вызывает PhatComponent->UpdateHandleTransform(NewTransform)
```

<a id="sym-1076089"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.cpp, строка 28 · function

```
void UPhysicsAssetEditorPhysicsHandleComponent::UpdateDriveSettings()
```

AST · строки 28–40

```
30 Вызывает Super::UpdateDriveSettings()
32 Если (bAnimInstanceMode)
34   Объявляет — UPhysicsAssetEditorSkeletalMeshComponent* PhatComponent = Cast<UPhysicsAssetEditorSkeletalMeshComponent>(GrabbedComponent);
35   Если (PhatComponent != nullptr)
37     Вызывает PhatComponent->UpdateDriveSettings(bSoftLinearConstraint, LinearStiffness, LinearDamping)
```

<a id="sym-1076090"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::SetAnimInstanceMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.cpp, строка 42 · function

```
void UPhysicsAssetEditorPhysicsHandleComponent::SetAnimInstanceMode(bool bInAnimInstanceMode)
```

Выполняет присваивание bAnimInstanceMode из bInAnimInstanceMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в bAnimInstanceMode значение bInAnimInstanceMode
```

<a id="sym-1076091"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::GrabComponentImp

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.cpp, строка 47 · function

```
void UPhysicsAssetEditorPhysicsHandleComponent::GrabComponentImp(class UPrimitiveComponent * Component,FName InBoneName,const FVector & Location,const FRotator & Rotation,bool InbRotationConstrained)
```

AST · строки 47–61

```
49 Вызывает Super::GrabComponentImp(Component, InBoneName, Location, Rotation, bRotationConstrained)
51 Если (bAnimInstanceMode)
53   Записывает в TargetTransform значение CurrentTransform = FTransform(Rotation, Location)
55   Объявляет — UPhysicsAssetEditorSkeletalMeshComponent* PhatComponent = Cast<UPhysicsAssetEditorSkeletalMeshComponent>(Component);
56   Если (PhatComponent != nullptr)
58     Вызывает PhatComponent->Grab(InBoneName, Location, Rotation, InbRotationConstrained)
```

<a id="sym-1076092"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::ReleaseComponent

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.cpp, строка 63 · function

```
void UPhysicsAssetEditorPhysicsHandleComponent::ReleaseComponent()
```

AST · строки 63–75

```
65 Если (bAnimInstanceMode)
67   Объявляет — UPhysicsAssetEditorSkeletalMeshComponent* PhatComponent = Cast<UPhysicsAssetEditorSkeletalMeshComponent>(GrabbedComponent);
68   Если (PhatComponent != nullptr)
70     Вызывает PhatComponent->Ungrab()
74 Вызывает Super::ReleaseComponent()
```

<a id="sym-1076093"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::SetAnimInstanceMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.h, строка 20 · prototype

```
void UPhysicsAssetEditorPhysicsHandleComponent::SetAnimInstanceMode(bool bInAnimInstanceMode)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076090)

<a id="sym-1076094"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::ReleaseComponent

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.h, строка 22 · prototype

```
void UPhysicsAssetEditorPhysicsHandleComponent::ReleaseComponent()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076092)

<a id="sym-1076095"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.h, строка 25 · prototype

```
void UPhysicsAssetEditorPhysicsHandleComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076088)

<a id="sym-1076096"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.h, строка 26 · prototype

```
void UPhysicsAssetEditorPhysicsHandleComponent::UpdateDriveSettings()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076089)

<a id="sym-1076097"></a>

## UPhysicsAssetEditorPhysicsHandleComponent::GrabComponentImp

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorPhysicsHandleComponent.h, строка 27 · prototype

```
void UPhysicsAssetEditorPhysicsHandleComponent::GrabComponentImp(class UPrimitiveComponent * Component,FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076091)

<a id="sym-1076098"></a>

## FPhysicsAssetEditorProfilesSummoner::FPhysicsAssetEditorProfilesSummoner

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorProfilesSummoner.cpp, строка 13 · function

```
FPhysicsAssetEditorProfilesSummoner::FPhysicsAssetEditorProfilesSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsAsset * InPhysicsAsset)
```

AST · строки 13–24

```
14 Инициализирует — : FWorkflowTabFactory("PhysicsAssetProfilesView", InHostingApp) , PhysicsAssetPtr(InPhysicsAsset)
17 Записывает в TabLabel значение LOCTEXT("PhysicsAssetProfilesTabTitle", "Profiles")
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Profiles")
20 Записывает в bIsSingleton значение true
22 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsAssetProfiles", "Profiles")
23 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsAssetProfiles_ToolTip", "Shows the Profiles tab")
```

<a id="sym-1076099"></a>

## FPhysicsAssetEditorProfilesSummoner::CreateTabToolTipWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorProfilesSummoner.cpp, строка 26 · function

```
TSharedPtr<SToolTip> FPhysicsAssetEditorProfilesSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 26–29

```
28 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("PhysicsAssetProfilesTooltip", "The Physics Asset Profiles tab lets you view, select and edit physical animation and constraint profiles."), NULL, TEXT("Shared/Editors/PhysicsAssetEditor"), TEXT("PhysicsAssetProfiles_Window"))
```

<a id="sym-1076100"></a>

## FPhysicsAssetEditorProfilesSummoner::CreateTabBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorProfilesSummoner.cpp, строка 31 · function

```
TSharedRef<SWidget> FPhysicsAssetEditorProfilesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 31–45

```
33 Объявляет — FDetailsViewArgs DetailsViewArgs;
34 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
35 Записывает в DetailsViewArgs.bHideSelectionTip значение true
36 Записывает в DetailsViewArgs.bAllowSearch значение false
38 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
41 Объявляет — TWeakPtr<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedPtr<FPhysicsAssetEditor>(HostingApp.Pin());
42 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UPhysicsAsset::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FPhysicsAssetDetailsCustomization::MakeInstance, PhysicsAssetEditor))
43 Вызывает DetailsView->SetObject(PhysicsAssetPtr.Get())
44 Возвращает DetailsView
```

<a id="sym-1076101"></a>

## FPhysicsAssetEditorProfilesSummoner::FPhysicsAssetEditorProfilesSummoner

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorProfilesSummoner.h, строка 12 · prototype

```
FPhysicsAssetEditorProfilesSummoner::FPhysicsAssetEditorProfilesSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076098)

<a id="sym-1076102"></a>

## FPhysicsAssetEditorProfilesSummoner::CreateTabBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorProfilesSummoner.h, строка 15 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditorProfilesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076100)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1076103"></a>

## FPhysicsAssetEditorProfilesSummoner::CreateTabToolTipWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorProfilesSummoner.h, строка 16 · prototype

```
TSharedPtr<SToolTip> FPhysicsAssetEditorProfilesSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076099)

<a id="sym-1076104"></a>

## CountElementsOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 18 · function

```
int32 CountElementsOfType(CollectionType && Collection,const uint32 InElementTypeFlags)
```

AST · строки 18–23

```
20 Объявляет — int32 Count = 0;
21 Вызывает Algo::ForEach(Collection, [&Count, InElementTypeFlags](const auto& Element) { if (Element.HasType(InElementTypeFlags)) { ++Count; } })
22 Возвращает Count
```

<a id="sym-1076105"></a>

## CountElementsOfType::__anon97e95b7f0102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 21 · function

```
CountElementsOfType::__anon97e95b7f0102(const auto& Element)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [&Count, InElementTypeFlags]
21 Если (Element.HasType(InElementTypeFlags))
21   Операция — ++Count
```

<a id="sym-1076106"></a>

## ContainsElementsOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 26 · function

```
bool ContainsElementsOfType(CollectionType && Collection,const uint32 InElementTypeFlags)
```

AST · строки 26–29

```
28 Возвращает Algo::FindByPredicate(Collection, [InElementTypeFlags](const auto& Element) { return Element.HasType(InElementTypeFlags); }) != nullptr
```

<a id="sym-1076107"></a>

## ContainsElementsOfType::__anon97e95b7f0202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 28 · function

```
ContainsElementsOfType::__anon97e95b7f0202(const auto& Element)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [InElementTypeFlags]
28 Возвращает Element.HasType(InElementTypeFlags)
```

<a id="sym-1076108"></a>

## SetSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 31 · function

```
bool SetSelected(TArray<FPhysicsAssetEditorSelectedElement> & InSelectedElements,const TArray<FPhysicsAssetEditorSelectedElement> & InDeltaElements,const bool bSelected)
```

AST · строки 31–54

```
33 Объявляет — bool bSuccess = false;
35 Если (!InDeltaElements.IsEmpty())
37   Если (bSelected)
39     Перебор — for (const FPhysicsAssetEditorSelectedElement& Element : InDeltaElements)
41       Обновляет bSuccess операцией |= с InSelectedElements.AddUnique(Element) != INDEX_NONE
44   Иначе
46     Перебор — for (const FPhysicsAssetEditorSelectedElement& Element : InDeltaElements)
48       Обновляет bSuccess операцией |= с InSelectedElements.Remove(Element) != INDEX_NONE
53 Возвращает bSuccess
```

<a id="sym-1076109"></a>

## ModifySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 56 · function

```
bool ModifySelection(TArray<FPhysicsAssetEditorSelectedElement> & DestinationSelection,const TArray<FPhysicsAssetEditorSelectedElement> & SourceSelection,const bool bSelected)
```

AST · строки 56–79

```
58 Если (SourceSelection.Num() == 0)
60   Возвращает false
63 Если (bSelected)
65   Перебор — for (const FPhysicsAssetEditorSelectedElement& Element : SourceSelection)
67     Вызывает DestinationSelection.AddUnique(Element)
70 Иначе
72   Перебор — for (const FPhysicsAssetEditorSelectedElement& Element : SourceSelection)
74     Вызывает DestinationSelection.Remove(Element)
78 Возвращает true
```

<a id="sym-1076110"></a>

## InitializeSelectionWithFirstPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 81 · function

```
void InitializeSelectionWithFirstPrimitive(FPhysicsAssetEditorSelectedElement & Selection,const TArray<PrimitiveType> & PrimitiveElements)
```

AST · строки 81–91

```
83 Если (Selection.PrimitiveType == EAggCollisionShape::Unknown)
85   Если (!PrimitiveElements.IsEmpty())
87     Записывает в Selection.PrimitiveType значение PrimitiveElements[0].GetShapeType()
88     Записывает в Selection.PrimitiveIndex значение 0
```

<a id="sym-1076111"></a>

## InitializeSelectionWithFirstPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 93 · function

```
void InitializeSelectionWithFirstPrimitive(FPhysicsAssetEditorSelectedElement & Selection,TObjectPtr<UPhysicsAsset> PhysicsAsset)
```

AST · строки 93–113

```
95 Объявляет — const int BodyIndex = Selection.Index;
97 Если (PhysicsAsset && PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
99   Объявляет — const TObjectPtr<USkeletalBodySetup> BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
100   Вызывает check(BodySetup)
101   Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
103   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.SphereElems)
104   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.BoxElems)
105   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.SphylElems)
106   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.ConvexElems)
107   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.TaperedCapsuleElems)
108   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.LevelSetElems)
109   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.SkinnedLevelSetElems)
110   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.MLLevelSetElems)
111   Вызывает InitializeSelectionWithFirstPrimitive(Selection, AggGeom.SkinnedTriangleMeshElems)
```

<a id="sym-1076112"></a>

## MakeSelectionForEachPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 115 · function

```
void MakeSelectionForEachPrimitive(const int32 InBodyIndex,const TArray<PrimitiveType> & InPrimitiveElements,TArray<FPhysicsAssetEditorSelectedElement> & OutSelectedElements)
```

AST · строки 115–124

```
117 Объявляет — int32 PrimitiveIndex = 0;
119 Вызывает Algo::ForEach(InPrimitiveElements, [InBodyIndex, &OutSelectedElements, &PrimitiveIndex](const PrimitiveType& Primitive) { OutSelectedElements.Add(MakePrimitiveSelection(InBodyIndex, Primitive.GetShapeType(), PrimitiveIndex++)); })
```

<a id="sym-1076113"></a>

## MakeSelectionForEachPrimitive::__anon97e95b7f0302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 121 · function

```
MakeSelectionForEachPrimitive::__anon97e95b7f0302(const PrimitiveType& Primitive)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [InBodyIndex, &OutSelectedElements, &PrimitiveIndex]
122 Вызывает OutSelectedElements.Add(MakePrimitiveSelection(InBodyIndex, Primitive.GetShapeType(), PrimitiveIndex++))
```

<a id="sym-1076114"></a>

## BuildSelectionDescriptionText

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 127 · function

```
FString BuildSelectionDescriptionText(CollectionType && InSelectedElements)
```

AST · строки 127–173

```
129 Объявляет — int32 SelectedBodyCount = 0;
130 Объявляет — int32 SelectedCenterOfMassCount = 0;
131 Объявляет — int32 SelectedConstraintCount = 0;
132 Объявляет — int32 SelectedPrimitiveCount = 0;
135 Перебор — for (const FPhysicsAssetEditorSelectedElement& SelectedElement : InSelectedElements)
137   Если (SelectedElement.SelectedElementType == FPhysicsAssetEditorSelectedElement::Body)
137     Операция — ++SelectedBodyCount
138   Если (SelectedElement.SelectedElementType == FPhysicsAssetEditorSelectedElement::CenterOfMass)
138     Операция — ++SelectedCenterOfMassCount
139   Если (SelectedElement.SelectedElementType == FPhysicsAssetEditorSelectedElement::Constraint)
139     Операция — ++SelectedConstraintCount
140   Если (SelectedElement.SelectedElementType == FPhysicsAssetEditorSelectedElement::Primitive)
140     Операция — ++SelectedPrimitiveCount
143 Объявляет — FString Description;
146 Если (SelectedBodyCount > 0)
146   Обновляет Description операцией += с FText::Format(INVTEXT("{0} {0}|plural(one=Body, other=Bodies) "), SelectedBodyCount).ToString()
147 Если (SelectedCenterOfMassCount > 0)
147   Обновляет Description операцией += с FText::Format(INVTEXT("{0} {0}|plural(one=CoM, other=CoMs) "), SelectedCenterOfMassCount).ToString()
148 Если (SelectedConstraintCount > 0)
148   Обновляет Description операцией += с FText::Format(INVTEXT("{0} {0}|plural(one=Constraint, other=Constraints) "), SelectedConstraintCount).ToString()
149 Если (SelectedPrimitiveCount > 0)
149   Обновляет Description операцией += с FText::Format(INVTEXT("{0} {0}|plural(one=Primitive, other=Primitives) "), SelectedPrimitiveCount).ToString()
152 Если (!Description.IsEmpty())
155   Вызывает Description.TrimEndInline()
156   Вызывает Description.TrimCharInline(',', nullptr)
159   Объявляет — int32 Location = INDEX_NONE;
160   Вызывает Description.FindLastChar(',', Location)
161   Если (Location != INDEX_NONE)
163     Вызывает Description.RemoveAt(Location)
164     Вызывает Description.InsertAt(Location, LOCTEXT("and", " and").ToString())
167 Иначе
169   Записывает в Description значение LOCTEXT("None", "none").ToString()
172 Возвращает Description
```

<a id="sym-1076115"></a>

## TransactionText::GetModifySelectionText

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 180 · function

```
FText TransactionText::GetModifySelectionText(const bool bIsSelecting)
```

Выбирает возвращаемое выражение по условию bIsSelecting. При истинном условии вычисляется TransactionText::SelectText, при ложном — TransactionText::UnselectText.

AST · строки 180–183

```
182 Возвращает bIsSelecting ? TransactionText::SelectText : TransactionText::UnselectText
```

<a id="sym-1076116"></a>

## FindNextElementOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 186 · function

```
int32 FindNextElementOfType(const UPhysicsAssetEditorSelection & Selection,const int32 InElementIndex,const uint32 InElementTypeFlags,const bool bSearchInReverse)
```

AST · строки 186–198

```
188 Объявляет — int32 Index = InElementIndex;
189 Объявляет — const FPhysicsAssetEditorSelectedElement* Element;
191 Тело цикла — do
193   Записывает в Index значение bSearchInReverse ? --Index : ++Index
194   Записывает в Element значение Selection.GetSelectedAtValidIndex(Index)
191 Условие продолжения — (Element && !Element->HasType(InElementTypeFlags))
197 Возвращает FMath::Clamp(Index, 0, Selection.Num())
```

<a id="sym-1076117"></a>

## IsReferencingPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 202 · function

```
bool IsReferencingPrimitive(const FPhysicsAssetEditorSelectedElement & InSelection,const int32 InBodyIndex,const EAggCollisionShape::Type InPrimitiveType,const int32 InPrimitiveIndex)
```

AST · строки 202–205

```
204 Возвращает (InBodyIndex == InSelection.GetIndex()) && (InPrimitiveType == InSelection.GetPrimitiveType()) && (InPrimitiveIndex == InSelection.GetPrimitiveIndex())
```

<a id="sym-1076118"></a>

## MakeBodySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 207 · function

```
FPhysicsAssetEditorSelectedElement MakeBodySelection(TObjectPtr<UPhysicsAsset> PhysicsAsset,const int32 BodyIndex)
```

AST · строки 207–212

```
209 Объявляет — FPhysicsAssetEditorSelectedElement Selection(FPhysicsAssetEditorSelectedElement::Body, BodyIndex);
210 Вызывает InitializeSelectionWithFirstPrimitive(Selection, PhysicsAsset)
211 Возвращает Selection
```

<a id="sym-1076119"></a>

## MakeBodySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 214 · function

```
TArray<FPhysicsAssetEditorSelectedElement> MakeBodySelection(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const TArray<int32> InBodyIndexCollection)
```

AST · строки 214–225

```
216 Объявляет — TArray<FPhysicsAssetEditorSelectedElement> SelectedElements;
217 Вызывает SelectedElements.Reserve(InBodyIndexCollection.Num())
219 Перебор — for (const int32 BodyIndex : InBodyIndexCollection)
221   Вызывает SelectedElements.Add(MakeBodySelection(InPhysicsAsset, BodyIndex))
224 Возвращает SelectedElements
```

<a id="sym-1076120"></a>

## MakeSelectionAnyPrimitiveInBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 227 · function

```
FPhysicsAssetEditorSelectedElement MakeSelectionAnyPrimitiveInBody(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const int32 InBodyIndex)
```

AST · строки 227–232

```
229 Объявляет — FPhysicsAssetEditorSelectedElement Selection(FPhysicsAssetEditorSelectedElement::Primitive, InBodyIndex);
230 Вызывает InitializeSelectionWithFirstPrimitive(Selection, InPhysicsAsset)
231 Возвращает Selection
```

<a id="sym-1076121"></a>

## MakeSelectionAllPrimitivesInBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 234 · function

```
TArray<FPhysicsAssetEditorSelectedElement> MakeSelectionAllPrimitivesInBody(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const int32 InBodyIndex)
```

Возвращает результат MakeSelectionAllPrimitivesInBody с аргументами InPhysicsAsset, TArray<int32>{ InBodyIndex }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает MakeSelectionAllPrimitivesInBody(InPhysicsAsset, TArray<int32>{ InBodyIndex })
```

<a id="sym-1076122"></a>

## MakeSelectionAllPrimitivesInBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 239 · function

```
TArray<FPhysicsAssetEditorSelectedElement> MakeSelectionAllPrimitivesInBody(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const TArray<int32> InBodyIndexCollection)
```

AST · строки 239–260

```
241 Объявляет — TArray<FPhysicsAssetEditorSelectedElement> SelectedElements;
243 Перебор — for (const int32 BodyIndex : InBodyIndexCollection)
245   Если (InPhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
247     Объявляет — const TObjectPtr<USkeletalBodySetup> BodySetup = InPhysicsAsset->SkeletalBodySetups[BodyIndex];
248     Вызывает check(BodySetup)
249     Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
251     Вызывает MakeSelectionForEachPrimitive(BodyIndex, AggGeom.SphereElems, SelectedElements)
252     Вызывает MakeSelectionForEachPrimitive(BodyIndex, AggGeom.BoxElems, SelectedElements)
253     Вызывает MakeSelectionForEachPrimitive(BodyIndex, AggGeom.SphylElems, SelectedElements)
254     Вызывает MakeSelectionForEachPrimitive(BodyIndex, AggGeom.ConvexElems, SelectedElements)
255     Вызывает MakeSelectionForEachPrimitive(BodyIndex, AggGeom.TaperedCapsuleElems, SelectedElements)
259 Возвращает SelectedElements
```

<a id="sym-1076123"></a>

## MakeCoMSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 263 · function

```
FPhysicsAssetEditorSelectedElement MakeCoMSelection(const int32 InCoMIndex)
```

Возвращает результат FPhysicsAssetEditorSelectedElement с аргументами FPhysicsAssetEditorSelectedElement::CenterOfMass, InCoMIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает FPhysicsAssetEditorSelectedElement(FPhysicsAssetEditorSelectedElement::CenterOfMass, InCoMIndex)
```

<a id="sym-1076124"></a>

## MakeConstraintSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 268 · function

```
FPhysicsAssetEditorSelectedElement MakeConstraintSelection(const int32 InConstraintIndex)
```

Возвращает результат FPhysicsAssetEditorSelectedElement с аргументами FPhysicsAssetEditorSelectedElement::Constraint, InConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает FPhysicsAssetEditorSelectedElement(FPhysicsAssetEditorSelectedElement::Constraint, InConstraintIndex)
```

<a id="sym-1076125"></a>

## MakeConstraintSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 273 · function

```
TArray<FPhysicsAssetEditorSelectedElement> MakeConstraintSelection(const TArray<int32> & Indices)
```

AST · строки 273–284

```
275 Объявляет — TArray<FPhysicsAssetEditorSelectedElement> Selection;
276 Вызывает Selection.Reserve(Indices.Num())
278 Перебор — for (const int32 Index : Indices)
280   Вызывает Selection.Add(MakeConstraintSelection(Index))
283 Возвращает Selection
```

<a id="sym-1076126"></a>

## MakePrimitiveSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 286 · function

```
FPhysicsAssetEditorSelectedElement MakePrimitiveSelection(const int32 InBodyIndex,const EAggCollisionShape::Type InPrimitiveType,const int32 InPrimitiveIndex)
```

Возвращает результат FPhysicsAssetEditorSelectedElement с аргументами FPhysicsAssetEditorSelectedElement::Primitive, InBodyIndex, InPrimitiveType, InPrimitiveIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает FPhysicsAssetEditorSelectedElement(FPhysicsAssetEditorSelectedElement::Primitive, InBodyIndex, InPrimitiveType, InPrimitiveIndex)
```

<a id="sym-1076127"></a>

## FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 293 · function

```
FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement(const Type InSelectedElementType,const int32 InBodyIndex,const EAggCollisionShape::Type InPrimitiveType,const int32 InPrimitiveIndex)
```

AST · строки 293–298

```
294 Инициализирует — : Index(InBodyIndex) , PrimitiveType(InPrimitiveType) , PrimitiveIndex(InPrimitiveIndex) , SelectedElementType(InSelectedElementType)
298 Пустое тело функции.
```

<a id="sym-1076128"></a>

## FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 300 · function

```
FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement(const Type InSelectedElementType,const int32 InBodyIndex)
```

AST · строки 300–302

```
301 Инициализирует — : FPhysicsAssetEditorSelectedElement(InSelectedElementType, InBodyIndex, EAggCollisionShape::Unknown, INDEX_NONE)
302 Пустое тело функции.
```

<a id="sym-1076129"></a>

## FPhysicsAssetEditorSelectedElement::GetIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 304 · function

```
int32 FPhysicsAssetEditorSelectedElement::GetIndex() const
```

AST · строки 304–307

```
306 Возвращает Index
```

<a id="sym-1076130"></a>

## FPhysicsAssetEditorSelectedElement::GetPrimitiveType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 309 · function

```
EAggCollisionShape::Type FPhysicsAssetEditorSelectedElement::GetPrimitiveType() const
```

Возвращает результат EAggCollisionShape::Type с аргументами PrimitiveType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает EAggCollisionShape::Type(PrimitiveType)
```

<a id="sym-1076131"></a>

## FPhysicsAssetEditorSelectedElement::GetPrimitiveIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 314 · function

```
int32 FPhysicsAssetEditorSelectedElement::GetPrimitiveIndex() const
```

AST · строки 314–317

```
316 Возвращает PrimitiveIndex
```

<a id="sym-1076132"></a>

## FPhysicsAssetEditorSelectedElement::GetElementType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 319 · function

```
FPhysicsAssetEditorSelectedElement::Type FPhysicsAssetEditorSelectedElement::GetElementType() const
```

Возвращает результат Type с аргументами SelectedElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает Type(SelectedElementType)
```

<a id="sym-1076133"></a>

## FPhysicsAssetEditorSelectedElement::HasType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 324 · function

```
bool FPhysicsAssetEditorSelectedElement::HasType(const uint32 InElementTypeFlags) const
```

AST · строки 324–327

```
326 Возвращает SelectedElementType & InElementTypeFlags
```

<a id="sym-1076134"></a>

## operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 329 · function

```
bool operator ==(const FPhysicsAssetEditorSelectedElement & Lhs,const FPhysicsAssetEditorSelectedElement & Rhs)
```

AST · строки 329–332

```
331 Возвращает Lhs.Index == Rhs.Index && Lhs.PrimitiveType == Rhs.PrimitiveType && Lhs.PrimitiveIndex == Rhs.PrimitiveIndex && Lhs.SelectedElementType == Rhs.SelectedElementType
```

<a id="sym-1076135"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 336 · function

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator()
```

AST · строки 336–338

```
337 Инициализирует — : FPhysicsAssetEditorSelectionIterator(nullptr, FPhysicsAssetEditorSelectedElement::All)
338 Пустое тело функции.
```

<a id="sym-1076136"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 340 · function

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const UPhysicsAssetEditorSelection * const InParentSelection)
```

AST · строки 340–342

```
341 Инициализирует — : FPhysicsAssetEditorSelectionIterator(InParentSelection, FPhysicsAssetEditorSelectedElement::All)
342 Пустое тело функции.
```

<a id="sym-1076137"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 344 · function

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const UPhysicsAssetEditorSelection * const InParentSelection,const uint32 InElementTypeFlags)
```

AST · строки 344–346

```
345 Инициализирует — : FPhysicsAssetEditorSelectionIterator(InParentSelection, InElementTypeFlags, 0)
346 Пустое тело функции.
```

<a id="sym-1076138"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 348 · function

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const UPhysicsAssetEditorSelection * const InParentSelection,const uint32 InElementTypeFlags,const uint32 InFilteredElementIndex)
```

AST · строки 348–365

```
349 Инициализирует — : ParentSelection(InParentSelection) , ElementTypeFlags(InElementTypeFlags) , FilteredElementIndex(0) , ParentElementIndex(0)
355 Цикл с условием — while (IsValid() && !GetElement().HasType(ElementTypeFlags))
357   Записывает в ParentElementIndex значение FindNextElementOfType(*ParentSelection, ParentElementIndex, ElementTypeFlags, false)
361 Цикл с условием — while (IsValid() && (FilteredElementIndex < InFilteredElementIndex))
363   Вызывает StepIndex(false)
```

<a id="sym-1076139"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 367 · function

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const FPhysicsAssetEditorSelectionIterator & Other)
```

AST · строки 367–372

```
368 Инициализирует — : ParentSelection(Other.ParentSelection) , ElementTypeFlags(Other.ElementTypeFlags) , FilteredElementIndex(Other.FilteredElementIndex) , ParentElementIndex(Other.ParentElementIndex)
372 Пустое тело функции.
```

<a id="sym-1076140"></a>

## FPhysicsAssetEditorSelectionIterator::operator bool

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 374 · function

```
FPhysicsAssetEditorSelectionIterator::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 374–377

```
376 Возвращает IsValid()
```

<a id="sym-1076141"></a>

## FPhysicsAssetEditorSelectionIterator::GetElementTypeFlags

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 379 · function

```
uint32 FPhysicsAssetEditorSelectionIterator::GetElementTypeFlags() const
```

AST · строки 379–382

```
381 Возвращает ElementTypeFlags
```

<a id="sym-1076142"></a>

## FPhysicsAssetEditorSelectionIterator::GetIndexIntoFilteredSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 384 · function

```
uint32 FPhysicsAssetEditorSelectionIterator::GetIndexIntoFilteredSelection() const
```

AST · строки 384–387

```
386 Возвращает FilteredElementIndex
```

<a id="sym-1076143"></a>

## FPhysicsAssetEditorSelectionIterator::GetIndexIntoParentSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 389 · function

```
uint32 FPhysicsAssetEditorSelectionIterator::GetIndexIntoParentSelection() const
```

AST · строки 389–392

```
391 Возвращает ParentElementIndex
```

<a id="sym-1076144"></a>

## FPhysicsAssetEditorSelectionIterator::GetParentSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 394 · function

```
const UPhysicsAssetEditorSelection * const FPhysicsAssetEditorSelectionIterator::GetParentSelection() const
```

AST · строки 394–397

```
396 Возвращает ParentSelection
```

<a id="sym-1076145"></a>

## FPhysicsAssetEditorSelectionIterator::StepIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 399 · function

```
void FPhysicsAssetEditorSelectionIterator::StepIndex(const bool bReverseDirection)
```

AST · строки 399–416

```
401 Объявляет — const uint32 NextParentElementIndex = FindNextElementOfType(*ParentSelection, ParentElementIndex, ElementTypeFlags, bReverseDirection);
403 Если (ParentElementIndex != NextParentElementIndex)
405   Записывает в ParentElementIndex значение NextParentElementIndex
407   Если (bReverseDirection)
409     Операция — --FilteredElementIndex
411   Иначе
413     Операция — ++FilteredElementIndex
```

<a id="sym-1076146"></a>

## FPhysicsAssetEditorSelectionIterator::operator *

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 418 · function

```
const FPhysicsAssetEditorSelectionIterator::Element & FPhysicsAssetEditorSelectionIterator::operator *()
```

Возвращает результат GetElement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 418–421

```
420 Возвращает GetElement()
```

<a id="sym-1076147"></a>

## FPhysicsAssetEditorSelectionIterator::operator ->

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 423 · function

```
const FPhysicsAssetEditorSelectionIterator::Element * FPhysicsAssetEditorSelectionIterator::operator ->()
```

AST · строки 423–426

```
425 Возвращает &GetElement()
```

<a id="sym-1076148"></a>

## FPhysicsAssetEditorSelectionIterator::IsValid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 428 · function

```
bool FPhysicsAssetEditorSelectionIterator::IsValid() const
```

AST · строки 428–431

```
430 Возвращает ParentSelection && ParentSelection->SelectedElements().IsValidIndex(ParentElementIndex)
```

<a id="sym-1076149"></a>

## FPhysicsAssetEditorSelectionIterator::GetElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 433 · function

```
const FPhysicsAssetEditorSelectionIterator::Element & FPhysicsAssetEditorSelectionIterator::GetElement()
```

Возвращает результат ParentSelection->GetSelectedAt с аргументами ParentElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 433–436

```
435 Возвращает ParentSelection->GetSelectedAt(ParentElementIndex)
```

<a id="sym-1076150"></a>

## FPhysicsAssetEditorSelectionIterator::operator ++

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 438 · function

```
void FPhysicsAssetEditorSelectionIterator::operator ++()
```

Передаёт управление StepIndex с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает StepIndex(false)
```

<a id="sym-1076151"></a>

## FPhysicsAssetEditorSelectionIterator::operator --

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 443 · function

```
void FPhysicsAssetEditorSelectionIterator::operator --()
```

Передаёт управление StepIndex с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает StepIndex(true)
```

<a id="sym-1076152"></a>

## FPhysicsAssetEditorSelectionIterator::operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 448 · function

```
bool FPhysicsAssetEditorSelectionIterator::operator ==(const FPhysicsAssetEditorSelectionIterator & Other) const
```

AST · строки 448–454

```
450 Возвращает (ElementTypeFlags == Other.ElementTypeFlags) && (ParentElementIndex == Other.ParentElementIndex) && (FilteredElementIndex == Other.FilteredElementIndex) && (ParentSelection == Other.ParentSelection)
```

<a id="sym-1076153"></a>

## UPhysicsAssetEditorSelection::SelectedElements

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 458 · function

```
const TArray<FPhysicsAssetEditorSelectedElement> & UPhysicsAssetEditorSelection::SelectedElements() const
```

Границы Ctags · строки 458–461

```
460 Возвращает SelectedElementCollection
```

<a id="sym-1076154"></a>

## UPhysicsAssetEditorSelection::GetSelectedAt

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 463 · function

```
const UPhysicsAssetEditorSelection::Element & UPhysicsAssetEditorSelection::GetSelectedAt(const int32 InElementIndex) const
```

Границы Ctags · строки 463–468

```
465 Вызывает check(IsValidIndex(InElementIndex))
467 Возвращает SelectedElementCollection[InElementIndex]
```

<a id="sym-1076155"></a>

## UPhysicsAssetEditorSelection::GetSelectedAtValidIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 470 · function

```
const UPhysicsAssetEditorSelection::Element * UPhysicsAssetEditorSelection::GetSelectedAtValidIndex(const int32 InElementIndex) const
```

AST · строки 470–473

```
472 Возвращает (IsValidIndex(InElementIndex)) ? &GetSelectedAt(InElementIndex) : nullptr
```

<a id="sym-1076156"></a>

## UPhysicsAssetEditorSelection::IsValidIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 475 · function

```
bool UPhysicsAssetEditorSelection::IsValidIndex(const int32 InElementIndex) const
```

Возвращает результат SelectedElementCollection.IsValidIndex с аргументами InElementIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает SelectedElementCollection.IsValidIndex(InElementIndex)
```

<a id="sym-1076157"></a>

## UPhysicsAssetEditorSelection::ContainsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 480 · function

```
bool UPhysicsAssetEditorSelection::ContainsType(const uint32 InElementTypeFlags) const
```

Возвращает результат ContainsElementsOfType с аргументами SelectedElementCollection, InElementTypeFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает ContainsElementsOfType(SelectedElementCollection, InElementTypeFlags)
```

<a id="sym-1076158"></a>

## UPhysicsAssetEditorSelection::SelectedElementsOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 485 · function

```
UPhysicsAssetEditorSelection::FilterRange UPhysicsAssetEditorSelection::SelectedElementsOfType(const uint32 InElementTypeFlags) const
```

AST · строки 485–491

```
487 Объявляет — FilterIterator Begin(this, InElementTypeFlags);
488 Объявляет — FilterIterator End(this, InElementTypeFlags, NumOfType(InElementTypeFlags));
490 Возвращает FilterRange(Begin, End)
```

<a id="sym-1076159"></a>

## UPhysicsAssetEditorSelection::UniqueSelectedElementsOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 493 · function

```
UPhysicsAssetEditorSelection::UniqueRange UPhysicsAssetEditorSelection::UniqueSelectedElementsOfType(const uint32 InElementTypeFlags) const
```

AST · строки 493–502

```
495 Объявляет — FilterIterator FilterItertorBegin(this, InElementTypeFlags);
496 Объявляет — UniqueIterator Begin(FilterItertorBegin);
497 Объявляет — UniqueIterator End(FilterItertorBegin);
499 Цикл — for (; End.IsValid(); ++End)
499   Операция — ;
501 Возвращает UniqueRange(Begin, End)
```

<a id="sym-1076160"></a>

## UPhysicsAssetEditorSelection::ModifySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 504 · function

```
bool UPhysicsAssetEditorSelection::ModifySelected(const TArray<FPhysicsAssetEditorSelectedElement> & InSelectedElements,const bool bSelected)
```

AST · строки 504–510

```
506 Объявляет — const FText TransactionFormat = (bSelected) ? LOCTEXT("AddToTheCurrentSelection", "Add {0} to the current selection") : LOCTEXT("RemoveFromTheCurrentSelection", "Remove {0} from the current selection");
507 Объявляет — const FScopedTransaction Transaction(FText::Format(TransactionFormat, FText::FromString(BuildSelectionDescriptionText(InSelectedElements))));
508 Вызывает Modify()
509 Возвращает ModifySelection(SelectedElementCollection, InSelectedElements, bSelected)
```

<a id="sym-1076161"></a>

## UPhysicsAssetEditorSelection::SetSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 512 · function

```
bool UPhysicsAssetEditorSelection::SetSelected(const TArray<FPhysicsAssetEditorSelectedElement> & InSelectedElements)
```

AST · строки 512–518

```
514 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("Set selection", "Set selection to {0}"), FText::FromString(BuildSelectionDescriptionText(InSelectedElements))));
515 Вызывает Modify()
516 Вызывает ClearSelectionInternal()
517 Возвращает ModifySelection(SelectedElementCollection, InSelectedElements, true)
```

<a id="sym-1076162"></a>

## UPhysicsAssetEditorSelection::GetNextSelectedOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 520 · function

```
const FPhysicsAssetEditorSelectedElement * UPhysicsAssetEditorSelection::GetNextSelectedOfType(const int32 InElementIndex,const uint32 InElementTypeFlags) const
```

AST · строки 520–531

```
522 Цикл — for (int32 Index = InElementIndex; SelectedElementCollection.IsValidIndex(Index); ++Index)
524   Если (SelectedElementCollection[Index].HasType(InElementTypeFlags))
526     Возвращает &SelectedElementCollection[Index]
530 Возвращает nullptr
```

<a id="sym-1076163"></a>

## UPhysicsAssetEditorSelection::ClearSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 533 · function

```
void UPhysicsAssetEditorSelection::ClearSelection()
```

AST · строки 533–541

```
535 Если (!SelectedElementCollection.IsEmpty())
537   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("ClearSelection", "Clear Selection ({0})"), FText::FromString(BuildSelectionDescriptionText(SelectedElementCollection))));
538   Вызывает Modify()
539   Вызывает ClearSelectionInternal()
```

<a id="sym-1076164"></a>

## UPhysicsAssetEditorSelection::ClearSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 543 · function

```
void UPhysicsAssetEditorSelection::ClearSelection(const uint32 InElementTypeFlags)
```

Передаёт управление ClearSelectionInternal с аргументами InElementTypeFlags, true. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает ClearSelectionInternal(InElementTypeFlags, true)
```

<a id="sym-1076165"></a>

## UPhysicsAssetEditorSelection::ClearSelectionWithoutTransaction

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 548 · function

```
void UPhysicsAssetEditorSelection::ClearSelectionWithoutTransaction(const uint32 InElementTypeFlags)
```

Передаёт управление ClearSelectionInternal с аргументами InElementTypeFlags, false. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает ClearSelectionInternal(InElementTypeFlags, false)
```

<a id="sym-1076166"></a>

## UPhysicsAssetEditorSelection::NumOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 553 · function

```
int32 UPhysicsAssetEditorSelection::NumOfType(const uint32 InElementTypeFlags) const
```

Возвращает результат CountElementsOfType с аргументами SelectedElementCollection, InElementTypeFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает CountElementsOfType(SelectedElementCollection, InElementTypeFlags)
```

<a id="sym-1076167"></a>

## UPhysicsAssetEditorSelection::GetLastSelectedOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 558 · function

```
const FPhysicsAssetEditorSelectedElement * UPhysicsAssetEditorSelection::GetLastSelectedOfType(const uint32 InElementTypeFlags) const
```

AST · строки 558–568

```
560 Объявляет — const int32 LastSelectedElementIndex = SelectedElementCollection.FindLastByPredicate([InElementTypeFlags](const FPhysicsAssetEditorSelectedElement& Element) { return Element.SelectedElementType & InElementTypeFlags; });
562 Если (SelectedElementCollection.IsValidIndex(LastSelectedElementIndex))
564   Возвращает &SelectedElementCollection[LastSelectedElementIndex]
567 Возвращает nullptr
```

<a id="sym-1076168"></a>

## UPhysicsAssetEditorSelection::GetLastSelectedOfType::__anon97e95b7f0402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 560 · function

```
UPhysicsAssetEditorSelection::GetLastSelectedOfType::__anon97e95b7f0402(const FPhysicsAssetEditorSelectedElement& Element)
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [InElementTypeFlags]
560 Возвращает Element.SelectedElementType & InElementTypeFlags
```

<a id="sym-1076169"></a>

## UPhysicsAssetEditorSelection::ClearSelectionInternal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 570 · function

```
void UPhysicsAssetEditorSelection::ClearSelectionInternal()
```

Передаёт управление SelectedElementCollection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает SelectedElementCollection.Reset()
```

<a id="sym-1076170"></a>

## UPhysicsAssetEditorSelection::ClearSelectionInternal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.cpp, строка 575 · function

```
void UPhysicsAssetEditorSelection::ClearSelectionInternal(const uint32 InElementTypeFlags,const bool bShouldCreateTransaction)
```

AST · строки 575–588

```
577 Объявляет — FilterRange ElementsToRemove = SelectedElementsOfType(InElementTypeFlags);
579 Если (!ElementsToRemove.IsEmpty())
581   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("ClearSelection", "Clear Selection ({0})"), FText::FromString(BuildSelectionDescriptionText(ElementsToRemove))), bShouldCreateTransaction);
582   Вызывает Modify()
584   Объявляет — TArray<FPhysicsAssetEditorSelectedElement> ElementsToRemoveArray;
585   Вызывает Algo::Copy(ElementsToRemove, ElementsToRemoveArray)
586   Вызывает ModifySelection(SelectedElementCollection, ElementsToRemoveArray, false)
```

<a id="sym-1076171"></a>

## FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 31 · prototype

```
FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1076172"></a>

## FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 32 · prototype

```
FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement(const Type InSelectedElementType,const int32 InBodyIndex,const EAggCollisionShape::Type InPrimitiveType,const int32 InPrimitiveIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076127)

<a id="sym-1076173"></a>

## FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 33 · prototype

```
FPhysicsAssetEditorSelectedElement::FPhysicsAssetEditorSelectedElement(const Type InSelectedElementType,const int32 InBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076128)

<a id="sym-1076174"></a>

## FPhysicsAssetEditorSelectedElement::GetIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 35 · prototype

```
int32 FPhysicsAssetEditorSelectedElement::GetIndex() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076129)

<a id="sym-1076175"></a>

## FPhysicsAssetEditorSelectedElement::GetPrimitiveType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 36 · prototype

```
EAggCollisionShape::Type FPhysicsAssetEditorSelectedElement::GetPrimitiveType() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076130)

<a id="sym-1076176"></a>

## FPhysicsAssetEditorSelectedElement::GetPrimitiveIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 37 · prototype

```
int32 FPhysicsAssetEditorSelectedElement::GetPrimitiveIndex() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076131)

<a id="sym-1076177"></a>

## FPhysicsAssetEditorSelectedElement::GetElementType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 38 · prototype

```
Type FPhysicsAssetEditorSelectedElement::GetElementType() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076132)

<a id="sym-1076178"></a>

## FPhysicsAssetEditorSelectedElement::HasType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 40 · prototype

```
bool FPhysicsAssetEditorSelectedElement::HasType(const uint32 InElementTypeFlags) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076133)

<a id="sym-1076179"></a>

## operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 56 · prototype

```
bool operator ==(const FPhysicsAssetEditorSelectedElement & Lhs,const FPhysicsAssetEditorSelectedElement & Rhs)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076134)

<a id="sym-1076180"></a>

## IsReferencingPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 58 · prototype

```
bool IsReferencingPrimitive(const FPhysicsAssetEditorSelectedElement & InSelection,const int32 InBodyIndex,const EAggCollisionShape::Type InPrimitiveType,const int32 InPrimitiveIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076117)

<a id="sym-1076181"></a>

## MakeBodySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 60 · prototype

```
FPhysicsAssetEditorSelectedElement MakeBodySelection(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const int32 InBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076118)

<a id="sym-1076182"></a>

## MakeBodySelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 61 · prototype

```
TArray<FPhysicsAssetEditorSelectedElement> MakeBodySelection(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const TArray<int32> InBodyIndexCollection)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076119)

<a id="sym-1076183"></a>

## MakeCoMSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 63 · prototype

```
FPhysicsAssetEditorSelectedElement MakeCoMSelection(const int32 InCoMIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076123)

<a id="sym-1076184"></a>

## MakeConstraintSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 65 · prototype

```
FPhysicsAssetEditorSelectedElement MakeConstraintSelection(const int32 InConstraintIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076124)

<a id="sym-1076185"></a>

## MakeConstraintSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 66 · prototype

```
TArray<FPhysicsAssetEditorSelectedElement> MakeConstraintSelection(const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076125)

<a id="sym-1076186"></a>

## MakePrimitiveSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 68 · prototype

```
FPhysicsAssetEditorSelectedElement MakePrimitiveSelection(const int32 InBodyIndex,const EAggCollisionShape::Type InPrimitiveType,const int32 InPrimitiveIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076126)

<a id="sym-1076187"></a>

## MakeSelectionAnyPrimitiveInBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 70 · prototype

```
FPhysicsAssetEditorSelectedElement MakeSelectionAnyPrimitiveInBody(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const int32 InBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076120)

<a id="sym-1076188"></a>

## MakeSelectionAllPrimitivesInBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 71 · prototype

```
TArray<FPhysicsAssetEditorSelectedElement> MakeSelectionAllPrimitivesInBody(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const int32 InBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076121)

<a id="sym-1076189"></a>

## MakeSelectionAllPrimitivesInBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 72 · prototype

```
TArray<FPhysicsAssetEditorSelectedElement> MakeSelectionAllPrimitivesInBody(TObjectPtr<UPhysicsAsset> InPhysicsAsset,const TArray<int32> InBodyIndexCollection)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076122)

<a id="sym-1076190"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 81 · prototype

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076135)

<a id="sym-1076191"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 82 · prototype

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const UPhysicsAssetEditorSelection * const InParentSelection)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076136)

<a id="sym-1076192"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 83 · prototype

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const UPhysicsAssetEditorSelection * const InParentSelection,const uint32 InElementTypeFlags)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076137)

<a id="sym-1076193"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 84 · prototype

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const UPhysicsAssetEditorSelection * const InParentSelection,const uint32 InElementTypeFlags,const uint32 InElementIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076138)

<a id="sym-1076194"></a>

## FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 85 · prototype

```
FPhysicsAssetEditorSelectionIterator::FPhysicsAssetEditorSelectionIterator(const FPhysicsAssetEditorSelectionIterator & Other)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076139)

<a id="sym-1076195"></a>

## FPhysicsAssetEditorSelectionIterator::IsValid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 87 · prototype

```
bool FPhysicsAssetEditorSelectionIterator::IsValid() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076148)

<a id="sym-1076196"></a>

## FPhysicsAssetEditorSelectionIterator::operator bool

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 88 · prototype

```
FPhysicsAssetEditorSelectionIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076140)

<a id="sym-1076197"></a>

## FPhysicsAssetEditorSelectionIterator::operator *

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 90 · prototype

```
const Element & FPhysicsAssetEditorSelectionIterator::operator *()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076198"></a>

## FPhysicsAssetEditorSelectionIterator::operator ->

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 91 · prototype

```
const Element * FPhysicsAssetEditorSelectionIterator::operator ->()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076199"></a>

## FPhysicsAssetEditorSelectionIterator::operator ++

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 93 · prototype

```
void FPhysicsAssetEditorSelectionIterator::operator ++()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076150)

<a id="sym-1076200"></a>

## FPhysicsAssetEditorSelectionIterator::operator --

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 94 · prototype

```
void FPhysicsAssetEditorSelectionIterator::operator --()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076151)

<a id="sym-1076201"></a>

## FPhysicsAssetEditorSelectionIterator::operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 95 · prototype

```
bool FPhysicsAssetEditorSelectionIterator::operator ==(const FPhysicsAssetEditorSelectionIterator & Other) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076152)

<a id="sym-1076202"></a>

## FPhysicsAssetEditorSelectionIterator::GetElementTypeFlags

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 97 · prototype

```
uint32 FPhysicsAssetEditorSelectionIterator::GetElementTypeFlags() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076141)

<a id="sym-1076203"></a>

## FPhysicsAssetEditorSelectionIterator::GetIndexIntoFilteredSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 98 · prototype

```
uint32 FPhysicsAssetEditorSelectionIterator::GetIndexIntoFilteredSelection() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076142)

<a id="sym-1076204"></a>

## FPhysicsAssetEditorSelectionIterator::GetIndexIntoParentSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 99 · prototype

```
uint32 FPhysicsAssetEditorSelectionIterator::GetIndexIntoParentSelection() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076143)

<a id="sym-1076205"></a>

## FPhysicsAssetEditorSelectionIterator::GetParentSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 100 · prototype

```
const UPhysicsAssetEditorSelection * const FPhysicsAssetEditorSelectionIterator::GetParentSelection() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076144)

<a id="sym-1076206"></a>

## FPhysicsAssetEditorSelectionIterator::StepIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 103 · prototype

```
void FPhysicsAssetEditorSelectionIterator::StepIndex(const bool bReverseDirection)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076145)

<a id="sym-1076207"></a>

## FPhysicsAssetEditorSelectionIterator::GetElement

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 105 · prototype

```
const Element & FPhysicsAssetEditorSelectionIterator::GetElement()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 420](symbols-1077.md#sym-1076146)

<a id="sym-1076208"></a>

## TPhysicsAssetEditorUniqueIterator::TPhysicsAssetEditorUniqueIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 122 · prototype

```
TPhysicsAssetEditorUniqueIterator::TPhysicsAssetEditorUniqueIterator(Iterator InIterator)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076245)

<a id="sym-1076209"></a>

## TPhysicsAssetEditorUniqueIterator::IsValid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 124 · prototype

```
bool TPhysicsAssetEditorUniqueIterator::IsValid() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076246)

<a id="sym-1076210"></a>

## TPhysicsAssetEditorUniqueIterator::operator bool

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 125 · prototype

```
TPhysicsAssetEditorUniqueIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076247)

<a id="sym-1076211"></a>

## TPhysicsAssetEditorUniqueIterator::operator *

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 126 · prototype

```
const Element & TPhysicsAssetEditorUniqueIterator::operator *()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076212"></a>

## TPhysicsAssetEditorUniqueIterator::operator ->

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 127 · prototype

```
const Element * TPhysicsAssetEditorUniqueIterator::operator ->()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076213"></a>

## TPhysicsAssetEditorUniqueIterator::operator ++

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 129 · prototype

```
void TPhysicsAssetEditorUniqueIterator::operator ++()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076250)

<a id="sym-1076214"></a>

## TPhysicsAssetEditorUniqueIterator::operator --

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 130 · prototype

```
void TPhysicsAssetEditorUniqueIterator::operator --()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076252)

<a id="sym-1076215"></a>

## TPhysicsAssetEditorUniqueIterator::operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 131 · prototype

```
bool TPhysicsAssetEditorUniqueIterator::operator ==(const ThisType & Other) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076253)

<a id="sym-1076216"></a>

## TPhysicsAssetEditorSelectionRange::TPhysicsAssetEditorSelectionRange

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 145 · prototype

```
TPhysicsAssetEditorSelectionRange::TPhysicsAssetEditorSelectionRange(Iterator InBegin,Iterator InEnd)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076254)

<a id="sym-1076217"></a>

## TPhysicsAssetEditorSelectionRange::CreateConstIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 147 · prototype

```
Iterator TPhysicsAssetEditorSelectionRange::CreateConstIterator()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076255)

<a id="sym-1076218"></a>

## TPhysicsAssetEditorSelectionRange::begin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 149 · prototype

```
Iterator TPhysicsAssetEditorSelectionRange::begin() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076256)

<a id="sym-1076219"></a>

## TPhysicsAssetEditorSelectionRange::end

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 150 · prototype

```
Iterator TPhysicsAssetEditorSelectionRange::end() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076257)

<a id="sym-1076220"></a>

## TPhysicsAssetEditorSelectionRange::IsValid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 152 · prototype

```
bool TPhysicsAssetEditorSelectionRange::IsValid() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076258)

<a id="sym-1076221"></a>

## TPhysicsAssetEditorSelectionRange::operator bool

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 153 · prototype

```
TPhysicsAssetEditorSelectionRange::operator bool() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076259)

<a id="sym-1076222"></a>

## TPhysicsAssetEditorSelectionRange::IsEmpty

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 154 · prototype

```
bool TPhysicsAssetEditorSelectionRange::IsEmpty() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076260)

<a id="sym-1076223"></a>

## TPhysicsAssetEditorSelectionRange::Num

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 155 · prototype

```
int32 TPhysicsAssetEditorSelectionRange::Num() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076261)

<a id="sym-1076224"></a>

## TPhysicsAssetEditorSelectionRange::ToArray

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 156 · prototype

```
TArray<Element> TPhysicsAssetEditorSelectionRange::ToArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076225"></a>

## TPhysicsAssetEditorSelectionRange::At

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 157 · prototype

```
const Element & TPhysicsAssetEditorSelectionRange::At(const int32 InIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076226"></a>

## UPhysicsAssetEditorSelection::SelectedElements

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 180 · prototype

```
const Selection & UPhysicsAssetEditorSelection::SelectedElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076227"></a>

## UPhysicsAssetEditorSelection::GetSelectedAt

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 181 · prototype

```
const Element & UPhysicsAssetEditorSelection::GetSelectedAt(const int32 InElementIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076228"></a>

## UPhysicsAssetEditorSelection::GetSelectedAtValidIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 182 · prototype

```
const Element * UPhysicsAssetEditorSelection::GetSelectedAtValidIndex(const int32 InElementIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076229"></a>

## UPhysicsAssetEditorSelection::IsValidIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 183 · prototype

```
bool UPhysicsAssetEditorSelection::IsValidIndex(const int32 InElementIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076156)

<a id="sym-1076230"></a>

## UPhysicsAssetEditorSelection::ContainsType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 184 · prototype

```
bool UPhysicsAssetEditorSelection::ContainsType(const uint32 InElementTypeFlags) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076157)

<a id="sym-1076231"></a>

## UPhysicsAssetEditorSelection::Num

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 185 · function

```
int32 UPhysicsAssetEditorSelection::Num() const
```

Возвращает результат SelectedElementCollection.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает SelectedElementCollection.Num()
```

<a id="sym-1076232"></a>

## UPhysicsAssetEditorSelection::NumOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 186 · prototype

```
int32 UPhysicsAssetEditorSelection::NumOfType(const uint32 InElementTypeFlags) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076166)

<a id="sym-1076233"></a>

## UPhysicsAssetEditorSelection::ClearSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 188 · prototype

```
void UPhysicsAssetEditorSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076163)

<a id="sym-1076234"></a>

## UPhysicsAssetEditorSelection::ClearSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 189 · prototype

```
void UPhysicsAssetEditorSelection::ClearSelection(const uint32 InElementTypeFlags)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076164)

<a id="sym-1076235"></a>

## UPhysicsAssetEditorSelection::ClearSelectionWithoutTransaction

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 190 · prototype

```
void UPhysicsAssetEditorSelection::ClearSelectionWithoutTransaction(const uint32 InElementTypeFlags)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076165)

<a id="sym-1076236"></a>

## UPhysicsAssetEditorSelection::SelectedElementsOfTypeIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 192 · function

```
Iterator UPhysicsAssetEditorSelection::SelectedElementsOfTypeIterator(const uint32 InElementTypeFlags) const
```

Возвращает результат Iterator с аргументами this, InElementTypeFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает Iterator(this, InElementTypeFlags)
```

<a id="sym-1076237"></a>

## UPhysicsAssetEditorSelection::SelectedElementsOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 193 · prototype

```
FilterRange UPhysicsAssetEditorSelection::SelectedElementsOfType(const uint32 InElementTypeFlags) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076158)

<a id="sym-1076238"></a>

## UPhysicsAssetEditorSelection::UniqueSelectedElementsOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 194 · prototype

```
UniqueRange UPhysicsAssetEditorSelection::UniqueSelectedElementsOfType(const uint32 InElementTypeFlags) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076159)

<a id="sym-1076239"></a>

## UPhysicsAssetEditorSelection::ModifySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 196 · prototype

```
bool UPhysicsAssetEditorSelection::ModifySelected(const TArray<Element> & InSelectedElements,const bool bSelected)
```

Реализация для этой записи пока не установлена.

<a id="sym-1076240"></a>

## UPhysicsAssetEditorSelection::SetSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 197 · prototype

```
bool UPhysicsAssetEditorSelection::SetSelected(const TArray<Element> & InSelectedElements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1076241"></a>

## UPhysicsAssetEditorSelection::GetNextSelectedOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 199 · prototype

```
const Element * UPhysicsAssetEditorSelection::GetNextSelectedOfType(const int32 InElementIndex,const uint32 InElementTypeFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076242"></a>

## UPhysicsAssetEditorSelection::GetLastSelectedOfType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 200 · prototype

```
const Element * UPhysicsAssetEditorSelection::GetLastSelectedOfType(const uint32 InElementTypeFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076243"></a>

## UPhysicsAssetEditorSelection::ClearSelectionInternal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 204 · prototype

```
void UPhysicsAssetEditorSelection::ClearSelectionInternal()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076169)

<a id="sym-1076244"></a>

## UPhysicsAssetEditorSelection::ClearSelectionInternal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 205 · prototype

```
void UPhysicsAssetEditorSelection::ClearSelectionInternal(const uint32 InElementTypeFlags,const bool bShouldCreateTransaction)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076170)

<a id="sym-1076245"></a>

## TPhysicsAssetEditorUniqueIterator::TPhysicsAssetEditorUniqueIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 213 · function

```
TPhysicsAssetEditorUniqueIterator::TPhysicsAssetEditorUniqueIterator(Iterator InIterator)
```

AST · строки 213–215

```
214 Инициализирует — : ManagedIterator(InIterator)
215 Пустое тело функции.
```

<a id="sym-1076246"></a>

## TPhysicsAssetEditorUniqueIterator::IsValid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 217 · function

```
bool TPhysicsAssetEditorUniqueIterator::IsValid() const
```

Возвращает результат ManagedIterator.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает ManagedIterator.IsValid()
```

<a id="sym-1076247"></a>

## TPhysicsAssetEditorUniqueIterator::operator bool

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 222 · function

```
TPhysicsAssetEditorUniqueIterator::operator bool() const
```

Возвращает результат ManagedIterator.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 222–225

```
224 Возвращает ManagedIterator.IsValid()
```

<a id="sym-1076248"></a>

## TPhysicsAssetEditorUniqueIterator::operator *

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 227 · function

```
const typename TPhysicsAssetEditorUniqueIterator<IteratorType>::Element & TPhysicsAssetEditorUniqueIterator::operator *()
```

Границы Ctags с фрагментами · строки 227–230

```
229 Возвращает ManagedIterator.operator*()
```

<a id="sym-1076249"></a>

## TPhysicsAssetEditorUniqueIterator::operator ->

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 232 · function

```
const typename TPhysicsAssetEditorUniqueIterator<IteratorType>::Element * TPhysicsAssetEditorUniqueIterator::operator ->()
```

AST с фрагментами · строки 232–235

```
234 Возвращает ManagedIterator.operator->()
```

<a id="sym-1076250"></a>

## TPhysicsAssetEditorUniqueIterator::operator ++

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 237 · function

```
void TPhysicsAssetEditorUniqueIterator::operator ++()
```

AST · строки 237–245

```
239 Вызывает EncounteredIndexIntoParentSelection.Add(ManagedIterator.GetIndexIntoParentSelection())
241 Цикл с условием — while (IsValid() && EncounteredIndexIntoParentSelection.ContainsByPredicate([this](const int32& Element) { return ManagedIterator.GetParentSelection()->GetSelectedAt(Element).Index == ManagedIterator->Index; }))
243   Операция — ++ManagedIterator
```

<a id="sym-1076251"></a>

## TPhysicsAssetEditorUniqueIterator::operator ++::__anonb19f98e40102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 241 · function

```
TPhysicsAssetEditorUniqueIterator::operator ++::__anonb19f98e40102(const int32& Element)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Возвращает ManagedIterator.GetParentSelection()->GetSelectedAt(Element).Index == ManagedIterator->Index
```

<a id="sym-1076252"></a>

## TPhysicsAssetEditorUniqueIterator::operator --

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 247 · function

```
void TPhysicsAssetEditorUniqueIterator::operator --()
```

AST · строки 247–259

```
249 Если (!EncounteredIndexIntoParentSelection.IsEmpty())
252   Цикл с условием — while (ManagedIterator.GetIndexIntoParentSelection() > EncounteredIndexIntoParentSelection.Last())
254     Операция — --ManagedIterator
257   Вызывает EncounteredIndexIntoParentSelection.Pop()
```

<a id="sym-1076253"></a>

## TPhysicsAssetEditorUniqueIterator::operator ==

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 261 · function

```
bool TPhysicsAssetEditorUniqueIterator::operator ==(const ThisType & Other) const
```

AST · строки 261–265

```
263 Возвращает (ManagedIterator == Other.ManagedIterator) && (EncounteredIndexIntoParentSelection == Other.EncounteredIndexIntoParentSelection)
```

<a id="sym-1076254"></a>

## TPhysicsAssetEditorSelectionRange::TPhysicsAssetEditorSelectionRange

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 270 · function

```
TPhysicsAssetEditorSelectionRange::TPhysicsAssetEditorSelectionRange(Iterator InBegin,Iterator InEnd)
```

AST · строки 270–273

```
271 Инициализирует — : IteratorBegin(InBegin) , IteratorEnd(InEnd)
273 Пустое тело функции.
```

<a id="sym-1076255"></a>

## TPhysicsAssetEditorSelectionRange::CreateConstIterator

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 275 · function

```
TPhysicsAssetEditorSelectionRange<IteratorType>::Iterator TPhysicsAssetEditorSelectionRange::CreateConstIterator()
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает begin()
```

<a id="sym-1076256"></a>

## TPhysicsAssetEditorSelectionRange::begin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 280 · function

```
TPhysicsAssetEditorSelectionRange<IteratorType>::Iterator TPhysicsAssetEditorSelectionRange::begin() const
```

AST · строки 280–283

```
282 Возвращает IteratorBegin
```

<a id="sym-1076257"></a>

## TPhysicsAssetEditorSelectionRange::end

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 285 · function

```
TPhysicsAssetEditorSelectionRange<IteratorType>::Iterator TPhysicsAssetEditorSelectionRange::end() const
```

AST · строки 285–288

```
287 Возвращает IteratorEnd
```

<a id="sym-1076258"></a>

## TPhysicsAssetEditorSelectionRange::IsValid

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 290 · function

```
bool TPhysicsAssetEditorSelectionRange::IsValid() const
```

AST · строки 290–293

```
292 Возвращает begin() != end()
```

<a id="sym-1076259"></a>

## TPhysicsAssetEditorSelectionRange::operator bool

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 295 · function

```
TPhysicsAssetEditorSelectionRange::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–298

```
297 Возвращает IsValid()
```

<a id="sym-1076260"></a>

## TPhysicsAssetEditorSelectionRange::IsEmpty

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 300 · function

```
bool TPhysicsAssetEditorSelectionRange::IsEmpty() const
```

AST · строки 300–303

```
302 Возвращает !IsValid()
```

<a id="sym-1076261"></a>

## TPhysicsAssetEditorSelectionRange::Num

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 305 · function

```
int32 TPhysicsAssetEditorSelectionRange::Num() const
```

AST · строки 305–310

```
307 Объявляет — int32 Count = 0;
308 Цикл — for (Iterator Itr = begin(); Itr != end(); ++Itr, ++Count)
308   Операция — ;
309 Возвращает Count
```

<a id="sym-1076262"></a>

## TPhysicsAssetEditorSelectionRange::ToArray

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 312 · function

```
TArray<typename TPhysicsAssetEditorSelectionRange<IteratorType>::Element> TPhysicsAssetEditorSelectionRange::ToArray()
```

AST · строки 312–317

```
314 Объявляет — TArray<Element> Array;
315 Вызывает Algo::Copy(*this, Array)
316 Возвращает Array
```

<a id="sym-1076263"></a>

## TPhysicsAssetEditorSelectionRange::At

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSelection.h, строка 319 · function

```
const typename TPhysicsAssetEditorSelectionRange<IteratorType>::Element & TPhysicsAssetEditorSelectionRange::At(const int32 InIndex) const
```

Границы Ctags · строки 319–324

```
321 Объявляет — Iterator Itr = begin();
322 Цикл — for (int32 i = 0; i < InIndex; ++i, ++Itr)
322   Операция — ;
323 Возвращает *Itr
```

<a id="sym-1076264"></a>

## FindCoMAxisEditorBodyFlag

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 71 · function

```
int32 FindCoMAxisEditorBodyFlag(const EAxis::Type InAxis)
```

AST · строки 71–74

```
73 Возвращает int32(1) << (InAxis - EAxis::X)
```

<a id="sym-1076265"></a>

## __anona509a2aa0111::SetSelectedBodiesPrimitivesHelper

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 79 · function

```
void __anona509a2aa0111::SetSelectedBodiesPrimitivesHelper(const int32 BodyIndex,const TArray<TShapeElem> & ShapeElems,TArray<FPhysicsAssetEditorSharedData::FSelection> & SelectedElems,const TFunction<bool (const TArray<FPhysicsAssetEditorSharedData::FSelection> &,const int32 BodyIndex,const FKShapeElem &)> & Predicate)
```

AST · строки 79–89

```
81 Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < ShapeElems.Num(); ++PrimitiveIndex)
83   Объявляет — const TShapeElem& ShapeElem = ShapeElems[PrimitiveIndex];
84   Если (Predicate(SelectedElems, BodyIndex, ShapeElem))
86     Вызывает SelectedElems.Add(MakePrimitiveSelection(BodyIndex, ShapeElem.GetShapeType(), PrimitiveIndex))
```

<a id="sym-1076266"></a>

## CreateBodyPrimitivesSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 92 · function

```
TArray<FPhysicsAssetEditorSharedData::FSelection> CreateBodyPrimitivesSelection(TObjectPtr<UPhysicsAsset> PhysicsAsset,const TArray<int32> & BodiesIndices,const TFunction<bool (const TArray<FPhysicsAssetEditorSharedData::FSelection> &,const int32 BodyIndex,const FKShapeElem &)> & Predicate)
```

AST · строки 92–113

```
94 Объявляет — TArray<FPhysicsAssetEditorSharedData::FSelection> NewSelection;
95 Перебор — for (const int32 BodyIndex : BodiesIndices)
97   Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
98   Вызывает check(BodySetup)
100   Объявляет — const FKAggregateGeom& AggGeom = BodySetup->AggGeom;
101   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.SphereElems, NewSelection, Predicate)
102   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.BoxElems, NewSelection, Predicate)
103   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.SphylElems, NewSelection, Predicate)
104   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.ConvexElems, NewSelection, Predicate)
105   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.TaperedCapsuleElems, NewSelection, Predicate)
106   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.LevelSetElems, NewSelection, Predicate)
107   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.SkinnedLevelSetElems, NewSelection, Predicate)
108   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.MLLevelSetElems, NewSelection, Predicate)
109   Вызывает SetSelectedBodiesPrimitivesHelper(BodyIndex, AggGeom.SkinnedTriangleMeshElems, NewSelection, Predicate)
112 Возвращает NewSelection
```

<a id="sym-1076267"></a>

## ForEachUniquePair

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 117 · function

```
void ForEachUniquePair(CollectionType && Collection,const FunctionObjectType & FunctionObject)
```

AST · строки 117–132

```
119 Операция — using IteratorType = typename std::remove_reference<CollectionType>::type::TConstIterator;
121 Цикл — for (IteratorType OuterItr = Collection.CreateConstIterator(); OuterItr; ++OuterItr)
123   Объявляет — IteratorType InnerItr = OuterItr;
125   Операция — ++InnerItr
127   Цикл — for (; InnerItr; ++InnerItr)
129     Вызывает FunctionObject(*OuterItr, *InnerItr)
```

<a id="sym-1076268"></a>

## SelectionContainsIndex

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 135 · function

```
bool SelectionContainsIndex(CollectionType && Collection,const int32 InIndex)
```

AST · строки 135–142

```
137 Возвращает Algo::FindByPredicate(Collection, [InIndex](const FPhysicsAssetEditorSharedData::FSelection& InSelection) // Predicate returns true if the index is already in the selection. { return InSelection.Index == InIndex; } ) != nullptr
```

<a id="sym-1076269"></a>

## SelectionContainsIndex::__anona509a2aa0202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 138 · function

```
SelectionContainsIndex::__anona509a2aa0202(const FPhysicsAssetEditorSharedData::FSelection& InSelection)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [InIndex]
139 Возвращает InSelection.Index == InIndex
```

<a id="sym-1076270"></a>

## ConvertPrimitiveToImplicitObject

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 144 · function

```
Chaos::TSphere<Chaos::FReal,3> ConvertPrimitiveToImplicitObject(const FKSphereElem & Elem)
```

AST · строки 144–147

```
146 Возвращает Chaos::TSphere<Chaos::FReal, 3>(FVector::Zero(), Elem.Radius)
```

<a id="sym-1076271"></a>

## ConvertPrimitiveToImplicitObject

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 149 · function

```
Chaos::FCapsule ConvertPrimitiveToImplicitObject(const FKSphylElem & Elem)
```

AST · строки 149–156

```
154 Объявляет — const FVector HalfAxis = FVector::ZAxisVector * Elem.Length * 0.5f;
155 Возвращает Chaos::FCapsule(-HalfAxis, HalfAxis, Elem.Radius)
```

<a id="sym-1076272"></a>

## ConvertPrimitiveToImplicitObject

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 158 · function

```
Chaos::TBox<Chaos::FReal,3> ConvertPrimitiveToImplicitObject(const FKBoxElem & Elem)
```

AST · строки 158–162

```
160 Объявляет — const FVector HalfExtents = FVector(Elem.X, Elem.Y, Elem.Z) * 0.5f;
161 Возвращает Chaos::TBox<Chaos::FReal, 3>(-HalfExtents, HalfExtents)
```

<a id="sym-1076273"></a>

## DoPrimitivesOverlap

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 165 · function

```
bool DoPrimitivesOverlap(const PrimitiveAType & PrimitiveA,const Chaos::FRigidTransform3 & BoneTMA,const PrimitiveBType & PrimitiveB,const Chaos::FRigidTransform3 & BoneTMB)
```

AST · строки 165–179

```
167 Объявляет — auto ImplicitObjectA = ConvertPrimitiveToImplicitObject(PrimitiveA);
168 Объявляет — auto ImplicitObjectB = ConvertPrimitiveToImplicitObject(PrimitiveB);
170 Объявляет — const FTransform PrimitiveTMA = PrimitiveA.GetTransform() * BoneTMA;
171 Объявляет — const FTransform PrimitiveTMB = PrimitiveB.GetTransform() * BoneTMB;
173 Возвращает Chaos::Utilities::CastHelper(ImplicitObjectA, PrimitiveTMA, [ImplicitObjectB, PrimitiveTMB](const auto& Downcast, const auto& FullGeomTransform) { return Chaos::OverlapQuery(ImplicitObjectB, PrimitiveTMB, Downcast, FullGeomTransform, /*Thickness=*/0); })
```

<a id="sym-1076274"></a>

## DoPrimitivesOverlap::__anona509a2aa0302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 174 · function

```
DoPrimitivesOverlap::__anona509a2aa0302(const auto& Downcast, const auto& FullGeomTransform)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [ImplicitObjectB, PrimitiveTMB]
175 Возвращает Chaos::OverlapQuery(ImplicitObjectB, PrimitiveTMB, Downcast, FullGeomTransform, /*Thickness=*/0)
```

<a id="sym-1076275"></a>

## ForEachRBANPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 182 · function

```
void ForEachRBANPrimitive(FKAggregateGeom & AggregateGeometry,OperationType & Operation)
```

AST · строки 182–200

```
184 Перебор — for (FKSphereElem& Elem : AggregateGeometry.SphereElems)
186   Вызывает Operation(Elem)
189 Перебор — for (FKBoxElem& Elem : AggregateGeometry.BoxElems)
191   Вызывает Operation(Elem)
194 Перебор — for (FKSphylElem& Elem : AggregateGeometry.SphylElems)
196   Вызывает Operation(Elem)
```

<a id="sym-1076276"></a>

## DoBodiesOverlap

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 203 · function

```
bool DoBodiesOverlap(TObjectPtr<USkeletalBodySetup> BodyA,TObjectPtr<USkeletalBodySetup> BodyB,TObjectPtr<UPhysicsAsset> PhysicsAsset,TObjectPtr<UPhysicsAssetEditorSkeletalMeshComponent> EditorSkelComp)
```

AST · строки 203–236

```
205 Объявляет — bool bIsOverlapping = false;
207 Если (EditorSkelComp)
209   Если (const USkeletalMesh* const EditorSkelMesh = PhysicsAsset->GetPreviewMesh())
213     Объявляет — const FName BoneNameA = BodyA->BoneName;
214     Объявляет — const int32 BoneIndexA = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(BoneNameA);
215     Объявляет — const Chaos::FRigidTransform3 BoneTMA(EditorSkelComp->GetBoneTransform(BoneIndexA).ToMatrixWithScale());
217     Объявляет — const FName BoneNameB = BodyB->BoneName;
218     Объявляет — const int32 BoneIndexB = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(BoneNameB);
219     Объявляет — const Chaos::FRigidTransform3 BoneTMB(EditorSkelComp->GetBoneTransform(BoneIndexB).ToMatrixWithScale());
221     Объявляет — auto PrimativeOverlapOuter = [&BoneTMA, &BodyB, &BoneTMB, &bIsOverlapping](const auto PrimitiveA) { auto PrimativeOverlapInner = [&PrimitiveA, &BoneTMA, &BoneTMB, &bIsOverlapping](const auto PrimitiveB) { bIsOverlapping |= DoPrimitivesOverlap(PrimitiveA, BoneTMA, PrimitiveB, BoneTMB); }; ForEachRBANPrimitive(BodyB->AggGeom, PrimativeOverlapInner); // For each geometry object in Body B };
231     Вызывает ForEachRBANPrimitive(BodyA->AggGeom, PrimativeOverlapOuter)
235 Возвращает bIsOverlapping
```

<a id="sym-1076277"></a>

## DoBodiesOverlap::__anona509a2aa0402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 222 · function

```
DoBodiesOverlap::__anona509a2aa0402(const auto PrimitiveA)
```

Лямбда AST · строки 222–229

```
221 Захват лямбды — [&BoneTMA, &BodyB, &BoneTMB, &bIsOverlapping]
223 Объявляет — auto PrimativeOverlapInner = [&PrimitiveA, &BoneTMA, &BoneTMB, &bIsOverlapping](const auto PrimitiveB) { bIsOverlapping |= DoPrimitivesOverlap(PrimitiveA, BoneTMA, PrimitiveB, BoneTMB); };
228 Вызывает ForEachRBANPrimitive(BodyB->AggGeom, PrimativeOverlapInner)
```

<a id="sym-1076278"></a>

## DoBodiesOverlap::__anona509a2aa0402::__anona509a2aa0502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 224 · function

```
DoBodiesOverlap::__anona509a2aa0402::__anona509a2aa0502(const auto PrimitiveB)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&PrimitiveA, &BoneTMA, &BoneTMB, &bIsOverlapping]
225 Обновляет bIsOverlapping операцией |= с DoPrimitivesOverlap(PrimitiveA, BoneTMA, PrimitiveB, BoneTMB)
```

<a id="sym-1076279"></a>

## IsBodyPairCollisionEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 238 · function

```
bool IsBodyPairCollisionEnabled(TObjectPtr<UPhysicsAsset> PhysicsAsset,const int32 BodyAIndex,const int32 BodyBIndex)
```

AST · строки 238–241

```
240 Возвращает !PhysicsAsset->CollisionDisableTable.Find(FRigidBodyIndexPair(BodyAIndex, BodyBIndex))
```

<a id="sym-1076280"></a>

## FScopedBulkSelection::FScopedBulkSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 245 · function

```
FScopedBulkSelection::FScopedBulkSelection(TSharedPtr<FPhysicsAssetEditorSharedData> InSharedData)
```

AST · строки 245–249

```
246 Инициализирует — : SharedData(InSharedData)
248 Записывает в SharedData->bSuspendSelectionBroadcast значение true
```

<a id="sym-1076281"></a>

## FScopedBulkSelection::~FScopedBulkSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 251 · function

```
FScopedBulkSelection::~FScopedBulkSelection()
```

AST · строки 251–255

```
253 Записывает в SharedData->bSuspendSelectionBroadcast значение false
254 Вызывает SharedData->BroadcastSelectionChanged()
```

<a id="sym-1076282"></a>

## FPhysicsAssetEditorSharedData::FPhysicsAssetEditorSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 259 · function

```
FPhysicsAssetEditorSharedData::FPhysicsAssetEditorSharedData()
```

AST · строки 259–287

```
260 Инициализирует — : COMRenderColor(255,255,100) , bSuspendSelectionBroadcast(false) , InsideSelChange(0)
264 Записывает в bRunningSimulation значение false
265 Записывает в bNoGravitySimulation значение false
267 Записывает в bManipulating значение false
269 Записывает в LastClickPos значение FIntPoint::ZeroValue
270 Записывает в LastClickOrigin значение FVector::ZeroVector
271 Записывает в LastClickDirection значение FVector::UpVector
272 Записывает в LastClickHitPos значение FVector::ZeroVector
273 Записывает в LastClickHitNormal значение FVector::UpVector
274 Записывает в bLastClickHit значение false
277 Записывает в MouseHandle значение NewObject<UPhysicsAssetEditorPhysicsHandleComponent>()
280 Записывает в EditorOptions значение NewObject<UPhysicsAssetEditorOptions>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UPhysicsAssetEditorOptions::StaticClass(), FName(TEXT("EditorOptions"))), RF_Transactional)
281 Вызывает check(EditorOptions)
282 Вызывает EditorOptions->LoadConfig()
285 Записывает в SelectedObjects значение NewObject<UPhysicsAssetEditorSelection>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UPhysicsAssetEditorSelection::StaticClass(), FName(TEXT("PhysicsAssetEditorSelectedObjects"))), RF_Transactional)
286 Вызывает check(SelectedObjects)
```

<a id="sym-1076283"></a>

## FPhysicsAssetEditorSharedData::~FPhysicsAssetEditorSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 289 · function

```
FPhysicsAssetEditorSharedData::~FPhysicsAssetEditorSharedData()
```

AST · строки 289–292

```
290 Пустое тело функции.
```

<a id="sym-1076284"></a>

## FPhysicsAssetEditorSharedData::Initialize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 294 · function

```
void FPhysicsAssetEditorSharedData::Initialize(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

AST · строки 294–387

```
296 Записывает в PreviewScene значение InPreviewScene
298 Записывает в EditorSkelComp значение nullptr
299 Записывает в PhysicalAnimationComponent значение nullptr
300 Объявляет — FSoftObjectPath PreviewMeshStringRef = PhysicsAsset->PreviewSkeletalMesh.ToSoftObjectPath();
304 Объявляет — bool bFoundEmptyShape = false;
305 Цикл — for (int32 i = 0; i <PhysicsAsset->SkeletalBodySetups.Num(); ++i)
307   Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[i];
308   Если (BodySetup && BodySetup->AggGeom.GetElementCount() == 0)
310     Объявляет — FKBoxElem BoxElem;
311     Вызывает BoxElem.SetTransform(FTransform::Identity)
312     Записывает в BoxElem.X значение 15.f
313     Записывает в BoxElem.Y значение 15.f
314     Записывает в BoxElem.Z значение 15.f
315     Вызывает BodySetup->AggGeom.BoxElems.Add(BoxElem)
316     Вызывает check(BodySetup->AggGeom.BoxElems.Num() == 1)
318     Записывает в bFoundEmptyShape значение true
323 Если (bFoundEmptyShape)
325   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "EmptyBodyFound", "Bodies was found with no primitives!\nThey have been reset to have a box."))
328 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
330 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
331 Если (EditorSkelMesh)
333   Вызывает MeshUtilities.CalcBoneVertInfos(EditorSkelMesh, DominantWeightBoneInfos, true)
334   Вызывает MeshUtilities.CalcBoneVertInfos(EditorSkelMesh, AnyWeightBoneInfos, false)
337   Вызывает PhysicsAsset->UpdateBoundsBodiesArray()
341   Объявляет — TArray<int32> MissingBodyIndices;
342   Объявляет — FString BoneNames;
343   Цикл — for (int32 i = 0; i <PhysicsAsset->SkeletalBodySetups.Num(); ++i)
345     Если (!ensure(PhysicsAsset->SkeletalBodySetups[i]))
347       Переходит к следующей итерации — continue;
349     Объявляет — FName BoneName = PhysicsAsset->SkeletalBodySetups[i]->BoneName;
350     Объявляет — int32 BoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(BoneName);
351     Если (BoneIndex == INDEX_NONE)
353       Вызывает MissingBodyIndices.Add( i )
354       Обновляет BoneNames операцией += с FString::Printf(TEXT("\t%s\n"), *BoneName.ToString())
358   Объявляет — const FText MissingBodyMsg = FText::Format( LOCTEXT( "MissingBones", "The following Bodies are in the PhysicsAsset, but have no corresponding bones in the SkeletalMesh.\nClick OK to delete them, or Cancel to ignore.\n\n{0}" ), FText::FromString( BoneNames ) );
360   Если ( MissingBodyIndices.Num() )
362     Если ( FMessageDialog::Open( EAppMsgType::OkCancel, MissingBodyMsg ) == EAppReturnType::Ok )
366       Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DeleteUnusedPhysicsBodies", "Delete Physics Bodies With No Bones" ) );
367       Вызывает PhysicsAsset->SetFlags(RF_Transactional)
368       Вызывает PhysicsAsset->Modify()
371       Цикл — for ( int32 i = MissingBodyIndices.Num() - 1; i >= 0; --i )
373         Вызывает DeleteBody( MissingBodyIndices[i], false )
379 Вызывает PhysicsAsset->EditorBodyFlags.SetNum(PhysicsAsset->SkeletalBodySetups.Num(), EAllowShrinking::Yes)
382 Вызывает PhysicsAsset->SetFlags(RF_Transactional)
384 Вызывает ClearSelectedBody()
385 Вызывает ClearSelectedCoMs()
386 Вызывает ClearSelectedConstraints()
```

<a id="sym-1076285"></a>

## FPhysicsAssetEditorSharedData::BroadcastSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 389 · function

```
void FPhysicsAssetEditorSharedData::BroadcastSelectionChanged()
```

AST · строки 389–395

```
391 Если (!bSuspendSelectionBroadcast)
393   Вызывает SelectionChangedEvent.Broadcast(SelectedObjects->SelectedElements())
```

<a id="sym-1076286"></a>

## FPhysicsAssetEditorSharedData::BroadcastHierarchyChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 397 · function

```
void FPhysicsAssetEditorSharedData::BroadcastHierarchyChanged()
```

Передаёт управление HierarchyChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает HierarchyChangedEvent.Broadcast()
```

<a id="sym-1076287"></a>

## FPhysicsAssetEditorSharedData::BroadcastPreviewChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 402 · function

```
void FPhysicsAssetEditorSharedData::BroadcastPreviewChanged()
```

Передаёт управление PreviewChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает PreviewChangedEvent.Broadcast()
```

<a id="sym-1076288"></a>

## FPhysicsAssetEditorSharedData::CachePreviewMesh

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 407 · function

```
void FPhysicsAssetEditorSharedData::CachePreviewMesh()
```

AST · строки 407–437

```
409 Объявляет — USkeletalMesh* PreviewMesh = PhysicsAsset->PreviewSkeletalMesh.LoadSynchronous();
411 Если (PreviewMesh == nullptr)
416   Записывает в PreviewMesh значение (USkeletalMesh*)StaticLoadObject(USkeletalMesh::StaticClass(), NULL, TEXT("/Engine/EngineMeshes/SkeletalCube.SkeletalCube"), NULL, LOAD_None, NULL)
417   Вызывает check(PreviewMesh)
419   Записывает в PhysicsAsset->PreviewSkeletalMesh значение PreviewMesh
421   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("Error_PhysicsAssetHasNoSkelMesh", "Warning: Physics Asset has no skeletal mesh assigned.\nFor now, a simple default skeletal mesh ({0}) will be used.\nYou can fix this by opening the asset and choosing another skeletal mesh from the toolbar."), FText::FromString(PreviewMesh->GetFullName())))
425 Иначе
425   Если (PreviewMesh->GetSkeleton() == nullptr)
428     Записывает в PreviewMesh значение (USkeletalMesh*)StaticLoadObject(USkeletalMesh::StaticClass(), NULL, TEXT("/Engine/EngineMeshes/SkeletalCube.SkeletalCube"), NULL, LOAD_None, NULL)
429     Вызывает check(PreviewMesh)
431     Записывает в PhysicsAsset->PreviewSkeletalMesh значение PreviewMesh
433     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("Error_PhysicsAssetHasNoSkelMeshSkeleton", "Warning: Physics Asset has a skeletal mesh with no skeleton assigned.\nFor now, a simple default skeletal mesh ({0}) will be used.\nYou can fix this by opening the asset and choosing another skeletal mesh from the toolbar, or repairing the skeleton."), FText::FromString(PreviewMesh->GetFullName())))
```

<a id="sym-1076289"></a>

## FPhysicsAssetEditorSharedData::CopyConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 439 · function

```
void FPhysicsAssetEditorSharedData::CopyConstraintProperties(const UPhysicsConstraintTemplate * FromConstraintSetup,UPhysicsConstraintTemplate * ToConstraintSetup,bool bKeepOldRotation)
```

AST · строки 439–445

```
441 Вызывает ToConstraintSetup->Modify()
442 Объявляет — FConstraintInstance OldInstance = ToConstraintSetup->DefaultInstance;
443 Вызывает ToConstraintSetup->DefaultInstance.CopyConstraintPhysicalPropertiesFrom(&FromConstraintSetup->DefaultInstance, /*bKeepPosition=*/true, bKeepOldRotation)
444 Вызывает ToConstraintSetup->UpdateProfileInstance()
```

<a id="sym-1076290"></a>

## FPhysicsAssetEditorSharedData::CopyToClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 447 · function

```
void FPhysicsAssetEditorSharedData::CopyToClipboard(const FString & ObjectType,UObject * Object)
```

AST · строки 447–453

```
449 Объявляет — FSoftObjectPath PhysicsAssetPath(PhysicsAsset);
450 Объявляет — FSoftObjectPath ObjectAssetPath(Object);
451 Объявляет — FString ClipboardContent = FString::Format(TEXT("{0};{1};{2}"), { PhysicsAssetPath.ToString(), *ObjectType, ObjectAssetPath.ToString() });
452 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardContent)
```

<a id="sym-1076291"></a>

## FPhysicsAssetEditorSharedData::PasteFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 455 · function

```
bool FPhysicsAssetEditorSharedData::PasteFromClipboard(const FString & InObjectType,UPhysicsAsset * & OutAsset,UObject * & OutObject)
```

AST · строки 455–459

```
457 Объявляет — FString SourceObjectType;
458 Возвращает ParseClipboard(OutAsset, SourceObjectType, OutObject) && SourceObjectType == InObjectType
```

<a id="sym-1076292"></a>

## FPhysicsAssetEditorSharedData::ConditionalClearClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 461 · function

```
void FPhysicsAssetEditorSharedData::ConditionalClearClipboard(const FString & ObjectType,UObject * Object)
```

AST · строки 461–476

```
463 Объявляет — UPhysicsAsset* SourceAsset = nullptr;
464 Объявляет — FString SourceObjectType;
465 Объявляет — UObject* SourceObject = nullptr;
467 Если (ParseClipboard(SourceAsset, SourceObjectType, SourceObject))
470   Если (SourceAsset == PhysicsAsset && SourceObjectType == ObjectType && SourceObject == Object)
472     Объявляет — FString EmptyString;
473     Вызывает FPlatformApplicationMisc::ClipboardCopy(*EmptyString)
```

<a id="sym-1076293"></a>

## FPhysicsAssetEditorSharedData::ClipboardHasCompatibleData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 478 · function

```
bool FPhysicsAssetEditorSharedData::ClipboardHasCompatibleData()
```

AST · строки 478–484

```
480 Объявляет — UPhysicsAsset* DummyAsset = nullptr;
481 Объявляет — FString DummyObjectType;
482 Объявляет — UObject* DummyObject = nullptr;
483 Возвращает ParseClipboard(DummyAsset, DummyObjectType, DummyObject)
```

<a id="sym-1076294"></a>

## FPhysicsAssetEditorSharedData::ToggleShowCom

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 486 · function

```
void FPhysicsAssetEditorSharedData::ToggleShowCom()
```

AST · строки 486–489

```
488 Вызывает SetShowCom(!GetShowCom())
```

<a id="sym-1076295"></a>

## FPhysicsAssetEditorSharedData::SetShowCom

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 491 · function

```
void FPhysicsAssetEditorSharedData::SetShowCom(bool InValue)
```

AST · строки 491–497

```
493 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
495   Записывает в PhysicsAssetRenderSettings->CenterOfMassViewMode значение (InValue) ? EPhysicsAssetEditorCenterOfMassViewMode::All : EPhysicsAssetEditorCenterOfMassViewMode::None
```

<a id="sym-1076296"></a>

## FPhysicsAssetEditorSharedData::GetShowCom

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 499 · function

```
bool FPhysicsAssetEditorSharedData::GetShowCom() const
```

AST · строки 499–507

```
501 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
503   Возвращает PhysicsAssetRenderSettings->CenterOfMassViewMode == EPhysicsAssetEditorCenterOfMassViewMode::All
506 Возвращает false
```

<a id="sym-1076297"></a>

## FPhysicsAssetEditorSharedData::GetCOMRenderPosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 509 · function

```
FVector FPhysicsAssetEditorSharedData::GetCOMRenderPosition(const int32 BodyIndex) const
```

AST · строки 509–533

```
511 Если (IsManipulating())
513   Если (SelectionContainsIndex(SelectedCoMs(), BodyIndex))
515     Если (const FVector* const ManipulatedCoMPosition = FindManipulatedBodyCoMPosition(BodyIndex))
519       Возвращает *ManipulatedCoMPosition
524 Если (EditorSkelComp && EditorSkelComp->Bodies.IsValidIndex(BodyIndex))
526   Если (const FBodyInstance* const EditorBodyInstance = EditorSkelComp->Bodies[BodyIndex])
528     Возвращает EditorBodyInstance->GetCOMPosition()
532 Возвращает FVector::ZeroVector
```

<a id="sym-1076298"></a>

## FPhysicsAssetEditorSharedData::IsCoMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 535 · function

```
bool FPhysicsAssetEditorSharedData::IsCoMAxisFixedInComponentSpace(const int32 BodyIndex,const EAxis::Type InAxis) const
```

AST · строки 535–543

```
537 Если (PhysicsAsset && PhysicsAsset->EditorBodyFlags.IsValidIndex(BodyIndex))
539   Возвращает PhysicsAsset->EditorBodyFlags[BodyIndex] & FindCoMAxisEditorBodyFlag(InAxis)
542 Возвращает false
```

<a id="sym-1076299"></a>

## FPhysicsAssetEditorSharedData::SetCoMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 545 · function

```
void FPhysicsAssetEditorSharedData::SetCoMAxisFixedInComponentSpace(const int32 BodyIndex,const EAxis::Type InAxis,const bool bValue)
```

AST · строки 545–552

```
547 Если (PhysicsAsset && PhysicsAsset->EditorBodyFlags.IsValidIndex(BodyIndex))
549   Объявляет — int32& BodyFlags = PhysicsAsset->EditorBodyFlags[BodyIndex];
550   Записывает в BodyFlags значение (bValue) ? BodyFlags | FindCoMAxisEditorBodyFlag(InAxis) : BodyFlags & ~FindCoMAxisEditorBodyFlag(InAxis)
```

<a id="sym-1076300"></a>

## FPhysicsAssetEditorSharedData::CalculateCoMNudgeForWorldSpacePosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 554 · function

```
FVector FPhysicsAssetEditorSharedData::CalculateCoMNudgeForWorldSpacePosition(const int32 BodyIndex,const FVector & CoMPositionWorldSpace) const
```

AST · строки 554–570

```
556 Объявляет — FVector CalculatedCoMOffset = FVector::ZeroVector;
558 Если (EditorSkelComp && EditorSkelComp->Bodies.IsValidIndex(BodyIndex))
560   Если (FBodyInstance* const EditorBodyInstance = EditorSkelComp->Bodies[BodyIndex])
562     Объявляет — const int32 BoneIndex = EditorSkelComp->GetBoneIndex(PhysicsAsset->SkeletalBodySetups[BodyIndex]->BoneName);
563     Объявляет — const FTransform BoneTM = EditorSkelComp->GetBoneTransform(BoneIndex);
564     Объявляет — const FVector CoMWithoutNudge = EditorBodyInstance->GetMassSpaceLocal().GetTranslation() - EditorBodyInstance->COMNudge;
565     Записывает в CalculatedCoMOffset значение BoneTM.InverseTransformPosition(CoMPositionWorldSpace) - CoMWithoutNudge
569 Возвращает CalculatedCoMOffset
```

<a id="sym-1076301"></a>

## FPhysicsAssetEditorSharedData::RecordSelectedCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 572 · function

```
void FPhysicsAssetEditorSharedData::RecordSelectedCoM()
```

AST · строки 572–583

```
574 Если (EditorSkelComp)
576   Вызывает ManipulatedBodyCoMPositionMap.Reset()
578   Перебор — for (const FSelection& SelectedObject : SelectedObjects->UniqueSelectedElementsOfType(FSelection::Body | FSelection::Primitive | FSelection::CenterOfMass))
580     Записывает в ManipulatedBodyCoMPositionMap.FindOrAdd(SelectedObject.GetIndex()) значение EditorSkelComp->Bodies[SelectedObject.GetIndex()]->GetCOMPosition()
```

<a id="sym-1076302"></a>

## FPhysicsAssetEditorSharedData::PostManipulationUpdateCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 585 · function

```
void FPhysicsAssetEditorSharedData::PostManipulationUpdateCoM()
```

AST · строки 585–615

```
588 Перебор — for (const FSelection& SelectedObject : SelectedObjects->UniqueSelectedElementsOfType(FSelection::Body | FSelection::Primitive | FSelection::CenterOfMass))
590   Объявляет — const int32 BodyIndex = SelectedObject.GetIndex();
591   Объявляет — const FBodyInstance* const EditorBodyInstance = EditorSkelComp->Bodies[BodyIndex];
592   Объявляет — const FVector* const ManipulationCoMPosition = FindManipulatedBodyCoMPosition(BodyIndex);
594   Если (ManipulationCoMPosition)
596     Если (SelectedObject.HasType(FSelection::CenterOfMass))
598       Объявляет — const FVector CalculatedCoMOffset = CalculateCoMNudgeForWorldSpacePosition(BodyIndex, *ManipulationCoMPosition);
599       Записывает в PhysicsAsset->SkeletalBodySetups[BodyIndex]->DefaultInstance.COMNudge значение CalculatedCoMOffset
601     Иначе
601       Если (IsCoMAxisFixedInComponentSpace(BodyIndex, EAxis::X) || IsCoMAxisFixedInComponentSpace(BodyIndex, EAxis::Y) || IsCoMAxisFixedInComponentSpace(BodyIndex, EAxis::Z))
603         Объявляет — const FVector CoMOffset = EditorBodyInstance->COMNudge;
604         Объявляет — FVector CalculatedCoMOffset = CalculateCoMNudgeForWorldSpacePosition(BodyIndex, *ManipulationCoMPosition);
607         Если (!IsCoMAxisFixedInComponentSpace(BodyIndex, EAxis::X))
607           Записывает в CalculatedCoMOffset.X значение CoMOffset.X
608         Если (!IsCoMAxisFixedInComponentSpace(BodyIndex, EAxis::Y))
608           Записывает в CalculatedCoMOffset.Y значение CoMOffset.Y
609         Если (!IsCoMAxisFixedInComponentSpace(BodyIndex, EAxis::Z))
609           Записывает в CalculatedCoMOffset.Z значение CoMOffset.Z
611         Записывает в PhysicsAsset->SkeletalBodySetups[BodyIndex]->DefaultInstance.COMNudge значение CalculatedCoMOffset
```

<a id="sym-1076303"></a>

## FPhysicsAssetEditorSharedData::UpdateCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 617 · function

```
void FPhysicsAssetEditorSharedData::UpdateCoM()
```

AST · строки 617–626

```
619 Если (bShouldUpdatedSelectedCoMs)
621   Вызывает PostManipulationUpdateCoM()
622   Вызывает RefreshPhysicsAssetChange(PhysicsAsset, false)
623   Вызывает ManipulatedBodyCoMPositionMap.Reset()
624   Записывает в bShouldUpdatedSelectedCoMs значение false
```

<a id="sym-1076304"></a>

## FPhysicsAssetEditorSharedData::ParseClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 628 · function

```
bool FPhysicsAssetEditorSharedData::ParseClipboard(UPhysicsAsset * & OutAsset,FString & OutObjectType,UObject * & OutObject)
```

AST · строки 628–655

```
630 Объявляет — FString ClipboardContent;
631 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
633 Объявляет — TArray<FString> ParsedString;
634 Вызывает ClipboardContent.ParseIntoArray(ParsedString, TEXT(";"), true)
636 Если (ParsedString.Num() != 3)
638   Возвращает false
641 Объявляет — FSoftObjectPath PhysicsAssetPath(ParsedString[0]);
642 Записывает в OutAsset значение Cast<UPhysicsAsset>(PhysicsAssetPath.ResolveObject())
644 Если (!OutAsset)
646   Возвращает false
649 Записывает в OutObjectType значение ParsedString[1]
651 Объявляет — FSoftObjectPath ObjectAssetPath(ParsedString[2]);
652 Записывает в OutObject значение ObjectAssetPath.ResolveObject()
654 Возвращает OutObject != nullptr
```

<a id="sym-1076305"></a>

## FMirrorInfo::FMirrorInfo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 664 · function

```
FMirrorInfo::FMirrorInfo()
```

AST · строки 664–670

```
666 Записывает в BoneIndex значение INDEX_NONE
667 Записывает в BodyIndex значение INDEX_NONE
668 Записывает в ConstraintIndex значение INDEX_NONE
669 Записывает в BoneName значение NAME_None
```

<a id="sym-1076306"></a>

## MirrorPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 673 · function

```
void MirrorPrimitives(TArray<GeometryElementType> & PrimitiveCollection)
```

AST · строки 673–684

```
675 Объявляет — static const FQuat ArtistMirrorConvention(1, 0, 0, 0);
678 Перебор — for (GeometryElementType& Primitive : PrimitiveCollection)
680   Записывает в Primitive.Rotation значение (Primitive.Rotation.Quaternion() * ArtistMirrorConvention).Rotator()
681   Записывает в Primitive.Center значение -Primitive.Center
682   Вызывает Primitive.SetName(UMirrorDataTable::GetSettingsMirrorName(Primitive.GetName()))
```

<a id="sym-1076307"></a>

## MirrorPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 686 · function

```
void MirrorPrimitives(TArray<FKSphereElem> & PrimitiveCollection)
```

AST · строки 686–693

```
688 Перебор — for (FKSphereElem& Primitive : PrimitiveCollection)
690   Записывает в Primitive.Center значение -Primitive.Center
691   Вызывает Primitive.SetName(UMirrorDataTable::GetSettingsMirrorName(Primitive.GetName()))
```

<a id="sym-1076308"></a>

## FPhysicsAssetEditorSharedData::Mirror

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 695 · function

```
void FPhysicsAssetEditorSharedData::Mirror()
```

AST · строки 695–858

```
697 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
698 Если (EditorSkelMesh)
701   Объявляет — TArray<FMirrorInfo> MirrorInfos;
702   Вызывает MirrorInfos.Reserve(UniqueSelectionReferencingBodies().Num() + SelectedConstraints().Num())
704   Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
706     Вызывает MirrorInfos.AddDefaulted()
707     Объявляет — FMirrorInfo & MirrorInfo = MirrorInfos[MirrorInfos.Num() - 1];
708     Записывает в MirrorInfo.BoneName значение PhysicsAsset->SkeletalBodySetups[Selection.Index]->BoneName
709     Записывает в MirrorInfo.BodyIndex значение Selection.Index
710     Записывает в MirrorInfo.ConstraintIndex значение PhysicsAsset->FindConstraintIndex(MirrorInfo.BoneName)
716     Цикл — for (int32 CollidingBodyIndex = 0; CollidingBodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++CollidingBodyIndex)
718       Если (PhysicsAsset->IsCollisionEnabled(CollidingBodyIndex, MirrorInfo.BodyIndex))
720         Объявляет — const FName CollidingBoneName = PhysicsAsset->SkeletalBodySetups[CollidingBodyIndex]->BoneName;
721         Вызывает MirrorInfo.CollidingBodyBoneNames.Add(CollidingBoneName)
726   Перебор — for (const FSelection& Selection : SelectedConstraints())
728     Вызывает MirrorInfos.AddDefaulted()
729     Объявляет — FMirrorInfo & MirrorInfo = MirrorInfos[MirrorInfos.Num() - 1];
730     Записывает в MirrorInfo.BoneName значение PhysicsAsset->ConstraintSetup[Selection.Index]->DefaultInstance.ConstraintBone1
731     Записывает в MirrorInfo.BodyIndex значение PhysicsAsset->FindBodyIndex(MirrorInfo.BoneName)
732     Записывает в MirrorInfo.ConstraintIndex значение Selection.Index
735   Перебор — for (FMirrorInfo & MirrorInfo : MirrorInfos) //mirror all selected bodies/constraints
737     Объявляет — int32 BoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(MirrorInfo.BoneName);
739     Объявляет — int32 MirrorBoneIndex = PhysicsAsset->FindMirroredBone(EditorSkelMesh, BoneIndex);
740     Если (MirrorBoneIndex != INDEX_NONE)
742       Объявляет — UBodySetup * SrcBody = PhysicsAsset->SkeletalBodySetups[MirrorInfo.BodyIndex];
743       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PhysicsAssetEditor", "MirrorBody", "MirrorBody"));
744       Вызывает MakeOrRecreateBody(MirrorBoneIndex, false)
746       Объявляет — const int MirrorBodyIndex = PhysicsAsset->FindControllingBodyIndex(EditorSkelMesh, MirrorBoneIndex);
747       Вызывает check(MirrorBodyIndex != INDEX_NONE)
749       Объявляет — UBodySetup* const DestBody = PhysicsAsset->SkeletalBodySetups[MirrorBodyIndex];
750       Вызывает DestBody->Modify()
751       Вызывает DestBody->CopyBodyPropertiesFrom(SrcBody)
753       Вызывает MirrorPrimitives(DestBody->AggGeom.SphylElems)
754       Вызывает MirrorPrimitives(DestBody->AggGeom.BoxElems)
755       Вызывает MirrorPrimitives(DestBody->AggGeom.SphereElems)
756       Вызывает MirrorPrimitives(DestBody->AggGeom.TaperedCapsuleElems)
758       Объявляет — const int32 MirrorConstraintIndex = PhysicsAsset->FindConstraintIndex(DestBody->BoneName);
759       Если (PhysicsAsset->ConstraintSetup.IsValidIndex(MirrorConstraintIndex) && PhysicsAsset->ConstraintSetup.IsValidIndex(MirrorInfo.ConstraintIndex))
761         Объявляет — UPhysicsConstraintTemplate * FromConstraint = PhysicsAsset->ConstraintSetup[MirrorInfo.ConstraintIndex];
762         Объявляет — UPhysicsConstraintTemplate * ToConstraint = PhysicsAsset->ConstraintSetup[MirrorConstraintIndex];
763         Вызывает CopyConstraintProperties(FromConstraint, ToConstraint)
766       Вызывает UpdateOverlappingBodyPairs(MirrorBodyIndex)
772   Объявляет — FString MirrorCollisionsMissingBones;
773   Объявляет — FString MirrorCollisionsMissingBodies;
774   Объявляет — uint32 MissingBodyCount = 0;
775   Объявляет — uint32 MissingBoneCount = 0;
777   Перебор — for (FMirrorInfo& MirrorInfo : MirrorInfos)
779     Объявляет — const int32 SourceBoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(MirrorInfo.BoneName);
780     Объявляет — const int32 MirrorBoneIndex = PhysicsAsset->FindMirroredBone(EditorSkelMesh, SourceBoneIndex);
782     Если (MirrorBoneIndex != INDEX_NONE)
784       Объявляет — const int32 SourceBodyIndex = MirrorInfo.BodyIndex;
786       Перебор — for(FName SourceCollidingBoneName : MirrorInfo.CollidingBodyBoneNames)
788         Объявляет — const int32 SourceCollidingBoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(SourceCollidingBoneName);
790         Объявляет — int32 MirrorCollidingBoneIndex = INDEX_NONE;
791         Если (EditorSkelMesh->GetRefSkeleton().IsValidIndex(SourceCollidingBoneIndex))
793           Записывает в MirrorCollidingBoneIndex значение PhysicsAsset->FindMirroredBone(EditorSkelMesh, SourceCollidingBoneIndex)
796         Объявляет — FName MirrorCollidingBoneName = NAME_None;
797         Если (EditorSkelMesh->GetRefSkeleton().IsValidIndex(MirrorCollidingBoneIndex))
799           Записывает в MirrorCollidingBoneName значение EditorSkelMesh->GetRefSkeleton().GetBoneName(MirrorCollidingBoneIndex)
802         Объявляет — const int32 MirrorCollidingBodyIndex = PhysicsAsset->FindBodyIndex(MirrorCollidingBoneName);
804         Если (MirrorCollidingBodyIndex != INDEX_NONE)
806           Объявляет — const FName MirrorBoneName = EditorSkelMesh->GetRefSkeleton().GetBoneName(MirrorBoneIndex);
807           Объявляет — const int32 MirrorBodyIndex = PhysicsAsset->FindBodyIndex(MirrorBoneName);
809           Вызывает PhysicsAsset->EnableCollision(MirrorCollidingBodyIndex, MirrorBodyIndex)
811         Иначе
813           Если (MirrorCollidingBoneIndex != INDEX_NONE)
815             Обновляет MirrorCollisionsMissingBodies операцией += с MirrorCollidingBoneName.ToString() + "\n"
816             Операция — ++MissingBodyCount
818           Иначе
820             Обновляет MirrorCollisionsMissingBones операцией += с SourceCollidingBoneName.ToString() + "\n"
821             Операция — ++MissingBoneCount
828     Если (!(MirrorCollisionsMissingBones.IsEmpty() && MirrorCollisionsMissingBodies.IsEmpty()))
831       Объявляет — FText MissingMirrorBodiesErrorText;
832       Объявляет — FText MissingMirrorBonesErrorText;
834       Если (MissingBodyCount > 0)
836         Записывает в MissingMirrorBodiesErrorText значение FText::Format(LOCTEXT("MissingMirrorBody", "Missing {0}|plural(one=body,other=bodies) for {0}|plural(one=bone,other=bones):\n{1}"), MissingBodyCount, FText::FromString(MirrorCollisionsMissingBodies))
839       Если (MissingBoneCount > 0)
841         Записывает в MissingMirrorBonesErrorText значение FText::Format(LOCTEXT("MissingMirrorBone", "Missing {0}|plural(one=mirror,other=mirrors) for {0}|plural(one=bone,other=bones):\n{1}Note: Mirroring is based entirely on bone name matching."), MissingBoneCount, FText::FromString(MirrorCollisionsMissingBones))
844       Объявляет — const FText ErrorMsg = FText::Format(LOCTEXT("FailedToMirrorCollisions", "Failed to mirror all collisions\n{0}{1}"), MissingMirrorBodiesErrorText, MissingMirrorBonesErrorText);
847       Объявляет — FNotificationInfo Info(ErrorMsg);
848       Записывает в Info.ExpireDuration значение 4.0f
849       Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
850       Если (Notification)
852         Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-1076309"></a>

## FPhysicsAssetEditorSharedData::GetCurrentMeshViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 860 · function

```
EPhysicsAssetEditorMeshViewMode FPhysicsAssetEditorSharedData::GetCurrentMeshViewMode(bool bSimulation)
```

AST · строки 860–870

```
862 Если (bSimulation)
864   Возвращает EditorOptions->SimulationMeshViewMode
866 Иначе
868   Возвращает EditorOptions->MeshViewMode
```

<a id="sym-1076310"></a>

## FPhysicsAssetEditorSharedData::GetCurrentCenterOfMassViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 872 · function

```
EPhysicsAssetEditorCenterOfMassViewMode FPhysicsAssetEditorSharedData::GetCurrentCenterOfMassViewMode(const bool bSimulation) const
```

AST · строки 872–882

```
874 Если (bSimulation)
876   Возвращает EditorOptions->SimulationCenterOfMassViewMode
878 Иначе
880   Возвращает EditorOptions->CenterOfMassViewMode
```

<a id="sym-1076311"></a>

## FPhysicsAssetEditorSharedData::GetCurrentCollisionViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 884 · function

```
EPhysicsAssetEditorCollisionViewMode FPhysicsAssetEditorSharedData::GetCurrentCollisionViewMode(bool bSimulation)
```

AST · строки 884–894

```
886 Если (bSimulation)
888   Возвращает EditorOptions->SimulationCollisionViewMode
890 Иначе
892   Возвращает EditorOptions->CollisionViewMode
```

<a id="sym-1076312"></a>

## FPhysicsAssetEditorSharedData::GetCurrentConstraintViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 896 · function

```
EPhysicsAssetEditorConstraintViewMode FPhysicsAssetEditorSharedData::GetCurrentConstraintViewMode(bool bSimulation)
```

AST · строки 896–906

```
898 Если (bSimulation)
900   Возвращает EditorOptions->SimulationConstraintViewMode
902 Иначе
904   Возвращает EditorOptions->ConstraintViewMode
```

<a id="sym-1076313"></a>

## FPhysicsAssetEditorSharedData::HitBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 908 · function

```
void FPhysicsAssetEditorSharedData::HitBone(int32 BodyIndex,EAggCollisionShape::Type PrimType,int32 PrimIndex,bool bGroupSelect)
```

AST · строки 908–930

```
910 Если (!bRunningSimulation)
912   Объявляет — FPhysicsAssetEditorSharedData::FSelection Selection = MakePrimitiveSelection(BodyIndex, PrimType, PrimIndex);
914   Если (bGroupSelect)
916     Если (IsBodySelected(Selection))
918       Вызывает ModifySelectedPrimitives(Selection, false)
920     Иначе
922       Вызывает ModifySelectedPrimitives(Selection, true)
925   Иначе
927     Вызывает SetSelectedPrimitives(Selection)
```

<a id="sym-1076314"></a>

## FPhysicsAssetEditorSharedData::HitCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 932 · function

```
void FPhysicsAssetEditorSharedData::HitCoM(const int32 BodyIndex,const bool bGroupSelect)
```

AST · строки 932–954

```
934 Если (!bRunningSimulation)
936   Объявляет — const FPhysicsAssetEditorSharedData::FSelection Selection = MakeCoMSelection(BodyIndex);
938   Если (bGroupSelect)
940     Если (IsCoMSelected(BodyIndex))
942       Вызывает ModifySelectedCoMs(Selection, false)
944     Иначе
946       Вызывает ModifySelectedCoMs(Selection, true)
949   Иначе
951     Вызывает SetSelectedCoMs(Selection)
```

<a id="sym-1076315"></a>

## FPhysicsAssetEditorSharedData::HitConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 956 · function

```
void FPhysicsAssetEditorSharedData::HitConstraint(int32 ConstraintIndex,bool bGroupSelect)
```

AST · строки 956–977

```
958 Если (!bRunningSimulation)
960   Если (bGroupSelect)
962     Если (IsConstraintSelected(ConstraintIndex))
964       Вызывает ModifySelectedConstraints(ConstraintIndex, false)
966     Иначе
968       Вызывает ModifySelectedConstraints(ConstraintIndex, true)
971   Иначе
973     Вызывает ClearSelectedConstraints()
974     Вызывает ModifySelectedConstraints(ConstraintIndex, true)
```

<a id="sym-1076316"></a>

## FPhysicsAssetEditorSharedData::RefreshPhysicsAssetChange

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 979 · function

```
void FPhysicsAssetEditorSharedData::RefreshPhysicsAssetChange(const UPhysicsAsset * InPhysAsset,bool bFullClothRefresh)
```

AST · строки 979–1011

```
981 Если (InPhysAsset)
983   Вызывает InPhysAsset->RefreshPhysicsAssetChange()
986   Вызывает FPhysicsDelegates::OnPhysicsAssetChanged.Broadcast(InPhysAsset)
988   Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
992   Вызывает EditorSkelComp->RecreatePhysicsState()
994   Цикл — for (int32 BodyIndex = 0, BodyCount = EditorSkelComp->Bodies.Num(); BodyIndex < BodyCount; ++BodyIndex)
996     Записывает в EditorSkelComp->Bodies[BodyIndex]->BodySetup значение InPhysAsset->SkeletalBodySetups[BodyIndex]
999   Если (bFullClothRefresh)
1001     Вызывает EditorSkelComp->RecreateClothingActors()
1003   Иначе
1005     Вызывает UpdateClothPhysics()
1007   Вызывает EnableSimulation(false)
1009   Вызывает InitializeOverlappingBodyPairs()
```

<a id="sym-1076317"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesAllPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1013 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodiesAllPrimitive(const TArray<int32> & BodiesIndices,bool bSelected)
```

AST · строки 1013–1020

```
1015 Вызывает SetSelectedBodiesPrimitives(BodiesIndices, bSelected, [](const TArray<FSelection>& CurrentSelection, const int32 BodyIndex, const FKShapeElem& Primitive) { // Select all primitives return true; })
```

<a id="sym-1076318"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesAllPrimitive::__anona509a2aa0602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1016 · function

```
FPhysicsAssetEditorSharedData::SetSelectedBodiesAllPrimitive::__anona509a2aa0602(const TArray<FSelection>& CurrentSelection, const int32 BodyIndex, const FKShapeElem& Primitive)
```

Лямбда AST · строки 1016–1019

```
1015 Захват лямбды — []
1018 Возвращает true
```

<a id="sym-1076319"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitivesWithCollisionType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1022 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitivesWithCollisionType(const TArray<int32> & BodiesIndices,const ECollisionEnabled::Type CollisionType,bool bSelected)
```

AST · строки 1022–1029

```
1024 Вызывает SetSelectedBodiesPrimitives(BodiesIndices, bSelected, [CollisionType](const TArray<FSelection>& CurrentSelection, const int32 BodyIndex, const FKShapeElem& Primitive) { // Select primitives which match the collision type return Primitive.GetCollisionEnabled() == CollisionType; })
```

<a id="sym-1076320"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitivesWithCollisionType::__anona509a2aa0702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1025 · function

```
FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitivesWithCollisionType::__anona509a2aa0702(const TArray<FSelection>& CurrentSelection, const int32 BodyIndex, const FKShapeElem& Primitive)
```

Лямбда AST · строки 1025–1028

```
1024 Захват лямбды — [CollisionType]
1027 Возвращает Primitive.GetCollisionEnabled() == CollisionType
```

<a id="sym-1076321"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1031 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitives(const TArray<int32> & BodiesIndices,bool bSelected,const TFunction<bool (const TArray<FSelection> &,const int32 BodyIndex,const FKShapeElem &)> & Predicate)
```

AST · строки 1031–1045

```
1033 Если (BodiesIndices.Num() == 0)
1035   Завершает вызов без значения
1038 Если (BodiesIndices.Num() == 1 && BodiesIndices[0] == INDEX_NONE)
1040   Вызывает ClearSelectedBody()
1041   Завершает вызов без значения
1044 Вызывает ModifySelectedBodies(CreateBodyPrimitivesSelection(PhysicsAsset, BodiesIndices, Predicate), bSelected)
```

<a id="sym-1076322"></a>

## FPhysicsAssetEditorSharedData::SelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1047 · function

```
FPhysicsAssetEditorSharedData::SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedBodies() const
```

Возвращает результат SelectedObjects->SelectedElementsOfType с аргументами FSelection::Body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1047–1050

```
1049 Возвращает SelectedObjects->SelectedElementsOfType(FSelection::Body)
```

<a id="sym-1076323"></a>

## FPhysicsAssetEditorSharedData::SelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1052 · function

```
FPhysicsAssetEditorSharedData::SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedCoMs() const
```

Возвращает результат SelectedObjects->SelectedElementsOfType с аргументами FSelection::CenterOfMass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает SelectedObjects->SelectedElementsOfType(FSelection::CenterOfMass)
```

<a id="sym-1076324"></a>

## FPhysicsAssetEditorSharedData::SelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1057 · function

```
FPhysicsAssetEditorSharedData::SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedConstraints() const
```

Возвращает результат SelectedObjects->SelectedElementsOfType с аргументами FSelection::Constraint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1060

```
1059 Возвращает SelectedObjects->SelectedElementsOfType(FSelection::Constraint)
```

<a id="sym-1076325"></a>

## FPhysicsAssetEditorSharedData::SelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1062 · function

```
FPhysicsAssetEditorSharedData::SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedPrimitives() const
```

Возвращает результат SelectedObjects->SelectedElementsOfType с аргументами FSelection::Primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1065

```
1064 Возвращает SelectedObjects->SelectedElementsOfType(FSelection::Primitive)
```

<a id="sym-1076326"></a>

## FPhysicsAssetEditorSharedData::SelectedBodiesAndPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1067 · function

```
FPhysicsAssetEditorSharedData::SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedBodiesAndPrimitives() const
```

Возвращает результат SelectedObjects->SelectedElementsOfType с аргументами FSelection::Body | FSelection::Primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1070

```
1069 Возвращает SelectedObjects->SelectedElementsOfType(FSelection::Body | FSelection::Primitive)
```

<a id="sym-1076327"></a>

## FPhysicsAssetEditorSharedData::UniqueSelectionReferencingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1074 · function

```
FPhysicsAssetEditorSharedData::SelectionUniqueRange FPhysicsAssetEditorSharedData::UniqueSelectionReferencingBodies() const
```

Возвращает результат SelectedObjects->UniqueSelectedElementsOfType с аргументами FSelection::Body | FSelection::Primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1077

```
1076 Возвращает SelectedObjects->UniqueSelectedElementsOfType(FSelection::Body | FSelection::Primitive)
```

<a id="sym-1076328"></a>

## FPhysicsAssetEditorSharedData::GetSelectedObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1079 · function

```
const UPhysicsAssetEditorSelection * FPhysicsAssetEditorSharedData::GetSelectedObjects() const
```

AST · строки 1079–1082

```
1081 Возвращает SelectedObjects
```

<a id="sym-1076329"></a>

## FPhysicsAssetEditorSharedData::GetSelectedBodyOrPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1084 · function

```
const FPhysicsAssetEditorSharedData::FSelection * FPhysicsAssetEditorSharedData::GetSelectedBodyOrPrimitive() const
```

Возвращает результат SelectedObjects->GetLastSelectedOfType с аргументами FSelection::Body | FSelection::Primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает SelectedObjects->GetLastSelectedOfType(FSelection::Body | FSelection::Primitive)
```

<a id="sym-1076330"></a>

## FPhysicsAssetEditorSharedData::GetSelectedBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1089 · function

```
const FPhysicsAssetEditorSharedData::FSelection * FPhysicsAssetEditorSharedData::GetSelectedBody() const
```

Возвращает результат SelectedObjects->GetLastSelectedOfType с аргументами FSelection::Body. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает SelectedObjects->GetLastSelectedOfType(FSelection::Body)
```

<a id="sym-1076331"></a>

## FPhysicsAssetEditorSharedData::GetSelectedCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1094 · function

```
const FPhysicsAssetEditorSharedData::FSelection * FPhysicsAssetEditorSharedData::GetSelectedCoM() const
```

Возвращает результат SelectedObjects->GetLastSelectedOfType с аргументами FSelection::CenterOfMass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1097

```
1096 Возвращает SelectedObjects->GetLastSelectedOfType(FSelection::CenterOfMass)
```

<a id="sym-1076332"></a>

## FPhysicsAssetEditorSharedData::GetSelectedConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1099 · function

```
const FPhysicsAssetEditorSharedData::FSelection * FPhysicsAssetEditorSharedData::GetSelectedConstraint() const
```

Возвращает результат SelectedObjects->GetLastSelectedOfType с аргументами FSelection::Constraint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1102

```
1101 Возвращает SelectedObjects->GetLastSelectedOfType(FSelection::Constraint)
```

<a id="sym-1076333"></a>

## FPhysicsAssetEditorSharedData::GetSelectedPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1104 · function

```
const FPhysicsAssetEditorSharedData::FSelection * FPhysicsAssetEditorSharedData::GetSelectedPrimitive() const
```

Возвращает результат SelectedObjects->GetLastSelectedOfType с аргументами FSelection::Primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает SelectedObjects->GetLastSelectedOfType(FSelection::Primitive)
```

<a id="sym-1076334"></a>

## FPhysicsAssetEditorSharedData::SetGroupSelectionActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1109 · function

```
void FPhysicsAssetEditorSharedData::SetGroupSelectionActive(const bool bIsActive)
```

Выполняет присваивание bIsGroupSelectionActive из bIsActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1109–1112

```
1111 Записывает в bIsGroupSelectionActive значение bIsActive
```

<a id="sym-1076335"></a>

## FPhysicsAssetEditorSharedData::IsGroupSelectionActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1114 · function

```
bool FPhysicsAssetEditorSharedData::IsGroupSelectionActive() const
```

AST · строки 1114–1117

```
1116 Возвращает bIsGroupSelectionActive
```

<a id="sym-1076336"></a>

## FPhysicsAssetEditorSharedData::ModifySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1119 · function

```
void FPhysicsAssetEditorSharedData::ModifySelected(const TArray<FSelection> & InSelectedElements,const bool bSelected)
```

AST · строки 1119–1122

```
1121 Вызывает ModifySelectionInternal([this, InSelectedElements, bSelected]() -> bool { return SelectedObjects->ModifySelected(InSelectedElements, bSelected); })
```

<a id="sym-1076337"></a>

## FPhysicsAssetEditorSharedData::ModifySelected::__anona509a2aa0802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1121 · function

```
bool FPhysicsAssetEditorSharedData::ModifySelected::__anona509a2aa0802()
```

Лямбда AST · строки 1121–1121

```
1121 Захват лямбды — [this, InSelectedElements, bSelected]
1121 Возвращает SelectedObjects->ModifySelected(InSelectedElements, bSelected)
```

<a id="sym-1076338"></a>

## FPhysicsAssetEditorSharedData::SetSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1124 · function

```
void FPhysicsAssetEditorSharedData::SetSelected(const TArray<FSelection> & InSelectedElements)
```

AST · строки 1124–1127

```
1126 Вызывает ModifySelectionInternal([this, InSelectedElements]() -> bool { return SelectedObjects->SetSelected(InSelectedElements); })
```

<a id="sym-1076339"></a>

## FPhysicsAssetEditorSharedData::SetSelected::__anona509a2aa0902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1126 · function

```
bool FPhysicsAssetEditorSharedData::SetSelected::__anona509a2aa0902()
```

Лямбда AST · строки 1126–1126

```
1126 Захват лямбды — [this, InSelectedElements]
1126 Возвращает SelectedObjects->SetSelected(InSelectedElements)
```

<a id="sym-1076340"></a>

## FPhysicsAssetEditorSharedData::IsSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1129 · function

```
bool FPhysicsAssetEditorSharedData::IsSelected(const FSelection & InSelection) const
```

AST · строки 1129–1132

```
1131 Возвращает SelectedObjects->SelectedElements().Contains(InSelection)
```

<a id="sym-1076341"></a>

## FPhysicsAssetEditorSharedData::ClearSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1134 · function

```
void FPhysicsAssetEditorSharedData::ClearSelected()
```

AST · строки 1134–1140

```
1136 Вызывает SelectedObjects->ClearSelection()
1138 Вызывает BroadcastSelectionChanged()
1139 Вызывает UpdateNoCollisionBodies()
```

<a id="sym-1076342"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1142 · function

```
void FPhysicsAssetEditorSharedData::ClearSelectedPrimitives()
```

AST · строки 1142–1154

```
1144 Если (InsideSelChange)
1146   Завершает вызов без значения
1149 Вызывает ClearSelected()
1151 Операция — ++InsideSelChange
1152 Вызывает BroadcastPreviewChanged()
1153 Операция — --InsideSelChange
```

<a id="sym-1076343"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1156 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedPrimitives(const FSelection & InSelectedElement,const bool bSelected)
```

Передаёт управление ModifySelected с аргументами TArray<FSelection>{ InSelectedElement }, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1156–1159

```
1158 Вызывает ModifySelected(TArray<FSelection>{ InSelectedElement }, bSelected)
```

<a id="sym-1076344"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1161 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedPrimitives(const TArray<FSelection> & InSelectedElements,const bool bSelected)
```

Передаёт управление ModifySelected с аргументами InSelectedElements, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1161–1164

```
1163 Вызывает ModifySelected(InSelectedElements, bSelected)
```

<a id="sym-1076345"></a>

## FPhysicsAssetEditorSharedData::SetSelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1166 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedPrimitives(const FSelection & InSelectedElement)
```

Передаёт управление SetSelected с аргументами TArray<FSelection>{ InSelectedElement }. Сам вызов записан как отдельная инструкция.

AST · строки 1166–1169

```
1168 Вызывает SetSelected(TArray<FSelection>{ InSelectedElement })
```

<a id="sym-1076346"></a>

## FPhysicsAssetEditorSharedData::SetSelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1171 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedPrimitives(const TArray<FSelection> & InSelectedElements)
```

Передаёт управление SetSelected с аргументами InSelectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает SetSelected(InSelectedElements)
```

<a id="sym-1076347"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1176 · function

```
void FPhysicsAssetEditorSharedData::ClearSelectedCoMs()
```

AST · строки 1176–1188

```
1178 Если (InsideSelChange)
1180   Завершает вызов без значения
1183 Вызывает ClearSelected()
1185 Операция — ++InsideSelChange
1186 Вызывает BroadcastPreviewChanged()
1187 Операция — --InsideSelChange
```

<a id="sym-1076348"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1190 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedCoMs(const FSelection & InSelectedElement,const bool bSelected)
```

Передаёт управление ModifySelected с аргументами TArray<FSelection>{ InSelectedElement }, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1190–1193

```
1192 Вызывает ModifySelected(TArray<FSelection>{ InSelectedElement }, bSelected)
```

<a id="sym-1076349"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1195 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedCoMs(const TArray<FSelection> & InSelectedElements,const bool bSelected)
```

Передаёт управление ModifySelected с аргументами InSelectedElements, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1195–1198

```
1197 Вызывает ModifySelected(InSelectedElements, bSelected)
```

<a id="sym-1076350"></a>

## FPhysicsAssetEditorSharedData::SetSelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1200 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedCoMs(const FSelection & InSelectedElement)
```

Передаёт управление SetSelected с аргументами TArray<FSelection>{ InSelectedElement }. Сам вызов записан как отдельная инструкция.

AST · строки 1200–1203

```
1202 Вызывает SetSelected(TArray<FSelection>{ InSelectedElement })
```

<a id="sym-1076351"></a>

## FPhysicsAssetEditorSharedData::SetSelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1205 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedCoMs(const TArray<FSelection> & InSelectedElements)
```

Передаёт управление SetSelected с аргументами InSelectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 1205–1208

```
1207 Вызывает SetSelected(InSelectedElements)
```

<a id="sym-1076352"></a>

## FPhysicsAssetEditorSharedData::IsCoMSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1210 · function

```
bool FPhysicsAssetEditorSharedData::IsCoMSelected(const int32 BodyIndex) const
```

AST · строки 1210–1213

```
1212 Возвращает SelectionContainsIndex(SelectedCoMs(), BodyIndex)
```

<a id="sym-1076353"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1215 · function

```
void FPhysicsAssetEditorSharedData::ClearSelectedBody()
```

Передаёт управление ClearSelected без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1215–1218

```
1217 Вызывает ClearSelected()
```

<a id="sym-1076354"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1220 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const FSelection & Body,bool bSelected)
```

Передаёт управление ModifySelected с аргументами TArray<FSelection>{ Body }, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1223

```
1222 Вызывает ModifySelected(TArray<FSelection>{ Body }, bSelected)
```

<a id="sym-1076355"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1225 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const TArray<FSelection> & InSelectedElements,bool bSelected)
```

Передаёт управление ModifySelected с аргументами InSelectedElements, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1225–1228

```
1227 Вызывает ModifySelected(InSelectedElements, bSelected)
```

<a id="sym-1076356"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1230 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const FSelection & InSelectedElement)
```

Передаёт управление SetSelected с аргументами TArray<FSelection>{ InSelectedElement }. Сам вызов записан как отдельная инструкция.

AST · строки 1230–1233

```
1232 Вызывает SetSelected(TArray<FSelection>{ InSelectedElement })
```

<a id="sym-1076357"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1235 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const TArray<FSelection> & InSelectedElements)
```

Передаёт управление SetSelected с аргументами InSelectedElements. Сам вызов записан как отдельная инструкция.

AST · строки 1235–1238

```
1237 Вызывает SetSelected(InSelectedElements)
```

<a id="sym-1076358"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1240 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const int32 BodyIndex,const bool bSelected)
```

AST · строки 1240–1243

```
1242 Вызывает ModifySelected(TArray<FSelection>{ MakeBodySelection(PhysicsAsset, BodyIndex) }, bSelected)
```

<a id="sym-1076359"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1245 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const TArray<int32> & BodiesIndices,const bool bSelected)
```

AST · строки 1245–1248

```
1247 Вызывает ModifySelected(MakeBodySelection(PhysicsAsset, BodiesIndices), bSelected)
```

<a id="sym-1076360"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1250 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const int32 BodyIndex)
```

AST · строки 1250–1253

```
1252 Вызывает SetSelected(TArray<FSelection>{ MakeBodySelection(PhysicsAsset, BodyIndex) })
```

<a id="sym-1076361"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1255 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const TArray<int32> & BodiesIndices)
```

AST · строки 1255–1258

```
1257 Вызывает SetSelected(MakeBodySelection(PhysicsAsset, BodiesIndices))
```

<a id="sym-1076362"></a>

## FPhysicsAssetEditorSharedData::IsBodySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1260 · function

```
bool FPhysicsAssetEditorSharedData::IsBodySelected(const FSelection & Body) const
```

AST · строки 1260–1263

```
1262 Возвращает Body.HasType(FPhysicsAssetEditorSelectedElement::Body) && SelectedObjects->SelectedElements().Contains(Body)
```

<a id="sym-1076363"></a>

## FPhysicsAssetEditorSharedData::IsBodySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1265 · function

```
bool FPhysicsAssetEditorSharedData::IsBodySelected(const int32 BodyIndex) const
```

AST · строки 1265–1271

```
1267 Возвращает Algo::FindByPredicate(SelectedObjects->SelectedElements(), [BodyIndex](const FSelection& Element) { return Element.HasType(FPhysicsAssetEditorSelectedElement::Body | FPhysicsAssetEditorSelectedElement::Primitive) && (Element.Index == BodyIndex); }) != nullptr
```

<a id="sym-1076364"></a>

## FPhysicsAssetEditorSharedData::IsBodySelected::__anona509a2aa0a02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1268 · function

```
FPhysicsAssetEditorSharedData::IsBodySelected::__anona509a2aa0a02(const FSelection& Element)
```

Лямбда AST · строки 1268–1270

```
1267 Захват лямбды — [BodyIndex]
1269 Возвращает Element.HasType(FPhysicsAssetEditorSelectedElement::Body | FPhysicsAssetEditorSelectedElement::Primitive) && (Element.Index == BodyIndex)
```

<a id="sym-1076365"></a>

## FPhysicsAssetEditorSharedData::ToggleSelectionType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1273 · function

```
void FPhysicsAssetEditorSharedData::ToggleSelectionType(bool bIgnoreUserConstraints)
```

AST · строки 1273–1323

```
1275 Объявляет — TSet<int32> NewSelectedBodies;
1276 Перебор — for (const FSelection& Selection : SelectedConstraints())
1278   Объявляет — const UPhysicsConstraintTemplate* const ConstraintTemplate = PhysicsAsset->ConstraintSetup[Selection.Index];
1280   Цикл — for (int32 BodyIdx = 0; BodyIdx < PhysicsAsset->SkeletalBodySetups.Num(); ++BodyIdx)
1282     Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIdx];
1285     Если (ConstraintTemplate->DefaultInstance.ConstraintBone1 == BodySetup->BoneName)
1287       Если (BodySetup->AggGeom.GetElementCount() > 0 && !NewSelectedBodies.Contains(BodyIdx))
1289         Вызывает NewSelectedBodies.Add(BodyIdx)
1295 Объявляет — TSet<int32> NewSelectedConstraints;
1296 Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1298   Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[Selection.Index];
1299   Цикл — for(int32 ConstraintIdx = 0; ConstraintIdx < PhysicsAsset->ConstraintSetup.Num(); ++ConstraintIdx)
1301     Объявляет — const UPhysicsConstraintTemplate* ConstraintTemplate = PhysicsAsset->ConstraintSetup[ConstraintIdx];
1303     Объявляет — bool bConstraintIsConnectedToBone = (ConstraintTemplate->DefaultInstance.JointName == BodySetup->BoneName);
1304     Если (!bIgnoreUserConstraints)
1306       Обновляет bConstraintIsConnectedToBone операцией |= с (ConstraintTemplate->DefaultInstance.ConstraintBone1 == BodySetup->BoneName)
1308     Если (bConstraintIsConnectedToBone)
1310       Если (!NewSelectedConstraints.Contains(ConstraintIdx))
1312         Вызывает NewSelectedConstraints.Add(ConstraintIdx)
1318 Вызывает ClearSelectedBody()
1319 Вызывает ClearSelectedConstraints()
1321 Вызывает SetSelectedBodiesAllPrimitive(NewSelectedBodies.Array(), true)
1322 Вызывает ModifySelectedConstraints(NewSelectedConstraints.Array(), true)
```

<a id="sym-1076366"></a>

## FPhysicsAssetEditorSharedData::ToggleShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1325 · function

```
void FPhysicsAssetEditorSharedData::ToggleShowSelected()
```

AST · строки 1325–1358

```
1327 Объявляет — bool bAllSelectedVisible = true;
1328 Если (bAllSelectedVisible)
1330   Перебор — for (const FSelection& Selection : SelectedConstraints())
1332     Если (IsConstraintHidden(Selection.Index))
1334       Записывает в bAllSelectedVisible значение false
1335       Выходит из ближайшего цикла или switch — break;
1339 Если (bAllSelectedVisible)
1341   Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1343     Если (IsBodyHidden(Selection.Index))
1345       Записывает в bAllSelectedVisible значение false
1350 Если (bAllSelectedVisible)
1352   Вызывает HideSelected()
1354 Иначе
1356   Вызывает ShowSelected()
```

<a id="sym-1076367"></a>

## FPhysicsAssetEditorSharedData::ToggleShowOnlySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1360 · function

```
void FPhysicsAssetEditorSharedData::ToggleShowOnlySelected()
```

AST · строки 1360–1430

```
1364 Объявляет — bool bAllSelectedVisible = true;
1365 Если (bAllSelectedVisible)
1367   Перебор — for (const FSelection& Selection : SelectedConstraints())
1369     Если (IsConstraintHidden(Selection.Index))
1371       Записывает в bAllSelectedVisible значение false
1372       Выходит из ближайшего цикла или switch — break;
1376 Если (bAllSelectedVisible)
1378   Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1380     Если (IsBodyHidden(Selection.Index))
1382       Записывает в bAllSelectedVisible значение false
1387 Объявляет — bool bAllNotSelectedHidden = true;
1388 Если (bAllNotSelectedHidden)
1390   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < PhysicsAsset->ConstraintSetup.Num(); ++ConstraintIndex)
1393     Если (!SelectionContainsIndex(SelectedConstraints(), ConstraintIndex))
1396       Если (!IsConstraintHidden(ConstraintIndex))
1398         Записывает в bAllNotSelectedHidden значение false
1399         Выходит из ближайшего цикла или switch — break;
1404 Если (bAllNotSelectedHidden)
1406   Цикл — for (int32 BodyIndex = 0; BodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++BodyIndex)
1409     Если (!IsBodySelected(BodyIndex))
1412       Если (!IsBodyHidden(BodyIndex))
1414         Записывает в bAllNotSelectedHidden значение false
1415         Выходит из ближайшего цикла или switch — break;
1421 Если (bAllSelectedVisible && bAllNotSelectedHidden)
1423   Вызывает ShowAll()
1425 Иначе
1427   Вызывает HideAll()
1428   Вызывает ShowSelected()
```

<a id="sym-1076368"></a>

## FPhysicsAssetEditorSharedData::IsBodyHidden

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1432 · function

```
bool FPhysicsAssetEditorSharedData::IsBodyHidden(const int32 BodyIndex) const
```

AST · строки 1432–1440

```
1434 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1436   Возвращает PhysicsAssetRenderSettings->IsBodyHidden(BodyIndex)
1439 Возвращает false
```

<a id="sym-1076369"></a>

## FPhysicsAssetEditorSharedData::IsConstraintHidden

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1442 · function

```
bool FPhysicsAssetEditorSharedData::IsConstraintHidden(const int32 ConstraintIndex) const
```

AST · строки 1442–1450

```
1444 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1446   Возвращает PhysicsAssetRenderSettings->IsConstraintHidden(ConstraintIndex)
1449 Возвращает false
```

<a id="sym-1076370"></a>

## FPhysicsAssetEditorSharedData::HideBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1452 · function

```
void FPhysicsAssetEditorSharedData::HideBody(const int32 BodyIndex)
```

AST · строки 1452–1458

```
1454 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1456   Вызывает PhysicsAssetRenderSettings->HideBody(BodyIndex)
```

<a id="sym-1076371"></a>

## FPhysicsAssetEditorSharedData::ShowBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1460 · function

```
void FPhysicsAssetEditorSharedData::ShowBody(const int32 BodyIndex)
```

AST · строки 1460–1466

```
1462 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1464   Вызывает PhysicsAssetRenderSettings->ShowBody(BodyIndex)
```

<a id="sym-1076372"></a>

## FPhysicsAssetEditorSharedData::HideConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1468 · function

```
void FPhysicsAssetEditorSharedData::HideConstraint(const int32 ConstraintIndex)
```

AST · строки 1468–1474

```
1470 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1472   Вызывает PhysicsAssetRenderSettings->HideConstraint(ConstraintIndex)
```

<a id="sym-1076373"></a>

## FPhysicsAssetEditorSharedData::ShowConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1476 · function

```
void FPhysicsAssetEditorSharedData::ShowConstraint(const int32 ConstraintIndex)
```

AST · строки 1476–1482

```
1478 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1480   Вызывает PhysicsAssetRenderSettings->ShowConstraint(ConstraintIndex)
```

<a id="sym-1076374"></a>

## FPhysicsAssetEditorSharedData::ShowAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1484 · function

```
void FPhysicsAssetEditorSharedData::ShowAll()
```

AST · строки 1484–1490

```
1486 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1488   Вызывает PhysicsAssetRenderSettings->ShowAll()
```

<a id="sym-1076375"></a>

## FPhysicsAssetEditorSharedData::HideAllBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1492 · function

```
void FPhysicsAssetEditorSharedData::HideAllBodies()
```

AST · строки 1492–1498

```
1494 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1496   Вызывает PhysicsAssetRenderSettings->HideAllBodies(PhysicsAsset)
```

<a id="sym-1076376"></a>

## FPhysicsAssetEditorSharedData::HideAllConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1500 · function

```
void FPhysicsAssetEditorSharedData::HideAllConstraints()
```

AST · строки 1500–1506

```
1502 Если (FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings())
1504   Вызывает PhysicsAssetRenderSettings->HideAllConstraints(PhysicsAsset)
```

<a id="sym-1076377"></a>

## FPhysicsAssetEditorSharedData::HideAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1508 · function

```
void FPhysicsAssetEditorSharedData::HideAll()
```

AST · строки 1508–1512

```
1510 Вызывает HideAllBodies()
1511 Вызывает HideAllConstraints()
```

<a id="sym-1076378"></a>

## FPhysicsAssetEditorSharedData::ShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1514 · function

```
void FPhysicsAssetEditorSharedData::ShowSelected()
```

AST · строки 1514–1524

```
1516 Перебор — for (const FSelection& Selection : SelectedConstraints())
1518   Вызывает ShowConstraint(Selection.Index)
1520 Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1522   Вызывает ShowBody(Selection.Index)
```

<a id="sym-1076379"></a>

## FPhysicsAssetEditorSharedData::HideSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1526 · function

```
void FPhysicsAssetEditorSharedData::HideSelected()
```

AST · строки 1526–1536

```
1528 Перебор — for (const FSelection& Selection : SelectedConstraints())
1530   Вызывает HideConstraint(Selection.Index)
1532 Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1534   Вызывает HideBody(Selection.Index)
```

<a id="sym-1076380"></a>

## FPhysicsAssetEditorSharedData::ToggleShowOnlyColliding

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1538 · function

```
void FPhysicsAssetEditorSharedData::ToggleShowOnlyColliding()
```

AST · строки 1538–1565

```
1541 Объявляет — bool bIsShowingColliding = true;
1543 Перебор — for (const int32 BodyIndex : NoCollisionBodies)
1545   Обновляет bIsShowingColliding операцией &= с IsBodyHidden(BodyIndex)
1547   Если (!bIsShowingColliding)
1549     Выходит из ближайшего цикла или switch — break;
1554 Вызывает ShowAll()
1556 Объявляет — FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings();
1559 Если (!bIsShowingColliding && PhysicsAssetRenderSettings && (UniqueSelectionReferencingBodies().Num() == 1))
1562   Вызывает PhysicsAssetRenderSettings->SetHiddenBodies(NoCollisionBodies)
```

<a id="sym-1076381"></a>

## FPhysicsAssetEditorSharedData::ToggleShowOnlyConstrained

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1567 · function

```
void FPhysicsAssetEditorSharedData::ToggleShowOnlyConstrained()
```

AST · строки 1567–1638

```
1569 Если (PhysicsAsset == nullptr)
1571   Завершает вызов без значения
1576 Объявляет — FPhysicsAssetRenderSettings* const PhysicsAssetRenderSettings = GetRenderSettings();
1577 Если (PhysicsAssetRenderSettings && PhysicsAssetRenderSettings->AreAnyBodiesHidden())
1579   Вызывает PhysicsAssetRenderSettings->ShowAllBodies()
1580   Завершает вызов без значения
1585 Вызывает HideAllBodies()
1588 Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1590   Вызывает ShowBody(Selection.Index)
1594 Перебор — for (const FSelection& Selection : SelectedConstraints())
1596   Объявляет — UPhysicsConstraintTemplate* ConstraintTemplate = PhysicsAsset->ConstraintSetup[Selection.Index];
1597   Объявляет — FConstraintInstance& DefaultInstance = ConstraintTemplate->DefaultInstance;
1600   Объявляет — int32 Body1IndexToAdd = PhysicsAsset->FindBodyIndex(DefaultInstance.ConstraintBone1);
1601   Если (Body1IndexToAdd != INDEX_NONE)
1603     Вызывает ShowBody(Body1IndexToAdd)
1605   Объявляет — int32 Body2IndexToAdd = PhysicsAsset->FindBodyIndex(DefaultInstance.ConstraintBone2);
1606   Если (Body2IndexToAdd != INDEX_NONE)
1608     Вызывает ShowBody(Body2IndexToAdd)
1613 Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
1615   Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[Selection.Index];
1616   Цикл — for (int32 ConstraintIdx = 0; ConstraintIdx < PhysicsAsset->ConstraintSetup.Num(); ++ConstraintIdx)
1618     Объявляет — const UPhysicsConstraintTemplate* ConstraintTemplate = PhysicsAsset->ConstraintSetup[ConstraintIdx];
1619     Объявляет — FName OtherConnectedBody;
1620     Если (ConstraintTemplate->DefaultInstance.ConstraintBone1 == BodySetup->BoneName)
1622       Записывает в OtherConnectedBody значение ConstraintTemplate->DefaultInstance.ConstraintBone2
1624     Иначе
1624       Если (ConstraintTemplate->DefaultInstance.ConstraintBone2 == BodySetup->BoneName)
1626         Записывает в OtherConnectedBody значение ConstraintTemplate->DefaultInstance.ConstraintBone1
1628     Если (!OtherConnectedBody.IsNone())
1630       Объявляет — int32 BodyIndexToAdd = PhysicsAsset->FindBodyIndex(OtherConnectedBody);
1631       Если (BodyIndexToAdd != INDEX_NONE)
1633         Вызывает ShowBody(BodyIndexToAdd)
```

<a id="sym-1076382"></a>

## FPhysicsAssetEditorSharedData::UpdateNoCollisionBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1640 · function

```
void FPhysicsAssetEditorSharedData::UpdateNoCollisionBodies()
```

AST · строки 1640–1681

```
1642 Вызывает NoCollisionBodies.Empty()
1644 Объявляет — int32 SelectedBodyIndex = INDEX_NONE;
1646 Если (const FPhysicsAssetEditorSharedData::FSelection* const SelectedBodyOrPrimitive = GetSelectedBodyOrPrimitive())
1648   Записывает в SelectedBodyIndex значение SelectedBodyOrPrimitive->Index
1652 Цикл — for (int32 i = 0; i <PhysicsAsset->SkeletalBodySetups.Num(); ++i)
1654   Если (!ensure(PhysicsAsset->SkeletalBodySetups[i]))
1656     Переходит к следующей итерации — continue;
1659   Если ((SelectedBodyIndex == INDEX_NONE) || (PhysicsAsset->SkeletalBodySetups[i]->DefaultInstance.GetCollisionEnabled() == ECollisionEnabled::NoCollision))
1663     Вызывает NoCollisionBodies.Add(i)
1665   Иначе
1665     Если (i != SelectedBodyIndex)
1667       Если (!ensure(PhysicsAsset->SkeletalBodySetups[SelectedBodyIndex]))
1669         Переходит к следующей итерации — continue;
1672       Объявляет — FRigidBodyIndexPair Key(i, SelectedBodyIndex);
1674       Если (PhysicsAsset->SkeletalBodySetups[SelectedBodyIndex]->DefaultInstance.GetCollisionEnabled() == ECollisionEnabled::NoCollision || PhysicsAsset->CollisionDisableTable.Find(Key))
1677         Вызывает NoCollisionBodies.Add(i)
```

<a id="sym-1076383"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1683 · function

```
void FPhysicsAssetEditorSharedData::ClearSelectedConstraints()
```

AST · строки 1683–1695

```
1685 Если (InsideSelChange)
1687   Завершает вызов без значения
1690 Вызывает ClearSelected()
1692 Операция — ++InsideSelChange
1693 Вызывает BroadcastPreviewChanged()
1694 Операция — --InsideSelChange
```

<a id="sym-1076384"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1697 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedConstraints(const int32 ConstraintIndex,const bool bSelected)
```

Передаёт управление ModifySelectedConstraints с аргументами TArray<int32>{ ConstraintIndex }, bSelected. Сам вызов записан как отдельная инструкция.

AST · строки 1697–1700

```
1699 Вызывает ModifySelectedConstraints(TArray<int32>{ ConstraintIndex }, bSelected)
```

<a id="sym-1076385"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1702 · function

```
void FPhysicsAssetEditorSharedData::ModifySelectedConstraints(const TArray<int32> & ConstraintsIndices,const bool bSelected)
```

AST · строки 1702–1705

```
1704 Вызывает ModifySelected(MakeConstraintSelection(ConstraintsIndices), bSelected)
```

<a id="sym-1076386"></a>

## FPhysicsAssetEditorSharedData::SetSelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1707 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedConstraints(const TArray<int32> & ConstraintsIndices)
```

AST · строки 1707–1710

```
1709 Вызывает SetSelected(MakeConstraintSelection(ConstraintsIndices))
```

<a id="sym-1076387"></a>

## FPhysicsAssetEditorSharedData::IsConstraintSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1712 · function

```
bool FPhysicsAssetEditorSharedData::IsConstraintSelected(const int32 ConstraintIndex) const
```

AST · строки 1712–1715

```
1714 Возвращает SelectedObjects->SelectedElements().Contains(MakeConstraintSelection(ConstraintIndex))
```

<a id="sym-1076388"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetweenSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1717 · function

```
void FPhysicsAssetEditorSharedData::SetCollisionBetweenSelected(const bool bEnableCollision)
```

AST · строки 1717–1742

```
1719 Если (bRunningSimulation || UniqueSelectionReferencingBodies().IsEmpty())
1721   Завершает вызов без значения
1724 Вызывает PhysicsAsset->Modify()
1726 Вызывает ForEachUniquePair(UniqueSelectionReferencingBodies(), [PhysicsAsset = PhysicsAsset, bEnableCollision](const FSelection& Lhs, const FSelection& Rhs) { if (bEnableCollision) { PhysicsAsset->EnableCollision(Lhs.Index, Rhs.Index); } else { PhysicsAsset->DisableCollision(Lhs.Index, Rhs.Index); } })
1738 Вызывает UpdateNoCollisionBodies()
1739 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
1740 Вызывает InitializeOverlappingBodyPairs()
1741 Вызывает BroadcastPreviewChanged()
```

<a id="sym-1076389"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetweenSelected::__anona509a2aa0b02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1727 · function

```
FPhysicsAssetEditorSharedData::SetCollisionBetweenSelected::__anona509a2aa0b02(const FSelection& Lhs, const FSelection& Rhs)
```

Лямбда AST · строки 1727–1736

```
1726 Захват лямбды — [PhysicsAsset = PhysicsAsset, bEnableCollision]
1728 Если (bEnableCollision)
1730   Вызывает PhysicsAsset->EnableCollision(Lhs.Index, Rhs.Index)
1732 Иначе
1734   Вызывает PhysicsAsset->DisableCollision(Lhs.Index, Rhs.Index)
```

<a id="sym-1076390"></a>

## FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1744 · function

```
bool FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelected(bool bEnableCollision) const
```

AST · строки 1744–1762

```
1746 Если (bRunningSimulation || UniqueSelectionReferencingBodies().IsEmpty())
1748   Возвращает false
1751 Объявляет — bool bResult = false;
1753 Вызывает ForEachUniquePair(UniqueSelectionReferencingBodies(), [PhysicsAsset = PhysicsAsset, bEnableCollision, &bResult](const FSelection& Lhs, const FSelection& Rhs) { if (PhysicsAsset->IsCollisionEnabled(Lhs.Index, Rhs.Index) != bEnableCollision) { bResult = true; } })
1761 Возвращает bResult
```

<a id="sym-1076391"></a>

## FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelected::__anona509a2aa0c02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1754 · function

```
FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelected::__anona509a2aa0c02(const FSelection& Lhs, const FSelection& Rhs)
```

Лямбда AST · строки 1754–1759

```
1753 Захват лямбды — [PhysicsAsset = PhysicsAsset, bEnableCollision, &bResult]
1755 Если (PhysicsAsset->IsCollisionEnabled(Lhs.Index, Rhs.Index) != bEnableCollision)
1757   Записывает в bResult значение true
```

<a id="sym-1076392"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetweenSelectedAndAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1764 · function

```
void FPhysicsAssetEditorSharedData::SetCollisionBetweenSelectedAndAll(bool bEnableCollision)
```

AST · строки 1764–1795

```
1766 Объявляет — FPhysicsAssetEditorSharedData::SelectionUniqueRange SelectedRange = UniqueSelectionReferencingBodies();
1768 Если (bRunningSimulation || SelectedRange.IsEmpty())
1770   Завершает вызов без значения
1773 Вызывает PhysicsAsset->Modify()
1775 Перебор — for(const FSelection& Selection : SelectedRange)
1777   Цикл — for(int32 j = 0; j < PhysicsAsset->SkeletalBodySetups.Num(); ++j)
1779     Если (bEnableCollision)
1781       Вызывает PhysicsAsset->EnableCollision(Selection.Index, j)
1783     Иначе
1785       Вызывает PhysicsAsset->DisableCollision(Selection.Index, j)
1791 Вызывает UpdateNoCollisionBodies()
1792 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
1793 Вызывает InitializeOverlappingBodyPairs()
1794 Вызывает BroadcastPreviewChanged()
```

<a id="sym-1076393"></a>

## FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelectedAndAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1797 · function

```
bool FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelectedAndAll(bool bEnableCollision) const
```

AST · строки 1797–1814

```
1799 Если (!bRunningSimulation)
1801   Перебор — for (const FSelection& SelectedBody : UniqueSelectionReferencingBodies())
1803     Цикл — for (int32 j = 0; j < PhysicsAsset->SkeletalBodySetups.Num(); ++j)
1805       Если (PhysicsAsset->IsCollisionEnabled(SelectedBody.Index, j) != bEnableCollision)
1807         Возвращает true
1813 Возвращает false
```

<a id="sym-1076394"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetween

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1816 · function

```
void FPhysicsAssetEditorSharedData::SetCollisionBetween(int32 Body1Index,int32 Body2Index,bool bEnableCollision)
```

AST · строки 1816–1843

```
1818 Если (bRunningSimulation)
1820   Завершает вызов без значения
1823 Вызывает PhysicsAsset->Modify()
1825 Если (Body1Index != INDEX_NONE && Body2Index != INDEX_NONE && Body1Index != Body2Index)
1827   Если (bEnableCollision)
1829     Вызывает PhysicsAsset->EnableCollision(Body1Index, Body2Index)
1831   Иначе
1833     Вызывает PhysicsAsset->DisableCollision(Body1Index, Body2Index)
1836   Вызывает UpdateNoCollisionBodies()
1837   Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
1838   Вызывает UpdateOverlappingBodyPairs(Body1Index)
1839   Вызывает UpdateOverlappingBodyPairs(Body2Index)
1842 Вызывает BroadcastPreviewChanged()
```

<a id="sym-1076395"></a>

## FPhysicsAssetEditorSharedData::SetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1845 · function

```
void FPhysicsAssetEditorSharedData::SetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled)
```

AST · строки 1845–1860

```
1847 Если (bRunningSimulation)
1849   Завершает вызов без значения
1852 Вызывает PhysicsAsset->Modify()
1854 Перебор — for (const FSelection& SelectedBody : UniqueSelectionReferencingBodies())
1856   Вызывает PhysicsAsset->SetPrimitiveCollision(SelectedBody.GetIndex(), SelectedBody.GetPrimitiveType(), SelectedBody.GetPrimitiveIndex(), CollisionEnabled)
1859 Вызывает BroadcastPreviewChanged()
```

<a id="sym-1076396"></a>

## FPhysicsAssetEditorSharedData::CanSetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1862 · function

```
bool FPhysicsAssetEditorSharedData::CanSetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled) const
```

AST · строки 1862–1870

```
1864 Если (bRunningSimulation || UniqueSelectionReferencingBodies().IsEmpty())
1866   Возвращает false
1869 Возвращает true
```

<a id="sym-1076397"></a>

## FPhysicsAssetEditorSharedData::GetIsPrimitiveCollisionEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1872 · function

```
bool FPhysicsAssetEditorSharedData::GetIsPrimitiveCollisionEnabled(ECollisionEnabled::Type CollisionEnabled) const
```

AST · строки 1872–1883

```
1874 Перебор — for (const FSelection& Selection : SelectedPrimitives())
1876   Если (PhysicsAsset->GetPrimitiveCollision(Selection.GetIndex(), Selection.GetPrimitiveType(), Selection.GetPrimitiveIndex()) == CollisionEnabled)
1878     Возвращает true
1882 Возвращает false
```

<a id="sym-1076398"></a>

## FPhysicsAssetEditorSharedData::SetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1885 · function

```
void FPhysicsAssetEditorSharedData::SetPrimitiveContributeToMass(bool bContributeToMass)
```

AST · строки 1885–1891

```
1887 Перебор — for (const FSelection& Selection : SelectedPrimitives())
1889   Вызывает PhysicsAsset->SetPrimitiveContributeToMass(Selection.Index, Selection.GetPrimitiveType(), Selection.PrimitiveIndex, bContributeToMass)
```

<a id="sym-1076399"></a>

## FPhysicsAssetEditorSharedData::CanSetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1893 · function

```
bool FPhysicsAssetEditorSharedData::CanSetPrimitiveContributeToMass() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1893–1896

```
1895 Возвращает true
```

<a id="sym-1076400"></a>

## FPhysicsAssetEditorSharedData::GetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1898 · function

```
bool FPhysicsAssetEditorSharedData::GetPrimitiveContributeToMass() const
```

AST · строки 1898–1909

```
1900 Перебор — for (const FSelection& Selection : SelectedPrimitives())
1902   Если (PhysicsAsset->GetPrimitiveContributeToMass(Selection.Index, Selection.GetPrimitiveType(), Selection.PrimitiveIndex))
1904     Возвращает true
1908 Возвращает false
```

<a id="sym-1076401"></a>

## ConvertPhysicsAssetGeomTypeToAggCollisionShapeType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1911 · function

```
EAggCollisionShape::Type ConvertPhysicsAssetGeomTypeToAggCollisionShapeType(EPhysAssetFitGeomType PhysicsAssetGeomType)
```

AST · строки 1911–1927

```
1913 Выбор ветви — switch (PhysicsAssetGeomType)
1915   Ветка EPhysAssetFitGeomType::EFG_Box
1915     Возвращает EAggCollisionShape::Type::Box
1916   Ветка EPhysAssetFitGeomType::EFG_Sphyl
1916     Возвращает EAggCollisionShape::Type::Sphyl
1917   Ветка EPhysAssetFitGeomType::EFG_Sphere
1917     Возвращает EAggCollisionShape::Type::Sphere
1918   Ветка EPhysAssetFitGeomType::EFG_TaperedCapsule
1918     Возвращает EAggCollisionShape::Type::TaperedCapsule
1919   Ветка EPhysAssetFitGeomType::EFG_SingleConvexHull
1919     Возвращает EAggCollisionShape::Type::Convex
1920   Ветка EPhysAssetFitGeomType::EFG_MultiConvexHull
1920     Возвращает EAggCollisionShape::Type::Convex
1921   Ветка EPhysAssetFitGeomType::EFG_LevelSet
1921     Возвращает EAggCollisionShape::Type::LevelSet
1922   Ветка EPhysAssetFitGeomType::EFG_SkinnedLevelSet
1922     Возвращает EAggCollisionShape::Type::SkinnedLevelSet
1923   Ветка EPhysAssetFitGeomType::EFG_MLLevelSet
1923     Возвращает EAggCollisionShape::Type::MLLevelSet
1924   Ветка EPhysAssetFitGeomType::EFG_SkinnedTriangleMesh
1924     Возвращает EAggCollisionShape::Type::SkinnedTriangleMesh
1925   Ветка default
1925     Возвращает EAggCollisionShape::Type::Unknown
```

<a id="sym-1076402"></a>

## ConvertAggCollisionShapeTypeToPhysicsAssetGeomType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1929 · function

```
EPhysAssetFitGeomType ConvertAggCollisionShapeTypeToPhysicsAssetGeomType(const EAggCollisionShape::Type AggCollisionShapeType)
```

AST · строки 1929–1944

```
1931 Выбор ветви — switch (AggCollisionShapeType)
1933   Ветка EAggCollisionShape::Type::Box
1933     Возвращает EPhysAssetFitGeomType::EFG_Box
1934   Ветка EAggCollisionShape::Type::Sphyl
1934     Возвращает EPhysAssetFitGeomType::EFG_Sphyl
1935   Ветка EAggCollisionShape::Type::Sphere
1935     Возвращает EPhysAssetFitGeomType::EFG_Sphere
1936   Ветка EAggCollisionShape::Type::TaperedCapsule
1936     Возвращает EPhysAssetFitGeomType::EFG_TaperedCapsule
1937   Ветка EAggCollisionShape::Type::Convex
1937     Возвращает EPhysAssetFitGeomType::EFG_SingleConvexHull
1938   Ветка EAggCollisionShape::Type::LevelSet
1938     Возвращает EPhysAssetFitGeomType::EFG_LevelSet
1939   Ветка EAggCollisionShape::Type::SkinnedLevelSet
1939     Возвращает EPhysAssetFitGeomType::EFG_SkinnedLevelSet
1940   Ветка EAggCollisionShape::Type::MLLevelSet
1940     Возвращает EPhysAssetFitGeomType::EFG_MLLevelSet
1941   Ветка EAggCollisionShape::Type::SkinnedTriangleMesh
1941     Возвращает EPhysAssetFitGeomType::EFG_SkinnedTriangleMesh
1942   Ветка default
1942     Возвращает EPhysAssetFitGeomType(INDEX_NONE)
```

<a id="sym-1076403"></a>

## FPhysicsAssetEditorSharedData::AutoNameAllPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1947 · function

```
void FPhysicsAssetEditorSharedData::AutoNameAllPrimitives(int32 BodyIndex,EPhysAssetFitGeomType PrimitiveType)
```

AST · строки 1947–1950

```
1949 Вызывает AutoNameAllPrimitives(BodyIndex, ConvertPhysicsAssetGeomTypeToAggCollisionShapeType(PrimitiveType))
```

<a id="sym-1076404"></a>

## FPhysicsAssetEditorSharedData::AutoNameAllPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 1952 · function

```
void FPhysicsAssetEditorSharedData::AutoNameAllPrimitives(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType)
```

AST · строки 1952–1998

```
1954 Если (!PhysicsAsset || !PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
1956   Завершает вызов без значения
1959 Если (UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex])
1961   Объявляет — int32 PrimitiveCount = 0;
1962   Выбор ветви — switch (PrimitiveType)
1964     Ветка EAggCollisionShape::Sphere
1965       Записывает в PrimitiveCount значение BodySetup->AggGeom.SphereElems.Num()
1966       Выходит из ближайшего цикла или switch — break;
1967     Ветка EAggCollisionShape::Box
1968       Записывает в PrimitiveCount значение BodySetup->AggGeom.BoxElems.Num()
1969       Выходит из ближайшего цикла или switch — break;
1970     Ветка EAggCollisionShape::Sphyl
1971       Записывает в PrimitiveCount значение BodySetup->AggGeom.SphylElems.Num()
1972       Выходит из ближайшего цикла или switch — break;
1973     Ветка EAggCollisionShape::Convex
1974       Записывает в PrimitiveCount значение BodySetup->AggGeom.ConvexElems.Num()
1975       Выходит из ближайшего цикла или switch — break;
1976     Ветка EAggCollisionShape::TaperedCapsule
1977       Записывает в PrimitiveCount значение BodySetup->AggGeom.TaperedCapsuleElems.Num()
1978       Выходит из ближайшего цикла или switch — break;
1979     Ветка EAggCollisionShape::LevelSet
1980       Записывает в PrimitiveCount значение BodySetup->AggGeom.LevelSetElems.Num()
1981       Выходит из ближайшего цикла или switch — break;
1982     Ветка EAggCollisionShape::SkinnedLevelSet
1983       Записывает в PrimitiveCount значение BodySetup->AggGeom.SkinnedLevelSetElems.Num()
1984       Выходит из ближайшего цикла или switch — break;
1985     Ветка EAggCollisionShape::MLLevelSet
1986       Записывает в PrimitiveCount значение BodySetup->AggGeom.MLLevelSetElems.Num()
1987       Выходит из ближайшего цикла или switch — break;
1988     Ветка EAggCollisionShape::SkinnedTriangleMesh
1989       Записывает в PrimitiveCount значение BodySetup->AggGeom.SkinnedTriangleMeshElems.Num()
1990       Выходит из ближайшего цикла или switch — break;
1993   Цикл — for (int32 PrimitiveIndex = 0; PrimitiveIndex < PrimitiveCount; PrimitiveIndex++)
1995     Вызывает AutoNamePrimitive(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-1076405"></a>

## FPhysicsAssetEditorSharedData::AutoNamePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2000 · function

```
void FPhysicsAssetEditorSharedData::AutoNamePrimitive(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType,int32 PrimitiveIndex)
```

AST · строки 2000–2059

```
2002 Если (!PhysicsAsset || !PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
2004   Завершает вызов без значения
2007 Если (UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex])
2009   Объявляет — auto SetElementName = [BodySetup, PrimitiveType, &PrimitiveIndex](auto& GeometryCollection, const TCHAR* NamePostfixText) { if (PrimitiveIndex == INDEX_NONE) { PrimitiveIndex = GeometryCollection.Num() - 1; } if (GeometryCollection.IsValidIndex(PrimitiveIndex)) { FName PrimitiveName(FString::Printf(TEXT("%s_%s"), *BodySetup->BoneName.ToString(), NamePostfixText)); GeometryCollection[PrimitiveIndex].SetName(PrimitiveName); } };
2022   Если (PrimitiveType == EAggCollisionShape::Sphere)
2024     Вызывает SetElementName(BodySetup->AggGeom.SphereElems, TEXT("sphere"))
2026   Иначе
2026     Если (PrimitiveType == EAggCollisionShape::Box)
2028       Вызывает SetElementName(BodySetup->AggGeom.BoxElems, TEXT("box"))
2030     Иначе
2030       Если (PrimitiveType == EAggCollisionShape::Sphyl)
2032         Вызывает SetElementName(BodySetup->AggGeom.SphylElems, TEXT("capsule"))
2034       Иначе
2034         Если (PrimitiveType == EAggCollisionShape::Convex)
2036           Вызывает SetElementName(BodySetup->AggGeom.ConvexElems, TEXT("convex"))
2038         Иначе
2038           Если (PrimitiveType == EAggCollisionShape::TaperedCapsule)
2040             Вызывает SetElementName(BodySetup->AggGeom.TaperedCapsuleElems, TEXT("tapered_capsule"))
2042           Иначе
2042             Если (PrimitiveType == EAggCollisionShape::LevelSet)
2044               Вызывает SetElementName(BodySetup->AggGeom.LevelSetElems, TEXT("level_set"))
2046             Иначе
2046               Если (PrimitiveType == EAggCollisionShape::SkinnedLevelSet)
2048                 Вызывает SetElementName(BodySetup->AggGeom.SkinnedLevelSetElems, TEXT("skinned_level_set"))
2050               Иначе
2050                 Если (PrimitiveType == EAggCollisionShape::MLLevelSet)
2052                   Вызывает SetElementName(BodySetup->AggGeom.MLLevelSetElems, TEXT("ml_level_set"))
2054                 Иначе
2054                   Если (PrimitiveType == EAggCollisionShape::SkinnedTriangleMesh)
2056                     Вызывает SetElementName(BodySetup->AggGeom.SkinnedTriangleMeshElems, TEXT("skinned_triangle_mesh"))
```

<a id="sym-1076406"></a>

## FPhysicsAssetEditorSharedData::AutoNamePrimitive::__anona509a2aa0d02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2010 · function

```
FPhysicsAssetEditorSharedData::AutoNamePrimitive::__anona509a2aa0d02(auto& GeometryCollection, const TCHAR* NamePostfixText)
```

Лямбда AST · строки 2010–2020

```
2009 Захват лямбды — [BodySetup, PrimitiveType, &PrimitiveIndex]
2011 Если (PrimitiveIndex == INDEX_NONE)
2013   Записывает в PrimitiveIndex значение GeometryCollection.Num() - 1
2015 Если (GeometryCollection.IsValidIndex(PrimitiveIndex))
2017   Объявляет — FName PrimitiveName(FString::Printf(TEXT("%s_%s"), *BodySetup->BoneName.ToString(), NamePostfixText));
2018   Вызывает GeometryCollection[PrimitiveIndex].SetName(PrimitiveName)
```

<a id="sym-1076407"></a>

## FPhysicsAssetEditorSharedData::CopySelectedBodiesAndConstraintsToClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2061 · function

```
void FPhysicsAssetEditorSharedData::CopySelectedBodiesAndConstraintsToClipboard(int32 & OutNumCopiedBodies,int32 & OutNumCopiedConstraints,int32 & OutNumCopiedDisabledCollisionPairs)
```

AST · строки 2061–2152

```
2063 Записывает в OutNumCopiedBodies значение 0
2064 Записывает в OutNumCopiedConstraints значение 0
2065 Записывает в OutNumCopiedDisabledCollisionPairs значение 0
2067 Если (PhysicsAsset)
2070   Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
2072   Объявляет — FStringOutputDevice Archive;
2073   Объявляет — const FExportObjectInnerContext Context;
2075   Объявляет — TSet<int32> ExportedBodyIndices;
2079   Записывает в OutNumCopiedBodies значение 0
2082   Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
2086     Если (!ExportedBodyIndices.Contains(Selection.Index))
2088       Вызывает ExportedBodyIndices.Add(Selection.Index)
2090       Если (USkeletalBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[Selection.Index])
2092         Вызывает UExporter::ExportToOutputDevice(&Context, BodySetup, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
2093         Операция — ++OutNumCopiedBodies
2101   Записывает в OutNumCopiedConstraints значение 0
2102   Объявляет — TSet<int32> ExportedConstraintIndices;
2105   Перебор — for (const FSelection& SelectedConstraint : SelectedConstraints())
2109     Если (!ExportedConstraintIndices.Contains(SelectedConstraint.Index))
2111       Вызывает ExportedConstraintIndices.Add(SelectedConstraint.Index)
2113       Если (UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[SelectedConstraint.Index])
2115         Вызывает UExporter::ExportToOutputDevice(&Context, ConstraintSetup, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
2116         Операция — ++OutNumCopiedConstraints
2124   Объявляет — auto ExportCollisionRelationships = [this, &Context, &Archive, &OutNumCopiedDisabledCollisionPairs](const int32 BodyIndexA, const int32 BodyIndexB) { if (!PhysicsAsset->IsCollisionEnabled(BodyIndexA, BodyIndexB)) { const USkeletalBodySetup* const BodySetupA = PhysicsAsset->SkeletalBodySetups[BodyIndexA]; const USkeletalBodySetup* const BodySetupB = PhysicsAsset->SkeletalBodySetups[BodyIndexB]; check(BodySetupA); check(BodySetupB); if (BodySetupA && BodySetupB) { UPhysicsAssetCollisionPair* const CollisionPair = NewObject<UPhysicsAssetCollisionPair>(); CollisionPair->Set(BodySetupA->BoneName, BodySetupB->BoneName); UExporter::ExportToOutputDevice(&Context, CollisionPair, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false); ++OutNumCopiedDisabledCollisionPairs; } } };
2145   Вызывает ForEachUniquePair(ExportedBodyIndices, ExportCollisionRelationships)
2149   Объявляет — FString ExportedText = Archive;
2150   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1076408"></a>

## FPhysicsAssetEditorSharedData::CopySelectedBodiesAndConstraintsToClipboard::__anona509a2aa0e02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2125 · function

```
FPhysicsAssetEditorSharedData::CopySelectedBodiesAndConstraintsToClipboard::__anona509a2aa0e02(const int32 BodyIndexA, const int32 BodyIndexB)
```

Лямбда AST · строки 2125–2143

```
2124 Захват лямбды — [this, &Context, &Archive, &OutNumCopiedDisabledCollisionPairs]
2126 Если (!PhysicsAsset->IsCollisionEnabled(BodyIndexA, BodyIndexB))
2128   Объявляет — const USkeletalBodySetup* const BodySetupA = PhysicsAsset->SkeletalBodySetups[BodyIndexA];
2129   Объявляет — const USkeletalBodySetup* const BodySetupB = PhysicsAsset->SkeletalBodySetups[BodyIndexB];
2131   Вызывает check(BodySetupA)
2132   Вызывает check(BodySetupB)
2134   Если (BodySetupA && BodySetupB)
2136     Объявляет — UPhysicsAssetCollisionPair* const CollisionPair = NewObject<UPhysicsAssetCollisionPair>();
2138     Вызывает CollisionPair->Set(BodySetupA->BoneName, BodySetupB->BoneName)
2139     Вызывает UExporter::ExportToOutputDevice(&Context, CollisionPair, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
2140     Операция — ++OutNumCopiedDisabledCollisionPairs
```

<a id="sym-1076409"></a>

## FSkeletalBodyAndConstraintSetupObjectTextFactory::FSkeletalBodyAndConstraintSetupObjectTextFactory

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2157 · function

```
FSkeletalBodyAndConstraintSetupObjectTextFactory::FSkeletalBodyAndConstraintSetupObjectTextFactory()
```

AST · строки 2157–2160

```
2158 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
2159 Пустое тело функции.
```

<a id="sym-1076410"></a>

## FSkeletalBodyAndConstraintSetupObjectTextFactory::CanCreateClass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2163 · function

```
bool FSkeletalBodyAndConstraintSetupObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 2163–2166

```
2165 Возвращает (InObjectClass->IsChildOf<USkeletalBodySetup>() || InObjectClass->IsChildOf<UPhysicsConstraintTemplate>() || InObjectClass->IsChildOf<UPhysicsAssetCollisionPair>())
```

<a id="sym-1076411"></a>

## FSkeletalBodyAndConstraintSetupObjectTextFactory::ProcessConstructedObject

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2168 · function

```
void FSkeletalBodyAndConstraintSetupObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 2168–2183

```
2170 Вызывает check(NewObject)
2171 Если (NewObject->IsA<USkeletalBodySetup>())
2173   Вызывает NewBodySetups.Add(Cast<USkeletalBodySetup>(NewObject))
2175 Иначе
2175   Если (NewObject->IsA<UPhysicsConstraintTemplate>())
2177     Вызывает NewConstraintTemplates.Add(Cast<UPhysicsConstraintTemplate>(NewObject))
2179   Иначе
2179     Если (NewObject->IsA<UPhysicsAssetCollisionPair>())
2181       Вызывает NewDisabledCollisionPairs.Add(Cast<UPhysicsAssetCollisionPair>(NewObject))
```

<a id="sym-1076412"></a>

## FPhysicsAssetEditorSharedData::CanPasteBodiesAndConstraintsFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2191 · function

```
bool FPhysicsAssetEditorSharedData::CanPasteBodiesAndConstraintsFromClipboard() const
```

AST · строки 2191–2197

```
2193 Объявляет — FString TextToImport;
2194 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2195 Объявляет — FSkeletalBodyAndConstraintSetupObjectTextFactory Factory;
2196 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1076413"></a>

## FPhysicsAssetEditorSharedData::PasteBodiesAndConstraintsFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2199 · function

```
void FPhysicsAssetEditorSharedData::PasteBodiesAndConstraintsFromClipboard(int32 & OutNumPastedBodies,int32 & OutNumPastedConstraints,int32 & OutNumPastedDisabledCollisionPairs)
```

AST · строки 2199–2328

```
2201 Записывает в OutNumPastedBodies значение 0
2202 Записывает в OutNumPastedConstraints значение 0
2203 Записывает в OutNumPastedDisabledCollisionPairs значение 0
2205 Если (PhysicsAsset)
2207   Объявляет — FString TextToImport;
2208   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2210   Если (!TextToImport.IsEmpty())
2212     Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Editor/PhysicsAssetEditor/Transient"), RF_Transient);
2213     Вызывает TempPackage->AddToRoot()
2215     Объявляет — TArray<int32> PastedBodyIndices;
2218     Объявляет — FSkeletalBodyAndConstraintSetupObjectTextFactory Factory;
2219     Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
2222     Если (Factory.NewBodySetups.Num() > 0 || Factory.NewConstraintTemplates.Num() > 0 || Factory.NewDisabledCollisionPairs.Num() > 0)
2224       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PhysicsAssetEditor", "PasteBodiesAndConstraintsFromClipboard", "Paste Bodies, Constraints And Disabled Collision Pairs From Clipboard"));
2226       Вызывает PhysicsAsset->Modify()
2229       Записывает в OutNumPastedBodies значение 0
2230       Перебор — for (USkeletalBodySetup* PastedBodySetup : Factory.NewBodySetups)
2233         Объявляет — int32 BodyIndex = PhysicsAsset->FindBodyIndex(PastedBodySetup->BoneName);
2234         Если (BodyIndex == INDEX_NONE)
2237           Объявляет — const FPhysAssetCreateParams& NewBodyData = GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams;
2238           Записывает в BodyIndex значение FPhysicsAssetUtils::CreateNewBody(PhysicsAsset, PastedBodySetup->BoneName, NewBodyData)
2241         Если (PhysicsAsset->SkeletalBodySetups.IsValidIndex(BodyIndex))
2243           Если (UBodySetup* TargetBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex])
2245             Вызывает check(TargetBodySetup->BoneName == PastedBodySetup->BoneName)
2246             Вызывает TargetBodySetup->Modify()
2247             Вызывает TargetBodySetup->CopyBodyPropertiesFrom(PastedBodySetup)
2248             Операция — ++OutNumPastedBodies
2250             Вызывает PastedBodyIndices.Add(BodyIndex)
2256       Записывает в OutNumPastedConstraints значение 0
2257       Перебор — for (const UPhysicsConstraintTemplate* PastedConstraintTemplate : Factory.NewConstraintTemplates)
2259         Объявляет — FName ConstraintUniqueName = PastedConstraintTemplate->DefaultInstance.JointName;
2262         Объявляет — const int32 ConstraintIndexByBones = PhysicsAsset->FindConstraintIndex(PastedConstraintTemplate->DefaultInstance.ConstraintBone1, PastedConstraintTemplate->DefaultInstance.ConstraintBone2);
2263         Объявляет — const int32 ConstraintIndexByJointName = PhysicsAsset->FindConstraintIndex(ConstraintUniqueName);
2266         Если (ConstraintIndexByBones != ConstraintIndexByJointName)
2268           Записывает в ConstraintUniqueName значение *MakeUniqueNewConstraintName()
2271         Объявляет — int32 ConstraintIndex = ConstraintIndexByBones;
2272         Если (ConstraintIndex == INDEX_NONE)
2275           Записывает в ConstraintIndex значение FPhysicsAssetUtils::CreateNewConstraint(PhysicsAsset, ConstraintUniqueName)
2278         Если (PhysicsAsset->ConstraintSetup.IsValidIndex(ConstraintIndex))
2280           Если (UPhysicsConstraintTemplate* TargetConstraintTemplate = PhysicsAsset->ConstraintSetup[ConstraintIndex])
2282             Вызывает TargetConstraintTemplate->Modify()
2285             Объявляет — FConstraintInstance ExistingInstance = TargetConstraintTemplate->DefaultInstance;
2287             Вызывает TargetConstraintTemplate->DefaultInstance.CopyConstraintParamsFrom(&PastedConstraintTemplate->DefaultInstance)
2289             Записывает в TargetConstraintTemplate->DefaultInstance.JointName значение ConstraintUniqueName
2290             Записывает в TargetConstraintTemplate->DefaultInstance.ConstraintIndex значение ConstraintIndex
2291             Записывает в TargetConstraintTemplate->DefaultInstance.ConstraintHandle значение ExistingInstance.ConstraintHandle
2292             Вызывает TargetConstraintTemplate->UpdateProfileInstance()
2293             Операция — ++OutNumPastedConstraints
2299       Вызывает ForEachUniquePair(PastedBodyIndices, [this](const int32 BodyIndexA, const int32 BodyIndexB) { PhysicsAsset->EnableCollision(BodyIndexA, BodyIndexB); })
2305       Перебор — for (UPhysicsAssetCollisionPair* const CollisionPair : Factory.NewDisabledCollisionPairs)
2307         Объявляет — const int32 BodyIndexA = PhysicsAsset->FindBodyIndex(CollisionPair->BoneNameA);
2308         Объявляет — const int32 BodyIndexB = PhysicsAsset->FindBodyIndex(CollisionPair->BoneNameB);
2310         Если ((BodyIndexA != INDEX_NONE) && (BodyIndexB != INDEX_NONE))
2312           Вызывает PhysicsAsset->DisableCollision(BodyIndexA, BodyIndexB)
2313           Операция — ++OutNumPastedDisabledCollisionPairs
2319     Вызывает TempPackage->RemoveFromRoot()
2321     Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
2322     Вызывает ClearSelectedBody()
2323     Вызывает ClearSelectedConstraints()
2324     Вызывает BroadcastPreviewChanged()
2325     Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1076414"></a>

## FPhysicsAssetEditorSharedData::PasteBodiesAndConstraintsFromClipboard::__anona509a2aa0f02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2300 · function

```
FPhysicsAssetEditorSharedData::PasteBodiesAndConstraintsFromClipboard::__anona509a2aa0f02(const int32 BodyIndexA, const int32 BodyIndexB)
```

Лямбда AST · строки 2300–2302

```
2299 Захват лямбды — [this]
2301 Вызывает PhysicsAsset->EnableCollision(BodyIndexA, BodyIndexB)
```

<a id="sym-1076415"></a>

## FPhysicsAssetEditorSharedData::CopySelectedShapesToClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2329 · function

```
void FPhysicsAssetEditorSharedData::CopySelectedShapesToClipboard(int32 & OutNumCopiedShapes,int32 & OutNumBodiesCopiedFrom)
```

AST · строки 2329–2370

```
2331 Записывает в OutNumCopiedShapes значение 0
2332 Записывает в OutNumBodiesCopiedFrom значение 0
2333 Если (PhysicsAsset)
2336   Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
2339   Объявляет — USkeletalBodySetup* NewBodySetup = NewObject<USkeletalBodySetup>();
2340   Вызывает NewBodySetup->AddToRoot()
2342   Объявляет — TSet<int32> SelectedBodyIndices;
2343   Перебор — for (const FSelection& Selection : SelectedPrimitives())
2345     Если (const USkeletalBodySetup* OldBodySetup = PhysicsAsset->SkeletalBodySetups[Selection.Index])
2347       Если (NewBodySetup->AddCollisionElemFrom(OldBodySetup->AggGeom, Selection.GetPrimitiveType(), Selection.GetPrimitiveIndex()))
2349         Вызывает SelectedBodyIndices.Add(Selection.Index)
2350         Операция — ++OutNumCopiedShapes
2354   Записывает в OutNumBodiesCopiedFrom значение SelectedBodyIndices.Num()
2358   Если (OutNumCopiedShapes > 0)
2360     Объявляет — FStringOutputDevice Archive;
2361     Объявляет — const FExportObjectInnerContext Context;
2362     Вызывает UExporter::ExportToOutputDevice(&Context, NewBodySetup, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false)
2363     Объявляет — FString ExportedText = Archive;
2364     Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
2368   Вызывает NewBodySetup->RemoveFromRoot()
```

<a id="sym-1076416"></a>

## FPhysicsAssetEditorSharedData::CanPasteShapesFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2372 · function

```
bool FPhysicsAssetEditorSharedData::CanPasteShapesFromClipboard() const
```

AST · строки 2372–2378

```
2374 Объявляет — FString TextToImport;
2375 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2376 Объявляет — FBodySetupObjectTextFactory Factory;
2377 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1076417"></a>

## FPhysicsAssetEditorSharedData::PasteShapesFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2380 · function

```
void FPhysicsAssetEditorSharedData::PasteShapesFromClipboard(int32 & OutNumPastedShapes,int32 & OutNumBodiesPastedInto)
```

AST · строки 2380–2432

```
2382 Записывает в OutNumPastedShapes значение 0
2383 Записывает в OutNumBodiesPastedInto значение 0
2384 Если (PhysicsAsset)
2386   Объявляет — FString TextToImport;
2387   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
2388   Если (!TextToImport.IsEmpty())
2390     Объявляет — UPackage* TempPackage = NewObject<UPackage>(nullptr, TEXT("/Engine/Editor/PhysicsAssetEditor/Transient"), RF_Transient);
2391     Вызывает TempPackage->AddToRoot()
2394     Объявляет — FBodySetupObjectTextFactory Factory;
2395     Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, TextToImport)
2398     Если (Factory.NewBodySetups.Num() > 0 && !UniqueSelectionReferencingBodies().IsEmpty())
2400       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PhysicsAssetEditor", "PasteShapesFromClipboard", "Paste Shapes From Clipboard"));
2404       Объявляет — TSet<int32> PastedBodyIndices;
2405       Перебор — for (const UBodySetup* NewBodySetup : Factory.NewBodySetups)
2407         Обновляет OutNumPastedShapes операцией += с NewBodySetup->AggGeom.GetElementCount()
2408         Перебор — for (const FSelection& SelectedBody : UniqueSelectionReferencingBodies())
2410           Если (!PastedBodyIndices.Contains(SelectedBody.Index))
2412             Вызывает PastedBodyIndices.Add(SelectedBody.Index)
2413             Если (USkeletalBodySetup* TargetBodySetup = PhysicsAsset->SkeletalBodySetups[SelectedBody.Index])
2415               Вызывает TargetBodySetup->Modify()
2416               Вызывает TargetBodySetup->AddCollisionFrom(NewBodySetup->AggGeom)
2417               Операция — ++OutNumBodiesPastedInto
2426     Вызывает TempPackage->RemoveFromRoot()
2427     Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
2428     Вызывает BroadcastPreviewChanged()
2429     Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1076418"></a>

## FPhysicsAssetEditorSharedData::CopyBodyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2434 · function

```
void FPhysicsAssetEditorSharedData::CopyBodyProperties()
```

AST · строки 2434–2438

```
2436 Вызывает check(UniqueSelectionReferencingBodies().Num() == 1)
2437 Вызывает CopyToClipboard(SharedDataConstants::BodyType, PhysicsAsset->SkeletalBodySetups[GetSelectedBodyOrPrimitive()->Index])
```

<a id="sym-1076419"></a>

## FPhysicsAssetEditorSharedData::PasteBodyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2440 · function

```
void FPhysicsAssetEditorSharedData::PasteBodyProperties()
```

AST · строки 2440–2481

```
2443 Если (bRunningSimulation)
2445   Завершает вызов без значения
2448 Объявляет — UPhysicsAsset* SourceAsset = nullptr;
2449 Объявляет — UObject* SourceBodySetup = nullptr;
2450 Объявляет — int32 SourceBodyIndex = 0;
2452 Если (!PasteFromClipboard(SharedDataConstants::BodyType, SourceAsset, SourceBodySetup))
2454   Завершает вызов без значения
2457 Объявляет — const UBodySetup* CopiedBodySetup = Cast<UBodySetup>(SourceBodySetup);
2460 Если (CopiedBodySetup == NULL)
2462   Завершает вызов без значения
2465 Если (!UniqueSelectionReferencingBodies().IsEmpty())
2467   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("PhysicsAssetEditor", "PasteBodyProperties", "Paste Body Properties") );
2469   Вызывает PhysicsAsset->Modify()
2471   Перебор — for (const FSelection& Selection : UniqueSelectionReferencingBodies())
2473     Объявляет — UBodySetup* const ToBodySetup = PhysicsAsset->SkeletalBodySetups[Selection.Index];
2474     Вызывает ToBodySetup->Modify()
2475     Вызывает ToBodySetup->CopyBodyPropertiesFrom(CopiedBodySetup)
2478   Вызывает ClearSelectedBody()
2479   Вызывает BroadcastPreviewChanged()
```

<a id="sym-1076420"></a>

## FPhysicsAssetEditorSharedData::CopyBodyName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2483 · function

```
void FPhysicsAssetEditorSharedData::CopyBodyName()
```

AST · строки 2483–2487

```
2485 Вызывает check(UniqueSelectionReferencingBodies().Num() == 1)
2486 Вызывает FPlatformApplicationMisc::ClipboardCopy(*PhysicsAsset->SkeletalBodySetups[GetSelectedBodyOrPrimitive()->Index]->BoneName.ToString())
```

<a id="sym-1076421"></a>

## FPhysicsAssetEditorSharedData::WeldSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2489 · function

```
bool FPhysicsAssetEditorSharedData::WeldSelectedBodies(bool bWeld)
```

AST · строки 2489–2637

```
2491 Объявляет — bool bCanWeld = false;
2492 Если (bRunningSimulation)
2494   Возвращает false
2497 Если (UniqueSelectionReferencingBodies().Num() <= 1)
2499   Возвращает false
2502 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
2503 Если (EditorSkelMesh == nullptr)
2505   Возвращает false
2509 Объявляет — int BodyIndex0 = 0;
2510 Объявляет — int BodyIndex1 = INDEX_NONE;
2512 Цикл — for(int SelectedIndex = 0, SelectedCount = SelectedObjects->Num(); SelectedIndex < SelectedCount; ++SelectedIndex)
2514   Объявляет — const FSelection& SelectedElement = SelectedObjects->GetSelectedAt(SelectedIndex);
2516   Если (SelectedElement.HasType(FPhysicsAssetEditorSelectedElement::Body))
2518     Если (SelectedObjects->GetSelectedAt(BodyIndex0).Index == SelectedElement.Index)
2520       Переходит к следующей итерации — continue;
2523     Если (BodyIndex1 == INDEX_NONE)
2525       Записывает в BodyIndex1 значение SelectedIndex
2527     Иначе
2529       Если (SelectedObjects->GetSelectedAt(BodyIndex1).Index != SelectedElement.Index)
2531         Возвращает false
2538 Если (BodyIndex1 == INDEX_NONE)
2540   Возвращает false
2543 Вызывает check(SelectedObjects->IsValidIndex(BodyIndex0))
2544 Вызывает check(SelectedObjects->IsValidIndex(BodyIndex1))
2546 Объявляет — const FSelection& Body0 = SelectedObjects->GetSelectedAt(BodyIndex0);
2547 Объявляет — const FSelection& Body1 = SelectedObjects->GetSelectedAt(BodyIndex1);
2549 Объявляет — FName Bone0Name = PhysicsAsset->SkeletalBodySetups[Body0.Index]->BoneName;
2550 Объявляет — int32 Bone0Index = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(Bone0Name);
2551 Вызывает check(Bone0Index != INDEX_NONE)
2553 Объявляет — FName Bone1Name = PhysicsAsset->SkeletalBodySetups[Body1.Index]->BoneName;
2554 Объявляет — int32 Bone1Index = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(Bone1Name);
2555 Вызывает check(Bone1Index != INDEX_NONE)
2557 Объявляет — int32 Bone0ParentIndex = EditorSkelMesh->GetRefSkeleton().GetParentIndex(Bone0Index);
2558 Объявляет — int32 Bone1ParentIndex = EditorSkelMesh->GetRefSkeleton().GetParentIndex(Bone1Index);
2560 Объявляет — int ParentBodyIndex = INDEX_NONE;
2561 Объявляет — int ChildBodyIndex = INDEX_NONE;
2562 Объявляет — FName ParentBoneName;
2563 Объявляет — EAggCollisionShape::Type ParentPrimitiveType = EAggCollisionShape::Unknown;
2564 Объявляет — EAggCollisionShape::Type ChildPrimitiveType = EAggCollisionShape::Unknown;
2565 Объявляет — int32 ParentPrimitiveIndex = INDEX_NONE;
2566 Объявляет — int32 ChildPrimitiveIndex = INDEX_NONE;
2568 Если (PhysicsAsset->FindControllingBodyIndex(EditorSkelMesh, Bone1ParentIndex) == Body0.GetIndex())
2570   Записывает в ParentBodyIndex значение Body0.GetIndex()
2571   Записывает в ParentBoneName значение Bone0Name
2572   Записывает в ChildBodyIndex значение Body1.GetIndex()
2573   Записывает в ParentPrimitiveType значение Body0.GetPrimitiveType()
2574   Записывает в ChildPrimitiveType значение Body1.GetPrimitiveType()
2575   Записывает в ParentPrimitiveIndex значение Body0.GetPrimitiveIndex()
2577   Записывает в ChildPrimitiveIndex значение Body1.GetPrimitiveIndex() + PhysicsAsset->SkeletalBodySetups[Body0.Index]->AggGeom.GetElementCount(ChildPrimitiveType)
2579   Записывает в bCanWeld значение true
2580 Иначе
2580   Если (PhysicsAsset->FindControllingBodyIndex(EditorSkelMesh, Bone0ParentIndex) == Body1.GetIndex())
2582     Записывает в ParentBodyIndex значение Body1.GetIndex()
2583     Записывает в ParentBoneName значение Bone1Name
2584     Записывает в ChildBodyIndex значение Body0.GetIndex()
2585     Записывает в ParentPrimitiveType значение Body1.GetPrimitiveType()
2586     Записывает в ChildPrimitiveType значение Body0.GetPrimitiveType()
2587     Записывает в ParentPrimitiveIndex значение Body1.GetPrimitiveIndex()
2589     Записывает в ChildPrimitiveIndex значение Body0.GetPrimitiveIndex() + PhysicsAsset->SkeletalBodySetups[Body1.GetIndex()]->AggGeom.GetElementCount(ChildPrimitiveType)
2591     Записывает в bCanWeld значение true
2595 Если (bWeld == false)
2597   Возвращает bCanWeld
2600 Вызывает check(ParentBodyIndex != INDEX_NONE)
2601 Вызывает check(ChildBodyIndex != INDEX_NONE)
2604 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "WeldBodies", "Weld Bodies") );
2607 Вызывает PhysicsAsset->Modify()
2610 Вызывает PhysicsAsset->SkeletalBodySetups[ParentBodyIndex]->Modify()
2611 Вызывает PhysicsAsset->SkeletalBodySetups[ChildBodyIndex]->Modify()
2614 Объявляет — TArray<int32> Constraints;
2615 Вызывает PhysicsAsset->BodyFindConstraints(ChildBodyIndex, Constraints)
2617 Цикл — for (int32 i = 0; i <Constraints.Num(); ++i)
2619   Объявляет — int32 ConstraintIndex = Constraints[i];
2620   Вызывает PhysicsAsset->ConstraintSetup[ConstraintIndex]->Modify()
2624 Вызывает FPhysicsAssetUtils::WeldBodies(PhysicsAsset, ParentBodyIndex, ChildBodyIndex, EditorSkelComp)
2628 Вызывает BroadcastHierarchyChanged()
2630 Объявляет — const int32 BodyIndex = PhysicsAsset->FindBodyIndex(ParentBoneName);
2633 Вызывает SetSelectedPrimitives({ MakePrimitiveSelection(BodyIndex, ParentPrimitiveType, ParentPrimitiveIndex), MakePrimitiveSelection(BodyIndex, ChildPrimitiveType, ChildPrimitiveIndex) })
2635 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
2636 Возвращает true
```

<a id="sym-1076422"></a>

## FPhysicsAssetEditorSharedData::ModifySelectionInternal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2639 · function

```
bool FPhysicsAssetEditorSharedData::ModifySelectionInternal(TFunctionRef<bool (void)> SelectionOperation)
```

AST · строки 2639–2654

```
2641 Если (!InsideSelChange && SelectionOperation())
2643   Вызывает BroadcastSelectionChanged()
2644   Вызывает UpdateNoCollisionBodies()
2646   Операция — ++InsideSelChange
2647   Вызывает BroadcastPreviewChanged()
2648   Операция — --InsideSelChange
2650   Возвращает true
2653 Возвращает false
```

<a id="sym-1076423"></a>

## FPhysicsAssetEditorSharedData::InitConstraintSetup

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2656 · function

```
void FPhysicsAssetEditorSharedData::InitConstraintSetup(UPhysicsConstraintTemplate * ConstraintSetup,int32 ChildBodyIndex,int32 ParentBodyIndex)
```

AST · строки 2656–2675

```
2658 Вызывает check(ConstraintSetup)
2660 Вызывает ConstraintSetup->Modify(false)
2662 Объявляет — UBodySetup* ChildBodySetup = PhysicsAsset->SkeletalBodySetups[ ChildBodyIndex ];
2663 Объявляет — UBodySetup* ParentBodySetup = PhysicsAsset->SkeletalBodySetups[ ParentBodyIndex ];
2664 Вызывает check(ChildBodySetup && ParentBodySetup)
2667 Записывает в ConstraintSetup->DefaultInstance.ConstraintBone1 значение ChildBodySetup->BoneName
2668 Записывает в ConstraintSetup->DefaultInstance.ConstraintBone2 значение ParentBodySetup->BoneName
2669 Вызывает SnapConstraintToBone(ConstraintSetup->DefaultInstance)
2671 Вызывает ConstraintSetup->SetDefaultProfile(ConstraintSetup->DefaultInstance)
2674 Вызывает SetCollisionBetween(ChildBodyIndex, ParentBodyIndex, false)
```

<a id="sym-1076424"></a>

## FPhysicsAssetEditorSharedData::RecreateBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2677 · function

```
void FPhysicsAssetEditorSharedData::RecreateBody(const int32 NewBoneIndex,const bool bAutoSelect)
```

AST · строки 2677–2680

```
2679 Вызывает RecreateBody(GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams, NewBoneIndex, bAutoSelect)
```

<a id="sym-1076425"></a>

## FPhysicsAssetEditorSharedData::RecreateBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2682 · function

```
void FPhysicsAssetEditorSharedData::RecreateBody(const FPhysAssetCreateParams & BodyData,const int32 BoneIndex,const bool bAutoSelect)
```

AST · строки 2682–2711

```
2684 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
2685 Если (EditorSkelMesh == nullptr)
2687   Завершает вызов без значения
2690 Вызывает PhysicsAsset->Modify()
2692 Объявляет — const FName BoneName = EditorSkelMesh->GetRefSkeleton().GetBoneName(BoneIndex);
2693 Объявляет — const int32 BodyIndex = PhysicsAsset->FindBodyIndex(BoneName);
2695 Вызывает check(BodyIndex != INDEX_NONE)
2696 Если (BodyIndex != INDEX_NONE)
2698   Вызывает FPhysicsAssetUtils::RecreateBody(PhysicsAsset, BoneName, BodyData, BodyIndex)
2700   Вызывает BroadcastHierarchyChanged()
2702   Если (bAutoSelect)
2704     Вызывает ModifySelectedBodies(BodyIndex, true)
2707   Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
2710 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
```

<a id="sym-1076426"></a>

## FPhysicsAssetEditorSharedData::MakeNewBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2713 · function

```
void FPhysicsAssetEditorSharedData::MakeNewBody(int32 NewBoneIndex,bool bAutoSelect,TConstArrayView<int32> BoneIndicesInCreation)
```

AST · строки 2713–2718

```
2716 Вызывает MakeNewBody( GetDefault<UPhysicsAssetGenerationSettings>()->CreateParams, NewBoneIndex, bAutoSelect, BoneIndicesInCreation)
```

<a id="sym-1076427"></a>

## FPhysicsAssetEditorSharedData::MakeNewBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2720 · function

```
void FPhysicsAssetEditorSharedData::MakeNewBody(const FPhysAssetCreateParams & NewBodyData,const int32 NewBoneIndex,const bool bAutoSelect,TConstArrayView<int32> BoneIndicesInCreation)
```

AST · строки 2720–2868

```
2724 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
2725 Если (EditorSkelMesh == nullptr)
2727   Завершает вызов без значения
2729 Вызывает PhysicsAsset->Modify()
2731 Объявляет — FName NewBoneName = EditorSkelMesh->GetRefSkeleton().GetBoneName(NewBoneIndex);
2734 Объявляет — int32 NewBodyIndex = PhysicsAsset->FindBodyIndex(NewBoneName);
2735 Если (NewBodyIndex != INDEX_NONE)
2737   Вызывает DeleteBody(NewBodyIndex, false)
2741 Объявляет — int32 ParentBodyIndex = PhysicsAsset->FindControllingBodyIndex(EditorSkelMesh, NewBoneIndex);
2744 Записывает в NewBodyIndex значение FPhysicsAssetUtils::CreateNewBody(PhysicsAsset, NewBoneName, NewBodyData)
2745 Объявляет — UBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[ NewBodyIndex ];
2746 Вызывает check(BodySetup->BoneName == NewBoneName)
2748 Вызывает BodySetup->Modify()
2750 Объявляет — bool bCreatedBody = false;
2752 Если (NewBodyData.VertWeight == EVW_DominantWeight)
2754   Записывает в bCreatedBody значение FPhysicsAssetUtils::CreateCollisionFromBone( BodySetup, EditorSkelMesh, NewBoneIndex, NewBodyData, DominantWeightBoneInfos[NewBoneIndex], PhysicsAsset, BoneIndicesInCreation)
2758 Иначе
2760   Записывает в bCreatedBody значение FPhysicsAssetUtils::CreateCollisionFromBone( BodySetup, EditorSkelMesh, NewBoneIndex, NewBodyData, AnyWeightBoneInfos[NewBoneIndex], PhysicsAsset, BoneIndicesInCreation)
2765 Если (bCreatedBody == false)
2767   Вызывает FPhysicsAssetUtils::DestroyBody(PhysicsAsset, NewBodyIndex)
2768   Завершает вызов без значения
2772 Вызывает AutoNameAllPrimitives(NewBodyIndex, NewBodyData.GeomType)
2774 Объявляет — const bool bCreateConstraints = NewBodyData.bCreateConstraints && FPhysicsAssetUtils::CanCreateConstraints();
2777 Цикл — for (int32 i = 0; i < EditorSkelMesh->GetRefSkeleton().GetRawBoneNum(); ++i)
2779   Если (EditorSkelMesh->GetRefSkeleton().BoneIsChildOf(i, NewBoneIndex))
2781     Объявляет — const int32 ChildBodyIndex = PhysicsAsset->FindBodyIndex(EditorSkelMesh->GetRefSkeleton().GetBoneName(i));
2784     Если (ChildBodyIndex != INDEX_NONE)
2786       Объявляет — UBodySetup* ChildBody = PhysicsAsset->SkeletalBodySetups[ ChildBodyIndex ];
2787       Вызывает check(ChildBody)
2789       Объявляет — int32 ConstraintIndex = PhysicsAsset->FindConstraintIndex(ChildBody->BoneName);
2800       Если (ConstraintIndex == INDEX_NONE)
2802         Если (bCreateConstraints)
2804           Записывает в ConstraintIndex значение FPhysicsAssetUtils::CreateNewConstraint(PhysicsAsset, ChildBody->BoneName)
2805           Вызывает check(ConstraintIndex != INDEX_NONE)
2809       Иначе
2811         Объявляет — UPhysicsConstraintTemplate* ExistingConstraintSetup = PhysicsAsset->ConstraintSetup[ ConstraintIndex ];
2812         Вызывает check(ExistingConstraintSetup)
2814         Объявляет — const int32 ExistingConstraintBoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(ExistingConstraintSetup->DefaultInstance.ConstraintBone2);
2815         Вызывает check(ExistingConstraintBoneIndex != INDEX_NONE)
2818         Если (EditorSkelMesh->GetRefSkeleton().BoneIsChildOf(ExistingConstraintBoneIndex, NewBoneIndex))
2820           Переходит к следующей итерации — continue;
2827         Объявляет — const int32 ExistingConstraintBodyIndex = PhysicsAsset->FindBodyIndex(ExistingConstraintSetup->DefaultInstance.ConstraintBone2);
2828         Вызывает check(ExistingConstraintBodyIndex != INDEX_NONE)
2831         Если (ExistingConstraintBodyIndex == ParentBodyIndex)
2833           Вызывает SetCollisionBetween(ChildBodyIndex, ExistingConstraintBodyIndex, true)
2837       Если (PhysicsAsset->ConstraintSetup.IsValidIndex(ConstraintIndex))
2839         Объявляет — UPhysicsConstraintTemplate* ChildConstraintSetup = PhysicsAsset->ConstraintSetup[ConstraintIndex];
2840         Вызывает check(ChildConstraintSetup)
2842         Вызывает InitConstraintSetup(ChildConstraintSetup, ChildBodyIndex, NewBodyIndex)
2849 Если (ParentBodyIndex != INDEX_NONE && bCreateConstraints)
2851   Объявляет — const int32 NewConstraintIndex = FPhysicsAssetUtils::CreateNewConstraint(PhysicsAsset, NewBoneName);
2852   Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[ NewConstraintIndex ];
2853   Вызывает check(ConstraintSetup)
2855   Вызывает InitConstraintSetup(ConstraintSetup, NewBodyIndex, ParentBodyIndex)
2859 Вызывает BroadcastHierarchyChanged()
2861 Если (bAutoSelect)
2863   Вызывает ModifySelectedBodies(NewBodyIndex, true)
2867 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
```

<a id="sym-1076428"></a>

## FPhysicsAssetEditorSharedData::MakeOrRecreateBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2870 · function

```
void FPhysicsAssetEditorSharedData::MakeOrRecreateBody(const int32 NewBoneIndex,const bool bAutoSelect)
```

AST · строки 2870–2885

```
2872 Если (const USkeletalMesh* const EditorSkelMesh = PhysicsAsset->GetPreviewMesh())
2874   Объявляет — const FName NewBoneName = EditorSkelMesh->GetRefSkeleton().GetBoneName(NewBoneIndex);
2876   Если (PhysicsAsset->FindBodyIndex(NewBoneName) != INDEX_NONE)
2878     Вызывает RecreateBody(NewBoneIndex, bAutoSelect)
2880   Иначе
2882     Вызывает MakeNewBody(NewBoneIndex, bAutoSelect)
```

<a id="sym-1076429"></a>

## FPhysicsAssetEditorSharedData::MakeUniqueNewConstraintName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2887 · function

```
FString FPhysicsAssetEditorSharedData::MakeUniqueNewConstraintName()
```

AST · строки 2887–2898

```
2890 Объявляет — int32 Index = 0;
2891 Объявляет — FString BaseConstraintName(TEXT("UserConstraint"));
2892 Объявляет — FString ConstraintName = BaseConstraintName;
2893 Цикл с условием — while (PhysicsAsset->FindConstraintIndex(*ConstraintName) != INDEX_NONE)
2895   Записывает в ConstraintName значение FString::Printf(TEXT("%s_%d"), *BaseConstraintName, Index++)
2897 Возвращает ConstraintName
```

<a id="sym-1076430"></a>

## FPhysicsAssetEditorSharedData::MakeNewConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2900 · function

```
void FPhysicsAssetEditorSharedData::MakeNewConstraints(int32 ParentBodyIndex,const TArray<int32> & ChildBodyIndices)
```

AST · строки 2900–2933

```
2903 Вызывает check(ParentBodyIndex < PhysicsAsset->SkeletalBodySetups.Num())
2905 Объявляет — TArray<int32> NewlyCreatedConstraints;
2906 Если (ensure(FPhysicsAssetUtils::CanCreateConstraints()))
2908   Перебор — for (const int32 ChildBodyIndex : ChildBodyIndices)
2910     Вызывает check(ChildBodyIndex < PhysicsAsset->SkeletalBodySetups.Num())
2913     Объявляет — FString ConstraintName = MakeUniqueNewConstraintName();
2916     Объявляет — const int32 NewConstraintIndex = FPhysicsAssetUtils::CreateNewConstraint(PhysicsAsset, *ConstraintName);
2917     Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[NewConstraintIndex];
2918     Вызывает check(ConstraintSetup)
2920     Вызывает NewlyCreatedConstraints.Add(NewConstraintIndex)
2922     Вызывает InitConstraintSetup(ConstraintSetup, ChildBodyIndex, ParentBodyIndex)
2926 Вызывает SetSelectedConstraints(NewlyCreatedConstraints)
2929 Вызывает BroadcastHierarchyChanged()
2930 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
2932 Вызывает BroadcastSelectionChanged()
```

<a id="sym-1076431"></a>

## FPhysicsAssetEditorSharedData::MakeNewConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2935 · function

```
void FPhysicsAssetEditorSharedData::MakeNewConstraint(int32 ParentBodyIndex,int32 ChildBodyIndex)
```

Передаёт управление MakeNewConstraints с аргументами ParentBodyIndex, { ChildBodyIndex }. Сам вызов записан как отдельная инструкция.

AST · строки 2935–2938

```
2937 Вызывает MakeNewConstraints(ParentBodyIndex, { ChildBodyIndex })
```

<a id="sym-1076432"></a>

## FPhysicsAssetEditorSharedData::SetConstraintRelTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2940 · function

```
void FPhysicsAssetEditorSharedData::SetConstraintRelTM(const FPhysicsAssetEditorSharedData::FSelection * Constraint,const FTransform & RelTM)
```

AST · строки 2940–2961

```
2942 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
2943 Если (EditorSkelMesh == nullptr)
2945   Завершает вызов без значения
2948 Объявляет — FTransform WParentFrame = GetConstraintWorldTM(Constraint, EConstraintFrame::Frame2);
2949 Объявляет — FTransform WNewChildFrame = RelTM * WParentFrame;
2951 Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[Constraint->Index];
2952 Вызывает ConstraintSetup->Modify()
2955 Объявляет — const int32 BoneIndex = EditorSkelComp->GetBoneIndex(ConstraintSetup->DefaultInstance.ConstraintBone1);
2956 Если (BoneIndex != INDEX_NONE)
2958   Объявляет — const FTransform BoneTM = EditorSkelComp->GetBoneTransform(BoneIndex);
2959   Вызывает ConstraintSetup->DefaultInstance.SetRefFrame(EConstraintFrame::Frame1, WNewChildFrame.GetRelativeTransform(BoneTM))
```

<a id="sym-1076433"></a>

## FPhysicsAssetEditorSharedData::SnapConstraintToBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2963 · function

```
void FPhysicsAssetEditorSharedData::SnapConstraintToBone(const int32 ConstraintIndex,const EConstraintTransformComponentFlags ComponentFlags)
```

AST · строки 2963–2968

```
2965 Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[ConstraintIndex];
2966 Вызывает ConstraintSetup->Modify()
2967 Вызывает SnapConstraintToBone(ConstraintSetup->DefaultInstance, ComponentFlags)
```

<a id="sym-1076434"></a>

## FPhysicsAssetEditorSharedData::SnapConstraintToBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2970 · function

```
void FPhysicsAssetEditorSharedData::SnapConstraintToBone(FConstraintInstance & ConstraintInstance,const EConstraintTransformComponentFlags ComponentFlags)
```

Передаёт управление ConstraintInstance.SnapTransformsToDefault с аргументами ComponentFlags, PhysicsAsset. Сам вызов записан как отдельная инструкция.

AST · строки 2970–2973

```
2972 Вызывает ConstraintInstance.SnapTransformsToDefault(ComponentFlags, PhysicsAsset)
```

<a id="sym-1076435"></a>

## FPhysicsAssetEditorSharedData::CopyConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2975 · function

```
void FPhysicsAssetEditorSharedData::CopyConstraintProperties()
```

AST · строки 2975–2979

```
2977 Вызывает check(SelectedConstraints().Num() == 1)
2978 Вызывает CopyToClipboard(SharedDataConstants::ConstraintType, PhysicsAsset->ConstraintSetup[GetSelectedConstraint()->Index])
```

<a id="sym-1076436"></a>

## FPhysicsAssetEditorSharedData::PasteConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 2981 · function

```
void FPhysicsAssetEditorSharedData::PasteConstraintProperties()
```

AST · строки 2981–3005

```
2983 Объявляет — UPhysicsAsset* SourceAsset = nullptr;
2984 Объявляет — UObject* SourceConstraint;
2986 Если (!PasteFromClipboard(SharedDataConstants::ConstraintType, SourceAsset, SourceConstraint))
2988   Завершает вызов без значения
2991 Объявляет — const UPhysicsConstraintTemplate* const FromConstraintSetup = Cast<UPhysicsConstraintTemplate>(SourceConstraint);
2993 Объявляет — FPhysicsAssetEditorSharedData::SelectionFilterRange SelectedConstraintRange = SelectedConstraints();
2995 Если (FromConstraintSetup && !SelectedConstraintRange.IsEmpty())
2997   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PhysicsAssetEditor", "PasteConstraintProperties", "Paste Constraint Properties"));
2999   Перебор — for (const FSelection& SelectedConstraint : SelectedConstraintRange)
3001     Объявляет — UPhysicsConstraintTemplate* const ToConstraintSetup = PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
3002     Вызывает CopyConstraintProperties(FromConstraintSetup, ToConstraintSetup, /*bKeepOriginalRotation=*/true)
```

<a id="sym-1076437"></a>

## CycleMatrixRows

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3007 · function

```
void CycleMatrixRows(FMatrix * TM)
```

AST · строки 3007–3015

```
3009 Объявляет — float Tmp[3];
3011 Записывает в Tmp[0] значение TM->M[0][0]
3011 Записывает в Tmp[1] значение TM->M[0][1]
3011 Записывает в Tmp[2] значение TM->M[0][2]
3012 Записывает в TM->M[0][0] значение TM->M[1][0]
3012 Записывает в TM->M[0][1] значение TM->M[1][1]
3012 Записывает в TM->M[0][2] значение TM->M[1][2]
3013 Записывает в TM->M[1][0] значение TM->M[2][0]
3013 Записывает в TM->M[1][1] значение TM->M[2][1]
3013 Записывает в TM->M[1][2] значение TM->M[2][2]
3014 Записывает в TM->M[2][0] значение Tmp[0]
3014 Записывает в TM->M[2][1] значение Tmp[1]
3014 Записывает в TM->M[2][2] значение Tmp[2]
```

<a id="sym-1076438"></a>

## FPhysicsAssetEditorSharedData::CycleCurrentConstraintOrientation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3017 · function

```
void FPhysicsAssetEditorSharedData::CycleCurrentConstraintOrientation()
```

AST · строки 3017–3035

```
3019 Объявляет — const FScopedTransaction Transaction( LOCTEXT("CycleCurrentConstraintOrientation", "Cycle Current Constraint Orientation") );
3021 Перебор — for (const FSelection& SelectedConstraint : SelectedConstraints())
3023   Объявляет — UPhysicsConstraintTemplate* ConstraintTemplate = PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
3024   Вызывает ConstraintTemplate->Modify()
3025   Объявляет — FMatrix ConstraintTransform = ConstraintTemplate->DefaultInstance.GetRefFrame(EConstraintFrame::Frame2).ToMatrixWithScale();
3026   Объявляет — FTransform WParentFrame = GetConstraintWorldTM(&SelectedConstraint, EConstraintFrame::Frame2);
3027   Объявляет — FTransform WChildFrame = GetConstraintWorldTM(&SelectedConstraint, EConstraintFrame::Frame1);
3028   Объявляет — FTransform RelativeTransform = WChildFrame * WParentFrame.Inverse();
3030   Вызывает CycleMatrixRows(&ConstraintTransform)
3032   Вызывает ConstraintTemplate->DefaultInstance.SetRefFrame(EConstraintFrame::Frame2, FTransform(ConstraintTransform))
3033   Вызывает SetSelectedConstraintRelTM(RelativeTransform)
```

<a id="sym-1076439"></a>

## FPhysicsAssetEditorSharedData::CycleCurrentConstraintActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3037 · function

```
void FPhysicsAssetEditorSharedData::CycleCurrentConstraintActive()
```

AST · строки 3037–3066

```
3039 Объявляет — const FScopedTransaction Transaction( LOCTEXT("CycleCurrentConstraintActive", "Cycle Current Constraint Active") );
3041 Перебор — for (const FSelection& SelectedConstraint : SelectedConstraints())
3043   Объявляет — UPhysicsConstraintTemplate* const ConstraintTemplate = PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
3044   Вызывает ConstraintTemplate->Modify()
3045   Объявляет — FConstraintInstance& DefaultInstance = ConstraintTemplate->DefaultInstance;
3047   Если (DefaultInstance.GetAngularSwing1Motion() != ACM_Limited && DefaultInstance.GetAngularSwing2Motion() != ACM_Limited)
3049     Вызывает DefaultInstance.SetAngularSwing1Motion(ACM_Limited)
3050     Вызывает DefaultInstance.SetAngularSwing2Motion(ACM_Locked)
3051     Вызывает DefaultInstance.SetAngularTwistMotion(ACM_Locked)
3052   Иначе
3052     Если (DefaultInstance.GetAngularSwing2Motion() != ACM_Limited && DefaultInstance.GetAngularTwistMotion() != ACM_Limited)
3054       Вызывает DefaultInstance.SetAngularSwing1Motion(ACM_Locked)
3055       Вызывает DefaultInstance.SetAngularSwing2Motion(ACM_Limited)
3056       Вызывает DefaultInstance.SetAngularTwistMotion(ACM_Locked)
3057     Иначе
3059       Вызывает DefaultInstance.SetAngularSwing1Motion(ACM_Locked)
3060       Вызывает DefaultInstance.SetAngularSwing2Motion(ACM_Locked)
3061       Вызывает DefaultInstance.SetAngularTwistMotion(ACM_Limited)
3064   Вызывает ConstraintTemplate->UpdateProfileInstance()
```

<a id="sym-1076440"></a>

## FPhysicsAssetEditorSharedData::ToggleConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3068 · function

```
void FPhysicsAssetEditorSharedData::ToggleConstraint(EPhysicsAssetEditorConstraintType Constraint)
```

AST · строки 3068–3091

```
3070 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ToggleConstraintTypeLock", "Toggle Constraint Type Lock") );
3072 Перебор — for (const FSelection& SelectedConstraint : SelectedConstraints())
3074   Объявляет — UPhysicsConstraintTemplate* const ConstraintTemplate = PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
3075   Вызывает ConstraintTemplate->Modify()
3076   Объявляет — FConstraintInstance & DefaultInstance = ConstraintTemplate->DefaultInstance;
3078   Если (Constraint == PCT_Swing1)
3080     Вызывает DefaultInstance.SetAngularSwing1Motion(DefaultInstance.GetAngularSwing1Motion() == ACM_Limited ? ACM_Locked : ACM_Limited)
3081   Иначе
3081     Если (Constraint == PCT_Swing2)
3083       Вызывает DefaultInstance.SetAngularSwing2Motion(DefaultInstance.GetAngularSwing2Motion() == ACM_Limited ? ACM_Locked : ACM_Limited)
3084     Иначе
3086       Вызывает DefaultInstance.SetAngularTwistMotion(DefaultInstance.GetAngularTwistMotion() == ACM_Limited ? ACM_Locked : ACM_Limited)
3089   Вызывает ConstraintTemplate->UpdateProfileInstance()
```

<a id="sym-1076441"></a>

## FPhysicsAssetEditorSharedData::IsAngularConstraintLocked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3093 · function

```
bool FPhysicsAssetEditorSharedData::IsAngularConstraintLocked(EPhysicsAssetEditorConstraintType Constraint) const
```

AST · строки 3093–3118

```
3095 Объявляет — bool bLocked = false;
3096 Объявляет — bool bSame = false;
3098 Перебор — for (const FSelection& SelectedConstraint : SelectedConstraints())
3100   Объявляет — const UPhysicsConstraintTemplate* const ConstraintTemplate = PhysicsAsset->ConstraintSetup[SelectedConstraint.Index];
3101   Объявляет — const FConstraintInstance& DefaultInstance = ConstraintTemplate->DefaultInstance;
3103   Если (Constraint == PCT_Swing1)
3105     Обновляет bLocked операцией |= с DefaultInstance.GetAngularSwing1Motion() == ACM_Locked
3107   Иначе
3107     Если (Constraint == PCT_Swing2)
3109       Обновляет bLocked операцией |= с DefaultInstance.GetAngularSwing2Motion() == ACM_Locked
3111     Иначе
3113       Обновляет bLocked операцией |= с DefaultInstance.GetAngularTwistMotion() == ACM_Locked
3117 Возвращает bLocked
```

<a id="sym-1076442"></a>

## FPhysicsAssetEditorSharedData::DeleteBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3120 · function

```
void FPhysicsAssetEditorSharedData::DeleteBody(int32 DelBodyIndex,bool bRefreshComponent)
```

AST · строки 3120–3194

```
3122 Объявляет — USkeletalMesh* EditorSkelMesh = PhysicsAsset->GetPreviewMesh();
3123 Если (EditorSkelMesh == nullptr)
3125   Завершает вызов без значения
3128 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "DeleteBody", "Delete Body") );
3131 Вызывает PhysicsAsset->Modify()
3134 Объявляет — UBodySetup * BodySetup = PhysicsAsset->SkeletalBodySetups[DelBodyIndex];
3135 Вызывает BodySetup->Modify()
3138 Объявляет — TArray<int32> Constraints;
3139 Вызывает PhysicsAsset->BodyFindConstraints(DelBodyIndex, Constraints)
3142 Объявляет — TArray<int32> NearestBodiesBelow;
3143 Вызывает PhysicsAsset->GetNearestBodyIndicesBelow(NearestBodiesBelow, BodySetup->BoneName, EditorSkelMesh)
3145 Объявляет — int32 BoneIndex = EditorSkelMesh->GetRefSkeleton().FindBoneIndex(BodySetup->BoneName);
3147 Если (BoneIndex != INDEX_NONE)
3149   Объявляет — int32 ParentBodyIndex = PhysicsAsset->FindParentBodyIndex(EditorSkelMesh, BoneIndex);
3151   Объявляет — UBodySetup * ParentBody = ParentBodyIndex != INDEX_NONE ? ToRawPtr(PhysicsAsset->SkeletalBodySetups[ParentBodyIndex]) : NULL;
3153   Перебор — for (const int32 ConstraintIndex : Constraints)
3155     Объявляет — UPhysicsConstraintTemplate * Constraint = PhysicsAsset->ConstraintSetup[ConstraintIndex];
3156     Вызывает Constraint->Modify()
3158     Если (ParentBody)
3161       Перебор — for (const int32 BodyBelowIndex : NearestBodiesBelow)
3163         Объявляет — UBodySetup * BodyBelow = PhysicsAsset->SkeletalBodySetups[BodyBelowIndex];
3165         Если (Constraint->DefaultInstance.ConstraintBone1 == BodyBelow->BoneName)
3167           Объявляет — int32 NewConstraintIndex = FPhysicsAssetUtils::CreateNewConstraint(PhysicsAsset, BodyBelow->BoneName, Constraint);
3168           Если (ensure(PhysicsAsset->ConstraintSetup.IsValidIndex(NewConstraintIndex)))
3170             Объявляет — UPhysicsConstraintTemplate* NewConstraint = PhysicsAsset->ConstraintSetup[NewConstraintIndex];
3171             Вызывает InitConstraintSetup(NewConstraint, BodyBelowIndex, ParentBodyIndex)
3180 Вызывает ConditionalClearClipboard(SharedDataConstants::BodyType, BodySetup)
3183 Вызывает FPhysicsAssetUtils::DestroyBody(PhysicsAsset, DelBodyIndex)
3186 Вызывает ClearSelectedBody()
3187 Вызывает ClearSelectedConstraints()
3188 Вызывает BroadcastHierarchyChanged()
3190 Если (bRefreshComponent)
3192   Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
```

<a id="sym-1076443"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3196 · function

```
void FPhysicsAssetEditorSharedData::DeleteCurrentSelection()
```

AST · строки 3196–3201

```
3198 Вызывает DeleteCurrentBody()
3199 Вызывает DeleteCurrentPrim()
3200 Вызывает DeleteCurrentConstraint()
```

<a id="sym-1076444"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3203 · function

```
void FPhysicsAssetEditorSharedData::DeleteCurrentBody()
```

AST · строки 3203–3225

```
3206 Объявляет — TArray<FSelection> DirectSelectedBodies = SelectedBodies().ToArray();
3208 Если (!DirectSelectedBodies.IsEmpty())
3211   Вызывает ModifySelectedBodies(DirectSelectedBodies, false)
3214   Вызывает Algo::SortBy(DirectSelectedBodies, &FSelection::Index, TGreater<>())
3217   Перебор — for (const FSelection& Selection : DirectSelectedBodies)
3219     Вызывает DeleteBody(Selection.Index, false)
3222   Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
3223   Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1076445"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentPrim

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3227 · function

```
void FPhysicsAssetEditorSharedData::DeleteCurrentPrim()
```

AST · строки 3227–3334

```
3229 Если (bRunningSimulation)
3231   Завершает вызов без значения
3234 Если (!GetSelectedBodyOrPrimitive())
3236   Завершает вызов без значения
3240 Вызывает FlushRenderingCommands()
3244 Объявляет — TMap<UBodySetup *, TArray<FSelection>> BodySelectionMap;
3245 Объявляет — TArray<UBodySetup*> BodySetups;
3246 Перебор — for (const FSelection& SelectedPrimitive : SelectedPrimitives())
3248   Объявляет — UBodySetup* const BodySetup = PhysicsAsset->SkeletalBodySetups[SelectedPrimitive.Index];
3249   Вызывает BodySelectionMap.FindOrAdd(BodySetup).Add(SelectedPrimitive)
3252 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "DeletePrimitive", "Delete Primitive") );
3254 Цикл — for (TMap<UBodySetup*, TArray<FSelection> >::TIterator It(BodySelectionMap); It; ++It)
3256   Объявляет — UBodySetup * BodySetup = It.Key();
3257   Объявляет — TArray<FSelection>& SelectedPrimitives = It.Value();
3260   Вызывает SelectedPrimitives.Sort([](const FSelection& LhsElement, const FSelection& RhsElement) -> bool { return LhsElement.GetPrimitiveIndex() < RhsElement.GetPrimitiveIndex(); })
3262   Объявляет — int32 SphereDeletedCount = 0;
3263   Объявляет — int32 BoxDeletedCount = 0;
3264   Объявляет — int32 SphylDeletedCount = 0;
3265   Объявляет — int32 ConvexDeletedCount = 0;
3266   Объявляет — int32 TaperedCapsuleDeletedCount = 0;
3267   Объявляет — int32 LevelSetDeletedCount = 0;
3268   Объявляет — int32 SkinnedLevelSetDeletedCount = 0;
3269   Объявляет — int32 MLLevelSetDeletedCount = 0;
3270   Объявляет — int32 SkinnedTriangleMeshDeletedCount = 0;
3272   Цикл — for (int32 i = 0; i < SelectedPrimitives.Num(); ++i)
3274     Объявляет — const FSelection& SelectedBody = SelectedPrimitives[i];
3275     Объявляет — int32 BodyIndex = PhysicsAsset->FindBodyIndex(BodySetup->BoneName);
3277     Вызывает BodySetup->Modify()
3279     Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::Sphere)
3281       Вызывает BodySetup->AggGeom.SphereElems.RemoveAt(SelectedBody.PrimitiveIndex - (SphereDeletedCount++))
3283     Иначе
3283       Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::Box)
3285         Вызывает BodySetup->AggGeom.BoxElems.RemoveAt(SelectedBody.PrimitiveIndex - (BoxDeletedCount++))
3287       Иначе
3287         Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::Sphyl)
3289           Вызывает BodySetup->AggGeom.SphylElems.RemoveAt(SelectedBody.PrimitiveIndex - (SphylDeletedCount++))
3291         Иначе
3291           Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::Convex)
3293             Вызывает BodySetup->AggGeom.ConvexElems.RemoveAt(SelectedBody.PrimitiveIndex - (ConvexDeletedCount++))
3295             Вызывает BodySetup->InvalidatePhysicsData()
3297           Иначе
3297             Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::TaperedCapsule)
3299               Вызывает BodySetup->AggGeom.TaperedCapsuleElems.RemoveAt(SelectedBody.PrimitiveIndex - (TaperedCapsuleDeletedCount++))
3301             Иначе
3301               Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::LevelSet)
3303                 Вызывает BodySetup->AggGeom.LevelSetElems.RemoveAt(SelectedBody.PrimitiveIndex - (LevelSetDeletedCount++))
3305               Иначе
3305                 Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::SkinnedLevelSet)
3307                   Вызывает BodySetup->AggGeom.SkinnedLevelSetElems.RemoveAt(SelectedBody.PrimitiveIndex - (SkinnedLevelSetDeletedCount++))
3309                 Иначе
3309                   Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::MLLevelSet)
3311                     Вызывает BodySetup->AggGeom.MLLevelSetElems.RemoveAt(SelectedBody.PrimitiveIndex - (MLLevelSetDeletedCount++))
3313                   Иначе
3313                     Если (SelectedBody.GetPrimitiveType() == EAggCollisionShape::SkinnedTriangleMesh)
3315                       Вызывает BodySetup->AggGeom.SkinnedTriangleMeshElems.RemoveAt(SelectedBody.PrimitiveIndex - (SkinnedTriangleMeshDeletedCount++))
3319     Если (BodySetup->AggGeom.GetElementCount() == 0)
3321       Вызывает check(i == SelectedPrimitives.Num() - 1)
3322       Если (BodyIndex != INDEX_NONE)
3324         Вызывает DeleteBody(BodyIndex, false)
3330 Вызывает ClearSelectedBody()
3331 Вызывает RefreshPhysicsAssetChange(PhysicsAsset)
3333 Вызывает BroadcastHierarchyChanged()
```

<a id="sym-1076446"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentPrim::__anona509a2aa1002

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3260 · function

```
bool FPhysicsAssetEditorSharedData::DeleteCurrentPrim::__anona509a2aa1002(const FSelection& LhsElement, const FSelection& RhsElement)
```

Лямбда AST · строки 3260–3260

```
3260 Захват лямбды — []
3260 Возвращает LhsElement.GetPrimitiveIndex() < RhsElement.GetPrimitiveIndex()
```

<a id="sym-1076447"></a>

## FPhysicsAssetEditorSharedData::GetConstraintBodyTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3336 · function

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintBodyTM(const UPhysicsConstraintTemplate * ConstraintSetup,EConstraintFrame::Type Frame) const
```

AST · строки 3336–3352

```
3338 Если ((ConstraintSetup != nullptr) && (EditorSkelComp != nullptr))
3340   Объявляет — const FName BoneName = (Frame == EConstraintFrame::Frame1) ? ConstraintSetup->DefaultInstance.ConstraintBone1 : ConstraintSetup->DefaultInstance.ConstraintBone2;
3341   Объявляет — const int32 BoneIndex = EditorSkelComp->GetBoneIndex(BoneName);
3343   Если (BoneIndex != INDEX_NONE)
3345     Объявляет — FTransform BoneTM = EditorSkelComp->GetBoneTransform(BoneIndex);
3346     Вызывает BoneTM.RemoveScaling()
3347     Возвращает BoneTM
3351 Возвращает FTransform::Identity
```

<a id="sym-1076448"></a>

## FPhysicsAssetEditorSharedData::GetConstraintWorldTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3354 · function

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintWorldTM(const UPhysicsConstraintTemplate * const ConstraintSetup,const EConstraintFrame::Type Frame,const float Scale) const
```

AST · строки 3354–3371

```
3356 Если ((ConstraintSetup != nullptr) && (EditorSkelComp != nullptr))
3358   Объявляет — const FName BoneName = (Frame == EConstraintFrame::Frame1) ? ConstraintSetup->DefaultInstance.ConstraintBone1 : ConstraintSetup->DefaultInstance.ConstraintBone2;
3359   Объявляет — const int32 BoneIndex = EditorSkelComp->GetBoneIndex(BoneName);
3361   Если (BoneIndex != INDEX_NONE)
3363     Объявляет — FTransform LFrame = ConstraintSetup->DefaultInstance.GetRefFrame(Frame);
3364     Вызывает LFrame.ScaleTranslation(FVector(Scale))
3365     Объявляет — const FTransform BoneTM = EditorSkelComp->GetBoneTransform(BoneIndex);
3366     Возвращает LFrame * BoneTM
3370 Возвращает FTransform::Identity
```

<a id="sym-1076449"></a>

## FPhysicsAssetEditorSharedData::GetConstraintMatrix

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3373 · function

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintMatrix(int32 ConstraintIndex,EConstraintFrame::Type Frame,float Scale) const
```

AST · строки 3373–3377

```
3375 Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[ConstraintIndex];
3376 Возвращает GetConstraintWorldTM(ConstraintSetup, Frame, Scale)
```

<a id="sym-1076450"></a>

## FPhysicsAssetEditorSharedData::GetConstraintWorldTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3380 · function

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintWorldTM(const FSelection * Constraint,EConstraintFrame::Type Frame) const
```

AST · строки 3380–3390

```
3382 Объявляет — int32 ConstraintIndex = Constraint ? Constraint->Index : INDEX_NONE;
3383 Если (ConstraintIndex == INDEX_NONE)
3385   Возвращает FTransform::Identity
3388 Объявляет — UPhysicsConstraintTemplate* ConstraintSetup = PhysicsAsset->ConstraintSetup[ConstraintIndex];
3389 Возвращает GetConstraintWorldTM(ConstraintSetup, Frame, 1.f)
```

<a id="sym-1076451"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3393 · function

```
void FPhysicsAssetEditorSharedData::DeleteCurrentConstraint()
```

AST · строки 3393–3424

```
3395 Если (!GetSelectedConstraint())
3397   Завершает вызов без значения
3400 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("PhysicsAssetEditor", "DeleteConstraint", "Delete Constraint") );
3403 Объявляет — TArray<int32> Indices;
3405 Перебор — for (const FSelection& SelectedConstraint : SelectedConstraints())
3407   Вызывает ConditionalClearClipboard(SharedDataConstants::ConstraintType, PhysicsAsset->ConstraintSetup[SelectedConstraint.Index])
3408   Вызывает Indices.Add(SelectedConstraint.Index)
3411 Вызывает Indices.Sort()
3414 Цикл — for(int32 i=Indices.Num() - 1; i>= 0; --i)
3416   Вызывает PhysicsAsset->Modify()
3417   Вызывает FPhysicsAssetUtils::DestroyConstraint(PhysicsAsset, Indices[i])
3420 Вызывает ClearSelectedConstraints()
3422 Вызывает BroadcastHierarchyChanged()
3423 Вызывает BroadcastPreviewChanged()
```

<a id="sym-1076452"></a>

## FPhysicsAssetEditorSharedData::ToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3426 · function

```
void FPhysicsAssetEditorSharedData::ToggleSimulation()
```

AST · строки 3426–3435

```
3429 Если (PhysicsAsset->SkeletalBodySetups.Num() == 0 || IsManipulating())
3431   Завершает вызов без значения
3434 Вызывает EnableSimulation(!bRunningSimulation)
```

<a id="sym-1076453"></a>

## FPhysicsAssetEditorSharedData::EnableSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3437 · function

```
void FPhysicsAssetEditorSharedData::EnableSimulation(bool bEnableSimulation)
```

AST · строки 3437–3532

```
3440 Объявляет — UAnimationAsset* PreviewAnimationAsset = nullptr;
3441 Если (EditorSkelComp->PreviewInstance)
3443   Записывает в PreviewAnimationAsset значение EditorSkelComp->PreviewInstance->CurrentAsset
3446 Если (bEnableSimulation)
3449   Объявляет — const bool bUseRBANSolver = (PhysicsAsset->SolverType == EPhysicsAssetSolverType::RBAN);
3450   Вызывает MouseHandle->SetAnimInstanceMode(bUseRBANSolver)
3452   Если (!bUseRBANSolver)
3455     Вызывает EditorSkelComp->SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
3456     Вызывает EditorSkelComp->SetSimulatePhysics(true)
3457     Вызывает EditorSkelComp->ResetAllBodiesSimulatePhysics()
3458     Вызывает EditorSkelComp->SetPhysicsBlendWeight(EditorOptions->PhysicsBlend)
3459     Вызывает PhysicalAnimationComponent->SetSkeletalMeshComponent(EditorSkelComp)
3461     Вызывает EditorSkelComp->WakeAllRigidBodies()
3463   Иначе
3466     Вызывает EditorSkelComp->SetAnimationMode(EAnimationMode::AnimationCustomMode)
3467     Вызывает EditorSkelComp->InitAnim(true)
3470     Вызывает EditorSkelComp->SetAllBodiesSimulatePhysics(false)
3473     Если (PreviewAnimationAsset && EditorSkelComp->GetSkeletalMeshAsset() && PreviewAnimationAsset->GetSkeleton() == EditorSkelComp->GetSkeletalMeshAsset()->GetSkeleton())
3475       Вызывает EditorSkelComp->EnablePreview(true, PreviewAnimationAsset)
3476       Вызывает EditorSkelComp->Play(true)
3480     Объявляет — TSharedPtr<IPersonaPreviewScene> Scene = PreviewScene.Pin();
3481     Если (Scene != nullptr)
3483       Объявляет — UStaticMeshComponent* FloorMeshComponent = const_cast<UStaticMeshComponent*>(Scene->GetFloorMeshComponent());
3484       Если ((FloorMeshComponent != nullptr) && (FloorMeshComponent->GetBodyInstance() != nullptr))
3486         Вызывает EditorSkelComp->CreateSimulationFloor(FloorMeshComponent->GetBodyInstance(), FloorMeshComponent->GetBodyInstance()->GetUnrealWorldTransform())
3491   Если (EditorOptions->bResetClothWhenSimulating)
3493     Вызывает EditorSkelComp->RecreateClothingActors()
3496 Иначе
3502   Вызывает EditorSkelComp->SetAnimationMode(EAnimationMode::AnimationSingleNode)
3506   Вызывает PhysicalAnimationComponent->SetSkeletalMeshComponent(nullptr)
3509   Вызывает EditorSkelComp->ClearAnimScriptInstance()
3511   Вызывает EditorSkelComp->SetPhysicsBlendWeight(0.f)
3512   Вызывает EditorSkelComp->ResetAllBodiesSimulatePhysics()
3513   Вызывает EditorSkelComp->SetSimulatePhysics(false)
3514   Вызывает ForceDisableSimulation()
3517   Вызывает EditorSkelComp->SetWorldTransform(ResetTM)
3519   Вызывает EditorSkelComp->RefreshBoneTransforms()
3522   Если (PreviewAnimationAsset)
3524     Вызывает EditorSkelComp->EnablePreview(true, PreviewAnimationAsset)
3527   Вызывает BroadcastHierarchyChanged()
3528   Вызывает BroadcastPreviewChanged()
3531 Записывает в bRunningSimulation значение bEnableSimulation
```

<a id="sym-1076454"></a>

## FPhysicsAssetEditorSharedData::OpenNewBodyDlg

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3534 · function

```
void FPhysicsAssetEditorSharedData::OpenNewBodyDlg()
```

Передаёт управление OpenNewBodyDlg с аргументами &NewBodyResponse. Сам вызов записан как отдельная инструкция.

AST · строки 3534–3537

```
3536 Вызывает OpenNewBodyDlg(&NewBodyResponse)
```

<a id="sym-1076455"></a>

## FPhysicsAssetEditorSharedData::OpenNewBodyDlg

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3539 · function

```
void FPhysicsAssetEditorSharedData::OpenNewBodyDlg(EAppReturnType::Type * NewBodyResponse)
```

AST · строки 3539–3568

```
3541 Объявляет — TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title(LOCTEXT("NewAssetTitle", "New Physics Asset")) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2D(400.0f, 400.0f)) .SupportsMinimize(false) .SupportsMaximize(false);
3548 Объявляет — TWeakPtr<SWindow> ModalWindowPtr = ModalWindow;
3550 Вызывает ModalWindow->SetContent( CreateGenerateBodiesWidget( FSimpleDelegate::CreateLambda([ModalWindowPtr, NewBodyResponse]() { *NewBodyResponse = EAppReturnType::Ok; ModalWindowPtr.Pin()->RequestDestroyWindow(); }), FSimpleDelegate::CreateLambda([ModalWindowPtr, NewBodyResponse]() { *NewBodyResponse = EAppReturnType::Cancel; ModalWindowPtr.Pin()->RequestDestroyWindow(); }), true, LOCTEXT("CreateAsset", "Create Asset"), true ))
3567 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
```

<a id="sym-1076456"></a>

## FPhysicsAssetEditorSharedData::OpenNewBodyDlg::__anona509a2aa1102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3553 · function

```
FPhysicsAssetEditorSharedData::OpenNewBodyDlg::__anona509a2aa1102()
```

Лямбда AST · строки 3553–3556

```
3552 Захват лямбды — [ModalWindowPtr, NewBodyResponse]
3554 Записывает в *NewBodyResponse значение EAppReturnType::Ok
3555 Вызывает ModalWindowPtr.Pin()->RequestDestroyWindow()
```

<a id="sym-1076457"></a>

## FPhysicsAssetEditorSharedData::OpenNewBodyDlg::__anona509a2aa1202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3558 · function

```
FPhysicsAssetEditorSharedData::OpenNewBodyDlg::__anona509a2aa1202()
```

Лямбда AST · строки 3558–3561

```
3557 Захват лямбды — [ModalWindowPtr, NewBodyResponse]
3559 Записывает в *NewBodyResponse значение EAppReturnType::Cancel
3560 Вызывает ModalWindowPtr.Pin()->RequestDestroyWindow()
```

<a id="sym-1076458"></a>

## FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3570 · function

```
TSharedRef<SWidget> FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget(const FSimpleDelegate & InOnCreate,const FSimpleDelegate & InOnCancel,const TAttribute<bool> & InIsEnabled,const TAttribute<FText> & InCreateButtonText,bool bForNewAsset)
```

AST · строки 3570–3637

```
3572 Объявляет — FDetailsViewArgs DetailsViewArgs;
3573 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
3574 Записывает в DetailsViewArgs.bHideSelectionTip значение true
3575 Записывает в DetailsViewArgs.bAllowSearch значение false
3577 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
3578 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
3580 Объявляет — UPhysicsAssetGenerationSettings* PhysicsAssetGenerationSettings = GetMutableDefault<UPhysicsAssetGenerationSettings>();
3581 Вызывает PhysicsAssetGenerationSettings->LoadConfig()
3583 Записывает в PhysicsAssetGenerationSettings->CreateParams.LodIndex значение 0
3584 Вызывает DetailsView->SetObject(GetMutableDefault<UPhysicsAssetGenerationSettings>())
3585 Вызывает DetailsView->OnFinishedChangingProperties().AddLambda([](const FPropertyChangedEvent& InEvent){ GetMutableDefault<UPhysicsAssetGenerationSettings>()->SaveConfig(); })
3587 Возвращает SNew(SVerticalBox) .IsEnabled(InIsEnabled) +SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SPrimaryButton) .Text(InCreateButtonText) .OnClicked_Lambda([InOnCreate]() { GetMutableDefault<UPhysicsAssetGenerationSettings>()->SaveConfig(); InOnCreate.ExecuteIfBound(); return FReply::Handled(); }) .ToolTipText(bForNewAsset ? LOCTEXT("CreateAsset_Tooltip", "Create a new physics asset using these settings.") : LOCTEXT("GenerateBodies_Tooltip", "Generate new bodies and constraints. If bodies are selected then they will be replaced along with their constraints using the new settings, otherwise all bodies and constraints will be re-created")) ] +SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .Visibility_Lambda([bForNewAsset](){ return bForNewAsset ? EVisibility::Visible : EVisibility::Collapsed; }) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) .OnClicked_Lambda([InOnCancel](){ InOnCancel.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PhysicsAssetEditor.Tools.Font") .Text(LOCTEXT("Cancel", "Cancel")) ] ] ] ]
```

<a id="sym-1076459"></a>

## FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3585 · function

```
FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1302(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 3585–3585

```
3585 Захват лямбды — []
3585 Вызывает GetMutableDefault<UPhysicsAssetGenerationSettings>()->SaveConfig()
```

<a id="sym-1076460"></a>

## FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3610 · function

```
FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1402()
```

Лямбда AST · строки 3610–3614

```
3609 Захват лямбды — [InOnCreate]
3611 Вызывает GetMutableDefault<UPhysicsAssetGenerationSettings>()->SaveConfig()
3612 Вызывает InOnCreate.ExecuteIfBound()
3613 Возвращает FReply::Handled()
```

<a id="sym-1076461"></a>

## FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3624 · function

```
FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1502()
```

Лямбда AST · строки 3624–3624

```
3624 Захват лямбды — [bForNewAsset]
3624 Возвращает bForNewAsset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1076462"></a>

## FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3628 · function

```
FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget::__anona509a2aa1602()
```

Лямбда AST · строки 3628–3628

```
3628 Захват лямбды — [InOnCancel]
3628 Вызывает InOnCancel.ExecuteIfBound()
3628 Возвращает FReply::Handled()
```

<a id="sym-1076463"></a>

## FPhysicsAssetEditorSharedData::PostUndo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3639 · function

```
void FPhysicsAssetEditorSharedData::PostUndo()
```

AST · строки 3639–3693

```
3643 Объявляет — bool bInvalidSelection = false;
3645 Цикл — for(UPhysicsAssetEditorSelection::Iterator Itr = SelectedBodiesAndPrimitives().CreateConstIterator(); Itr && !bInvalidSelection; ++Itr)
3647   Объявляет — const FSelection& Selection = *Itr;
3649   Если (PhysicsAsset->SkeletalBodySetups.Num() <= Selection.GetIndex())
3651     Записывает в bInvalidSelection значение true
3653   Иначе
3655     Если (UBodySetup * BodySetup = PhysicsAsset->SkeletalBodySetups[Selection.GetIndex()])
3657       Выбор ветви — switch (Selection.GetPrimitiveType())
3659         Ветка EAggCollisionShape::Box
3659           Записывает в bInvalidSelection значение BodySetup->AggGeom.BoxElems.Num() <= Selection.GetPrimitiveIndex() ? true : bInvalidSelection
3659           Выходит из ближайшего цикла или switch — break;
3660         Ветка EAggCollisionShape::Convex
3660           Записывает в bInvalidSelection значение BodySetup->AggGeom.ConvexElems.Num() <= Selection.GetPrimitiveIndex() ? true : bInvalidSelection
3660           Выходит из ближайшего цикла или switch — break;
3661         Ветка EAggCollisionShape::Sphere
3661           Записывает в bInvalidSelection значение BodySetup->AggGeom.SphereElems.Num() <= Selection.GetPrimitiveIndex() ? true : bInvalidSelection
3661           Выходит из ближайшего цикла или switch — break;
3662         Ветка EAggCollisionShape::Sphyl
3662           Записывает в bInvalidSelection значение BodySetup->AggGeom.SphylElems.Num() <= Selection.GetPrimitiveIndex() ? true : bInvalidSelection
3662           Выходит из ближайшего цикла или switch — break;
3663         Ветка EAggCollisionShape::TaperedCapsule
3663           Записывает в bInvalidSelection значение BodySetup->AggGeom.TaperedCapsuleElems.Num() <= Selection.GetPrimitiveIndex() ? true : bInvalidSelection
3663           Выходит из ближайшего цикла или switch — break;
3664         Ветка default
3664           Записывает в bInvalidSelection значение true
3667     Иначе
3669       Записывает в bInvalidSelection значение true
3674 Цикл — for(UPhysicsAssetEditorSelection::Iterator Itr = SelectedConstraints().CreateConstIterator(); Itr && (bInvalidSelection == false); ++Itr)
3676   Объявляет — const FSelection& Selection = *Itr;
3677   Если (PhysicsAsset->ConstraintSetup.Num() <= Selection.Index)
3679     Записывает в bInvalidSelection значение true
3683 Если (bInvalidSelection)
3686   Вызывает SelectedObjects->ClearSelectionWithoutTransaction(FSelection::Body | FSelection::Constraint)
3689 Вызывает BroadcastPreviewChanged()
3690 Вызывает BroadcastHierarchyChanged()
3691 Вызывает BroadcastSelectionChanged()
3692 Вызывает InitializeOverlappingBodyPairs()
```

<a id="sym-1076464"></a>

## FPhysicsAssetEditorSharedData::Redo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3695 · function

```
void FPhysicsAssetEditorSharedData::Redo()
```

AST · строки 3695–3711

```
3697 Если (bRunningSimulation)
3699   Завершает вызов без значения
3702 Вызывает ClearSelectedBody()
3703 Вызывает ClearSelectedConstraints()
3705 Вызывает GEditor->RedoTransaction()
3706 Вызывает PhysicsAsset->UpdateBodySetupIndexMap()
3708 Вызывает BroadcastPreviewChanged()
3709 Вызывает BroadcastHierarchyChanged()
3710 Вызывает BroadcastSelectionChanged()
```

<a id="sym-1076465"></a>

## FPhysicsAssetEditorSharedData::AddReferencedObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3713 · function

```
void FPhysicsAssetEditorSharedData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 3713–3726

```
3715 Вызывает Collector.AddReferencedObject(PhysicsAsset)
3716 Вызывает Collector.AddReferencedObject(EditorSkelComp)
3717 Вызывает Collector.AddReferencedObject(PhysicalAnimationComponent)
3718 Вызывает Collector.AddReferencedObject(EditorOptions)
3719 Вызывает Collector.AddReferencedObject(MouseHandle)
3720 Вызывает Collector.AddReferencedObject(SelectedObjects)
3722 Если (PreviewScene != nullptr)
3724   Вызывает PreviewScene.Pin()->AddReferencedObjects(Collector)
```

<a id="sym-1076466"></a>

## FPhysicsAssetEditorSharedData::ForceDisableSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3728 · function

```
void FPhysicsAssetEditorSharedData::ForceDisableSimulation()
```

AST · строки 3728–3741

```
3731 Цикл — for (int32 BodyIdx = 0; BodyIdx < EditorSkelComp->Bodies.Num(); ++BodyIdx)
3733   Если (FBodyInstance* BodyInst = EditorSkelComp->Bodies[BodyIdx])
3735     Если (UBodySetup* PhysAssetBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIdx])
3737       Вызывает BodyInst->SetInstanceSimulatePhysics(false)
```

<a id="sym-1076467"></a>

## FPhysicsAssetEditorSharedData::UpdateClothPhysics

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3743 · function

```
void FPhysicsAssetEditorSharedData::UpdateClothPhysics()
```

AST · строки 3743–3755

```
3745 Если (EditorSkelComp)
3747   Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : EditorSkelComp->GetClothingSimulationInstances())
3749     Если (ClothingSimulationInstance.GetClothingSimulationInteractor())
3751       Вызывает ClothingSimulationInstance.GetClothingSimulationInteractor()->PhysicsAssetUpdated()
```

<a id="sym-1076468"></a>

## FPhysicsAssetEditorSharedData::GetSelectedCoMPosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3757 · function

```
FVector FPhysicsAssetEditorSharedData::GetSelectedCoMPosition()
```

AST · строки 3757–3773

```
3759 Если (const FSelection* const SelectedCoM = GetSelectedCoM())
3761   Если (const FVector* const ManipulatedBodyCoMPosition = FindManipulatedBodyCoMPosition(SelectedCoM->Index))
3764     Возвращает *ManipulatedBodyCoMPosition
3766   Иначе
3768     Возвращает EditorSkelComp->Bodies[SelectedCoM->Index]->GetCOMPosition()
3772 Возвращает FVector::ZeroVector
```

<a id="sym-1076469"></a>

## FPhysicsAssetEditorSharedData::GetRenderSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3776 · function

```
FPhysicsAssetRenderSettings * FPhysicsAssetEditorSharedData::GetRenderSettings() const
```

Возвращает результат UPhysicsAssetRenderUtilities::GetSettings с аргументами PhysicsAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3776–3779

```
3778 Возвращает UPhysicsAssetRenderUtilities::GetSettings(PhysicsAsset)
```

<a id="sym-1076470"></a>

## FPhysicsAssetEditorSharedData::BeginManipulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3781 · function

```
void FPhysicsAssetEditorSharedData::BeginManipulation()
```

AST · строки 3781–3786

```
3783 Вызывает RecordSelectedCoM()
3785 Записывает в bManipulating значение true
```

<a id="sym-1076471"></a>

## FPhysicsAssetEditorSharedData::EndManipulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3788 · function

```
void FPhysicsAssetEditorSharedData::EndManipulation()
```

AST · строки 3788–3794

```
3790 Записывает в bManipulating значение false
3791 Записывает в bShouldUpdatedSelectedCoMs значение true
3793 Вызывает RefreshPhysicsAssetChange(PhysicsAsset, false)
```

<a id="sym-1076472"></a>

## FPhysicsAssetEditorSharedData::FindOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3796 · function

```
void FPhysicsAssetEditorSharedData::FindOverlappingBodyPairs(const int32 InBodyIndex,TArray<TPair<int32,int32>> & OutCollidingBodyPairs)
```

AST · строки 3796–3816

```
3798 Если (PhysicsAsset->SkeletalBodySetups.IsValidIndex(InBodyIndex) && (PhysicsAsset->SkeletalBodySetups[InBodyIndex]->DefaultInstance.GetCollisionEnabled() != ECollisionEnabled::NoCollision))
3800   Объявляет — auto CreateCollisionPair = [](const int32 IndexA, const int32 IndexB) { return (IndexA < IndexB) ? TPair<int32, int32>(IndexA, IndexB) : TPair<int32, int32>(IndexB, IndexA); };
3805   Цикл — for (int32 BodyIndex = 0, BodyCount = PhysicsAsset->SkeletalBodySetups.Num(); BodyIndex < BodyCount; ++BodyIndex)
3807     Если (BodyIndex != InBodyIndex)
3809       Если (IsBodyPairCollisionEnabled(PhysicsAsset, InBodyIndex, BodyIndex) && DoBodiesOverlap(PhysicsAsset->SkeletalBodySetups[InBodyIndex], PhysicsAsset->SkeletalBodySetups[BodyIndex], PhysicsAsset, EditorSkelComp))
3811         Вызывает OutCollidingBodyPairs.AddUnique(CreateCollisionPair(BodyIndex, InBodyIndex))
```

<a id="sym-1076473"></a>

## FPhysicsAssetEditorSharedData::FindOverlappingBodyPairs::__anona509a2aa1702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3801 · function

```
FPhysicsAssetEditorSharedData::FindOverlappingBodyPairs::__anona509a2aa1702(const int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 3801–3803

```
3800 Захват лямбды — []
3802 Возвращает (IndexA < IndexB) ? TPair<int32, int32>(IndexA, IndexB) : TPair<int32, int32>(IndexB, IndexA)
```

<a id="sym-1076474"></a>

## FPhysicsAssetEditorSharedData::RemoveOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3818 · function

```
void FPhysicsAssetEditorSharedData::RemoveOverlappingBodyPairs(const int32 InBodyIndex,TArray<TPair<int32,int32>> & OutCollidingBodyPairs)
```

AST · строки 3818–3826

```
3820 Объявляет — auto PairContainsIndex = [InBodyIndex](const TPair<int32, int32>& Element) { return (Element.Key == InBodyIndex) || (Element.Value == InBodyIndex); };
3825 Вызывает OutCollidingBodyPairs.RemoveAll(PairContainsIndex)
```

<a id="sym-1076475"></a>

## FPhysicsAssetEditorSharedData::RemoveOverlappingBodyPairs::__anona509a2aa1802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3821 · function

```
FPhysicsAssetEditorSharedData::RemoveOverlappingBodyPairs::__anona509a2aa1802(const TPair<int32, int32>& Element)
```

Лямбда AST · строки 3821–3823

```
3820 Захват лямбды — [InBodyIndex]
3822 Возвращает (Element.Key == InBodyIndex) || (Element.Value == InBodyIndex)
```

<a id="sym-1076476"></a>

## FPhysicsAssetEditorSharedData::InitializeOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3828 · function

```
void FPhysicsAssetEditorSharedData::InitializeOverlappingBodyPairs()
```

AST · строки 3828–3836

```
3830 Вызывает OverlappingCollidingBodyPairs.Reset()
3832 Цикл — for (int32 BodyIndex = 0, BodyCount = PhysicsAsset->SkeletalBodySetups.Num(); BodyIndex < BodyCount; ++BodyIndex)
3834   Вызывает FindOverlappingBodyPairs(BodyIndex, OverlappingCollidingBodyPairs)
```

<a id="sym-1076477"></a>

## FPhysicsAssetEditorSharedData::UpdateOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3838 · function

```
void FPhysicsAssetEditorSharedData::UpdateOverlappingBodyPairs(const int32 InBodyIndex)
```

AST · строки 3838–3842

```
3840 Вызывает RemoveOverlappingBodyPairs(InBodyIndex, OverlappingCollidingBodyPairs)
3841 Вызывает FindOverlappingBodyPairs(InBodyIndex, OverlappingCollidingBodyPairs)
```

<a id="sym-1076478"></a>

## FPhysicsAssetEditorSharedData::IsBodyOverlapping

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3844 · function

```
bool FPhysicsAssetEditorSharedData::IsBodyOverlapping(const int32 InBodyIndex) const
```

AST · строки 3844–3852

```
3846 Объявляет — auto PairContainsIndex = [InBodyIndex](const TPair<int32, int32>& Element) // TODO - avoid duplication { return (Element.Key == InBodyIndex) || (Element.Value == InBodyIndex); };
3851 Возвращает Algo::FindByPredicate(OverlappingCollidingBodyPairs, PairContainsIndex) != nullptr
```

<a id="sym-1076479"></a>

## FPhysicsAssetEditorSharedData::IsBodyOverlapping::__anona509a2aa1902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3847 · function

```
FPhysicsAssetEditorSharedData::IsBodyOverlapping::__anona509a2aa1902(const TPair<int32, int32>& Element)
```

Лямбда AST · строки 3847–3849

```
3846 Захват лямбды — [InBodyIndex]
3848 Возвращает (Element.Key == InBodyIndex) || (Element.Value == InBodyIndex)
```

<a id="sym-1076480"></a>

## FPhysicsAssetEditorSharedData::ShouldShowBodyOverlappingHighlight

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3854 · function

```
bool FPhysicsAssetEditorSharedData::ShouldShowBodyOverlappingHighlight(const int32 InBodyIndex) const
```

AST · строки 3854–3857

```
3856 Возвращает IsHighlightingOverlapingBodies() && IsBodyOverlapping(InBodyIndex)
```

<a id="sym-1076481"></a>

## FPhysicsAssetEditorSharedData::ToggleHighlightOverlapingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3859 · function

```
void FPhysicsAssetEditorSharedData::ToggleHighlightOverlapingBodies()
```

AST · строки 3859–3863

```
3861 Записывает в EditorOptions->bHighlightOverlapingBodies значение ~EditorOptions->bHighlightOverlapingBodies
3862 Вызывает EditorOptions->SaveConfig()
```

<a id="sym-1076482"></a>

## FPhysicsAssetEditorSharedData::IsHighlightingOverlapingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.cpp, строка 3865 · function

```
bool FPhysicsAssetEditorSharedData::IsHighlightingOverlapingBodies() const
```

AST · строки 3865–3868

```
3867 Возвращает EditorOptions->bHighlightOverlapingBodies
```

<a id="sym-1076483"></a>

## FScopedBulkSelection::FScopedBulkSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 31 · prototype

```
FScopedBulkSelection::FScopedBulkSelection(TSharedPtr<FPhysicsAssetEditorSharedData> InSharedData)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076280)

<a id="sym-1076484"></a>

## FScopedBulkSelection::~FScopedBulkSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 32 · prototype

```
FScopedBulkSelection::~FScopedBulkSelection()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076281)

<a id="sym-1076485"></a>

## UPhysicsAssetCollisionPair::Set

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 48 · function

```
void UPhysicsAssetCollisionPair::Set(const FName InBoneNameA,const FName InBoneNameB)
```

AST · строки 48–52

```
50 Записывает в BoneNameA значение InBoneNameA
51 Записывает в BoneNameB значение InBoneNameB
```

<a id="sym-1076486"></a>

## FPhysicsAssetEditorSharedData::FPhysicsAssetEditorSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 73 · prototype

```
FPhysicsAssetEditorSharedData::FPhysicsAssetEditorSharedData()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076282)

Комментарий исходника

```
Constructor/Destructor
```

<a id="sym-1076487"></a>

## FPhysicsAssetEditorSharedData::~FPhysicsAssetEditorSharedData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 74 · prototype

```
FPhysicsAssetEditorSharedData::~FPhysicsAssetEditorSharedData()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076283)

<a id="sym-1076488"></a>

## FPhysicsAssetEditorSharedData::Initialize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 87 · prototype

```
void FPhysicsAssetEditorSharedData::Initialize(const TSharedRef<IPersonaPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076284)

Комментарий исходника

```
Initializes members
```

<a id="sym-1076489"></a>

## FPhysicsAssetEditorSharedData::CachePreviewMesh

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 90 · prototype

```
void FPhysicsAssetEditorSharedData::CachePreviewMesh()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076288)

Комментарий исходника

```
Caches a preview mesh. Sets us to a default mesh if none is set yet (or if an older one got deleted)
```

<a id="sym-1076490"></a>

## FPhysicsAssetEditorSharedData::GetCurrentMeshViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 93 · prototype

```
EPhysicsAssetEditorMeshViewMode FPhysicsAssetEditorSharedData::GetCurrentMeshViewMode(bool bSimulation)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076309)

Комментарий исходника

```
Accessor for mesh view mode, allows access for simulation and non-simulation modes
```

<a id="sym-1076491"></a>

## FPhysicsAssetEditorSharedData::GetCurrentCenterOfMassViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 96 · prototype

```
EPhysicsAssetEditorCenterOfMassViewMode FPhysicsAssetEditorSharedData::GetCurrentCenterOfMassViewMode(const bool bSimulation) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076310)

Комментарий исходника

```
Accessor for Center of Mass view mode, allows access for simulation and non-simulation modes
```

<a id="sym-1076492"></a>

## FPhysicsAssetEditorSharedData::GetCurrentCollisionViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 99 · prototype

```
EPhysicsAssetEditorCollisionViewMode FPhysicsAssetEditorSharedData::GetCurrentCollisionViewMode(bool bSimulation)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076311)

Комментарий исходника

```
Accessor for collision view mode, allows access for simulation and non-simulation modes
```

<a id="sym-1076493"></a>

## FPhysicsAssetEditorSharedData::GetCurrentConstraintViewMode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 102 · prototype

```
EPhysicsAssetEditorConstraintViewMode FPhysicsAssetEditorSharedData::GetCurrentConstraintViewMode(bool bSimulation)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076312)

Комментарий исходника

```
Accessor for constraint view mode, allows access for simulation and non-simulation modes
```

<a id="sym-1076494"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 105 · prototype

```
void FPhysicsAssetEditorSharedData::ClearSelectedConstraints()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076383)

Комментарий исходника

```
Clear all of the selected constraints
```

<a id="sym-1076495"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 108 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedConstraints(const int32 ConstraintIndex,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076384)

Комментарий исходника

```
Add or remove a constraint from the current selection
```

<a id="sym-1076496"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 111 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedConstraints(const TArray<int32> & ConstraintsIndices,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076385)

Комментарий исходника

```
Add or remove a collection of constraints from the current selection
```

<a id="sym-1076497"></a>

## FPhysicsAssetEditorSharedData::SetSelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 114 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedConstraints(const TArray<int32> & ConstraintsIndices)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076386)

Комментарий исходника

```
Set the current selection
```

<a id="sym-1076498"></a>

## FPhysicsAssetEditorSharedData::IsConstraintSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 117 · prototype

```
bool FPhysicsAssetEditorSharedData::IsConstraintSelected(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076387)

Комментарий исходника

```
Check whether the constraint at the specified index is selected
```

<a id="sym-1076499"></a>

## FPhysicsAssetEditorSharedData::GetConstraintWorldTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 120 · prototype

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintWorldTM(const FSelection * Constraint,EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076450)

Комментарий исходника

```
Get the world transform of the specified selected constraint
```

<a id="sym-1076500"></a>

## FPhysicsAssetEditorSharedData::GetConstraintWorldTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 123 · prototype

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintWorldTM(const UPhysicsConstraintTemplate * const ConstraintSetup,const EConstraintFrame::Type Frame,const float Scale=1.0f) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076448)

Комментарий исходника

```
Get the world transform of the specified constraint
```

<a id="sym-1076501"></a>

## FPhysicsAssetEditorSharedData::GetConstraintMatrix

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 126 · prototype

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintMatrix(int32 ConstraintIndex,EConstraintFrame::Type Frame,float Scale) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076449)

Комментарий исходника

```
Get the world transform of the specified constraint
```

<a id="sym-1076502"></a>

## FPhysicsAssetEditorSharedData::GetConstraintBodyTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 129 · prototype

```
FTransform FPhysicsAssetEditorSharedData::GetConstraintBodyTM(const UPhysicsConstraintTemplate * ConstraintSetup,EConstraintFrame::Type Frame) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076447)

Комментарий исходника

```
Get the body transform of the specified constraint
```

<a id="sym-1076503"></a>

## FPhysicsAssetEditorSharedData::SetConstraintRelTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 132 · prototype

```
void FPhysicsAssetEditorSharedData::SetConstraintRelTM(const FSelection * Constraint,const FTransform & RelTM)
```

Комментарий исходника

```
Set the constraint relative transform
```

<a id="sym-1076504"></a>

## FPhysicsAssetEditorSharedData::SetSelectedConstraintRelTM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 135 · function

```
void FPhysicsAssetEditorSharedData::SetSelectedConstraintRelTM(const FTransform & RelTM)
```

AST · строки 135–138

```
137 Вызывает SetConstraintRelTM(GetSelectedConstraint(), RelTM)
```

<a id="sym-1076505"></a>

## FPhysicsAssetEditorSharedData::SnapConstraintToBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 141 · prototype

```
void FPhysicsAssetEditorSharedData::SnapConstraintToBone(const int32 ConstraintIndex,const EConstraintTransformComponentFlags ComponentFlags=EConstraintTransformComponentFlags::All)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076433)

Комментарий исходника

```
Snaps a constraint at the specified index to it's bone
```

<a id="sym-1076506"></a>

## FPhysicsAssetEditorSharedData::SnapConstraintToBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 144 · prototype

```
void FPhysicsAssetEditorSharedData::SnapConstraintToBone(FConstraintInstance & ConstraintInstance,const EConstraintTransformComponentFlags ComponentFlags=EConstraintTransformComponentFlags::All)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076434)

Комментарий исходника

```
Snaps the specified constraint to it's bone
```

<a id="sym-1076507"></a>

## FPhysicsAssetEditorSharedData::PasteConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 147 · prototype

```
void FPhysicsAssetEditorSharedData::PasteConstraintProperties()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076436)

Комментарий исходника

```
Paste the currently-copied constraint properties onto the single selected constraint
```

<a id="sym-1076508"></a>

## FPhysicsAssetEditorSharedData::CycleCurrentConstraintOrientation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 151 · prototype

```
void FPhysicsAssetEditorSharedData::CycleCurrentConstraintOrientation()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076438)

Комментарий исходника

```
Cycles the rows of the transform matrix for the selected constraint. Assumes the selected constraint
is valid and that we are in constraint editing mode
```

<a id="sym-1076509"></a>

## FPhysicsAssetEditorSharedData::CycleCurrentConstraintActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 154 · prototype

```
void FPhysicsAssetEditorSharedData::CycleCurrentConstraintActive()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076439)

Комментарий исходника

```
Cycles the active constraint
```

<a id="sym-1076510"></a>

## FPhysicsAssetEditorSharedData::ToggleConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 157 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleConstraint(EPhysicsAssetEditorConstraintType Constraint)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076440)

Комментарий исходника

```
Cycles the active constraint between locked and limited
```

<a id="sym-1076511"></a>

## FPhysicsAssetEditorSharedData::IsAngularConstraintLocked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 160 · prototype

```
bool FPhysicsAssetEditorSharedData::IsAngularConstraintLocked(EPhysicsAssetEditorConstraintType Constraint) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076441)

Комментарий исходника

```
Gets whether the active constraint is locked
```

<a id="sym-1076512"></a>

## FPhysicsAssetEditorSharedData::DeleteBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 162 · prototype

```
void FPhysicsAssetEditorSharedData::DeleteBody(int32 DelBodyIndex,bool bRefreshComponent=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076442)

<a id="sym-1076513"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentSelection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 165 · prototype

```
void FPhysicsAssetEditorSharedData::DeleteCurrentSelection()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076443)

Комментарий исходника

```
Deletes all currently selected objects
```

<a id="sym-1076514"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 168 · prototype

```
void FPhysicsAssetEditorSharedData::DeleteCurrentBody()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076444)

Комментарий исходника

```
Deletes the currently selected bodies and all their primitives
```

<a id="sym-1076515"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentPrim

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 171 · prototype

```
void FPhysicsAssetEditorSharedData::DeleteCurrentPrim()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076445)

Комментарий исходника

```
Deletes the currently selected primitives
```

<a id="sym-1076516"></a>

## FPhysicsAssetEditorSharedData::DeleteCurrentConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 174 · prototype

```
void FPhysicsAssetEditorSharedData::DeleteCurrentConstraint()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076451)

Комментарий исходника

```
Deletes the currently selected constraints
```

<a id="sym-1076517"></a>

## FPhysicsAssetEditorSharedData::SetGroupSelectionActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 177 · prototype

```
void FPhysicsAssetEditorSharedData::SetGroupSelectionActive(const bool bIsActive)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076334)

<a id="sym-1076518"></a>

## FPhysicsAssetEditorSharedData::IsGroupSelectionActive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 178 · prototype

```
bool FPhysicsAssetEditorSharedData::IsGroupSelectionActive() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076335)

<a id="sym-1076519"></a>

## FPhysicsAssetEditorSharedData::ModifySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 180 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelected(const TArray<FSelection> & InSelectedElements,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076336)

<a id="sym-1076520"></a>

## FPhysicsAssetEditorSharedData::SetSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 181 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelected(const TArray<FSelection> & InSelectedElements)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076338)

<a id="sym-1076521"></a>

## FPhysicsAssetEditorSharedData::IsSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 182 · prototype

```
bool FPhysicsAssetEditorSharedData::IsSelected(const FSelection & InSelection) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076340)

<a id="sym-1076522"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 185 · prototype

```
void FPhysicsAssetEditorSharedData::ClearSelectedCoMs()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076347)

Комментарий исходника

```
Center of Mass Selection
```

<a id="sym-1076523"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 186 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedCoMs(const FSelection & InSelectedCoM,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076348)

<a id="sym-1076524"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 187 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedCoMs(const TArray<FSelection> & InSelectedElements,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076349)

<a id="sym-1076525"></a>

## FPhysicsAssetEditorSharedData::SetSelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 188 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedCoMs(const FSelection & InSelectedElement)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076350)

<a id="sym-1076526"></a>

## FPhysicsAssetEditorSharedData::SetSelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 189 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedCoMs(const TArray<FSelection> & InSelectedElements)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076351)

<a id="sym-1076527"></a>

## FPhysicsAssetEditorSharedData::IsCoMSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 190 · prototype

```
bool FPhysicsAssetEditorSharedData::IsCoMSelected(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076352)

<a id="sym-1076528"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 193 · prototype

```
void FPhysicsAssetEditorSharedData::ClearSelectedBody()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076353)

Комментарий исходника

```
Body Selection
```

<a id="sym-1076529"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 194 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const FSelection & Body,bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076354)

<a id="sym-1076530"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 195 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const TArray<FSelection> & Bodies,bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076355)

<a id="sym-1076531"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 196 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const FSelection & InSelectedElement)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076356)

<a id="sym-1076532"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 197 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const TArray<FSelection> & Bodies)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076357)

<a id="sym-1076533"></a>

## FPhysicsAssetEditorSharedData::IsBodySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 198 · prototype

```
bool FPhysicsAssetEditorSharedData::IsBodySelected(const FSelection & Body) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076362)

<a id="sym-1076534"></a>

## FPhysicsAssetEditorSharedData::IsBodySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 199 · prototype

```
bool FPhysicsAssetEditorSharedData::IsBodySelected(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076363)

<a id="sym-1076535"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 201 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const int32 BodyIndex,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076358)

<a id="sym-1076536"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 202 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedBodies(const TArray<int32> & BodiesIndices,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076359)

<a id="sym-1076537"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 203 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076360)

<a id="sym-1076538"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 204 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodies(const TArray<int32> & BodiesIndices)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076361)

<a id="sym-1076539"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesAllPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 206 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodiesAllPrimitive(const TArray<int32> & BodiesIndices,bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076317)

<a id="sym-1076540"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitivesWithCollisionType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 207 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitivesWithCollisionType(const TArray<int32> & BodiesIndices,const ECollisionEnabled::Type CollisionType,bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076319)

<a id="sym-1076541"></a>

## FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 208 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedBodiesPrimitives(const TArray<int32> & BodiesIndices,bool bSelected,const TFunction<bool (const TArray<FSelection> &,const int32 BodyIndex,const FKShapeElem &)> & Predicate)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076321)

<a id="sym-1076542"></a>

## FPhysicsAssetEditorSharedData::ClearSelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 211 · prototype

```
void FPhysicsAssetEditorSharedData::ClearSelectedPrimitives()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076342)

Комментарий исходника

```
Primitives Selection
```

<a id="sym-1076543"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 212 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedPrimitives(const FSelection & InSelectedPrimitive,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076343)

<a id="sym-1076544"></a>

## FPhysicsAssetEditorSharedData::ModifySelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 213 · prototype

```
void FPhysicsAssetEditorSharedData::ModifySelectedPrimitives(const TArray<FSelection> & InSelectedElements,const bool bSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076344)

<a id="sym-1076545"></a>

## FPhysicsAssetEditorSharedData::SetSelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 214 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedPrimitives(const FSelection & InSelectedElement)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076345)

<a id="sym-1076546"></a>

## FPhysicsAssetEditorSharedData::SetSelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 215 · prototype

```
void FPhysicsAssetEditorSharedData::SetSelectedPrimitives(const TArray<FSelection> & InSelectedElements)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076346)

<a id="sym-1076547"></a>

## FPhysicsAssetEditorSharedData::ToggleSelectionType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 217 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleSelectionType(bool bIgnoreUserConstraints=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076365)

<a id="sym-1076548"></a>

## FPhysicsAssetEditorSharedData::ToggleShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 218 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleShowSelected()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076366)

<a id="sym-1076549"></a>

## FPhysicsAssetEditorSharedData::IsBodyHidden

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 219 · prototype

```
bool FPhysicsAssetEditorSharedData::IsBodyHidden(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076368)

<a id="sym-1076550"></a>

## FPhysicsAssetEditorSharedData::IsConstraintHidden

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 220 · prototype

```
bool FPhysicsAssetEditorSharedData::IsConstraintHidden(const int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076369)

<a id="sym-1076551"></a>

## FPhysicsAssetEditorSharedData::HideBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 221 · prototype

```
void FPhysicsAssetEditorSharedData::HideBody(const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076370)

<a id="sym-1076552"></a>

## FPhysicsAssetEditorSharedData::ShowBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 222 · prototype

```
void FPhysicsAssetEditorSharedData::ShowBody(const int32 BodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076371)

<a id="sym-1076553"></a>

## FPhysicsAssetEditorSharedData::HideConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 223 · prototype

```
void FPhysicsAssetEditorSharedData::HideConstraint(const int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076372)

<a id="sym-1076554"></a>

## FPhysicsAssetEditorSharedData::ShowConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 224 · prototype

```
void FPhysicsAssetEditorSharedData::ShowConstraint(const int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076373)

<a id="sym-1076555"></a>

## FPhysicsAssetEditorSharedData::ShowAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 225 · prototype

```
void FPhysicsAssetEditorSharedData::ShowAll()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076374)

<a id="sym-1076556"></a>

## FPhysicsAssetEditorSharedData::HideAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 226 · prototype

```
void FPhysicsAssetEditorSharedData::HideAll()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076377)

<a id="sym-1076557"></a>

## FPhysicsAssetEditorSharedData::HideAllBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 227 · prototype

```
void FPhysicsAssetEditorSharedData::HideAllBodies()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076375)

<a id="sym-1076558"></a>

## FPhysicsAssetEditorSharedData::HideAllConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 228 · prototype

```
void FPhysicsAssetEditorSharedData::HideAllConstraints()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076376)

<a id="sym-1076559"></a>

## FPhysicsAssetEditorSharedData::ToggleShowOnlyColliding

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 229 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleShowOnlyColliding()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076380)

<a id="sym-1076560"></a>

## FPhysicsAssetEditorSharedData::ToggleShowOnlyConstrained

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 230 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleShowOnlyConstrained()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076381)

<a id="sym-1076561"></a>

## FPhysicsAssetEditorSharedData::ToggleShowOnlySelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 231 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleShowOnlySelected()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076367)

<a id="sym-1076562"></a>

## FPhysicsAssetEditorSharedData::ShowSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 232 · prototype

```
void FPhysicsAssetEditorSharedData::ShowSelected()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076378)

<a id="sym-1076563"></a>

## FPhysicsAssetEditorSharedData::HideSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 233 · prototype

```
void FPhysicsAssetEditorSharedData::HideSelected()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076379)

<a id="sym-1076564"></a>

## FPhysicsAssetEditorSharedData::RefreshPhysicsAssetChange

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 234 · prototype

```
void FPhysicsAssetEditorSharedData::RefreshPhysicsAssetChange(const UPhysicsAsset * InPhysAsset,bool bFullClothRefresh=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076316)

<a id="sym-1076565"></a>

## FPhysicsAssetEditorSharedData::MakeNewBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 237 · prototype

```
void FPhysicsAssetEditorSharedData::MakeNewBody(int32 NewBoneIndex,bool bAutoSelect=true,TConstArrayView<int32> BoneIndicesInCreation=TConstArrayView<int32> ())
```

[Разбор связанной реализации](symbols-1077.md#sym-1076426)

Комментарий исходника

```
The optional BoneIndicesInCreation can contain a list of bone indices that will be created -
for when bones are checked to see if they are (or will be) physical.
```

<a id="sym-1076566"></a>

## FPhysicsAssetEditorSharedData::MakeNewBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 240 · prototype

```
void FPhysicsAssetEditorSharedData::MakeNewBody(const FPhysAssetCreateParams & NewBodyData,const int32 NewBoneIndex,const bool bAutoSelect=true,TConstArrayView<int32> BoneIndicesInCreation=TConstArrayView<int32> ())
```

[Разбор связанной реализации](symbols-1077.md#sym-1076427)

<a id="sym-1076567"></a>

## FPhysicsAssetEditorSharedData::RecreateBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 243 · prototype

```
void FPhysicsAssetEditorSharedData::RecreateBody(const int32 BoneIndex,const bool bAutoSelect=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076424)

<a id="sym-1076568"></a>

## FPhysicsAssetEditorSharedData::RecreateBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 244 · prototype

```
void FPhysicsAssetEditorSharedData::RecreateBody(const FPhysAssetCreateParams & BodyData,const int32 BoneIndex,const bool bAutoSelect=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076425)

<a id="sym-1076569"></a>

## FPhysicsAssetEditorSharedData::MakeOrRecreateBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 245 · prototype

```
void FPhysicsAssetEditorSharedData::MakeOrRecreateBody(const int32 NewBoneIndex,const bool bAutoSelect=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076428)

<a id="sym-1076570"></a>

## FPhysicsAssetEditorSharedData::MakeNewConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 246 · prototype

```
void FPhysicsAssetEditorSharedData::MakeNewConstraints(int32 ParentBodyIndex,const TArray<int32> & ChildBodyIndices)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076430)

<a id="sym-1076571"></a>

## FPhysicsAssetEditorSharedData::MakeNewConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 247 · prototype

```
void FPhysicsAssetEditorSharedData::MakeNewConstraint(int32 ParentBodyIndex,int32 ChildBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076431)

<a id="sym-1076572"></a>

## FPhysicsAssetEditorSharedData::CopySelectedBodiesAndConstraintsToClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 248 · prototype

```
void FPhysicsAssetEditorSharedData::CopySelectedBodiesAndConstraintsToClipboard(int32 & OutNumCopiedBodies,int32 & OutNumCopiedConstraints,int32 & OutNumCopiedDisabledCollisionPairs)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076407)

<a id="sym-1076573"></a>

## FPhysicsAssetEditorSharedData::CanPasteBodiesAndConstraintsFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 249 · prototype

```
bool FPhysicsAssetEditorSharedData::CanPasteBodiesAndConstraintsFromClipboard() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076412)

<a id="sym-1076574"></a>

## FPhysicsAssetEditorSharedData::PasteBodiesAndConstraintsFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 250 · prototype

```
void FPhysicsAssetEditorSharedData::PasteBodiesAndConstraintsFromClipboard(int32 & OutNumPastedBodies,int32 & OutNumPastedConstraints,int32 & OutNumPastedDisabledCollisionPairs)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076413)

<a id="sym-1076575"></a>

## FPhysicsAssetEditorSharedData::CopySelectedShapesToClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 251 · prototype

```
void FPhysicsAssetEditorSharedData::CopySelectedShapesToClipboard(int32 & OutNumCopiedShapes,int32 & OutNumBodiesCopiedFrom)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076415)

<a id="sym-1076576"></a>

## FPhysicsAssetEditorSharedData::CanPasteShapesFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 252 · prototype

```
bool FPhysicsAssetEditorSharedData::CanPasteShapesFromClipboard() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076416)

<a id="sym-1076577"></a>

## FPhysicsAssetEditorSharedData::PasteShapesFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 253 · prototype

```
void FPhysicsAssetEditorSharedData::PasteShapesFromClipboard(int32 & OutNumPastedShapes,int32 & OutNumBodiesPastedInto)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076417)

<a id="sym-1076578"></a>

## FPhysicsAssetEditorSharedData::CopyBodyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 254 · prototype

```
void FPhysicsAssetEditorSharedData::CopyBodyProperties()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076418)

<a id="sym-1076579"></a>

## FPhysicsAssetEditorSharedData::CopyConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 255 · prototype

```
void FPhysicsAssetEditorSharedData::CopyConstraintProperties()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076435)

<a id="sym-1076580"></a>

## FPhysicsAssetEditorSharedData::PasteBodyProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 256 · prototype

```
void FPhysicsAssetEditorSharedData::PasteBodyProperties()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076419)

<a id="sym-1076581"></a>

## FPhysicsAssetEditorSharedData::CopyBodyName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 257 · prototype

```
void FPhysicsAssetEditorSharedData::CopyBodyName()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076420)

<a id="sym-1076582"></a>

## FPhysicsAssetEditorSharedData::WeldSelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 258 · prototype

```
bool FPhysicsAssetEditorSharedData::WeldSelectedBodies(bool bWeld=true)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076421)

<a id="sym-1076583"></a>

## FPhysicsAssetEditorSharedData::Mirror

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 259 · prototype

```
void FPhysicsAssetEditorSharedData::Mirror()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076308)

<a id="sym-1076584"></a>

## FPhysicsAssetEditorSharedData::AutoNamePrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 262 · prototype

```
void FPhysicsAssetEditorSharedData::AutoNamePrimitive(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType,int32 PrimitiveIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076405)

Комментарий исходника

```
auto name a primitive, if PrimitiveIndex is INDEX_NONE, then the last primitive of specified typed is renamed
```

<a id="sym-1076585"></a>

## FPhysicsAssetEditorSharedData::AutoNameAllPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 263 · prototype

```
void FPhysicsAssetEditorSharedData::AutoNameAllPrimitives(int32 BodyIndex,EAggCollisionShape::Type PrimitiveType)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076404)

<a id="sym-1076586"></a>

## FPhysicsAssetEditorSharedData::AutoNameAllPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 264 · prototype

```
void FPhysicsAssetEditorSharedData::AutoNameAllPrimitives(int32 BodyIndex,EPhysAssetFitGeomType PrimitiveType)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076403)

<a id="sym-1076587"></a>

## FPhysicsAssetEditorSharedData::ToggleSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 267 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleSimulation()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076452)

Комментарий исходника

```
Toggle simulation on and off
```

<a id="sym-1076588"></a>

## FPhysicsAssetEditorSharedData::OpenNewBodyDlg

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 270 · prototype

```
void FPhysicsAssetEditorSharedData::OpenNewBodyDlg()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076454)

Комментарий исходника

```
Open a new body dialog
```

<a id="sym-1076589"></a>

## FPhysicsAssetEditorSharedData::OpenNewBodyDlg

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 273 · prototype

```
void FPhysicsAssetEditorSharedData::OpenNewBodyDlg(EAppReturnType::Type * NewBodyResponse)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076455)

Комментарий исходника

```
Open a new body dialog, filling in NewBodyResponse when the dialog is closed
```

<a id="sym-1076590"></a>

## FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 276 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget(const FSimpleDelegate & InOnCreate,const FSimpleDelegate & InOnCancel=FSimpleDelegate (),const TAttribute<bool> & InIsEnabled=TAttribute<bool> (),const TAttribute<FText> & InCreateButtonText=TAttribute<FText> (),bool bForNewAsset=false)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076458)

Комментарий исходника

```
Helper function for creating the details panel widget and other controls that form the New body dialog (used by OpenNewBodyDlg and the tools tab)
```

<a id="sym-1076591"></a>

## FPhysicsAssetEditorSharedData::HitBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 279 · prototype

```
void FPhysicsAssetEditorSharedData::HitBone(int32 BodyIndex,EAggCollisionShape::Type PrimType,int32 PrimIndex,bool bGroupSelect)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076313)

Комментарий исходника

```
Handle clicking on a body
```

<a id="sym-1076592"></a>

## FPhysicsAssetEditorSharedData::HitCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 282 · prototype

```
void FPhysicsAssetEditorSharedData::HitCoM(const int32 BodyIndex,const bool bGroupSelect)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076314)

Комментарий исходника

```
Handle clicking on a Center of Mass marker
```

<a id="sym-1076593"></a>

## FPhysicsAssetEditorSharedData::HitConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 285 · prototype

```
void FPhysicsAssetEditorSharedData::HitConstraint(int32 ConstraintIndex,bool bGroupSelect)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076315)

Комментарий исходника

```
Handle clikcing on a constraint
```

<a id="sym-1076594"></a>

## FPhysicsAssetEditorSharedData::PostUndo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 288 · prototype

```
void FPhysicsAssetEditorSharedData::PostUndo()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076463)

Комментарий исходника

```
Undo/Redo
```

<a id="sym-1076595"></a>

## FPhysicsAssetEditorSharedData::Redo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 289 · prototype

```
void FPhysicsAssetEditorSharedData::Redo()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076464)

<a id="sym-1076596"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetweenSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 292 · prototype

```
void FPhysicsAssetEditorSharedData::SetCollisionBetweenSelected(bool bEnableCollision)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076388)

Комментарий исходника

```
Helpers to enable/disable collision on selected bodies
```

<a id="sym-1076597"></a>

## FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 293 · prototype

```
bool FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelected(bool bEnableCollision) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076390)

<a id="sym-1076598"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetweenSelectedAndAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 294 · prototype

```
void FPhysicsAssetEditorSharedData::SetCollisionBetweenSelectedAndAll(bool bEnableCollision)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076392)

<a id="sym-1076599"></a>

## FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelectedAndAll

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 295 · prototype

```
bool FPhysicsAssetEditorSharedData::CanSetCollisionBetweenSelectedAndAll(bool bEnableCollision) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076393)

<a id="sym-1076600"></a>

## FPhysicsAssetEditorSharedData::SetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 298 · prototype

```
void FPhysicsAssetEditorSharedData::SetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076395)

Комментарий исходника

```
Helpers to set primitive-level collision filtering on selected bodies
```

<a id="sym-1076601"></a>

## FPhysicsAssetEditorSharedData::CanSetPrimitiveCollision

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 299 · prototype

```
bool FPhysicsAssetEditorSharedData::CanSetPrimitiveCollision(ECollisionEnabled::Type CollisionEnabled) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076396)

<a id="sym-1076602"></a>

## FPhysicsAssetEditorSharedData::GetIsPrimitiveCollisionEnabled

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 300 · prototype

```
bool FPhysicsAssetEditorSharedData::GetIsPrimitiveCollisionEnabled(ECollisionEnabled::Type CollisionEnabled) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076397)

<a id="sym-1076603"></a>

## FPhysicsAssetEditorSharedData::SetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 301 · prototype

```
void FPhysicsAssetEditorSharedData::SetPrimitiveContributeToMass(bool bContributeToMass)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076398)

<a id="sym-1076604"></a>

## FPhysicsAssetEditorSharedData::CanSetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 302 · prototype

```
bool FPhysicsAssetEditorSharedData::CanSetPrimitiveContributeToMass() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076399)

<a id="sym-1076605"></a>

## FPhysicsAssetEditorSharedData::GetPrimitiveContributeToMass

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 303 · prototype

```
bool FPhysicsAssetEditorSharedData::GetPrimitiveContributeToMass() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076400)

<a id="sym-1076606"></a>

## FPhysicsAssetEditorSharedData::AddReferencedObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 306 · prototype

```
void FPhysicsAssetEditorSharedData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076465)

Комментарий исходника

```
Prevents GC from collecting our objects
```

<a id="sym-1076607"></a>

## FPhysicsAssetEditorSharedData::EnableSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 309 · prototype

```
void FPhysicsAssetEditorSharedData::EnableSimulation(bool bEnableSimulation)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076453)

Комментарий исходника

```
Enables and disables simulation. Used by ToggleSimulation
```

<a id="sym-1076608"></a>

## FPhysicsAssetEditorSharedData::ForceDisableSimulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 312 · prototype

```
void FPhysicsAssetEditorSharedData::ForceDisableSimulation()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076466)

Комментарий исходника

```
Force simulation off for all bodies, regardless of physics type
```

<a id="sym-1076609"></a>

## FPhysicsAssetEditorSharedData::UpdateClothPhysics

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 315 · prototype

```
void FPhysicsAssetEditorSharedData::UpdateClothPhysics()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076467)

Комментарий исходника

```
Update the clothing simulation's (if any) collision
```

<a id="sym-1076610"></a>

## FPhysicsAssetEditorSharedData::BroadcastSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 318 · prototype

```
void FPhysicsAssetEditorSharedData::BroadcastSelectionChanged()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076285)

Комментарий исходника

```
broadcast a selection change ( if bSuspendSelectionBroadcast is false )
```

<a id="sym-1076611"></a>

## FPhysicsAssetEditorSharedData::BroadcastHierarchyChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 321 · prototype

```
void FPhysicsAssetEditorSharedData::BroadcastHierarchyChanged()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076286)

Комментарий исходника

```
broadcast a change in the hierarchy
```

<a id="sym-1076612"></a>

## FPhysicsAssetEditorSharedData::BroadcastPreviewChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 324 · prototype

```
void FPhysicsAssetEditorSharedData::BroadcastPreviewChanged()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076287)

Комментарий исходника

```
broadcast a change in the preview
```

<a id="sym-1076613"></a>

## FPhysicsAssetEditorSharedData::ClipboardHasCompatibleData

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 327 · prototype

```
bool FPhysicsAssetEditorSharedData::ClipboardHasCompatibleData()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076293)

Комментарий исходника

```
Returns true if the clipboard contains data this class can process
```

<a id="sym-1076614"></a>

## FPhysicsAssetEditorSharedData::ToggleShowCom

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 330 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleShowCom()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076294)

Комментарий исходника

```
Control whether we draw a CoM marker in the viewport
```

<a id="sym-1076615"></a>

## FPhysicsAssetEditorSharedData::SetShowCom

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 331 · prototype

```
void FPhysicsAssetEditorSharedData::SetShowCom(bool InValue)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076295)

<a id="sym-1076616"></a>

## FPhysicsAssetEditorSharedData::GetShowCom

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 332 · prototype

```
bool FPhysicsAssetEditorSharedData::GetShowCom() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076296)

<a id="sym-1076617"></a>

## FPhysicsAssetEditorSharedData::GetCOMRenderPosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 335 · prototype

```
FVector FPhysicsAssetEditorSharedData::GetCOMRenderPosition(const int32 BodyIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076297)

Комментарий исходника

```
Returns the correct location to draw a CoM marker in the viewport
```

<a id="sym-1076618"></a>

## FPhysicsAssetEditorSharedData::IsCoMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 337 · prototype

```
bool FPhysicsAssetEditorSharedData::IsCoMAxisFixedInComponentSpace(const int32 BodyIndex,const EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076298)

<a id="sym-1076619"></a>

## FPhysicsAssetEditorSharedData::SetCoMAxisFixedInComponentSpace

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 338 · prototype

```
void FPhysicsAssetEditorSharedData::SetCoMAxisFixedInComponentSpace(const int32 BodyIndex,const EAxis::Type InAxis,const bool bValue)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076299)

<a id="sym-1076620"></a>

## FPhysicsAssetEditorSharedData::CalculateCoMNudgeForWorldSpacePosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 341 · prototype

```
FVector FPhysicsAssetEditorSharedData::CalculateCoMNudgeForWorldSpacePosition(const int32 BodyIndex,const FVector & CoMPositionWorldSpace) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076300)

Комментарий исходника

```
Calculate a Center of Mass nudge (offset) for a given body that will locate that body's CoM at the supplied position in world space.
```

<a id="sym-1076621"></a>

## FPhysicsAssetEditorSharedData::RecordSelectedCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 344 · prototype

```
void FPhysicsAssetEditorSharedData::RecordSelectedCoM()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076301)

Комментарий исходника

```
Make a copy of the current component space CoM position from each selected physics body - called before a change in physics body transform
```

<a id="sym-1076622"></a>

## FPhysicsAssetEditorSharedData::FindManipulatedBodyCoMPosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 346 · function

```
const FVector * FPhysicsAssetEditorSharedData::FindManipulatedBodyCoMPosition(const int32 BodyIndex) const
```

Возвращает результат ManipulatedBodyCoMPositionMap.Find с аргументами BodyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает ManipulatedBodyCoMPositionMap.Find(BodyIndex)
```

<a id="sym-1076623"></a>

## FPhysicsAssetEditorSharedData::FindManipulatedBodyCoMPosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 351 · function

```
FVector * FPhysicsAssetEditorSharedData::FindManipulatedBodyCoMPosition(const int32 BodyIndex)
```

Возвращает результат ManipulatedBodyCoMPositionMap.Find с аргументами BodyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает ManipulatedBodyCoMPositionMap.Find(BodyIndex)
```

<a id="sym-1076624"></a>

## FPhysicsAssetEditorSharedData::PostManipulationUpdateCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 356 · prototype

```
void FPhysicsAssetEditorSharedData::PostManipulationUpdateCoM()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076302)

<a id="sym-1076625"></a>

## FPhysicsAssetEditorSharedData::UpdateCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 357 · prototype

```
void FPhysicsAssetEditorSharedData::UpdateCoM()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076303)

<a id="sym-1076626"></a>

## FPhysicsAssetEditorSharedData::GetSelectedObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 359 · prototype

```
const UPhysicsAssetEditorSelection * FPhysicsAssetEditorSharedData::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076328)

<a id="sym-1076627"></a>

## FPhysicsAssetEditorSharedData::SelectedBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 361 · prototype

```
SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedBodies() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076322)

<a id="sym-1076628"></a>

## FPhysicsAssetEditorSharedData::SelectedCoMs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 362 · prototype

```
SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedCoMs() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076323)

<a id="sym-1076629"></a>

## FPhysicsAssetEditorSharedData::SelectedConstraints

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 363 · prototype

```
SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedConstraints() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076324)

<a id="sym-1076630"></a>

## FPhysicsAssetEditorSharedData::SelectedPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 364 · prototype

```
SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedPrimitives() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076325)

<a id="sym-1076631"></a>

## FPhysicsAssetEditorSharedData::SelectedBodiesAndPrimitives

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 365 · prototype

```
SelectionFilterRange FPhysicsAssetEditorSharedData::SelectedBodiesAndPrimitives() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076326)

<a id="sym-1076632"></a>

## FPhysicsAssetEditorSharedData::UniqueSelectionReferencingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 366 · prototype

```
SelectionUniqueRange FPhysicsAssetEditorSharedData::UniqueSelectionReferencingBodies() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076327)

<a id="sym-1076633"></a>

## FPhysicsAssetEditorSharedData::GetSelectedBodyOrPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 369 · prototype

```
const FSelection * FPhysicsAssetEditorSharedData::GetSelectedBodyOrPrimitive() const
```

Комментарий исходника

```
Returns the most recently selected body or primitive - this is useful as selecting a primitive often acts in the same way as selecting its owning body.
```

<a id="sym-1076634"></a>

## FPhysicsAssetEditorSharedData::GetSelectedBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 370 · prototype

```
const FSelection * FPhysicsAssetEditorSharedData::GetSelectedBody() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076635"></a>

## FPhysicsAssetEditorSharedData::GetSelectedCoM

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 371 · prototype

```
const FSelection * FPhysicsAssetEditorSharedData::GetSelectedCoM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076636"></a>

## FPhysicsAssetEditorSharedData::GetSelectedConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 372 · prototype

```
const FSelection * FPhysicsAssetEditorSharedData::GetSelectedConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076637"></a>

## FPhysicsAssetEditorSharedData::GetSelectedPrimitive

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 373 · prototype

```
const FSelection * FPhysicsAssetEditorSharedData::GetSelectedPrimitive() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1076638"></a>

## FPhysicsAssetEditorSharedData::GetSelectedCoMPosition

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 375 · prototype

```
FVector FPhysicsAssetEditorSharedData::GetSelectedCoMPosition()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076468)

<a id="sym-1076639"></a>

## FPhysicsAssetEditorSharedData::ClearSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 378 · prototype

```
void FPhysicsAssetEditorSharedData::ClearSelected()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076341)

Комментарий исходника

```
Clears all the selected objects
```

<a id="sym-1076640"></a>

## FPhysicsAssetEditorSharedData::ModifySelectionInternal

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 382 · prototype

```
bool FPhysicsAssetEditorSharedData::ModifySelectionInternal(TFunctionRef<bool (void)> SelectionOperation)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076422)

<a id="sym-1076641"></a>

## FPhysicsAssetEditorSharedData::InitConstraintSetup

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 385 · prototype

```
void FPhysicsAssetEditorSharedData::InitConstraintSetup(UPhysicsConstraintTemplate * ConstraintSetup,int32 ChildBodyIndex,int32 ParentBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076423)

Комментарий исходника

```
Initializes a constraint setup
```

<a id="sym-1076642"></a>

## FPhysicsAssetEditorSharedData::SetCollisionBetween

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 388 · prototype

```
void FPhysicsAssetEditorSharedData::SetCollisionBetween(int32 Body1Index,int32 Body2Index,bool bEnableCollision)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076394)

Комментарий исходника

```
Collision editing helper methods
```

<a id="sym-1076643"></a>

## FPhysicsAssetEditorSharedData::UpdateNoCollisionBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 391 · prototype

```
void FPhysicsAssetEditorSharedData::UpdateNoCollisionBodies()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076382)

Комментарий исходника

```
Update the cached array of bodies that do not collide with the current body selection
```

<a id="sym-1076644"></a>

## FPhysicsAssetEditorSharedData::CopyConstraintProperties

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 394 · prototype

```
void FPhysicsAssetEditorSharedData::CopyConstraintProperties(const UPhysicsConstraintTemplate * FromConstraintSetup,UPhysicsConstraintTemplate * ToConstraintSetup,bool bKeepOldRotation=false)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076289)

Комментарий исходника

```
Copy the properties of the one and only selected constraint
```

<a id="sym-1076645"></a>

## FPhysicsAssetEditorSharedData::CopyToClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 397 · prototype

```
void FPhysicsAssetEditorSharedData::CopyToClipboard(const FString & ObjectType,UObject * Object)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076290)

Комментарий исходника

```
Copies a reference to a given element to the clipboard
```

<a id="sym-1076646"></a>

## FPhysicsAssetEditorSharedData::PasteFromClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 400 · prototype

```
bool FPhysicsAssetEditorSharedData::PasteFromClipboard(const FString & InObjectType,UPhysicsAsset * & OutAsset,UObject * & OutObject)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076291)

Комментарий исходника

```
Pastes data from the clipboard on a given type
```

<a id="sym-1076647"></a>

## FPhysicsAssetEditorSharedData::ConditionalClearClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 403 · prototype

```
void FPhysicsAssetEditorSharedData::ConditionalClearClipboard(const FString & ObjectType,UObject * Object)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076292)

Комментарий исходника

```
Clears data in clipboard if it was pointing to the given type/data
```

<a id="sym-1076648"></a>

## FPhysicsAssetEditorSharedData::ParseClipboard

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 406 · prototype

```
bool FPhysicsAssetEditorSharedData::ParseClipboard(UPhysicsAsset * & OutAsset,FString & OutObjectType,UObject * & OutObject)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076304)

Комментарий исходника

```
Checks and parses clipboard data
```

<a id="sym-1076649"></a>

## FPhysicsAssetEditorSharedData::MakeUniqueNewConstraintName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 409 · prototype

```
FString FPhysicsAssetEditorSharedData::MakeUniqueNewConstraintName()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076429)

Комментарий исходника

```
Generate a new unique name for a constraint
```

<a id="sym-1076650"></a>

## FPhysicsAssetEditorSharedData::DECLARE_EVENT_OneParam

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 413 · prototype

```
FPhysicsAssetEditorSharedData::DECLARE_EVENT_OneParam(FPhysicsAssetEditorSharedData,FSelectionChanged,const TArray<FSelection> &)
```

Явное объявление · строки 413–413

```
Объявляет событие. Аргументы объявления — (FPhysicsAssetEditorSharedData,FSelectionChanged,const TArray<FSelection> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1076651"></a>

## FPhysicsAssetEditorSharedData::DECLARE_EVENT

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 417 · prototype

```
FPhysicsAssetEditorSharedData::DECLARE_EVENT(FPhysicsAssetEditorSharedData,FHierarchyChanged)
```

Явное объявление · строки 417–417

```
Объявляет событие. Аргументы объявления — (FPhysicsAssetEditorSharedData,FHierarchyChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1076652"></a>

## FPhysicsAssetEditorSharedData::DECLARE_EVENT

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 421 · prototype

```
FPhysicsAssetEditorSharedData::DECLARE_EVENT(FPhysicsAssetEditorSharedData,FHierarchySelectionChangedEvent)
```

Явное объявление · строки 421–421

```
Объявляет событие. Аргументы объявления — (FPhysicsAssetEditorSharedData,FHierarchySelectionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1076653"></a>

## FPhysicsAssetEditorSharedData::DECLARE_EVENT

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 425 · prototype

```
FPhysicsAssetEditorSharedData::DECLARE_EVENT(FPhysicsAssetEditorSharedData,FPreviewChanged)
```

Явное объявление · строки 425–425

```
Объявляет событие. Аргументы объявления — (FPhysicsAssetEditorSharedData,FPreviewChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1076654"></a>

## FPhysicsAssetEditorSharedData::BeginManipulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 461 · prototype

```
void FPhysicsAssetEditorSharedData::BeginManipulation()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076470)

<a id="sym-1076655"></a>

## FPhysicsAssetEditorSharedData::EndManipulation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 462 · prototype

```
void FPhysicsAssetEditorSharedData::EndManipulation()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076471)

<a id="sym-1076656"></a>

## FPhysicsAssetEditorSharedData::IsManipulating

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 463 · function

```
bool FPhysicsAssetEditorSharedData::IsManipulating() const
```

AST · строки 463–463

```
463 Возвращает bManipulating
```

<a id="sym-1076657"></a>

## FPhysicsAssetEditorSharedData::GetRenderSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 467 · prototype

```
struct:FPhysicsAssetRenderSettings * FPhysicsAssetEditorSharedData::GetRenderSettings() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076469)

<a id="sym-1076658"></a>

## FPhysicsAssetEditorSharedData::FindOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 470 · prototype

```
void FPhysicsAssetEditorSharedData::FindOverlappingBodyPairs(const int32 InBodyIndex,TArray<TPair<int32,int32>> & OutCollidingBodyPairs)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076472)

Комментарий исходника

```
Physics Body Overlap Detection *
```

<a id="sym-1076659"></a>

## FPhysicsAssetEditorSharedData::RemoveOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 471 · prototype

```
void FPhysicsAssetEditorSharedData::RemoveOverlappingBodyPairs(const int32 InBodyIndex,TArray<TPair<int32,int32>> & OutCollidingBodyPairs)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076474)

<a id="sym-1076660"></a>

## FPhysicsAssetEditorSharedData::InitializeOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 472 · prototype

```
void FPhysicsAssetEditorSharedData::InitializeOverlappingBodyPairs()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076476)

<a id="sym-1076661"></a>

## FPhysicsAssetEditorSharedData::UpdateOverlappingBodyPairs

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 473 · prototype

```
void FPhysicsAssetEditorSharedData::UpdateOverlappingBodyPairs(const int32 InBodyIndex)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076477)

<a id="sym-1076662"></a>

## FPhysicsAssetEditorSharedData::IsBodyOverlapping

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 474 · prototype

```
bool FPhysicsAssetEditorSharedData::IsBodyOverlapping(const int32 InBodyIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076478)

<a id="sym-1076663"></a>

## FPhysicsAssetEditorSharedData::ShouldShowBodyOverlappingHighlight

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 475 · prototype

```
bool FPhysicsAssetEditorSharedData::ShouldShowBodyOverlappingHighlight(const int32 InBodyIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076480)

<a id="sym-1076664"></a>

## FPhysicsAssetEditorSharedData::ToggleHighlightOverlapingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 477 · prototype

```
void FPhysicsAssetEditorSharedData::ToggleHighlightOverlapingBodies()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076481)

<a id="sym-1076665"></a>

## FPhysicsAssetEditorSharedData::IsHighlightingOverlapingBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 478 · prototype

```
bool FPhysicsAssetEditorSharedData::IsHighlightingOverlapingBodies() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076482)

<a id="sym-1076666"></a>

## ConvertPhysicsAssetGeomTypeToAggCollisionShapeType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 508 · prototype

```
EAggCollisionShape::Type ConvertPhysicsAssetGeomTypeToAggCollisionShapeType(EPhysAssetFitGeomType PhysicsAssetGeomType)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076401)

<a id="sym-1076667"></a>

## ConvertAggCollisionShapeTypeToPhysicsAssetGeomType

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSharedData.h, строка 509 · prototype

```
EPhysAssetFitGeomType ConvertAggCollisionShapeTypeToPhysicsAssetGeomType(const EAggCollisionShape::Type AggCollisionShapeType)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076402)

<a id="sym-1076668"></a>

## FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 40 · function

```
FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState(TObjectPtr<UMaterialInstanceDynamic> InMaterial,const FColor & InColor)
```

AST · строки 40–45

```
41 Инициализирует — : Material(InMaterial) , Color(InColor)
44 Вызывает check(Material)
```

<a id="sym-1076669"></a>

## FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 47 · function

```
FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState(const TCHAR * const MaterialName,const FColor & InColor)
```

AST · строки 47–53

```
48 Инициализирует — : Color(InColor)
50 Объявляет — UMaterialInterface* const BaseMaterial = LoadObject<UMaterialInterface>(NULL, MaterialName, NULL, LOAD_None, NULL);
51 Записывает в Material значение UMaterialInstanceDynamic::Create(BaseMaterial, GetTransientPackage())
52 Вызывает check(Material)
```

<a id="sym-1076670"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UPhysicsAssetEditorSkeletalMeshComponent

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 56 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::UPhysicsAssetEditorSkeletalMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 56–95

```
57 Инициализирует — : Super(ObjectInitializer) , ConstraintBone1Color(255, 166, 0) , ConstraintBone2Color(0, 150, 150) , HierarchyDrawColor(220, 255, 220) , AnimSkelDrawColor(255, 64, 64) , COMRenderSize(2.0f) , InfluenceLineLength(2.0f) , InfluenceLineColor(0, 255, 0)
66 Если (!HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject | RF_ClassDefaultObject))
68   Объявляет — static FName SelectionColorName(TEXT("SelectionColor"));
69   Объявляет — const FSlateColor SelectionColor = FAppStyle::GetSlateColor(SelectionColorName);
70   Объявляет — const FLinearColor SelectionColorLinear(SelectionColor.IsColorSpecified() ? SelectionColor.GetSpecifiedColor() : FLinearColor::White);
73   Записывает в ElemSelectedPrimitiveDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_ElemSelectedMaterial.PhAT_ElemSelectedMaterial"), SelectionColorLinear.ToFColor(true))
74   Записывает в ElemPrimitiveInSelectedBodyDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_ElemPrimitiveInSelectedBodyMaterial.PhAT_ElemPrimitiveInSelectedBodyMaterial"), (SelectionColorLinear * 0.5f).ToFColor(true))
75   Записывает в ElemUnselectedDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_ElemUnselectedMaterial.PhAT_ElemUnselectedMaterial"), FColor(97, 102, 102))
76   Записывает в ElemSelectedOverlappingDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_ElemSelectedOverlappingMaterial.PhAT_ElemSelectedOverlappingMaterial"), FColor(102, 20, 20))
77   Записывает в ElemUnselectedOverlappingDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_ElemUnselectedOverlappingMaterial.PhAT_ElemUnselectedOverlappingMaterial"), FColor(102, 20, 20))
78   Записывает в ElemCollidingWithSelectedDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_ElemCollidingWithSelectedMaterial.PhAT_ElemCollidingWithSelectedMaterial"), FColor(255, 140, 0))
79   Записывает в BoneUnselectedDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_UnselectedMaterial.PhAT_UnselectedMaterial"), FColor(97, 102, 102))
80   Записывает в BoneNoCollisionDrawState значение FPhysicsAssetEditorDrawState(TEXT("/Engine/EditorMaterials/PhAT_NoCollisionMaterial.PhAT_NoCollisionMaterial"), FColor(128, 128, 128))
82   Записывает в BoneMaterialHit значение UMaterial::GetDefaultMaterial(MD_Surface)
83   Вызывает check(BoneMaterialHit)
86   Записывает в KinematicBonesUpdateType значение EKinematicBonesUpdateToPhysics::SkipSimulatingBones
87   Записывает в bUpdateJointsFromAnimation значение false
88   Вызывает SetForcedLOD(1)
90   Объявляет — static FName CollisionProfileName(TEXT("PhysicsActor"));
91   Вызывает SetCollisionProfileName(CollisionProfileName)
94 Записывает в bSelectable значение false
```

<a id="sym-1076671"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CreatePreviewInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 97 · function

```
TObjectPtr<UAnimPreviewInstance> UPhysicsAssetEditorSkeletalMeshComponent::CreatePreviewInstance()
```

AST · строки 97–100

```
99 Возвращает NewObject<UPhysicsAssetEditorAnimInstance>(this, TEXT("PhatAnimScriptInstance"))
```

<a id="sym-1076672"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 102 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 102–221

```
104 Вызывает check(SharedData)
106 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
108 Если (!PhysicsAsset)
111   Завершает вызов без значения
114 Объявляет — EPhysicsAssetEditorCollisionViewMode CollisionViewMode = SharedData->GetCurrentCollisionViewMode(SharedData->bRunningSimulation);
116 Если (bDebugViewportClicks)
118   Вызывает PDI->DrawLine(SharedData->LastClickOrigin, SharedData->LastClickOrigin + SharedData->LastClickDirection * 5000.0f, FLinearColor(1, 1, 0, 1), SDPG_Foreground)
119   Вызывает PDI->DrawPoint(SharedData->LastClickOrigin, FLinearColor(1, 1, 0), 5, SDPG_Foreground)
120   Вызывает PDI->DrawLine(SharedData->LastClickHitPos, SharedData->LastClickHitPos + SharedData->LastClickHitNormal * 10.0f, FLinearColor(1, 0, 0, 1), SDPG_Foreground)
121   Вызывает PDI->DrawPoint(SharedData->LastClickHitPos, FLinearColor(1, 0, 0), 5, SDPG_Foreground)
125 Объявляет — static FName OpacityName(TEXT("Opacity"));
126 Вызывает ElemSelectedPrimitiveDrawState.Material->SetScalarParameterValue(OpacityName, SharedData->EditorOptions->CollisionOpacity)
127 Вызывает ElemPrimitiveInSelectedBodyDrawState.Material->SetScalarParameterValue(OpacityName, SharedData->EditorOptions->CollisionOpacity)
128 Вызывает BoneUnselectedDrawState.Material->SetScalarParameterValue(OpacityName, SharedData->EditorOptions->bSolidRenderingForSelectedOnly ? 0.0f : SharedData->EditorOptions->CollisionOpacity)
129 Вызывает BoneNoCollisionDrawState.Material->SetScalarParameterValue(OpacityName, SharedData->EditorOptions->bSolidRenderingForSelectedOnly ? 0.0f : SharedData->EditorOptions->CollisionOpacity)
131 Объявляет — static FName SelectionColorName(TEXT("SelectionColor"));
132 Объявляет — const FSlateColor SelectionColor = FAppStyle::GetSlateColor(SelectionColorName);
133 Объявляет — const FLinearColor LinearSelectionColor(SelectionColor.IsColorSpecified() ? SelectionColor.GetSpecifiedColor() : FLinearColor::White);
135 Вызывает ElemSelectedPrimitiveDrawState.Material->SetVectorParameterValue(SelectionColorName, LinearSelectionColor)
137 Объявляет — FPhysicsAssetRenderSettings* const RenderSettings = UPhysicsAssetRenderUtilities::GetSettings(PhysicsAsset);
139 Если (RenderSettings)
143   Записывает в RenderSettings->CenterOfMassViewMode значение SharedData->GetCurrentCenterOfMassViewMode(SharedData->bRunningSimulation)
144   Записывает в RenderSettings->CollisionViewMode значение SharedData->GetCurrentCollisionViewMode(SharedData->bRunningSimulation)
145   Записывает в RenderSettings->COMRenderSize значение SharedData->EditorOptions->COMRenderSize
146   Записывает в RenderSettings->ConstraintViewMode значение SharedData->GetCurrentConstraintViewMode(SharedData->bRunningSimulation)
147   Записывает в RenderSettings->ConstraintDrawSize значение SharedData->EditorOptions->ConstraintDrawSize
148   Записывает в RenderSettings->PhysicsBlend значение SharedData->EditorOptions->PhysicsBlend
149   Записывает в RenderSettings->bHideKinematicBodies значение SharedData->EditorOptions->bHideKinematicBodies
150   Записывает в RenderSettings->bHideSimulatedBodies значение SharedData->EditorOptions->bHideSimulatedBodies
151   Записывает в RenderSettings->bHideBodyMass значение SharedData->EditorOptions->bHideBodyMass
152   Записывает в RenderSettings->bRenderOnlySelectedConstraints значение SharedData->EditorOptions->bRenderOnlySelectedConstraints
153   Записывает в RenderSettings->bShowConstraintsAsPoints значение SharedData->EditorOptions->bShowConstraintsAsPoints
154   Записывает в RenderSettings->bDrawViolatedLimits значение SharedData->EditorOptions->bDrawViolatedLimits
155   Записывает в RenderSettings->bHideCenterOfMassForKinematicBodies значение SharedData->EditorOptions->bHideCenterOfMassForKinematicBodies
159   Объявляет — auto TransformFn = [this](const UPhysicsAsset* PhysicsAsset, const FTransform& BoneTM, const int32 BodyIndex, const EAggCollisionShape::Type PrimType, const int32 PrimIndex, const float Scale) { return this->GetPrimitiveTransform(BoneTM, BodyIndex, PrimType, PrimIndex, Scale); };
164   Объявляет — auto ColorFn = [this](const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings) { return this->GetPrimitiveColor(BodyIndex, PrimitiveType, PrimitiveIndex); };
169   Объявляет — auto MaterialFn = [this](const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings) { return this->GetPrimitiveMaterial(BodyIndex, PrimitiveType, PrimitiveIndex); };
174   Объявляет — auto HitProxyFn = [](const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex) { return new HPhysicsAssetEditorEdBoneProxy(BodyIndex, PrimitiveType, PrimitiveIndex); };
179   Вызывает PhysicsAssetRender::DebugDrawBodies(this, PhysicsAsset, PDI, ColorFn, MaterialFn, TransformFn, HitProxyFn)
183   Объявляет — auto COMPositionFn = [this](const int32 BodyIndex) { return this->SharedData->GetCOMRenderPosition(BodyIndex); };
188   Объявляет — auto IsSelectedFn = [this](const uint32 InIndex) { return this->SharedData->IsBodySelected(InIndex) || this->SharedData->IsCoMSelected(InIndex); };
193   Объявляет — auto IsHiddenFn = [this](const int32 BodyIndex) { return this->SharedData->IsBodyHidden(BodyIndex); };
198   Объявляет — auto HitProxyFn = [](const int32 BodyIndex) { return new HPhysicsAssetEditorEdCoMProxy(BodyIndex); };
203   Вызывает PhysicsAssetRender::DebugDrawCenterOfMass(this, PhysicsAsset, PDI, COMPositionFn, IsSelectedFn, IsHiddenFn, HitProxyFn)
208   Объявляет — auto HitProxyFn = [](const int32 InConstraintIndex) { return new HPhysicsAssetEditorEdConstraintProxy(InConstraintIndex); };
213   Объявляет — auto IsConstraintSelectedFn = [this](const uint32 InConstraintIndex) { return this->SharedData->IsConstraintSelected(InConstraintIndex); };
218   Вызывает PhysicsAssetRender::DebugDrawConstraints(this, PhysicsAsset, PDI, IsConstraintSelectedFn, SharedData->bRunningSimulation, HitProxyFn)
```

<a id="sym-1076673"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 160 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0202(const UPhysicsAsset* PhysicsAsset, const FTransform& BoneTM, const int32 BodyIndex, const EAggCollisionShape::Type PrimType, const int32 PrimIndex, const float Scale)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Возвращает this->GetPrimitiveTransform(BoneTM, BodyIndex, PrimType, PrimIndex, Scale)
```

<a id="sym-1076674"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 165 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0302(const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Возвращает this->GetPrimitiveColor(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-1076675"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0402

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 170 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0402(const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex, const FPhysicsAssetRenderSettings& Settings)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Возвращает this->GetPrimitiveMaterial(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-1076676"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0502

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 175 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0502(const int32 BodyIndex, const EAggCollisionShape::Type PrimitiveType, const int32 PrimitiveIndex)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает new HPhysicsAssetEditorEdBoneProxy(BodyIndex, PrimitiveType, PrimitiveIndex)
```

<a id="sym-1076677"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0602

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 184 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0602(const int32 BodyIndex)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this]
185 Возвращает this->SharedData->GetCOMRenderPosition(BodyIndex)
```

<a id="sym-1076678"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0702

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 189 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0702(const uint32 InIndex)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [this]
190 Возвращает this->SharedData->IsBodySelected(InIndex) || this->SharedData->IsCoMSelected(InIndex)
```

<a id="sym-1076679"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0802

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 194 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0802(const int32 BodyIndex)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [this]
195 Возвращает this->SharedData->IsBodyHidden(BodyIndex)
```

<a id="sym-1076680"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0902

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 199 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0902(const int32 BodyIndex)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — []
200 Возвращает new HPhysicsAssetEditorEdCoMProxy(BodyIndex)
```

<a id="sym-1076681"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0a02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 209 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0a02(const int32 InConstraintIndex)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — []
210 Возвращает new HPhysicsAssetEditorEdConstraintProxy(InConstraintIndex)
```

<a id="sym-1076682"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0b02

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 214 · function

```
UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw::__anon063ce50e0b02(const uint32 InConstraintIndex)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [this]
215 Возвращает this->SharedData->IsConstraintSelected(InConstraintIndex)
```

<a id="sym-1076683"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CreateSceneProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 223 · function

```
FPrimitiveSceneProxy * UPhysicsAssetEditorSkeletalMeshComponent::CreateSceneProxy()
```

AST · строки 223–233

```
225 Объявляет — FPrimitiveSceneProxy* Proxy = NULL;
226 Объявляет — EPhysicsAssetEditorMeshViewMode MeshViewMode = SharedData->GetCurrentMeshViewMode(SharedData->bRunningSimulation);
227 Если (MeshViewMode != EPhysicsAssetEditorMeshViewMode::None)
229   Записывает в Proxy значение UDebugSkelMeshComponent::CreateSceneProxy()
232 Возвращает Proxy
```

<a id="sym-1076684"></a>

## ConstraintInSelected

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 235 · function

```
bool ConstraintInSelected(int32 Index,const TArray<FPhysicsAssetEditorSharedData::FSelection> & Constraints)
```

AST · строки 235–247

```
237 Цикл — for (int32 i = 0; i<Constraints.Num(); ++i)
240   Если (Constraints[i].Index == Index)
242     Возвращает true
246 Возвращает false
```

<a id="sym-1076685"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 249 · function

```
FTransform UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveTransform(const FTransform & BoneTM,const int32 BodyIndex,const EAggCollisionShape::Type PrimType,const int32 PrimIndex,const float Scale) const
```

AST · строки 249–263

```
251 Объявляет — UBodySetup* SharedBodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex];
252 Объявляет — FVector Scale3D(Scale);
254 Если (const FKShapeElem* const Prim = SharedBodySetup->AggGeom.GetElement(PrimType, PrimIndex))
256   Объявляет — FTransform PrimTM = Prim->GetTransform();
257   Вызывает PrimTM.ScaleTranslation(Scale3D)
258   Возвращает PrimTM * BoneTM
262 Возвращает FTransform::Identity
```

<a id="sym-1076686"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 265 · function

```
const FPhysicsAssetEditorDrawState & UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveDrawState(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

Границы Ctags · строки 265–320

```
267 Если (SharedData->bRunningSimulation)
269   Возвращает PrimitiveType == EAggCollisionShape::TaperedCapsule ? BoneNoCollisionDrawState : BoneUnselectedDrawState
272 Объявляет — const bool bIsOverlapping = SharedData->ShouldShowBodyOverlappingHighlight(BodyIndex);
273 Объявляет — bool bIsSelectedPrimitive = false;
274 Объявляет — bool bIsSelectedBody = false;
276 Перебор — for (const FPhysicsAssetEditorSharedData::FSelection& SelectedElement : SharedData->SelectedPrimitives())
278   Если (IsReferencingPrimitive(SelectedElement, BodyIndex, PrimitiveType, PrimitiveIndex))
280     Записывает в bIsSelectedPrimitive значение true
281     Записывает в bIsSelectedBody значение true
282     Выходит из ближайшего цикла или switch — break;
284   Иначе
284     Если (SelectedElement.GetIndex() == BodyIndex)
286       Записывает в bIsSelectedBody значение true
290 Если (bIsSelectedPrimitive && bIsOverlapping)
293   Возвращает ElemSelectedOverlappingDrawState
295 Иначе
295   Если (bIsOverlapping)
298     Возвращает ElemUnselectedOverlappingDrawState
300   Иначе
300     Если (bIsSelectedPrimitive)
303       Возвращает ElemSelectedPrimitiveDrawState
305     Иначе
305       Если (bIsSelectedBody)
308         Возвращает ElemPrimitiveInSelectedBodyDrawState
310       Иначе
310         Если ((PrimitiveType == EAggCollisionShape::TaperedCapsule) || (SharedData->NoCollisionBodies.Find(BodyIndex) != INDEX_NONE && !SharedData->bRunningSimulation))
313           Возвращает BoneNoCollisionDrawState
315         Иначе
318           Возвращает ElemCollidingWithSelectedDrawState
```

<a id="sym-1076687"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 324 · function

```
FColor UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveColor(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

AST · строки 324–343

```
326 Объявляет — UBodySetup* SharedBodySetup = SharedData->PhysicsAsset->SkeletalBodySetups[BodyIndex];
328 Если (!SharedData->bRunningSimulation && SharedData->GetSelectedConstraint())
330   Объявляет — UPhysicsConstraintTemplate* cs = SharedData->PhysicsAsset->ConstraintSetup[SharedData->GetSelectedConstraint()->Index];
332   Если (cs->DefaultInstance.ConstraintBone1 == SharedBodySetup->BoneName)
334     Возвращает ConstraintBone1Color
336   Иначе
336     Если (cs->DefaultInstance.ConstraintBone2 == SharedBodySetup->BoneName)
338       Возвращает ConstraintBone2Color
342 Возвращает GetPrimitiveDrawState(BodyIndex, PrimitiveType, PrimitiveIndex).Color
```

<a id="sym-1076688"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 345 · function

```
UMaterialInterface * UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

AST · строки 345–348

```
347 Возвращает GetPrimitiveDrawState(BodyIndex, PrimitiveType, PrimitiveIndex).Material
```

<a id="sym-1076689"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::RefreshBoneTransforms

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 350 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST · строки 350–365

```
352 Вызывает Super::RefreshBoneTransforms(TickFunction)
356 Если (ShouldBlendPhysicsBones())
358   Записывает в bNeedToFlipSpaceBaseBuffers значение true
359   Вызывает FinalizeBoneTransform()
360   Записывает в bNeedToFlipSpaceBaseBuffers значение true
362 Вызывает UpdateSkinnedLevelSets()
363 Вызывает UpdateMLLevelSets()
364 Вызывает UpdateSkinnedTriangleMeshes()
```

<a id="sym-1076690"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::AddImpulseAtLocation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 367 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 367–373

```
369 Если (PreviewInstance != nullptr)
371   Вызывает PreviewInstance->AddImpulseAtLocation(Impulse, Location, BoneName)
```

<a id="sym-1076691"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 375 · function

```
bool UPhysicsAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState() const
```

Возвращает результат Super::ShouldCreatePhysicsState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–382

```
381 Возвращает Super::ShouldCreatePhysicsState()
```

<a id="sym-1076692"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::Grab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 385 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

AST · строки 385–392

```
387 Объявляет — UPhysicsAssetEditorAnimInstance* PhatPreviewInstance = Cast<UPhysicsAssetEditorAnimInstance>(PreviewInstance);
388 Если (PhatPreviewInstance != nullptr)
390   Вызывает PhatPreviewInstance->Grab(InBoneName, Location, Rotation, bRotationConstrained)
```

<a id="sym-1076693"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::Ungrab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 394 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::Ungrab()
```

AST · строки 394–401

```
396 Объявляет — UPhysicsAssetEditorAnimInstance* PhatPreviewInstance = Cast<UPhysicsAssetEditorAnimInstance>(PreviewInstance);
397 Если (PhatPreviewInstance != nullptr)
399   Вызывает PhatPreviewInstance->Ungrab()
```

<a id="sym-1076694"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 403 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

AST · строки 403–410

```
405 Объявляет — UPhysicsAssetEditorAnimInstance* PhatPreviewInstance = Cast<UPhysicsAssetEditorAnimInstance>(PreviewInstance);
406 Если (PhatPreviewInstance != nullptr)
408   Вызывает PhatPreviewInstance->UpdateHandleTransform(NewTransform)
```

<a id="sym-1076695"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 412 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

AST · строки 412–419

```
414 Объявляет — UPhysicsAssetEditorAnimInstance* PhatPreviewInstance = Cast<UPhysicsAssetEditorAnimInstance>(PreviewInstance);
415 Если (PhatPreviewInstance != nullptr)
417   Вызывает PhatPreviewInstance->UpdateDriveSettings(bLinearSoft, LinearStiffness, LinearDamping)
```

<a id="sym-1076696"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CreateSimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 421 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

AST · строки 421–428

```
423 Объявляет — UPhysicsAssetEditorAnimInstance* PhatPreviewInstance = Cast<UPhysicsAssetEditorAnimInstance>(PreviewInstance);
424 Если (PhatPreviewInstance != nullptr)
426   Вызывает PhatPreviewInstance->CreateSimulationFloor(FloorBodyInstance, Transform)
```

<a id="sym-1076697"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 430 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets()
```

AST · строки 430–475

```
432 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
433 Если (!PhysicsAsset)
435   Завершает вызов без значения
437 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
439   Объявляет — const int32 BoneIndex = GetBoneIndex(PhysicsAsset->SkeletalBodySetups[i]->BoneName);
440   Если (BoneIndex != INDEX_NONE)
442     Объявляет — FKAggregateGeom* const AggGeom = &PhysicsAsset->SkeletalBodySetups[i]->AggGeom;
443     Если (AggGeom)
445       Перебор — for (FKSkinnedLevelSetElem& SkinnedLevelSet : AggGeom->SkinnedLevelSetElems)
447         Если (SkinnedLevelSet.WeightedLevelSet().IsValid())
449           Объявляет — const TArray<FName>& UsedBoneNames = SkinnedLevelSet.WeightedLevelSet()->GetUsedBones();
451           Объявляет — const FTransform RootTransformInv = GetBoneTransform(BoneIndex, FTransform::Identity).Inverse();
452           Объявляет — TArray<FTransform> Transforms;
453           Вызывает Transforms.SetNum(UsedBoneNames.Num())
455           Цикл — for (int32 LocalIdx = 0; LocalIdx < UsedBoneNames.Num(); ++LocalIdx)
457             Объявляет — const int32 LocalBoneIndex = GetBoneIndex(UsedBoneNames[LocalIdx]);
458             Если (LocalBoneIndex != INDEX_NONE)
460               Объявляет — const FTransform BoneTransformTimesRootTransformInv = GetBoneTransform(LocalBoneIndex, RootTransformInv);
461               Записывает в Transforms[LocalIdx] значение BoneTransformTimesRootTransformInv
463             Иначе
465               Записывает в Transforms[LocalIdx] значение RootTransformInv
469           Вызывает SkinnedLevelSet.WeightedLevelSet()->DeformPoints(Transforms)
```

<a id="sym-1076698"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateMLLevelSets

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 477 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateMLLevelSets()
```

AST · строки 477–518

```
479 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
480 Если (!PhysicsAsset)
482   Завершает вызов без значения
484 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
486   Объявляет — const int32 BoneIndex = GetBoneIndex(PhysicsAsset->SkeletalBodySetups[i]->BoneName);
487   Если (BoneIndex != INDEX_NONE)
489     Объявляет — FKAggregateGeom* const AggGeom = &PhysicsAsset->SkeletalBodySetups[i]->AggGeom;
490     Если (AggGeom)
492       Перебор — for (FKMLLevelSetElem& MLLevelsetElem : AggGeom->MLLevelSetElems)
494         Если (MLLevelsetElem.GetMLLevelSet().IsValid())
496           Объявляет — const TArray<FName>& ActiveBoneNames = MLLevelsetElem.GetMLLevelSet()->GetActiveBoneNames();
497           Объявляет — TArray<FTransform> RelativeActiveBoneTransforms;
498           Вызывает RelativeActiveBoneTransforms.SetNum(ActiveBoneNames.Num())
499           Объявляет — const FTransform ParentRootTransformInv = GetBoneTransform(BoneIndex, FTransform::Identity).Inverse();
500           Цикл — for (int32 ActiveBoneIndex = 0; ActiveBoneIndex < ActiveBoneNames.Num(); ActiveBoneIndex++)
502             Объявляет — int32 LocalActiveBoneIndex = GetBoneIndex(ActiveBoneNames[ActiveBoneIndex]);
503             Если (LocalActiveBoneIndex != INDEX_NONE)
505               Записывает в RelativeActiveBoneTransforms[ActiveBoneIndex] значение GetBoneTransform(LocalActiveBoneIndex, ParentRootTransformInv)
507             Иначе
509               Записывает в RelativeActiveBoneTransforms[ActiveBoneIndex] значение ParentRootTransformInv
512           Вызывает MLLevelsetElem.GetMLLevelSet()->UpdateActiveBonesRelativeTransformsAndUpdateDebugPhi(RelativeActiveBoneTransforms)
```

<a id="sym-1076699"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedTriangleMeshes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.cpp, строка 520 · function

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedTriangleMeshes()
```

AST · строки 520–564

```
522 Объявляет — UPhysicsAsset* const PhysicsAsset = GetPhysicsAsset();
523 Если (!PhysicsAsset)
525   Завершает вызов без значения
527 Цикл — for (int32 i = 0; i < PhysicsAsset->SkeletalBodySetups.Num(); ++i)
529   Объявляет — const int32 BoneIndex = GetBoneIndex(PhysicsAsset->SkeletalBodySetups[i]->BoneName);
530   Если (BoneIndex != INDEX_NONE)
532     Объявляет — FKAggregateGeom* const AggGeom = &PhysicsAsset->SkeletalBodySetups[i]->AggGeom;
533     Если (AggGeom)
535       Перебор — for (FKSkinnedTriangleMeshElem& SkinnedTriangleMesh : AggGeom->SkinnedTriangleMeshElems)
537         Если (SkinnedTriangleMesh.GetSkinnedTriangleMesh().IsValid())
539           Объявляет — const TArray<FName>& UsedBoneNames = SkinnedTriangleMesh.GetSkinnedTriangleMesh()->GetUsedBones();
541           Объявляет — const FTransform RootTransformInv = GetBoneTransform(BoneIndex, FTransform::Identity).Inverse();
542           Объявляет — TArray<FTransform> Transforms;
543           Вызывает Transforms.SetNum(UsedBoneNames.Num())
545           Цикл — for (int32 LocalIdx = 0; LocalIdx < UsedBoneNames.Num(); ++LocalIdx)
547             Объявляет — const int32 LocalBoneIndex = GetBoneIndex(UsedBoneNames[LocalIdx]);
548             Если (LocalBoneIndex != INDEX_NONE)
550               Объявляет — const FTransform BoneTransformTimesRootTransformInv = GetBoneTransform(LocalBoneIndex, RootTransformInv);
551               Записывает в Transforms[LocalIdx] значение BoneTransformTimesRootTransformInv
553             Иначе
555               Записывает в Transforms[LocalIdx] значение RootTransformInv
558           Вызывает SkinnedTriangleMesh.GetSkinnedTriangleMesh()->SkinPositions(Transforms)
```

<a id="sym-1076700"></a>

## FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 25 · prototype

```
FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1076701"></a>

## FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 26 · prototype

```
FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState(TObjectPtr<UMaterialInstanceDynamic> InMaterial,const FColor & InColor)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076668)

<a id="sym-1076702"></a>

## FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 27 · prototype

```
FPhysicsAssetEditorDrawState::FPhysicsAssetEditorDrawState(const TCHAR * MaterialName,const FColor & InColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1076703"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CreatePreviewInstance

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 92 · prototype

```
TObjectPtr<UAnimPreviewInstance> UPhysicsAssetEditorSkeletalMeshComponent::CreatePreviewInstance()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076671)

Комментарий исходника

```
UDebugSkelMeshComponent interface
```

<a id="sym-1076704"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CreateSceneProxy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 95 · prototype

```
FPrimitiveSceneProxy * UPhysicsAssetEditorSkeletalMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076683)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-1076705"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::AddImpulseAtLocation

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 96 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076690)

<a id="sym-1076706"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 97 · prototype

```
bool UPhysicsAssetEditorSkeletalMeshComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076691)

<a id="sym-1076707"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::RefreshBoneTransforms

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 100 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=nullptr)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076689)

Комментарий исходника

```
USkinnedMeshComponent interface
```

<a id="sym-1076708"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 103 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::DebugDraw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076672)

Комментарий исходника

```
Debug drawing
```

<a id="sym-1076709"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 106 · prototype

```
FTransform UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveTransform(const FTransform & BoneTM,const int32 BodyIndex,const EAggCollisionShape::Type PrimType,const int32 PrimIndex,const float Scale) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076685)

Комментарий исходника

```
Accessors/helper methods
```

<a id="sym-1076710"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 107 · prototype

```
FColor UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveColor(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076687)

<a id="sym-1076711"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 108 · prototype

```
UMaterialInterface * UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveMaterial(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076688)

<a id="sym-1076712"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::Grab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 111 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::Grab(FName InBoneName,const FVector & Location,const FRotator & Rotation,bool bRotationConstrained)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076692)

Комментарий исходника

```
Manipulator methods
```

<a id="sym-1076713"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::Ungrab

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 112 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::Ungrab()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076693)

<a id="sym-1076714"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateHandleTransform

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 113 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateHandleTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076694)

<a id="sym-1076715"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateDriveSettings

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 114 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateDriveSettings(bool bLinearSoft,float LinearStiffness,float LinearDamping)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076695)

<a id="sym-1076716"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CreateSimulationFloor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 117 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::CreateSimulationFloor(FBodyInstance * FloorBodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076696)

Комментарий исходника

```
Sim setup
```

<a id="sym-1076717"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::CanOverrideCollisionProfile

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 120 · function

```
bool UPhysicsAssetEditorSkeletalMeshComponent::CanOverrideCollisionProfile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-1076718"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveDrawState

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 123 · prototype

```
const FPhysicsAssetEditorDrawState & UPhysicsAssetEditorSkeletalMeshComponent::GetPrimitiveDrawState(const int32 BodyIndex,const EAggCollisionShape::Type PrimitiveType,const int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076686)

<a id="sym-1076719"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 125 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedLevelSets()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076697)

<a id="sym-1076720"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateMLLevelSets

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 126 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateMLLevelSets()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076698)

<a id="sym-1076721"></a>

## UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedTriangleMeshes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletalMeshComponent.h, строка 127 · prototype

```
void UPhysicsAssetEditorSkeletalMeshComponent::UpdateSkinnedTriangleMeshes()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076699)

<a id="sym-1076722"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::FPhysicsAssetEditorSkeletonTreeBuilder

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.cpp, строка 16 · function

```
FPhysicsAssetEditorSkeletonTreeBuilder::FPhysicsAssetEditorSkeletonTreeBuilder(UPhysicsAsset * InPhysicsAsset,const FSkeletonTreeBuilderArgs & InSkeletonTreeBuilderArgs)
```

AST · строки 16–28

```
17 Инициализирует — : FSkeletonTreeBuilder(InSkeletonTreeBuilderArgs) , bShowBodies(true) , bShowKinematicBodies(true) , bShowSimulatedBodies(true) , bShowConstraints(false) , bShowConstraintsOnParentBodies(true) , bShowCrossConstraints(true) , bShowParentChildConstraints(true) , bShowPrimitives(false) , PhysicsAsset(InPhysicsAsset)
27 Пустое тело функции.
```

<a id="sym-1076723"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::Build

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.cpp, строка 30 · function

```
void FPhysicsAssetEditorSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 30–43

```
32 Если (BuilderArgs.bShowBones)
34   Вызывает AddBones(Output)
37 Вызывает AddBodies(Output)
39 Если (BuilderArgs.bShowAttachedAssets)
41   Вызывает AddAttachedAssets(Output)
```

<a id="sym-1076724"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::FilterItem

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.cpp, строка 45 · function

```
ESkeletonTreeFilterResult FPhysicsAssetEditorSkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

AST · строки 45–125

```
47 Если (InItem->IsOfType<FSkeletonTreePhysicsBodyItem>() || InItem->IsOfType<FSkeletonTreePhysicsConstraintItem>() || InItem->IsOfType<FSkeletonTreePhysicsShapeItem>())
49   Объявляет — ESkeletonTreeFilterResult Result = ESkeletonTreeFilterResult::Shown;
51   Если (InArgs.TextFilter.IsValid())
53     Если (InArgs.TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(InItem->GetRowItemName().ToString())))
55       Записывает в Result значение ESkeletonTreeFilterResult::ShownHighlighted
57     Иначе
59       Записывает в Result значение ESkeletonTreeFilterResult::Hidden
63   Если (InItem->IsOfType<FSkeletonTreePhysicsBodyItem>())
65     Объявляет — bool bShouldHideBody = false;
66     Если (!bShowBodies)
68       Записывает в bShouldHideBody значение true
70     Иначе
72       Если (UBodySetup* BodySetup = Cast<UBodySetup>(InItem->GetObject()))
74         Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated && !bShowSimulatedBodies)
76           Записывает в bShouldHideBody значение true
78         Иначе
78           Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Kinematic && !bShowKinematicBodies)
80             Записывает в bShouldHideBody значение true
84     Если (bShouldHideBody)
86       Записывает в Result значение ESkeletonTreeFilterResult::Hidden
89   Иначе
89     Если (InItem->IsOfType<FSkeletonTreePhysicsConstraintItem>())
91       Если (!bShowConstraints)
93         Записывает в Result значение ESkeletonTreeFilterResult::Hidden
95       Иначе
95         Если (TSharedPtr<FSkeletonTreePhysicsConstraintItem> SkeletonTreePhysicsConstraintItem = StaticCastSharedPtr<FSkeletonTreePhysicsConstraintItem>(InItem))
97           Если (!bShowConstraintsOnParentBodies && SkeletonTreePhysicsConstraintItem->IsConstraintOnParentBody())
99             Записывает в Result значение ESkeletonTreeFilterResult::Hidden
102           Если (!bShowCrossConstraints && SkeletonTreePhysicsConstraintItem->IsCrossConstraint())
104             Записывает в Result значение ESkeletonTreeFilterResult::Hidden
107           Если (!bShowParentChildConstraints && !SkeletonTreePhysicsConstraintItem->IsCrossConstraint())
109             Записывает в Result значение ESkeletonTreeFilterResult::Hidden
113     Иначе
113       Если (InItem->IsOfType<FSkeletonTreePhysicsShapeItem>())
115         Если (!bShowPrimitives)
117           Записывает в Result значение ESkeletonTreeFilterResult::Hidden
121   Возвращает Result
124 Возвращает FSkeletonTreeBuilder::FilterItem(InArgs, InItem)
```

<a id="sym-1076725"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::AddBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.cpp, строка 127 · function

```
void FPhysicsAssetEditorSkeletonTreeBuilder::AddBodies(FSkeletonTreeBuilderOutput & Output)
```

AST · строки 127–234

```
129 Если (PreviewScenePtr.IsValid())
131   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
132   Если (PreviewMeshComponent->GetSkeletalMeshAsset())
134     Объявляет — FReferenceSkeleton& RefSkeleton = PreviewMeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton();
136     Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetRawBoneNum(); ++BoneIndex)
138       Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
139       Объявляет — int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
140       Объявляет — const FName ParentName = ParentIndex == INDEX_NONE ? NAME_None : RefSkeleton.GetBoneName(ParentIndex);
142       Объявляет — bool bHasBodySetup = false;
143       Цикл — for (int32 BodySetupIndex = 0; BodySetupIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++BodySetupIndex)
145         Если (!ensure(PhysicsAsset->SkeletalBodySetups[BodySetupIndex]))
147           Переходит к следующей итерации — continue;
149         Если (BoneName == PhysicsAsset->SkeletalBodySetups[BodySetupIndex]->BoneName)
151           Объявляет — USkeletalBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodySetupIndex];
153           Записывает в bHasBodySetup значение true
155           Объявляет — const FKAggregateGeom& AggGeom = PhysicsAsset->SkeletalBodySetups[BodySetupIndex]->AggGeom;
157           Объявляет — bool bHasShapes = AggGeom.GetElementCount() > 0;
159           Если (bHasShapes)
161             Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsBodyItem>(BodySetup, BodySetupIndex, BoneName, true, bHasShapes, PhysicsAsset, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, "FSkeletonTreeBoneItem", true)
163             Объявляет — int32 ShapeIndex;
164             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.SphereElems.Num(); ++ShapeIndex)
166               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Sphere, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
169             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.BoxElems.Num(); ++ShapeIndex)
171               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Box, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
174             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.SphylElems.Num(); ++ShapeIndex)
176               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Sphyl, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
179             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.ConvexElems.Num(); ++ShapeIndex)
181               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::Convex, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
184             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.TaperedCapsuleElems.Num(); ++ShapeIndex)
186               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::TaperedCapsule, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
189             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.LevelSetElems.Num(); ++ShapeIndex)
191               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::LevelSet, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
194             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.SkinnedLevelSetElems.Num(); ++ShapeIndex)
196               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::SkinnedLevelSet, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
199             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.MLLevelSetElems.Num(); ++ShapeIndex)
201               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::MLLevelSet, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
204             Цикл — for (ShapeIndex = 0; ShapeIndex < AggGeom.SkinnedTriangleMeshElems.Num(); ++ShapeIndex)
206               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsShapeItem>(BodySetup, BoneName, BodySetupIndex, EAggCollisionShape::SkinnedTriangleMesh, ShapeIndex, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
211           Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < PhysicsAsset->ConstraintSetup.Num(); ++ConstraintIndex)
213             Объявляет — const FConstraintInstance& ConstraintInstance = PhysicsAsset->ConstraintSetup[ConstraintIndex]->DefaultInstance;
214             Объявляет — const bool bJointMatches = ConstraintInstance.JointName == BoneName;
215             Объявляет — const bool bUserConstraintMatches = (ConstraintInstance.JointName.ToString().StartsWith(TEXT("UserConstraint")) && (ConstraintInstance.ConstraintBone1 == BoneName || ConstraintInstance.ConstraintBone2 == BoneName));
217             Если (bJointMatches || bUserConstraintMatches)
219               Объявляет — const int32 ChildBoneIndex = RefSkeleton.FindBoneIndex(ConstraintInstance.GetChildBoneName());
220               Объявляет — const int32 ParentBoneIndex = RefSkeleton.FindBoneIndex(ConstraintInstance.GetParentBoneName());
221               Объявляет — const bool bIsCrossConstraint = RefSkeleton.IsValidIndex(ChildBoneIndex) && (ParentBoneIndex != RefSkeleton.GetParentIndex(ChildBoneIndex));
222               Объявляет — const bool bIsConstraintOnParentBone = !(ConstraintInstance.JointName == BoneName || ConstraintInstance.ConstraintBone1 == BoneName);
224               Вызывает Output.Add(MakeShared<FSkeletonTreePhysicsConstraintItem>(PhysicsAsset->ConstraintSetup[ConstraintIndex], ConstraintIndex, BoneName, bIsConstraintOnParentBone, bIsCrossConstraint, PhysicsAsset, SkeletonTreePtr.Pin().ToSharedRef()), BoneName, FSkeletonTreePhysicsBodyItem::GetTypeId())
228           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1076726"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::FPhysicsAssetEditorSkeletonTreeBuilder

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.h, строка 13 · prototype

```
FPhysicsAssetEditorSkeletonTreeBuilder::FPhysicsAssetEditorSkeletonTreeBuilder(UPhysicsAsset * InPhysicsAsset,const FSkeletonTreeBuilderArgs & InSkeletonTreeBuilderArgs=FSkeletonTreeBuilderArgs (true,false,true,false))
```

[Разбор связанной реализации](symbols-1077.md#sym-1076722)

<a id="sym-1076727"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::Build

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.h, строка 16 · prototype

```
void FPhysicsAssetEditorSkeletonTreeBuilder::Build(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076723)

Комментарий исходника

```
ISkeletonTreeBuilder interface
```

<a id="sym-1076728"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::FilterItem

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.h, строка 17 · prototype

```
ESkeletonTreeFilterResult FPhysicsAssetEditorSkeletonTreeBuilder::FilterItem(const FSkeletonTreeFilterArgs & InArgs,const TSharedPtr<class ISkeletonTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076724)

<a id="sym-1076729"></a>

## FPhysicsAssetEditorSkeletonTreeBuilder::AddBodies

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorSkeletonTreeBuilder.h, строка 31 · prototype

```
void FPhysicsAssetEditorSkeletonTreeBuilder::AddBodies(FSkeletonTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076725)

Комментарий исходника

```
Add bodies & their shapes to the tree
```

<a id="sym-1076730"></a>

## FPhysicsAssetEditorToolsSummoner::FPhysicsAssetEditorToolsSummoner

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.cpp, строка 16 · function

```
FPhysicsAssetEditorToolsSummoner::FPhysicsAssetEditorToolsSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

AST · строки 16–26

```
17 Инициализирует — : FWorkflowTabFactory("PhysicsAssetTools", InHostingApp)
19 Записывает в TabLabel значение LOCTEXT("PhysicsAssetToolsTabTitle", "Tools")
20 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Tools")
22 Записывает в bIsSingleton значение true
24 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsAssetTools", "Tools")
25 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsAssetTools_ToolTip", "Shows the Tools tab")
```

<a id="sym-1076731"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabToolTipWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.cpp, строка 28 · function

```
TSharedPtr<SToolTip> FPhysicsAssetEditorToolsSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 28–31

```
30 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("PhysicsAssetToolsTooltip", "The Physics Asset Tools tab lets you peform batch edits to your physics asset."), NULL, TEXT("Shared/Editors/PhysicsAssetEditor"), TEXT("PhysicsAssetTools_Window"))
```

<a id="sym-1076732"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.cpp, строка 33 · function

```
TSharedRef<SWidget> FPhysicsAssetEditorToolsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 33–74

```
35 Возвращает FPhysicsAssetEditorSharedData::CreateGenerateBodiesWidget( FSimpleDelegate::CreateLambda([this]() { TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(HostingApp.Pin().ToSharedRef()); PhysicsAssetEditor->ResetBoneCollision(); }), FSimpleDelegate(), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this]() { TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(HostingApp.Pin().ToSharedRef()); return PhysicsAssetEditor->IsNotSimulation(); })), TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() { TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(HostingApp.Pin().ToSharedRef()); if(PhysicsAssetEditor->GetSharedData()->GetSelectedBody()) { // If we have bodies selected, we regenerate only the selected bodies return LOCTEXT("RegenerateBodies", "Re-generate Bodies"); } else { TArray<TSharedPtr<ISkeletonTreeItem>> Items = PhysicsAssetEditor->GetSkeletonTree()->GetSelectedItems(); FSkeletonTreeSelection Selection(Items); TArray<TSharedPtr<ISkeletonTreeItem>> BoneItems = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem"); // If we have bones selected, we make new bodies for them if(BoneItems.Num() > 0) { return LOCTEXT("AddBodies", "Add Bodies"); } else { return LOCTEXT("GenerateAllBodies", "Generate All Bodies"); } } })) )
```

<a id="sym-1076733"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabBody::__anon0e04bfc00102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.cpp, строка 37 · function

```
FPhysicsAssetEditorToolsSummoner::CreateTabBody::__anon0e04bfc00102()
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [this]
38 Объявляет — TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(HostingApp.Pin().ToSharedRef());
39 Вызывает PhysicsAssetEditor->ResetBoneCollision()
```

<a id="sym-1076734"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabBody::__anon0e04bfc00202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.cpp, строка 43 · function

```
FPhysicsAssetEditorToolsSummoner::CreateTabBody::__anon0e04bfc00202()
```

Лямбда AST · строки 43–47

```
42 Захват лямбды — [this]
44 Объявляет — TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(HostingApp.Pin().ToSharedRef());
46 Возвращает PhysicsAssetEditor->IsNotSimulation()
```

<a id="sym-1076735"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabBody::__anon0e04bfc00302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.cpp, строка 49 · function

```
FPhysicsAssetEditorToolsSummoner::CreateTabBody::__anon0e04bfc00302()
```

Лямбда AST · строки 49–72

```
48 Захват лямбды — [this]
50 Объявляет — TSharedRef<FPhysicsAssetEditor> PhysicsAssetEditor = StaticCastSharedRef<FPhysicsAssetEditor>(HostingApp.Pin().ToSharedRef());
51 Если (PhysicsAssetEditor->GetSharedData()->GetSelectedBody())
54   Возвращает LOCTEXT("RegenerateBodies", "Re-generate Bodies")
56 Иначе
58   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> Items = PhysicsAssetEditor->GetSkeletonTree()->GetSelectedItems();
59   Объявляет — FSkeletonTreeSelection Selection(Items);
60   Объявляет — TArray<TSharedPtr<ISkeletonTreeItem>> BoneItems = Selection.GetSelectedItemsByTypeId("FSkeletonTreeBoneItem");
63   Если (BoneItems.Num() > 0)
65     Возвращает LOCTEXT("AddBodies", "Add Bodies")
67   Иначе
69     Возвращает LOCTEXT("GenerateAllBodies", "Generate All Bodies")
```

<a id="sym-1076736"></a>

## FPhysicsAssetEditorToolsSummoner::FPhysicsAssetEditorToolsSummoner

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.h, строка 10 · prototype

```
FPhysicsAssetEditorToolsSummoner::FPhysicsAssetEditorToolsSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076730)

<a id="sym-1076737"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.h, строка 13 · prototype

```
TSharedRef<SWidget> FPhysicsAssetEditorToolsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076732)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1076738"></a>

## FPhysicsAssetEditorToolsSummoner::CreateTabToolTipWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetEditorToolsSummoner.h, строка 14 · prototype

```
TSharedPtr<SToolTip> FPhysicsAssetEditorToolsSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076731)

<a id="sym-1076739"></a>

## FPhysicsAssetConnectionDrawingPolicy::FPhysicsAssetConnectionDrawingPolicy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetConnectionDrawingPolicy.h, строка 10 · function

```
FPhysicsAssetConnectionDrawingPolicy::FPhysicsAssetConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 10–16

```
11 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
14 Записывает в ArrowImage значение nullptr
15 Записывает в ArrowRadius значение FVector2f::ZeroVector
```

<a id="sym-1076740"></a>

## FPhysicsAssetConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetConnectionDrawingPolicy.h, строка 18 · function

```
FVector2f FPhysicsAssetConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 18–22

```
20 Объявляет — const int32 Tension = FMath::Abs<int32>(Start.X - End.X);
21 Возвращает Tension * FVector2f(1.0f, 0.0f)
```

<a id="sym-1076741"></a>

## UPhysicsAssetGraph::UPhysicsAssetGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 17 · function

```
UPhysicsAssetGraph::UPhysicsAssetGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer) , bRefreshLayout(false)
20 Пустое тело функции.
```

<a id="sym-1076742"></a>

## UPhysicsAssetGraph::Initialize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 23 · function

```
void UPhysicsAssetGraph::Initialize(const TSharedRef<FPhysicsAssetEditor> & InPhysicsAssetEditor,UPhysicsAsset * InPhysicsAsset,const TSharedRef<IEditableSkeleton> & InEditableSkeleton)
```

AST · строки 23–28

```
25 Записывает в WeakPhysicsAssetEditor значение InPhysicsAssetEditor
26 Записывает в WeakPhysicsAsset значение InPhysicsAsset
27 Записывает в WeakEditableSkeleton значение InEditableSkeleton
```

<a id="sym-1076743"></a>

## UPhysicsAssetGraph::GetPhysicsAssetGraphSchema

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 30 · function

```
const UPhysicsAssetGraphSchema * UPhysicsAssetGraph::GetPhysicsAssetGraphSchema()
```

AST · строки 30–33

```
32 Возвращает CastChecked<const UPhysicsAssetGraphSchema>(GetSchema())
```

<a id="sym-1076744"></a>

## UPhysicsAssetGraph::RebuildGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 35 · function

```
void UPhysicsAssetGraph::RebuildGraph()
```

AST · строки 35–40

```
37 Вызывает RemoveAllNodes()
38 Вызывает ConstructNodes()
39 Вызывает NotifyGraphChanged()
```

<a id="sym-1076745"></a>

## UPhysicsAssetGraph::ConstructNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 42 · function

```
void UPhysicsAssetGraph::ConstructNodes()
```

AST · строки 42–111

```
44 Вызывает RootNodes.Reset()
46 Если (WeakPhysicsAsset.IsValid())
48   Объявляет — UPhysicsAsset* PhysicsAsset = WeakPhysicsAsset.Get();
49   Объявляет — TSharedRef<IEditableSkeleton> EditableSkeleton = WeakEditableSkeleton.Pin().ToSharedRef();
50   Объявляет — const FReferenceSkeleton& RefSkeleton = EditableSkeleton->GetSkeleton().GetReferenceSkeleton();
52   Объявляет — TSet<const UEdGraphNode*> NewSelection;
55   Вызывает check(SelectedBodies.Num() == SelectedBodyIndices.Num())
56   Цикл — for (int32 SelectedBodyIndex = 0; SelectedBodyIndex < SelectedBodies.Num(); ++SelectedBodyIndex)
58     Объявляет — USkeletalBodySetup* SelectedBody = SelectedBodies[SelectedBodyIndex];
60     Объявляет — UPhysicsAssetGraphNode_Bone* RootNode = GetPhysicsAssetGraphSchema()->CreateGraphNodesForBone(this, SelectedBody, SelectedBodyIndices[SelectedBodyIndex], PhysicsAsset);
61     Вызывает RootNodes.Add(RootNode)
62     Если (InitiallySelectedBodies.Find(SelectedBody) != INDEX_NONE)
64       Вызывает NewSelection.Add(RootNode)
68     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < PhysicsAsset->ConstraintSetup.Num(); ++ConstraintIndex)
70       Объявляет — const FConstraintInstance& ConstraintInstance = PhysicsAsset->ConstraintSetup[ConstraintIndex]->DefaultInstance;
72       Если (ConstraintInstance.ConstraintBone1 == SelectedBody->BoneName || ConstraintInstance.ConstraintBone2 == SelectedBody->BoneName)
74         Объявляет — UPhysicsAssetGraphNode_Constraint* ConstraintNode = GetPhysicsAssetGraphSchema()->CreateGraphNodesForConstraint(this, PhysicsAsset->ConstraintSetup[ConstraintIndex], ConstraintIndex, PhysicsAsset);
75         Вызывает RootNode->GetOutputPin().MakeLinkTo(&ConstraintNode->GetInputPin())
76         Записывает в RootNode->GetOutputPin().bHidden значение false
77         Записывает в ConstraintNode->GetInputPin().bHidden значение false
79         Объявляет — FName OtherBoneName = ConstraintInstance.ConstraintBone1 == SelectedBody->BoneName ? ConstraintInstance.ConstraintBone2 : ConstraintInstance.ConstraintBone1;
80         Объявляет — USkeletalBodySetup* BodySetup = nullptr;
81         Объявляет — int32 LinkedBodyIndex = INDEX_NONE;
82         Цикл — for (int32 BodyIndex = 0; BodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++BodyIndex)
84           Объявляет — USkeletalBodySetup* CheckBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
85           Если (CheckBodySetup && CheckBodySetup->BoneName == OtherBoneName)
87             Записывает в BodySetup значение CheckBodySetup
88             Записывает в LinkedBodyIndex значение BodyIndex
89             Выходит из ближайшего цикла или switch — break;
93         Если (SelectedConstraints.Find(PhysicsAsset->ConstraintSetup[ConstraintIndex]) != INDEX_NONE)
95           Вызывает NewSelection.Add(ConstraintNode)
98         Если (BodySetup != nullptr && LinkedBodyIndex != INDEX_NONE)
100           Объявляет — UPhysicsAssetGraphNode_Bone* BoneNode = GetPhysicsAssetGraphSchema()->CreateGraphNodesForBone(this, BodySetup, LinkedBodyIndex, PhysicsAsset);
101           Вызывает ConstraintNode->GetOutputPin().MakeLinkTo(&BoneNode->GetInputPin())
102           Записывает в ConstraintNode->GetOutputPin().bHidden значение false
103           Записывает в BoneNode->GetInputPin().bHidden значение false
109   Вызывает SelectNodeSet(NewSelection)
```

<a id="sym-1076746"></a>

## UPhysicsAssetGraph::RemoveAllNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 113 · function

```
void UPhysicsAssetGraph::RemoveAllNodes()
```

AST · строки 113–120

```
115 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
116 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
118   Вызывает RemoveNode(NodesToRemove[NodeIndex])
```

<a id="sym-1076747"></a>

## UPhysicsAssetGraph::SelectObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.cpp, строка 122 · function

```
void UPhysicsAssetGraph::SelectObjects(const TArray<USkeletalBodySetup * > & InBodies,const TArray<UPhysicsConstraintTemplate * > & InConstraints)
```

AST · строки 122–169

```
124 Если (WeakPhysicsAsset.IsValid())
126   Объявляет — UPhysicsAsset* PhysicsAsset = WeakPhysicsAsset.Get();
128   Записывает в InitiallySelectedBodies значение InBodies
129   Записывает в SelectedBodies значение InBodies
130   Записывает в SelectedConstraints значение InConstraints
133   Цикл — for (int32 SelectedConstraintIndex = 0; SelectedConstraintIndex < InConstraints.Num(); ++SelectedConstraintIndex)
135     Объявляет — const FConstraintInstance& ConstraintInstance = InConstraints[SelectedConstraintIndex]->DefaultInstance;
137     Цикл — for (int32 BodyIndex = 0; BodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++BodyIndex)
139       Объявляет — USkeletalBodySetup* CheckBodySetup = PhysicsAsset->SkeletalBodySetups[BodyIndex];
140       Если (CheckBodySetup && (CheckBodySetup->BoneName == ConstraintInstance.ConstraintBone1 || CheckBodySetup->BoneName == ConstraintInstance.ConstraintBone2))
142         Вызывает SelectedBodies.AddUnique(CheckBodySetup)
143         Выходит из ближайшего цикла или switch — break;
148   Вызывает SelectedBodyIndices.Reset(SelectedBodies.Num())
149   Вызывает SelectedBodyIndices.SetNum(SelectedBodies.Num())
150   Цикл — for (int32 SelectedBodyIndex = 0; SelectedBodyIndex < SelectedBodies.Num(); ++SelectedBodyIndex)
152     Записывает в SelectedBodyIndices[SelectedBodyIndex] значение INDEX_NONE
154     Цикл — for (int32 BodyIndex = 0; BodyIndex < PhysicsAsset->SkeletalBodySetups.Num(); ++BodyIndex)
156       Если (SelectedBodies[SelectedBodyIndex] == PhysicsAsset->SkeletalBodySetups[BodyIndex])
158         Записывает в SelectedBodyIndices[SelectedBodyIndex] значение BodyIndex
159         Выходит из ближайшего цикла или switch — break;
164     Вызывает check(SelectedBodyIndices[SelectedBodyIndex] != INDEX_NONE)
167   Вызывает RebuildGraph()
```

<a id="sym-1076748"></a>

## UPhysicsAssetGraph::Initialize

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 24 · prototype

```
void UPhysicsAssetGraph::Initialize(const TSharedRef<FPhysicsAssetEditor> & InPhysicsAssetEditor,UPhysicsAsset * InPhysicsAsset,const TSharedRef<IEditableSkeleton> & InEditableSkeleton)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076742)

<a id="sym-1076749"></a>

## UPhysicsAssetGraph::RebuildGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 27 · prototype

```
void UPhysicsAssetGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076744)

Комментарий исходника

```
Rebuilds graph from selection
```

<a id="sym-1076750"></a>

## UPhysicsAssetGraph::SelectObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 30 · prototype

```
void UPhysicsAssetGraph::SelectObjects(const TArray<USkeletalBodySetup * > & InBodies,const TArray<UPhysicsConstraintTemplate * > & InConstraints)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076747)

Комментарий исходника

```
Set the selected bones/constraints
```

<a id="sym-1076751"></a>

## UPhysicsAssetGraph::GetRootNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 33 · function

```
const TArray<UPhysicsAssetGraphNode_Bone * > & UPhysicsAssetGraph::GetRootNodes() const
```

Границы Ctags · строки 33–33

```
33 Возвращает RootNodes
```

<a id="sym-1076752"></a>

## UPhysicsAssetGraph::GetPhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 36 · function

```
TSharedRef<FPhysicsAssetEditor> UPhysicsAssetGraph::GetPhysicsAssetEditor() const
```

AST · строки 36–36

```
36 Возвращает WeakPhysicsAssetEditor.Pin().ToSharedRef()
```

<a id="sym-1076753"></a>

## UPhysicsAssetGraph::RequestRefreshLayout

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 39 · function

```
void UPhysicsAssetGraph::RequestRefreshLayout(bool bInRefreshLayout)
```

Выполняет присваивание bRefreshLayout из bInRefreshLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bRefreshLayout значение bInRefreshLayout
```

<a id="sym-1076754"></a>

## UPhysicsAssetGraph::NeedsRefreshLayout

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 42 · function

```
bool UPhysicsAssetGraph::NeedsRefreshLayout() const
```

AST · строки 42–42

```
42 Возвращает bRefreshLayout
```

<a id="sym-1076755"></a>

## UPhysicsAssetGraph::GetPhysicsAsset

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 45 · function

```
UPhysicsAsset * UPhysicsAssetGraph::GetPhysicsAsset() const
```

Возвращает результат WeakPhysicsAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает WeakPhysicsAsset.Get()
```

<a id="sym-1076756"></a>

## UPhysicsAssetGraph::GetPhysicsAssetGraphSchema

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 48 · prototype

```
const UPhysicsAssetGraphSchema * UPhysicsAssetGraph::GetPhysicsAssetGraphSchema()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076743)

Комментарий исходника

```
Get the skeleton graph schema
```

<a id="sym-1076757"></a>

## UPhysicsAssetGraph::ConstructNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 51 · prototype

```
void UPhysicsAssetGraph::ConstructNodes()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076745)

<a id="sym-1076758"></a>

## UPhysicsAssetGraph::RemoveAllNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraph.h, строка 54 · prototype

```
void UPhysicsAssetGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076746)

Комментарий исходника

```
Removes all nodes from the graph
```

<a id="sym-1076759"></a>

## UPhysicsAssetGraphNode::UPhysicsAssetGraphNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 14 · function

```
UPhysicsAssetGraphNode::UPhysicsAssetGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в InputPin значение nullptr
18 Записывает в OutputPin значение nullptr
```

<a id="sym-1076760"></a>

## UPhysicsAssetGraphNode::SetupPhysicsAssetNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 21 · function

```
void UPhysicsAssetGraphNode::SetupPhysicsAssetNode()
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-1076761"></a>

## UPhysicsAssetGraphNode::GetDetailsObject

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 26 · function

```
UObject * UPhysicsAssetGraphNode::GetDetailsObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–29

```
28 Возвращает nullptr
```

<a id="sym-1076762"></a>

## UPhysicsAssetGraphNode::GetPhysicsAssetGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 31 · function

```
UPhysicsAssetGraph * UPhysicsAssetGraphNode::GetPhysicsAssetGraph() const
```

AST · строки 31–34

```
33 Возвращает CastChecked<UPhysicsAssetGraph>(GetOuter())
```

<a id="sym-1076763"></a>

## UPhysicsAssetGraphNode::GetNodeTitle

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 36 · function

```
FText UPhysicsAssetGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 36–39

```
38 Возвращает NodeTitle
```

<a id="sym-1076764"></a>

## UPhysicsAssetGraphNode::AllocateDefaultPins

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 41 · function

```
void UPhysicsAssetGraphNode::AllocateDefaultPins()
```

AST · строки 41–47

```
43 Записывает в InputPin значение CreatePin(EEdGraphPinDirection::EGPD_Input, NAME_None, NAME_None, NAME_None)
44 Записывает в InputPin->bHidden значение true
45 Записывает в OutputPin значение CreatePin(EEdGraphPinDirection::EGPD_Output, NAME_None, NAME_None, NAME_None)
46 Записывает в OutputPin->bHidden значение true
```

<a id="sym-1076765"></a>

## UPhysicsAssetGraphNode::GetInputPin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 49 · function

```
UEdGraphPin & UPhysicsAssetGraphNode::GetInputPin() const
```

Границы Ctags · строки 49–52

```
51 Возвращает *InputPin
```

<a id="sym-1076766"></a>

## UPhysicsAssetGraphNode::GetOutputPin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.cpp, строка 54 · function

```
UEdGraphPin & UPhysicsAssetGraphNode::GetOutputPin() const
```

Границы Ctags · строки 54–57

```
56 Возвращает *OutputPin
```

<a id="sym-1076767"></a>

## UPhysicsAssetGraphNode::SetupPhysicsAssetNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 20 · prototype

```
void UPhysicsAssetGraphNode::SetupPhysicsAssetNode()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076760)

<a id="sym-1076768"></a>

## UPhysicsAssetGraphNode::GetDetailsObject

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 21 · prototype

```
UObject * UPhysicsAssetGraphNode::GetDetailsObject()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076761)

<a id="sym-1076769"></a>

## UPhysicsAssetGraphNode::GetPhysicsAssetGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 23 · prototype

```
class:UPhysicsAssetGraph * UPhysicsAssetGraphNode::GetPhysicsAssetGraph() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076762)

<a id="sym-1076770"></a>

## UPhysicsAssetGraphNode::GetNodeTitle

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 26 · prototype

```
FText UPhysicsAssetGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076763)

Комментарий исходника

```
UEdGraphNode implementation
```

<a id="sym-1076771"></a>

## UPhysicsAssetGraphNode::AllocateDefaultPins

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 27 · prototype

```
void UPhysicsAssetGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076764)

<a id="sym-1076772"></a>

## UPhysicsAssetGraphNode::GetInputPin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 29 · prototype

```
UEdGraphPin & UPhysicsAssetGraphNode::GetInputPin() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076765)

<a id="sym-1076773"></a>

## UPhysicsAssetGraphNode::GetOutputPin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 31 · prototype

```
UEdGraphPin & UPhysicsAssetGraphNode::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076766)

<a id="sym-1076774"></a>

## UPhysicsAssetGraphNode::SetDimensions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 33 · function

```
void UPhysicsAssetGraphNode::SetDimensions(const FVector2D & InDimensions)
```

Выполняет присваивание Dimensions из InDimensions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в Dimensions значение InDimensions
```

<a id="sym-1076775"></a>

## UPhysicsAssetGraphNode::GetDimensions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode.h, строка 34 · function

```
const FVector2D & UPhysicsAssetGraphNode::GetDimensions() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Dimensions
```

<a id="sym-1076776"></a>

## UPhysicsAssetGraphNode_Bone::SetupBoneNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Bone.cpp, строка 13 · function

```
void UPhysicsAssetGraphNode_Bone::SetupBoneNode(USkeletalBodySetup * InBodySetup,int32 InBodyIndex,UPhysicsAsset * InPhysicsAsset)
```

AST · строки 13–24

```
15 Записывает в BodyIndex значение InBodyIndex
16 Записывает в BodySetup значение InBodySetup
17 Записывает в PhysicsAsset значение InPhysicsAsset
19 Объявляет — const FKAggregateGeom& AggGeom = InPhysicsAsset->SkeletalBodySetups[InBodyIndex]->AggGeom;
20 Объявляет — int32 NumShapes = AggGeom.GetElementCount();
21 Записывает в NodeTitle значение FText::Format(LOCTEXT("BodyTitle", "Body\n{0}\n{1} shape(s)"), FText::FromName(InBodySetup->BoneName), FText::AsNumber(NumShapes))
23 Вызывает SetupPhysicsAssetNode()
```

<a id="sym-1076777"></a>

## UPhysicsAssetGraphNode_Bone::SetParentNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Bone.cpp, строка 26 · function

```
void UPhysicsAssetGraphNode_Bone::SetParentNode(UPhysicsAssetGraphNode_Bone * InParentNode)
```

AST · строки 26–33

```
28 Записывает в ParentNode значение InParentNode
29 Если (ParentNode)
31   Вызывает ParentNode->Children.Add(this)
```

<a id="sym-1076778"></a>

## UPhysicsAssetGraphNode_Bone::GetNodeTitleColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Bone.cpp, строка 35 · function

```
FLinearColor UPhysicsAssetGraphNode_Bone::GetNodeTitleColor() const
```

AST · строки 35–50

```
37 Объявляет — const FLinearColor KinematicColor(0.81f, 0.45f, 0.34f);
38 Объявляет — const FLinearColor SimulatedColor(0.45f, 0.81f, 0.34f);
39 Объявляет — FLinearColor Color = BodySetup->PhysicsType == EPhysicsType::PhysType_Kinematic ? KinematicColor : SimulatedColor;
40 Объявляет — const bool bInCurrentProfile = BodySetup->GetCurrentPhysicalAnimationProfileName() == NAME_None || BodySetup->FindPhysicalAnimationProfile(BodySetup->GetCurrentPhysicalAnimationProfileName()) != nullptr;
42 Если (bInCurrentProfile)
44   Возвращает Color
46 Иначе
48   Возвращает Color.Desaturate(0.5f)
```

<a id="sym-1076779"></a>

## UPhysicsAssetGraphNode_Bone::GetNodeTitleColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Bone.h, строка 21 · prototype

```
FLinearColor UPhysicsAssetGraphNode_Bone::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076778)

Комментарий исходника

```
UEdGraphNode implementation
```

<a id="sym-1076780"></a>

## UPhysicsAssetGraphNode_Bone::SetupBoneNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Bone.h, строка 24 · prototype

```
void UPhysicsAssetGraphNode_Bone::SetupBoneNode(USkeletalBodySetup * InBodySetup,int32 InBodyIndex,UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076776)

Комментарий исходника

```
Setup a node from a bone
```

<a id="sym-1076781"></a>

## UPhysicsAssetGraphNode_Bone::SetParentNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Bone.h, строка 27 · prototype

```
void UPhysicsAssetGraphNode_Bone::SetParentNode(UPhysicsAssetGraphNode_Bone * ParentNode)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076777)

Комментарий исходника

```
Setup hierarchy
```

<a id="sym-1076782"></a>

## UPhysicsAssetGraphNode_Constraint::SetupConstraintNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.cpp, строка 12 · function

```
void UPhysicsAssetGraphNode_Constraint::SetupConstraintNode(UPhysicsConstraintTemplate * InConstraint,int32 InConstraintIndex,UPhysicsAsset * InPhysicsAsset)
```

AST · строки 12–21

```
14 Записывает в ConstraintIndex значение InConstraintIndex
15 Записывает в Constraint значение InConstraint
16 Записывает в PhysicsAsset значение InPhysicsAsset
17 Объявляет — const FConstraintInstance& ConstraintInstance = InConstraint->DefaultInstance;
18 Записывает в NodeTitle значение FText::Format(LOCTEXT("ConstraintTitle", "Constraint\n{0} : {1}"), FText::FromName(ConstraintInstance.ConstraintBone1), FText::FromName(ConstraintInstance.ConstraintBone2))
20 Вызывает SetupPhysicsAssetNode()
```

<a id="sym-1076783"></a>

## UPhysicsAssetGraphNode_Constraint::GetBoneName1

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.cpp, строка 23 · function

```
FName UPhysicsAssetGraphNode_Constraint::GetBoneName1() const
```

AST · строки 23–26

```
25 Возвращает Constraint->DefaultInstance.ConstraintBone1
```

<a id="sym-1076784"></a>

## UPhysicsAssetGraphNode_Constraint::GetBoneName2

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.cpp, строка 28 · function

```
FName UPhysicsAssetGraphNode_Constraint::GetBoneName2() const
```

AST · строки 28–31

```
30 Возвращает Constraint->DefaultInstance.ConstraintBone2
```

<a id="sym-1076785"></a>

## UPhysicsAssetGraphNode_Constraint::GetNodeTitleColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.cpp, строка 33 · function

```
FLinearColor UPhysicsAssetGraphNode_Constraint::GetNodeTitleColor() const
```

AST · строки 33–45

```
35 Объявляет — const FLinearColor Color(0.81f, 0.75f, 0.34f);
36 Объявляет — const bool bInCurrentProfile = Constraint->GetCurrentConstraintProfileName() == NAME_None || Constraint->ContainsConstraintProfile(Constraint->GetCurrentConstraintProfileName());
37 Если (bInCurrentProfile)
39   Возвращает Color
41 Иначе
43   Возвращает Color.Desaturate(0.5f)
```

<a id="sym-1076786"></a>

## UPhysicsAssetGraphNode_Constraint::GetNodeTitleColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.h, строка 18 · prototype

```
FLinearColor UPhysicsAssetGraphNode_Constraint::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076785)

Комментарий исходника

```
UEdGraphNode implementation
```

<a id="sym-1076787"></a>

## UPhysicsAssetGraphNode_Constraint::SetupConstraintNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.h, строка 21 · prototype

```
void UPhysicsAssetGraphNode_Constraint::SetupConstraintNode(UPhysicsConstraintTemplate * InConstraint,int32 InConstraintIndex,UPhysicsAsset * InPhysicsAsset)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076782)

Комментарий исходника

```
Setup a node from a body
```

<a id="sym-1076788"></a>

## UPhysicsAssetGraphNode_Constraint::GetBoneName1

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.h, строка 23 · prototype

```
FName UPhysicsAssetGraphNode_Constraint::GetBoneName1() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076783)

<a id="sym-1076789"></a>

## UPhysicsAssetGraphNode_Constraint::GetBoneName2

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphNode_Constraint.h, строка 25 · prototype

```
FName UPhysicsAssetGraphNode_Constraint::GetBoneName2() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076784)

<a id="sym-1076790"></a>

## FPhysicsAssetGraphPanelNodeFactory::CreateNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphPanelNodeFactory.cpp, строка 15 · function

```
TSharedPtr<SGraphNode> FPhysicsAssetGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 15–37

```
17 Если (UPhysicsAssetGraphNode_Bone* BoneNode = Cast<UPhysicsAssetGraphNode_Bone>(Node))
19   Вызывает CastChecked<UPhysicsAssetGraph>(Node->GetGraph())->RequestRefreshLayout(true)
21   Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SBoneNode, BoneNode);
22   Вызывает GraphNode->SlatePrepass()
23   Вызывает BoneNode->SetDimensions(GraphNode->GetDesiredSize())
24   Возвращает GraphNode
26 Иначе
26   Если (UPhysicsAssetGraphNode_Constraint* ConstraintNode = Cast<UPhysicsAssetGraphNode_Constraint>(Node))
28     Вызывает CastChecked<UPhysicsAssetGraph>(Node->GetGraph())->RequestRefreshLayout(true)
30     Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SConstraintNode, ConstraintNode);
31     Вызывает GraphNode->SlatePrepass()
32     Вызывает ConstraintNode->SetDimensions(GraphNode->GetDesiredSize())
33     Возвращает GraphNode
36 Возвращает nullptr
```

<a id="sym-1076791"></a>

## FPhysicsAssetGraphPanelNodeFactory::CreateNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphPanelNodeFactory.h, строка 12 · prototype

```
TSharedPtr<class SGraphNode> FPhysicsAssetGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076790)

<a id="sym-1076792"></a>

## UPhysicsAssetGraphSchema::UPhysicsAssetGraphSchema

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 18 · function

```
UPhysicsAssetGraphSchema::UPhysicsAssetGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1076793"></a>

## UPhysicsAssetGraphSchema::GetContextMenuActions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 23 · function

```
void UPhysicsAssetGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 23–47

```
25 Вызывает Menu->AddDynamicSection("PhysicsAssetGraphSchema", FNewToolMenuDelegateLegacy::CreateLambda([](FMenuBuilder& MenuBuilder, UToolMenu* InMenu) { UGraphNodeContextMenuContext* ContextObject = InMenu->FindContext<UGraphNodeContextMenuContext>(); if (!ContextObject) { return; } const UPhysicsAssetGraph* PhysicsAssetGraph = CastChecked<const UPhysicsAssetGraph>(ContextObject->Graph); TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetGraph->GetPhysicsAssetEditor()->GetSharedData(); if (const UPhysicsAssetGraphNode_Constraint* ConstraintNode = Cast<const UPhysicsAssetGraphNode_Constraint>(ContextObject->Node)) { PhysicsAssetGraph->GetPhysicsAssetEditor()->BuildMenuWidgetConstraint(MenuBuilder); } else if (const UPhysicsAssetGraphNode_Bone* BoneNode = Cast<const UPhysicsAssetGraphNode_Bone>(ContextObject->Node)) { PhysicsAssetGraph->GetPhysicsAssetEditor()->BuildMenuWidgetBody(MenuBuilder); } PhysicsAssetGraph->GetPhysicsAssetEditor()->BuildMenuWidgetSelection(MenuBuilder); }))
```

<a id="sym-1076794"></a>

## UPhysicsAssetGraphSchema::GetContextMenuActions::__anon802c84b90102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 26 · function

```
UPhysicsAssetGraphSchema::GetContextMenuActions::__anon802c84b90102(FMenuBuilder& MenuBuilder, UToolMenu* InMenu)
```

Лямбда AST · строки 26–46

```
25 Захват лямбды — []
27 Объявляет — UGraphNodeContextMenuContext* ContextObject = InMenu->FindContext<UGraphNodeContextMenuContext>();
28 Если (!ContextObject)
30   Завершает вызов без значения
33 Объявляет — const UPhysicsAssetGraph* PhysicsAssetGraph = CastChecked<const UPhysicsAssetGraph>(ContextObject->Graph);
34 Объявляет — TSharedPtr<FPhysicsAssetEditorSharedData> SharedData = PhysicsAssetGraph->GetPhysicsAssetEditor()->GetSharedData();
36 Если (const UPhysicsAssetGraphNode_Constraint* ConstraintNode = Cast<const UPhysicsAssetGraphNode_Constraint>(ContextObject->Node))
38   Вызывает PhysicsAssetGraph->GetPhysicsAssetEditor()->BuildMenuWidgetConstraint(MenuBuilder)
40 Иначе
40   Если (const UPhysicsAssetGraphNode_Bone* BoneNode = Cast<const UPhysicsAssetGraphNode_Bone>(ContextObject->Node))
42     Вызывает PhysicsAssetGraph->GetPhysicsAssetEditor()->BuildMenuWidgetBody(MenuBuilder)
45 Вызывает PhysicsAssetGraph->GetPhysicsAssetEditor()->BuildMenuWidgetSelection(MenuBuilder)
```

<a id="sym-1076795"></a>

## UPhysicsAssetGraphSchema::GetPinTypeColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 49 · function

```
FLinearColor UPhysicsAssetGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 49–52

```
51 Возвращает FLinearColor::White
```

<a id="sym-1076796"></a>

## UPhysicsAssetGraphSchema::BreakPinLinks

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 54 · function

```
void UPhysicsAssetGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-1076797"></a>

## UPhysicsAssetGraphSchema::BreakSinglePinLink

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 59 · function

```
void UPhysicsAssetGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 59–62

```
60 Пустое тело функции.
```

<a id="sym-1076798"></a>

## UPhysicsAssetGraphSchema::MovePinLinks

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 64 · function

```
FPinConnectionResponse UPhysicsAssetGraphSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove,bool bNotifyLinkedNodes) const
```

AST · строки 64–68

```
67 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
```

<a id="sym-1076799"></a>

## UPhysicsAssetGraphSchema::CopyPinLinks

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 70 · function

```
FPinConnectionResponse UPhysicsAssetGraphSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy) const
```

AST · строки 70–74

```
73 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
```

<a id="sym-1076800"></a>

## UPhysicsAssetGraphSchema::CreateConnectionDrawingPolicy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 76 · function

```
FConnectionDrawingPolicy * UPhysicsAssetGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 76–79

```
78 Возвращает new FPhysicsAssetConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
```

<a id="sym-1076801"></a>

## UPhysicsAssetGraphSchema::CreateGraphNodesForBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 81 · function

```
UPhysicsAssetGraphNode_Bone * UPhysicsAssetGraphSchema::CreateGraphNodesForBone(UPhysicsAssetGraph * InGraph,USkeletalBodySetup * InBodySetup,int32 InBodyIndex,UPhysicsAsset * InPhysicsAsset) const
```

AST · строки 81–91

```
83 Объявляет — const bool bSelectNewNode = false;
84 Объявляет — FGraphNodeCreator<UPhysicsAssetGraphNode_Bone> GraphNodeCreator(*InGraph);
85 Объявляет — UPhysicsAssetGraphNode_Bone* BoneNode = GraphNodeCreator.CreateNode(bSelectNewNode);
86 Вызывает GraphNodeCreator.Finalize()
88 Вызывает BoneNode->SetupBoneNode(InBodySetup, InBodyIndex, InPhysicsAsset)
90 Возвращает BoneNode
```

<a id="sym-1076802"></a>

## UPhysicsAssetGraphSchema::CreateGraphNodesForConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 93 · function

```
UPhysicsAssetGraphNode_Constraint * UPhysicsAssetGraphSchema::CreateGraphNodesForConstraint(UPhysicsAssetGraph * InGraph,UPhysicsConstraintTemplate * InConstraint,int32 InConstraintIndex,UPhysicsAsset * InPhysicsAsset) const
```

AST · строки 93–103

```
95 Объявляет — const bool bSelectNewNode = false;
96 Объявляет — FGraphNodeCreator<UPhysicsAssetGraphNode_Constraint> GraphNodeCreator(*InGraph);
97 Объявляет — UPhysicsAssetGraphNode_Constraint* ConstraintNode = GraphNodeCreator.CreateNode(bSelectNewNode);
98 Вызывает GraphNodeCreator.Finalize()
100 Вызывает ConstraintNode->SetupConstraintNode(InConstraint, InConstraintIndex, InPhysicsAsset)
102 Возвращает ConstraintNode
```

<a id="sym-1076803"></a>

## UPhysicsAssetGraphSchema::LayoutNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 105 · function

```
void UPhysicsAssetGraphSchema::LayoutNodes(UPhysicsAssetGraph * InGraph,UPhysicsAsset * InPhysicsAsset) const
```

AST · строки 105–193

```
107 Объявляет — const int32 NodeMarginX = 20;
108 Объявляет — const int32 NodeMarginY = 5;
110 Объявляет — const TArray<UPhysicsAssetGraphNode_Bone*>& RootNodes = InGraph->GetRootNodes();
111 Если (RootNodes.Num() > 0)
113   Объявляет — int32 CurrentColumnX = 0;
116   Объявляет — float MaxWidth = 0.0f;
117   Объявляет — int32 CurrentYOffset = 0;
118   Объявляет — int32 TotalRootY = 0;
119   Цикл — for (int32 RootNodeIndex = 0; RootNodeIndex < RootNodes.Num(); ++RootNodeIndex)
121     Объявляет — UPhysicsAssetGraphNode_Bone* RootNode = RootNodes[RootNodeIndex];
122     Обновляет TotalRootY операцией += с (int32)RootNode->GetDimensions().Y + NodeMarginY
125   Цикл — for (int32 RootNodeIndex = 0; RootNodeIndex < RootNodes.Num(); ++RootNodeIndex)
127     Объявляет — UPhysicsAssetGraphNode_Bone* RootNode = RootNodes[RootNodeIndex];
128     Записывает в RootNode->NodePosX значение CurrentColumnX
129     Записывает в RootNode->NodePosY значение CurrentYOffset - (TotalRootY / 2)
131     Обновляет CurrentYOffset операцией += с (int32)RootNode->GetDimensions().Y + NodeMarginY
132     Записывает в MaxWidth значение FMath::Max(MaxWidth, RootNode->GetDimensions().X)
135   Обновляет CurrentColumnX операцией += с (MaxWidth + NodeMarginX)
138   Записывает в MaxWidth значение 0.0f
139   Записывает в CurrentYOffset значение 0
140   Объявляет — int32 TotalConstraintY = 0;
141   Объявляет — TArray<UPhysicsAssetGraphNode_Constraint*> ConstraintNodes;
142   Перебор — for (UEdGraphNode* Node : InGraph->Nodes)
144     Если (UPhysicsAssetGraphNode_Constraint* ConstraintNode = Cast<UPhysicsAssetGraphNode_Constraint>(Node))
146       Вызывает ConstraintNodes.Add(ConstraintNode)
147       Обновляет TotalConstraintY операцией += с (int32)ConstraintNode->GetDimensions().Y + NodeMarginY
151   Объявляет — float ConstraintCount = ConstraintNodes.Num();
152   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintNodes.Num(); ++ConstraintIndex)
154     Объявляет — UPhysicsAssetGraphNode_Constraint* ConstraintNode = ConstraintNodes[ConstraintIndex];
155     Записывает в ConstraintNode->NodePosX значение CurrentColumnX
156     Записывает в ConstraintNode->NodePosY значение CurrentYOffset - (TotalConstraintY / 2)
158     Обновляет CurrentYOffset операцией += с (int32)ConstraintNode->GetDimensions().Y + NodeMarginY
159     Записывает в MaxWidth значение FMath::Max(MaxWidth, ConstraintNode->GetDimensions().X)
162   Обновляет CurrentColumnX операцией += с (MaxWidth + NodeMarginX)
165   Записывает в MaxWidth значение 0.0f
166   Записывает в CurrentYOffset значение 0
167   Объявляет — int32 TotalLinkedNodeY = 0;
168   Объявляет — TArray<UPhysicsAssetGraphNode_Bone*> LinkedNodes;
169   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintNodes.Num(); ++ConstraintIndex)
171     Объявляет — UPhysicsAssetGraphNode_Constraint* ConstraintNode = ConstraintNodes[ConstraintIndex];
172     Если (ConstraintNode->GetOutputPin().LinkedTo.Num() > 0)
174       Перебор — for(UEdGraphPin* LinkedPin : ConstraintNode->GetOutputPin().LinkedTo)
176         Объявляет — UPhysicsAssetGraphNode_Bone* BoneNode = CastChecked<UPhysicsAssetGraphNode_Bone>(LinkedPin->GetOwningNode());
177         Вызывает LinkedNodes.AddUnique(BoneNode)
178         Обновляет TotalLinkedNodeY операцией += с (int32)BoneNode->GetDimensions().Y + NodeMarginY
183   Цикл — for (int32 LinkedNodeIndex = 0; LinkedNodeIndex < LinkedNodes.Num(); ++LinkedNodeIndex)
185     Объявляет — UPhysicsAssetGraphNode_Bone* LinkedNode = LinkedNodes[LinkedNodeIndex];
186     Записывает в LinkedNode->NodePosX значение CurrentColumnX
187     Записывает в LinkedNode->NodePosY значение CurrentYOffset - (TotalLinkedNodeY / 2)
189     Обновляет CurrentYOffset операцией += с (int32)LinkedNode->GetDimensions().Y + NodeMarginY
190     Записывает в MaxWidth значение FMath::Max(MaxWidth, LinkedNode->GetDimensions().X)
```

<a id="sym-1076804"></a>

## UPhysicsAssetGraphSchema::CanCreateConnection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 195 · function

```
const FPinConnectionResponse UPhysicsAssetGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 195–198

```
197 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("HowToMakeANewConstraint", "Drag from the output pin of a body and drop on\nempty space to create a new constraint"))
```

<a id="sym-1076805"></a>

## UPhysicsAssetGraphSchema::CanCreateNewNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 200 · function

```
FPinConnectionResponse UPhysicsAssetGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

AST · строки 200–211

```
202 Если (UPhysicsAssetGraphNode_Bone* PhysicsAssetGraphNode = Cast<UPhysicsAssetGraphNode_Bone>(InSourcePin->GetOwningNode()))
204   Если (InSourcePin->Direction == EGPD_Output)
206     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, LOCTEXT("MakeANewConstraint", "Create a new constraint"))
210 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("HowToMakeANewConstraint", "Drag from the output pin of a body and drop on\nempty space to create a new constraint"))
```

<a id="sym-1076806"></a>

## UPhysicsAssetGraphSchema::SupportsDropPinOnNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.cpp, строка 213 · function

```
bool UPhysicsAssetGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

AST · строки 213–217

```
215 Записывает в OutErrorMessage значение LOCTEXT("HowToMakeANewConstraint", "Drag from the output pin of a body and drop on\nempty space to create a new constraint")
216 Возвращает false
```

<a id="sym-1076807"></a>

## UPhysicsAssetGraphSchema::GetContextMenuActions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 24 · prototype

```
void UPhysicsAssetGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076793)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-1076808"></a>

## UPhysicsAssetGraphSchema::GetParentContextMenuName

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 25 · function

```
FName UPhysicsAssetGraphSchema::GetParentContextMenuName() const
```

AST · строки 25–25

```
25 Возвращает NAME_None
```

<a id="sym-1076809"></a>

## UPhysicsAssetGraphSchema::GetPinTypeColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 26 · prototype

```
FLinearColor UPhysicsAssetGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076795)

<a id="sym-1076810"></a>

## UPhysicsAssetGraphSchema::BreakPinLinks

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 27 · prototype

```
void UPhysicsAssetGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076796)

<a id="sym-1076811"></a>

## UPhysicsAssetGraphSchema::BreakSinglePinLink

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 28 · prototype

```
void UPhysicsAssetGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076797)

<a id="sym-1076812"></a>

## UPhysicsAssetGraphSchema::MovePinLinks

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 29 · prototype

```
FPinConnectionResponse UPhysicsAssetGraphSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove=false,bool bNotifyLinkedNodes=false) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076798)

<a id="sym-1076813"></a>

## UPhysicsAssetGraphSchema::CopyPinLinks

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 30 · prototype

```
FPinConnectionResponse UPhysicsAssetGraphSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy=false) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076799)

<a id="sym-1076814"></a>

## UPhysicsAssetGraphSchema::CreateConnectionDrawingPolicy

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 31 · prototype

```
class:FConnectionDrawingPolicy * UPhysicsAssetGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076800)

<a id="sym-1076815"></a>

## UPhysicsAssetGraphSchema::ShouldAlwaysPurgeOnModification

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 32 · function

```
bool UPhysicsAssetGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1076816"></a>

## UPhysicsAssetGraphSchema::CanCreateNewNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 33 · prototype

```
FPinConnectionResponse UPhysicsAssetGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076805)

<a id="sym-1076817"></a>

## UPhysicsAssetGraphSchema::CanCreateConnection

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 34 · prototype

```
const FPinConnectionResponse UPhysicsAssetGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076804)

<a id="sym-1076818"></a>

## UPhysicsAssetGraphSchema::SupportsDropPinOnNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 35 · prototype

```
bool UPhysicsAssetGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076806)

<a id="sym-1076819"></a>

## UPhysicsAssetGraphSchema::CreateGraphNodesForBone

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 38 · prototype

```
UPhysicsAssetGraphNode_Bone * UPhysicsAssetGraphSchema::CreateGraphNodesForBone(UPhysicsAssetGraph * InGraph,USkeletalBodySetup * InBodySetup,int32 InBodyIndex,UPhysicsAsset * InPhysicsAsset) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076801)

<a id="sym-1076820"></a>

## UPhysicsAssetGraphSchema::CreateGraphNodesForConstraint

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 39 · prototype

```
UPhysicsAssetGraphNode_Constraint * UPhysicsAssetGraphSchema::CreateGraphNodesForConstraint(UPhysicsAssetGraph * InGraph,UPhysicsConstraintTemplate * InConstraint,int32 InConstraintIndex,UPhysicsAsset * InPhysicsAsset) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076802)

<a id="sym-1076821"></a>

## UPhysicsAssetGraphSchema::LayoutNodes

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSchema.h, строка 41 · prototype

```
void UPhysicsAssetGraphSchema::LayoutNodes(UPhysicsAssetGraph * InGraph,UPhysicsAsset * InPhysicsAsset) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076803)

<a id="sym-1076822"></a>

## FPhysicsAssetGraphSummoner::FPhysicsAssetGraphSummoner

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSummoner.cpp, строка 12 · function

```
FPhysicsAssetGraphSummoner::FPhysicsAssetGraphSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsAsset * InPhysicsAsset,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,FOnPhysicsAssetGraphCreated InOnPhysicsAssetGraphCreated,FOnGraphObjectsSelected InOnGraphObjectsSelected)
```

AST · строки 12–27

```
13 Инициализирует — : FWorkflowTabFactory("PhysicsAssetGraphView", InHostingApp) , PhysicsAssetPtr(InPhysicsAsset) , EditableSkeletonPtr(InEditableSkeleton) , OnPhysicsAssetGraphCreated(InOnPhysicsAssetGraphCreated) , OnGraphObjectsSelected(InOnGraphObjectsSelected)
19 Записывает в TabLabel значение LOCTEXT("PhysicsAssetGraphTabTitle", "Graph")
20 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PhysicsAssetEditor.Tabs.Graph")
22 Вызывает EnableTabPadding()
23 Записывает в bIsSingleton значение true
25 Записывает в ViewMenuDescription значение LOCTEXT("PhysicsAssetGraphView", "Graph")
26 Записывает в ViewMenuTooltip значение LOCTEXT("PhysicsAssetGraphView_ToolTip", "Shows the PhysicsAsset graph")
```

<a id="sym-1076823"></a>

## FPhysicsAssetGraphSummoner::CreateTabToolTipWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSummoner.cpp, строка 29 · function

```
TSharedPtr<SToolTip> FPhysicsAssetGraphSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 29–32

```
31 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("PhysicsAssetGraphTooltip", "The Physics Asset Graph tab lets you see and select bodies and constraints in the Physics Asset."), NULL, TEXT("Shared/Editors/PhysicsAssetEditor"), TEXT("PhysicsAssetGraph_Window"))
```

<a id="sym-1076824"></a>

## FPhysicsAssetGraphSummoner::CreateTabBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSummoner.cpp, строка 34 · function

```
TSharedRef<SWidget> FPhysicsAssetGraphSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 34–39

```
36 Объявляет — TSharedRef<SPhysicsAssetGraph> PhysicsAssetGraph = SNew(SPhysicsAssetGraph, StaticCastSharedPtr<FPhysicsAssetEditor>(HostingApp.Pin()).ToSharedRef(), PhysicsAssetPtr.Get(), EditableSkeletonPtr.Pin().ToSharedRef(), OnGraphObjectsSelected);
37 Вызывает OnPhysicsAssetGraphCreated.ExecuteIfBound(PhysicsAssetGraph)
38 Возвращает PhysicsAssetGraph
```

<a id="sym-1076825"></a>

## FPhysicsAssetGraphSummoner::FPhysicsAssetGraphSummoner

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSummoner.h, строка 15 · prototype

```
FPhysicsAssetGraphSummoner::FPhysicsAssetGraphSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp,UPhysicsAsset * InPhysicsAsset,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,FOnPhysicsAssetGraphCreated InOnPhysicsAssetGraphCreated,FOnGraphObjectsSelected InOnGraphObjectsSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076822)

<a id="sym-1076826"></a>

## FPhysicsAssetGraphSummoner::CreateTabBody

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FPhysicsAssetGraphSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076824)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1076827"></a>

## FPhysicsAssetGraphSummoner::CreateTabToolTipWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/PhysicsAssetGraphSummoner.h, строка 19 · prototype

```
TSharedPtr<SToolTip> FPhysicsAssetGraphSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076823)

<a id="sym-1076828"></a>

## SBoneNode::Construct

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SBoneNode.cpp, строка 15 · function

```
void SBoneNode::Construct(const FArguments & InArgs,UPhysicsAssetGraphNode_Bone * InNode)
```

AST · строки 15–19

```
17 Вызывает SPhysicsAssetGraphNode::Construct(SPhysicsAssetGraphNode::FArguments(), InNode)
18 Вызывает UpdateGraphNode()
```

<a id="sym-1076829"></a>

## SBoneNode::SLATE_BEGIN_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SBoneNode.h, строка 10 · function

```
SBoneNode::SLATE_BEGIN_ARGS(SBoneNode)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1076830"></a>

## SBoneNode::SLATE_END_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SBoneNode.h, строка 12 · prototype

```
SBoneNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1076831"></a>

## SConstraintNode::Construct

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SConstraintNode.cpp, строка 7 · function

```
void SConstraintNode::Construct(const FArguments & InArgs,UPhysicsAssetGraphNode_Constraint * InNode)
```

AST · строки 7–12

```
9 Вызывает SPhysicsAssetGraphNode::Construct(SPhysicsAssetGraphNode::FArguments(), InNode)
11 Вызывает UpdateGraphNode()
```

<a id="sym-1076832"></a>

## SConstraintNode::SLATE_BEGIN_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SConstraintNode.h, строка 11 · function

```
SConstraintNode::SLATE_BEGIN_ARGS(SConstraintNode)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1076833"></a>

## SConstraintNode::SLATE_END_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SConstraintNode.h, строка 13 · prototype

```
SConstraintNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1076834"></a>

## SPhysicsAssetGraph::~SPhysicsAssetGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 31 · function

```
SPhysicsAssetGraph::~SPhysicsAssetGraph()
```

AST · строки 31–40

```
33 Если (!GExitPurge)
35   Если ( ensure(GraphObj) )
37     Вызывает GraphObj->RemoveFromRoot()
```

<a id="sym-1076835"></a>

## SPhysicsAssetGraph::Construct

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 42 · function

```
void SPhysicsAssetGraph::Construct(const FArguments & InArgs,const TSharedRef<FPhysicsAssetEditor> & InPhysicsAssetEditor,UPhysicsAsset * InPhysicsAsset,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,FOnGraphObjectsSelected InOnGraphObjectsSelected)
```

AST · строки 42–89

```
44 Записывает в bSelecting значение false
45 Записывает в bZoomToFit значение false
46 Записывает в OnGraphObjectsSelected значение InOnGraphObjectsSelected
49 Вызывает RegisterActions()
52 Записывает в GraphObj значение NewObject<UPhysicsAssetGraph>()
53 Записывает в GraphObj->Schema значение UPhysicsAssetGraphSchema::StaticClass()
54 Вызывает GraphObj->AddToRoot()
55 Вызывает GraphObj->Initialize(InPhysicsAssetEditor, InPhysicsAsset, InEditableSkeleton)
56 Вызывает GraphObj->RebuildGraph()
58 Объявляет — FGraphAppearanceInfo AppearanceInfo;
59 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_Physics", "PHYSICS")
61 Объявляет — SGraphEditor::FGraphEditorEvents GraphEvents;
62 Записывает в GraphEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &SPhysicsAssetGraph::OnCreateGraphActionMenu)
63 Записывает в GraphEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SPhysicsAssetGraph::HandleSelectionChanged)
64 Записывает в GraphEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SPhysicsAssetGraph::HandleNodeDoubleClicked)
67 Записывает в GraphEditor значение SNew(SGraphEditor) .GraphToEdit(GraphObj) .GraphEvents(GraphEvents) .Appearance(AppearanceInfo) .ShowGraphStateOverlay(false) .AllowConnectionSlicing(false)
74 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
76 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ GraphEditor.ToSharedRef() ] ]
86 Записывает в BlockSelectionBroadcastCounter значение 2
88 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1076836"></a>

## SPhysicsAssetGraph::OnCreateGraphActionMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 91 · function

```
FActionMenuContent SPhysicsAssetGraph::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 91–105

```
93 Если (InDraggedPins.Num() > 0 && InDraggedPins[0]->Direction == EGPD_Output)
95   Если (UPhysicsAssetGraphNode_Bone* BodyNode = Cast<UPhysicsAssetGraphNode_Bone>(InDraggedPins[0]->GetOwningNode()))
97     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
98     Объявляет — TSharedPtr<ISkeletonTree> SkeletonTree = GraphObj->GetPhysicsAssetEditor()->BuildMenuWidgetNewConstraintForBody(MenuBuilder, BodyNode->BodyIndex, InOnMenuClosed);
99     Возвращает FActionMenuContent(MenuBuilder.MakeWidget(), SkeletonTree->GetSearchWidget())
103 Вызывает InOnMenuClosed.ExecuteIfBound()
104 Возвращает FActionMenuContent()
```

<a id="sym-1076837"></a>

## SPhysicsAssetGraph::HandleNodeDoubleClicked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 107 · function

```
void SPhysicsAssetGraph::HandleNodeDoubleClicked(UEdGraphNode * InNode)
```

AST · строки 107–122

```
109 Если (UPhysicsAssetGraphNode_Bone* PhysicsAssetGraphNode_Bone = Cast<UPhysicsAssetGraphNode_Bone>(InNode))
111   Объявляет — TArray<USkeletalBodySetup*> Bodies;
112   Вызывает Bodies.Add(PhysicsAssetGraphNode_Bone->BodySetup)
113   Объявляет — TArray<UPhysicsConstraintTemplate*> Constraints;
114   Вызывает GraphObj->SelectObjects(Bodies, Constraints)
116   Вызывает GraphObj->GetPhysicsAssetEditor()->GetSkeletonTree()->SelectItemsBy([PhysicsAssetGraphNode_Bone](const TSharedRef<ISkeletonTreeItem>& InItem, bool& bInOutExpand) { bool bMatches = bInOutExpand = PhysicsAssetGraphNode_Bone->BodySetup == InItem->GetObject(); return bMatches; })
```

<a id="sym-1076838"></a>

## SPhysicsAssetGraph::HandleNodeDoubleClicked::__anon192dd3db0102

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 117 · function

```
SPhysicsAssetGraph::HandleNodeDoubleClicked::__anon192dd3db0102(const TSharedRef<ISkeletonTreeItem>& InItem, bool& bInOutExpand)
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [PhysicsAssetGraphNode_Bone]
118 Объявляет — bool bMatches = bInOutExpand = PhysicsAssetGraphNode_Bone->BodySetup == InItem->GetObject();
119 Возвращает bMatches
```

<a id="sym-1076839"></a>

## SPhysicsAssetGraph::OnSearchBarTextChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 124 · function

```
void SPhysicsAssetGraph::OnSearchBarTextChanged(const FText & NewText)
```

AST · строки 124–127

```
125 Пустое тело функции.
```

<a id="sym-1076840"></a>

## SPhysicsAssetGraph::RegisterActions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 129 · function

```
void SPhysicsAssetGraph::RegisterActions()
```

AST · строки 129–132

```
130 Пустое тело функции.
```

<a id="sym-1076841"></a>

## SPhysicsAssetGraph::SelectObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 134 · function

```
void SPhysicsAssetGraph::SelectObjects(const TArray<USkeletalBodySetup * > & InBodies,const TArray<UPhysicsConstraintTemplate * > & InConstraints)
```

AST · строки 134–144

```
136 Если (!bSelecting)
138   Объявляет — TGuardValue<bool> GuardValue(bSelecting, true);
140   Вызывает GraphObj->SelectObjects(InBodies, InConstraints)
142   Записывает в BlockSelectionBroadcastCounter значение 2
```

<a id="sym-1076842"></a>

## SPhysicsAssetGraph::HandleSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 146 · function

```
void SPhysicsAssetGraph::HandleSelectionChanged(const FGraphPanelSelectionSet & SelectionSet)
```

AST · строки 146–173

```
148 Если (!bSelecting && BlockSelectionBroadcastCounter <= 0)
150   Объявляет — TGuardValue<bool> GuardValue(bSelecting, true);
152   Объявляет — TArray<UObject*> Objects;
153   Вызывает Algo::TransformIf(SelectionSet, Objects, [](const FFieldVariant& InItem) { return InItem && (InItem.IsA<UPhysicsAssetGraphNode_Bone>() || InItem.IsA<UPhysicsAssetGraphNode_Constraint>()); }, [](const FFieldVariant& InItem) -> UObject* { if (UPhysicsAssetGraphNode_Bone* BoneNode = InItem.Get<UPhysicsAssetGraphNode_Bone>()) { return BoneNode->BodySetup; } else if (UPhysicsAssetGraphNode_Constraint* ConstraintNode = InItem.Get<UPhysicsAssetGraphNode_Constraint>()) { return ConstraintNode->Constraint; } return nullptr; })
171   Вызывает OnGraphObjectsSelected.ExecuteIfBound(TArrayView<UObject*>(Objects))
```

<a id="sym-1076843"></a>

## SPhysicsAssetGraph::HandleSelectionChanged::__anon192dd3db0202

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 155 · function

```
SPhysicsAssetGraph::HandleSelectionChanged::__anon192dd3db0202(const FFieldVariant& InItem)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает InItem && (InItem.IsA<UPhysicsAssetGraphNode_Bone>() || InItem.IsA<UPhysicsAssetGraphNode_Constraint>())
```

<a id="sym-1076844"></a>

## SPhysicsAssetGraph::HandleSelectionChanged::__anon192dd3db0302

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 159 · function

```
UObject * SPhysicsAssetGraph::HandleSelectionChanged::__anon192dd3db0302(const FFieldVariant& InItem)
```

Лямбда AST · строки 159–170

```
158 Захват лямбды — []
160 Если (UPhysicsAssetGraphNode_Bone* BoneNode = InItem.Get<UPhysicsAssetGraphNode_Bone>())
162   Возвращает BoneNode->BodySetup
164 Иначе
164   Если (UPhysicsAssetGraphNode_Constraint* ConstraintNode = InItem.Get<UPhysicsAssetGraphNode_Constraint>())
166     Возвращает ConstraintNode->Constraint
169 Возвращает nullptr
```

<a id="sym-1076845"></a>

## SPhysicsAssetGraph::Tick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 175 · function

```
void SPhysicsAssetGraph::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 175–185

```
177 Если (GraphObj->NeedsRefreshLayout())
179   Вызывает GraphObj->GetPhysicsAssetGraphSchema()->LayoutNodes(GraphObj, GraphObj->GetPhysicsAsset())
180   Вызывает GraphEditor->ZoomToFit(false)
181   Вызывает GraphObj->RequestRefreshLayout(false)
184 Операция — BlockSelectionBroadcastCounter--
```

<a id="sym-1076846"></a>

## SPhysicsAssetGraph::PostUndo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 187 · function

```
void SPhysicsAssetGraph::PostUndo(bool bSuccess)
```

Передаёт управление GraphObj->RebuildGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает GraphObj->RebuildGraph()
```

<a id="sym-1076847"></a>

## SPhysicsAssetGraph::PostRedo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.cpp, строка 192 · function

```
void SPhysicsAssetGraph::PostRedo(bool bSuccess)
```

Передаёт управление GraphObj->RebuildGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает GraphObj->RebuildGraph()
```

<a id="sym-1076848"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPhysicsAssetGraphCreated,const TSharedRef<SPhysicsAssetGraph> &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPhysicsAssetGraphCreated,const TSharedRef<SPhysicsAssetGraph> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1076849"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGraphObjectsSelected,const TArrayView<UObject * > &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGraphObjectsSelected,const TArrayView<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1076850"></a>

## SPhysicsAssetGraph::SLATE_BEGIN_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 29 · function

```
SPhysicsAssetGraph::SLATE_BEGIN_ARGS(SPhysicsAssetGraph)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1076851"></a>

## SPhysicsAssetGraph::~SPhysicsAssetGraph

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 33 · prototype

```
SLATE_END_ARGS () SPhysicsAssetGraph::~SPhysicsAssetGraph()
```

Реализация для этой записи пока не установлена.

<a id="sym-1076852"></a>

## SPhysicsAssetGraph::Tick

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 36 · prototype

```
void SPhysicsAssetGraph::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076845)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1076853"></a>

## SPhysicsAssetGraph::PostUndo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 39 · prototype

```
void SPhysicsAssetGraph::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076846)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1076854"></a>

## SPhysicsAssetGraph::PostRedo

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 40 · prototype

```
void SPhysicsAssetGraph::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076847)

<a id="sym-1076855"></a>

## SPhysicsAssetGraph::Construct

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 43 · prototype

```
void SPhysicsAssetGraph::Construct(const FArguments & InArgs,const TSharedRef<FPhysicsAssetEditor> & InPhysicsAssetEditor,UPhysicsAsset * InPhysicsAsset,const TSharedRef<IEditableSkeleton> & InEditableSkeleton,FOnGraphObjectsSelected InOnGraphObjectSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076835)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1076856"></a>

## SPhysicsAssetGraph::SelectObjects

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 46 · prototype

```
void SPhysicsAssetGraph::SelectObjects(const TArray<USkeletalBodySetup * > & InBodies,const TArray<UPhysicsConstraintTemplate * > & InConstraints)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076841)

Комментарий исходника

```
Set the selected bodies/constraints
```

<a id="sym-1076857"></a>

## SPhysicsAssetGraph::OnCreateGraphActionMenu

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 51 · prototype

```
FActionMenuContent SPhysicsAssetGraph::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076836)

Комментарий исходника

```
Called to create context menu when right-clicking on graph
```

<a id="sym-1076858"></a>

## SPhysicsAssetGraph::OnSearchBarTextChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 54 · prototype

```
void SPhysicsAssetGraph::OnSearchBarTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076839)

Комментарий исходника

```
Called when the path is being edited
```

<a id="sym-1076859"></a>

## SPhysicsAssetGraph::OnSearchBarTextCommitted

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 57 · prototype

```
void SPhysicsAssetGraph::OnSearchBarTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

Комментарий исходника

```
Sets the new path for the viewer
```

<a id="sym-1076860"></a>

## SPhysicsAssetGraph::RegisterActions

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 59 · prototype

```
void SPhysicsAssetGraph::RegisterActions()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076840)

<a id="sym-1076861"></a>

## SPhysicsAssetGraph::HandleSelectionChanged

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 61 · prototype

```
void SPhysicsAssetGraph::HandleSelectionChanged(const FGraphPanelSelectionSet & SelectionSet)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076842)

<a id="sym-1076862"></a>

## SPhysicsAssetGraph::HandleNodeDoubleClicked

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraph.h, строка 63 · prototype

```
void SPhysicsAssetGraph::HandleNodeDoubleClicked(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076837)

<a id="sym-1076863"></a>

## SPhysicsAssetGraphNodeOutputPin::SLATE_BEGIN_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 40 · function

```
SPhysicsAssetGraphNodeOutputPin::SLATE_BEGIN_ARGS(SPhysicsAssetGraphNodeOutputPin)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1076864"></a>

## SPhysicsAssetGraphNodeOutputPin::SLATE_END_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 41 · function

```
SPhysicsAssetGraphNodeOutputPin::SLATE_END_ARGS()
```

Границы Ctags · строки 41–67

```
45 Вызывает this->SetCursor(EMouseCursor::Default)
47 Записывает в bShowLabel значение false
49 Записывает в GraphPinObj значение InPin
50 Вызывает check(GraphPinObj != NULL)
52 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
53 Вызывает check(Schema)
56 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("NoBorder")) .BorderBackgroundColor(this, &SPhysicsAssetGraphNodeOutputPin::GetPinColor) .OnMouseButtonDown(this, &SPhysicsAssetGraphNodeOutputPin::OnPinMouseDown) .Cursor(this, &SPhysicsAssetGraphNodeOutputPin::GetPinCursor) .Content() [ SNew(SImage) .Image(this, &SPhysicsAssetGraphNodeOutputPin::GetPinImage) ] )
```

<a id="sym-1076865"></a>

## SPhysicsAssetGraphNodeOutputPin::GetDefaultValueWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 71 · function

```
TSharedRef<SWidget> SPhysicsAssetGraphNodeOutputPin::GetDefaultValueWidget()
```

Возвращает результат SNew с аргументами SSpacer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает SNew(SSpacer)
```

<a id="sym-1076866"></a>

## SPhysicsAssetGraphNodeOutputPin::GetPinImage

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 76 · function

```
const FSlateBrush * SPhysicsAssetGraphNodeOutputPin::GetPinImage() const
```

AST · строки 76–81

```
78 Возвращает (IsHovered()) ? FAppStyle::GetBrush(TEXT("PhysicsAssetEditor.Graph.Pin.BackgroundHovered")) : FAppStyle::GetBrush(TEXT("PhysicsAssetEditor.Graph.Pin.Background"))
```

<a id="sym-1076867"></a>

## SPhysicsAssetGraphNode::Construct

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 84 · function

```
void SPhysicsAssetGraphNode::Construct(const FArguments & InArgs,class UPhysicsAssetGraphNode * InNode)
```

AST · строки 84–95

```
86 Записывает в GraphNode значение InNode
87 Вызывает SetCursor(EMouseCursor::CardinalCross)
89 Если (!ContentWidget.IsValid())
91   Записывает в ContentWidget значение SNullWidget::NullWidget
94 Вызывает UpdateGraphNode()
```

<a id="sym-1076868"></a>

## SPhysicsAssetGraphNode::UpdateGraphNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 97 · function

```
void SPhysicsAssetGraphNode::UpdateGraphNode()
```

AST · строки 97–156

```
99 Вызывает InputPins.Empty()
100 Вызывает OutputPins.Empty()
102 Вызывает RightNodeBox.Reset()
103 Вызывает LeftNodeBox.Reset()
105 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("PhysicsAssetEditor.Graph.NodeBody") ) .BorderBackgroundColor(this, &SPhysicsAssetGraphNode::GetNodeColor) .Padding(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PhysicsAssetEditor.Graph.TextStyle") .Text(this, &SPhysicsAssetGraphNode::GetNodeTitle) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SubNodeContent, SVerticalBox) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(RightNodeBox, SVerticalBox) ] ] ]
155 Вызывает CreatePinWidgets()
```

<a id="sym-1076869"></a>

## SPhysicsAssetGraphNode::GetShadowBrush

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 158 · function

```
const FSlateBrush * SPhysicsAssetGraphNode::GetShadowBrush(bool bSelected) const
```

AST · строки 158–161

```
160 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("PhysicsAssetEditor.Graph.Node.ShadowSelected")) : FAppStyle::GetBrush(TEXT("PhysicsAssetEditor.Graph.Node.Shadow"))
```

<a id="sym-1076870"></a>

## SPhysicsAssetGraphNode::CreatePinWidgets

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 163 · function

```
void SPhysicsAssetGraphNode::CreatePinWidgets()
```

AST · строки 163–178

```
165 Объявляет — UPhysicsAssetGraphNode* PhysicsAssetGraphNode = CastChecked<UPhysicsAssetGraphNode>(GraphNode);
167 Объявляет — UEdGraphPin& InputPin = PhysicsAssetGraphNode->GetInputPin();
168 Если (!InputPin.bHidden)
170   Вызывает this->AddPin(SNew(SPhysicsAssetGraphNodeOutputPin, &InputPin))
173 Объявляет — UEdGraphPin& OutputPin = PhysicsAssetGraphNode->GetOutputPin();
174 Если (!OutputPin.bHidden)
176   Вызывает this->AddPin(SNew(SPhysicsAssetGraphNodeOutputPin, &OutputPin))
```

<a id="sym-1076871"></a>

## SPhysicsAssetGraphNode::AddPin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 180 · function

```
void SPhysicsAssetGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 180–205

```
182 Вызывает PinToAdd->SetOwner(SharedThis(this))
184 Если (PinToAdd->GetDirection() == EGPD_Input)
186   Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ PinToAdd ]
194 Иначе
196   Операция — RightNodeBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoHeight() [ PinToAdd ]
204 Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1076872"></a>

## SPhysicsAssetGraphNode::AddSubWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 207 · function

```
void SPhysicsAssetGraphNode::AddSubWidget(const TSharedRef<SWidget> & InWidget)
```

AST · строки 207–215

```
209 Операция — SubNodeContent->AddSlot() .AutoHeight() .HAlign(HAlign_Left) [ InWidget ]
```

<a id="sym-1076873"></a>

## SPhysicsAssetGraphNode::GetNodeColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 217 · function

```
FSlateColor SPhysicsAssetGraphNode::GetNodeColor() const
```

AST · строки 217–220

```
219 Возвращает FSlateColor(GraphNode->GetNodeTitleColor())
```

<a id="sym-1076874"></a>

## SPhysicsAssetGraphNode::GetNodeTitle

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.cpp, строка 222 · function

```
FText SPhysicsAssetGraphNode::GetNodeTitle() const
```

Возвращает результат GraphNode->GetNodeTitle с аргументами ENodeTitleType::FullTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)
```

<a id="sym-1076875"></a>

## SPhysicsAssetGraphNode::SLATE_BEGIN_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 19 · function

```
SPhysicsAssetGraphNode::SLATE_BEGIN_ARGS(SPhysicsAssetGraphNode)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1076876"></a>

## SPhysicsAssetGraphNode::SLATE_END_ARGS

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 21 · prototype

```
SPhysicsAssetGraphNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1076877"></a>

## SPhysicsAssetGraphNode::AddSubWidget

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 26 · prototype

```
void SPhysicsAssetGraphNode::AddSubWidget(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076872)

<a id="sym-1076878"></a>

## SPhysicsAssetGraphNode::CreatePinWidgets

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 30 · prototype

```
void SPhysicsAssetGraphNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076870)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1076879"></a>

## SPhysicsAssetGraphNode::AddPin

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 31 · prototype

```
void SPhysicsAssetGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076871)

<a id="sym-1076880"></a>

## SPhysicsAssetGraphNode::UpdateGraphNode

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 32 · prototype

```
void SPhysicsAssetGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076868)

<a id="sym-1076881"></a>

## SPhysicsAssetGraphNode::GetShadowBrush

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 33 · prototype

```
const FSlateBrush * SPhysicsAssetGraphNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076869)

<a id="sym-1076882"></a>

## SPhysicsAssetGraphNode::GetNodeColor

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 35 · prototype

```
FSlateColor SPhysicsAssetGraphNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076873)

<a id="sym-1076883"></a>

## SPhysicsAssetGraphNode::GetNodeTitle

Source/Editor/PhysicsAssetEditor/Private/PhysicsAssetGraph/SPhysicsAssetGraphNode.h, строка 36 · prototype

```
FText SPhysicsAssetGraphNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076874)

<a id="sym-1076884"></a>

## FSkeletonTreePhysicsBodyItem::FSkeletonTreePhysicsBodyItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 11 · function

```
FSkeletonTreePhysicsBodyItem::FSkeletonTreePhysicsBodyItem(USkeletalBodySetup * InBodySetup,int32 InBodySetupIndex,const FName & InBoneName,bool bInHasBodySetup,bool bInHasShapes,class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 11–19

```
12 Инициализирует — : FSkeletonTreePhysicsItem(InPhysicsAsset, InSkeletonTree) , BodySetup(InBodySetup) , BodySetupIndex(InBodySetupIndex) , bHasBodySetup(bInHasBodySetup) , bHasShapes(bInHasShapes)
18 Записывает в DisplayName значение InBoneName
```

<a id="sym-1076885"></a>

## FSkeletonTreePhysicsBodyItem::GetObject

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 21 · function

```
UObject * FSkeletonTreePhysicsBodyItem::GetObject() const
```

AST · строки 21–24

```
23 Возвращает BodySetup
```

<a id="sym-1076886"></a>

## FSkeletonTreePhysicsBodyItem::OnToggleItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 26 · function

```
void FSkeletonTreePhysicsBodyItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

AST · строки 26–32

```
28 Если (FPhysicsAssetRenderSettings* RenderSettings = GetRenderSettings())
30   Вызывает RenderSettings->ToggleShowBody(BodySetupIndex)
```

<a id="sym-1076887"></a>

## FSkeletonTreePhysicsBodyItem::IsItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 34 · function

```
ECheckBoxState FSkeletonTreePhysicsBodyItem::IsItemDisplayed() const
```

AST · строки 34–42

```
36 Если (FPhysicsAssetRenderSettings* RenderSettings = GetRenderSettings())
38   Возвращает RenderSettings->IsBodyHidden(BodySetupIndex) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
41 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1076888"></a>

## FSkeletonTreePhysicsBodyItem::GetBrush

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 44 · function

```
const FSlateBrush * FSkeletonTreePhysicsBodyItem::GetBrush() const
```

AST · строки 44–76

```
46 Если (BodySetup)
48   Если (BodySetup->AggGeom.GetElementCount() > 1)
50     Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Kinematic)
52       Возвращает FAppStyle::GetBrush("PhysicsAssetEditor.Tree.BodyMultipleKinematic")
54     Иначе
54       Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated)
56         Возвращает FAppStyle::GetBrush("PhysicsAssetEditor.Tree.BodyMultipleSimulated")
59     Вызывает check(BodySetup->PhysicsType == EPhysicsType::PhysType_Default)
60     Возвращает FAppStyle::GetBrush("PhysicsAssetEditor.Tree.BodyMultipleDefault")
63   Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Kinematic)
65     Возвращает FAppStyle::GetBrush("PhysicsAssetEditor.Tree.BodySingleKinematic")
67   Иначе
67     Если (BodySetup->PhysicsType == EPhysicsType::PhysType_Simulated)
69       Возвращает FAppStyle::GetBrush("PhysicsAssetEditor.Tree.BodySingleSimulated")
72   Вызывает check(BodySetup->PhysicsType == EPhysicsType::PhysType_Default)
75 Возвращает FAppStyle::GetBrush("PhysicsAssetEditor.Tree.BodySingleDefault")
```

<a id="sym-1076889"></a>

## FSkeletonTreePhysicsBodyItem::GetTextColor

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 78 · function

```
FSlateColor FSkeletonTreePhysicsBodyItem::GetTextColor() const
```

AST · строки 78–97

```
80 Объявляет — FLinearColor Color(1.0f, 1.0f, 1.0f);
82 Объявляет — const bool bInCurrentProfile = BodySetup->GetCurrentPhysicalAnimationProfileName() == NAME_None || BodySetup->FindPhysicalAnimationProfile(BodySetup->GetCurrentPhysicalAnimationProfileName()) != nullptr;
84 Если (FilterResult == ESkeletonTreeFilterResult::ShownDescendant)
86   Записывает в Color значение FLinearColor::Gray * 0.5f
89 Если (bInCurrentProfile)
91   Возвращает FSlateColor(Color)
93 Иначе
95   Возвращает FSlateColor(Color.Desaturate(0.5f))
```

<a id="sym-1076890"></a>

## FSkeletonTreePhysicsBodyItem::GetNameColumnToolTip

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.cpp, строка 99 · function

```
FText FSkeletonTreePhysicsBodyItem::GetNameColumnToolTip() const
```

AST · строки 99–102

```
101 Возвращает FText::Format(LOCTEXT("BodyTooltip", "Aggregate physics body for bone '{0}'. Bodies can consist of multiple shapes."), FText::FromName(GetRowItemName()))
```

<a id="sym-1076891"></a>

## FSkeletonTreePhysicsBodyItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 12 · prototype

```
FSkeletonTreePhysicsBodyItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsBodyItem,FSkeletonTreePhysicsItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1076892"></a>

## FSkeletonTreePhysicsBodyItem::GetObject

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 16 · prototype

```
UObject * FSkeletonTreePhysicsBodyItem::GetObject() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076885)

<a id="sym-1076893"></a>

## FSkeletonTreePhysicsBodyItem::GetBodySetupIndex

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 19 · function

```
int32 FSkeletonTreePhysicsBodyItem::GetBodySetupIndex() const
```

AST · строки 19–19

```
19 Возвращает BodySetupIndex
```

<a id="sym-1076894"></a>

## FSkeletonTreePhysicsBodyItem::OnToggleItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 22 · prototype

```
void FSkeletonTreePhysicsBodyItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076886)

Комментарий исходника

```
UI Callbacks
```

<a id="sym-1076895"></a>

## FSkeletonTreePhysicsBodyItem::IsItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 23 · prototype

```
ECheckBoxState FSkeletonTreePhysicsBodyItem::IsItemDisplayed() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076887)

<a id="sym-1076896"></a>

## FSkeletonTreePhysicsBodyItem::GetBrush

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 27 · prototype

```
const FSlateBrush * FSkeletonTreePhysicsBodyItem::GetBrush() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076888)

Комментарий исходника

```
Gets the icon to display for this body
```

<a id="sym-1076897"></a>

## FSkeletonTreePhysicsBodyItem::GetTextColor

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 30 · prototype

```
FSlateColor FSkeletonTreePhysicsBodyItem::GetTextColor() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076889)

Комментарий исходника

```
Gets the color to display the item's text
```

<a id="sym-1076898"></a>

## FSkeletonTreePhysicsBodyItem::GetNameColumnToolTip

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsBodyItem.h, строка 33 · prototype

```
FText FSkeletonTreePhysicsBodyItem::GetNameColumnToolTip() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076890)

Комментарий исходника

```
Gets the tool tip to display on hovering over the item's name
```

<a id="sym-1076899"></a>

## FSkeletonTreePhysicsConstraintItem::FSkeletonTreePhysicsConstraintItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 10 · function

```
FSkeletonTreePhysicsConstraintItem::FSkeletonTreePhysicsConstraintItem(UPhysicsConstraintTemplate * const InConstraint,const int32 InConstraintIndex,const FName & InBoneName,const bool bInIsConstraintOnParentBody,const bool bInIsCrossConstraint,class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 10–20

```
11 Инициализирует — : FSkeletonTreePhysicsItem(InPhysicsAsset, InSkeletonTree) , Constraint(InConstraint) , ConstraintIndex(InConstraintIndex) , bIsConstraintOnParentBody(bInIsConstraintOnParentBody) , bIsCrossConstraint(bInIsCrossConstraint)
17 Объявляет — const FConstraintInstance& ConstraintInstance = Constraint->DefaultInstance;
18 Объявляет — FText Label = FText::Format(LOCTEXT("ConstraintNameFormat", "[ {0} -> {1} ] Constraint"), FText::FromName(ConstraintInstance.ConstraintBone2), FText::FromName(ConstraintInstance.ConstraintBone1));
19 Записывает в DisplayName значение *Label.ToString()
```

<a id="sym-1076900"></a>

## FSkeletonTreePhysicsConstraintItem::FSkeletonTreePhysicsConstraintItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 22 · function

```
FSkeletonTreePhysicsConstraintItem::FSkeletonTreePhysicsConstraintItem(UPhysicsConstraintTemplate * InConstraint,int32 InConstraintIndex,const FName & InBoneName,bool bInIsConstraintOnParentBody,class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 22–24

```
23 Инициализирует — : FSkeletonTreePhysicsConstraintItem(InConstraint, InConstraintIndex, InBoneName, bInIsConstraintOnParentBody, false, InPhysicsAsset, InSkeletonTree)
24 Пустое тело функции.
```

<a id="sym-1076901"></a>

## FSkeletonTreePhysicsConstraintItem::GetObject

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 26 · function

```
UObject * FSkeletonTreePhysicsConstraintItem::GetObject() const
```

AST · строки 26–29

```
28 Возвращает Constraint
```

<a id="sym-1076902"></a>

## FSkeletonTreePhysicsConstraintItem::OnToggleItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 31 · function

```
void FSkeletonTreePhysicsConstraintItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

AST · строки 31–37

```
33 Если (FPhysicsAssetRenderSettings* RenderSettings = GetRenderSettings())
35   Вызывает RenderSettings->ToggleShowConstraint(ConstraintIndex)
```

<a id="sym-1076903"></a>

## FSkeletonTreePhysicsConstraintItem::IsItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 39 · function

```
ECheckBoxState FSkeletonTreePhysicsConstraintItem::IsItemDisplayed() const
```

AST · строки 39–47

```
41 Если (FPhysicsAssetRenderSettings* RenderSettings = GetRenderSettings())
43   Возвращает RenderSettings->IsConstraintHidden(ConstraintIndex) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
46 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1076904"></a>

## FSkeletonTreePhysicsConstraintItem::GetBrush

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 49 · function

```
const FSlateBrush * FSkeletonTreePhysicsConstraintItem::GetBrush() const
```

AST · строки 49–52

```
51 Возвращает (bIsCrossConstraint) ? FAppStyle::GetBrush("PhysicsAssetEditor.Tree.CrossConstraint") : FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Constraint")
```

<a id="sym-1076905"></a>

## FSkeletonTreePhysicsConstraintItem::GetTextColor

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 54 · function

```
FSlateColor FSkeletonTreePhysicsConstraintItem::GetTextColor() const
```

AST · строки 54–66

```
56 Объявляет — const FLinearColor Color(1.0f, 1.0f, 1.0f);
57 Объявляет — const bool bInCurrentProfile = Constraint->GetCurrentConstraintProfileName() == NAME_None || Constraint->ContainsConstraintProfile(Constraint->GetCurrentConstraintProfileName());
58 Если (bInCurrentProfile)
60   Возвращает FSlateColor(Color)
62 Иначе
64   Возвращает FSlateColor(Color.Desaturate(0.5f))
```

<a id="sym-1076906"></a>

## FSkeletonTreePhysicsConstraintItem::GetNameColumnToolTip

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.cpp, строка 68 · function

```
FText FSkeletonTreePhysicsConstraintItem::GetNameColumnToolTip() const
```

AST · строки 68–77

```
70 Если (Constraint)
72   Объявляет — const FConstraintInstance& ConstraintInstance = Constraint->DefaultInstance;
73   Возвращает FText::Format(LOCTEXT("ConstraintTooltip", "Constraint linking child body [{0}] to parent body [{1}]"), FText::FromName(ConstraintInstance.ConstraintBone1), FText::FromName(ConstraintInstance.ConstraintBone2))
76 Возвращает FText::GetEmpty()
```

<a id="sym-1076907"></a>

## FSkeletonTreePhysicsConstraintItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 14 · prototype

```
FSkeletonTreePhysicsConstraintItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsConstraintItem,FSkeletonTreePhysicsItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1076908"></a>

## FSkeletonTreePhysicsConstraintItem::FSkeletonTreePhysicsConstraintItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 17 · prototype

```
FSkeletonTreePhysicsConstraintItem::FSkeletonTreePhysicsConstraintItem(UPhysicsConstraintTemplate * InConstraint,int32 InConstraintIndex,const FName & InBoneName,bool bInIsConstraintOnParentBody,class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076900)

<a id="sym-1076909"></a>

## FSkeletonTreePhysicsConstraintItem::GetObject

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 20 · prototype

```
UObject * FSkeletonTreePhysicsConstraintItem::GetObject() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076901)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1076910"></a>

## FSkeletonTreePhysicsConstraintItem::GetConstraintIndex

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 23 · function

```
int32 FSkeletonTreePhysicsConstraintItem::GetConstraintIndex() const
```

AST · строки 23–23

```
23 Возвращает ConstraintIndex
```

<a id="sym-1076911"></a>

## FSkeletonTreePhysicsConstraintItem::IsConstraintOnParentBody

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 26 · function

```
bool FSkeletonTreePhysicsConstraintItem::IsConstraintOnParentBody() const
```

AST · строки 26–26

```
26 Возвращает bIsConstraintOnParentBody
```

<a id="sym-1076912"></a>

## FSkeletonTreePhysicsConstraintItem::IsCrossConstraint

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 29 · function

```
bool FSkeletonTreePhysicsConstraintItem::IsCrossConstraint() const
```

AST · строки 29–29

```
29 Возвращает bIsCrossConstraint
```

<a id="sym-1076913"></a>

## FSkeletonTreePhysicsConstraintItem::OnToggleItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 32 · prototype

```
void FSkeletonTreePhysicsConstraintItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076902)

Комментарий исходника

```
UI Callbacks
```

<a id="sym-1076914"></a>

## FSkeletonTreePhysicsConstraintItem::IsItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 33 · prototype

```
ECheckBoxState FSkeletonTreePhysicsConstraintItem::IsItemDisplayed() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076903)

<a id="sym-1076915"></a>

## FSkeletonTreePhysicsConstraintItem::GetBrush

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 37 · prototype

```
const FSlateBrush * FSkeletonTreePhysicsConstraintItem::GetBrush() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076904)

Комментарий исходника

```
Gets the icon to display for this body
```

<a id="sym-1076916"></a>

## FSkeletonTreePhysicsConstraintItem::GetTextColor

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 40 · prototype

```
FSlateColor FSkeletonTreePhysicsConstraintItem::GetTextColor() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076905)

Комментарий исходника

```
Gets the color to display the item's text
```

<a id="sym-1076917"></a>

## FSkeletonTreePhysicsConstraintItem::GetNameColumnToolTip

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsConstraintItem.h, строка 43 · prototype

```
FText FSkeletonTreePhysicsConstraintItem::GetNameColumnToolTip() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076906)

Комментарий исходника

```
Gets the tool tip to display on hovering over the item's name
```

<a id="sym-1076918"></a>

## FSkeletonTreePhysicsItem::FSkeletonTreePhysicsItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.cpp, строка 12 · function

```
FSkeletonTreePhysicsItem::FSkeletonTreePhysicsItem(class UPhysicsAsset * const InPhysicsAsset,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 12–15

```
13 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , PhysicsAssetPathNameHash(UPhysicsAssetRenderUtilities::GetPathNameHash(InPhysicsAsset))
15 Пустое тело функции.
```

<a id="sym-1076919"></a>

## FSkeletonTreePhysicsItem::GenerateWidgetForNameColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.cpp, строка 17 · function

```
void FSkeletonTreePhysicsItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 17–39

```
19 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 1.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GetBrush()) ]
28 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .ColorAndOpacity(this, &FSkeletonTreePhysicsItem::GetTextColor) .Text(FText::FromName(GetRowItemName())) .HighlightText(FilterText) .Font(FAppStyle::GetFontStyle("PhysicsAssetEditor.Tree.Font")) .ToolTipText(GetNameColumnToolTip()) ]
```

<a id="sym-1076920"></a>

## FSkeletonTreePhysicsItem::GenerateWidgetForDataColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.cpp, строка 42 · function

```
TSharedRef<SWidget> FSkeletonTreePhysicsItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 42–66

```
44 Если (DataColumnName == ISkeletonTree::DebugVisualizationOptionsName())
47   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("SkeletonTreePhysicsItemVisibilityCheckBoxToolTip", "Click to toggle visibility of debug draw for this item")) .OnCheckStateChanged(this, &FSkeletonTreePhysicsItem::OnToggleItemDisplayed) .IsChecked(this, &FSkeletonTreePhysicsItem::IsItemDisplayed) .CheckedHoveredImage(FAppStyle::GetBrush("Level.VisibleIcon16x")) .CheckedImage(FAppStyle::GetBrush("Level.VisibleIcon16x")) .CheckedPressedImage(FAppStyle::GetBrush("Level.VisibleIcon16x")) .UncheckedHoveredImage(FAppStyle::GetBrush("Level.NotVisibleIcon16x")) .UncheckedImage(FAppStyle::GetBrush("Level.NotVisibleIcon16x")) .UncheckedPressedImage(FAppStyle::GetBrush("Level.NotVisibleIcon16x")) ]
65 Возвращает SNullWidget::NullWidget
```

<a id="sym-1076921"></a>

## FSkeletonTreePhysicsItem::GetRenderSettings

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.cpp, строка 69 · function

```
FPhysicsAssetRenderSettings * FSkeletonTreePhysicsItem::GetRenderSettings() const
```

Возвращает результат UPhysicsAssetRenderUtilities::GetSettings с аргументами PhysicsAssetPathNameHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает UPhysicsAssetRenderUtilities::GetSettings(PhysicsAssetPathNameHash)
```

<a id="sym-1076922"></a>

## FSkeletonTreePhysicsItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 16 · prototype

```
FSkeletonTreePhysicsItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1076923"></a>

## FSkeletonTreePhysicsItem::GenerateWidgetForNameColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 21 · prototype

```
void FSkeletonTreePhysicsItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076919)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1076924"></a>

## FSkeletonTreePhysicsItem::GenerateWidgetForDataColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 22 · prototype

```
TSharedRef<SWidget> FSkeletonTreePhysicsItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076920)

<a id="sym-1076925"></a>

## FSkeletonTreePhysicsItem::GetRowItemName

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 23 · function

```
FName FSkeletonTreePhysicsItem::GetRowItemName() const
```

AST · строки 23–23

```
23 Возвращает DisplayName
```

<a id="sym-1076926"></a>

## FSkeletonTreePhysicsItem::OnToggleItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 26 · prototype

```
void FSkeletonTreePhysicsItem::OnToggleItemDisplayed(ECheckBoxState InCheckboxState)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076927"></a>

## FSkeletonTreePhysicsItem::IsItemDisplayed

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 27 · prototype

```
ECheckBoxState FSkeletonTreePhysicsItem::IsItemDisplayed() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076928"></a>

## FSkeletonTreePhysicsItem::GetBrush

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 31 · prototype

```
const FSlateBrush * FSkeletonTreePhysicsItem::GetBrush() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076929"></a>

## FSkeletonTreePhysicsItem::GetTextColor

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 34 · prototype

```
FSlateColor FSkeletonTreePhysicsItem::GetTextColor() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076930"></a>

## FSkeletonTreePhysicsItem::GetNameColumnToolTip

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 37 · prototype

```
FText FSkeletonTreePhysicsItem::GetNameColumnToolTip() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076931"></a>

## FSkeletonTreePhysicsItem::GetRenderSettings

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsItem.h, строка 41 · prototype

```
struct:FPhysicsAssetRenderSettings * FSkeletonTreePhysicsItem::GetRenderSettings() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076921)

Комментарий исходника

```
Gets the physics asset render settings for this physics item
```

<a id="sym-1076932"></a>

## FSkeletonTreePhysicsShapeItem::FSkeletonTreePhysicsShapeItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 13 · function

```
FSkeletonTreePhysicsShapeItem::FSkeletonTreePhysicsShapeItem(USkeletalBodySetup * InBodySetup,const FName & InBoneName,int32 InBodySetupIndex,EAggCollisionShape::Type InShapeType,int32 InShapeIndex,const TSharedRef<class ISkeletonTree> & InSkeletonTree)
```

AST · строки 13–63

```
14 Инициализирует — : FSkeletonTreeItem(InSkeletonTree) , BodySetup(InBodySetup) , BodySetupIndex(InBodySetupIndex) , ShapeType(InShapeType) , ShapeIndex(InShapeIndex)
20 Выбор ветви — switch (ShapeType)
22   Ветка EAggCollisionShape::Sphere
23     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Sphere")
24     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("SphereLabel", "{0} Sphere {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
25     Выходит из ближайшего цикла или switch — break;
26   Ветка EAggCollisionShape::Box
27     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Box")
28     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("BoxLabel", "{0} Box {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EAggCollisionShape::Sphyl
31     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Sphyl")
32     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("CapsuleLabel", "{0} Capsule {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
33     Выходит из ближайшего цикла или switch — break;
34   Ветка EAggCollisionShape::Convex
35     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Convex")
36     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("ConvexLabel", "{0} Convex {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EAggCollisionShape::TaperedCapsule
39     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.TaperedCapsule")
40     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("TaperedCapsuleLabel", "{0} Tapered Capsule {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EAggCollisionShape::LevelSet
43     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Box")
44     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("LevelSetLabel", "{0} Level Set {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EAggCollisionShape::SkinnedLevelSet
47     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Box")
48     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("SkinnedLevelSetLabel", "{0} Skinned Level Set {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EAggCollisionShape::MLLevelSet
51     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Box")
52     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("MLLevelSetLabel", "{0} ML Level Set {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
53     Выходит из ближайшего цикла или switch — break;
54   Ветка EAggCollisionShape::SkinnedTriangleMesh
55     Записывает в ShapeBrush значение FAppStyle::GetBrush("PhysicsAssetEditor.Tree.Box")
56     Записывает в DefaultLabel значение *FText::Format(LOCTEXT("SkinnedTriangleMeshLabel", "{0} Skinned Triangle Mesh {1}"), FText::FromName(InBoneName), FText::AsNumber(ShapeIndex)).ToString()
57     Выходит из ближайшего цикла или switch — break;
59   Ветка default
60     Вызывает check(false)
61     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1076933"></a>

## FSkeletonTreePhysicsShapeItem::GenerateWidgetForNameColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 65 · function

```
void FSkeletonTreePhysicsShapeItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 65–93

```
67 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.0f, 1.0f)) [ SNew( SImage ) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(ShapeBrush) ]
76 Объявляет — TSharedRef<SInlineEditableTextBlock> InlineWidget = SNew(SInlineEditableTextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(this, &FSkeletonTreePhysicsShapeItem::GetNameAsText) .ToolTipText(this, &FSkeletonTreePhysicsShapeItem::GetNameAsText) .HighlightText(FilterText) .Font(FAppStyle::GetFontStyle("PhysicsAssetEditor.Tree.Font")) .OnTextCommitted(this, &FSkeletonTreePhysicsShapeItem::HandleTextCommitted) .IsSelected(InIsSelected);
85 Вызывает OnRenameRequested.BindSP(&InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
87 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) [ InlineWidget ]
```

<a id="sym-1076934"></a>

## FSkeletonTreePhysicsShapeItem::GenerateWidgetForDataColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 95 · function

```
TSharedRef<SWidget> FSkeletonTreePhysicsShapeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

AST · строки 95–98

```
97 Возвращает SNullWidget::NullWidget
```

<a id="sym-1076935"></a>

## FSkeletonTreePhysicsShapeItem::GetRowItemName

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 100 · function

```
FName FSkeletonTreePhysicsShapeItem::GetRowItemName() const
```

AST · строки 100–104

```
102 Объявляет — FString NameAsString = GetNameAsString();
103 Возвращает *NameAsString
```

<a id="sym-1076936"></a>

## FSkeletonTreePhysicsShapeItem::GetObject

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 106 · function

```
UObject * FSkeletonTreePhysicsShapeItem::GetObject() const
```

AST · строки 106–109

```
108 Возвращает BodySetup
```

<a id="sym-1076937"></a>

## FSkeletonTreePhysicsShapeItem::CanRenameItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 111 · function

```
bool FSkeletonTreePhysicsShapeItem::CanRenameItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-1076938"></a>

## FSkeletonTreePhysicsShapeItem::OnItemDoubleClicked

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 116 · function

```
void FSkeletonTreePhysicsShapeItem::OnItemDoubleClicked()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-1076939"></a>

## FSkeletonTreePhysicsShapeItem::RequestRename

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 121 · function

```
void FSkeletonTreePhysicsShapeItem::RequestRename()
```

Передаёт управление OnRenameRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает OnRenameRequested.ExecuteIfBound()
```

<a id="sym-1076940"></a>

## FSkeletonTreePhysicsShapeItem::GetNameAsString

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 126 · function

```
FString FSkeletonTreePhysicsShapeItem::GetNameAsString() const
```

AST · строки 126–175

```
128 Объявляет — FString StringName;
130 Объявляет — auto GetPrimitiveName = [this, &StringName](const auto& GeometryCollection) { if (GeometryCollection.IsValidIndex(ShapeIndex)) { StringName = GeometryCollection[ShapeIndex].GetName().GetPlainNameString(); } };
138 Выбор ветви — switch (ShapeType)
140   Ветка EAggCollisionShape::Sphere
141     Вызывает GetPrimitiveName(BodySetup->AggGeom.SphereElems)
142     Выходит из ближайшего цикла или switch — break;
143   Ветка EAggCollisionShape::Box
144     Вызывает GetPrimitiveName(BodySetup->AggGeom.BoxElems)
145     Выходит из ближайшего цикла или switch — break;
146   Ветка EAggCollisionShape::Sphyl
147     Вызывает GetPrimitiveName(BodySetup->AggGeom.SphylElems)
148     Выходит из ближайшего цикла или switch — break;
149   Ветка EAggCollisionShape::Convex
150     Вызывает GetPrimitiveName(BodySetup->AggGeom.ConvexElems)
151     Выходит из ближайшего цикла или switch — break;
152   Ветка EAggCollisionShape::TaperedCapsule
153     Вызывает GetPrimitiveName(BodySetup->AggGeom.TaperedCapsuleElems)
154     Выходит из ближайшего цикла или switch — break;
155   Ветка EAggCollisionShape::LevelSet
156     Вызывает GetPrimitiveName(BodySetup->AggGeom.LevelSetElems)
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EAggCollisionShape::SkinnedLevelSet
159     Вызывает GetPrimitiveName(BodySetup->AggGeom.SkinnedLevelSetElems)
160     Выходит из ближайшего цикла или switch — break;
161   Ветка EAggCollisionShape::MLLevelSet
162     Вызывает GetPrimitiveName(BodySetup->AggGeom.MLLevelSetElems)
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EAggCollisionShape::SkinnedTriangleMesh
165     Вызывает GetPrimitiveName(BodySetup->AggGeom.SkinnedTriangleMeshElems)
166     Выходит из ближайшего цикла или switch — break;
169 Если (StringName.IsEmpty())
171   Записывает в StringName значение DefaultLabel.ToString()
174 Возвращает StringName
```

<a id="sym-1076941"></a>

## FSkeletonTreePhysicsShapeItem::GetNameAsString::__anonbf640aa70102

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 131 · function

```
FSkeletonTreePhysicsShapeItem::GetNameAsString::__anonbf640aa70102(const auto& GeometryCollection)
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — [this, &StringName]
132 Если (GeometryCollection.IsValidIndex(ShapeIndex))
134   Записывает в StringName значение GeometryCollection[ShapeIndex].GetName().GetPlainNameString()
```

<a id="sym-1076942"></a>

## FSkeletonTreePhysicsShapeItem::GetNameAsText

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 177 · function

```
FText FSkeletonTreePhysicsShapeItem::GetNameAsText() const
```

AST · строки 177–180

```
179 Возвращает FText::FromString(GetNameAsString())
```

<a id="sym-1076943"></a>

## FSkeletonTreePhysicsShapeItem::HandleTextCommitted

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 182 · function

```
void FSkeletonTreePhysicsShapeItem::HandleTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 182–232

```
184 Если (!InText.IsEmpty())
186   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameShapeTransaction", "Rename Shape"));
188   Вызывает BodySetup->Modify()
190   Объявляет — auto SetPrimitiveName = [this, InText](auto& GeometryCollection) { if (GeometryCollection.IsValidIndex(ShapeIndex)) { GeometryCollection[ShapeIndex].SetName(*InText.ToString()); } };
198   Выбор ветви — switch (ShapeType)
200     Ветка EAggCollisionShape::Sphere
201       Вызывает SetPrimitiveName(BodySetup->AggGeom.SphereElems)
202       Выходит из ближайшего цикла или switch — break;
203     Ветка EAggCollisionShape::Box
204       Вызывает SetPrimitiveName(BodySetup->AggGeom.BoxElems)
205       Выходит из ближайшего цикла или switch — break;
206     Ветка EAggCollisionShape::Sphyl
207       Вызывает SetPrimitiveName(BodySetup->AggGeom.SphylElems)
208       Выходит из ближайшего цикла или switch — break;
209     Ветка EAggCollisionShape::Convex
210       Вызывает SetPrimitiveName(BodySetup->AggGeom.ConvexElems)
211       Выходит из ближайшего цикла или switch — break;
212     Ветка EAggCollisionShape::TaperedCapsule
213       Вызывает SetPrimitiveName(BodySetup->AggGeom.TaperedCapsuleElems)
214       Выходит из ближайшего цикла или switch — break;
215     Ветка EAggCollisionShape::LevelSet
216       Вызывает SetPrimitiveName(BodySetup->AggGeom.LevelSetElems)
217       Выходит из ближайшего цикла или switch — break;
218     Ветка EAggCollisionShape::SkinnedLevelSet
219       Вызывает SetPrimitiveName(BodySetup->AggGeom.SkinnedLevelSetElems)
220       Выходит из ближайшего цикла или switch — break;
221     Ветка EAggCollisionShape::MLLevelSet
222       Вызывает SetPrimitiveName(BodySetup->AggGeom.MLLevelSetElems)
223       Выходит из ближайшего цикла или switch — break;
224     Ветка EAggCollisionShape::SkinnedTriangleMesh
225       Вызывает SetPrimitiveName(BodySetup->AggGeom.SkinnedTriangleMeshElems)
226       Выходит из ближайшего цикла или switch — break;
227     Ветка default
228       Вызывает check(false)
229       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1076944"></a>

## FSkeletonTreePhysicsShapeItem::HandleTextCommitted::__anonbf640aa70202

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.cpp, строка 191 · function

```
FSkeletonTreePhysicsShapeItem::HandleTextCommitted::__anonbf640aa70202(auto& GeometryCollection)
```

Лямбда AST · строки 191–196

```
190 Захват лямбды — [this, InText]
192 Если (GeometryCollection.IsValidIndex(ShapeIndex))
194   Вызывает GeometryCollection[ShapeIndex].SetName(*InText.ToString())
```

<a id="sym-1076945"></a>

## FSkeletonTreePhysicsShapeItem::SKELETON_TREE_ITEM_TYPE

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 19 · prototype

```
FSkeletonTreePhysicsShapeItem::SKELETON_TREE_ITEM_TYPE(FSkeletonTreePhysicsShapeItem,FSkeletonTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1801)

<a id="sym-1076946"></a>

## FSkeletonTreePhysicsShapeItem::GenerateWidgetForNameColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 24 · prototype

```
void FSkeletonTreePhysicsShapeItem::GenerateWidgetForNameColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076933)

Комментарий исходника

```
ISkeletonTreeItem interface
```

<a id="sym-1076947"></a>

## FSkeletonTreePhysicsShapeItem::GenerateWidgetForDataColumn

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 25 · prototype

```
TSharedRef<SWidget> FSkeletonTreePhysicsShapeItem::GenerateWidgetForDataColumn(const FName & DataColumnName,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076934)

<a id="sym-1076948"></a>

## FSkeletonTreePhysicsShapeItem::GetRowItemName

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 26 · prototype

```
FName FSkeletonTreePhysicsShapeItem::GetRowItemName() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076935)

<a id="sym-1076949"></a>

## FSkeletonTreePhysicsShapeItem::GetObject

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 27 · prototype

```
UObject * FSkeletonTreePhysicsShapeItem::GetObject() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076936)

<a id="sym-1076950"></a>

## FSkeletonTreePhysicsShapeItem::CanRenameItem

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 28 · prototype

```
bool FSkeletonTreePhysicsShapeItem::CanRenameItem() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076937)

<a id="sym-1076951"></a>

## FSkeletonTreePhysicsShapeItem::RequestRename

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 29 · prototype

```
void FSkeletonTreePhysicsShapeItem::RequestRename()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076939)

<a id="sym-1076952"></a>

## FSkeletonTreePhysicsShapeItem::OnItemDoubleClicked

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 30 · prototype

```
void FSkeletonTreePhysicsShapeItem::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076938)

<a id="sym-1076953"></a>

## FSkeletonTreePhysicsShapeItem::GetBodySetupIndex

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 33 · function

```
int32 FSkeletonTreePhysicsShapeItem::GetBodySetupIndex() const
```

AST · строки 33–33

```
33 Возвращает BodySetupIndex
```

<a id="sym-1076954"></a>

## FSkeletonTreePhysicsShapeItem::GetShapeType

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 36 · function

```
EAggCollisionShape::Type FSkeletonTreePhysicsShapeItem::GetShapeType() const
```

AST · строки 36–36

```
36 Возвращает ShapeType
```

<a id="sym-1076955"></a>

## FSkeletonTreePhysicsShapeItem::GetShapeIndex

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 39 · function

```
int32 FSkeletonTreePhysicsShapeItem::GetShapeIndex() const
```

AST · строки 39–39

```
39 Возвращает ShapeIndex
```

<a id="sym-1076956"></a>

## FSkeletonTreePhysicsShapeItem::GetNameAsText

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 43 · prototype

```
FText FSkeletonTreePhysicsShapeItem::GetNameAsText() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076942)

Комментарий исходника

```
Get the text to display for this item
```

<a id="sym-1076957"></a>

## FSkeletonTreePhysicsShapeItem::GetNameAsString

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 46 · prototype

```
FString FSkeletonTreePhysicsShapeItem::GetNameAsString() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076940)

Комментарий исходника

```
Get the text to display for this item
```

<a id="sym-1076958"></a>

## FSkeletonTreePhysicsShapeItem::HandleTextCommitted

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 49 · prototype

```
void FSkeletonTreePhysicsShapeItem::HandleTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076943)

Комментарий исходника

```
Handle the shape being renamed
```

<a id="sym-1076959"></a>

## FSkeletonTreePhysicsShapeItem::DECLARE_DELEGATE

Source/Editor/PhysicsAssetEditor/Private/SkeletonTreePhysicsShapeItem.h, строка 53 · prototype

```
FSkeletonTreePhysicsShapeItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1076960"></a>

## UPhysicsAssetSimInteraction::UPhysicsAssetSimInteraction

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 19 · function

```
UPhysicsAssetSimInteraction::UPhysicsAssetSimInteraction()
```

AST · строки 19–51

```
21 Объявляет — using namespace UE::Editor::ViewportInteractions;
23 Записывает в InteractionName значение TEXT("PhysicsAssetSimulation")
25 Если (ensure(ViewportClickDragBehavior.IsValid()))
27   Вызывает ViewportClickDragBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::RightMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::LeftControl).RequiredToStart(true).RequiredToContinue(false) })
37 Объявляет — UMouseWheelInputBehavior* MouseWheelBehavior = NewObject<UMouseWheelInputBehavior>();
38 Вызывает MouseWheelBehavior->Initialize(this)
39 Вызывает MouseWheelBehavior->SetDefaultPriority(FInputCapturePriority( VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY - 50))
41 Записывает в MouseWheelBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { // Only respond when we have a grabbed component (active Ctrl+RMB drag). const FPhysicsAssetEditorSharedData* SharedData = GetSharedData(); return SharedData && SharedData->bRunningSimulation && SharedData->MouseHandle->GrabbedComponent != nullptr; }
50 Вызывает RegisterInputBehavior(MouseWheelBehavior)
```

<a id="sym-1076961"></a>

## UPhysicsAssetSimInteraction::UPhysicsAssetSimInteraction::__anon1d69425d0102

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 42 · function

```
UPhysicsAssetSimInteraction::UPhysicsAssetSimInteraction::__anon1d69425d0102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 42–48

```
41 Захват лямбды — [this]
44 Объявляет — const FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
45 Возвращает SharedData && SharedData->bRunningSimulation && SharedData->MouseHandle->GrabbedComponent != nullptr
```

<a id="sym-1076962"></a>

## UPhysicsAssetSimInteraction::CanBeActivated

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 53 · function

```
bool UPhysicsAssetSimInteraction::CanBeActivated() const
```

AST · строки 53–62

```
55 Если (!Super::CanBeActivated())
57   Возвращает false
60 Объявляет — const FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
61 Возвращает SharedData && SharedData->bRunningSimulation
```

<a id="sym-1076963"></a>

## UPhysicsAssetSimInteraction::OnStateUpdated

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 64 · function

```
void UPhysicsAssetSimInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

Выполняет присваивание bIsRightMouseDown из InInputDeviceState.Mouse.Right.bDown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в bIsRightMouseDown значение InInputDeviceState.Mouse.Right.bDown
```

<a id="sym-1076964"></a>

## UPhysicsAssetSimInteraction::OnDragStart

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 69 · function

```
void UPhysicsAssetSimInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 69–152

```
71 Вызывает Super::OnDragStart(InDragStartPos)
73 Объявляет — FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
74 Объявляет — FEditorViewportClient* ViewportClient = GetEditorViewportClient();
75 Если (!SharedData || !ViewportClient)
77   Завершает вызов без значения
81 Объявляет — const FVector RayOrigin = InDragStartPos.WorldRay.Origin;
82 Объявляет — const FVector RayDirection = InDragStartPos.WorldRay.Direction;
84 Объявляет — FHitResult Result(1.f);
85 Объявляет — const bool bHit = SharedData->EditorSkelComp->LineTraceComponent( Result, RayOrigin, RayOrigin + RayDirection * SharedData->EditorOptions->InteractionDistance, FCollisionQueryParams(NAME_None, true));
91 Записывает в SharedData->LastClickPos значение FIntPoint( static_cast<int32>(InDragStartPos.ScreenPosition.X), static_cast<int32>(InDragStartPos.ScreenPosition.Y))
94 Записывает в SharedData->LastClickOrigin значение RayOrigin
95 Записывает в SharedData->LastClickDirection значение RayDirection
96 Записывает в SharedData->bLastClickHit значение bHit
97 Если (bHit)
99   Записывает в SharedData->LastClickHitPos значение Result.Location
100   Записывает в SharedData->LastClickHitNormal значение Result.Normal
103 Записывает в bIsGrabbing значение false
105 Если (!bHit)
107   Завершает вызов без значения
110 Вызывает check(Result.Item != INDEX_NONE)
111 Объявляет — const FName BoneName = SharedData->PhysicsAsset->SkeletalBodySetups[Result.Item]->BoneName;
114 Если (bIsRightMouseDown)
117   Записывает в SharedData->bManipulating значение true
118   Записывает в bIsGrabbing значение true
119   Записывает в DragX значение 0.0f
120   Записывает в DragY значение 0.0f
121   Записывает в SimGrabPush значение 0.0f
123   Записывает в SharedData->MouseHandle->LinearDamping значение SharedData->EditorOptions->HandleLinearDamping
124   Записывает в SharedData->MouseHandle->LinearStiffness значение SharedData->EditorOptions->HandleLinearStiffness
125   Записывает в SharedData->MouseHandle->AngularDamping значение SharedData->EditorOptions->HandleAngularDamping
126   Записывает в SharedData->MouseHandle->AngularStiffness значение SharedData->EditorOptions->HandleAngularStiffness
127   Записывает в SharedData->MouseHandle->InterpolationSpeed значение SharedData->EditorOptions->InterpolationSpeed
129   Вызывает SharedData->MouseHandle->GrabComponentAtLocationWithRotation( SharedData->EditorSkelComp, BoneName, Result.Location, FRotator::ZeroRotator)
132   Объявляет — FViewport* Viewport = ViewportClient->Viewport;
133   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags));
135   Объявляет — const FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
136   Объявляет — const FMatrix InvViewMatrix = View->ViewMatrices.GetViewToWorld();
138   Записывает в SimGrabMinPush значение SimMinHoldDistance - (Result.Time * SharedData->EditorOptions->InteractionDistance)
140   Записывает в SimGrabLocation значение Result.Location
141   Записывает в SimGrabX значение InvViewMatrix.GetUnitAxis(EAxis::X)
142   Записывает в SimGrabY значение InvViewMatrix.GetUnitAxis(EAxis::Y)
143   Записывает в SimGrabZ значение InvViewMatrix.GetUnitAxis(EAxis::Z)
145 Иначе
148   Вызывает SharedData->EditorSkelComp->AddImpulseAtLocation( RayDirection * SharedData->EditorOptions->PokeStrength, Result.Location, BoneName)
```

<a id="sym-1076965"></a>

## UPhysicsAssetSimInteraction::OnDragDelta

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 154 · function

```
void UPhysicsAssetSimInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 154–194

```
156 Если (!bIsGrabbing)
158   Завершает вызов без значения
161 Объявляет — const FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
162 Объявляет — FEditorViewportClient* ViewportClient = GetEditorViewportClient();
163 Если (!SharedData || !ViewportClient || !SharedData->MouseHandle->GrabbedComponent)
165   Завершает вызов без значения
168 Записывает в DragX значение ViewportClient->Viewport->GetMouseX() - SharedData->LastClickPos.X
169 Записывает в DragY значение ViewportClient->Viewport->GetMouseY() - SharedData->LastClickPos.Y
171 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags));
174 Объявляет — const FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
176 Объявляет — const FVector4 ScreenOldPos = View->PixelToScreen(SharedData->LastClickPos.X, SharedData->LastClickPos.Y, 1.0f);
177 Объявляет — const FVector4 ScreenNewPos = View->PixelToScreen(DragX + SharedData->LastClickPos.X, DragY + SharedData->LastClickPos.Y, 1.0f);
178 Объявляет — const FVector4 ScreenDelta = ScreenNewPos - ScreenOldPos;
179 Объявляет — const FVector4 ProjectedDelta = View->ScreenToWorld(ScreenDelta);
181 Объявляет — const FVector LocalOffset = View->ViewMatrices.GetWorldToView().TransformPosition(SimGrabLocation + SimGrabZ * SimGrabPush);
182 Объявляет — const float ZDistance = ViewportClient->GetViewportType() == ELevelViewportType::LVT_Perspective ? FMath::Abs(LocalOffset.Z) : 1.0f;
183 Объявляет — const FVector WorldDelta = FVector(ProjectedDelta) * ZDistance;
185 Объявляет — const FVector NewLocation = SimGrabLocation + WorldDelta + SimGrabZ * SimGrabPush;
187 Объявляет — float QuickRadius = 5.0f - SimGrabPush / SimHoldDistanceChangeDelta;
188 Записывает в QuickRadius значение QuickRadius < 2.0f ? 2.0f : QuickRadius
190 Вызывает DrawDebugPoint(ViewportClient->GetWorld(), NewLocation, QuickRadius, FColorList::Red, false, 0.3f)
192 Вызывает SharedData->MouseHandle->SetTargetLocation(NewLocation)
193 Вызывает SharedData->MouseHandle->GrabbedComponent->WakeRigidBody(SharedData->MouseHandle->GrabbedBoneName)
```

<a id="sym-1076966"></a>

## UPhysicsAssetSimInteraction::OnDragEnd

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 196 · function

```
void UPhysicsAssetSimInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 196–217

```
198 Вызывает Super::OnDragEnd(InDragEndPos)
200 Если (!bIsGrabbing)
202   Завершает вызов без значения
205 Если (FPhysicsAssetEditorSharedData* SharedData = GetSharedData())
207   Записывает в SharedData->bManipulating значение false
209   Если (SharedData->MouseHandle->GrabbedComponent)
211     Вызывает SharedData->MouseHandle->GrabbedComponent->WakeRigidBody(SharedData->MouseHandle->GrabbedBoneName)
212     Вызывает SharedData->MouseHandle->ReleaseComponent()
216 Записывает в bIsGrabbing значение false
```

<a id="sym-1076967"></a>

## UPhysicsAssetSimInteraction::ShouldRespondToMouseWheel

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 219 · function

```
FInputRayHit UPhysicsAssetSimInteraction::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

AST · строки 219–228

```
221 Объявляет — const FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
222 Если (SharedData && SharedData->bRunningSimulation && SharedData->MouseHandle->GrabbedComponent)
224   Возвращает FInputRayHit(0.0f)
227 Возвращает FInputRayHit()
```

<a id="sym-1076968"></a>

## UPhysicsAssetSimInteraction::OnMouseWheelScrollUp

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 230 · function

```
void UPhysicsAssetSimInteraction::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

AST · строки 230–242

```
232 Объявляет — const FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
233 Если (!SharedData || !SharedData->MouseHandle->GrabbedComponent)
235   Завершает вызов без значения
238 Обновляет SimGrabPush операцией += с SimHoldDistanceChangeDelta
241 Вызывает OnDragDelta(0.0f, 0.0f)
```

<a id="sym-1076969"></a>

## UPhysicsAssetSimInteraction::OnMouseWheelScrollDown

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 244 · function

```
void UPhysicsAssetSimInteraction::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

AST · строки 244–257

```
246 Объявляет — FPhysicsAssetEditorSharedData* SharedData = GetSharedData();
247 Если (!SharedData || !SharedData->MouseHandle->GrabbedComponent)
249   Завершает вызов без значения
252 Обновляет SimGrabPush операцией -= с SimHoldDistanceChangeDelta
253 Записывает в SimGrabPush значение FMath::Max(SimGrabMinPush, SimGrabPush)
256 Вызывает OnDragDelta(0.0f, 0.0f)
```

<a id="sym-1076970"></a>

## UPhysicsAssetSimInteraction::SetEditMode

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 259 · function

```
void UPhysicsAssetSimInteraction::SetEditMode(FPhysicsAssetEditorEditMode * InEditMode)
```

Выполняет присваивание EditMode из InEditMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в EditMode значение InEditMode
```

<a id="sym-1076971"></a>

## UPhysicsAssetSimInteraction::GetSharedData

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.cpp, строка 264 · function

```
FPhysicsAssetEditorSharedData * UPhysicsAssetSimInteraction::GetSharedData() const
```

AST · строки 264–272

```
266 Если (EditMode)
268   Возвращает EditMode->GetSharedData()
271 Возвращает nullptr
```

<a id="sym-1076972"></a>

## UPhysicsAssetSimInteraction::UPhysicsAssetSimInteraction

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 25 · prototype

```
UPhysicsAssetSimInteraction::UPhysicsAssetSimInteraction()
```

[Разбор связанной реализации](symbols-1077.md#sym-1076960)

<a id="sym-1076973"></a>

## UPhysicsAssetSimInteraction::CanBeActivated

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 27 · prototype

```
bool UPhysicsAssetSimInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076962)

<a id="sym-1076974"></a>

## UPhysicsAssetSimInteraction::OnDragStart

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 28 · prototype

```
void UPhysicsAssetSimInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076964)

<a id="sym-1076975"></a>

## UPhysicsAssetSimInteraction::OnDragDelta

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 29 · prototype

```
void UPhysicsAssetSimInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076965)

<a id="sym-1076976"></a>

## UPhysicsAssetSimInteraction::OnDragEnd

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 30 · prototype

```
void UPhysicsAssetSimInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076966)

<a id="sym-1076977"></a>

## UPhysicsAssetSimInteraction::OnStateUpdated

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 31 · prototype

```
void UPhysicsAssetSimInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076963)

<a id="sym-1076978"></a>

## UPhysicsAssetSimInteraction::ShouldRespondToMouseWheel

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 34 · prototype

```
FInputRayHit UPhysicsAssetSimInteraction::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076967)

Комментарий исходника

```
~ Begin IMouseWheelBehaviorTarget
```

<a id="sym-1076979"></a>

## UPhysicsAssetSimInteraction::OnMouseWheelScrollUp

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 35 · prototype

```
void UPhysicsAssetSimInteraction::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076968)

<a id="sym-1076980"></a>

## UPhysicsAssetSimInteraction::OnMouseWheelScrollDown

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 36 · prototype

```
void UPhysicsAssetSimInteraction::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076969)

<a id="sym-1076981"></a>

## UPhysicsAssetSimInteraction::SetEditMode

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 40 · prototype

```
void UPhysicsAssetSimInteraction::SetEditMode(FPhysicsAssetEditorEditMode * InEditMode)
```

[Разбор связанной реализации](symbols-1077.md#sym-1076970)

Комментарий исходника

```
Set by the edit mode during registration.
```

<a id="sym-1076982"></a>

## UPhysicsAssetSimInteraction::GetSharedData

Source/Editor/PhysicsAssetEditor/Private/ViewportInteractions/PhysicsAssetSimInteraction.h, строка 43 · prototype

```
FPhysicsAssetEditorSharedData * UPhysicsAssetSimInteraction::GetSharedData() const
```

[Разбор связанной реализации](symbols-1077.md#sym-1076971)

<a id="sym-1076983"></a>

## IPhysicsAssetEditor::GetSelectedBodyIndices

Source/Editor/PhysicsAssetEditor/Public/IPhysicsAssetEditor.h, строка 22 · prototype

```
TArray<int32> IPhysicsAssetEditor::GetSelectedBodyIndices() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076984"></a>

## IPhysicsAssetEditor::GetSelectedConstraintIndices

Source/Editor/PhysicsAssetEditor/Public/IPhysicsAssetEditor.h, строка 25 · prototype

```
TArray<int32> IPhysicsAssetEditor::GetSelectedConstraintIndices() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076985"></a>

## IPhysicsAssetEditor::ModifySelection

Source/Editor/PhysicsAssetEditor/Public/IPhysicsAssetEditor.h, строка 33 · prototype

```
void IPhysicsAssetEditor::ModifySelection(EPhysicsAssetEditorSelection ElementType,const TArray<int32> & Indices,bool bAddToSelection)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076986"></a>

## IPhysicsAssetEditor::ClearSelection

Source/Editor/PhysicsAssetEditor/Public/IPhysicsAssetEditor.h, строка 36 · prototype

```
void IPhysicsAssetEditor::ClearSelection()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076987"></a>

## IPhysicsAssetEditorOverride::OpenAsset

Source/Editor/PhysicsAssetEditor/Public/IPhysicsAssetEditor.h, строка 44 · prototype

```
bool IPhysicsAssetEditorOverride::OpenAsset(UPhysicsAsset *)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076988"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PhysicsAssetEditor/Public/PhysicsAssetEditorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPhysicsAssetEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1076989"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/PhysicsAssetEditor/Public/PhysicsAssetEditorModule.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhysicsAssetEditorCreated,const TSharedRef<IPhysicsAssetEditor> &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysicsAssetEditorCreated,const TSharedRef<IPhysicsAssetEditor> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1076990"></a>

## IPhysicsAssetEditorModule::CreatePhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/Public/PhysicsAssetEditorModule.h, строка 26 · prototype

```
TSharedRef<IPhysicsAssetEditor> IPhysicsAssetEditorModule::CreatePhysicsAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UPhysicsAsset * PhysicsAsset)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076991"></a>

## IPhysicsAssetEditorModule::OnPhysicsAssetEditorCreated

Source/Editor/PhysicsAssetEditor/Public/PhysicsAssetEditorModule.h, строка 29 · prototype

```
FOnPhysicsAssetEditorCreated & IPhysicsAssetEditorModule::OnPhysicsAssetEditorCreated()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076992"></a>

## IPhysicsAssetEditorModule::OpenNewBodyDlg

Source/Editor/PhysicsAssetEditor/Public/PhysicsAssetEditorModule.h, строка 32 · prototype

```
void IPhysicsAssetEditorModule::OpenNewBodyDlg(EAppReturnType::Type * NewBodyResponse)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1076993"></a>

## UnderlyingType

Source/Editor/PhysicsAssetEditor/Public/PhysicsAssetEditorSelectionType.h, строка 36 · function

```
std::underlying_type_t<EPhysicsAssetEditorSelection> UnderlyingType(const EPhysicsAssetEditorSelection SelectionType)
```

AST · строки 36–39

```
38 Возвращает static_cast<std::underlying_type_t<EPhysicsAssetEditorSelection>>(SelectionType)
```

<a id="sym-1076994"></a>

## FPinnedCommandListModule::CreatePinnedCommandList

Source/Editor/PinnedCommandList/Private/PinnedCommandListModule.cpp, строка 15 · function

```
TSharedRef<IPinnedCommandList> FPinnedCommandListModule::CreatePinnedCommandList(const FName & InContextName)
```

Возвращает результат SNew с аргументами SPinnedCommandList, InContextName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает SNew(SPinnedCommandList, InContextName)
```

<a id="sym-1076995"></a>

## SCommand::DECLARE_DELEGATE_OneParam

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 53 · prototype

```
SCommand::DECLARE_DELEGATE_OneParam(FOnRequestRemove,const TSharedRef<SCommand> &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemove,const TSharedRef<SCommand> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1076996"></a>

## SCommand::DECLARE_DELEGATE

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 54 · prototype

```
SCommand::DECLARE_DELEGATE(FOnRequestRemoveAll)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemoveAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1076997"></a>

## SCommand::SLATE_BEGIN_ARGS

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 56 · function

```
SCommand::SLATE_BEGIN_ARGS(SCommand)
```

AST · строки 56–60

```
57 Инициализирует — : _StyleSet(&FAppStyle::Get()) , _StyleName(TEXT("SkeletonTree.PinnedCommandList")) , _CustomWidgetPadding(2.0f, 1.0f)
60 Пустое тело функции.
```

<a id="sym-1076998"></a>

## SCommand::SLATE_EVENT

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 63 · function

```
SCommand::SLATE_EVENT(FOnRequestRemove,OnRequestRemove)
```

Границы Ctags · строки 63–168

```
106 Записывает в CommandInfo значение InArgs._CommandInfo
107 Записывает в CommandList значение InArgs._CommandList
108 Записывает в CommandListPinnable значение InArgs._CommandListPinnable
109 Записывает в CustomWidget значение InArgs._CustomWidget
110 Записывает в CustomWidgetDisplayName значение InArgs._CustomWidgetDisplayName
111 Записывает в CustomWidgetIdentifier значение InArgs._CustomWidgetIdentifier
112 Записывает в OnRequestRemove значение InArgs._OnRequestRemove
113 Записывает в OnRequestRemoveAll значение InArgs._OnRequestRemoveAll
114 Записывает в OnRequestRemoveAllButThis значение InArgs._OnRequestRemoveAllButThis
118 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = false;
119 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList.Pin(), nullptr, false, InArgs._StyleSet, false);
120 Вызывает MenuBuilder.SetStyle(InArgs._StyleSet, InArgs._StyleName)
122 Если (CommandInfo.IsValid() && CommandList.IsValid())
124   Вызывает MenuBuilder.AddMenuEntry(CommandInfo.Pin())
126 Иначе
126   Если (CustomWidget.IsValid())
128     Объявляет — TSharedRef<SWidget> CustomWidgetContainer = SNew(SBorder) .Padding(0) .BorderImage(InArgs._StyleSet->GetBrush(InArgs._StyleName, ".Background")) .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) [ SNew(SButton) .ButtonStyle(InArgs._StyleSet, ISlateStyle::Join(InArgs._StyleName, ".Button")) .ContentPadding(InArgs._CustomWidgetPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Visibility(InArgs._ShowCustomWidgetLabel ? EVisibility::Visible : EVisibility::Collapsed) .TextStyle(InArgs._StyleSet, ISlateStyle::Join(InArgs._StyleName, ".Label")) .Text(CustomWidgetDisplayName) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ CustomWidget.ToSharedRef() ] ] ];
157     Вызывает MenuBuilder.AddWidget(CustomWidgetContainer, FText(), true, false)
159   Иначе
161     Вызывает check(false)
164 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1076999"></a>

## SCommand::GetCommandInfo

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 170 · function

```
TWeakPtr<const FUICommandInfo> SCommand::GetCommandInfo() const
```

AST · строки 170–173

```
172 Возвращает CommandInfo
```

<a id="sym-1077000"></a>

## SCommand::GetCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 175 · function

```
TWeakPtr<const FUICommandList> SCommand::GetCommandList() const
```

AST · строки 175–178

```
177 Возвращает CommandList
```

