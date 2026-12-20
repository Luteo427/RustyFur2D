# Записи 674001–675000

[По модулям](README.md) · [Предыдущий том](symbols-0674.md) · [Следующий том](symbols-0676.md)

<a id="sym-674001"></a>

## ULatticeControlPointsMechanic::IsGizmoBeingDragged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 111 · function

```
bool ULatticeControlPointsMechanic::IsGizmoBeingDragged() const
```

AST · строки 111–114

```
113 Возвращает bGizmoBeingDragged
```

<a id="sym-674002"></a>

## ULatticeControlPointsMechanic::DECLARE_DELEGATE_RetVal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 116 · prototype

```
ULatticeControlPointsMechanic::DECLARE_DELEGATE_RetVal(bool,FShouldHideGizmo)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldHideGizmo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-674003"></a>

## ULatticeControlPointsMechanic::__anonb9b5303c0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 155 · function

```
ULatticeControlPointsMechanic::__anonb9b5303c0102()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Возвращает bShiftToggle
```

<a id="sym-674004"></a>

## ULatticeControlPointsMechanic::__anonb9b5303c0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 156 · function

```
ULatticeControlPointsMechanic::__anonb9b5303c0202()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this]
156 Возвращает bCtrlToggle
```

<a id="sym-674005"></a>

## ULatticeControlPointsMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 172 · prototype

```
UE_API void ULatticeControlPointsMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671903)

Комментарий исходника

```
Callbacks we'll receive from the gizmo proxy
```

<a id="sym-674006"></a>

## ULatticeControlPointsMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 173 · prototype

```
UE_API void ULatticeControlPointsMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671902)

<a id="sym-674007"></a>

## ULatticeControlPointsMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 174 · prototype

```
UE_API void ULatticeControlPointsMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671904)

<a id="sym-674008"></a>

## ULatticeControlPointsMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 179 · prototype

```
UE_API void ULatticeControlPointsMechanic::ClearHover()
```

[Разбор связанной реализации](symbols-0672.md#sym-671916)

<a id="sym-674009"></a>

## ULatticeControlPointsMechanic::OnDragRectangleStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 188 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnDragRectangleStarted()
```

[Разбор связанной реализации](symbols-0672.md#sym-671920)

<a id="sym-674010"></a>

## ULatticeControlPointsMechanic::OnDragRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 189 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnDragRectangleChanged(const FCameraRectangle & Rectangle)
```

[Разбор связанной реализации](symbols-0672.md#sym-671921)

<a id="sym-674011"></a>

## ULatticeControlPointsMechanic::OnDragRectangleFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 190 · prototype

```
UE_API void ULatticeControlPointsMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

[Разбор связанной реализации](symbols-0672.md#sym-671922)

<a id="sym-674012"></a>

## ULatticeControlPointsMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 202 · prototype

```
UE_API bool ULatticeControlPointsMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

[Разбор связанной реализации](symbols-0672.md#sym-671907)

Комментарий исходника

```
All of the following do not issue undo/redo change objects.
```

<a id="sym-674013"></a>

## ULatticeControlPointsMechanic::SelectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 203 · prototype

```
UE_API void ULatticeControlPointsMechanic::SelectPoint(int32 PointID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671913)

<a id="sym-674014"></a>

## ULatticeControlPointsMechanic::DeselectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 204 · prototype

```
UE_API bool ULatticeControlPointsMechanic::DeselectPoint(int32 PointID)
```

[Разбор связанной реализации](symbols-0672.md#sym-671912)

<a id="sym-674015"></a>

## ULatticeControlPointsMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 205 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdateGizmoLocation()
```

[Разбор связанной реализации](symbols-0672.md#sym-671910)

<a id="sym-674016"></a>

## ULatticeControlPointsMechanic::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 206 · prototype

```
UE_API void ULatticeControlPointsMechanic::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0672.md#sym-671911)

<a id="sym-674017"></a>

## ULatticeControlPointsMechanic::RebuildDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 208 · prototype

```
UE_API void ULatticeControlPointsMechanic::RebuildDrawables()
```

[Разбор связанной реализации](symbols-0672.md#sym-671900)

<a id="sym-674018"></a>

## FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 229 · prototype

```
UE_API FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange(int32 PointIDIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671925)

<a id="sym-674019"></a>

## FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 232 · prototype

```
UE_API FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange(const TSet<int32> & PointIDsIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671926)

<a id="sym-674020"></a>

## FLatticeControlPointsMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 235 · prototype

```
UE_API void FLatticeControlPointsMechanicSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671927)

<a id="sym-674021"></a>

## FLatticeControlPointsMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 236 · prototype

```
UE_API void FLatticeControlPointsMechanicSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671928)

<a id="sym-674022"></a>

## FLatticeControlPointsMechanicSelectionChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 237 · function

```
bool FLatticeControlPointsMechanicSelectionChange::HasExpired(UObject * Object) const
```

AST · строки 237–240

```
239 Возвращает Cast<ULatticeControlPointsMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-674023"></a>

## FLatticeControlPointsMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 241 · prototype

```
UE_API FString FLatticeControlPointsMechanicSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671929)

<a id="sym-674024"></a>

## FLatticeControlPointsMechanicMovementChange::FLatticeControlPointsMechanicMovementChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 259 · prototype

```
UE_API FLatticeControlPointsMechanicMovementChange::FLatticeControlPointsMechanicMovementChange(const TMap<int32,FVector3d> & OriginalPositionsIn,const TMap<int32,FVector3d> & NewPositionsIn,int32 ChangeStampIn,bool bFirstMovementIn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671930)

<a id="sym-674025"></a>

## FLatticeControlPointsMechanicMovementChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 265 · prototype

```
UE_API void FLatticeControlPointsMechanicMovementChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671931)

<a id="sym-674026"></a>

## FLatticeControlPointsMechanicMovementChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 266 · prototype

```
UE_API void FLatticeControlPointsMechanicMovementChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0672.md#sym-671932)

<a id="sym-674027"></a>

## FLatticeControlPointsMechanicMovementChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 267 · function

```
bool FLatticeControlPointsMechanicMovementChange::HasExpired(UObject * Object) const
```

AST · строки 267–270

```
269 Возвращает Cast<ULatticeControlPointsMechanic>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-674028"></a>

## FLatticeControlPointsMechanicMovementChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/LatticeControlPointsMechanic.h, строка 271 · prototype

```
UE_API FString FLatticeControlPointsMechanicMovementChange::ToString() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671933)

<a id="sym-674029"></a>

## UPlaneDistanceFromHitMechanic::GetPlane

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PlaneDistanceFromHitMechanic.h, строка 47 · function

```
const FFrame3d & UPlaneDistanceFromHitMechanic::GetPlane() const
```

Границы Ctags · строки 47–47

```
47 Возвращает PreviewHeightFrame
```

<a id="sym-674030"></a>

## UPlaneDistanceFromHitMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PlaneDistanceFromHitMechanic.h, строка 51 · prototype

```
UE_API void UPlaneDistanceFromHitMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671934)

<a id="sym-674031"></a>

## UPlaneDistanceFromHitMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PlaneDistanceFromHitMechanic.h, строка 52 · prototype

```
UE_API void UPlaneDistanceFromHitMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671938)

<a id="sym-674032"></a>

## UPlaneDistanceFromHitMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PlaneDistanceFromHitMechanic.h, строка 59 · prototype

```
UE_API void UPlaneDistanceFromHitMechanic::Initialize(UE::Geometry::FDynamicMesh3 && HitTargetMesh,const FFrame3d & PlaneFrameWorld,bool bMeshInWorldCoords)
```

Комментарий исходника

```
Set the hit target mesh and the plane frame. Distance is measured along Z axis.
If bMeshInWorldCoords is true, then HitTargetMesh is in world coords.
Otherwise we assume it is in local coords of PlaneFrameWorld
```

<a id="sym-674033"></a>

## UPlaneDistanceFromHitMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PlaneDistanceFromHitMechanic.h, строка 65 · prototype

```
UE_API void UPlaneDistanceFromHitMechanic::Initialize(UE::Geometry::FDynamicMesh3 && HitTargetMesh,const FFrame3d & PlaneFrameWorld,const FTransform & MeshToPlaneFrame)
```

Комментарий исходника

```
Set the hit target mesh and the plane frame. Distance is measured along Z axis.
Applies MeshToPlaneFrame to transform the HitTargetMesh to the local space of PlaneFrameWorld
```

<a id="sym-674034"></a>

## UPlaneDistanceFromHitMechanic::UpdateCurrentDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PlaneDistanceFromHitMechanic.h, строка 70 · prototype

```
UE_API void UPlaneDistanceFromHitMechanic::UpdateCurrentDistance(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0672.md#sym-671937)

Комментарий исходника

```
Update the current distance/height based on the input world ray
```

<a id="sym-674035"></a>

## FCameraPolyLasso::FCameraPolyLasso

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 33 · function

```
FCameraPolyLasso::FCameraPolyLasso()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-674036"></a>

## FCameraPolyLasso::FCameraPolyLasso

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 34 · prototype

```
UE_API FCameraPolyLasso::FCameraPolyLasso(const FViewCameraState & CachedCameraState)
```

[Разбор связанной реализации](symbols-0672.md#sym-671939)

<a id="sym-674037"></a>

## FCameraPolyLasso::AddPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 37 · prototype

```
UE_API void FCameraPolyLasso::AddPoint(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0672.md#sym-671940)

Комментарий исходника

```
Append a point to the PolyLasso polyine using a world-space ray
```

<a id="sym-674038"></a>

## FCameraPolyLasso::GetProjectedPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 40 · prototype

```
UE_API FVector2D FCameraPolyLasso::GetProjectedPoint(const FVector & Point) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671941)

Комментарий исходника

```
Project a world-space point into the same space as the 2D PolyLine
```

<a id="sym-674039"></a>

## FCameraPolyLasso::PlaneCoordinates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 42 · function

```
FVector2D FCameraPolyLasso::PlaneCoordinates(const FVector & Point) const
```

AST · строки 42–47

```
44 Объявляет — float U = FVector::DotProduct(Point - CameraPlane.GetOrigin(), UBasisVector);
45 Объявляет — float V = FVector::DotProduct(Point - CameraPlane.GetOrigin(), VBasisVector);
46 Возвращает FVector2D{ U,V }
```

<a id="sym-674040"></a>

## UPolyLassoMarqueeMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 72 · prototype

```
UE_API void UPolyLassoMarqueeMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671942)

Комментарий исходника

```
UInteractionMechanic
```

<a id="sym-674041"></a>

## UPolyLassoMarqueeMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 74 · prototype

```
UE_API void UPolyLassoMarqueeMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671955)

<a id="sym-674042"></a>

## UPolyLassoMarqueeMechanic::IsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 77 · prototype

```
UE_API bool UPolyLassoMarqueeMechanic::IsEnabled() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671943)

Комментарий исходника

```
@return true if PolyLasso mechanic is enabled
```

<a id="sym-674043"></a>

## UPolyLassoMarqueeMechanic::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 80 · prototype

```
UE_API void UPolyLassoMarqueeMechanic::SetIsEnabled(bool bOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671944)

Комментарий исходника

```
enable/disable the PolyLasso mechanic (effectively controls whether the mechanic's behaviors will be allowed to capture the mouse)
```

<a id="sym-674044"></a>

## UPolyLassoMarqueeMechanic::SetBasePriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 90 · prototype

```
UE_API void UPolyLassoMarqueeMechanic::SetBasePriority(const FInputCapturePriority & Priority)
```

[Разбор связанной реализации](symbols-0672.md#sym-671945)

Комментарий исходника

```
Sets the base priority so that users can make sure that their own behaviors are higher
priority. The mechanic will not use any priority value higher than this.
Mechanics could use lower priorities (and their range could be inspected with
GetPriorityRange), but marquee mechanic doesn't.

Can be called before or after Setup().
```

<a id="sym-674045"></a>

## UPolyLassoMarqueeMechanic::GetPriorityRange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 99 · prototype

```
UE_API TPair<FInputCapturePriority,FInputCapturePriority> UPolyLassoMarqueeMechanic::GetPriorityRange() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671946)

Комментарий исходника

```
Gets the current priority range used by behaviors in the mechanic, higher
priority to lower.

For marquee mechanic, the range will be [BasePriority, BasePriority] since
it only uses one priority.
```

<a id="sym-674046"></a>

## UPolyLassoMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 109 · prototype

```
UPolyLassoMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_OneParam(OnDrawPolyLassoChangedEvent,const FCameraPolyLasso &)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDrawPolyLassoChangedEvent,const FCameraPolyLasso &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674047"></a>

## UPolyLassoMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 115 · prototype

```
UPolyLassoMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_TwoParams(OnDrawPolyLassoFinishedEvent,const FCameraPolyLasso &,bool bCanceled)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDrawPolyLassoFinishedEvent,const FCameraPolyLasso &,bool bCanceled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-674048"></a>

## UPolyLassoMarqueeMechanic::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 165 · prototype

```
FInputRayHit UPolyLassoMarqueeMechanic::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671947)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-674049"></a>

## UPolyLassoMarqueeMechanic::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 166 · prototype

```
void UPolyLassoMarqueeMechanic::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671948)

<a id="sym-674050"></a>

## UPolyLassoMarqueeMechanic::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 167 · prototype

```
void UPolyLassoMarqueeMechanic::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671949)

<a id="sym-674051"></a>

## UPolyLassoMarqueeMechanic::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 168 · prototype

```
void UPolyLassoMarqueeMechanic::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671950)

<a id="sym-674052"></a>

## UPolyLassoMarqueeMechanic::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 169 · prototype

```
void UPolyLassoMarqueeMechanic::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0672.md#sym-671951)

<a id="sym-674053"></a>

## UPolyLassoMarqueeMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 172 · prototype

```
UE_API FInputRayHit UPolyLassoMarqueeMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671952)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-674054"></a>

## UPolyLassoMarqueeMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 173 · function

```
void UPolyLassoMarqueeMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-674055"></a>

## UPolyLassoMarqueeMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 174 · prototype

```
UE_API bool UPolyLassoMarqueeMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671953)

<a id="sym-674056"></a>

## UPolyLassoMarqueeMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 175 · function

```
void UPolyLassoMarqueeMechanic::OnEndHover()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-674057"></a>

## UPolyLassoMarqueeMechanic::WillCloseCurrentLasso

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 185 · prototype

```
bool UPolyLassoMarqueeMechanic::WillCloseCurrentLasso(const FInputDeviceRay & DevicePos) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671954)

<a id="sym-674058"></a>

## UPolyLassoMarqueeMechanic::ApproximateSelfClipPolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/PolyLassoMarqueeMechanic.h, строка 190 · prototype

```
UE_API bool UPolyLassoMarqueeMechanic::ApproximateSelfClipPolyline(TArray<FVector2D> & Polyline)
```

[Разбор связанной реализации](symbols-0672.md#sym-671959)

Комментарий исходника

```
utility function clients can use to clean up poly-lasso if it is not closed (perhaps should be folded into mechanic behavior)
```

<a id="sym-674059"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 22 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FGeometrySet3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674060"></a>

## FCameraRectangle::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 52 · prototype

```
UE_API void FCameraRectangle::Initialize()
```

[Разбор связанной реализации](symbols-0672.md#sym-671960)

Комментарий исходника

```
This function must be called before other member functions whenever camera state or start/end rays are updated
```

<a id="sym-674061"></a>

## FCameraRectangle::ProjectSelectionDomain

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 61 · prototype

```
UE_API FRectangleInPlane FCameraRectangle::ProjectSelectionDomain(double OffsetFromCameraPlane=0.) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671961)

Комментарий исходника

```
Returns the SelectionDomain projected onto a plane offset from SelectionDomain.Plane by the given distance in the
SelectionDomain.Plane.Normal direction.

Note: This function is in the public API to optimize selection in the UV editor where meshes are known to lie in
the XY plane in front of the camera (so point projection/camera plane clipping is unnecessary)
```

<a id="sym-674062"></a>

## FCameraRectangle::IsProjectedPointInRectangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 65 · prototype

```
UE_API bool FCameraRectangle::IsProjectedPointInRectangle(const FVector & Point) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671962)

Комментарий исходника

```
Return true if the given 3D geometry projected to the camera plane is inside or intersecting the rectangle, and
false otherwise
```

<a id="sym-674063"></a>

## FCameraRectangle::IsProjectedSegmentIntersectingRectangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 66 · prototype

```
UE_API bool FCameraRectangle::IsProjectedSegmentIntersectingRectangle(const FVector & Endpoint1,const FVector & Endpoint2) const
```

[Разбор связанной реализации](symbols-0672.md#sym-671963)

<a id="sym-674064"></a>

## FCameraRectangle::FrustumAsConvexVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 69 · prototype

```
UE_API FConvexVolume FCameraRectangle::FrustumAsConvexVolume() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671964)

<a id="sym-674065"></a>

## FCameraRectangle::OrthographicProjection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 73 · function

```
FVector FCameraRectangle::OrthographicProjection(const FPlane3 & Plane,const FVector & Point)
```

AST · строки 73–76

```
75 Возвращает FVector::PointPlaneProject(Point, (FPlane)Plane)
```

<a id="sym-674066"></a>

## FCameraRectangle::PerspectiveProjection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 80 · function

```
FVector FCameraRectangle::PerspectiveProjection(const FPlane3 & Plane,const FVector & Point) const
```

AST · строки 80–85

```
82 Вызывает ensure(bIsInitialized)
83 Вызывает checkSlow(!CameraState.bIsOrthographic)
84 Возвращает FMath::RayPlaneIntersection(CameraState.Position, Point - CameraState.Position, (FPlane)Plane)
```

<a id="sym-674067"></a>

## FCameraRectangle::Point3DToPointUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 92 · function

```
FVector2 FCameraRectangle::Point3DToPointUV(const FPlane3 & Plane,const FVector & Point3DInPlane) const
```

AST · строки 92–99

```
94 Вызывает ensure(bIsInitialized)
95 Объявляет — FVector2 PointUV;
96 Записывает в PointUV[0] значение FVector::DotProduct(Point3DInPlane - ((FPlane)Plane).GetOrigin(), CameraState.Right())
97 Записывает в PointUV[1] значение FVector::DotProduct(Point3DInPlane - ((FPlane)Plane).GetOrigin(), CameraState.Up())
98 Возвращает PointUV
```

<a id="sym-674068"></a>

## FCameraRectangle::PointUVToPoint3D

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 103 · function

```
FVector FCameraRectangle::PointUVToPoint3D(const FPlane3 & Plane,const FVector2 & PointUV) const
```

AST · строки 103–110

```
105 Вызывает ensure(bIsInitialized)
106 Объявляет — FVector Point3DInPlane = ((FPlane)Plane).GetOrigin();
107 Обновляет Point3DInPlane операцией += с PointUV[0] * CameraState.Right()
108 Обновляет Point3DInPlane операцией += с PointUV[1] * CameraState.Up()
109 Возвращает Point3DInPlane
```

<a id="sym-674069"></a>

## URectangleMarqueeMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 160 · prototype

```
UE_API void URectangleMarqueeMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671971)

Комментарий исходника

```
UInteractionMechanic
```

<a id="sym-674070"></a>

## URectangleMarqueeMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 161 · prototype

```
UE_API void URectangleMarqueeMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671976)

<a id="sym-674071"></a>

## URectangleMarqueeMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 163 · prototype

```
UE_API void URectangleMarqueeMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671982)

<a id="sym-674072"></a>

## URectangleMarqueeMechanic::IsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 165 · prototype

```
UE_API bool URectangleMarqueeMechanic::IsEnabled()
```

[Разбор связанной реализации](symbols-0672.md#sym-671972)

<a id="sym-674073"></a>

## URectangleMarqueeMechanic::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 166 · prototype

```
UE_API void URectangleMarqueeMechanic::SetIsEnabled(bool bOn)
```

[Разбор связанной реализации](symbols-0672.md#sym-671973)

<a id="sym-674074"></a>

## URectangleMarqueeMechanic::SetBasePriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 176 · prototype

```
UE_API void URectangleMarqueeMechanic::SetBasePriority(const FInputCapturePriority & Priority)
```

[Разбор связанной реализации](symbols-0672.md#sym-671974)

Комментарий исходника

```
Sets the base priority so that users can make sure that their own behaviors are higher
priority. The mechanic will not use any priority value higher than this.
Mechanics could use lower priorities (and their range could be inspected with
GetPriorityRange), but marquee mechanic doesn't. 

Can be called before or after Setup(). Only relevant if bUseExternalClickDragBehavior is false
```

<a id="sym-674075"></a>

## URectangleMarqueeMechanic::GetPriorityRange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 185 · prototype

```
UE_API TPair<FInputCapturePriority,FInputCapturePriority> URectangleMarqueeMechanic::GetPriorityRange() const
```

[Разбор связанной реализации](symbols-0672.md#sym-671975)

Комментарий исходника

```
Gets the current priority range used by behaviors in the mechanic, higher
priority to lower.

For marquee mechanic, the range will be [BasePriority, BasePriority] since
it only uses one priority.
```

<a id="sym-674076"></a>

## URectangleMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 195 · prototype

```
URectangleMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_OneParam(OnDragRectangleChangedEvent,const FCameraRectangle &)
```

Явное объявление · строки 195–195

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDragRectangleChangedEvent,const FCameraRectangle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674077"></a>

## URectangleMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 203 · prototype

```
URectangleMarqueeMechanic::DECLARE_MULTICAST_DELEGATE_TwoParams(OnDragRectangleFinishedEvent,const FCameraRectangle &,bool bCancelled)
```

Явное объявление · строки 203–203

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDragRectangleFinishedEvent,const FCameraRectangle &,bool bCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-674078"></a>

## URectangleMarqueeMechanic::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 216 · prototype

```
FInputRayHit URectangleMarqueeMechanic::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671977)

<a id="sym-674079"></a>

## URectangleMarqueeMechanic::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 217 · prototype

```
void URectangleMarqueeMechanic::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671978)

<a id="sym-674080"></a>

## URectangleMarqueeMechanic::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 218 · prototype

```
void URectangleMarqueeMechanic::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671979)

<a id="sym-674081"></a>

## URectangleMarqueeMechanic::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 219 · prototype

```
void URectangleMarqueeMechanic::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671980)

<a id="sym-674082"></a>

## URectangleMarqueeMechanic::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 220 · prototype

```
void URectangleMarqueeMechanic::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0672.md#sym-671981)

<a id="sym-674083"></a>

## URectangleMarqueeInteraction::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 245 · prototype

```
UE_API void URectangleMarqueeInteraction::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671970)

<a id="sym-674084"></a>

## URectangleMarqueeInteraction::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 255 · prototype

```
URectangleMarqueeInteraction::DECLARE_MULTICAST_DELEGATE_OneParam(OnDragRectangleChangedEvent,const FCameraRectangle &)
```

Явное объявление · строки 255–255

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDragRectangleChangedEvent,const FCameraRectangle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674085"></a>

## URectangleMarqueeInteraction::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 262 · prototype

```
URectangleMarqueeInteraction::DECLARE_MULTICAST_DELEGATE_TwoParams(OnDragRectangleFinishedEvent,const FCameraRectangle &,bool bCancelled)
```

Явное объявление · строки 262–262

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDragRectangleFinishedEvent,const FCameraRectangle &,bool bCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-674086"></a>

## URectangleMarqueeInteraction::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 269 · prototype

```
UE_API FInputRayHit URectangleMarqueeInteraction::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671965)

<a id="sym-674087"></a>

## URectangleMarqueeInteraction::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 270 · prototype

```
UE_API void URectangleMarqueeInteraction::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671966)

<a id="sym-674088"></a>

## URectangleMarqueeInteraction::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 271 · prototype

```
UE_API void URectangleMarqueeInteraction::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671967)

<a id="sym-674089"></a>

## URectangleMarqueeInteraction::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 272 · prototype

```
UE_API void URectangleMarqueeInteraction::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0672.md#sym-671968)

<a id="sym-674090"></a>

## URectangleMarqueeInteraction::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/RectangleMarqueeMechanic.h, строка 273 · prototype

```
UE_API void URectangleMarqueeInteraction::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0672.md#sym-671969)

<a id="sym-674091"></a>

## USpaceCurveDeformationMechanic::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 106 · prototype

```
USpaceCurveDeformationMechanic::DECLARE_MULTICAST_DELEGATE(OnPointsChangedEvent)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (OnPointsChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-674092"></a>

## USpaceCurveDeformationMechanic::SetCurveSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 110 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SetCurveSource(TSharedPtr<FSpaceCurveSource> CurveSource)
```

[Разбор связанной реализации](symbols-0672.md#sym-671992)

<a id="sym-674093"></a>

## USpaceCurveDeformationMechanic::ClearCurveSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 111 · prototype

```
UE_API void USpaceCurveDeformationMechanic::ClearCurveSource()
```

[Разбор связанной реализации](symbols-0672.md#sym-671993)

<a id="sym-674094"></a>

## USpaceCurveDeformationMechanic::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 113 · prototype

```
UE_API void USpaceCurveDeformationMechanic::ClearSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672010)

<a id="sym-674095"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToNext

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 114 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectionGrowToNext()
```

[Разбор связанной реализации](symbols-0673.md#sym-672013)

<a id="sym-674096"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToPrev

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 115 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectionGrowToPrev()
```

[Разбор связанной реализации](symbols-0673.md#sym-672014)

<a id="sym-674097"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToEnd

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 116 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectionGrowToEnd()
```

[Разбор связанной реализации](symbols-0673.md#sym-672015)

<a id="sym-674098"></a>

## USpaceCurveDeformationMechanic::SelectionGrowToStart

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 117 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectionGrowToStart()
```

[Разбор связанной реализации](symbols-0673.md#sym-672016)

<a id="sym-674099"></a>

## USpaceCurveDeformationMechanic::SelectionFill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 118 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectionFill()
```

[Разбор связанной реализации](symbols-0673.md#sym-672012)

<a id="sym-674100"></a>

## USpaceCurveDeformationMechanic::SelectionClear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 119 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectionClear()
```

[Разбор связанной реализации](symbols-0673.md#sym-672011)

<a id="sym-674101"></a>

## USpaceCurveDeformationMechanic::GetCurrentCurvePoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 121 · function

```
void USpaceCurveDeformationMechanic::GetCurrentCurvePoints(TArray<UE::Geometry::FFrame3d> & PointsOut)
```

Выполняет присваивание PointsOut из CurvePoints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в PointsOut значение CurvePoints
```

<a id="sym-674102"></a>

## USpaceCurveDeformationMechanic::~USpaceCurveDeformationMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 125 · prototype

```
UE_API USpaceCurveDeformationMechanic::~USpaceCurveDeformationMechanic()
```

[Разбор связанной реализации](symbols-0672.md#sym-671983)

Комментарий исходника

```
Some other standard functions
```

<a id="sym-674103"></a>

## USpaceCurveDeformationMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 126 · prototype

```
UE_API void USpaceCurveDeformationMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0672.md#sym-671984)

<a id="sym-674104"></a>

## USpaceCurveDeformationMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 127 · prototype

```
UE_API void USpaceCurveDeformationMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0672.md#sym-671989)

<a id="sym-674105"></a>

## USpaceCurveDeformationMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 128 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0672.md#sym-671988)

<a id="sym-674106"></a>

## USpaceCurveDeformationMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 129 · prototype

```
UE_API void USpaceCurveDeformationMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0672.md#sym-671990)

<a id="sym-674107"></a>

## USpaceCurveDeformationMechanic::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 130 · prototype

```
UE_API void USpaceCurveDeformationMechanic::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0672.md#sym-671991)

<a id="sym-674108"></a>

## USpaceCurveDeformationMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 133 · prototype

```
UE_API FInputRayHit USpaceCurveDeformationMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672003)

Комментарий исходника

```
IClickBehaviorTarget implementation
```

<a id="sym-674109"></a>

## USpaceCurveDeformationMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 134 · prototype

```
UE_API void USpaceCurveDeformationMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672004)

<a id="sym-674110"></a>

## USpaceCurveDeformationMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 137 · prototype

```
UE_API FInputRayHit USpaceCurveDeformationMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672017)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-674111"></a>

## USpaceCurveDeformationMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 138 · prototype

```
UE_API void USpaceCurveDeformationMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672018)

<a id="sym-674112"></a>

## USpaceCurveDeformationMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 139 · prototype

```
UE_API bool USpaceCurveDeformationMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672020)

<a id="sym-674113"></a>

## USpaceCurveDeformationMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 140 · prototype

```
UE_API void USpaceCurveDeformationMechanic::OnEndHover()
```

[Разбор связанной реализации](symbols-0673.md#sym-672021)

<a id="sym-674114"></a>

## USpaceCurveDeformationMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 143 · prototype

```
UE_API void USpaceCurveDeformationMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672022)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation, inherited through IClickBehaviorTarget
```

<a id="sym-674115"></a>

## USpaceCurveDeformationMechanic::UpdateSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 160 · prototype

```
UE_API void USpaceCurveDeformationMechanic::UpdateSpatial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672023)

<a id="sym-674116"></a>

## USpaceCurveDeformationMechanic::UpdateRenderGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 171 · prototype

```
UE_API void USpaceCurveDeformationMechanic::UpdateRenderGeometry()
```

[Разбор связанной реализации](symbols-0673.md#sym-672024)

<a id="sym-674117"></a>

## USpaceCurveDeformationMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 203 · prototype

```
UE_API void USpaceCurveDeformationMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0672.md#sym-671999)

Комментарий исходника

```
Callbacks we'll receive from the gizmo proxy
```

<a id="sym-674118"></a>

## USpaceCurveDeformationMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 204 · prototype

```
UE_API void USpaceCurveDeformationMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-671997)

<a id="sym-674119"></a>

## USpaceCurveDeformationMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 205 · prototype

```
UE_API void USpaceCurveDeformationMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0672.md#sym-672000)

<a id="sym-674120"></a>

## USpaceCurveDeformationMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 211 · prototype

```
UE_API void USpaceCurveDeformationMechanic::ClearHover()
```

[Разбор связанной реализации](symbols-0673.md#sym-672019)

<a id="sym-674121"></a>

## USpaceCurveDeformationMechanic::ChangeSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 221 · prototype

```
UE_API void USpaceCurveDeformationMechanic::ChangeSelection(int32 NewPointID,bool AddToSelection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672005)

Комментарий исходника

```
These issue undo/redo change objects, and must therefore not be called in undo/redo code.
```

<a id="sym-674122"></a>

## USpaceCurveDeformationMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 224 · prototype

```
UE_API bool USpaceCurveDeformationMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672002)

Комментарий исходника

```
All of the following do not issue undo/redo change objects.
```

<a id="sym-674123"></a>

## USpaceCurveDeformationMechanic::SelectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 225 · prototype

```
UE_API void USpaceCurveDeformationMechanic::SelectPoint(int32 PointID)
```

[Разбор связанной реализации](symbols-0673.md#sym-672009)

<a id="sym-674124"></a>

## USpaceCurveDeformationMechanic::DeselectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 226 · prototype

```
UE_API bool USpaceCurveDeformationMechanic::DeselectPoint(int32 PointID)
```

[Разбор связанной реализации](symbols-0673.md#sym-672008)

<a id="sym-674125"></a>

## USpaceCurveDeformationMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 227 · prototype

```
UE_API void USpaceCurveDeformationMechanic::UpdateSelection(const TArray<int32> & NewSelection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672006)

<a id="sym-674126"></a>

## USpaceCurveDeformationMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 228 · prototype

```
UE_API void USpaceCurveDeformationMechanic::UpdateGizmoLocation()
```

[Разбор связанной реализации](symbols-0673.md#sym-672007)

<a id="sym-674127"></a>

## USpaceCurveDeformationMechanic::UpdateCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 229 · prototype

```
UE_API void USpaceCurveDeformationMechanic::UpdateCurve(const TArray<UE::Geometry::FFrame3d> & NewPositions)
```

Реализация для этой записи пока не установлена.

<a id="sym-674128"></a>

## FSpaceCurveDeformationMechanicSelectionChange::FSpaceCurveDeformationMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 244 · prototype

```
UE_API FSpaceCurveDeformationMechanicSelectionChange::FSpaceCurveDeformationMechanicSelectionChange(const TArray<int32> & FromIDs,const TArray<int32> & ToIDs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672025)

<a id="sym-674129"></a>

## FSpaceCurveDeformationMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 245 · prototype

```
UE_API void FSpaceCurveDeformationMechanicSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672026)

<a id="sym-674130"></a>

## FSpaceCurveDeformationMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 246 · prototype

```
UE_API void FSpaceCurveDeformationMechanicSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672027)

<a id="sym-674131"></a>

## FSpaceCurveDeformationMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 247 · prototype

```
UE_API FString FSpaceCurveDeformationMechanicSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672028)

<a id="sym-674132"></a>

## FSpaceCurveDeformationMechanicMovementChange::FSpaceCurveDeformationMechanicMovementChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 257 · prototype

```
UE_API FSpaceCurveDeformationMechanicMovementChange::FSpaceCurveDeformationMechanicMovementChange(const TArray<UE::Geometry::FFrame3d> & FromPositions,const TArray<UE::Geometry::FFrame3d> & ToPositions)
```

Реализация для этой записи пока не установлена.

<a id="sym-674133"></a>

## FSpaceCurveDeformationMechanicMovementChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 259 · prototype

```
UE_API void FSpaceCurveDeformationMechanicMovementChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672030)

<a id="sym-674134"></a>

## FSpaceCurveDeformationMechanicMovementChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 260 · prototype

```
UE_API void FSpaceCurveDeformationMechanicMovementChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672031)

<a id="sym-674135"></a>

## FSpaceCurveDeformationMechanicMovementChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpaceCurveDeformationMechanic.h, строка 261 · prototype

```
UE_API FString FSpaceCurveDeformationMechanicMovementChange::ToString() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672032)

<a id="sym-674136"></a>

## USpatialCurveDistanceMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpatialCurveDistanceMechanic.h, строка 32 · prototype

```
UE_API void USpatialCurveDistanceMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0673.md#sym-672033)

<a id="sym-674137"></a>

## USpatialCurveDistanceMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpatialCurveDistanceMechanic.h, строка 33 · prototype

```
UE_API void USpatialCurveDistanceMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672037)

<a id="sym-674138"></a>

## USpatialCurveDistanceMechanic::InitializePolyCurve

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpatialCurveDistanceMechanic.h, строка 37 · prototype

```
UE_API void USpatialCurveDistanceMechanic::InitializePolyCurve(const TArray<FVector3d> & CurvePoints,const FTransform3d & Transform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672034)

<a id="sym-674139"></a>

## USpatialCurveDistanceMechanic::InitializePolyLoop

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpatialCurveDistanceMechanic.h, строка 38 · prototype

```
UE_API void USpatialCurveDistanceMechanic::InitializePolyLoop(const TArray<FVector3d> & CurvePoints,const FTransform3d & Transform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672035)

<a id="sym-674140"></a>

## USpatialCurveDistanceMechanic::UpdateCurrentDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Mechanics/SpatialCurveDistanceMechanic.h, строка 43 · prototype

```
UE_API void USpatialCurveDistanceMechanic::UpdateCurrentDistance(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0673.md#sym-672036)

Комментарий исходника

```
Update the current distance/height based on the input world ray
```

<a id="sym-674141"></a>

## UMeshOpPreviewWithBackgroundCompute::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 64 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::Setup(UWorld * InWorld,UE::Geometry::IDynamicMeshOperatorFactory * OpGenerator)
```

Комментарий исходника

```
@param InWorld the Preview mesh actor will be created in this UWorld
@param OpGenerator This factory is called to create new MeshOperators on-demand
```

<a id="sym-674142"></a>

## UMeshOpPreviewWithBackgroundCompute::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 66 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::Setup(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0673.md#sym-672040)

<a id="sym-674143"></a>

## UMeshOpPreviewWithBackgroundCompute::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 71 · prototype

```
UE_API FDynamicMeshOpResult UMeshOpPreviewWithBackgroundCompute::Shutdown()
```

[Разбор связанной реализации](symbols-0673.md#sym-672044)

Комментарий исходника

```
Terminate any active computation and return the current Preview Mesh/Transform
```

<a id="sym-674144"></a>

## UMeshOpPreviewWithBackgroundCompute::ChangeOpFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 77 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::ChangeOpFactory(UE::Geometry::IDynamicMeshOperatorFactory * OpGenerator)
```

Комментарий исходника

```
Stops any running computes and swaps in a different op generator. Does not 
update the preview mesh or start a new compute.
```

<a id="sym-674145"></a>

## UMeshOpPreviewWithBackgroundCompute::ClearOpFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 80 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::ClearOpFactory()
```

[Разбор связанной реализации](symbols-0673.md#sym-672043)

<a id="sym-674146"></a>

## UMeshOpPreviewWithBackgroundCompute::CancelCompute

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 85 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::CancelCompute()
```

[Разбор связанной реализации](symbols-0673.md#sym-672045)

Комментарий исходника

```
Cancel the active computation without returning anything. Doesn't destroy the mesh.
```

<a id="sym-674147"></a>

## UMeshOpPreviewWithBackgroundCompute::Cancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 91 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::Cancel()
```

[Разбор связанной реализации](symbols-0673.md#sym-672046)

Комментарий исходника

```
Terminate any active computation without returning anything. Destroys the preview
mesh.
```

<a id="sym-674148"></a>

## UMeshOpPreviewWithBackgroundCompute::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 97 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0673.md#sym-672047)

Комментарий исходника

```
Tick the background computation and Preview update. 
@warning this must be called regularly for the class to function properly
```

<a id="sym-674149"></a>

## UMeshOpPreviewWithBackgroundCompute::InvalidateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 108 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::InvalidateResult()
```

[Разбор связанной реализации](symbols-0673.md#sym-672050)

Комментарий исходника

```
Request that the current computation be canceled and a new one started
```

<a id="sym-674150"></a>

## UMeshOpPreviewWithBackgroundCompute::HaveValidResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 113 · function

```
bool UMeshOpPreviewWithBackgroundCompute::HaveValidResult() const
```

AST · строки 113–113

```
113 Возвращает bResultValid
```

<a id="sym-674151"></a>

## UMeshOpPreviewWithBackgroundCompute::GetValidResultComputeTime

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 115 · function

```
double UMeshOpPreviewWithBackgroundCompute::GetValidResultComputeTime() const
```

AST · строки 115–122

```
117 Если (HaveValidResult())
119   Возвращает ValidResultComputeTimeSeconds
121 Возвращает -1
```

<a id="sym-674152"></a>

## UMeshOpPreviewWithBackgroundCompute::HaveValidNonEmptyResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 128 · function

```
bool UMeshOpPreviewWithBackgroundCompute::HaveValidNonEmptyResult() const
```

AST · строки 128–128

```
128 Возвращает bResultValid && PreviewMesh && PreviewMesh->GetMesh() && PreviewMesh->GetMesh()->TriangleCount() > 0
```

<a id="sym-674153"></a>

## UMeshOpPreviewWithBackgroundCompute::HaveEmptyResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 133 · function

```
bool UMeshOpPreviewWithBackgroundCompute::HaveEmptyResult() const
```

AST · строки 133–133

```
133 Возвращает bResultValid && PreviewMesh && PreviewMesh->GetMesh() && PreviewMesh->GetMesh()->TriangleCount() == 0
```

<a id="sym-674154"></a>

## UMeshOpPreviewWithBackgroundCompute::GetCurrentResultCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 141 · prototype

```
UE_API bool UMeshOpPreviewWithBackgroundCompute::GetCurrentResultCopy(FDynamicMesh3 & MeshOut,bool bOnlyIfValid=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672051)

Комментарий исходника

```
Read back a copy of current preview mesh.
@param bOnlyIfValid if true, then only create mesh copy if HaveValidResult() == true
@return true if MeshOut was initialized
```

<a id="sym-674155"></a>

## UMeshOpPreviewWithBackgroundCompute::ProcessCurrentMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 149 · prototype

```
UE_API bool UMeshOpPreviewWithBackgroundCompute::ProcessCurrentMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc,bool bOnlyIfValid=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672053)

Комментарий исходника

```
Allow an external function to safely access the PreviewMesh's mesh 
@param bOnlyIfValid if true, then only call ProcessFunc if current result is valid, ie HaveValidResult() == true. Default false.
@return true if ProcessFunc was called
```

<a id="sym-674156"></a>

## UMeshOpPreviewWithBackgroundCompute::GetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 152 · function

```
UWorld * UMeshOpPreviewWithBackgroundCompute::GetWorld() const
```

Возвращает результат PreviewWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает PreviewWorld.Get()
```

<a id="sym-674157"></a>

## UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 162 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials(UMaterialInterface * StandardMaterial,UMaterialInterface * InProgressMaterial)
```

[Разбор связанной реализации](symbols-0673.md#sym-672054)

Комментарий исходника

```
Configure the Standard and In-Progress materials
```

<a id="sym-674158"></a>

## UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 170 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::ConfigureMaterials(TArray<UMaterialInterface * > StandardMaterials,UMaterialInterface * InProgressMaterial,UMaterialInterface * SecondaryMaterial=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672055)

Комментарий исходника

```
Configure the Standard and In-Progress materials
@param StandardMaterials list of materials corresponding to MaterialIDs on the Mesh
@param InProgressMaterial material displayed if the background compute takes longer than WorkingMaterialDelay
@param SecondaryMaterial optional secondary material passed to mesh component, call PreviewMesh->EnableSecondaryTriangleBuffers to enable
```

<a id="sym-674159"></a>

## UMeshOpPreviewWithBackgroundCompute::ConfigurePreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 180 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::ConfigurePreviewMaterials(UMaterialInterface * InProgressMaterial,UMaterialInterface * SecondaryMaterial)
```

[Разбор связанной реализации](symbols-0673.md#sym-672056)

Комментарий исходника

```
Configure the In-Progress and Secondary Materials
@param InProgressMaterial material displayed if the background compute takes longer than WorkingMaterialDelay
@param SecondaryMaterial optional secondary material passed to mesh component, call PreviewMesh->EnableSecondaryTriangleBuffers to enable
```

<a id="sym-674160"></a>

## UMeshOpPreviewWithBackgroundCompute::DisablePreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 185 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::DisablePreviewMaterials()
```

[Разбор связанной реализации](symbols-0673.md#sym-672057)

Комментарий исходника

```
Disable the In Progress and Secondary Materials
```

<a id="sym-674161"></a>

## UMeshOpPreviewWithBackgroundCompute::SetVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 190 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::SetVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0673.md#sym-672058)

Комментарий исходника

```
Set the visibility of the Preview mesh
```

<a id="sym-674162"></a>

## UMeshOpPreviewWithBackgroundCompute::SetIsMeshTopologyConstant

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 202 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::SetIsMeshTopologyConstant(bool bOn,EMeshRenderAttributeFlags ChangingAttributes=EMeshRenderAttributeFlags::AllVertexAttribs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672059)

Комментарий исходника

```
If set to true, then it will be assumed that the mesh topology (i.e. triangle/edge connectivity) remains constant,
which will allow updates after the first one to modify existing render proxy buffers rather than creating entirely
new ones. This will give a significant speedup to tools that do not add/remove vertices or affect their connectivity.

@param bOn
@param ChangingAttributes If bOn is set to true, determines which attributes need updating. For instance, if a tool 
 moves verts without changing their UV's, then one would probably pass "EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals".
 Has no effect if bOn was set to false.
```

<a id="sym-674163"></a>

## UMeshOpPreviewWithBackgroundCompute::SetWorkingMaterialDelay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 207 · function

```
void UMeshOpPreviewWithBackgroundCompute::SetWorkingMaterialDelay(float TimeInSeconds)
```

Выполняет присваивание SecondsBeforeWorkingMaterial из TimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–207

```
207 Записывает в SecondsBeforeWorkingMaterial значение TimeInSeconds
```

<a id="sym-674164"></a>

## UMeshOpPreviewWithBackgroundCompute::IsUsingWorkingMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 212 · prototype

```
UE_API bool UMeshOpPreviewWithBackgroundCompute::IsUsingWorkingMaterial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672060)

Комментарий исходника

```
@return true if currently using the 'in progress' working material
```

<a id="sym-674165"></a>

## UMeshOpPreviewWithBackgroundCompute::SetMaxActiveBackgroundTasks

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 215 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::SetMaxActiveBackgroundTasks(int32 NewMaxTasks)
```

[Разбор связанной реализации](symbols-0673.md#sym-672048)

Комментарий исходника

```
Configure the maximum allowed number of background tasks
```

<a id="sym-674166"></a>

## UMeshOpPreviewWithBackgroundCompute::SetMaxActiveBackgroundTasksFromMeshSizeHeuristic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 218 · function

```
void UMeshOpPreviewWithBackgroundCompute::SetMaxActiveBackgroundTasksFromMeshSizeHeuristic(int32 InputMeshTriangleCount,int32 MaxSimultaneousTrianglesToProcess=10000000,int32 MaxShouldNotExceed=20)
```

AST · строки 218–221

```
220 Вызывает SetMaxActiveBackgroundTasks(FMath::Clamp(MaxSimultaneousTrianglesToProcess / FMath::Max(1, InputMeshTriangleCount), 1, MaxShouldNotExceed))
```

<a id="sym-674167"></a>

## UMeshOpPreviewWithBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 227 · prototype

```
UMeshOpPreviewWithBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMeshUpdated,UMeshOpPreviewWithBackgroundCompute *)
```

Явное объявление · строки 227–227

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMeshUpdated,UMeshOpPreviewWithBackgroundCompute *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674168"></a>

## UMeshOpPreviewWithBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 231 · prototype

```
UMeshOpPreviewWithBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOpCompleted,const UE::Geometry::FDynamicMeshOperator *)
```

Явное объявление · строки 231–231

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpCompleted,const UE::Geometry::FDynamicMeshOperator *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674169"></a>

## UMeshOpPreviewWithBackgroundCompute::UpdateResults

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 288 · prototype

```
UE_API void UMeshOpPreviewWithBackgroundCompute::UpdateResults()
```

[Разбор связанной реализации](symbols-0673.md#sym-672049)

Комментарий исходника

```
update the PreviewMesh if a new result is available from BackgroundCompute
```

<a id="sym-674170"></a>

## TGenericDataBackgroundCompute::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 327 · function

```
void TGenericDataBackgroundCompute::Setup(FactoryType * OpGenerator)
```

AST · строки 327–331

```
329 Записывает в BackgroundCompute значение MakeUnique<ComputeSourceType>(OpGenerator)
330 Записывает в bResultValid значение false
```

<a id="sym-674171"></a>

## TGenericDataBackgroundCompute::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 336 · function

```
TUniquePtr<ResultDataType> TGenericDataBackgroundCompute::Shutdown()
```

AST · строки 336–340

```
338 Вызывает BackgroundCompute->CancelActiveCompute()
339 Возвращает MoveTemp(CurrentResult)
```

<a id="sym-674172"></a>

## TGenericDataBackgroundCompute::Cancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 345 · function

```
void TGenericDataBackgroundCompute::Cancel()
```

Передаёт управление BackgroundCompute->CancelActiveCompute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает BackgroundCompute->CancelActiveCompute()
```

<a id="sym-674173"></a>

## TGenericDataBackgroundCompute::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 354 · function

```
void TGenericDataBackgroundCompute::Tick(float DeltaTime)
```

AST · строки 354–361

```
356 Если (BackgroundCompute)
358   Вызывает BackgroundCompute->Tick(DeltaTime)
360 Вызывает UpdateResults()
```

<a id="sym-674174"></a>

## TGenericDataBackgroundCompute::InvalidateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 370 · function

```
void TGenericDataBackgroundCompute::InvalidateResult()
```

AST · строки 370–378

```
372 Вызывает check(BackgroundCompute)
373 Если (BackgroundCompute)
375   Вызывает BackgroundCompute->NotifyActiveComputeInvalidated()
376   Записывает в bResultValid значение false
```

<a id="sym-674175"></a>

## TGenericDataBackgroundCompute::HaveValidResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 383 · function

```
bool TGenericDataBackgroundCompute::HaveValidResult() const
```

AST · строки 383–383

```
383 Возвращает bResultValid
```

<a id="sym-674176"></a>

## TGenericDataBackgroundCompute::GetElapsedComputeTime

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 388 · function

```
float TGenericDataBackgroundCompute::GetElapsedComputeTime() const
```

AST · строки 388–396

```
390 Вызывает check(BackgroundCompute)
391 Если (BackgroundCompute)
393   Возвращает (float)BackgroundCompute->GetElapsedComputeTime()
395 Возвращает 0.f
```

<a id="sym-674177"></a>

## TGenericDataBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 403 · prototype

```
TGenericDataBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOpCompleted,const OperatorType *)
```

Явное объявление · строки 403–403

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpCompleted,const OperatorType *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674178"></a>

## TGenericDataBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 407 · prototype

```
TGenericDataBackgroundCompute::DECLARE_MULTICAST_DELEGATE_OneParam(FOnResultUpdated,const TUniquePtr<ResultDataType> &)
```

Явное объявление · строки 407–407

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnResultUpdated,const TUniquePtr<ResultDataType> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674179"></a>

## TGenericDataBackgroundCompute::UpdateResults

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshOpPreviewHelpers.h, строка 422 · function

```
void TGenericDataBackgroundCompute::UpdateResults()
```

AST · строки 422–439

```
424 Вызывает check(BackgroundCompute)
425 Если (BackgroundCompute)
427   Объявляет — UE::Geometry::EBackgroundComputeTaskStatus Status = BackgroundCompute->CheckStatus().TaskStatus;
428   Если (Status == UE::Geometry::EBackgroundComputeTaskStatus::ValidResultAvailable)
430     Объявляет — TUniquePtr<OperatorType> ResultOp = BackgroundCompute->ExtractResult();
431     Вызывает OnOpCompleted.Broadcast(ResultOp.Get())
433     Записывает в CurrentResult значение ResultOp->ExtractResult()
434     Записывает в bResultValid значение true
436     Вызывает OnResultUpdated.Broadcast(CurrentResult)
```

<a id="sym-674180"></a>

## IMeshSculptLayersManager::HasSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshSculptLayersManagerAPI.h, строка 26 · function

```
bool IMeshSculptLayersManager::HasSculptLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-674181"></a>

## IMeshSculptLayersManager::NumLockedBaseSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/MeshSculptLayersManagerAPI.h, строка 32 · function

```
int32 IMeshSculptLayersManager::NumLockedBaseSculptLayers() const
```

AST · строки 32–35

```
34 Возвращает 0
```

<a id="sym-674182"></a>

## FModelingComponentsModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsModule.h, строка 13 · prototype

```
void FModelingComponentsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0673.md#sym-672061)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-674183"></a>

## FModelingComponentsModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsModule.h, строка 14 · prototype

```
void FModelingComponentsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0673.md#sym-672063)

<a id="sym-674184"></a>

## FModelingComponentsModule::OnPostEngineInit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsModule.h, строка 17 · prototype

```
void FModelingComponentsModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0673.md#sym-672062)

Комментарий исходника

```
registered in StartupModule() with FCoreDelegates::OnPostEngineInit and called once
```

<a id="sym-674185"></a>

## UModelingComponentsSettings::GetContainerName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 26 · function

```
FName UModelingComponentsSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FName("Project")
```

<a id="sym-674186"></a>

## UModelingComponentsSettings::GetCategoryName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 27 · function

```
FName UModelingComponentsSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FName("Plugins")
```

<a id="sym-674187"></a>

## UModelingComponentsSettings::GetSectionName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 28 · function

```
FName UModelingComponentsSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "Modeling Mode Tools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FName("Modeling Mode Tools")
```

<a id="sym-674188"></a>

## UModelingComponentsSettings::GetSectionText

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 30 · prototype

```
UE_API FText UModelingComponentsSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672064)

<a id="sym-674189"></a>

## UModelingComponentsSettings::GetSectionDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 31 · prototype

```
UE_API FText UModelingComponentsSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672065)

<a id="sym-674190"></a>

## UModelingComponentsSettings::ApplyDefaultsToCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 65 · prototype

```
UE_API void UModelingComponentsSettings::ApplyDefaultsToCreateMeshObjectParams(FCreateMeshObjectParams & Params)
```

[Разбор связанной реализации](symbols-0673.md#sym-672068)

<a id="sym-674191"></a>

## UModelingComponentsEditorSettings::GetContainerName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 96 · function

```
FName UModelingComponentsEditorSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FName("Editor")
```

<a id="sym-674192"></a>

## UModelingComponentsEditorSettings::GetCategoryName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 97 · function

```
FName UModelingComponentsEditorSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FName("Plugins")
```

<a id="sym-674193"></a>

## UModelingComponentsEditorSettings::GetSectionName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 98 · function

```
FName UModelingComponentsEditorSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "Modeling Mode Tools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FName("Modeling Mode Tools")
```

<a id="sym-674194"></a>

## UModelingComponentsEditorSettings::GetSectionText

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 101 · prototype

```
UE_API FText UModelingComponentsEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672066)

<a id="sym-674195"></a>

## UModelingComponentsEditorSettings::GetSectionDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingComponentsSettings.h, строка 102 · prototype

```
UE_API FText UModelingComponentsEditorSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672067)

<a id="sym-674196"></a>

## FCreateMeshObjectParams::FCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 87 · prototype

```
UE_API FCreateMeshObjectParams::FCreateMeshObjectParams(bool bConstructWithDefaultModelingComponentSettings=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672069)

Комментарий исходника

```
@param bConstructWithDefaultModelingComponentSettings	Whether to initialize with the default project settings.
Note the modeling component settings will not be used if the CVar "modeling.CreateMesh.IgnoreProjectSettings" is enabled
```

<a id="sym-674197"></a>

## FCreateMeshObjectParams::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 198 · prototype

```
UE_API void FCreateMeshObjectParams::SetMesh(FMeshDescription && MeshDescriptionIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672070)

<a id="sym-674198"></a>

## FCreateMeshObjectParams::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 199 · prototype

```
UE_API void FCreateMeshObjectParams::SetMesh(const UE::Geometry::FDynamicMesh3 * DynamicMeshIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672071)

<a id="sym-674199"></a>

## FCreateMeshObjectParams::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 200 · prototype

```
UE_API void FCreateMeshObjectParams::SetMesh(UE::Geometry::FDynamicMesh3 && DynamicMeshIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672072)

<a id="sym-674200"></a>

## FCreateMeshObjectResult::IsOK

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 231 · function

```
bool FCreateMeshObjectResult::IsOK() const
```

Результат определяет оператор == для левого операнда ResultCode и правого операнда ECreateModelingObjectResult::Ok.

AST · строки 231–231

```
231 Возвращает ResultCode == ECreateModelingObjectResult::Ok
```

<a id="sym-674201"></a>

## FCreateTextureObjectResult::IsOK

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 316 · function

```
bool FCreateTextureObjectResult::IsOK() const
```

Результат определяет оператор == для левого операнда ResultCode и правого операнда ECreateModelingObjectResult::Ok.

AST · строки 316–316

```
316 Возвращает ResultCode == ECreateModelingObjectResult::Ok
```

<a id="sym-674202"></a>

## FCreateMaterialObjectResult::IsOK

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 384 · function

```
bool FCreateMaterialObjectResult::IsOK() const
```

Результат определяет оператор == для левого операнда ResultCode и правого операнда ECreateModelingObjectResult::Ok.

AST · строки 384–384

```
384 Возвращает ResultCode == ECreateModelingObjectResult::Ok
```

<a id="sym-674203"></a>

## FCreateActorResult::IsOK

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 450 · function

```
bool FCreateActorResult::IsOK() const
```

Результат определяет оператор == для левого операнда ResultCode и правого операнда ECreateModelingObjectResult::Ok.

AST · строки 450–450

```
450 Возвращает ResultCode == ECreateModelingObjectResult::Ok
```

<a id="sym-674204"></a>

## FCreateComponentResult::IsOK

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 500 · function

```
bool FCreateComponentResult::IsOK() const
```

Результат определяет оператор == для левого операнда ResultCode и правого операнда ECreateModelingObjectResult::Ok.

AST · строки 500–500

```
500 Возвращает ResultCode == ECreateModelingObjectResult::Ok
```

<a id="sym-674205"></a>

## UModelingObjectsCreationAPI::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 534 · function

```
FCreateMeshObjectResult UModelingObjectsCreationAPI::CreateMeshObject(const FCreateMeshObjectParams & CreateMeshParams)
```

AST · строки 534–534

```
534 Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674206"></a>

## UModelingObjectsCreationAPI::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 541 · function

```
FCreateTextureObjectResult UModelingObjectsCreationAPI::CreateTextureObject(const FCreateTextureObjectParams & CreateTexParams)
```

AST · строки 541–541

```
541 Возвращает FCreateTextureObjectResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674207"></a>

## UModelingObjectsCreationAPI::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 548 · function

```
FCreateMaterialObjectResult UModelingObjectsCreationAPI::CreateMaterialObject(const FCreateMaterialObjectParams & CreateMaterialParams)
```

AST · строки 548–548

```
548 Возвращает FCreateMaterialObjectResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674208"></a>

## UModelingObjectsCreationAPI::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 555 · function

```
FCreateActorResult UModelingObjectsCreationAPI::CreateNewActor(const FCreateActorParams & CreateActorParams)
```

AST · строки 555–555

```
555 Возвращает FCreateActorResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674209"></a>

## UModelingObjectsCreationAPI::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 562 · function

```
FCreateComponentResult UModelingObjectsCreationAPI::CreateNewComponentOnActor(const FCreateComponentParams & CreateComponentParams)
```

AST · строки 562–562

```
562 Возвращает FCreateComponentResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674210"></a>

## UModelingObjectsCreationAPI::HasMoveVariants

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 572 · function

```
bool UModelingObjectsCreationAPI::HasMoveVariants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 572–572

```
572 Возвращает false
```

<a id="sym-674211"></a>

## UModelingObjectsCreationAPI::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 574 · function

```
FCreateMeshObjectResult UModelingObjectsCreationAPI::CreateMeshObject(FCreateMeshObjectParams && CreateMeshParams)
```

AST · строки 574–574

```
574 Возвращает FCreateMeshObjectResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674212"></a>

## UModelingObjectsCreationAPI::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 575 · function

```
FCreateTextureObjectResult UModelingObjectsCreationAPI::CreateTextureObject(FCreateTextureObjectParams && CreateTexParams)
```

AST · строки 575–575

```
575 Возвращает FCreateTextureObjectResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674213"></a>

## UModelingObjectsCreationAPI::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 576 · function

```
FCreateMaterialObjectResult UModelingObjectsCreationAPI::CreateMaterialObject(FCreateMaterialObjectParams && CreateMaterialParams)
```

AST · строки 576–576

```
576 Возвращает FCreateMaterialObjectResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674214"></a>

## UModelingObjectsCreationAPI::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 577 · function

```
FCreateActorResult UModelingObjectsCreationAPI::CreateNewActor(FCreateActorParams && CreateActorParams)
```

AST · строки 577–577

```
577 Возвращает FCreateActorResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674215"></a>

## UModelingObjectsCreationAPI::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 578 · function

```
FCreateComponentResult UModelingObjectsCreationAPI::CreateNewComponentOnActor(FCreateComponentParams && CreateComponentParams)
```

AST · строки 578–578

```
578 Возвращает FCreateComponentResult{ ECreateModelingObjectResult::Failed_Unknown }
```

<a id="sym-674216"></a>

## UE::Modeling::CreateMeshObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 597 · prototype

```
FCreateMeshObjectResult UE::Modeling::CreateMeshObject(UInteractiveToolManager * ToolManager,FCreateMeshObjectParams && CreateMeshParams)
```

[Разбор связанной реализации](symbols-0673.md#sym-672073)

Комментарий исходника

```
Create a new mesh object based on the data in CreateMeshParams.
This is a convenience function that will try to locate a UModelingObjectsCreationAPI instance in the ToolManager's ContextObjectStore,
and then call UModelingObjectsCreationAPI::CreateMeshObject()
@return a results data structure, containing a result code and information about any new objects created
```

<a id="sym-674217"></a>

## UE::Modeling::CreateTextureObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 606 · prototype

```
FCreateTextureObjectResult UE::Modeling::CreateTextureObject(UInteractiveToolManager * ToolManager,FCreateTextureObjectParams && CreateTexParams)
```

[Разбор связанной реализации](symbols-0673.md#sym-672074)

Комментарий исходника

```
Create a new texture object based on the data in CreateTexParams.
This is a convenience function that will try to locate a UModelingObjectsCreationAPI instance in the ToolManager's ContextObjectStore,
and then call UModelingObjectsCreationAPI::CreateTextureObject()
@return a results data structure, containing a result code and information about any new objects created
```

<a id="sym-674218"></a>

## UE::Modeling::CreateMaterialObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 615 · prototype

```
FCreateMaterialObjectResult UE::Modeling::CreateMaterialObject(UInteractiveToolManager * ToolManager,FCreateMaterialObjectParams && CreateMaterialParams)
```

[Разбор связанной реализации](symbols-0673.md#sym-672075)

Комментарий исходника

```
Create a new material object based on the data in CreateMaterialParams.
This is a convenience function that will try to locate a UModelingObjectsCreationAPI instance in the ToolManager's ContextObjectStore,
and then call UModelingObjectsCreationAPI::CreateMaterialObject()
@return a results data structure, containing a result code and information about any new objects created
```

<a id="sym-674219"></a>

## UE::Modeling::CreateNewActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 624 · prototype

```
FCreateActorResult UE::Modeling::CreateNewActor(UInteractiveToolManager * ToolManager,FCreateActorParams && CreateActorParams)
```

[Разбор связанной реализации](symbols-0673.md#sym-672076)

Комментарий исходника

```
Create a new actor based on the data in CreateActorParams.
This is a convenience function that will try to locate a UModelingObjectsCreationAPI instance in the ToolManager's ContextObjectStore,
and then call UModelingObjectsCreationAPI::CreateNewActor()
@return a results data structure, containing a result code and information about any new objects created
```

<a id="sym-674220"></a>

## UE::Modeling::CreateNewComponentOnActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 632 · prototype

```
FCreateComponentResult UE::Modeling::CreateNewComponentOnActor(UInteractiveToolManager * ToolManager,FCreateComponentParams && CreateComponentParams)
```

[Разбор связанной реализации](symbols-0673.md#sym-672077)

Комментарий исходника

```
Create a new component on an actor based on the data in CreateComponentParams.
This is a convenience function that will try to locate a UModelingObjectsCreationAPI instance in the ToolManager's ContextObjectStore,
and then call UModelingObjectsCreationAPI::CreateNewComponentOnActor()
@return a results data structure, containing a result code and information about any new objects created
```

<a id="sym-674221"></a>

## UE::Modeling::StripGeneratedAssetSuffixFromName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 639 · prototype

```
FString UE::Modeling::StripGeneratedAssetSuffixFromName(FString InputName)
```

[Разбор связанной реализации](symbols-0673.md#sym-672079)

Комментарий исходника

```
Strip the appended auto-generated _UUID suffix on the given string, if we can detect one
@param InputName input string that may have _UUID suffix
@return InputName without _UUID suffix
```

<a id="sym-674222"></a>

## UE::Modeling::GenerateRandomShortHexString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 647 · prototype

```
FString UE::Modeling::GenerateRandomShortHexString(int32 NumChars=8)
```

[Разбор связанной реализации](symbols-0673.md#sym-672080)

Комментарий исходника

```
Generate a N-letter GUID string that contains only hex digits,
and contains at least one letter and one number. Used to create _UUID suffixes
for making asset names unique, etc.
```

<a id="sym-674223"></a>

## UE::Modeling::GetComponentAssetBaseName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingObjectsCreationAPI.h, строка 658 · prototype

```
FString UE::Modeling::GetComponentAssetBaseName(UActorComponent * Component,bool bRemoveAutoGeneratedSuffixes=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672078)

Комментарий исходника

```
Look up the name for the Asset underlying the given Component, if there is one.
Optionally Strip off the appended auto-generated UUID string if we can detect one.
If there is not a known underlying asset, returns the Component's name
@param Component the Component we want the Asset Base Name for
@param bRemoveAutoGeneratedSuffixes strip off generated UUID suffix if one is detected (default true)
@return the Name for the Component
```

<a id="sym-674224"></a>

## IModelingToolExternalDynamicMeshUpdateAPI::AllowToolMeshUpdates

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolExternalMeshUpdateAPI.h, строка 30 · function

```
bool IModelingToolExternalDynamicMeshUpdateAPI::AllowToolMeshUpdates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-674225"></a>

## IModelingToolExternalDynamicMeshUpdateAPI::UpdateToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolExternalMeshUpdateAPI.h, строка 33 · function

```
void IModelingToolExternalDynamicMeshUpdateAPI::UpdateToolMeshes(TFunctionRef<TUniquePtr<FMeshRegionChangeBase> (UE::Geometry::FDynamicMesh3 &,int32 MeshIdx)> UpdateMesh)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-674226"></a>

## IModelingToolExternalDynamicMeshUpdateAPI::ProcessToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolExternalMeshUpdateAPI.h, строка 36 · function

```
void IModelingToolExternalDynamicMeshUpdateAPI::ProcessToolMeshes(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &,int32 MeshIdx)> UpdateMesh) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-674227"></a>

## IModelingToolExternalDynamicMeshUpdateAPI::NumToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolExternalMeshUpdateAPI.h, строка 39 · function

```
int32 IModelingToolExternalDynamicMeshUpdateAPI::NumToolMeshes() const
```

AST · строки 39–42

```
41 Возвращает 0
```

<a id="sym-674228"></a>

## UE::ToolTarget::GetTargetActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 40 · prototype

```
AActor * UE::ToolTarget::GetTargetActor(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672081)

Комментарий исходника

```
@return the AActor backing a ToolTarget, or nullptr if there is no such Actor
```

<a id="sym-674229"></a>

## UE::ToolTarget::GetTargetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 46 · prototype

```
UPrimitiveComponent * UE::ToolTarget::GetTargetComponent(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672083)

Комментарий исходника

```
@return the UPrimitiveComponent backing a ToolTarget, or nullptr if there is no such Component
```

<a id="sym-674230"></a>

## UE::ToolTarget::GetTargetSceneComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 51 · prototype

```
USceneComponent * UE::ToolTarget::GetTargetSceneComponent(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672084)

Комментарий исходника

```
@return the UActorComponent backing a ToolTarget, or nullptr if there is no such Component
```

<a id="sym-674231"></a>

## UE::ToolTarget::GetHumanReadableName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 56 · prototype

```
FString UE::ToolTarget::GetHumanReadableName(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672085)

Комментарий исходника

```
@return a human readable identifier for a ToolTarget, based on the underlying nature of it.
```

<a id="sym-674232"></a>

## UE::ToolTarget::HideSourceObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 62 · prototype

```
bool UE::ToolTarget::HideSourceObject(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672086)

Комментарий исходника

```
Hide the "Source Object" (eg PrimitiveComponent, Actor, etc) backing a ToolTarget
@return true on success
```

<a id="sym-674233"></a>

## UE::ToolTarget::ShowSourceObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 68 · prototype

```
bool UE::ToolTarget::ShowSourceObject(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672087)

Комментарий исходника

```
Show the "Source Object" (eg PrimitiveComponent, Actor, etc) backing a ToolTarget
@return true on success
```

<a id="sym-674234"></a>

## UE::ToolTarget::SetSourceObjectVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 74 · prototype

```
bool UE::ToolTarget::SetSourceObjectVisible(UToolTarget * Target,bool bVisible)
```

[Разбор связанной реализации](symbols-0673.md#sym-672088)

Комментарий исходника

```
Show or Hide the "Source Object" (eg PrimitiveComponent, Actor, etc) backing a ToolTarget
@return true on success
```

<a id="sym-674235"></a>

## UE::ToolTarget::GetLocalToWorldTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 79 · prototype

```
FTransform3d UE::ToolTarget::GetLocalToWorldTransform(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672089)

Комментарий исходника

```
@return the local-to-world Transform underlying a ToolTarget, eg the Component or Actor transform
```

<a id="sym-674236"></a>

## UE::ToolTarget::GetMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 87 · prototype

```
FComponentMaterialSet UE::ToolTarget::GetMaterialSet(UToolTarget * Target,bool bPreferAssetMaterials=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672090)

Комментарий исходника

```
Fetch the Material Set on the object underlying a ToolTarget. In cases where there are (eg) 
separate Component and Asset material sets, prefers the Component material set
@param bPreferAssetMaterials if true, prefer an Asset material set, if available
@return a valid MaterialSet
```

<a id="sym-674237"></a>

## UE::ToolTarget::CommitMaterialSetUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 94 · prototype

```
bool UE::ToolTarget::CommitMaterialSetUpdate(UToolTarget * Target,const FComponentMaterialSet & UpdatedMaterials,bool bApplyToAsset=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672091)

Комментарий исходника

```
Update the material set of the Target
@param bApplyToAsset In situations where the Target has both Component-level and Asset-level materials, this specifies which should be updated (this flag is passed to the IMaterialProvider, which may or may not respect it)
```

<a id="sym-674238"></a>

## UE::ToolTarget::GetMeshDescriptionLODs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 106 · prototype

```
TArray<EMeshLODIdentifier> UE::ToolTarget::GetMeshDescriptionLODs(UToolTarget * Target,bool & bOutTargetSupportsLODs,bool bOnlyReturnDefaultLOD=false,bool bExcludeAutoGeneratedLODs=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672092)

Комментарий исходника

```
@param Target					The tool target to query for LODs
@param bOutTargetSupportsLODs	Will be set to 'false' if the target does not support querying MeshDescriptions with LODs
@param bOnlyReturnDefaultLOD		If true, always return an array of just the Default LOD
@param bExcludeAutoGeneratedLODs	If true, exclude any auto-generated LODs (which have no associated Mesh Description) from the LOD list
@return An array of valid LODs for the mesh data underlying the ToolTarget, or just the Default LOD if the target doesn't support LODs or bOnlyReturnDefaultLOD is true
```

<a id="sym-674239"></a>

## UE::ToolTarget::GetTargetMeshDescriptionLOD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 118 · prototype

```
EMeshLODIdentifier UE::ToolTarget::GetTargetMeshDescriptionLOD(UToolTarget * Target,bool & bOutTargetSupportsLODs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672093)

Комментарий исходника

```
Return identifier for the mesh LOD that a ToolTarget represents, if defined for the given ToolTarget
@param Target					The tool target to query for LODs
@param bOutTargetSupportsLODs	Will be set to 'false' if the target does not support querying MeshDescriptions with LODs
@return LODIdentifier for current LOD that would be provided/edited by the ToolTarget, or the Default LODIdentifier if the target doesn't support LODs or bOnlyReturnDefaultLOD is true
```

<a id="sym-674240"></a>

## UE::ToolTarget::GetMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 126 · prototype

```
const FMeshDescription * UE::ToolTarget::GetMeshDescription(UToolTarget * Target,const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672094)

Комментарий исходника

```
@return the MeshDescription underlying a ToolTarget, if it has such a mesh. May be generated internally by the ToolTarget. May be nullptr if the Target does not have a mesh.
```

<a id="sym-674241"></a>

## UE::ToolTarget::GetEmptyMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 133 · prototype

```
FMeshDescription UE::ToolTarget::GetEmptyMeshDescription(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672095)

Комментарий исходника

```
@return an empty MeshDescription with attributes already registered appropriate to the target.
```

<a id="sym-674242"></a>

## UE::ToolTarget::GetMeshDescriptionCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 140 · prototype

```
FMeshDescription UE::ToolTarget::GetMeshDescriptionCopy(UToolTarget * Target,const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672096)

Комментарий исходника

```
Return a copy of the MeshDescription underlying a ToolTarget
@return a new MeshDescription, which may be empty if the Target doesn't have a mesh
```

<a id="sym-674243"></a>

## UE::ToolTarget::GetDynamicMeshCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 151 · prototype

```
UE::Geometry::FDynamicMesh3 UE::ToolTarget::GetDynamicMeshCopy(UToolTarget * Target,bool bWantMeshTangents)
```

[Разбор связанной реализации](symbols-0673.md#sym-672097)

Комментарий исходника

```
Fetch a DynamicMesh3 representing the given ToolTarget. This may be a conversion of the output of GetMeshDescription().
This function returns a copy, so the caller can take ownership of this Mesh.
@param bWantMeshTangents if true, tangents will be returned if the target has them available. This may require that they be auto-calculated in some cases (which may be expensive)
@return a created DynamicMesh3, which may be empty if the Target doesn't have a mesh
```

<a id="sym-674244"></a>

## UE::ToolTarget::GetDynamicMeshCopy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 160 · prototype

```
UE::Geometry::FDynamicMesh3 UE::ToolTarget::GetDynamicMeshCopy(UToolTarget * Target,const FGetMeshParameters & InGetMeshParams=FGetMeshParameters ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672099)

Комментарий исходника

```
Fetch a DynamicMesh3 representing the given ToolTarget. This may be a conversion of the output of GetMeshDescription().
This function returns a copy, so the caller can take ownership of this Mesh.
@param InGetMeshParams to specify various options like specific LOD and/or tangents on the returned mesh.
if InGetMeshParams.bWantMeshTangents is true, tangents will be returned if the target has them available. This may require that they be auto-calculated in some cases (which may be expensive)
@return a created DynamicMesh3, which may be empty if the Target doesn't have a mesh
```

<a id="sym-674245"></a>

## UE::ToolTarget::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 165 · prototype

```
int32 UE::ToolTarget::GetTriangleCount(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672098)

Комментарий исходника

```
@return The triangle count of Target's persistent dynamic mesh or its mesh description, if available, or 0 otherwise
```

<a id="sym-674246"></a>

## UE::ToolTarget::CommitMeshDescriptionUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 185 · prototype

```
EDynamicMeshUpdateResult UE::ToolTarget::CommitMeshDescriptionUpdate(UToolTarget * Target,const FMeshDescription * UpdatedMesh,const FComponentMaterialSet * UpdatedMaterials=nullptr,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672101)

Комментарий исходника

```
Update the Mesh in a ToolTarget based on the provided MeshDescription, and optional material set
@return EDynamicMeshUpdateResult::Ok on success
```

<a id="sym-674247"></a>

## UE::ToolTarget::CommitMeshDescriptionUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 195 · prototype

```
EDynamicMeshUpdateResult UE::ToolTarget::CommitMeshDescriptionUpdate(UToolTarget * Target,FMeshDescription && UpdatedMesh,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672102)

Комментарий исходника

```
Update the Mesh in a ToolTarget based on the provided MeshDescription, and optional material set
@return EDynamicMeshUpdateResult::Ok on success
```

<a id="sym-674248"></a>

## UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 204 · prototype

```
EDynamicMeshUpdateResult UE::ToolTarget::CommitMeshDescriptionUpdateViaDynamicMesh(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 & UpdatedMesh,bool bHaveModifiedTopology,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672103)

Комментарий исходника

```
Update the Mesh in a ToolTarget based on the provided MeshDescription, and optional material set
@return EDynamicMeshUpdateResult::Ok on success
```

<a id="sym-674249"></a>

## UE::ToolTarget::CommitDynamicMeshUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 218 · prototype

```
EDynamicMeshUpdateResult UE::ToolTarget::CommitDynamicMeshUpdate(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 & UpdatedMesh,bool bHaveModifiedTopology,const FConversionToMeshDescriptionOptions & ConversionOptions=FConversionToMeshDescriptionOptions (),const FComponentMaterialSet * UpdatedMaterials=nullptr)
```

Комментарий исходника

```
Update the Mesh in a ToolTarget based on the provided DynamicMesh, and optional material set
@param bHaveModifiedTopology If the update only changes vertex or attribute values (but not counts), then in some cases a more efficient and/or less destructive update can be applied to the Target
@param ConversionOptions if the commit to the Target involves conversion to MeshDescription, these options can configure that conversion
@param UpdatedMaterials optional new material set that will be applied to the updated Target, and the Target Asset if available. If more control is needed use CommitMaterialSetUpdate()
@return EDynamicMeshUpdateResult::Ok on success
```

<a id="sym-674250"></a>

## UE::ToolTarget::CommitDynamicMeshUVUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 230 · prototype

```
EDynamicMeshUpdateResult UE::ToolTarget::CommitDynamicMeshUVUpdate(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 * UpdatedMesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672108)

Комментарий исходника

```
Update the UV sets of the ToolTarget's mesh (assuming it has one) based on the provided UpdatedMesh.
@todo: support updating a specific UV set/index, rather than all sets
@return EDynamicMeshUpdateResult::Ok on success, or Ok_ForcedFullUpdate if any dependent mesh topology was modified
```

<a id="sym-674251"></a>

## UE::ToolTarget::CommitDynamicMeshNormalsUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 236 · prototype

```
EDynamicMeshUpdateResult UE::ToolTarget::CommitDynamicMeshNormalsUpdate(UToolTarget * Target,const UE::Geometry::FDynamicMesh3 * UpdatedMesh,bool bUpdateTangents=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672109)

Комментарий исходника

```
Update the Normals/Tangents of the ToolTarget's mesh (assuming it has one) based on the provided UpdatedMesh.
@return EDynamicMeshUpdateResult::Ok on success, or Ok_ForcedFullUpdate if any dependent mesh topology was modified
```

<a id="sym-674252"></a>

## UE::ToolTarget::SupportsIncrementalMeshChanges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 241 · prototype

```
bool UE::ToolTarget::SupportsIncrementalMeshChanges(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672110)

Комментарий исходника

```
@return true if ToolTarget can be directly updated via an incremental edits, ie if it is acceptable to call ApplyIncrementalMeshEditChange() on the target
```

<a id="sym-674253"></a>

## UE::ToolTarget::ApplyIncrementalMeshEditChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 250 · prototype

```
bool UE::ToolTarget::ApplyIncrementalMeshEditChange(UToolTarget * Target,TFunctionRef<bool (UE::Geometry::FDynamicMesh3 & EditMesh,UObject * TransactionTarget)> MeshEditingFunc)
```

Комментарий исходника

```
Apply an incremental mesh edit (MeshEditingFunc) to the ToolTarget. Tools/etc can use this to directly
modify the ToolTarget's internal DynamicMesh, while (presumably) also emitting a FChange transaction that
represents that Edit. This allows for undoable edits directly to a DynamicMeshComponent/etc in the level. 
@return true if the incremental edit succeeds
```

<a id="sym-674254"></a>

## UE::ToolTarget::ConfigureCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 262 · prototype

```
bool UE::ToolTarget::ConfigureCreateMeshObjectParams(UToolTarget * SourceTarget,FCreateMeshObjectParams & DerivedParamsOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672113)

Комментарий исходника

```
FCreateMeshObjectParams::TypeHint is used by the ModelingObjectsCreationAPI to suggest what type of mesh object to create
inside various Tools. This should often be derived from the input mesh object type (eg if you plane-cut a Volume, the output
should be Volumes). This function interrogates the ToolTarget to try to determine this information
@return true if a known type was detected and configured in FCreateMeshObjectParams::TypeHint (and possibly FCreateMeshObjectParams::TypeHintClass)
```

<a id="sym-674255"></a>

## UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 273 · prototype

```
void UE::ToolTarget::Internal::CommitDynamicMeshViaIPersistentDynamicMeshSource(IPersistentDynamicMeshSource & DynamicMeshSource,const UE::Geometry::FDynamicMesh3 & UpdatedMesh,bool bHaveModifiedTopology)
```

Комментарий исходника

```
Not intended for direct use by tools, just for use by tool target util functions and tool target
implementations that may need to do this operation. Uses the IPersistentDynamicMeshSource interface
to perform an update of the dynamic mesh.
Currently ignores bHaveModifiedTopology.
```

<a id="sym-674256"></a>

## UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 291 · prototype

```
void UE::ToolTarget::Internal::PostEditChangeWithConditionalUndo(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672118)

Комментарий исходника

```
Internal path for use by tool targets to invoke PostEditChange with conditional capture for undo
transactions. This capture is controlled by the CVar 'modeling.CapturePostEditChangeInTransactions'.

PostEditChange can include arbitrary user code which can lead to a tool transaction capturing data
beyond the modifications the tool has made, opening up the risk of various side effects. It is
recommended that PostEditChange is not included in a transaction scope since PostEditUndo will
reinvoke PostEditChange and provide the user code the opportunity to reapply its changes in response
to the data modifications being made.

That said, not all user code in PostEditChange is well behaved and deterministic so we provide the CVar
to toggle this behavior.
```

<a id="sym-674257"></a>

## UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::FScopedSuppressPostEditChangeCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 297 · prototype

```
UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::FScopedSuppressPostEditChangeCapture()
```

[Разбор связанной реализации](symbols-0673.md#sym-672119)

<a id="sym-674258"></a>

## UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::~FScopedSuppressPostEditChangeCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 298 · prototype

```
UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::~FScopedSuppressPostEditChangeCapture()
```

[Разбор связанной реализации](symbols-0673.md#sym-672120)

<a id="sym-674259"></a>

## UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::FScopedSuppressPostEditChangeCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 300 · prototype

```
UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::FScopedSuppressPostEditChangeCapture(const FScopedSuppressPostEditChangeCapture &)
```

Явное объявление · строки 300–300

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674260"></a>

## UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::operator =

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 301 · prototype

```
FScopedSuppressPostEditChangeCapture & UE::ToolTarget::Internal::FScopedSuppressPostEditChangeCapture::operator =(const FScopedSuppressPostEditChangeCapture &)
```

Явное объявление · строки 301–301

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-674261"></a>

## UE::ToolTarget::GetPhysicsBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 312 · prototype

```
UBodySetup * UE::ToolTarget::GetPhysicsBodySetup(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672114)

Комментарий исходника

```
@return the Physics UBodySetup for the given ToolTarget, or nullptr if it does not exist
```

<a id="sym-674262"></a>

## UE::ToolTarget::GetPhysicsCollisionDataProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 317 · prototype

```
IInterface_CollisionDataProvider * UE::ToolTarget::GetPhysicsCollisionDataProvider(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672115)

Комментарий исходника

```
@return the Physics CollisionDataProvider (ie Complex Collision source) for the given ToolTarget, or nullptr if it does not exist
```

<a id="sym-674263"></a>

## UE::ToolTarget::GetStaticMeshFromTargetIfAvailable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 320 · prototype

```
UStaticMesh * UE::ToolTarget::GetStaticMeshFromTargetIfAvailable(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672116)

Комментарий исходника

```
@return StaticMesh from a tool target
```

<a id="sym-674264"></a>

## UE::ToolTarget::GetSkeletalMeshFromTargetIfAvailable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 323 · prototype

```
USkeletalMesh * UE::ToolTarget::GetSkeletalMeshFromTargetIfAvailable(UToolTarget * Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672117)

Комментарий исходника

```
@return SkeletalMesh from a tool target
```

<a id="sym-674265"></a>

## UE::ToolTarget::SafeDeleteActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/ModelingToolTargetUtil.h, строка 328 · prototype

```
void UE::ToolTarget::SafeDeleteActor(AActor * TargetActor)
```

[Разбор связанной реализации](symbols-0673.md#sym-672082)

Комментарий исходника

```
Delete an AActor in the correct way for the editor, with a fallback for the non-editor case
```

<a id="sym-674266"></a>

## UE::Geometry::GetFKElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 24 · function

```
void UE::Geometry::GetFKElement(const FSphere3d & Sphere,FKSphereElem & ElemInOut)
```

AST · строки 24–28

```
26 Записывает в ElemInOut.Center значение (FVector)Sphere.Center
27 Записывает в ElemInOut.Radius значение (float)Sphere.Radius
```

<a id="sym-674267"></a>

## UE::Geometry::GetFKElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 33 · function

```
void UE::Geometry::GetFKElement(const FOrientedBox3d & Box,FKBoxElem & BoxInOut)
```

AST · строки 33–41

```
35 Записывает в BoxInOut.X значение 2 * (float)Box.Extents.X
36 Записывает в BoxInOut.Y значение 2 * (float)Box.Extents.Y
37 Записывает в BoxInOut.Z значение 2 * (float)Box.Extents.Z
39 Записывает в BoxInOut.Center значение (FVector)Box.Frame.Origin
40 Записывает в BoxInOut.Rotation значение FRotator((FQuat)Box.Frame.Rotation)
```

<a id="sym-674268"></a>

## UE::Geometry::GetFKElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 46 · function

```
void UE::Geometry::GetFKElement(const FCapsule3d & Capsule,FKSphylElem & CapsuleInOut)
```

AST · строки 46–54

```
48 Объявляет — FFrame3d CapsuleFrame(Capsule.Center(), Capsule.Direction());
50 Записывает в CapsuleInOut.Center значение (FVector)CapsuleFrame.Origin
51 Записывает в CapsuleInOut.Rotation значение FRotator((FQuat)CapsuleFrame.Rotation)
52 Записывает в CapsuleInOut.Length значение (float)Capsule.Length()
53 Записывает в CapsuleInOut.Radius значение (float)Capsule.Radius
```

<a id="sym-674269"></a>

## UE::Geometry::GetFKElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 59 · function

```
void UE::Geometry::GetFKElement(const FDynamicMesh3 & Mesh,FKConvexElem & ConvexInOut)
```

AST · строки 59–71

```
61 Вызывает ConvexInOut.VertexData.Reset()
63 Перебор — for (int32 vid : Mesh.VertexIndicesItr())
65   Объявляет — FVector3d Pos = Mesh.GetVertex(vid);
66   Вызывает ConvexInOut.VertexData.Add((FVector)Pos)
70 Вызывает ConvexInOut.UpdateElemBox()
```

<a id="sym-674270"></a>

## UE::Geometry::GetFKElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 76 · function

```
void UE::Geometry::GetFKElement(const FTransform3d & GridTransform,const FDenseGrid3f & Grid,float CellSize,FKLevelSetElem & LevelSetOut)
```

AST · строки 76–100

```
78 Объявляет — const FVector3i InGridDims = Grid.GetDimensions();
79 Объявляет — const FIntVector OutGridDims(InGridDims[0], InGridDims[1], InGridDims[2]);
81 Объявляет — TArray<double> OutGridValues;
82 Вызывает OutGridValues.Init(0.0, OutGridDims[0] * OutGridDims[1] * OutGridDims[2])
84 Цикл — for (int I = 0; I < OutGridDims[0]; ++I)
86   Цикл — for (int J = 0; J < OutGridDims[1]; ++J)
88     Цикл — for (int K = 0; K < OutGridDims[2]; ++K)
90       Объявляет — const int InBufferIndex = I + InGridDims[0] * (J + InGridDims[1] * K);
91       Объявляет — const int OutBufferIndex = K + OutGridDims[2] * (J + OutGridDims[1] * I);
92       Записывает в OutGridValues[OutBufferIndex] значение Grid[InBufferIndex]
97 Объявляет — FTransform3d ChaosTransform = GridTransform;
98 Вызывает ChaosTransform.AddToTranslation(-0.5 * CellSize * FVector::One())
99 Вызывает LevelSetOut.BuildLevelSet(ChaosTransform, OutGridValues, OutGridDims, CellSize)
```

<a id="sym-674271"></a>

## UE::Geometry::GetShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 106 · function

```
void UE::Geometry::GetShape(const FKSphereElem & SphereElem,FSphereShape3d & SphereShapeOut)
```

AST · строки 106–110

```
108 Записывает в SphereShapeOut.Sphere.Center значение (FVector3d)SphereElem.Center
109 Записывает в SphereShapeOut.Sphere.Radius значение (double)SphereElem.Radius
```

<a id="sym-674272"></a>

## UE::Geometry::GetShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 115 · function

```
void UE::Geometry::GetShape(const FKBoxElem & BoxElem,FBoxShape3d & BoxShapeOut)
```

AST · строки 115–120

```
117 Записывает в BoxShapeOut.Box.Frame.Origin значение (FVector3d)BoxElem.Center
118 Записывает в BoxShapeOut.Box.Frame.Rotation значение (FQuaterniond)BoxElem.Rotation.Quaternion()
119 Записывает в BoxShapeOut.Box.Extents значение FVector3d(BoxElem.X, BoxElem.Y, BoxElem.Z) / 2.0
```

<a id="sym-674273"></a>

## UE::Geometry::GetShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 125 · function

```
void UE::Geometry::GetShape(const FKSphylElem & CapsuleElem,UE::Geometry::FCapsuleShape3d & CapsuleShapeOut)
```

AST · строки 125–132

```
127 Объявляет — FQuaterniond CapsuleRotation(CapsuleElem.Rotation.Quaternion());
128 Записывает в CapsuleShapeOut.Capsule.Segment.Center значение (FVector3d)CapsuleElem.Center
129 Записывает в CapsuleShapeOut.Capsule.Segment.Direction значение CapsuleRotation.AxisZ()
130 Записывает в CapsuleShapeOut.Capsule.Segment.Extent значение (double)CapsuleElem.Length / 2.0
131 Записывает в CapsuleShapeOut.Capsule.Radius значение (double)CapsuleElem.Radius
```

<a id="sym-674274"></a>

## UE::Geometry::GetShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 138 · function

```
void UE::Geometry::GetShape(const FKConvexElem & ConvexElem,FDynamicMesh3 & MeshOut)
```

AST · строки 138–150

```
140 Вызывает MeshOut.Clear()
141 Цикл — for (int32 k = 0; k < ConvexElem.VertexData.Num(); ++k)
143   Вызывает MeshOut.AppendVertex((FVector3d)ConvexElem.VertexData[k])
145 Объявляет — int32 NumTriangles = ConvexElem.IndexData.Num() / 3;
146 Цикл — for (int32 k = 0; k < NumTriangles; ++k)
148   Вызывает MeshOut.AppendTriangle( ConvexElem.IndexData[3*k], ConvexElem.IndexData[3*k+1], ConvexElem.IndexData[3*k+2])
```

<a id="sym-674275"></a>

## UE::Geometry::GetShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 155 · function

```
void UE::Geometry::GetShape(const FKConvexElem & ConvexElem,FConvexShape3d & ConvexShapeOut)
```

Передаёт управление GetShape с аргументами ConvexElem, ConvexShapeOut.Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает GetShape(ConvexElem, ConvexShapeOut.Mesh)
```

<a id="sym-674276"></a>

## UE::Geometry::GetShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 163 · function

```
void UE::Geometry::GetShape(const FKLevelSetElem & LevelSetElem,FLevelSetShape3d & LevelSetShapeOut)
```

AST · строки 163–194

```
165 Объявляет — FTransform InGridTransform;
166 Объявляет — TArray<double> InGridValues;
167 Объявляет — FIntVector GridDims;
168 Объявляет — float InGridCellSize;
170 Вызывает LevelSetElem.GetLevelSetData(InGridTransform, InGridValues, GridDims, InGridCellSize)
172 Если (!ensure(InGridValues.Num() == GridDims[0] * GridDims[1] * GridDims[2]))
174   Завершает вызов без значения
177 Записывает в LevelSetShapeOut.GridTransform значение InGridTransform
178 Вызывает LevelSetShapeOut.GridTransform.AddToTranslation(0.5 * InGridCellSize * FVector::One())
179 Записывает в LevelSetShapeOut.CellSize значение InGridCellSize
180 Вызывает LevelSetShapeOut.Grid.Resize(GridDims[0], GridDims[1], GridDims[2])
182 Цикл — for (int I = 0; I < GridDims[0]; ++I)
184   Цикл — for (int J = 0; J < GridDims[1]; ++J)
186     Цикл — for (int K = 0; K < GridDims[2]; ++K)
188       Объявляет — const int InBufferIndex = K + GridDims[2] * (J + GridDims[1] * I);
189       Объявляет — const int OutBufferIndex = I + GridDims[0] * (J + GridDims[1] * K);
190       Записывает в LevelSetShapeOut.Grid[OutBufferIndex] значение InGridValues[InBufferIndex]
```

<a id="sym-674277"></a>

## UE::Geometry::GetShapeSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/CollisionGeometryConversion.h, строка 199 · function

```
void UE::Geometry::GetShapeSet(const FKAggregateGeom & AggGeom,FSimpleShapeSet3d & ShapeSetOut)
```

AST · строки 199–236

```
201 Перебор — for (const FKBoxElem& BoxElem : AggGeom.BoxElems)
203   Объявляет — FBoxShape3d BoxShape;
204   Вызывает GetShape(BoxElem, BoxShape)
205   Вызывает ShapeSetOut.Boxes.Add(BoxShape)
208 Перебор — for (const FKSphereElem& SphereElem : AggGeom.SphereElems)
210   Объявляет — FSphereShape3d SphereShape;
211   Вызывает GetShape(SphereElem, SphereShape)
212   Вызывает ShapeSetOut.Spheres.Add(SphereShape)
215 Перебор — for (const FKSphylElem& CapsuleElem : AggGeom.SphylElems)
217   Объявляет — UE::Geometry::FCapsuleShape3d CapsuleShape;
218   Вызывает GetShape(CapsuleElem, CapsuleShape)
219   Вызывает ShapeSetOut.Capsules.Add(CapsuleShape)
222 Перебор — for (const FKConvexElem& ConvexElem : AggGeom.ConvexElems)
224   Объявляет — FConvexShape3d ConvexShape;
225   Вызывает GetShape(ConvexElem, ConvexShape)
226   Вызывает ShapeSetOut.Convexes.Add(ConvexShape)
229 Перебор — for (const FKLevelSetElem& LevelSetElem : AggGeom.LevelSetElems)
231   Объявляет — FLevelSetShape3d LevelSetShape;
232   Вызывает GetShape(LevelSetElem, LevelSetShape)
233   Вызывает ShapeSetOut.LevelSets.Add(LevelSetShape)
```

<a id="sym-674278"></a>

## UE::Geometry::ComponentTypeSupportsCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 42 · prototype

```
bool UE::Geometry::ComponentTypeSupportsCollision(const UPrimitiveComponent * Component,EComponentCollisionSupportLevel SupportLevel=EComponentCollisionSupportLevel::ReadWrite)
```

[Разбор связанной реализации](symbols-0673.md#sym-672121)

Комментарий исходника

```
@return true if the component type supports collision settings
```

<a id="sym-674279"></a>

## UE::Geometry::GetCollisionSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 49 · prototype

```
FComponentCollisionSettings UE::Geometry::GetCollisionSettings(const UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0673.md#sym-672122)

Комментарий исходника

```
@return current Component collision settings
```

<a id="sym-674280"></a>

## UE::Geometry::GetCollisionShapes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 55 · prototype

```
bool UE::Geometry::GetCollisionShapes(const UPrimitiveComponent * Component,FKAggregateGeom & AggGeomOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672123)

Комментарий исходника

```
Get current Component collision shapes
```

<a id="sym-674281"></a>

## UE::Geometry::GetCollisionShapes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 60 · prototype

```
bool UE::Geometry::GetCollisionShapes(const UPrimitiveComponent * Component,FSimpleShapeSet3d & ShapeSetOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672124)

Комментарий исходника

```
Get current Component collision shapes
```

<a id="sym-674282"></a>

## UE::Geometry::TransformSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 68 · prototype

```
bool UE::Geometry::TransformSimpleCollision(UPrimitiveComponent * Component,const FTransform3d & Transform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672129)

Комментарий исходника

```
Apply Transform to any Simple Collision geometry owned by Component.
Note that Nonuniform scaling support is very limited and will generally enlarge collision volumes.
```

<a id="sym-674283"></a>

## UE::Geometry::SetSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 76 · prototype

```
bool UE::Geometry::SetSimpleCollision(UPrimitiveComponent * Component,const FSimpleShapeSet3d * ShapeSet,FComponentCollisionSettings CollisionSettings=FComponentCollisionSettings ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672128)

Комментарий исходника

```
Replace existing Simple Collision geometry in Component with that defined by ShapeSet,
and update the Component/BodySetup collision settings
```

<a id="sym-674284"></a>

## UE::Geometry::AppendSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 85 · prototype

```
bool UE::Geometry::AppendSimpleCollision(const UPrimitiveComponent * SourceComponent,FSimpleShapeSet3d * ShapeSetOut,const FTransform3d & Transform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672130)

Комментарий исходника

```
Apply Transform to the existing Simple Collision geometry in Component and then append to to ShapeSetOut
```

<a id="sym-674285"></a>

## UE::Geometry::AppendSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 93 · prototype

```
bool UE::Geometry::AppendSimpleCollision(const UPrimitiveComponent * SourceComponent,FSimpleShapeSet3d * ShapeSetOut,const TArray<FTransform3d> & TransformSeqeuence)
```

[Разбор связанной реализации](symbols-0673.md#sym-672131)

Комментарий исходника

```
Apply TransformSequence (in-order) to the existing Simple Collision geometry in Component and then append to to ShapeSetOut
```

<a id="sym-674286"></a>

## UE::Geometry::UpdateSimpleCollision

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 103 · prototype

```
void UE::Geometry::UpdateSimpleCollision(UBodySetup * BodySetup,const FKAggregateGeom * NewGeometry,UStaticMesh * StaticMesh,FComponentCollisionSettings NewCollisionSettings=FComponentCollisionSettings ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672125)

Комментарий исходника

```
Replace existing Simple Collision geometry in BodySetup with that defined by NewGeometry,
and update the Component/BodySetup collision settings. StaticMesh argument allows
for necessary updates to it and any active UStaticMeshComponent that reference it
```

<a id="sym-674287"></a>

## UE::Geometry::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 112 · prototype

```
const UBodySetup * UE::Geometry::GetBodySetup(const UPrimitiveComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0673.md#sym-672126)

Комментарий исходника

```
@return BodySetup on the given SourceComponent, or nullptr if no BodySetup was found
```

<a id="sym-674288"></a>

## UE::Geometry::GetBodySetup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 116 · prototype

```
UBodySetup * UE::Geometry::GetBodySetup(UPrimitiveComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0673.md#sym-672127)

Комментарий исходника

```
@return BodySetup on the given SourceComponent, or nullptr if no BodySetup was found
```

<a id="sym-674289"></a>

## UE::Geometry::ConvertSimpleCollisionToMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 127 · prototype

```
void UE::Geometry::ConvertSimpleCollisionToMeshes(const FKAggregateGeom & AggGeom,UE::Geometry::FDynamicMesh3 & MeshOut,const FTransformSequence3d & TransformSequence,int32 SphereResolution=16,bool bSetToPerTriangleNormals=false,bool bInitializeConvexUVs=false,TFunction<void (int,const FDynamicMesh3 &)> PerElementMeshCallback=nullptr,bool bApproximateLevelSetWithCubes=true,FVector ExternalScale=FVector::OneVector)
```

Комментарий исходника

```
Extract the simple collision geometry from AggGeom as meshes (ie spheres and capsules are tessellated) and
accumulate into MeshOut. TransformSequence is applied to the meshes as they are accumulated, and not to the meshes passed to the PerElementMeshCallback.
@param bSetToPerTriangleNormals if true and the mesh has a normals attribute overlay,  the mesh is set to face normals, otherwise averaged vertex normals
@param bInitializeConvexUVs if true convex hulls have their UVs initialized to per-face planar projections, otherwise no UVs are set
@param PerElementMeshCallback if provided, called with each element mesh before transforming/appending to MeshOut. The int parameter is the shape type (EAggCollisionShape::Type), 0=Sphere, 1=Box, 2=Capsule, 3=Convex
@param bApproximateLevelSetWithCubes if true, level sets will be approximated with cubes; otherwise, marching cubes will be used to triangulate level set surfaces
@param ExternalScale if provided, apply external component scaling according to the simple collision shapes, in limited way that UE does so (e.g., so spheres w/ non-uniform scaling will still remain spheres)
```

<a id="sym-674290"></a>

## UE::Geometry::FSimpleCollisionTriangulationSettings::InitFromSphereResolution

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 157 · function

```
void UE::Geometry::FSimpleCollisionTriangulationSettings::InitFromSphereResolution(int32 SphereResolution)
```

AST · строки 157–163

```
159 Записывает в bUseBoxSphere значение false
160 Записывает в LatLongSphereSteps значение SphereResolution
161 Записывает в CapsuleHemisphereSteps значение SphereResolution / 4 + 1
162 Записывает в CapsuleCircleSteps значение SphereResolution
```

<a id="sym-674291"></a>

## UE::Geometry::FSimpleCollisionToMeshAttributeSettings::FSimpleCollisionToMeshAttributeSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 178 · function

```
UE::Geometry::FSimpleCollisionToMeshAttributeSettings::FSimpleCollisionToMeshAttributeSettings(bool bEnableAttributes=true,bool bSetToPerTriangleNormals=false,bool bInitializeConvexAndLevelSetUVs=false)
```

AST · строки 178–180

```
179 Инициализирует — : bEnableAttributes(bEnableAttributes), bSetToPerTriangleNormals(bSetToPerTriangleNormals), bInitializeConvexAndLevelSetUVs(bInitializeConvexAndLevelSetUVs)
180 Пустое тело функции.
```

<a id="sym-674292"></a>

## UE::Geometry::ConvertSimpleCollisionToDynamicMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 185 · prototype

```
void UE::Geometry::ConvertSimpleCollisionToDynamicMeshes(const FKAggregateGeom & AggGeom,FVector ExternalScale,TFunctionRef<void (int32 Index,const FKShapeElem &,FDynamicMesh3 & Mesh)> PerElementMeshCallback,const FSimpleCollisionTriangulationSettings & TriangulationSettings,const FSimpleCollisionToMeshAttributeSettings & MeshAttributeSettings=FSimpleCollisionToMeshAttributeSettings ())
```

Комментарий исходника

```
Similar to ConvertSimpleCollisionToMeshes but without aggregating to an output mesh.
@param PerElementMeshCallback	Called with each shape element and the corresponding mesh
```

<a id="sym-674293"></a>

## UE::Geometry::ConvertSimpleCollisionToDynamicMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 195 · prototype

```
void UE::Geometry::ConvertSimpleCollisionToDynamicMeshes(const FKAggregateGeom & AggGeom,FVector ExternalScale,TFunctionRef<void (int32 Index,const FKShapeElem &,FDynamicMesh3 & Mesh)> PerElementMeshCallback,TFunctionRef<bool (const FKShapeElem &)> IncludeElement,const FSimpleCollisionTriangulationSettings & TriangulationSettings,const FSimpleCollisionToMeshAttributeSettings & MeshAttributeSettings=FSimpleCollisionToMeshAttributeSettings ())
```

Комментарий исходника

```
Similar to ConvertSimpleCollisionToMeshes but without aggregating to an output mesh, and with the option to filter by Shape Element
@param PerElementMeshCallback	Called with each shape element and the corresponding mesh
@param IncludeElement			Filters Shape Elements: The PerElementMeshCallback will only be called if this function returns true
```

<a id="sym-674294"></a>

## UE::Geometry::ConvertComplexCollisionToMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/ComponentCollisionUtil.h, строка 210 · prototype

```
bool UE::Geometry::ConvertComplexCollisionToMeshes(IInterface_CollisionDataProvider * CollisionDataProvider,UE::Geometry::FDynamicMesh3 & MeshOut,const FTransformSequence3d & TransformSeqeuence,bool & bFoundMeshErrorsOut,bool bWeldEdges=true,bool bSetToPerTriangleNormals=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672146)

Комментарий исходника

```
Extract the complex collision geometry from CollisionDataProvider as a dynamic mesh.
TransformSequence is applied to the mesh.
@param bFoundMeshErrorsOut will be returned as true if potential non-manifold geometry was detected during construction (in that case some triangles will be disconnected)
@param bWeldEdges if true the mesh edges are welded
@param bSetToPerTriangleNormals if true and the mesh has a normals attribute overlay, the mesh is set to face normals, otherwise averaged vertex normals
```

<a id="sym-674295"></a>

## FPhysicsDataCollection::InitializeFromComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/PhysicsDataCollection.h, строка 58 · prototype

```
UE_API void FPhysicsDataCollection::InitializeFromComponent(const UActorComponent * Component,bool bInitializeAggGeom)
```

[Разбор связанной реализации](symbols-0673.md#sym-672147)

Комментарий исходника

```
Initialize from the given Component, and optionally initialize internal geometry members
```

<a id="sym-674296"></a>

## FPhysicsDataCollection::InitializeFromStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/PhysicsDataCollection.h, строка 63 · prototype

```
UE_API void FPhysicsDataCollection::InitializeFromStaticMesh(const UStaticMesh * StaticMesh,bool bInitializeAggGeom)
```

[Разбор связанной реализации](symbols-0673.md#sym-672148)

Комментарий исходника

```
Initialize from the given StaticMesh, and optionally initialize internal geometry members
```

<a id="sym-674297"></a>

## FPhysicsDataCollection::InitializeFromExisting

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/PhysicsDataCollection.h, строка 68 · prototype

```
UE_API void FPhysicsDataCollection::InitializeFromExisting(const FPhysicsDataCollection & Other)
```

[Разбор связанной реализации](symbols-0673.md#sym-672149)

Комментарий исходника

```
Initialize
```

<a id="sym-674298"></a>

## FPhysicsDataCollection::CopyGeometryFromExisting

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/PhysicsDataCollection.h, строка 73 · prototype

```
UE_API void FPhysicsDataCollection::CopyGeometryFromExisting(const FPhysicsDataCollection & Other)
```

[Разбор связанной реализации](symbols-0673.md#sym-672150)

Комментарий исходника

```
replace our geometry data with that from another FPhysicsDataCollection
```

<a id="sym-674299"></a>

## FPhysicsDataCollection::ClearAggregate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/PhysicsDataCollection.h, строка 79 · prototype

```
UE_API void FPhysicsDataCollection::ClearAggregate()
```

[Разбор связанной реализации](symbols-0673.md#sym-672151)

Комментарий исходника

```
Empty out our FKAggregateGeom
```

<a id="sym-674300"></a>

## FPhysicsDataCollection::CopyGeometryToAggregate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Physics/PhysicsDataCollection.h, строка 84 · prototype

```
UE_API void FPhysicsDataCollection::CopyGeometryToAggregate()
```

[Разбор связанной реализации](symbols-0673.md#sym-672152)

Комментарий исходника

```
Populate our FKAggregateGeom from our FSimpleShapeSet3d
```

<a id="sym-674301"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 15 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674302"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 19 · prototype

```
PREDECLARE_GEOMETRY(template<typename RealType> class TMeshTangents)
```

[Одноимённые определения макроса](macros.md#macro-1653)

Комментарий исходника

```
predeclare tangents template
```

<a id="sym-674303"></a>

## APreviewMeshActor::APreviewMeshActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 32 · prototype

```
APreviewMeshActor::APreviewMeshActor()
```

[Разбор связанной реализации](symbols-0673.md#sym-672153)

<a id="sym-674304"></a>

## UPreviewMesh::UPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 63 · prototype

```
UE_API UPreviewMesh::UPreviewMesh()
```

[Разбор связанной реализации](symbols-0673.md#sym-672154)

<a id="sym-674305"></a>

## UPreviewMesh::~UPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 64 · prototype

```
UE_API UPreviewMesh::~UPreviewMesh()
```

[Разбор связанной реализации](symbols-0673.md#sym-672155)

<a id="sym-674306"></a>

## UPreviewMesh::CreateInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 73 · prototype

```
UE_API void UPreviewMesh::CreateInWorld(UWorld * World,const FTransform & WithTransform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672156)

Комментарий исходника

```
Create preview mesh in the World with the given transform
```

<a id="sym-674307"></a>

## UPreviewMesh::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 78 · prototype

```
UE_API void UPreviewMesh::Disconnect()
```

[Разбор связанной реализации](symbols-0673.md#sym-672157)

Комментарий исходника

```
Remove and destroy preview mesh
```

<a id="sym-674308"></a>

## UPreviewMesh::GetActor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 84 · function

```
AActor * UPreviewMesh::GetActor() const
```

AST · строки 84–84

```
84 Возвращает TemporaryParentActor
```

<a id="sym-674309"></a>

## UPreviewMesh::GetRootComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 89 · function

```
UPrimitiveComponent * UPreviewMesh::GetRootComponent()
```

AST · строки 89–89

```
89 Возвращает DynamicMeshComponent
```

<a id="sym-674310"></a>

## UPreviewMesh::EnableWireframe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 98 · prototype

```
UE_API void UPreviewMesh::EnableWireframe(bool bEnable)
```

[Разбор связанной реализации](symbols-0673.md#sym-672180)

Комментарий исходника

```
Enable/disable wireframe overlay rendering
```

<a id="sym-674311"></a>

## UPreviewMesh::SetShadowsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 103 · prototype

```
UE_API void UPreviewMesh::SetShadowsEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0673.md#sym-672181)

Комментарий исходника

```
Enable/disable shadow rendering
```

<a id="sym-674312"></a>

## UPreviewMesh::SetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 108 · prototype

```
UE_API void UPreviewMesh::SetMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0673.md#sym-672158)

Комментарий исходника

```
Set material on the preview mesh
```

<a id="sym-674313"></a>

## UPreviewMesh::SetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 113 · prototype

```
UE_API void UPreviewMesh::SetMaterial(int MaterialIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0673.md#sym-672159)

Комментарий исходника

```
Set material on the preview mesh
```

<a id="sym-674314"></a>

## UPreviewMesh::SetMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 118 · prototype

```
UE_API void UPreviewMesh::SetMaterials(const TArray<UMaterialInterface * > & Materials)
```

[Разбор связанной реализации](symbols-0673.md#sym-672160)

Комментарий исходника

```
Set the entire material set on the preview mesh
```

<a id="sym-674315"></a>

## UPreviewMesh::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 123 · prototype

```
UE_API int32 UPreviewMesh::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672161)

Комментарий исходника

```
Get number of materials in the preview mesh (base materials, i.e., not including override material)
```

<a id="sym-674316"></a>

## UPreviewMesh::GetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 128 · prototype

```
UE_API UMaterialInterface * UPreviewMesh::GetMaterial(int MaterialIndex=0) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672162)

Комментарий исходника

```
Get material from the preview mesh
```

<a id="sym-674317"></a>

## UPreviewMesh::GetMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 133 · prototype

```
UE_API void UPreviewMesh::GetMaterials(TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672163)

Комментарий исходника

```
Get the entire materials array from the preview mesh. Appends to OutMaterials without clearing it.
```

<a id="sym-674318"></a>

## UPreviewMesh::SetOverrideRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 138 · prototype

```
UE_API void UPreviewMesh::SetOverrideRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0673.md#sym-672164)

Комментарий исходника

```
Set an override material for the preview mesh. This material will override all the given materials.
```

<a id="sym-674319"></a>

## UPreviewMesh::ClearOverrideRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 143 · prototype

```
UE_API void UPreviewMesh::ClearOverrideRenderMaterial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672165)

Комментарий исходника

```
Clear the override material for the preview mesh.
```

<a id="sym-674320"></a>

## UPreviewMesh::GetActiveMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 149 · prototype

```
UE_API UMaterialInterface * UPreviewMesh::GetActiveMaterial(int MaterialIndex=0) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672166)

Комментарий исходника

```
@return the actual material that will be used for rendering for the given MaterialIndex. Will return override material if set.
```

<a id="sym-674321"></a>

## UPreviewMesh::SetSecondaryRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 155 · prototype

```
UE_API void UPreviewMesh::SetSecondaryRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0673.md#sym-672167)

Комментарий исходника

```
Set an secondary material for the preview mesh. This material will be applied to secondary triangle buffer if enabled.
```

<a id="sym-674322"></a>

## UPreviewMesh::ClearSecondaryRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 160 · prototype

```
UE_API void UPreviewMesh::ClearSecondaryRenderMaterial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672168)

Комментарий исходника

```
Clear the secondary material for the preview mesh.
```

<a id="sym-674323"></a>

## UPreviewMesh::SetOverrideWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 165 · prototype

```
UE_API void UPreviewMesh::SetOverrideWireframeRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0673.md#sym-672169)

Комментарий исходника

```
Set a override wireframe material for the preview mesh. This material will be applied when wireframe is enabled.
```

<a id="sym-674324"></a>

## UPreviewMesh::ClearOverrideWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 170 · prototype

```
UE_API void UPreviewMesh::ClearOverrideWireframeRenderMaterial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672170)

Комментарий исходника

```
Clear the wireframe override material for the preview mesh.
```

<a id="sym-674325"></a>

## UPreviewMesh::SetOverrideSecondaryWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 175 · prototype

```
UE_API void UPreviewMesh::SetOverrideSecondaryWireframeRenderMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0673.md#sym-672171)

Комментарий исходника

```
Set an override secondary wireframe material for the preview mesh. This material will be applied to seccondary triangle buffer when wireframe is enabled.
```

<a id="sym-674326"></a>

## UPreviewMesh::ClearOverrideSecondaryWireframeRenderMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 180 · prototype

```
UE_API void UPreviewMesh::ClearOverrideSecondaryWireframeRenderMaterial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672172)

Комментарий исходника

```
Clear the wireframe override material for the preview mesh.
```

<a id="sym-674327"></a>

## UPreviewMesh::EnableSecondaryTriangleBuffers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 186 · prototype

```
UE_API void UPreviewMesh::EnableSecondaryTriangleBuffers(TUniqueFunction<bool (const FDynamicMesh3 *,int32)> TriangleFilterFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672173)

Комментарий исходника

```
Enable secondary triangle buffers. The Secondary material will be applied to any triangles that pass TriangleFilterFunc.
@param TriangleFilterFunc predicate used to identify secondary triangles
```

<a id="sym-674328"></a>

## UPreviewMesh::DisableSecondaryTriangleBuffers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 191 · prototype

```
UE_API void UPreviewMesh::DisableSecondaryTriangleBuffers()
```

[Разбор связанной реализации](symbols-0673.md#sym-672174)

Комментарий исходника

```
Disable secondary triangle buffers
```

<a id="sym-674329"></a>

## UPreviewMesh::SetSecondaryBuffersVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 196 · prototype

```
UE_API void UPreviewMesh::SetSecondaryBuffersVisibility(bool bSecondaryVisibility)
```

[Разбор связанной реализации](symbols-0673.md#sym-672175)

Комментарий исходника

```
Show/Hide the secondary triangle buffers.
```

<a id="sym-674330"></a>

## UPreviewMesh::FastNotifySecondaryTrianglesChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 202 · prototype

```
UE_API void UPreviewMesh::FastNotifySecondaryTrianglesChanged()
```

[Разбор связанной реализации](symbols-0673.md#sym-672176)

Комментарий исходника

```
Call this after updating the secondary triangle sorting.
This function will update the existing buffers if possible, without rebuilding entire RenderProxy.
```

<a id="sym-674331"></a>

## UPreviewMesh::SetTangentsMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 208 · prototype

```
UE_API void UPreviewMesh::SetTangentsMode(EDynamicMeshComponentTangentsMode TangentsType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672177)

Комментарий исходника

```
Set the tangents mode for the underlying component, if available. 
Note that this function may need to be called before the mesh is initialized.
```

<a id="sym-674332"></a>

## UPreviewMesh::CalculateTangents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 216 · prototype

```
UE_API bool UPreviewMesh::CalculateTangents()
```

[Разбор связанной реализации](symbols-0673.md#sym-672178)

Комментарий исходника

```
Calculate tangents for the underlying component.
This will calculate and assign tangents for the preview mesh independent of the tangents mode.
But if the tangents mode is set to AutoCalculated then it will try to use the auto calculated tangents.
@return true if tangents were successfully calculated and assigned to the underlying mesh
```

<a id="sym-674333"></a>

## UPreviewMesh::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 221 · prototype

```
UE_API FTransform UPreviewMesh::GetTransform() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672182)

Комментарий исходника

```
Get the current transform on the preview mesh
```

<a id="sym-674334"></a>

## UPreviewMesh::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 226 · prototype

```
UE_API void UPreviewMesh::SetTransform(const FTransform & UseTransform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672183)

Комментарий исходника

```
Set the transform on the preview mesh
```

<a id="sym-674335"></a>

## UPreviewMesh::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 231 · prototype

```
UE_API bool UPreviewMesh::IsVisible() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672185)

Комментарий исходника

```
@return true if the preview mesh is visible
```

<a id="sym-674336"></a>

## UPreviewMesh::SetVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 236 · prototype

```
UE_API void UPreviewMesh::SetVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0673.md#sym-672184)

Комментарий исходника

```
Set visibility state of the preview mesh
```

<a id="sym-674337"></a>

## UPreviewMesh::SetTriangleColorFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 253 · prototype

```
UE_API void UPreviewMesh::SetTriangleColorFunction(TFunction<FColor (const FDynamicMesh3 *,int)> TriangleColorFunc,ERenderUpdateMode UpdateMode=ERenderUpdateMode::FullUpdate)
```

[Разбор связанной реализации](symbols-0673.md#sym-672207)

Комментарий исходника

```
Set the triangle color function for rendering / render data construction
```

<a id="sym-674338"></a>

## UPreviewMesh::ClearTriangleColorFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 258 · prototype

```
UE_API void UPreviewMesh::ClearTriangleColorFunction(ERenderUpdateMode UpdateMode=ERenderUpdateMode::FullUpdate)
```

[Разбор связанной реализации](symbols-0673.md#sym-672208)

Комментарий исходника

```
Clear the triangle color function for rendering / render data construction
```

<a id="sym-674339"></a>

## UPreviewMesh::TestRayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 275 · prototype

```
UE_API bool UPreviewMesh::TestRayIntersection(const FRay3d & WorldRay,TFunction<bool (int32 Tid)> TriangleFilterF=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672193)

Комментарий исходника

```
Test for ray intersection with the preview mesh.
Requires that bBuildSpatialDataStructure = true
@param TriangleFilterF optional filter function for triangles
@return true if ray intersections mesh
@warning returns false if preview is not visible
```

<a id="sym-674340"></a>

## UPreviewMesh::FindRayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 286 · prototype

```
UE_API bool UPreviewMesh::FindRayIntersection(const FRay3d & WorldRay,FHitResult & HitOut,TFunction<bool (int32 Tid)> TriangleFilterF=nullptr)
```

Комментарий исходника

```
Find ray intersection with the preview mesh.
Requires that bBuildSpatialDataStructure = true
@param WorldRay ray in world space
@param HitOut output hit data (only certain members are initialized, see implementation)
@param TriangleFilterF optional filter function for triangles
@return true if ray intersections mesh
@warning returns false if preview is not visible
```

<a id="sym-674341"></a>

## UPreviewMesh::FindNearestPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 296 · prototype

```
UE_API FVector3d UPreviewMesh::FindNearestPoint(const FVector3d & WorldPoint,bool bLinearSearch=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672195)

Комментарий исходника

```
Find nearest point on current mesh to given WorldPoint
Requires that bBuildSpatialDataStructure = true unless bLinearSearch = true
@param WorldPoint point in world space
@param bLinearSearch test every triangle. On a mesh where only a few queries will be run, this is faster than building the spatial data structure.
@return nearest point in world space
```

<a id="sym-674342"></a>

## UPreviewMesh::ClearPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 307 · prototype

```
UE_API void UPreviewMesh::ClearPreview()
```

[Разбор связанной реализации](symbols-0673.md#sym-672186)

Комментарий исходника

```
Clear the preview mesh
```

<a id="sym-674343"></a>

## UPreviewMesh::UpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 315 · prototype

```
UE_API void UPreviewMesh::UpdatePreview(const FDynamicMesh3 * Mesh,ERenderUpdateMode UpdateMode=ERenderUpdateMode::FullUpdate,EMeshRenderAttributeFlags ModifiedAttribs=EMeshRenderAttributeFlags::AllVertexAttribs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672187)

Комментарий исходника

```
Update the internal mesh by copying the given Mesh
@param Mesh to copy.
@param UpdateMode Type of rendering update required. Should be FullUpdate if topology changes, otherwise can be FastUpdate.
@param ModifiedAttribs Only relevant in case of FastUpdate- determines which attributes actually changed.
```

<a id="sym-674344"></a>

## UPreviewMesh::UpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 324 · prototype

```
UE_API void UPreviewMesh::UpdatePreview(FDynamicMesh3 && Mesh,ERenderUpdateMode UpdateMode=ERenderUpdateMode::FullUpdate,EMeshRenderAttributeFlags ModifiedAttribs=EMeshRenderAttributeFlags::AllVertexAttribs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672188)

Комментарий исходника

```
Update the internal mesh by moving in the given Mesh
@param Mesh to move.
@param UpdateMode Type of rendering update required. Should be FullUpdate if topology changes, otherwise can be FastUpdate.
@param ModifiedAttribs Only relevant in case of FastUpdate- determines which attributes actually changed.
```

<a id="sym-674345"></a>

## UPreviewMesh::GetPreviewDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 330 · function

```
const FDynamicMesh3 * UPreviewMesh::GetPreviewDynamicMesh() const
```

Возвращает результат GetMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает GetMesh()
```

<a id="sym-674346"></a>

## UPreviewMesh::GetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 336 · prototype

```
UE_API const FDynamicMesh3 * UPreviewMesh::GetMesh() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672189)

Комментарий исходника

```
Read access to the internal mesh. This function will be deprecated/removed, use ProcessMesh() instead.
@return pointer to the current FDynamicMesh used for preview
```

<a id="sym-674347"></a>

## UPreviewMesh::ProcessMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 343 · prototype

```
UE_API void UPreviewMesh::ProcessMesh(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &)> ProcessFunc) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672190)

Комментарий исходника

```
Give external code direct read access to the internal FDynamicMesh3. 
This should be used preferentially over GetMesh() / GetPreviewDynamicMesh()
```

<a id="sym-674348"></a>

## UPreviewMesh::GetSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 349 · prototype

```
UE_API UE::Geometry::FDynamicMeshAABBTree3 * UPreviewMesh::GetSpatial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672191)

Комментарий исходника

```
@return point to the current AABBTree used for preview spatial mesh, or nullptr if not available
@warning this has to return non-const because of current FDynamicMeshAABBTree3 API, but you should not modify this!
```

<a id="sym-674349"></a>

## UPreviewMesh::ExtractPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 354 · prototype

```
UE_API TUniquePtr<FDynamicMesh3> UPreviewMesh::ExtractPreviewMesh() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672192)

Комментарий исходника

```
@return the current preview FDynamicMesh, and replace with a new empty mesh
```

<a id="sym-674350"></a>

## UPreviewMesh::ReplaceMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 366 · prototype

```
UE_API void UPreviewMesh::ReplaceMesh(const FDynamicMesh3 & NewMesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672196)

Комментарий исходника

```
Replace mesh with new mesh
```

<a id="sym-674351"></a>

## UPreviewMesh::ReplaceMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 371 · prototype

```
UE_API void UPreviewMesh::ReplaceMesh(FDynamicMesh3 && NewMesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672197)

Комментарий исходника

```
Replace mesh with new mesh
```

<a id="sym-674352"></a>

## UPreviewMesh::EditMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 376 · prototype

```
UE_API void UPreviewMesh::EditMesh(TFunctionRef<void (FDynamicMesh3 &)> EditFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672198)

Комментарий исходника

```
Apply EditFunc to the internal mesh and update internal data structures as necessary
```

<a id="sym-674353"></a>

## UPreviewMesh::DeferredEditMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 386 · prototype

```
UE_API void UPreviewMesh::DeferredEditMesh(TFunctionRef<void (FDynamicMesh3 &)> EditFunc,bool bRebuildSpatial)
```

[Разбор связанной реализации](symbols-0673.md#sym-672199)

Комментарий исходника

```
Apply EditFunc to the internal mesh, and update spatial data structure if requested,
but do not update/rebuild rendering data structures. NotifyDeferredEditOcurred() must be
called to complete a deferred edit, this will update the rendering mesh.
DeferredEditMesh can be called multiple times before NotifyDeferredEditCompleted() is called.
@param EditFunc function that is applied to the internal mesh
@param bRebuildSpatial if true, and internal spatial data structure is enabled, rebuild it for updated mesh
```

<a id="sym-674354"></a>

## UPreviewMesh::NotifyDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 394 · prototype

```
UE_API void UPreviewMesh::NotifyDeferredEditCompleted(ERenderUpdateMode UpdateMode,EMeshRenderAttributeFlags ModifiedAttribs,bool bRebuildSpatial)
```

[Разбор связанной реализации](symbols-0673.md#sym-672201)

Комментарий исходника

```
Notify that a DeferredEditMesh sequence is complete and cause update of rendering data structures.
@param UpdateMode type of rendering update required for the applied mesh edits
@param ModifiedAttribs which mesh attributes have been modified and need to be updated
@param bRebuildSpatial if true, and internal spatial data structure is enabled, rebuild it for updated mesh
```

<a id="sym-674355"></a>

## UPreviewMesh::NotifyRegionDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 401 · prototype

```
UE_API void UPreviewMesh::NotifyRegionDeferredEditCompleted(const TArray<int32> & Triangles,EMeshRenderAttributeFlags ModifiedAttribs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672211)

Комментарий исходника

```
Notify that a deferred edit is completed and cause update of rendering data structures for modified Triangles.
This can reduce the cost of mesh updates, but only if SetEnableRenderMeshDecomposition(true) has been called
@param ModifiedAttribs which mesh attributes have been modified and need to be updated
```

<a id="sym-674356"></a>

## UPreviewMesh::NotifyVertexRegionDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 408 · prototype

```
UE_API void UPreviewMesh::NotifyVertexRegionDeferredEditCompleted(const TArray<int32> & Vertices,EMeshRenderAttributeFlags ModifiedAttribs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672213)

Комментарий исходника

```
Notify that a deferred edit is completed and cause update of rendering data structures for modified Vertices.
This can reduce the cost of mesh updates, but only if SetEnableRenderMeshDecomposition(true) has been called
@param ModifiedAttribs which mesh attributes have been modified and need to be updated
```

<a id="sym-674357"></a>

## UPreviewMesh::NotifyRegionDeferredEditCompleted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 415 · prototype

```
UE_API void UPreviewMesh::NotifyRegionDeferredEditCompleted(const TSet<int32> & Triangles,EMeshRenderAttributeFlags ModifiedAttribs)
```

[Разбор связанной реализации](symbols-0673.md#sym-672212)

Комментарий исходника

```
Notify that a deferred edit is completed and cause update of rendering data structures for modified Triangles.
This can reduce the cost of mesh updates, but only if SetEnableRenderMeshDecomposition(true) has been called
@param ModifiedAttribs which mesh attributes have been modified and need to be updated
```

<a id="sym-674358"></a>

## UPreviewMesh::TrackedEditMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 424 · prototype

```
UE_API TUniquePtr<FMeshChange> UPreviewMesh::TrackedEditMesh(TFunctionRef<void (FDynamicMesh3 &,UE::Geometry::FDynamicMeshChangeTracker &)> EditFunc)
```

Комментарий исходника

```
Apply EditFunc to the internal mesh and update internal data structures as necessary.
EditFunc is required to notify the given FDynamicMeshChangeTracker about all mesh changes
@return FMeshChange extracted from FDynamicMeshChangeTracker that represents mesh edit
```

<a id="sym-674359"></a>

## UPreviewMesh::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 429 · prototype

```
UE_API void UPreviewMesh::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0673.md#sym-672203)

Комментарий исходника

```
Apply/Revert a vertex deformation change to the internal mesh (implements IMeshVertexCommandChangeTarget)
```

<a id="sym-674360"></a>

## UPreviewMesh::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 434 · prototype

```
UE_API void UPreviewMesh::ApplyChange(const FMeshChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0673.md#sym-672204)

Комментарий исходника

```
Apply/Revert a general mesh change to the internal mesh   (implements IMeshCommandChangeTarget)
```

<a id="sym-674361"></a>

## UPreviewMesh::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 439 · prototype

```
UE_API void UPreviewMesh::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0673.md#sym-672205)

Комментарий исходника

```
Apply/Revert a general mesh change to the internal mesh   (implements IMeshReplacementCommandChangeTarget)
```

<a id="sym-674362"></a>

## UPreviewMesh::GetOnMeshChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 442 · prototype

```
UE_API FSimpleMulticastDelegate & UPreviewMesh::GetOnMeshChanged()
```

[Разбор связанной реализации](symbols-0673.md#sym-672206)

Комментарий исходника

```
@return delegate that is broadcast whenever the internal mesh component is changed
```

<a id="sym-674363"></a>

## UPreviewMesh::ForceRebuildSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 449 · prototype

```
UE_API void UPreviewMesh::ForceRebuildSpatial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672200)

Комментарий исходника

```
Force rebuild of internal spatial data structure. Can be used in context of DeferredEditMesh to rebuild spatial data
structure w/o rebuilding render data
```

<a id="sym-674364"></a>

## UPreviewMesh::SetEnableRenderMeshDecomposition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 457 · prototype

```
UE_API void UPreviewMesh::SetEnableRenderMeshDecomposition(bool bEnable)
```

[Разбор связанной реализации](symbols-0673.md#sym-672209)

Комментарий исходника

```
Enable automatically-computed decomposition of internal mesh into subregions when rendering (ie inside the Component).
This allows for faster local updates via NotifyRegionDeferredEditCompleted() functions above.
Decomposition will be automatically recomputed as necessary when internal mesh is modified via changes, edits, etc
```

<a id="sym-674365"></a>

## UPreviewMesh::GetIsRenderMeshDecompositionEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 460 · function

```
bool UPreviewMesh::GetIsRenderMeshDecompositionEnabled() const
```

AST · строки 460–460

```
460 Возвращает bDecompositionEnabled
```

<a id="sym-674366"></a>

## UPreviewMesh::UpdateRenderMeshDecomposition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 484 · prototype

```
UE_API void UPreviewMesh::UpdateRenderMeshDecomposition()
```

[Разбор связанной реализации](symbols-0673.md#sym-672210)

Комментарий исходника

```
Update chunk decomposition
```

<a id="sym-674367"></a>

## UPreviewMesh::NotifyWorldPathTracedOutputInvalidated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PreviewMesh.h, строка 488 · prototype

```
UE_API void UPreviewMesh::NotifyWorldPathTracedOutputInvalidated()
```

[Разбор связанной реализации](symbols-0673.md#sym-672214)

Комментарий исходника

```
This function is called internally on some changes, to let the path tracer know that this mesha/actor
has been modified in a way that will require invalidating the current path tracing result
```

<a id="sym-674368"></a>

## FModelingToolsAxisFilter::AnyAxisFiltered

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/AxisFilterPropertyType.h, строка 29 · function

```
bool FModelingToolsAxisFilter::AnyAxisFiltered() const
```

AST · строки 29–29

```
29 Возвращает bAxisX == false || bAxisY == false || bAxisZ == false
```

<a id="sym-674369"></a>

## FModelingToolsColorChannelFilter::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/ColorChannelFilterPropertyType.h, строка 33 · function

```
bool FModelingToolsColorChannelFilter::operator !=(const FModelingToolsColorChannelFilter & Other) const
```

AST · строки 33–36

```
35 Возвращает (bRed != Other.bRed) || (bGreen != Other.bGreen) || (bBlue != Other.bBlue) || (bAlpha != Other.bAlpha)
```

<a id="sym-674370"></a>

## FModelingToolsColorChannelFilter::AnyChannelFiltered

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/ColorChannelFilterPropertyType.h, строка 38 · function

```
bool FModelingToolsColorChannelFilter::AnyChannelFiltered() const
```

AST · строки 38–38

```
38 Возвращает bRed == false || bGreen == false || bBlue == false || bAlpha == false
```

<a id="sym-674371"></a>

## FModelingToolsColorChannelFilter::AsFlags

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/ColorChannelFilterPropertyType.h, строка 40 · function

```
UE::Geometry::FIndex4i FModelingToolsColorChannelFilter::AsFlags() const
```

AST · строки 40–43

```
42 Возвращает UE::Geometry::FIndex4i((bRed) ? 1 : 0, (bGreen) ? 1 : 0, (bBlue) ? 1 : 0, (bAlpha) ? 1 : 0)
```

<a id="sym-674372"></a>

## UCreateMeshObjectTypeProperties::InitializeDefault

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 25 · prototype

```
UE_API void UCreateMeshObjectTypeProperties::InitializeDefault()
```

[Разбор связанной реализации](symbols-0673.md#sym-672215)

<a id="sym-674373"></a>

## UCreateMeshObjectTypeProperties::InitializeDefaultWithAuto

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 26 · prototype

```
UE_API void UCreateMeshObjectTypeProperties::InitializeDefaultWithAuto()
```

[Разбор связанной реализации](symbols-0673.md#sym-672216)

<a id="sym-674374"></a>

## UCreateMeshObjectTypeProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 27 · prototype

```
UE_API void UCreateMeshObjectTypeProperties::Initialize(bool bEnableStaticMeshes=true,bool bEnableVolumes=false,bool bEnableDynamicMeshActor=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672217)

<a id="sym-674375"></a>

## UCreateMeshObjectTypeProperties::GetOutputTypeNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 39 · prototype

```
UE_API const TArray<FString> & UCreateMeshObjectTypeProperties::GetOutputTypeNamesFunc()
```

[Разбор связанной реализации](symbols-0673.md#sym-672218)

Комментарий исходника

```
This function returns a list that is shown to select OutputType
```

<a id="sym-674376"></a>

## UCreateMeshObjectTypeProperties::ShouldShowPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 51 · prototype

```
UE_API bool UCreateMeshObjectTypeProperties::ShouldShowPropertySet() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672219)

Комментарий исходника

```
@return true if we should show this property set on a Tool, ie if there are options the user can actually change (false if only one possible output type that has no options)
```

<a id="sym-674377"></a>

## UCreateMeshObjectTypeProperties::GetCurrentCreateMeshType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 55 · prototype

```
UE_API ECreateObjectTypeHint UCreateMeshObjectTypeProperties::GetCurrentCreateMeshType() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672220)

Комментарий исходника

```
Convert current OutputType selection into a type that can be passed to UModelingObjectsCreationAPI
```

<a id="sym-674378"></a>

## UCreateMeshObjectTypeProperties::UpdatePropertyVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 58 · prototype

```
UE_API void UCreateMeshObjectTypeProperties::UpdatePropertyVisibility()
```

[Разбор связанной реализации](symbols-0673.md#sym-672221)

Комментарий исходника

```
update visibility of properties based on current OutputType selection
```

<a id="sym-674379"></a>

## UCreateMeshObjectTypeProperties::ConfigureCreateMeshObjectParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/CreateMeshObjectTypeProperties.h, строка 66 · prototype

```
UE_API bool UCreateMeshObjectTypeProperties::ConfigureCreateMeshObjectParams(FCreateMeshObjectParams & ParamsOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672222)

Комментарий исходника

```
Utility function to configure a FCreateMeshObjectParams based on current settings
   - for StaticMesh, set ParamsOut.TypeHint
   - for Volume, if in UE Editor, set ParamsOut.TypeHint and ParamsOut.TypeHintClass
@return true if a type this function can handle was configured
```

<a id="sym-674380"></a>

## UGeometrySelectionVisualizationProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 44 · prototype

```
UE_API void UGeometrySelectionVisualizationProperties::Initialize(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0673.md#sym-672223)

Комментарий исходника

```
Sets property watchers and materials.
```

<a id="sym-674381"></a>

## UGeometrySelectionVisualizationProperties::GetPointMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 187 · prototype

```
UE_API UMaterialInterface * UGeometrySelectionVisualizationProperties::GetPointMaterial() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672235)

<a id="sym-674382"></a>

## UGeometrySelectionVisualizationProperties::GetLineMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 188 · prototype

```
UE_API UMaterialInterface * UGeometrySelectionVisualizationProperties::GetLineMaterial() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672236)

<a id="sym-674383"></a>

## UGeometrySelectionVisualizationProperties::GetFaceMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 189 · prototype

```
UE_API UMaterialInterface * UGeometrySelectionVisualizationProperties::GetFaceMaterial() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672237)

<a id="sym-674384"></a>

## UGeometrySelectionVisualizationProperties::ShowVertexSelectionPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 191 · prototype

```
UE_API bool UGeometrySelectionVisualizationProperties::ShowVertexSelectionPointSet() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672238)

<a id="sym-674385"></a>

## UGeometrySelectionVisualizationProperties::ShowEdgeSelectionLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 192 · prototype

```
UE_API bool UGeometrySelectionVisualizationProperties::ShowEdgeSelectionLineSet() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672239)

<a id="sym-674386"></a>

## UGeometrySelectionVisualizationProperties::ShowFaceSelectionTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 193 · prototype

```
UE_API bool UGeometrySelectionVisualizationProperties::ShowFaceSelectionTriangleSet() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672240)

<a id="sym-674387"></a>

## UGeometrySelectionVisualizationProperties::ShowEdgeSelectionVerticesPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 194 · prototype

```
UE_API bool UGeometrySelectionVisualizationProperties::ShowEdgeSelectionVerticesPointSet() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672241)

<a id="sym-674388"></a>

## UGeometrySelectionVisualizationProperties::ShowTriangleROIBorderLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/GeometrySelectionVisualizationProperties.h, строка 195 · prototype

```
UE_API bool UGeometrySelectionVisualizationProperties::ShowTriangleROIBorderLineSet() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672242)

<a id="sym-674389"></a>

## UOnAcceptHandleSourcesPropertiesBase::ApplyMethod

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/OnAcceptProperties.h, строка 44 · prototype

```
UE_API void UOnAcceptHandleSourcesPropertiesBase::ApplyMethod(const TArray<AActor * > & Actors,UInteractiveToolManager * ToolManager,const AActor * MustKeepActor=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672243)

<a id="sym-674390"></a>

## UOnAcceptHandleSourcesPropertiesBase::GetHandleInputs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/OnAcceptProperties.h, строка 47 · function

```
EHandleSourcesMethod UOnAcceptHandleSourcesPropertiesBase::GetHandleInputs() const
```

AST · строки 47–50

```
49 Возвращает EHandleSourcesMethod::KeepSources
```

<a id="sym-674391"></a>

## UOnAcceptHandleSourcesProperties::GetHandleInputs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/OnAcceptProperties.h, строка 65 · function

```
EHandleSourcesMethod UOnAcceptHandleSourcesProperties::GetHandleInputs() const
```

AST · строки 65–68

```
67 Возвращает HandleInputs
```

<a id="sym-674392"></a>

## UOnAcceptHandleSourcesPropertiesSingle::GetHandleInputs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/OnAcceptProperties.h, строка 83 · function

```
EHandleSourcesMethod UOnAcceptHandleSourcesPropertiesSingle::GetHandleInputs() const
```

AST · строки 83–86

```
85 Возвращает HandleInputs
```

<a id="sym-674393"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 13 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674394"></a>

## UPolygroupLayersProperties::GetGroupLayersFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 30 · function

```
TArray<FString> UPolygroupLayersProperties::GetGroupLayersFunc()
```

AST · строки 30–30

```
30 Возвращает GroupLayersList
```

<a id="sym-674395"></a>

## UPolygroupLayersProperties::InitializeGroupLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 36 · prototype

```
UE_API void UPolygroupLayersProperties::InitializeGroupLayers(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672244)

<a id="sym-674396"></a>

## UPolygroupLayersProperties::InitializeGroupLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 38 · prototype

```
UE_API void UPolygroupLayersProperties::InitializeGroupLayers(const TSet<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-0673.md#sym-672245)

<a id="sym-674397"></a>

## UPolygroupLayersProperties::HasSelectedPolygroup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 41 · prototype

```
UE_API bool UPolygroupLayersProperties::HasSelectedPolygroup() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672246)

Комментарий исходника

```
return true if any option other than "Default" is selected
```

<a id="sym-674398"></a>

## UPolygroupLayersProperties::SetSelectedFromPolygroupIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 43 · prototype

```
UE_API void UPolygroupLayersProperties::SetSelectedFromPolygroupIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0673.md#sym-672247)

<a id="sym-674399"></a>

## UPolygroupLayersProperties::GetSelectedLayer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/PolygroupLayersProperties.h, строка 45 · prototype

```
UE_API UE::Geometry::FPolygroupLayer UPolygroupLayersProperties::GetSelectedLayer(const FDynamicMesh3 & FromMesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672248)

<a id="sym-674400"></a>

## UVoxelProperties::SetPropertiesOnOp

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/VoxelProperties.h, строка 38 · function

```
void UVoxelProperties::SetPropertiesOnOp(UE::Geometry::FVoxelBaseOp & Op)
```

AST · строки 38–46

```
40 Записывает в Op.InputVoxelCount значение VoxelCount
41 Записывает в Op.OutputVoxelCount значение VoxelCount
42 Записывает в Op.bAutoSimplify значение bAutoSimplify
43 Записывает в Op.bRemoveInternalSurfaces значение bRemoveInternalSurfaces
44 Записывает в Op.SimplifyMaxErrorFactor значение SimplifyMaxErrorFactor
45 Записывает в Op.MinComponentVolume значение CubeRootMinComponentVolume * CubeRootMinComponentVolume * CubeRootMinComponentVolume
```

<a id="sym-674401"></a>

## UWeightMapSetProperties::GetWeightMapsFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/WeightMapSetProperties.h, строка 29 · prototype

```
UE_API TArray<FString> UWeightMapSetProperties::GetWeightMapsFunc()
```

[Разбор связанной реализации](symbols-0673.md#sym-672252)

Комментарий исходника

```
this function is called provide set of available weight maps
```

<a id="sym-674402"></a>

## UWeightMapSetProperties::InitializeWeightMaps

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/WeightMapSetProperties.h, строка 39 · prototype

```
UE_API void UWeightMapSetProperties::InitializeWeightMaps(const TArray<FName> & WeightMapNames)
```

[Разбор связанной реализации](symbols-0673.md#sym-672249)

Комментарий исходника

```
set list of weightmap FNames explicitly. Adds "None" as first option.
```

<a id="sym-674403"></a>

## UWeightMapSetProperties::InitializeFromMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/WeightMapSetProperties.h, строка 42 · prototype

```
UE_API void UWeightMapSetProperties::InitializeFromMesh(const FMeshDescription * Mesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672250)

Комментарий исходника

```
set list of weightmap FNames based on per-vertex float attributes in MeshDescription. Adds "None" as first option.
```

<a id="sym-674404"></a>

## UWeightMapSetProperties::HasSelectedWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/WeightMapSetProperties.h, строка 45 · prototype

```
UE_API bool UWeightMapSetProperties::HasSelectedWeightMap() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672251)

Комментарий исходника

```
return true if any option other than "None" is selected
```

<a id="sym-674405"></a>

## UWeightMapSetProperties::SetSelectedFromWeightMapIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/PropertySets/WeightMapSetProperties.h, строка 48 · prototype

```
UE_API void UWeightMapSetProperties::SetSelectedFromWeightMapIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0673.md#sym-672253)

Комментарий исходника

```
set selected weightmap from its position in the WeightMapsList
```

<a id="sym-674406"></a>

## UE::Geometry::FMeshTypeContainer::GetMeshKey

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 48 · function

```
void * UE::Geometry::FMeshTypeContainer::GetMeshKey() const
```

AST · строки 48–48

```
48 Возвращает MeshPointer
```

<a id="sym-674407"></a>

## UE::Geometry::FMeshTypeContainer::GetStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 51 · function

```
UStaticMesh * UE::Geometry::FMeshTypeContainer::GetStaticMesh() const
```

AST · строки 51–58

```
53 Если (ensure(MeshType == ESceneMeshType::StaticMeshAsset))
55   Возвращает (UStaticMesh*)MeshPointer
57 Возвращает nullptr
```

<a id="sym-674408"></a>

## UE::Geometry::IMeshSpatialWrapper::~IMeshSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 140 · prototype

```
UE::Geometry::IMeshSpatialWrapper::~IMeshSpatialWrapper()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674409"></a>

## UE::Geometry::IMeshSpatialWrapper::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 145 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674410"></a>

## UE::Geometry::IMeshSpatialWrapper::GetTriangleCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 148 · prototype

```
int32 UE::Geometry::IMeshSpatialWrapper::GetTriangleCount() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674411"></a>

## UE::Geometry::IMeshSpatialWrapper::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 151 · prototype

```
FAxisAlignedBox3d UE::Geometry::IMeshSpatialWrapper::GetWorldBounds(TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674412"></a>

## UE::Geometry::IMeshSpatialWrapper::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 154 · prototype

```
double UE::Geometry::IMeshSpatialWrapper::FastWindingNumber(const FVector3d & P,const FTransformSequence3d & LocalToWorldTransform)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674413"></a>

## UE::Geometry::IMeshSpatialWrapper::RayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 157 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::RayIntersection(const FRay3d & WorldRay,const FTransformSequence3d & LocalToWorldTransform,FMeshSceneRayHit & WorldHitResultOut)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674414"></a>

## UE::Geometry::IMeshSpatialWrapper::CollectSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 160 · prototype

```
void UE::Geometry::IMeshSpatialWrapper::CollectSeedPoints(TArray<FVector3d> & WorldPoints,TFunctionRef<FVector3d (const FVector3d &)> LocalToWorldFunc)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674415"></a>

## UE::Geometry::IMeshSpatialWrapper::ProcessVerticesInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 163 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::ProcessVerticesInWorld(TFunctionRef<bool (const FVector3d &)> ProcessFunc,const FTransformSequence3d & LocalToWorldTransform)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674416"></a>

## UE::Geometry::IMeshSpatialWrapper::AppendMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 166 · prototype

```
void UE::Geometry::IMeshSpatialWrapper::AppendMesh(FDynamicMesh3 & AppendTo,const FTransformSequence3d & TransformSeq)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674417"></a>

## UE::Geometry::IMeshSpatialWrapper::IsTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 169 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::IsTriangle(int32 TriId) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674418"></a>

## UE::Geometry::IMeshSpatialWrapper::GetTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 172 · prototype

```
FIndex3i UE::Geometry::IMeshSpatialWrapper::GetTriangle(int32 TriId) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674419"></a>

## UE::Geometry::IMeshSpatialWrapper::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 175 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::HasNormals() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674420"></a>

## UE::Geometry::IMeshSpatialWrapper::HasUVs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 178 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::HasUVs(int UVLayer=0) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674421"></a>

## UE::Geometry::IMeshSpatialWrapper::TriBaryInterpolatePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 181 · prototype

```
FVector3d UE::Geometry::IMeshSpatialWrapper::TriBaryInterpolatePoint(int32 TriId,const FVector3d & BaryCoords) const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674422"></a>

## UE::Geometry::IMeshSpatialWrapper::TriBaryInterpolateNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 184 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::TriBaryInterpolateNormal(int32 TriId,const FVector3d & BaryCoords,FVector3f & NormalOut) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674423"></a>

## UE::Geometry::IMeshSpatialWrapper::TriBaryInterpolateUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 187 · prototype

```
bool UE::Geometry::IMeshSpatialWrapper::TriBaryInterpolateUV(int32 TriId,const FVector3d & BaryCoords,int UVLayer,FVector2f & UVOut) const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674424"></a>

## UE::Geometry::FActorChildMesh::FActorChildMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 216 · function

```
UE::Geometry::FActorChildMesh::FActorChildMesh()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-674425"></a>

## UE::Geometry::FActorChildMesh::FActorChildMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 217 · prototype

```
UE::Geometry::FActorChildMesh::FActorChildMesh(const FActorChildMesh &)
```

Явное объявление · строки 217–217

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674426"></a>

## UE::Geometry::FActorChildMesh::FActorChildMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 218 · prototype

```
UE::Geometry::FActorChildMesh::FActorChildMesh(FActorChildMesh &&)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674427"></a>

## UE::Geometry::FActorAdapter::FActorAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 246 · function

```
UE::Geometry::FActorAdapter::FActorAdapter()
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-674428"></a>

## UE::Geometry::FActorAdapter::FActorAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 247 · prototype

```
UE::Geometry::FActorAdapter::FActorAdapter(const FActorAdapter &)
```

Явное объявление · строки 247–247

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674429"></a>

## UE::Geometry::FActorAdapter::FActorAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 248 · prototype

```
UE::Geometry::FActorAdapter::FActorAdapter(FActorAdapter &&)
```

Явное объявление · строки 248–248

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674430"></a>

## UE::Geometry::FMeshSceneAdapter::~FMeshSceneAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 272 · prototype

```
UE::Geometry::FMeshSceneAdapter::~FMeshSceneAdapter()
```

Явное объявление · строки 272–272

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674431"></a>

## UE::Geometry::FMeshSceneAdapter::FMeshSceneAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 274 · function

```
UE::Geometry::FMeshSceneAdapter::FMeshSceneAdapter()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-674432"></a>

## UE::Geometry::FMeshSceneAdapter::FMeshSceneAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 275 · prototype

```
UE::Geometry::FMeshSceneAdapter::FMeshSceneAdapter(const FMeshSceneAdapter &)
```

Явное объявление · строки 275–275

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674433"></a>

## UE::Geometry::FMeshSceneAdapter::FMeshSceneAdapter

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 276 · prototype

```
UE::Geometry::FMeshSceneAdapter::FMeshSceneAdapter(FMeshSceneAdapter &&)
```

Явное объявление · строки 276–276

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-674434"></a>

## UE::Geometry::FMeshSceneAdapter::AddActors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 285 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::AddActors(const TArray<AActor * > & ActorsSetIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672354)

Комментарий исходника

```
Add the given Actors to the Mesh Scene
```

<a id="sym-674435"></a>

## UE::Geometry::FMeshSceneAdapter::AddComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 291 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::AddComponents(const TArray<UActorComponent * > & ComponentSetIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672355)

Комментарий исходника

```
Add the given Components to the Mesh Scene.
If multiple Components from the same Actor are passed in, duplicate FActorAdapters will be created
```

<a id="sym-674436"></a>

## UE::Geometry::FMeshSceneAdapter::GenerateBaseClosingMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 301 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::GenerateBaseClosingMesh(double BaseHeight=1.0,double ExtrudeHeight=0.0)
```

[Разбор связанной реализации](symbols-0673.md#sym-672403)

Комментарий исходника

```
Generate a new mesh that "caps" the mesh scene on the bottom. This can be used in cases where
the geometry is open on the base, to fill in the hole, which allows things like mesh-solidification
to work better. The base mesh is a polygon which can be optionally extruded.
Currently the closing mesh is a convex hull, todo: implement a better option
@param BaseHeight the height in world units from the bounding-box MinZ to consider as part of the "base".
@param ExtrudeHeight height in world units to extrude the generated base. Positive is in +Z direction. If zero, an open-boundary polygon is generated instead.
```

<a id="sym-674437"></a>

## UE::Geometry::FMeshSceneAdapter::Build

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 306 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::Build(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

[Разбор связанной реализации](symbols-0673.md#sym-672360)

Комментарий исходника

```
Build the Mesh Scene. This must be called after the functions above, and before any queries below can be run.
```

<a id="sym-674438"></a>

## UE::Geometry::FMeshSceneAdapter::BuildSpatialEvaluationCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 312 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::BuildSpatialEvaluationCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672389)

Комментарий исходника

```
Precompute data structures that accelerate spatial evaluation queries. Precondition for calling FastWindingNumber() and FindNearestRayIntersection().
This can be called after Build() has completed
```

<a id="sym-674439"></a>

## UE::Geometry::FMeshSceneAdapter::FastUpdateTransforms

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 319 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::FastUpdateTransforms(bool bRebuildSpatialCache)
```

[Разбор связанной реализации](symbols-0673.md#sym-672397)

Комментарий исходника

```
Update the transforms on all the Components in the current Mesh Scene. Requires that Build() has been called.
This will invalidate any existing SpatialEvaluationCache
@param bRebuildSpatialCache if true, rebuild the SpatialEvaluationCache
```

<a id="sym-674440"></a>

## UE::Geometry::FMeshSceneAdapter::GetBoundingBox

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 327 · prototype

```
UE_API FAxisAlignedBox3d UE::Geometry::FMeshSceneAdapter::GetBoundingBox()
```

[Разбор связанной реализации](symbols-0673.md#sym-672382)

Комментарий исходника

```
@return bounding box for the Actor set
```

<a id="sym-674441"></a>

## UE::Geometry::FMeshSceneAdapter::GetGeometryStatistics

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 342 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::GetGeometryStatistics(FStatistics & StatsOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672380)

Комментарий исходника

```
@return bounding box for the Actor set
```

<a id="sym-674442"></a>

## UE::Geometry::FMeshSceneAdapter::CollectMeshSeedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 345 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::CollectMeshSeedPoints(TArray<FVector3d> & PointsOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672384)

Комментарий исходника

```
@return a set of points on the surface of the meshes, can be used to initialize the MarchingCubes mesher
```

<a id="sym-674443"></a>

## UE::Geometry::FMeshSceneAdapter::FastWindingNumber

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 351 · prototype

```
UE_API double UE::Geometry::FMeshSceneAdapter::FastWindingNumber(const FVector3d & WorldPoint,bool bFastEarlyOutIfPossible=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672386)

Комментарий исходника

```
@return FastWindingNumber computed at WorldPoint across all mesh Actors/Components 
@param bFastEarlyOutIfPossible if true, then if any Mesh Scene Element returns a Winding Number of 1, the function returns immediately
```

<a id="sym-674444"></a>

## UE::Geometry::FMeshSceneAdapter::FindNearestRayIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 358 · prototype

```
UE_API bool UE::Geometry::FMeshSceneAdapter::FindNearestRayIntersection(const FRay3d & WorldRay,FMeshSceneRayHit & HitResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672394)

Комментарий исходника

```
Intersect the given Ray with the MeshScene and find the nearest mesh hit
@param HitResultOut ray-intersection information will be returned here
@return true if hit was found and HitResultOut is initialized
```

<a id="sym-674445"></a>

## UE::Geometry::FMeshSceneAdapter::GetAccumulatedMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 361 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::GetAccumulatedMesh(FDynamicMesh3 & AccumMesh)
```

[Разбор связанной реализации](symbols-0673.md#sym-672402)

Комментарий исходника

```
Append all instance triangles to a single mesh. May be **very** large.
```

<a id="sym-674446"></a>

## UE::Geometry::FMeshSceneAdapter::GetMeshBoundingBoxes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 364 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::GetMeshBoundingBoxes(TArray<FAxisAlignedBox3d> & Bounds)
```

[Разбор связанной реализации](symbols-0673.md#sym-672399)

Комментарий исходника

```
Get all world-space bounding boxes for all Scene Meshes
```

<a id="sym-674447"></a>

## UE::Geometry::FMeshSceneAdapter::GetMeshBoundingBox

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 367 · prototype

```
UE_API FAxisAlignedBox3d UE::Geometry::FMeshSceneAdapter::GetMeshBoundingBox(UActorComponent * Component,int32 ComponentIndex=-1)
```

[Разбор связанной реализации](symbols-0673.md#sym-672401)

Комментарий исходника

```
@return world-space bounding box for the Scene Mesh of the specified Component and ComponentIndex. Requires that SpatialEvaluationCache is available.
```

<a id="sym-674448"></a>

## UE::Geometry::FMeshSceneAdapter::ParallelMeshVertexEnumeration

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 382 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::ParallelMeshVertexEnumeration(TFunctionRef<bool (int32 NumMeshes)> InitializeFunc,TFunctionRef<bool (int32 MeshIndex,AActor * SourceActor,const FActorChildMesh * ChildMeshInfo,const FAxisAlignedBox3d & WorldBounds)> MeshFilterFunc,TFunctionRef<bool (int32 MeshIndex,AActor * SourceActor,const FActorChildMesh * ChildMeshInfo,const FVector3d & WorldPos)> PerVertexFunc,bool bForceSingleThreaded=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672406)

Комментарий исходника

```
Run a custom query across all world-transformed scene mesh vertices. Requires that SpatialEvaluationCache is available.
The internal loop is run as:
 ParallelFor(SceneMesh, {
   if ( MeshFilterFunc(SceneMesh) ) {
     for ( FVector3d Vtx in Scene Mesh ) { PerVertexFunc(Vtx) }
   }
 }

@param InitializeFunc called with the total number of scene meshes. MeshIndex in later queries will be < NumMeshes  Return false to terminate query.
@param MeshFilterFunc called once for each scene mesh, with unique MeshIndex per scene mesh. Return false to skip this scene mesh.
@param PerVertexFunc called for each worldspace-transformed scene mesh vertex. Return false to terminate enumeration over this scene mesh.
```

<a id="sym-674449"></a>

## UE::Geometry::FMeshSceneAdapter::ProcessActorChildMeshes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 392 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::ProcessActorChildMeshes(TFunctionRef<void (const FActorAdapter * ActorAdapter,const FActorChildMesh * ChildMesh)> ProcessFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672409)

Комментарий исходника

```
Run a custom query across all scene actor child meshes.
```

<a id="sym-674450"></a>

## UE::Geometry::FMeshSceneAdapter::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 395 · prototype

```
UE_API bool UE::Geometry::FMeshSceneAdapter::IsValid() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672359)

Комментарий исходника

```
Whether valid actors/components were added to the scene representation
```

<a id="sym-674451"></a>

## UE::Geometry::FMeshSceneAdapter::InitializeSpatialWrappers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 446 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::InitializeSpatialWrappers(const TArray<FActorAdapter * > & NewItemsToProcess)
```

[Разбор связанной реализации](symbols-0673.md#sym-672356)

<a id="sym-674452"></a>

## UE::Geometry::FMeshSceneAdapter::ForEachSpatialWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 448 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::ForEachSpatialWrapper(TFunctionRef<void (TSharedPtr<FSpatialWrapperInfo>)> Func) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672358)

<a id="sym-674453"></a>

## UE::Geometry::FMeshSceneAdapter::UpdateActorBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 452 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::UpdateActorBounds(FActorAdapter & Actor)
```

[Разбор связанной реализации](symbols-0673.md#sym-672365)

<a id="sym-674454"></a>

## UE::Geometry::FMeshSceneAdapter::Build_FullDecompose

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/MeshSceneAdapter.h, строка 454 · prototype

```
UE_API void UE::Geometry::FMeshSceneAdapter::Build_FullDecompose(const FMeshSceneAdapterBuildOptions & BuildOptions)
```

[Разбор связанной реализации](symbols-0673.md#sym-672370)

<a id="sym-674455"></a>

## UE::Geometry::FSceneCapturePhotoSet::FSceneCapturePhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 51 · prototype

```
UE_API UE::Geometry::FSceneCapturePhotoSet::FSceneCapturePhotoSet()
```

[Разбор связанной реализации](symbols-0673.md#sym-672410)

<a id="sym-674456"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetCaptureSceneActors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 58 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetCaptureSceneActors(UWorld * World,const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0673.md#sym-672412)

Комментарий исходника

```
Set the target World and set of Actors/Components
If World != this->World or Actors != this->Actors all existing photo sets are cleared
Note: The caller must ensure Actors does not contain nullptr
```

<a id="sym-674457"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetCaptureSceneComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 59 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetCaptureSceneComponents(UWorld * World,const TArray<UActorComponent * > & Components)
```

[Разбор связанной реализации](symbols-0673.md#sym-672413)

<a id="sym-674458"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetCaptureSceneActorsAndComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 60 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetCaptureSceneActorsAndComponents(UWorld * World,const TArray<AActor * > & Actors,const TArray<UActorComponent * > & Components)
```

[Разбор связанной реализации](symbols-0673.md#sym-672414)

<a id="sym-674459"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetCaptureTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 62 · prototype

```
UE_API UWorld * UE::Geometry::FSceneCapturePhotoSet::GetCaptureTargetWorld()
```

[Разбор связанной реализации](symbols-0673.md#sym-672416)

<a id="sym-674460"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetSpatialPhotoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 68 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetSpatialPhotoParams(const TArray<FSpatialPhotoParams> & SpatialParams)
```

[Разбор связанной реализации](symbols-0673.md#sym-672417)

Комментарий исходника

```
Set the parameters positioning the virtual cameras used to capture the photo sets
If SpatialParams != this->PhotoSetParams all existing photo sets are cleared (TODO clear on a more granular level)
```

<a id="sym-674461"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetSpatialPhotoParams

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 69 · prototype

```
UE_API const TArray<FSpatialPhotoParams> & UE::Geometry::FSceneCapturePhotoSet::GetSpatialPhotoParams() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672419)

<a id="sym-674462"></a>

## UE::Geometry::FSceneCapturePhotoSet::DisableAllCaptureTypes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 75 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::DisableAllCaptureTypes()
```

[Разбор связанной реализации](symbols-0673.md#sym-672422)

Комментарий исходника

```
Disable all capture types. By default a standard set of capture types is enabled but, for performance reasons,
you can use this function to disable them all and then only enable the ones you need.
```

<a id="sym-674463"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetCaptureTypeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 81 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetCaptureTypeEnabled(ERenderCaptureType CaptureType,bool bEnabled)
```

[Разбор связанной реализации](symbols-0673.md#sym-672424)

Комментарий исходника

```
Enable/Disable a particular capture type
If bEnabled == false the corresponding photo set will be cleared
```

<a id="sym-674464"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetCaptureTypeStatus

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 100 · prototype

```
UE_API ECaptureTypeStatus UE::Geometry::FSceneCapturePhotoSet::GetCaptureTypeStatus(ERenderCaptureType CaptureType) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672425)

Комментарий исходника

```
Returns the current status of the given capture type
```

<a id="sym-674465"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetSceneCaptureStatus

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 106 · prototype

```
UE_API FStatus UE::Geometry::FSceneCapturePhotoSet::GetSceneCaptureStatus() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672426)

Комментарий исходника

```
Returns the current status of all capture types
```

<a id="sym-674466"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 112 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetCaptureConfig(ERenderCaptureType CaptureType,const FRenderCaptureConfig & Config)
```

[Разбор связанной реализации](symbols-0673.md#sym-672420)

Комментарий исходника

```
Configure the given capture type
If Config != the existing capture config the corresponding photo set will be cleared
```

<a id="sym-674467"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 113 · prototype

```
UE_API FRenderCaptureConfig UE::Geometry::FSceneCapturePhotoSet::GetCaptureConfig(ERenderCaptureType CaptureType) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672421)

<a id="sym-674468"></a>

## UE::Geometry::FSceneCapturePhotoSet::Compute

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 119 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::Compute()
```

[Разбор связанной реализации](symbols-0673.md#sym-672427)

Комментарий исходника

```
Render the configured scene, for the configured capture types from the configured viewpoints.
This function the does most of the work.
```

<a id="sym-674469"></a>

## UE::Geometry::FSceneCapturePhotoSet::OptimizePhotoSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 124 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::OptimizePhotoSets()
```

[Разбор связанной реализации](symbols-0673.md#sym-672432)

Комментарий исходника

```
Post-process the various PhotoSets after capture, to reduce memory usage and sampling cost.
```

<a id="sym-674470"></a>

## UE::Geometry::FSceneCapturePhotoSet::FSceneSample::FSceneSample

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 144 · prototype

```
UE_API UE::Geometry::FSceneCapturePhotoSet::FSceneSample::FSceneSample()
```

[Разбор связанной реализации](symbols-0673.md#sym-672433)

<a id="sym-674471"></a>

## UE::Geometry::FSceneCapturePhotoSet::FSceneSample::GetValue3f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 147 · prototype

```
UE_API FVector3f UE::Geometry::FSceneCapturePhotoSet::FSceneSample::GetValue3f(ERenderCaptureType CaptureType) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672434)

Комментарий исходника

```
@return value for the given captured channel, or default value
```

<a id="sym-674472"></a>

## UE::Geometry::FSceneCapturePhotoSet::FSceneSample::GetValue4f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 148 · prototype

```
UE_API FVector4f UE::Geometry::FSceneCapturePhotoSet::FSceneSample::GetValue4f(ERenderCaptureType CaptureType) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672435)

<a id="sym-674473"></a>

## UE::Geometry::FSceneCapturePhotoSet::ComputeSample

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 158 · prototype

```
UE_API bool UE::Geometry::FSceneCapturePhotoSet::ComputeSample(const FRenderCaptureTypeFlags & SampleChannels,const FVector3d & Position,const FVector3d & Normal,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,FSceneSample & DefaultsInResultsOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672437)

Комментарий исходника

```
Sample the requested SampleChannels from the available PhotoSets to determine
values at the given 3D Position/Normal. This calls TSpatialPhotoSet::ComputeSample()
internally, see that function for more details.
@param DefaultsInResultsOut this value is passed in by caller with suitable Default values, and returned with any available computed values updated
```

<a id="sym-674474"></a>

## UE::Geometry::FSceneCapturePhotoSet::ComputeSampleLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 171 · prototype

```
UE_API bool UE::Geometry::FSceneCapturePhotoSet::ComputeSampleLocation(const FVector3d & Position,const FVector3d & Normal,float ValidSampleDepthThreshold,TFunctionRef<bool (const FVector3d &,const FVector3d &)> VisibilityFunction,int & PhotoIndex,FVector2d & PhotoCoords) const
```

Комментарий исходника

```
If ValidSampleDepthThreshold >  0 then the VisibilityFunction and the DeviceDepthPhotoSet will be used to determine
sample validity. Using DeviceDepthPhotoSet will mitigate artefacts caused by samples which cannot be determined
invalid by querying only the VisibilityFunction.
If ValidSampleDepthThreshold <= 0 only VisibilityFunction will be used to determine sample validity
```

<a id="sym-674475"></a>

## UE::Geometry::FSceneCapturePhotoSet::ComputeSampleNearest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 186 · prototype

```
FVector4f UE::Geometry::FSceneCapturePhotoSet::ComputeSampleNearest(const int & PhotoIndex,const FVector2d & PhotoCoords,const FSceneSample & DefaultSample) const
```

[Разбор связанной реализации](symbols-0675.md#sym-674495)

Комментарий исходника

```
@returns the value of the nearest pixel in the given photo for the given CaptureType
Note: This function does not interpolate because this causes artefacts; two adjacent pixels on a photo can be
from parts of the scene which are very far from each other so interpolating the values when makes no sense.
Texture filtering is accomplished by the baking framework where it can use correctly localized information.
```

<a id="sym-674476"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetSceneSamples

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 219 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::GetSceneSamples(FSceneSamples & OutSamples)
```

[Разбор связанной реализации](symbols-0673.md#sym-672438)

Комментарий исходника

```
Fills in the non-null arrays in OutSamples if the status of the needed captures is Computed
```

<a id="sym-674477"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetBaseColorPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 221 · function

```
const FSpatialPhotoSet3f & UE::Geometry::FSceneCapturePhotoSet::GetBaseColorPhotoSet()
```

Границы Ctags · строки 221–221

```
221 Возвращает BaseColorPhotoSet
```

<a id="sym-674478"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetRoughnessPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 222 · function

```
const FSpatialPhotoSet1f & UE::Geometry::FSceneCapturePhotoSet::GetRoughnessPhotoSet()
```

Границы Ctags · строки 222–222

```
222 Возвращает RoughnessPhotoSet
```

<a id="sym-674479"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetSpecularPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 223 · function

```
const FSpatialPhotoSet1f & UE::Geometry::FSceneCapturePhotoSet::GetSpecularPhotoSet()
```

Границы Ctags · строки 223–223

```
223 Возвращает SpecularPhotoSet
```

<a id="sym-674480"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetMetallicPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 224 · function

```
const FSpatialPhotoSet1f & UE::Geometry::FSceneCapturePhotoSet::GetMetallicPhotoSet()
```

Границы Ctags · строки 224–224

```
224 Возвращает MetallicPhotoSet
```

<a id="sym-674481"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetPackedMRSPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 225 · function

```
const FSpatialPhotoSet3f & UE::Geometry::FSceneCapturePhotoSet::GetPackedMRSPhotoSet()
```

Границы Ctags · строки 225–225

```
225 Возвращает PackedMRSPhotoSet
```

<a id="sym-674482"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetWorldNormalPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 226 · function

```
const FSpatialPhotoSet3f & UE::Geometry::FSceneCapturePhotoSet::GetWorldNormalPhotoSet()
```

Границы Ctags · строки 226–226

```
226 Возвращает WorldNormalPhotoSet
```

<a id="sym-674483"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetEmissivePhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 227 · function

```
const FSpatialPhotoSet3f & UE::Geometry::FSceneCapturePhotoSet::GetEmissivePhotoSet()
```

Границы Ctags · строки 227–227

```
227 Возвращает EmissivePhotoSet
```

<a id="sym-674484"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetOpacityPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 228 · function

```
const FSpatialPhotoSet1f & UE::Geometry::FSceneCapturePhotoSet::GetOpacityPhotoSet()
```

Границы Ctags · строки 228–228

```
228 Возвращает OpacityPhotoSet
```

<a id="sym-674485"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetSubsurfaceColorPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 229 · function

```
const FSpatialPhotoSet3f & UE::Geometry::FSceneCapturePhotoSet::GetSubsurfaceColorPhotoSet()
```

Границы Ctags · строки 229–229

```
229 Возвращает SubsurfaceColorPhotoSet
```

<a id="sym-674486"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetDeviceDepthPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 230 · function

```
const FSpatialPhotoSet1f & UE::Geometry::FSceneCapturePhotoSet::GetDeviceDepthPhotoSet()
```

Границы Ctags · строки 230–230

```
230 Возвращает DeviceDepthPhotoSet
```

<a id="sym-674487"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetEnableWriteDebugImages

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 237 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetEnableWriteDebugImages(bool bEnable,FString FolderName=FString ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672442)

Комментарий исходника

```
Enable debug image writing. All captured images will be written to <Project>/Intermediate/<FolderName>.
If FolderName is not specified, "SceneCapturePhotoSet" is used by default.
See FWorldRenderCapture::SetEnableWriteDebugImage() for more details
```

<a id="sym-674488"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetEnableVisibilityByUnregisterMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 245 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::SetEnableVisibilityByUnregisterMode(bool bEnable)
```

[Разбор связанной реализации](symbols-0673.md#sym-672439)

Комментарий исходника

```
If enabled, any Component Scene Proxies in the level that are not meant to be included in
the capture (ie not added via SetCaptureSceneActors), will be unregistered to hide them.
This is generally not necessary, and disabled by default, but in some cases the Renderer
may not be able to fully exclude the effects of an object via hidden/visible flags.
```

<a id="sym-674489"></a>

## UE::Geometry::FSceneCapturePhotoSet::SetAllowCancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 247 · function

```
void UE::Geometry::FSceneCapturePhotoSet::SetAllowCancel(bool bAllowCancelIn)
```

Выполняет присваивание bAllowCancel из bAllowCancelIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в bAllowCancel значение bAllowCancelIn
```

<a id="sym-674490"></a>

## UE::Geometry::FSceneCapturePhotoSet::Cancelled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 252 · function

```
bool UE::Geometry::FSceneCapturePhotoSet::Cancelled() const
```

AST · строки 252–255

```
254 Возвращает bWasCancelled
```

<a id="sym-674491"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetPhotoSet1f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 289 · prototype

```
UE_API FSpatialPhotoSet1f & UE::Geometry::FSceneCapturePhotoSet::GetPhotoSet1f(ERenderCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672443)

<a id="sym-674492"></a>

## UE::Geometry::FSceneCapturePhotoSet::GetPhotoSet3f

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 291 · prototype

```
UE_API FSpatialPhotoSet3f & UE::Geometry::FSceneCapturePhotoSet::GetPhotoSet3f(ERenderCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672444)

<a id="sym-674493"></a>

## UE::Geometry::FSceneCapturePhotoSet::EmptyPhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 293 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::EmptyPhotoSet(ERenderCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672445)

<a id="sym-674494"></a>

## UE::Geometry::FSceneCapturePhotoSet::EmptyAllPhotoSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 295 · prototype

```
UE_API void UE::Geometry::FSceneCapturePhotoSet::EmptyAllPhotoSets()
```

[Разбор связанной реализации](symbols-0673.md#sym-672440)

<a id="sym-674495"></a>

## UE::Geometry::FSceneCapturePhotoSet::ComputeSampleNearest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 300 · function

```
FVector4f UE::Geometry::FSceneCapturePhotoSet::ComputeSampleNearest(const int & PhotoIndex,const FVector2d & PhotoCoords,const FSceneSample & DefaultSample) const
```

AST · строки 300–371

```
305 Если (CaptureType == ERenderCaptureType::BaseColor)
307   Объявляет — FVector3f BaseColor = BaseColorPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.BaseColor);
308   Возвращает FVector4f(BaseColor, 1.f)
311 Иначе
311   Если (CaptureType == ERenderCaptureType::Roughness)
313     Объявляет — float Roughness = RoughnessPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.Roughness);
314     Возвращает FVector4f(Roughness, Roughness, Roughness, 1.f)
317   Иначе
317     Если (CaptureType == ERenderCaptureType::Specular)
319       Объявляет — float Specular = SpecularPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.Specular);
320       Возвращает FVector4f(Specular, Specular, Specular, 1.f)
323     Иначе
323       Если (CaptureType == ERenderCaptureType::Metallic)
325         Объявляет — float Metallic = MetallicPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.Metallic);
326         Возвращает FVector4f(Metallic, Metallic, Metallic, 1.f)
329       Иначе
329         Если (CaptureType == ERenderCaptureType::CombinedMRS)
331           Объявляет — FVector3f MRSValue(DefaultSample.Metallic, DefaultSample.Roughness, DefaultSample.Specular);
332           Записывает в MRSValue значение PackedMRSPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, MRSValue)
333           Возвращает FVector4f(MRSValue, 1.f)
336         Иначе
336           Если (CaptureType == ERenderCaptureType::Emissive)
338             Объявляет — FVector3f Emissive = EmissivePhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.Emissive);
339             Возвращает FVector4f(Emissive, 1.f)
342           Иначе
342             Если (CaptureType == ERenderCaptureType::Opacity)
344               Объявляет — float Opacity = OpacityPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.Opacity);
345               Возвращает FVector4f(Opacity, Opacity, Opacity, 1.f)
348             Иначе
348               Если (CaptureType == ERenderCaptureType::SubsurfaceColor)
350                 Объявляет — FVector3f SubsurfaceColor = SubsurfaceColorPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.SubsurfaceColor);
351                 Возвращает FVector4f(SubsurfaceColor, 1.f)
354               Иначе
354                 Если (CaptureType == ERenderCaptureType::WorldNormal)
356                   Объявляет — FVector3f WorldNormal = WorldNormalPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.WorldNormal);
357                   Возвращает FVector4f(WorldNormal, 1.f)
360                 Иначе
360                   Если (CaptureType == ERenderCaptureType::DeviceDepth)
362                     Объявляет — float Depth = DeviceDepthPhotoSet.ComputeSampleNearest(PhotoIndex, PhotoCoords, DefaultSample.DeviceDepth);
363                     Возвращает FVector4f(Depth, Depth, Depth, 1.f)
366                   Иначе
368                     Вызывает ensure(false)
369                     Возвращает FVector4f::Zero()
```

<a id="sym-674496"></a>

## UE::Geometry::ComputeStandardExteriorSpatialPhotoParameters

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneCapturePhotoSet.h, строка 374 · prototype

```
TArray<FSpatialPhotoParams> UE::Geometry::ComputeStandardExteriorSpatialPhotoParameters(UWorld * Unused,const TArray<AActor * > & Actors,const TArray<UActorComponent * > & Components,FImageDimensions PhotoDimensions,double HorizontalFOVDegrees,double NearPlaneDist,bool bFaces,bool bUpperCorners,bool bLowerCorners,bool bUpperEdges,bool bSideEdges)
```

[Разбор связанной реализации](symbols-0673.md#sym-672446)

<a id="sym-674497"></a>

## UE::Geometry::ISceneGeometrySpatial::ISceneGeometrySpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 67 · prototype

```
UE::Geometry::ISceneGeometrySpatial::ISceneGeometrySpatial()
```

[Разбор связанной реализации](symbols-0673.md#sym-672448)

<a id="sym-674498"></a>

## UE::Geometry::ISceneGeometrySpatial::~ISceneGeometrySpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 68 · prototype

```
UE::Geometry::ISceneGeometrySpatial::~ISceneGeometrySpatial()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674499"></a>

## UE::Geometry::ISceneGeometrySpatial::GetID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 70 · function

```
int32 UE::Geometry::ISceneGeometrySpatial::GetID() const
```

AST · строки 70–70

```
70 Возвращает SpatialID
```

<a id="sym-674500"></a>

## UE::Geometry::ISceneGeometrySpatial::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 72 · prototype

```
bool UE::Geometry::ISceneGeometrySpatial::IsValid()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674501"></a>

## UE::Geometry::ISceneGeometrySpatial::IsVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 73 · prototype

```
bool UE::Geometry::ISceneGeometrySpatial::IsVisible()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674502"></a>

## UE::Geometry::ISceneGeometrySpatial::GetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 75 · prototype

```
UPrimitiveComponent * UE::Geometry::ISceneGeometrySpatial::GetComponent()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674503"></a>

## UE::Geometry::ISceneGeometrySpatial::GetWorldBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 77 · prototype

```
FAxisAlignedBox3d UE::Geometry::ISceneGeometrySpatial::GetWorldBounds()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674504"></a>

## UE::Geometry::ISceneGeometrySpatial::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 78 · prototype

```
bool UE::Geometry::ISceneGeometrySpatial::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,double MaxDistance=TNumericLimits<double>::Max ())
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674505"></a>

## UE::Geometry::ISceneGeometrySpatial::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 82 · prototype

```
bool UE::Geometry::ISceneGeometrySpatial::GetGeometry(EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674506"></a>

## UE::Geometry::ISceneGeometrySpatial::OnGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 84 · prototype

```
void UE::Geometry::ISceneGeometrySpatial::OnGeometryModified(bool bDeferSpatialRebuild)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674507"></a>

## UE::Geometry::ISceneGeometrySpatial::OnTransformModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 85 · prototype

```
void UE::Geometry::ISceneGeometrySpatial::OnTransformModified()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674508"></a>

## UE::Geometry::FSceneGeometryID::FSceneGeometryID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 99 · function

```
UE::Geometry::FSceneGeometryID::FSceneGeometryID()
```

Выполняет присваивание UniqueID из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в UniqueID значение 0
```

<a id="sym-674509"></a>

## UE::Geometry::FSceneGeometryID::FSceneGeometryID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 100 · function

```
UE::Geometry::FSceneGeometryID::FSceneGeometryID(int32 ID)
```

Выполняет присваивание UniqueID из ID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в UniqueID значение ID
```

<a id="sym-674510"></a>

## UE::Geometry::FSceneGeometryID::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 101 · function

```
bool UE::Geometry::FSceneGeometryID::operator ==(const FSceneGeometryID & Other) const
```

Результат определяет оператор == для левого операнда UniqueID и правого операнда Other.UniqueID.

AST · строки 101–101

```
101 Возвращает UniqueID == Other.UniqueID
```

<a id="sym-674511"></a>

## UE::Geometry::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 103 · function

```
uint32 UE::Geometry::GetTypeHash(const FSceneGeometryID & Identifier)
```

AST · строки 103–106

```
105 Возвращает ::GetTypeHash(Identifier.UniqueID)
```

<a id="sym-674512"></a>

## UE::Geometry::FSceneGeometrySpatialCache::FSceneGeometrySpatialCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 116 · prototype

```
UE_API UE::Geometry::FSceneGeometrySpatialCache::FSceneGeometrySpatialCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672488)

<a id="sym-674513"></a>

## UE::Geometry::FSceneGeometrySpatialCache::~FSceneGeometrySpatialCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 117 · prototype

```
UE_API UE::Geometry::FSceneGeometrySpatialCache::~FSceneGeometrySpatialCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672489)

<a id="sym-674514"></a>

## UE::Geometry::FSceneGeometrySpatialCache::EnableComponentTracking

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 119 · prototype

```
UE_API bool UE::Geometry::FSceneGeometrySpatialCache::EnableComponentTracking(UPrimitiveComponent * Component,FSceneGeometryID & IdentifierOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672490)

<a id="sym-674515"></a>

## UE::Geometry::FSceneGeometrySpatialCache::DisableComponentTracking

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 121 · prototype

```
UE_API void UE::Geometry::FSceneGeometrySpatialCache::DisableComponentTracking(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0673.md#sym-672491)

<a id="sym-674516"></a>

## UE::Geometry::FSceneGeometrySpatialCache::DisableGeometryTracking

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 122 · prototype

```
UE_API void UE::Geometry::FSceneGeometrySpatialCache::DisableGeometryTracking(FSceneGeometryID & IdentifierOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672492)

<a id="sym-674517"></a>

## UE::Geometry::FSceneGeometrySpatialCache::HaveCacheForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 124 · prototype

```
UE_API bool UE::Geometry::FSceneGeometrySpatialCache::HaveCacheForComponent(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0673.md#sym-672497)

<a id="sym-674518"></a>

## UE::Geometry::FSceneGeometrySpatialCache::NotifyTransformUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 127 · prototype

```
UE_API bool UE::Geometry::FSceneGeometrySpatialCache::NotifyTransformUpdate(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-0673.md#sym-672498)

<a id="sym-674519"></a>

## UE::Geometry::FSceneGeometrySpatialCache::NotifyGeometryUpdate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 128 · prototype

```
UE_API bool UE::Geometry::FSceneGeometrySpatialCache::NotifyGeometryUpdate(UPrimitiveComponent * Component,bool bDeferRebuild)
```

[Разбор связанной реализации](symbols-0673.md#sym-672499)

<a id="sym-674520"></a>

## UE::Geometry::FSceneGeometrySpatialCache::FindNearestHit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 130 · prototype

```
UE_API bool UE::Geometry::FSceneGeometrySpatialCache::FindNearestHit(const FRay3d & WorldRay,FSceneGeometryPoint & HitResultOut,FSceneGeometryID & HitIdentifier,const FSceneQueryVisibilityFilter * VisibilityFilter=nullptr,double MaxDistance=TNumericLimits<double>::Max ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672493)

<a id="sym-674521"></a>

## UE::Geometry::FSceneGeometrySpatialCache::GetGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/SceneGeometrySpatialCache.h, строка 137 · prototype

```
UE_API bool UE::Geometry::FSceneGeometrySpatialCache::GetGeometry(FSceneGeometryID Identifier,EGeometryPointType GeometryType,int32 GeometryIndex,bool bWorldSpace,FVector3d & A,FVector3d & B,FVector3d & C)
```

[Разбор связанной реализации](symbols-0673.md#sym-672496)

<a id="sym-674522"></a>

## UE::Geometry::ForEachCaptureType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 39 · function

```
void UE::Geometry::ForEachCaptureType(const FunctionType & Function)
```

AST · строки 39–51

```
41 Вызывает Function(ERenderCaptureType::BaseColor)
42 Вызывает Function(ERenderCaptureType::Roughness)
43 Вызывает Function(ERenderCaptureType::Specular)
44 Вызывает Function(ERenderCaptureType::Metallic)
45 Вызывает Function(ERenderCaptureType::CombinedMRS)
46 Вызывает Function(ERenderCaptureType::WorldNormal)
47 Вызывает Function(ERenderCaptureType::Emissive)
48 Вызывает Function(ERenderCaptureType::Opacity)
49 Вызывает Function(ERenderCaptureType::SubsurfaceColor)
50 Вызывает Function(ERenderCaptureType::DeviceDepth)
```

<a id="sym-674523"></a>

## UE::Geometry::FRenderCaptureConfig::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 59 · function

```
bool UE::Geometry::FRenderCaptureConfig::operator ==(const FRenderCaptureConfig & Other) const
```

Результат определяет оператор == для левого операнда bAntiAliasing и правого операнда Other.bAntiAliasing.

AST · строки 59–62

```
61 Возвращает bAntiAliasing == Other.bAntiAliasing
```

<a id="sym-674524"></a>

## UE::Geometry::FRenderCaptureConfig::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 64 · function

```
bool UE::Geometry::FRenderCaptureConfig::operator !=(const FRenderCaptureConfig & Other) const
```

AST · строки 64–67

```
66 Возвращает !operator==(Other)
```

<a id="sym-674525"></a>

## UE::Geometry::GetDefaultRenderCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 70 · prototype

```
FRenderCaptureConfig UE::Geometry::GetDefaultRenderCaptureConfig(ERenderCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672512)

<a id="sym-674526"></a>

## UE::Geometry::FRenderCaptureTypeFlags::All

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 89 · prototype

```
UE_API FRenderCaptureTypeFlags UE::Geometry::FRenderCaptureTypeFlags::All(bool bCombinedMRS=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672500)

Комментарий исходника

```
@return FRenderCaptureTypeFlags with all types enabled/true
```

<a id="sym-674527"></a>

## UE::Geometry::FRenderCaptureTypeFlags::None

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 92 · prototype

```
UE_API FRenderCaptureTypeFlags UE::Geometry::FRenderCaptureTypeFlags::None()
```

[Разбор связанной реализации](symbols-0673.md#sym-672502)

Комментарий исходника

```
@return FRenderCaptureTypeFlags with all types disabled/false
```

<a id="sym-674528"></a>

## UE::Geometry::FRenderCaptureTypeFlags::BaseColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 95 · prototype

```
UE_API FRenderCaptureTypeFlags UE::Geometry::FRenderCaptureTypeFlags::BaseColor()
```

[Разбор связанной реализации](symbols-0673.md#sym-672503)

Комментарий исходника

```
@return FRenderCaptureTypeFlags with only BaseColor enabled/true
```

<a id="sym-674529"></a>

## UE::Geometry::FRenderCaptureTypeFlags::WorldNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 98 · prototype

```
UE_API FRenderCaptureTypeFlags UE::Geometry::FRenderCaptureTypeFlags::WorldNormal()
```

[Разбор связанной реализации](symbols-0673.md#sym-672504)

Комментарий исходника

```
@return FRenderCaptureTypeFlags with only WorldNormal enabled/true
```

<a id="sym-674530"></a>

## UE::Geometry::FRenderCaptureTypeFlags::Single

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 101 · prototype

```
UE_API FRenderCaptureTypeFlags UE::Geometry::FRenderCaptureTypeFlags::Single(ERenderCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672505)

Комментарий исходника

```
@return FRenderCaptureTypeFlags with a single capture type enabled/true
```

<a id="sym-674531"></a>

## UE::Geometry::FRenderCaptureTypeFlags::SetEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 104 · prototype

```
UE_API void UE::Geometry::FRenderCaptureTypeFlags::SetEnabled(ERenderCaptureType CaptureType,bool bEnabled)
```

[Разбор связанной реализации](symbols-0673.md#sym-672506)

Комментарий исходника

```
Set the indicated CaptureType to enabled
```

<a id="sym-674532"></a>

## UE::Geometry::FRenderCaptureTypeFlags::operator []

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 107 · prototype

```
UE_API bool & UE::Geometry::FRenderCaptureTypeFlags::operator [](ERenderCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672507)

Комментарий исходника

```
@return mutable flag corresponding to the given CaptureType
```

<a id="sym-674533"></a>

## UE::Geometry::FRenderCaptureTypeFlags::operator []

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 110 · prototype

```
UE_API const bool & UE::Geometry::FRenderCaptureTypeFlags::operator [](ERenderCaptureType CaptureType) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672508)

Комментарий исходника

```
@return constant flag corresponding to the given CaptureType
```

<a id="sym-674534"></a>

## UE::Geometry::FRenderCaptureTypeFlags::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 113 · prototype

```
UE_API bool UE::Geometry::FRenderCaptureTypeFlags::operator ==(const FRenderCaptureTypeFlags & Other) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672509)

Комментарий исходника

```
@return true if the flags for this object match the Other object and false otherwise
```

<a id="sym-674535"></a>

## UE::Geometry::FRenderCaptureTypeFlags::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 114 · prototype

```
UE_API bool UE::Geometry::FRenderCaptureTypeFlags::operator !=(const FRenderCaptureTypeFlags & Other) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672511)

<a id="sym-674536"></a>

## UE::Geometry::TRenderCaptureTypeData::operator []

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 135 · function

```
T & UE::Geometry::TRenderCaptureTypeData::operator [](ERenderCaptureType CaptureType)
```

Границы Ctags · строки 135–163

```
137 Выбор ветви — switch (CaptureType)
139   Ветка ERenderCaptureType::BaseColor
140     Возвращает BaseColor
141   Ветка ERenderCaptureType::WorldNormal
142     Возвращает WorldNormal
143   Ветка ERenderCaptureType::Roughness
144     Возвращает Roughness
145   Ветка ERenderCaptureType::Metallic
146     Возвращает Metallic
147   Ветка ERenderCaptureType::Specular
148     Возвращает Specular
149   Ветка ERenderCaptureType::Emissive
150     Возвращает Emissive
151   Ветка ERenderCaptureType::CombinedMRS
152     Возвращает CombinedMRS
153   Ветка ERenderCaptureType::Opacity
154     Возвращает Opacity
155   Ветка ERenderCaptureType::SubsurfaceColor
156     Возвращает SubsurfaceColor
157   Ветка ERenderCaptureType::DeviceDepth
158     Возвращает DeviceDepth
159   Ветка default
160     Вызывает ensure(false)
162 Возвращает BaseColor
```

<a id="sym-674537"></a>

## UE::Geometry::TRenderCaptureTypeData::operator []

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 166 · function

```
const T & UE::Geometry::TRenderCaptureTypeData::operator [](ERenderCaptureType CaptureType) const
```

Границы Ctags с фрагментами · строки 166–169

```
168 Возвращает const_cast<TRenderCaptureTypeData<T>*>(this)->operator[](CaptureType)
```

<a id="sym-674538"></a>

## UE::Geometry::FRenderCaptureCoordinateConverter2D::DeviceToUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 182 · function

```
FVector2d UE::Geometry::FRenderCaptureCoordinateConverter2D::DeviceToUV(FVector2d NDC)
```

AST · строки 182–187

```
184 Объявляет — FVector2d UV = NDC / 2. + FVector2d(.5, .5);
185 Записывает в UV.Y значение 1. - UV.Y
186 Возвращает UV
```

<a id="sym-674539"></a>

## UE::Geometry::FRenderCaptureCoordinateConverter2D::PixelToDevice

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 190 · function

```
FVector2d UE::Geometry::FRenderCaptureCoordinateConverter2D::PixelToDevice(FVector2i Pixel,int32 Width,int32 Height)
```

AST · строки 190–199

```
192 Объявляет — FVector2d NDC;
193 Записывает в NDC.X значение ((double)Pixel.X + .5) / Width
194 Записывает в NDC.Y значение ((double)Pixel.Y + .5) / Height
195 Записывает в NDC.X значение 2. * NDC.X - 1.
196 Записывает в NDC.Y значение 2. * NDC.Y - 1.
197 Обновляет NDC.Y операцией *= с -1
198 Возвращает NDC
```

<a id="sym-674540"></a>

## UE::Geometry::GetRenderCaptureViewMatrices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 211 · prototype

```
FViewMatrices UE::Geometry::GetRenderCaptureViewMatrices(const FFrame3d & ViewFrame,double HorzFOVDegrees,double NearPlaneDist,FImageDimensions ViewRect)
```

[Разбор связанной реализации](symbols-0673.md#sym-672548)

Комментарий исходника

```
Returns the view matrices corresponding to the given render capture cameara parameters
Useful to get the needed information to unproject the DeviceDepth render capture e.g., using the following

  FViewMatrices ViewMatrices = GetRenderCaptureViewMatrices(...);
  FVector2d DeviceXY = FRenderCaptureCoordinateConverter2D::PixelToDevice(...);
  FVector4d WorldPoint = ViewMatrices.GetInvViewProjectionMatrix().TransformPosition(FVector3d(DeviceXY, DeviceZ));
  WorldPoint /= WorldPoint.W;
```

<a id="sym-674541"></a>

## UE::Geometry::FWorldRenderCapture::FWorldRenderCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 223 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Geometry::FWorldRenderCapture::FWorldRenderCapture()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674542"></a>

## UE::Geometry::FWorldRenderCapture::FWorldRenderCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 224 · prototype

```
UE::Geometry::FWorldRenderCapture::FWorldRenderCapture(const FWorldRenderCapture &)
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674543"></a>

## UE::Geometry::FWorldRenderCapture::FWorldRenderCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 225 · prototype

```
UE::Geometry::FWorldRenderCapture::FWorldRenderCapture(FWorldRenderCapture &&)
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674544"></a>

## UE::Geometry::FWorldRenderCapture::operator =

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 226 · prototype

```
FWorldRenderCapture & UE::Geometry::FWorldRenderCapture::operator =(const FWorldRenderCapture &)
```

Явное объявление · строки 226–226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-674545"></a>

## UE::Geometry::FWorldRenderCapture::operator =

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 227 · prototype

```
FWorldRenderCapture & UE::Geometry::FWorldRenderCapture::operator =(FWorldRenderCapture &&)
```

Явное объявление · строки 227–227

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-674546"></a>

## UE::Geometry::FWorldRenderCapture::~FWorldRenderCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 230 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::Geometry::FWorldRenderCapture::~FWorldRenderCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-674547"></a>

## UE::Geometry::FWorldRenderCapture::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 233 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::Shutdown()
```

Комментарий исходника

```
Explicitly release any allocated textures or other data structres
```

<a id="sym-674548"></a>

## UE::Geometry::FWorldRenderCapture::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 236 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0673.md#sym-672516)

Комментарий исходника

```
Set the target World
```

<a id="sym-674549"></a>

## UE::Geometry::FWorldRenderCapture::SetVisibleActors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 241 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::SetVisibleActors(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0673.md#sym-672517)

Комментарий исходника

```
Set the set of Actors in the target World that should be included in the Rendering.
```

<a id="sym-674550"></a>

## UE::Geometry::FWorldRenderCapture::SetVisibleComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 246 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::SetVisibleComponents(const TArray<UActorComponent * > & Components)
```

[Разбор связанной реализации](symbols-0673.md#sym-672518)

Комментарий исходника

```
Set the set of Components in the target World that should be included in the Rendering.
```

<a id="sym-674551"></a>

## UE::Geometry::FWorldRenderCapture::SetVisibleActorsAndComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 251 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::SetVisibleActorsAndComponents(const TArray<AActor * > & VisibleActors,const TArray<UActorComponent * > & VisibleComponents)
```

[Разбор связанной реализации](symbols-0673.md#sym-672520)

Комментарий исходника

```
Set the set of Actors and Components in the target World that should be included in the Rendering.
```

<a id="sym-674552"></a>

## UE::Geometry::FWorldRenderCapture::GetVisibleActorBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 254 · function

```
FBoxSphereBounds UE::Geometry::FWorldRenderCapture::GetVisibleActorBounds() const
```

AST · строки 254–254

```
254 Возвращает VisibleBounds
```

<a id="sym-674553"></a>

## UE::Geometry::FWorldRenderCapture::ComputeContainingRenderSphere

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 261 · prototype

```
UE_API FSphere UE::Geometry::FWorldRenderCapture::ComputeContainingRenderSphere(float HorzFOVDegrees,float SafetyBoundsScale=1.25f) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672524)

Комментарий исходника

```
Compute a sphere where, if the camera is on the sphere pointed at the center, then the Visible Actors
will be fully visible (ie a square capture will not have any clipping), for the given Field of View.
SafetyBoundsScale multiplier is applied to the bounding box.
```

<a id="sym-674554"></a>

## UE::Geometry::FWorldRenderCapture::SetDimensions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 264 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::SetDimensions(const FImageDimensions & Dimensions)
```

[Разбор связанной реализации](symbols-0673.md#sym-672523)

Комментарий исходника

```
Set desired pixel dimensions of the rendered target image
```

<a id="sym-674555"></a>

## UE::Geometry::FWorldRenderCapture::GetDimensions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 267 · function

```
const FImageDimensions & UE::Geometry::FWorldRenderCapture::GetDimensions() const
```

Границы Ctags · строки 267–267

```
267 Возвращает Dimensions
```

<a id="sym-674556"></a>

## UE::Geometry::FWorldRenderCapture::GetLastCaptureViewMatrices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 274 · function

```
const FViewMatrices & UE::Geometry::FWorldRenderCapture::GetLastCaptureViewMatrices() const
```

Границы Ctags с фрагментами · строки 274–279

```
276 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return LastCaptureViewMatrices;
278 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-674557"></a>

## UE::Geometry::FWorldRenderCapture::CaptureFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 287 · prototype

```
UE_API bool UE::Geometry::FWorldRenderCapture::CaptureFromPosition(ERenderCaptureType CaptureType,const FFrame3d & ViewFrame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config={})
```

[Разбор связанной реализации](symbols-0673.md#sym-672545)

Комментарий исходника

```
Capture the desired buffer type CaptureType with the given view/camera parameters. The returned image
data is interpreted according to the comment in FRenderCaptureCoordinateConverter2D
@param ResultImageOut output image of size GetDimensions() is stored here.
@return true if capture could be rendered successfully
```

<a id="sym-674558"></a>

## UE::Geometry::FWorldRenderCapture::SetEnableWriteDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 300 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::SetEnableWriteDebugImage(bool bEnable,int32 ImageCounter=-1,FString FolderName=FString ())
```

[Разбор связанной реализации](symbols-0673.md#sym-672546)

Комментарий исходника

```
Enable debug image write. The captured image will be written to <Project>/Intermediate/<FolderName>/<CaptureType>_<ImageCounter>.bmp
If FolderName is not specified, "WorldRenderCapture" is used by default.
If an ImageCounter is not specified, an internal static counter is used that increments on every write
```

<a id="sym-674559"></a>

## UE::Geometry::FWorldRenderCapture::AddReferencedObjects

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 303 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0673.md#sym-672549)

Комментарий исходника

```
~Begin FGCObject Interface
```

<a id="sym-674560"></a>

## UE::Geometry::FWorldRenderCapture::GetReferencerName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 304 · prototype

```
UE_API FString UE::Geometry::FWorldRenderCapture::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672550)

<a id="sym-674561"></a>

## UE::Geometry::FWorldRenderCapture::GetRenderTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 320 · prototype

```
UE_API UTextureRenderTarget2D * UE::Geometry::FWorldRenderCapture::GetRenderTexture()
```

[Разбор связанной реализации](symbols-0673.md#sym-672525)

<a id="sym-674562"></a>

## UE::Geometry::FWorldRenderCapture::GetDepthRenderTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 321 · prototype

```
UE_API UTextureRenderTarget2D * UE::Geometry::FWorldRenderCapture::GetDepthRenderTexture()
```

[Разбор связанной реализации](symbols-0673.md#sym-672526)

<a id="sym-674563"></a>

## UE::Geometry::FWorldRenderCapture::CaptureMRSFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 331 · prototype

```
UE_API bool UE::Geometry::FWorldRenderCapture::CaptureMRSFromPosition(const FFrame3d & Frame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config={})
```

[Разбор связанной реализации](symbols-0673.md#sym-672541)

Комментарий исходника

```
Combined Metallic/Roughness/Specular uses a custom postprocess material
```

<a id="sym-674564"></a>

## UE::Geometry::FWorldRenderCapture::CaptureDeviceDepthFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 339 · prototype

```
UE_API bool UE::Geometry::FWorldRenderCapture::CaptureDeviceDepthFromPosition(const FFrame3d & Frame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config={})
```

[Разбор связанной реализации](symbols-0673.md#sym-672542)

Комментарий исходника

```
Depth is a special case and uses different code than capture of color/property channels
```

<a id="sym-674565"></a>

## UE::Geometry::FWorldRenderCapture::CaptureBufferVisualizationFromPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 353 · prototype

```
UE_API bool UE::Geometry::FWorldRenderCapture::CaptureBufferVisualizationFromPosition(const FName & VisualizationMode,const FFrame3d & Frame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config={})
```

[Разбор связанной реализации](symbols-0673.md#sym-672544)

Комментарий исходника

```
The following values for VisualizationMode are supported:
  BaseColor, Metallic, Roughness, Specular, WorldNormal, Opacity, SubsurfaceColor, PreTonemapHDRColor

Its not clear where the valid VisualizationMode FNames are defined, it may be in the [Engine.BufferVisualizationMaterials] section of
Config/BaseEngine.ini, which is read by FBufferVisualizationData::Initialize() and called when the engine initializes in UEngine::Init()
```

<a id="sym-674566"></a>

## UE::Geometry::FWorldRenderCapture::CaptureUsingPostProcessMaterialPipe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 365 · prototype

```
UE_API bool UE::Geometry::FWorldRenderCapture::CaptureUsingPostProcessMaterialPipe(UMaterialInterface * PostProcessMaterial,const FFrame3d & Frame,double HorzFOVDegrees,double NearPlaneDist,FImageAdapter & ResultImageOut,const FRenderCaptureConfig & Config,bool bEnableLighting,const TCHAR * DebugImageName)
```

[Разбор связанной реализации](symbols-0673.md#sym-672539)

Комментарий исходника

```
Renders the given PostProcessMaterial and captures its output using BufferVisualizationPipes, which grabs the material output before
any gamma correction is applied
```

<a id="sym-674567"></a>

## UE::Geometry::FWorldRenderCapture::WriteDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 378 · prototype

```
UE_API void UE::Geometry::FWorldRenderCapture::WriteDebugImage(const FImageAdapter & ResultImageOut,const FString & ImageTypeName)
```

[Разбор связанной реализации](symbols-0673.md#sym-672547)

<a id="sym-674568"></a>

## UE::Geometry::FWorldRenderCapture::RestoreComponentsMaxDrawDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Scene/WorldRenderCapture.h, строка 381 · prototype

```
void UE::Geometry::FWorldRenderCapture::RestoreComponentsMaxDrawDistance()
```

[Разбор связанной реализации](symbols-0673.md#sym-672519)

<a id="sym-674569"></a>

## FBoundaryEdgeSpanSelector::FBoundaryEdgeSpanSelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundaryEdgeSpanSelector.h, строка 25 · prototype

```
UE_API FBoundaryEdgeSpanSelector::FBoundaryEdgeSpanSelector(const UE::Geometry::FDynamicMesh3 * Mesh,const UE::Geometry::FMeshBoundaryLoops * BoundaryLoops)
```

Комментарий исходника

```
Initialize the selector with the given Mesh and Topology.
This does not create the internal data structures, this happens lazily on GetGeometrySet()
```

<a id="sym-674570"></a>

## FBoundaryEdgeSpanSelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundaryEdgeSpanSelector.h, строка 27 · prototype

```
UE_API void FBoundaryEdgeSpanSelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle=ECornerDrawStyle::Point)
```

[Разбор связанной реализации](symbols-0673.md#sym-672587)

<a id="sym-674571"></a>

## UBoundarySelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelectionMechanic.h, строка 27 · prototype

```
UE_API void UBoundarySelectionMechanic::Initialize(const FDynamicMesh3 * MeshIn,FTransform3d TargetTransformIn,UWorld * WorldIn,const UE::Geometry::FMeshBoundaryLoops * BoundaryLoopsIn,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFuncIn,EBoundarySelectionType SelectionType=EBoundarySelectionType::Loops)
```

[Разбор связанной реализации](symbols-0673.md#sym-672588)

<a id="sym-674572"></a>

## UBoundarySelectionMechanic::UpdateHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelectionMechanic.h, строка 35 · prototype

```
UE_API bool UBoundarySelectionMechanic::UpdateHighlight(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0673.md#sym-672589)

<a id="sym-674573"></a>

## UBoundarySelectionMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelectionMechanic.h, строка 37 · prototype

```
UE_API bool UBoundarySelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672590)

<a id="sym-674574"></a>

## FBoundaryTopologyProvider::FBoundaryTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 17 · function

```
FBoundaryTopologyProvider::FBoundaryTopologyProvider(const FMeshBoundaryLoops * BoundaryLoops)
```

AST · строки 17–19

```
17 Инициализирует — : BoundaryLoops(BoundaryLoops)
19 Пустое тело функции.
```

<a id="sym-674575"></a>

## FBoundaryTopologyProvider::~FBoundaryTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 21 · prototype

```
FBoundaryTopologyProvider::~FBoundaryTopologyProvider()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674576"></a>

## FBoundaryTopologyProvider::GetNumEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 23 · function

```
int FBoundaryTopologyProvider::GetNumEdges() const
```

Возвращает результат BoundaryLoops->Loops.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает BoundaryLoops->Loops.Num()
```

<a id="sym-674577"></a>

## FBoundaryTopologyProvider::GetEdgePolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 28 · function

```
void FBoundaryTopologyProvider::GetEdgePolyline(int EdgeID,FPolyline3d & OutPolyline) const
```

AST · строки 28–36

```
30 Вызывает OutPolyline.Clear()
31 Объявляет — const TArray<int>& Vertices = BoundaryLoops->Loops[EdgeID].Vertices;
32 Цикл — for (int i = 0; i < Vertices.Num(); ++i)
34   Вызывает OutPolyline.AppendVertex(BoundaryLoops->Mesh->GetVertex(Vertices[i]))
```

<a id="sym-674578"></a>

## FBoundaryTopologyProvider::FindGroupEdgeID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 38 · function

```
int FBoundaryTopologyProvider::FindGroupEdgeID(int MeshEdgeID) const
```

Возвращает результат BoundaryLoops->FindLoopContainingEdge с аргументами MeshEdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает BoundaryLoops->FindLoopContainingEdge(MeshEdgeID)
```

<a id="sym-674579"></a>

## FBoundaryTopologyProvider::GetGroupEdgeEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 43 · function

```
const TArray<int> & FBoundaryTopologyProvider::GetGroupEdgeEdges(int GroupEdgeID) const
```

Границы Ctags · строки 43–46

```
45 Возвращает BoundaryLoops->Loops[GroupEdgeID].Edges
```

<a id="sym-674580"></a>

## FBoundaryTopologyProvider::GetGroupEdgeVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 48 · function

```
const TArray<int> & FBoundaryTopologyProvider::GetGroupEdgeVertices(int GroupEdgeID) const
```

Границы Ctags · строки 48–51

```
50 Возвращает BoundaryLoops->Loops[GroupEdgeID].Vertices
```

<a id="sym-674581"></a>

## FBoundaryTopologyProvider::ForGroupSetEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 53 · function

```
void FBoundaryTopologyProvider::ForGroupSetEdges(const TSet<int32> & GroupIDs,const TFunction<void (int EdgeID)> & EdgeFunc) const
```

AST · строки 53–67

```
56 Вызывает check(GroupIDs.Num() < 2)
57 Перебор — for (int32 GroupID : GroupIDs)
59   Перебор — for (const FEdgeLoop& Loop : BoundaryLoops->Loops)
61     Перебор — for (const int32 EdgeID : Loop.Edges)
63       Вызывает EdgeFunc(EdgeID)
```

<a id="sym-674582"></a>

## FBoundaryTopologyProvider::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 69 · prototype

```
FAxisAlignedBox3d FBoundaryTopologyProvider::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672595)

<a id="sym-674583"></a>

## FBoundaryTopologyProvider::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 70 · prototype

```
FFrame3d FBoundaryTopologyProvider::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672594)

<a id="sym-674584"></a>

## FBoundaryTopologyProvider::GetNumCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 78 · function

```
int FBoundaryTopologyProvider::GetNumCorners() const
```

AST · строки 78–81

```
80 Возвращает 0
```

<a id="sym-674585"></a>

## FBoundaryTopologyProvider::GetCornerVertexID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 83 · function

```
int FBoundaryTopologyProvider::GetCornerVertexID(int CornerID) const
```

AST · строки 83–86

```
85 Возвращает IndexConstants::InvalidID
```

<a id="sym-674586"></a>

## FBoundaryTopologyProvider::GetNumGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 88 · function

```
int FBoundaryTopologyProvider::GetNumGroups() const
```

AST · строки 88–91

```
90 Возвращает 1
```

<a id="sym-674587"></a>

## FBoundaryTopologyProvider::GetGroupIDAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 93 · function

```
int FBoundaryTopologyProvider::GetGroupIDAt(int GroupIndex) const
```

AST · строки 93–96

```
95 Возвращает 0
```

<a id="sym-674588"></a>

## FBoundaryTopologyProvider::GetGroupIDForTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 98 · function

```
int FBoundaryTopologyProvider::GetGroupIDForTriangle(int TriangleID) const
```

AST · строки 98–101

```
100 Возвращает 0
```

<a id="sym-674589"></a>

## FBoundaryTopologyProvider::GetLoopTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 105 · prototype

```
bool FBoundaryTopologyProvider::GetLoopTangent(int LoopID,FVector3d & TangentOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672591)

<a id="sym-674590"></a>

## FBoundaryTopologyProvider::GetLoopMidpoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 106 · prototype

```
FVector3d FBoundaryTopologyProvider::GetLoopMidpoint(int32 LoopID,double * ArcLengthOut=nullptr,TArray<double> * PerVertexLengthsOut=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672593)

<a id="sym-674591"></a>

## FBoundaryTopologyProvider::GetLoopArcLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 107 · prototype

```
double FBoundaryTopologyProvider::GetLoopArcLength(int32 LoopID,TArray<double> * PerVertexLengthsOut=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672592)

<a id="sym-674592"></a>

## FBoundarySelector::FBoundarySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 125 · prototype

```
UE_API FBoundarySelector::FBoundarySelector(const FDynamicMesh3 * Mesh,const FMeshBoundaryLoops * BoundaryLoops)
```

[Разбор связанной реализации](symbols-0673.md#sym-672596)

Комментарий исходника

```
Initialize the selector with the given Mesh and Topology.
This does not create the internal data structures, this happens lazily on GetGeometrySet()
```

<a id="sym-674593"></a>

## FBoundarySelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/BoundarySelector.h, строка 127 · prototype

```
UE_API void FBoundarySelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle=ECornerDrawStyle::Point)
```

[Разбор связанной реализации](symbols-0673.md#sym-672597)

<a id="sym-674594"></a>

## FDynamicMeshPolygroupTransformer::BeginTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshPolygroupTransformer.h, строка 22 · prototype

```
UE_API void FDynamicMeshPolygroupTransformer::BeginTransform(const UE::Geometry::FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672598)

<a id="sym-674595"></a>

## FDynamicMeshPolygroupTransformer::UpdateTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshPolygroupTransformer.h, строка 23 · prototype

```
UE_API void FDynamicMeshPolygroupTransformer::UpdateTransform(TFunctionRef<FVector3d (int32 VertexID,double Weight,const FVector3d & InitialPosition,const FTransform & WorldTransform)> PositionTransformFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672606)

<a id="sym-674596"></a>

## FDynamicMeshPolygroupTransformer::EndTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshPolygroupTransformer.h, строка 24 · prototype

```
UE_API void FDynamicMeshPolygroupTransformer::EndTransform(IToolsContextTransactionsAPI * TransactionsAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672609)

<a id="sym-674597"></a>

## FDynamicMeshPolygroupTransformer::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshPolygroupTransformer.h, строка 26 · prototype

```
UE_API void FDynamicMeshPolygroupTransformer::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672611)

<a id="sym-674598"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 21 · prototype

```
PREDECLARE_GEOMETRY(class FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-674599"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 22 · prototype

```
PREDECLARE_GEOMETRY(class FColliderMesh)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-674600"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 23 · prototype

```
PREDECLARE_GEOMETRY(class FSegmentTree3)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-674601"></a>

## FBaseDynamicMeshSelector::~FBaseDynamicMeshSelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 34 · prototype

```
UE_API FBaseDynamicMeshSelector::~FBaseDynamicMeshSelector()
```

[Разбор связанной реализации](symbols-0673.md#sym-672612)

<a id="sym-674602"></a>

## FBaseDynamicMeshSelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 42 · prototype

```
UE_API void FBaseDynamicMeshSelector::Initialize(FGeometryIdentifier SourceGeometryIdentifier,UDynamicMesh * TargetMesh,TUniqueFunction<UE::Geometry::FTransformSRT3d ()> GetWorldTransformFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672613)

Комментарий исходника

```
Initialize the FBaseDynamicMeshSelector for a given source/target UDynamicMesh.
@param SourceGeometryIdentifier identifier for the object that the TargetMesh came from (eg DynamicMeshComponent or other UDynamicMesh source)
@param TargetMesh the target UDynamicMesh
@param GetWorldTransformFunc function that provides the Local to World Transform
```

<a id="sym-674603"></a>

## FBaseDynamicMeshSelector::GetSourceGeometryIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 50 · function

```
FGeometryIdentifier FBaseDynamicMeshSelector::GetSourceGeometryIdentifier() const
```

AST · строки 50–53

```
52 Возвращает SourceGeometryIdentifier
```

<a id="sym-674604"></a>

## FBaseDynamicMeshSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 59 · prototype

```
UE_API void FBaseDynamicMeshSelector::Shutdown()
```

[Разбор связанной реализации](symbols-0673.md#sym-672618)

<a id="sym-674605"></a>

## FBaseDynamicMeshSelector::SupportsSleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 60 · prototype

```
UE_API bool FBaseDynamicMeshSelector::SupportsSleep() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672617)

<a id="sym-674606"></a>

## FBaseDynamicMeshSelector::Sleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 61 · prototype

```
UE_API bool FBaseDynamicMeshSelector::Sleep()
```

[Разбор связанной реализации](symbols-0673.md#sym-672619)

<a id="sym-674607"></a>

## FBaseDynamicMeshSelector::Restore

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 62 · prototype

```
UE_API bool FBaseDynamicMeshSelector::Restore()
```

[Разбор связанной реализации](symbols-0673.md#sym-672620)

<a id="sym-674608"></a>

## FBaseDynamicMeshSelector::GetIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 65 · function

```
FGeometryIdentifier FBaseDynamicMeshSelector::GetIdentifier() const
```

AST · строки 65–72

```
67 Объявляет — FGeometryIdentifier Identifier;
68 Записывает в Identifier.TargetType значение FGeometryIdentifier::ETargetType::MeshContainer
69 Записывает в Identifier.ObjectType значение FGeometryIdentifier::EObjectType::DynamicMesh
70 Записывает в Identifier.TargetObject значение TargetMesh
71 Возвращает Identifier
```

<a id="sym-674609"></a>

## FBaseDynamicMeshSelector::InitializeSelectionFromPredicate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 74 · prototype

```
UE_API void FBaseDynamicMeshSelector::InitializeSelectionFromPredicate(FGeometrySelection & SelectionInOut,TFunctionRef<bool (UE::Geometry::FGeoSelectionID)> SelectionIDPredicate,EInitializeSelectionMode InitializeMode=EInitializeSelectionMode::All,const FGeometrySelection * ReferenceSelection=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672621)

<a id="sym-674610"></a>

## FBaseDynamicMeshSelector::UpdateSelectionFromSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 82 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateSelectionFromSelection(const FGeometrySelection & FromSelection,bool bAllowConversion,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,UE::Geometry::FGeometrySelectionDelta * SelectionDelta=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-674611"></a>

## FBaseDynamicMeshSelector::RayHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 90 · prototype

```
UE_API bool FBaseDynamicMeshSelector::RayHitTest(const FWorldRayQueryInfo & RayInfo,UE::Geometry::FGeometrySelectionHitQueryConfig QueryConfig,FInputRayHit & HitResultOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-674612"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 96 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateSelectionViaRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672629)

<a id="sym-674613"></a>

## FBaseDynamicMeshSelector::GetSelectionPreviewForRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 102 · prototype

```
UE_API void FBaseDynamicMeshSelector::GetSelectionPreviewForRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & PreviewEditor)
```

[Разбор связанной реализации](symbols-0673.md#sym-672639)

<a id="sym-674614"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 108 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateSelectionViaShape(const FWorldShapeQueryInfo & ShapeInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672640)

<a id="sym-674615"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 117 · prototype

```
FBaseDynamicMeshSelector::UpdateSoftSelection(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-674616"></a>

## FBaseDynamicMeshSelector::ConvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 120 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_API bool FBaseDynamicMeshSelector::ConvertSelection(const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut,const UE::Geometry::EEnumerateSelectionConversionParams ConversionParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-674617"></a>

## FBaseDynamicMeshSelector::GetLocalToWorldTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 122 · function

```
FTransform FBaseDynamicMeshSelector::GetLocalToWorldTransform() const
```

AST · строки 122–125

```
124 Возвращает (FTransform)GetWorldTransformFunc()
```

<a id="sym-674618"></a>

## FBaseDynamicMeshSelector::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 127 · prototype

```
UE_API void FBaseDynamicMeshSelector::GetSelectionFrame(const FGeometrySelection & Selection,UE::Geometry::FFrame3d & SelectionFrame,bool bTransformToWorld)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 889](symbols-0673.md#sym-672663)

<a id="sym-674619"></a>

## FBaseDynamicMeshSelector::GetTargetFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 128 · prototype

```
UE_API void FBaseDynamicMeshSelector::GetTargetFrame(const FGeometrySelection & Selection,UE::Geometry::FFrame3d & SelectionFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-674620"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 129 · prototype

```
UE_API void FBaseDynamicMeshSelector::AccumulateSelectionBounds(const FGeometrySelection & Selection,FGeometrySelectionBounds & BoundsInOut,bool bTransformToWorld)
```

[Разбор связанной реализации](symbols-0673.md#sym-672664)

<a id="sym-674621"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 133 · prototype

```
UE_API void FBaseDynamicMeshSelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & Elements,bool bTransformToWorld,bool bIsForPreview)
```

[Разбор связанной реализации](symbols-0673.md#sym-672669)

<a id="sym-674622"></a>

## FBaseDynamicMeshSelector::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 136 · prototype

```
UE_API void FBaseDynamicMeshSelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & Elements,bool bTransformToWorld,UE::Geometry::EEnumerateSelectionMapping Flags=UE::Geometry::EEnumerateSelectionMapping::Default)
```

Комментарий исходника

```
Prefer AccumulateSelectionElements with Flags parameter.
```

<a id="sym-674623"></a>

## FBaseDynamicMeshSelector::AccumulateElementsFromPredicate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 138 · prototype

```
UE_API void FBaseDynamicMeshSelector::AccumulateElementsFromPredicate(FGeometrySelectionElements & Elements,bool bTransformToWorld,bool bIsForPreview,bool bUseGroupTopology,TFunctionRef<bool (UE::Geometry::EGeometryElementType,UE::Geometry::FGeoSelectionID)> Predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-674624"></a>

## FBaseDynamicMeshSelector::UpdateAfterGeometryEdit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 159 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateAfterGeometryEdit(IToolsContextTransactionsAPI * TransactionsAPI,bool bInTransaction,TUniquePtr<UE::Geometry::FDynamicMeshChange> DynamicMeshChange,FText GeometryEditTransactionString)
```

Комментарий исходника

```
UpdateAfterGeometryEdit should be called after editing the UDynamicMesh owned by the Selector (TargetMesh). 
This may be an external DynamicMesh in the case of a DynamicMeshComponent, or a temporary UDynamicMesh in
the case of (eg) the StaticMeshSelector and VolumeSelector subclasses. In DynamicMeshSelector the MeshChange
can just be emitted as a transaction, this is the default behavior. However in StaticMeshSelector, the StaticMesh 
needs to be synchronized with the UDynamicMesh modification in the same transaction. And potentially the MeshChange 
does not need to be emitted at all in that case. 

This is a bit ugly and might be possible to do more cleanly by having the StaticMeshSelector listen to the 
UDynamicMesh for changes. However currently we do not have the granularity to have it /only/ listen for 
external mesh edit changes, and not all changes (and since the UDynamicMesh changes in response to  
StaticMesh changes, eg on undo or external edits, it creates a cycle).
```

<a id="sym-674625"></a>

## FBaseDynamicMeshSelector::GetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 169 · function

```
UDynamicMesh * FBaseDynamicMeshSelector::GetDynamicMesh() const
```

Возвращает результат TargetMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает TargetMesh.Get()
```

<a id="sym-674626"></a>

## FBaseDynamicMeshSelector::GetGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 170 · prototype

```
UE_API const UE::Geometry::FGroupTopology * FBaseDynamicMeshSelector::GetGroupTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-674627"></a>

## FBaseDynamicMeshSelector::RegisterMeshChangedHandler

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 180 · prototype

```
UE_API void FBaseDynamicMeshSelector::RegisterMeshChangedHandler()
```

[Разбор связанной реализации](symbols-0673.md#sym-672614)

<a id="sym-674628"></a>

## FBaseDynamicMeshSelector::InvalidateOnMeshChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 181 · prototype

```
UE_API void FBaseDynamicMeshSelector::InvalidateOnMeshChange(FDynamicMeshChangeInfo ChangeInfo)
```

[Разбор связанной реализации](symbols-0673.md#sym-672616)

<a id="sym-674629"></a>

## FBaseDynamicMeshSelector::UpdateColliderMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 187 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateColliderMesh()
```

[Разбор связанной реализации](symbols-0673.md#sym-672675)

<a id="sym-674630"></a>

## FBaseDynamicMeshSelector::GetColliderMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 188 · prototype

```
UE_API const UE::Geometry::FColliderMesh * FBaseDynamicMeshSelector::GetColliderMesh()
```

Реализация для этой записи пока не установлена.

<a id="sym-674631"></a>

## FBaseDynamicMeshSelector::UpdateGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 194 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateGroupTopology()
```

[Разбор связанной реализации](symbols-0673.md#sym-672678)

<a id="sym-674632"></a>

## FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 201 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateGroupEdgeSegmentTree()
```

[Разбор связанной реализации](symbols-0673.md#sym-672680)

<a id="sym-674633"></a>

## FBaseDynamicMeshSelector::GetGroupEdgeSpatial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 202 · prototype

```
UE_API const UE::Geometry::FSegmentTree3 * FBaseDynamicMeshSelector::GetGroupEdgeSpatial()
```

Реализация для этой записи пока не установлена.

<a id="sym-674634"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Surface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 217 · prototype

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Surface(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 632](symbols-0673.md#sym-672647)

<a id="sym-674635"></a>

## FBaseDynamicMeshSelector::UpdateSoftSelection_Volume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 219 · prototype

```
FBaseDynamicMeshSelector::UpdateSoftSelection_Volume(FGeometrySelection & Selection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 628](symbols-0673.md#sym-672647)

<a id="sym-674636"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 227 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_GroupEdges(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672634)

<a id="sym-674637"></a>

## FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 233 · prototype

```
UE_API void FBaseDynamicMeshSelector::UpdateSelectionViaRaycast_MeshTopology(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672630)

<a id="sym-674638"></a>

## FDynamicMeshSelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 250 · prototype

```
UE_API IGeometrySelectionTransformer * FDynamicMeshSelector::InitializeTransformation(const FGeometrySelection & Selection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672687)

<a id="sym-674639"></a>

## FDynamicMeshSelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 251 · prototype

```
UE_API void FDynamicMeshSelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

[Разбор связанной реализации](symbols-0673.md#sym-672688)

<a id="sym-674640"></a>

## FDynamicMeshComponentSelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 269 · prototype

```
UE_API bool FDynamicMeshComponentSelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672684)

<a id="sym-674641"></a>

## FDynamicMeshComponentSelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 271 · prototype

```
UE_API TUniquePtr<IGeometrySelector> FDynamicMeshComponentSelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672685)

<a id="sym-674642"></a>

## FBasicDynamicMeshSelectionTransformer::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 283 · prototype

```
UE_API void FBasicDynamicMeshSelectionTransformer::Initialize(FBaseDynamicMeshSelector * Selector)
```

[Разбор связанной реализации](symbols-0673.md#sym-672689)

<a id="sym-674643"></a>

## FBasicDynamicMeshSelectionTransformer::GetSelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 285 · function

```
IGeometrySelector * FBasicDynamicMeshSelectionTransformer::GetSelector() const
```

AST · строки 285–288

```
287 Возвращает Selector
```

<a id="sym-674644"></a>

## FBasicDynamicMeshSelectionTransformer::BeginTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 290 · prototype

```
UE_API void FBasicDynamicMeshSelectionTransformer::BeginTransform(const UE::Geometry::FGeometrySelection & Selection)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 24](symbols-0673.md#sym-672598)

<a id="sym-674645"></a>

## FBasicDynamicMeshSelectionTransformer::UpdateTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 292 · prototype

```
UE_API void FBasicDynamicMeshSelectionTransformer::UpdateTransform(TFunctionRef<FVector3d (int32 VertexID,double Weight,const FVector3d & InitialPosition,const FTransform & WorldTransform)> PositionTransformFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672697)

<a id="sym-674646"></a>

## FBasicDynamicMeshSelectionTransformer::UpdatePendingVertexChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 293 · prototype

```
UE_API void FBasicDynamicMeshSelectionTransformer::UpdatePendingVertexChange(bool bFinal)
```

[Разбор связанной реализации](symbols-0673.md#sym-672699)

<a id="sym-674647"></a>

## FBasicDynamicMeshSelectionTransformer::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 298 · prototype

```
UE_API void FBasicDynamicMeshSelectionTransformer::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672702)

<a id="sym-674648"></a>

## FBasicDynamicMeshSelectionTransformer::EndTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/DynamicMeshSelector.h, строка 300 · prototype

```
UE_API void FBasicDynamicMeshSelectionTransformer::EndTransform(IToolsContextTransactionsAPI * TransactionsAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672701)

<a id="sym-674649"></a>

## IGeometrySelectionChange::~IGeometrySelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 27 · prototype

```
IGeometrySelectionChange::~IGeometrySelectionChange()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674650"></a>

## IGeometrySelectionChange::GetIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 29 · prototype

```
FGeometryIdentifier IGeometrySelectionChange::GetIdentifier() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674651"></a>

## IGeometrySelectionChange::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 31 · prototype

```
void IGeometrySelectionChange::ApplyChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & ApplyDelta)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674652"></a>

## IGeometrySelectionChange::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 32 · prototype

```
void IGeometrySelectionChange::RevertChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & RevertDelta)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674653"></a>

## FGeometrySelectionDeltaChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 46 · prototype

```
UE_API void FGeometrySelectionDeltaChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672704)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-674654"></a>

## FGeometrySelectionDeltaChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 49 · prototype

```
UE_API void FGeometrySelectionDeltaChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672705)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-674655"></a>

## FGeometrySelectionDeltaChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 52 · prototype

```
UE_API FString FGeometrySelectionDeltaChange::ToString() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672706)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-674656"></a>

## FGeometrySelectionDeltaChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 55 · prototype

```
UE_API bool FGeometrySelectionDeltaChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672707)

Комментарий исходника

```
Change has expired if the SelectionManager no longer exists
```

<a id="sym-674657"></a>

## FGeometrySelectionDeltaChange::GetIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 57 · function

```
FGeometryIdentifier FGeometrySelectionDeltaChange::GetIdentifier() const
```

AST · строки 57–57

```
57 Возвращает Identifier
```

<a id="sym-674658"></a>

## FGeometrySelectionDeltaChange::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 58 · prototype

```
UE_API void FGeometrySelectionDeltaChange::ApplyChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & ApplyDelta)
```

[Разбор связанной реализации](symbols-0673.md#sym-672708)

<a id="sym-674659"></a>

## FGeometrySelectionDeltaChange::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 59 · prototype

```
UE_API void FGeometrySelectionDeltaChange::RevertChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & RevertDelta)
```

[Разбор связанной реализации](symbols-0673.md#sym-672709)

<a id="sym-674660"></a>

## FGeometrySelectionReplaceChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 76 · prototype

```
UE_API void FGeometrySelectionReplaceChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672710)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-674661"></a>

## FGeometrySelectionReplaceChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 79 · prototype

```
UE_API void FGeometrySelectionReplaceChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672711)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-674662"></a>

## FGeometrySelectionReplaceChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 82 · prototype

```
UE_API FString FGeometrySelectionReplaceChange::ToString() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672712)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-674663"></a>

## FGeometrySelectionReplaceChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 85 · prototype

```
UE_API bool FGeometrySelectionReplaceChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672713)

Комментарий исходника

```
Change has expired if the SelectionManager no longer exists
```

<a id="sym-674664"></a>

## FGeometrySelectionReplaceChange::GetIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 87 · function

```
FGeometryIdentifier FGeometrySelectionReplaceChange::GetIdentifier() const
```

AST · строки 87–87

```
87 Возвращает Identifier
```

<a id="sym-674665"></a>

## FGeometrySelectionReplaceChange::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 88 · prototype

```
UE_API void FGeometrySelectionReplaceChange::ApplyChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & ApplyDelta)
```

[Разбор связанной реализации](symbols-0673.md#sym-672714)

<a id="sym-674666"></a>

## FGeometrySelectionReplaceChange::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionChanges.h, строка 89 · prototype

```
UE_API void FGeometrySelectionReplaceChange::RevertChange(FGeometrySelectionEditor * Editor,FGeometrySelectionDelta & RevertDelta)
```

[Разбор связанной реализации](symbols-0673.md#sym-672715)

<a id="sym-674667"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 47 · prototype

```
ENUM_CLASS_FLAGS(EEnumerateRenderCachesDirtyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-674668"></a>

## UGeometrySelectionManager::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 100 · prototype

```
UE_API void UGeometrySelectionManager::Initialize(UInteractiveToolsContext * ToolsContextIn,IToolsContextTransactionsAPI * TransactionsAPIIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672716)

<a id="sym-674669"></a>

## UGeometrySelectionManager::RegisterSelectorFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 102 · prototype

```
UE_API void UGeometrySelectionManager::RegisterSelectorFactory(TUniquePtr<IGeometrySelectorFactory> Factory)
```

[Разбор связанной реализации](symbols-0673.md#sym-672717)

<a id="sym-674670"></a>

## UGeometrySelectionManager::UnregisterSelectorFactories

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 105 · prototype

```
UGeometrySelectionManager::UnregisterSelectorFactories()
```

Реализация для этой записи пока не установлена.

<a id="sym-674671"></a>

## UGeometrySelectionManager::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 107 · prototype

```
UE_API void UGeometrySelectionManager::Shutdown()
```

[Разбор связанной реализации](symbols-0673.md#sym-672719)

<a id="sym-674672"></a>

## UGeometrySelectionManager::HasBeenShutDown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 108 · prototype

```
UE_API bool UGeometrySelectionManager::HasBeenShutDown() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672720)

<a id="sym-674673"></a>

## UGeometrySelectionManager::GetToolsContext

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 110 · function

```
UInteractiveToolsContext * UGeometrySelectionManager::GetToolsContext() const
```

AST · строки 110–110

```
110 Возвращает ToolsContext
```

<a id="sym-674674"></a>

## UGeometrySelectionManager::GetTransactionsAPI

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 111 · function

```
IToolsContextTransactionsAPI * UGeometrySelectionManager::GetTransactionsAPI() const
```

AST · строки 111–111

```
111 Возвращает TransactionsAPI
```

<a id="sym-674675"></a>

## UGeometrySelectionManager::SetSelectionElementType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 127 · prototype

```
UE_API void UGeometrySelectionManager::SetSelectionElementType(EGeometryElementType ElementType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672726)

<a id="sym-674676"></a>

## UGeometrySelectionManager::GetSelectionElementType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 128 · function

```
EGeometryElementType UGeometrySelectionManager::GetSelectionElementType() const
```

AST · строки 128–128

```
128 Возвращает SelectionElementType
```

<a id="sym-674677"></a>

## UGeometrySelectionManager::SetMeshTopologyMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 130 · prototype

```
UE_API void UGeometrySelectionManager::SetMeshTopologyMode(EMeshTopologyMode SelectionMode)
```

[Разбор связанной реализации](symbols-0673.md#sym-672728)

<a id="sym-674678"></a>

## UGeometrySelectionManager::GetMeshTopologyMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 131 · function

```
EMeshTopologyMode UGeometrySelectionManager::GetMeshTopologyMode() const
```

AST · строки 131–131

```
131 Возвращает MeshTopologyMode
```

<a id="sym-674679"></a>

## UGeometrySelectionManager::GetSelectionTopologyType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 132 · prototype

```
UE_API EGeometryTopologyType UGeometrySelectionManager::GetSelectionTopologyType() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672732)

<a id="sym-674680"></a>

## UGeometrySelectionManager::SetMeshSelectionTypeAndMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 135 · prototype

```
UE_API void UGeometrySelectionManager::SetMeshSelectionTypeAndMode(EGeometryElementType NewElementType,EMeshTopologyMode NewSelectionMode,bool bConvertSelection)
```

Комментарий исходника

```
Switch the selection mode and type, optionally converting any existing selection to the new type and mode
```

<a id="sym-674681"></a>

## UGeometrySelectionManager::RemoveSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 141 · prototype

```
UE_API void UGeometrySelectionManager::RemoveSets(const TArrayView<FString> & SetIdentifiers) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672804)

Комментарий исходника

```
Removes Triangle, Line, and Point sets with the given SetIdentifier prefix
Full Identifier strings are in the format: SetIdentifier_Triangles, SetIdentifier_Lines, and SetIdentifier_Points
```

<a id="sym-674682"></a>

## UGeometrySelectionManager::HasActiveTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 153 · prototype

```
UE_API bool UGeometrySelectionManager::HasActiveTargets() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672749)

Комментарий исходника

```
@return true if there are any active selection targets
```

<a id="sym-674683"></a>

## UGeometrySelectionManager::ValidateSelectionState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 159 · prototype

```
UE_API bool UGeometrySelectionManager::ValidateSelectionState() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672750)

Комментарий исходника

```
Attempt to validate the current selection state; can be called to detect if e.g. selected objects have been deleted from under the selection manager.
@return true if current active selection state appears to be valid (i.e., does not include stale / deleted objects)
```

<a id="sym-674684"></a>

## UGeometrySelectionManager::ClearActiveTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 165 · prototype

```
UE_API void UGeometrySelectionManager::ClearActiveTargets()
```

[Разбор связанной реализации](symbols-0673.md#sym-672751)

Комментарий исходника

```
Empty the active selection target set
@warning Active selection must be cleared (eg via ClearSelection()) before calling this function
```

<a id="sym-674685"></a>

## UGeometrySelectionManager::AddActiveTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 171 · prototype

```
UE_API bool UGeometrySelectionManager::AddActiveTarget(FGeometryIdentifier Target)
```

[Разбор связанной реализации](symbols-0673.md#sym-672752)

Комментарий исходника

```
Add a target to the active target set, if a valid IGeometrySelectorFactory can be found
@return true on success
```

<a id="sym-674686"></a>

## UGeometrySelectionManager::GetAnyCurrentTargetsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 174 · prototype

```
UE_API bool UGeometrySelectionManager::GetAnyCurrentTargetsLockable() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672754)

<a id="sym-674687"></a>

## UGeometrySelectionManager::GetAnyCurrentTargetsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 175 · prototype

```
UE_API bool UGeometrySelectionManager::GetAnyCurrentTargetsLocked() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672755)

<a id="sym-674688"></a>

## UGeometrySelectionManager::SetCurrentTargetsLockState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 176 · prototype

```
UE_API void UGeometrySelectionManager::SetCurrentTargetsLockState(bool bLocked)
```

[Разбор связанной реализации](symbols-0673.md#sym-672756)

<a id="sym-674689"></a>

## UGeometrySelectionManager::SynchronizeActiveTargets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 185 · prototype

```
UE_API void UGeometrySelectionManager::SynchronizeActiveTargets(const TArray<FGeometryIdentifier> & DesiredActiveSet,TFunctionRef<void ()> WillChangeActiveTargetsCallback)
```

[Разбор связанной реализации](symbols-0673.md#sym-672753)

Комментарий исходника

```
Update the current active target set based on DesiredActiveSet, assuming that a valid IGeometrySelectorFactory
can be found for each identifier. 
This function will emit a transaction/change if the target set is modified.
@param WillChangeActiveTargetsCallback this function will be called if the DesiredActiveSet is not the same as the current active set, allowing calling code to (eg) clear the active selection
```

<a id="sym-674690"></a>

## UGeometrySelectionManager::RayHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 195 · prototype

```
UE_API bool UGeometrySelectionManager::RayHitTest(const FRay3d & WorldRay,FInputRayHit & HitResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672764)

Комментарий исходника

```
Test if a World-space ray "hits" the current active target set, which can be used to (eg)
determine if a higher-level user interaction for selection should "Capture" the click
@param HitResultOut hit information is returned here
@return true on hit
```

<a id="sym-674691"></a>

## UGeometrySelectionManager::MarkRenderCachesDirty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 204 · prototype

```
UE_API void UGeometrySelectionManager::MarkRenderCachesDirty(bool bMarkSelectableDirty=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672800)

Комментарий исходника

```
Invalidates all cached selection elements by default.
When desired, can choose to not mark the Selectable render cache as dirty
```

<a id="sym-674692"></a>

## UGeometrySelectionManager::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 215 · prototype

```
UE_API void UGeometrySelectionManager::ClearSelection(bool bSaveSelectionBeforeClear=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672765)

Комментарий исходника

```
Clear any active element selections. 
This function will emit a Transaction for the selection change.
@param bSaveSelectionBeforeClear if true, calls SaveCurrentSelection() before the selection is cleared, so it can be restored later.
```

<a id="sym-674693"></a>

## UGeometrySelectionManager::SaveCurrentSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 221 · prototype

```
UE_API void UGeometrySelectionManager::SaveCurrentSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672773)

Комментарий исходника

```
Save the active selection. Overwrites any existing saved selections with the current selections. Typically used via ClearSelection(true)
```

<a id="sym-674694"></a>

## UGeometrySelectionManager::RestoreSavedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 229 · prototype

```
UE_API bool UGeometrySelectionManager::RestoreSavedSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672774)

Комментарий исходника

```
Attempt to restore (and then discard) the most recent saved selection.
If there is no active saved selection, does nothing. On failure to restore, will still discard the saved selection.
@return false if could not restore selection, which can happen if the restore was called while transacting (e.g., when a tool is exited via undo), or if the selection objects were not found or not valid
```

<a id="sym-674695"></a>

## UGeometrySelectionManager::DiscardSavedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 234 · prototype

```
UE_API void UGeometrySelectionManager::DiscardSavedSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672775)

Комментарий исходника

```
Discard the saved selection, if there is one.
```

<a id="sym-674696"></a>

## UGeometrySelectionManager::HasSavedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 239 · prototype

```
UE_API bool UGeometrySelectionManager::HasSavedSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672776)

Комментарий исходника

```
@return true if there is a non-empty saved selection, false otherwise.
```

<a id="sym-674697"></a>

## UGeometrySelectionManager::UpdateSelectionViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 247 · prototype

```
UE_API void UGeometrySelectionManager::UpdateSelectionViaRaycast(const FRay3d & WorldRay,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672766)

Комментарий исходника

```
Use the given WorldRay to update the active element selection based on UpdateConfig.
The intention is that this function is called by higher-level user interaction code after
RayHitTest() has returned true.
@param ResultOut information on any element selection modifications is returned here
```

<a id="sym-674698"></a>

## UGeometrySelectionManager::UpdateSelectionViaConvex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 258 · prototype

```
UE_API void UGeometrySelectionManager::UpdateSelectionViaConvex(const FConvexVolume & ConvexVolume,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672767)

Комментарий исходника

```
Use the given ConvexVolume to update the active element selection based on UpdateConfig.
@param ResultOut information on any element selection modifications is returned here
```

<a id="sym-674699"></a>

## UGeometrySelectionManager::CanBeginTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 275 · prototype

```
UE_API bool UGeometrySelectionManager::CanBeginTrackedSelectionChange() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672768)

Комментарий исходника

```
@return true if a tracked selection change can be initialized
```

<a id="sym-674700"></a>

## UGeometrySelectionManager::IsInTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 278 · function

```
bool UGeometrySelectionManager::IsInTrackedSelectionChange() const
```

AST · строки 278–278

```
278 Возвращает bInTrackedSelectionChange
```

<a id="sym-674701"></a>

## UGeometrySelectionManager::BeginTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 286 · prototype

```
UE_API bool UGeometrySelectionManager::BeginTrackedSelectionChange(FGeometrySelectionUpdateConfig UpdateConfig,bool bClearOnBegin)
```

[Разбор связанной реализации](symbols-0673.md#sym-672769)

Комментарий исходника

```
Begin a tracked selection change. CanBeginTrackedSelectionChange() must return true to call this function.
EndTrackedSelectionChange() must be called to close the selection change.
@param UpdateConfig how the selection will be modified. Currently this must be consistent across the entire tracked change (ie, only add, only subtract, etc)
@param bClearOnBegin if true, selection will be initially cleared (eg Replace-style)
```

<a id="sym-674702"></a>

## UGeometrySelectionManager::AccumulateSelectionUpdate_Raycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 292 · prototype

```
UE_API void UGeometrySelectionManager::AccumulateSelectionUpdate_Raycast(const FRay3d & WorldRay,FGeometrySelectionUpdateResult & ResultOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672770)

Комментарий исходника

```
Update the tracked selection change via a single Raycast, using the active UpdateConfig mode passed to BeginTrackedSelectionChange
@param ResultOut information on any element selection modifications is returned here*
```

<a id="sym-674703"></a>

## UGeometrySelectionManager::EndTrackedSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 301 · prototype

```
UE_API void UGeometrySelectionManager::EndTrackedSelectionChange()
```

[Разбор связанной реализации](symbols-0673.md#sym-672771)

Комментарий исходника

```
Close an active tracked selection change. 
This will emit one or more FChanges for the selection modifications, and then close the open Transaction
```

<a id="sym-674704"></a>

## UGeometrySelectionManager::SetSelectionForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 310 · prototype

```
UE_API bool UGeometrySelectionManager::SetSelectionForComponent(UPrimitiveComponent * Component,const FGeometrySelection & NewSelection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672772)

Комментарий исходника

```
Directly set the current Selection for the specified Component to NewSelection.
This function allows external code to construct explicit selections, eg for a Tool or Command to emit a new Selection.
Component must already be an active target, ie set via AddActiveTarget.
If the selection of the Target would be modified, a selection-change transaction will be emitted.
```

<a id="sym-674705"></a>

## UGeometrySelectionManager::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 313 · prototype

```
UGeometrySelectionManager::DECLARE_MULTICAST_DELEGATE(FModelingSelectionInteraction_SelectionModified)
```

Явное объявление · строки 313–313

```
Объявляет многоадресный делегат. Аргументы объявления — (FModelingSelectionInteraction_SelectionModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-674706"></a>

## UGeometrySelectionManager::UpdateSelectionPreviewViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 327 · prototype

```
UE_API bool UGeometrySelectionManager::UpdateSelectionPreviewViaRaycast(const FRay3d & WorldRay)
```

[Разбор связанной реализации](symbols-0673.md#sym-672777)

<a id="sym-674707"></a>

## UGeometrySelectionManager::ClearSelectionPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 334 · prototype

```
UE_API void UGeometrySelectionManager::ClearSelectionPreview()
```

[Разбор связанной реализации](symbols-0673.md#sym-672778)

Комментарий исходника

```
Resets the active preview selection and invalidates its associated cached render elements.
```

<a id="sym-674708"></a>

## UGeometrySelectionManager::HasSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 342 · prototype

```
UE_API bool UGeometrySelectionManager::HasSelection() const
```

Комментарий исходника

```
@return true if there is an active element selection
```

<a id="sym-674709"></a>

## UGeometrySelectionManager::GetActiveSelectionInfo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 347 · prototype

```
UE_API void UGeometrySelectionManager::GetActiveSelectionInfo(EGeometryTopologyType & TopologyTypeOut,EGeometryElementType & ElementTypeOut,int & NumTargetsOut,bool & bIsEmpty) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672740)

Комментарий исходника

```
Get available information about the active selection/state
```

<a id="sym-674710"></a>

## UGeometrySelectionManager::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 350 · prototype

```
UE_API bool UGeometrySelectionManager::GetSelectionBounds(FGeometrySelectionBounds & BoundsOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672779)

Комментарий исходника

```
@return a world-space bounding box for the active element selection
```

<a id="sym-674711"></a>

## UGeometrySelectionManager::GetSelectionWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 353 · prototype

```
UE_API void UGeometrySelectionManager::GetSelectionWorldFrame(UE::Geometry::FFrame3d & SelectionFrame) const
```

Комментарий исходника

```
@return a 3D transformation frame suitable for use with the active element selection
```

<a id="sym-674712"></a>

## UGeometrySelectionManager::GetTargetWorldFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 356 · prototype

```
UE_API void UGeometrySelectionManager::GetTargetWorldFrame(UE::Geometry::FFrame3d & SelectionFrame) const
```

Комментарий исходника

```
@return a 3D transformation frame suitable for use with the set of active targets
```

<a id="sym-674713"></a>

## UGeometrySelectionManager::HasSelectionForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 359 · prototype

```
UE_API bool UGeometrySelectionManager::HasSelectionForComponent(UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672782)

Комментарий исходника

```
@return true if there is an active IGeometrySelector target for the given Component and it has a non-empty selection
```

<a id="sym-674714"></a>

## UGeometrySelectionManager::GetSelectionForComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 364 · prototype

```
UE_API bool UGeometrySelectionManager::GetSelectionForComponent(UPrimitiveComponent * Component,FGeometrySelection & SelectionOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672783)

Комментарий исходника

```
Get the active element selection for the given Component, if it exists
@return true if a valid non-empty selection was returned in SelectionOut
```

<a id="sym-674715"></a>

## UGeometrySelectionManager::IsInActiveTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 379 · function

```
bool UGeometrySelectionManager::IsInActiveTransformation() const
```

AST · строки 379–379

```
379 Возвращает (ActiveTransformations.Num() > 0)
```

<a id="sym-674716"></a>

## UGeometrySelectionManager::BeginTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 385 · prototype

```
UE_API bool UGeometrySelectionManager::BeginTransformation()
```

[Разбор связанной реализации](symbols-0673.md#sym-672784)

Комментарий исходника

```
Begin a transformation of element selections in active Targets.
@return true if at least one valid Transformer was initialized, ie the transformation will do something
```

<a id="sym-674717"></a>

## UGeometrySelectionManager::UpdateTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 392 · prototype

```
UE_API void UGeometrySelectionManager::UpdateTransformation(TFunctionRef<FVector3d (int32 VertexID,const FVector3d &,const FTransform &)> PositionTransformFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672785)

Комментарий исходника

```
Update the active transformations with the given PositionTransformFunc.
See IGeometrySelectionTransformer::UpdateTransform for details on this callback
```

<a id="sym-674718"></a>

## UGeometrySelectionManager::UpdateTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 399 · prototype

```
UGeometrySelectionManager::UpdateTransformation(TFunctionRef<FVector3d (int32 VertexID,double Weight,const FVector3d &,const FTransform &)> PositionTransformFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-674719"></a>

## UGeometrySelectionManager::EndTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 404 · prototype

```
UE_API void UGeometrySelectionManager::EndTransformation()
```

[Разбор связанной реализации](symbols-0673.md#sym-672788)

Комментарий исходника

```
End the current active transformation, and emit changes/transactions
```

<a id="sym-674720"></a>

## UGeometrySelectionManager::UpdateTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 410 · prototype

```
UGeometrySelectionManager::UpdateTransformation(const FTransform & StartTransform,const FVector & TranslationToApply,const FQuat & RotationToApply,const FVector & ScaleToApply,bool bWorldSpaceScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-674721"></a>

## UGeometrySelectionManager::CanExecuteSelectionCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 425 · prototype

```
UE_API bool UGeometrySelectionManager::CanExecuteSelectionCommand(UGeometrySelectionEditCommand * Command)
```

[Разбор связанной реализации](symbols-0673.md#sym-672792)

Комментарий исходника

```
@return true if Command->CanExecuteCommand() returns true for *all* the current Selections
```

<a id="sym-674722"></a>

## UGeometrySelectionManager::ExecuteSelectionCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 430 · prototype

```
UE_API void UGeometrySelectionManager::ExecuteSelectionCommand(UGeometrySelectionEditCommand * Command)
```

[Разбор связанной реализации](symbols-0673.md#sym-672794)

Комментарий исходника

```
execute the selection command for *all* the current selections
```

<a id="sym-674723"></a>

## UGeometrySelectionManager::ProcessActiveSelections

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 440 · prototype

```
UE_API void UGeometrySelectionManager::ProcessActiveSelections(TFunctionRef<void (FGeometrySelectionHandle)> ProcessFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672795)

Комментарий исходника

```
apply ProcessFunc to active selections via handles, perhaps should be public?
```

<a id="sym-674724"></a>

## UGeometrySelectionManager::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 448 · prototype

```
UE_API void UGeometrySelectionManager::ApplyChange(IGeometrySelectionChange * Change)
```

[Разбор связанной реализации](symbols-0673.md#sym-672796)

<a id="sym-674725"></a>

## UGeometrySelectionManager::RevertChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 449 · prototype

```
UE_API void UGeometrySelectionManager::RevertChange(IGeometrySelectionChange * Change)
```

[Разбор связанной реализации](symbols-0673.md#sym-672797)

<a id="sym-674726"></a>

## UGeometrySelectionManager::DebugPrintSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 457 · prototype

```
UE_API void UGeometrySelectionManager::DebugPrintSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672814)

Комментарий исходника

```
Print information about the active selection using UE_LOG
```

<a id="sym-674727"></a>

## UGeometrySelectionManager::DebugRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 459 · prototype

```
UE_API void UGeometrySelectionManager::DebugRender(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672815)

Комментарий исходника

```
Visualize the active selection using PDI drawing
```

<a id="sym-674728"></a>

## UGeometrySelectionManager::SetSelectionColors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 464 · prototype

```
UE_API void UGeometrySelectionManager::SetSelectionColors(FLinearColor UnselectedCol,FLinearColor HoverOverSelectedCol,FLinearColor HoverOverUnselectedCol,FLinearColor GeometrySelectedCol,FLinearColor SoftSelectedCol)
```

[Разбор связанной реализации](symbols-0673.md#sym-672816)

Комментарий исходника

```
Set the colors to be used during mesh element selection for:
Unselected elements, Hover over selection, Hover over non-selection, Selected elements, and Soft selected element
```

<a id="sym-674729"></a>

## UGeometrySelectionManager::DisconnectPreviewGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 467 · prototype

```
UE_API void UGeometrySelectionManager::DisconnectPreviewGeometry()
```

[Разбор связанной реализации](symbols-0673.md#sym-672820)

Комментарий исходника

```
Disconnect and cleanup for PreviewGeometry object.
```

<a id="sym-674730"></a>

## UGeometrySelectionManager::SetSelectionElementTypeInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 474 · prototype

```
UE_API void UGeometrySelectionManager::SetSelectionElementTypeInternal(EGeometryElementType NewElementType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672725)

<a id="sym-674731"></a>

## UGeometrySelectionManager::SetMeshTopologyModeInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 477 · prototype

```
UE_API void UGeometrySelectionManager::SetMeshTopologyModeInternal(EMeshTopologyMode NewTopologyMode)
```

[Разбор связанной реализации](symbols-0673.md#sym-672727)

<a id="sym-674732"></a>

## UGeometrySelectionManager::GetCurrentSelectionQueryConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 479 · prototype

```
UE_API UE::Geometry::FGeometrySelectionHitQueryConfig UGeometrySelectionManager::GetCurrentSelectionQueryConfig() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672733)

<a id="sym-674733"></a>

## UGeometrySelectionManager::SetHitBackFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 483 · prototype

```
UE_API void UGeometrySelectionManager::SetHitBackFaces(bool bInHitBackFaces)
```

[Разбор связанной реализации](symbols-0673.md#sym-672734)

Комментарий исходника

```
Selection Filters
```

<a id="sym-674734"></a>

## UGeometrySelectionManager::GetHitBackFaces

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 484 · function

```
bool UGeometrySelectionManager::GetHitBackFaces() const
```

AST · строки 484–484

```
484 Возвращает bHitBackFaces
```

<a id="sym-674735"></a>

## UGeometrySelectionManager::SetSoftSelectionEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 488 · prototype

```
UGeometrySelectionManager::SetSoftSelectionEnabled(bool bEnable)
```

Реализация для этой записи пока не установлена.

<a id="sym-674736"></a>

## UGeometrySelectionManager::IsSoftSelectionEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 491 · function

```
UE_EXPERIMENTAL (5.8,"Soft Selection is experimental while the API is under active development.")bool UGeometrySelectionManager::IsSoftSelectionEnabled() const
```

AST · строки 491–491

```
491 Возвращает bEnableSoftSelection
```

<a id="sym-674737"></a>

## UGeometrySelectionManager::SetSoftSelectionRadius

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 494 · prototype

```
UGeometrySelectionManager::SetSoftSelectionRadius(double Radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-674738"></a>

## UGeometrySelectionManager::GetSoftSelectionRadius

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 497 · function

```
UE_EXPERIMENTAL (5.8,"Soft Selection is experimental while the API is under active development.")double UGeometrySelectionManager::GetSoftSelectionRadius() const
```

AST · строки 497–497

```
497 Возвращает SoftSelectionRadius
```

<a id="sym-674739"></a>

## UGeometrySelectionManager::SetSoftSelectionDistanceMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 501 · prototype

```
UGeometrySelectionManager::SetSoftSelectionDistanceMode(IGeometrySelector::ESoftSelectionDistanceMode InMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-674740"></a>

## UGeometrySelectionManager::GetSoftSelectionDistanceMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 504 · function

```
UGeometrySelectionManager::GetSoftSelectionDistanceMode() const
```

AST · строки 504–504

```
504 Возвращает SoftSelectionDistanceMode
```

<a id="sym-674741"></a>

## UGeometrySelectionManager::SleepOrShutdownTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 555 · prototype

```
UE_API void UGeometrySelectionManager::SleepOrShutdownTarget(TSharedPtr<FGeometrySelectionTarget> Target,bool bForceShutdown)
```

[Разбор связанной реализации](symbols-0673.md#sym-672760)

<a id="sym-674742"></a>

## UGeometrySelectionManager::GetCachedTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 556 · prototype

```
UE_API TSharedPtr<FGeometrySelectionTarget> UGeometrySelectionManager::GetCachedTarget(FGeometryIdentifier Identifier,const IGeometrySelectorFactory * UseFactory)
```

Реализация для этой записи пока не установлена.

<a id="sym-674743"></a>

## UGeometrySelectionManager::ResetTargetCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 557 · prototype

```
UE_API void UGeometrySelectionManager::ResetTargetCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672763)

<a id="sym-674744"></a>

## UGeometrySelectionManager::SetTargetsOnUndoRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 558 · prototype

```
UE_API void UGeometrySelectionManager::SetTargetsOnUndoRedo(TArray<FGeometryIdentifier> NewTargets)
```

[Разбор связанной реализации](symbols-0673.md#sym-672759)

<a id="sym-674745"></a>

## UGeometrySelectionManager::GetCurrentTargetIdentifiers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 559 · prototype

```
UE_API TArray<FGeometryIdentifier> UGeometrySelectionManager::GetCurrentTargetIdentifiers() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672758)

<a id="sym-674746"></a>

## UGeometrySelectionManager::OnTargetGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 561 · prototype

```
UE_API void UGeometrySelectionManager::OnTargetGeometryModified(IGeometrySelector * Selector)
```

[Разбор связанной реализации](symbols-0673.md#sym-672798)

<a id="sym-674747"></a>

## UGeometrySelectionManager::CreateOrUpdateAllSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 574 · prototype

```
UE_API void UGeometrySelectionManager::CreateOrUpdateAllSets(const FGeometrySelectionElements & Elements,const FMeshElementSelectionParams SelectionParams) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672805)

Комментарий исходника

```
Calls the CreateOrUpdate function for Triangle, Line, and Point sets to build sets for PreviewGeometry
@param SelectionParams struct containing information (color, depth bias, line thickness, identifier) for the type of selection we are currently
building a set for (as Selected, Selectable, HoverSelected, HoverUnselected all have different visual information needed to contruct their sets)
```

<a id="sym-674748"></a>

## UGeometrySelectionManager::UpdateSelectionRenderCacheOnTargetChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 577 · prototype

```
UE_API void UGeometrySelectionManager::UpdateSelectionRenderCacheOnTargetChange()
```

[Разбор связанной реализации](symbols-0673.md#sym-672799)

<a id="sym-674749"></a>

## UGeometrySelectionManager::RebuildSelectionRenderCaches

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 578 · prototype

```
UE_API void UGeometrySelectionManager::RebuildSelectionRenderCaches()
```

[Разбор связанной реализации](symbols-0673.md#sym-672801)

<a id="sym-674750"></a>

## UGeometrySelectionManager::ClearActivePreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 586 · prototype

```
UE_API void UGeometrySelectionManager::ClearActivePreview()
```

[Разбор связанной реализации](symbols-0673.md#sym-672802)

<a id="sym-674751"></a>

## UGeometrySelectionManager::SetTargetLockStateOnUndoRedo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 612 · prototype

```
UE_API void UGeometrySelectionManager::SetTargetLockStateOnUndoRedo(FGeometryIdentifier TargetIdentifier,bool bLocked)
```

[Разбор связанной реализации](symbols-0673.md#sym-672757)

<a id="sym-674752"></a>

## UGeometrySelectionManager::RebuildSelectionRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 630 · prototype

```
UE_API void UGeometrySelectionManager::RebuildSelectionRenderCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672809)

<a id="sym-674753"></a>

## UGeometrySelectionManager::RebuildSelectableRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 633 · prototype

```
UE_API void UGeometrySelectionManager::RebuildSelectableRenderCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672810)

<a id="sym-674754"></a>

## UGeometrySelectionManager::RebuildPreviewRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 635 · prototype

```
UE_API void UGeometrySelectionManager::RebuildPreviewRenderCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672812)

<a id="sym-674755"></a>

## UGeometrySelectionManager::RebuildSoftSelectionRenderCache

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 638 · prototype

```
UE_API void UGeometrySelectionManager::RebuildSoftSelectionRenderCache()
```

[Разбор связанной реализации](symbols-0673.md#sym-672813)

<a id="sym-674756"></a>

## UGeometrySelectionManager::RemoveAllSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 642 · prototype

```
UE_API void UGeometrySelectionManager::RemoveAllSets() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672803)

<a id="sym-674757"></a>

## UGeometrySelectionManager::RebuildSelectable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 644 · prototype

```
UE_API void UGeometrySelectionManager::RebuildSelectable() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672729)

<a id="sym-674758"></a>

## UGeometrySelectionManager::FSavedSelection::Empty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 651 · function

```
void UGeometrySelectionManager::FSavedSelection::Empty()
```

AST · строки 651–655

```
653 Вызывает Targets.Empty()
654 Вызывает Selections.Empty()
```

<a id="sym-674759"></a>

## UGeometrySelectionManager::FSavedSelection::Reset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 656 · function

```
void UGeometrySelectionManager::FSavedSelection::Reset()
```

AST · строки 656–660

```
658 Вызывает Targets.Reset()
659 Вызывает Selections.Reset()
```

<a id="sym-674760"></a>

## UGeometrySelectionManager::UpdateSoftSelectionOnSelectionModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 665 · prototype

```
void UGeometrySelectionManager::UpdateSoftSelectionOnSelectionModified()
```

Реализация для этой записи пока не установлена.

<a id="sym-674761"></a>

## UGeometrySelectionManager::UpdateSoftSelectionOnConfigModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionManager.h, строка 666 · prototype

```
void UGeometrySelectionManager::UpdateSoftSelectionOnConfigModified(bool bRecomputeDistances)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 474](symbols-0673.md#sym-672736) · [строка 485](symbols-0673.md#sym-672737) · [строка 496](symbols-0673.md#sym-672738)

<a id="sym-674762"></a>

## UE::Geometry::InitializeGeometrySelectionVisualization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionVisualization.h, строка 21 · prototype

```
void UE::Geometry::InitializeGeometrySelectionVisualization(UPreviewGeometry * PreviewGeom,UGeometrySelectionVisualizationProperties * Settings,const FDynamicMesh3 & SourceMesh,const FGeometrySelection & Selection,const FGroupTopology * GroupTopology=nullptr,const FGeometrySelection * TriangleVertexSelection=nullptr,const TArray<int> * TriangleROI=nullptr,const FTransform * ApplyTransform=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672822)

Комментарий исходника

```
Initialize the geometry selection preview geometry. Call this in your tool Setup function
```

<a id="sym-674763"></a>

## UE::Geometry::UpdateGeometrySelectionVisualization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionVisualization.h, строка 34 · prototype

```
void UE::Geometry::UpdateGeometrySelectionVisualization(UPreviewGeometry * PreviewGeom,UGeometrySelectionVisualizationProperties * Settings)
```

[Разбор связанной реализации](symbols-0673.md#sym-672841)

Комментарий исходника

```
Update the geometry selection preview geometry according to Settings. Call this in your tool OnTick function
```

<a id="sym-674764"></a>

## UE::Geometry::ComputeBoundsFromTriangleROI

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionVisualization.h, строка 41 · prototype

```
FAxisAlignedBox3d UE::Geometry::ComputeBoundsFromTriangleROI(const FDynamicMesh3 & Mesh,const TArray<int32> & TriangleROI,const FTransform3d * Transform=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672847)

Комментарий исходника

```
Computes the axis aligned bounding box from a given triangle region of interest, useful to compute a DepthBias
```

<a id="sym-674765"></a>

## UE::Geometry::ComputeBoundsFromVertexROI

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelectionVisualization.h, строка 49 · prototype

```
FAxisAlignedBox3d UE::Geometry::ComputeBoundsFromVertexROI(const FDynamicMesh3 & Mesh,const TArray<int32> & VertexROI,const FTransform3d * Transform=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672848)

Комментарий исходника

```
Computes the axis aligned bounding box from a given vertex region of interest, useful to compute a DepthBias
```

<a id="sym-674766"></a>

## FGeometryIdentifier::FGeometryIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 66 · prototype

```
FGeometryIdentifier::FGeometryIdentifier()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674767"></a>

## FGeometryIdentifier::HasObject

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 71 · function

```
bool FGeometryIdentifier::HasObject() const
```

Возвращает результат TargetObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает TargetObject.IsValid()
```

<a id="sym-674768"></a>

## FGeometryIdentifier::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 74 · function

```
bool FGeometryIdentifier::operator ==(const FGeometryIdentifier & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Equals(Other)
```

<a id="sym-674769"></a>

## FGeometryIdentifier::Equals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 78 · function

```
bool FGeometryIdentifier::Equals(const FGeometryIdentifier & Other) const
```

AST · строки 78–81

```
80 Возвращает TargetType == Other.TargetType && ObjectType == Other.ObjectType && TargetObject == Other.TargetObject
```

<a id="sym-674770"></a>

## GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 83 · function

```
uint32 GetTypeHash(const FGeometryIdentifier & Object)
```

AST · строки 83–88

```
85 Возвращает HashCombine( HashCombine(GetTypeHash(Object.TargetType), GetTypeHash(Object.ObjectType)), GetTypeHash(Object.TargetObject))
```

<a id="sym-674771"></a>

## FGeometryIdentifier::GetAsObjectType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 94 · function

```
ObjectTypeT * FGeometryIdentifier::GetAsObjectType() const
```

AST · строки 94–97

```
96 Возвращает Cast<ObjectTypeT>(TargetObject.Get())
```

<a id="sym-674772"></a>

## FGeometryIdentifier::GetAsComponentType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 103 · function

```
ComponentTypeT * FGeometryIdentifier::GetAsComponentType() const
```

AST · строки 103–110

```
105 Если (ensure(TargetType == ETargetType::PrimitiveComponent) == false)
107   Возвращает nullptr
109 Возвращает Cast<ComponentTypeT>(TargetObject.Get())
```

<a id="sym-674773"></a>

## FGeometryIdentifier::PrimitiveComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 116 · function

```
FGeometryIdentifier FGeometryIdentifier::PrimitiveComponent(UPrimitiveComponent * Component,EObjectType ObjectType)
```

AST · строки 116–123

```
118 Объявляет — FGeometryIdentifier Identifier;
119 Записывает в Identifier.TargetType значение ETargetType::PrimitiveComponent
120 Записывает в Identifier.ObjectType значение ObjectType
121 Записывает в Identifier.TargetObject значение Component
122 Возвращает Identifier
```

<a id="sym-674774"></a>

## IGeometrySelectionTransformer::~IGeometrySelectionTransformer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 168 · prototype

```
IGeometrySelectionTransformer::~IGeometrySelectionTransformer()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674775"></a>

## IGeometrySelectionTransformer::GetSelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 171 · prototype

```
IGeometrySelector * IGeometrySelectionTransformer::GetSelector() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674776"></a>

## IGeometrySelectionTransformer::BeginTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 177 · prototype

```
void IGeometrySelectionTransformer::BeginTransform(const UE::Geometry::FGeometrySelection & Selection)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674777"></a>

## IGeometrySelectionTransformer::UpdateTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 185 · function

```
void IGeometrySelectionTransformer::UpdateTransform(TFunctionRef<FVector3d (int VertexID,const FVector3d & InitialPosition,const FTransform & WorldTransform)> VertexTransformFunc)
```

AST с фрагментами · строки 185–194

```
187 Объявляет — auto VertexTransformFuncWithUnusedWeight = [&](int32 VertexID, double Weight, const FVector3d& Position, const FTransform& Transform) { return VertexTransformFunc(VertexID, Position, Transform); };
191 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UpdateTransform(VertexTransformFuncWithUnusedWeight);
193 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-674778"></a>

## IGeometrySelectionTransformer::UpdateTransform::__anon2e1084480102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 188 · function

```
IGeometrySelectionTransformer::UpdateTransform::__anon2e1084480102(int32 VertexID, double Weight, const FVector3d& Position, const FTransform& Transform)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [&]
189 Возвращает VertexTransformFunc(VertexID, Position, Transform)
```

<a id="sym-674779"></a>

## IGeometrySelectionTransformer::UpdateTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 202 · prototype

```
UE_EXPERIMENTAL (5.8,"Per-vertex weighted transformation is experimental while the API is under active development.")void IGeometrySelectionTransformer::UpdateTransform(TFunctionRef<FVector3d (int VertexID,double Weight,const FVector3d & InitialPosition,const FTransform & WorldTransform)> VertexTransformFunc)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674780"></a>

## IGeometrySelectionTransformer::PreviewRender

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 207 · function

```
void IGeometrySelectionTransformer::PreviewRender(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-674781"></a>

## IGeometrySelectionTransformer::EndTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 213 · prototype

```
void IGeometrySelectionTransformer::EndTransform(IToolsContextTransactionsAPI * TransactionsAPI)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674782"></a>

## IGeometrySelector::~IGeometrySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 255 · prototype

```
IGeometrySelector::~IGeometrySelector()
```

Явное объявление · строки 255–255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674783"></a>

## IGeometrySelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 260 · prototype

```
void IGeometrySelector::Shutdown()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674784"></a>

## IGeometrySelector::SupportsSleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 268 · function

```
bool IGeometrySelector::SupportsSleep() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-674785"></a>

## IGeometrySelector::Sleep

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 275 · function

```
bool IGeometrySelector::Sleep()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 275–275

```
275 Возвращает false
```

<a id="sym-674786"></a>

## IGeometrySelector::Restore

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 281 · function

```
bool IGeometrySelector::Restore()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 281–281

```
281 Возвращает false
```

<a id="sym-674787"></a>

## IGeometrySelector::GetIdentifier

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 286 · prototype

```
FGeometryIdentifier IGeometrySelector::GetIdentifier() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674788"></a>

## IGeometrySelector::IsLockable

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 297 · function

```
bool IGeometrySelector::IsLockable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 297–297

```
297 Возвращает false
```

<a id="sym-674789"></a>

## IGeometrySelector::IsLocked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 298 · function

```
bool IGeometrySelector::IsLocked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–298

```
298 Возвращает false
```

<a id="sym-674790"></a>

## IGeometrySelector::SetLockedState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 299 · function

```
void IGeometrySelector::SetLockedState(bool bLocked)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-674791"></a>

## IGeometrySelector::InitializeSelectionFromPredicate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 323 · prototype

```
void IGeometrySelector::InitializeSelectionFromPredicate(FGeometrySelection & SelectionInOut,TFunctionRef<bool (UE::Geometry::FGeoSelectionID)> SelectionIDPredicate,EInitializeSelectionMode InitializeMode=EInitializeSelectionMode::All,const FGeometrySelection * ReferenceSelection=nullptr)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674792"></a>

## IGeometrySelector::UpdateSelectionFromSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 338 · prototype

```
void IGeometrySelector::UpdateSelectionFromSelection(const FGeometrySelection & FromSelection,bool bAllowConversion,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,UE::Geometry::FGeometrySelectionDelta * SelectionDelta=nullptr)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674793"></a>

## IGeometrySelector::RayHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 358 · prototype

```
bool IGeometrySelector::RayHitTest(const FWorldRayQueryInfo & RayInfo,UE::Geometry::FGeometrySelectionHitQueryConfig QueryConfig,FInputRayHit & HitResultOut)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674794"></a>

## IGeometrySelector::UpdateSelectionViaRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 369 · prototype

```
void IGeometrySelector::UpdateSelectionViaRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674795"></a>

## IGeometrySelector::GetSelectionPreviewForRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 381 · prototype

```
void IGeometrySelector::GetSelectionPreviewForRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & PreviewEditor)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674796"></a>

## IGeometrySelector::GetConditionalSelectionPreviewForRaycast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 396 · function

```
UE_EXPERIMENTAL (5.7,"GetConditionalSelectionPreviewForRaycast is experimental while the API is under active development.")void IGeometrySelector::GetConditionalSelectionPreviewForRaycast(const FWorldRayQueryInfo & RayInfo,FGeometrySelectionEditor & PreviewEditor,const FGeometrySelection * CurrentSelection)
```

Передаёт управление GetSelectionPreviewForRaycast с аргументами RayInfo, PreviewEditor. Сам вызов записан как отдельная инструкция.

AST · строки 396–400

```
400 Вызывает GetSelectionPreviewForRaycast(RayInfo, PreviewEditor)
```

<a id="sym-674797"></a>

## IGeometrySelector::UpdateSelectionViaShape

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 415 · prototype

```
void IGeometrySelector::UpdateSelectionViaShape(const FWorldShapeQueryInfo & ShapeInfo,FGeometrySelectionEditor & SelectionEditor,const FGeometrySelectionUpdateConfig & UpdateConfig,FGeometrySelectionUpdateResult & ResultOut)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674798"></a>

## IGeometrySelector::UpdateSoftSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 451 · prototype

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.8,"Soft Selection is experimental while the API is under active development.")void IGeometrySelector::UpdateSoftSelection(FGeometrySelection & InSelection,const FUpdateSoftSelectionConfig & InSoftSelectionConfig)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674799"></a>

## IGeometrySelector::ConvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 458 · prototype

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_EXPERIMENTAL (5.8,"This function is experimental while the API is under active development.")bool IGeometrySelector::ConvertSelection(const FGeometrySelection & FromSelectionIn,FGeometrySelection & ToSelectionOut,const UE::Geometry::EEnumerateSelectionConversionParams ConversionParams)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674800"></a>

## IGeometrySelector::GetLocalToWorldTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 463 · prototype

```
FTransform IGeometrySelector::GetLocalToWorldTransform() const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674801"></a>

## IGeometrySelector::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 470 · prototype

```
void IGeometrySelector::GetSelectionFrame(const FGeometrySelection & Selection,UE::Geometry::FFrame3d & SelectionFrameOut,bool bTransformToWorld)
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674802"></a>

## IGeometrySelector::GetTargetFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 475 · prototype

```
void IGeometrySelector::GetTargetFrame(const FGeometrySelection & Selection,UE::Geometry::FFrame3d & SelectionFrameOut)
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674803"></a>

## IGeometrySelector::AccumulateSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 481 · prototype

```
void IGeometrySelector::AccumulateSelectionBounds(const FGeometrySelection & Selection,FGeometrySelectionBounds & BoundsInOut,bool bTransformToWorld)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674804"></a>

## IGeometrySelector::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 486 · prototype

```
void IGeometrySelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & ElementsInOut,bool bTransformToWorld,bool bIsForPreview)
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674805"></a>

## IGeometrySelector::AccumulateSelectionElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 494 · prototype

```
void IGeometrySelector::AccumulateSelectionElements(const FGeometrySelection & Selection,FGeometrySelectionElements & ElementsInOut,bool bTransformToWorld,UE::Geometry::EEnumerateSelectionMapping Flags=UE::Geometry::EEnumerateSelectionMapping::Default)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674806"></a>

## IGeometrySelector::AccumulateElementsFromPredicate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 505 · prototype

```
void IGeometrySelector::AccumulateElementsFromPredicate(FGeometrySelectionElements & ElementsInOut,bool bTransformToWorld,bool bIsForPreview,bool bUseGroupTopology,TFunctionRef<bool (UE::Geometry::EGeometryElementType,UE::Geometry::FGeoSelectionID)> Predicate)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674807"></a>

## IGeometrySelector::InitializeTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 518 · prototype

```
IGeometrySelectionTransformer * IGeometrySelector::InitializeTransformation(const FGeometrySelection & Selection)
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674808"></a>

## IGeometrySelector::ShutdownTransformation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 524 · prototype

```
void IGeometrySelector::ShutdownTransformation(IGeometrySelectionTransformer * Transformer)
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674809"></a>

## IGeometrySelector::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 528 · prototype

```
IGeometrySelector::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGeometryModified,IGeometrySelector * Selector)
```

Явное объявление · строки 528–528

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGeometryModified,IGeometrySelector * Selector). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-674810"></a>

## IGeometrySelector::GetOnGeometryModifed

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 533 · function

```
FOnGeometryModified & IGeometrySelector::GetOnGeometryModifed()
```

Границы Ctags · строки 533–533

```
533 Возвращает OnGeometryModifed
```

<a id="sym-674811"></a>

## IGeometrySelector::GetOnSelectableElementsChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 541 · function

```
IGeometrySelector::GetOnSelectableElementsChanged()
```

Границы Ctags · строки 541–541

```
541 Возвращает OnSelectableElementsChanged
```

<a id="sym-674812"></a>

## IGeometrySelector::NotifyGeometryModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 545 · function

```
void IGeometrySelector::NotifyGeometryModified()
```

Передаёт управление OnGeometryModifed.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 545–545

```
545 Вызывает OnGeometryModifed.Broadcast(this)
```

<a id="sym-674813"></a>

## IGeometrySelector::NotifySelectableElementsChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 548 · function

```
UE_EXPERIMENTAL (5.7,"NotifySelectableElementsChanged is experimental while the API is under active development.")void IGeometrySelector::NotifySelectableElementsChanged() const
```

Передаёт управление OnSelectableElementsChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 548–548

```
548 Вызывает OnSelectableElementsChanged.Broadcast()
```

<a id="sym-674814"></a>

## IGeometrySelectorFactory::~IGeometrySelectorFactory

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 561 · prototype

```
IGeometrySelectorFactory::~IGeometrySelectorFactory()
```

Явное объявление · строки 561–561

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674815"></a>

## IGeometrySelectorFactory::CanBuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 566 · prototype

```
bool IGeometrySelectorFactory::CanBuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674816"></a>

## IGeometrySelectorFactory::BuildForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GeometrySelector.h, строка 571 · prototype

```
TUniquePtr<IGeometrySelector> IGeometrySelectorFactory::BuildForTarget(FGeometryIdentifier TargetIdentifier) const
```

Явное объявление · строки 571–571

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674817"></a>

## FGroupTopologyProvider::FGroupTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 21 · function

```
FGroupTopologyProvider::FGroupTopologyProvider(const FGroupTopology * GroupTopology)
```

AST · строки 21–23

```
21 Инициализирует — : GroupTopology(GroupTopology)
23 Пустое тело функции.
```

<a id="sym-674818"></a>

## FGroupTopologyProvider::~FGroupTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 25 · prototype

```
FGroupTopologyProvider::~FGroupTopologyProvider()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674819"></a>

## FGroupTopologyProvider::GetNumCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 27 · function

```
int FGroupTopologyProvider::GetNumCorners() const
```

Возвращает результат GroupTopology->Corners.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GroupTopology->Corners.Num()
```

<a id="sym-674820"></a>

## FGroupTopologyProvider::GetCornerVertexID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 32 · function

```
int FGroupTopologyProvider::GetCornerVertexID(int CornerID) const
```

AST · строки 32–35

```
34 Возвращает GroupTopology->Corners[CornerID].VertexID
```

<a id="sym-674821"></a>

## FGroupTopologyProvider::GetNumEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 37 · function

```
int FGroupTopologyProvider::GetNumEdges() const
```

Возвращает результат GroupTopology->Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GroupTopology->Edges.Num()
```

<a id="sym-674822"></a>

## FGroupTopologyProvider::GetEdgePolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 42 · function

```
void FGroupTopologyProvider::GetEdgePolyline(int EdgeID,FPolyline3d & OutPolyline) const
```

AST · строки 42–45

```
44 Вызывает GroupTopology->Edges[EdgeID].Span.GetPolyline(OutPolyline)
```

<a id="sym-674823"></a>

## FGroupTopologyProvider::FindGroupEdgeID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 47 · function

```
int FGroupTopologyProvider::FindGroupEdgeID(int MeshEdgeID) const
```

Возвращает результат GroupTopology->FindGroupEdgeID с аргументами MeshEdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GroupTopology->FindGroupEdgeID(MeshEdgeID)
```

<a id="sym-674824"></a>

## FGroupTopologyProvider::GetGroupEdgeEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 52 · function

```
const TArray<int> & FGroupTopologyProvider::GetGroupEdgeEdges(int GroupEdgeID) const
```

Возвращает результат GroupTopology->GetGroupEdgeEdges с аргументами GroupEdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает GroupTopology->GetGroupEdgeEdges(GroupEdgeID)
```

<a id="sym-674825"></a>

## FGroupTopologyProvider::GetGroupEdgeVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 57 · function

```
const TArray<int> & FGroupTopologyProvider::GetGroupEdgeVertices(int GroupEdgeID) const
```

Возвращает результат GroupTopology->GetGroupEdgeVertices с аргументами GroupEdgeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–60

```
59 Возвращает GroupTopology->GetGroupEdgeVertices(GroupEdgeID)
```

<a id="sym-674826"></a>

## FGroupTopologyProvider::GetGroupIDForTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 62 · function

```
int FGroupTopologyProvider::GetGroupIDForTriangle(int TriangleID) const
```

Возвращает результат GroupTopology->GetGroupID с аргументами TriangleID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GroupTopology->GetGroupID(TriangleID)
```

<a id="sym-674827"></a>

## FGroupTopologyProvider::ForGroupSetEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 67 · function

```
void FGroupTopologyProvider::ForGroupSetEdges(const TSet<int32> & GroupIDs,const TFunction<void (int EdgeID)> & EdgeFunc) const
```

AST · строки 67–73

```
69 Вызывает GroupTopology->ForGroupSetEdges(GroupIDs, [EdgeFunc](FGroupTopology::FGroupEdge Edge, int EdgeID) { EdgeFunc(EdgeID); })
```

<a id="sym-674828"></a>

## FGroupTopologyProvider::ForGroupSetEdges::__anon1875dd260102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 70 · function

```
FGroupTopologyProvider::ForGroupSetEdges::__anon1875dd260102(FGroupTopology::FGroupEdge Edge, int EdgeID)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [EdgeFunc]
71 Вызывает EdgeFunc(EdgeID)
```

<a id="sym-674829"></a>

## FGroupTopologyProvider::GetNumGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 75 · function

```
int FGroupTopologyProvider::GetNumGroups() const
```

Возвращает результат GroupTopology->Groups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GroupTopology->Groups.Num()
```

<a id="sym-674830"></a>

## FGroupTopologyProvider::GetGroupIDAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 80 · function

```
int FGroupTopologyProvider::GetGroupIDAt(int GroupIndex) const
```

AST · строки 80–83

```
82 Возвращает GroupTopology->Groups[GroupIndex].GroupID
```

<a id="sym-674831"></a>

## FGroupTopologyProvider::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 85 · function

```
FFrame3d FGroupTopologyProvider::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame=nullptr) const
```

Возвращает результат GroupTopology->GetSelectionFrame с аргументами Selection, InitialLocalFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GroupTopology->GetSelectionFrame(Selection, InitialLocalFrame)
```

<a id="sym-674832"></a>

## FGroupTopologyProvider::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 90 · function

```
FAxisAlignedBox3d FGroupTopologyProvider::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

Возвращает результат GroupTopology->GetSelectionBounds с аргументами Selection, TransformFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GroupTopology->GetSelectionBounds(Selection, TransformFunc)
```

<a id="sym-674833"></a>

## FGroupTopologyUtils::GetNextEdgeLoopEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 106 · prototype

```
bool FGroupTopologyUtils::GetNextEdgeLoopEdge(int32 IncomingEdgeID,int32 CornerID,int32 & NextEdgeIDOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672852)

<a id="sym-674834"></a>

## FGroupTopologyUtils::AddNewEdgeLoopEdgesFromCorner

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 107 · prototype

```
void FGroupTopologyUtils::AddNewEdgeLoopEdgesFromCorner(int32 EdgeID,int32 CornerID,TSet<int32> & EdgeSet) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672851)

<a id="sym-674835"></a>

## FGroupTopologyUtils::AddNewBoundaryLoopEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 108 · prototype

```
void FGroupTopologyUtils::AddNewBoundaryLoopEdges(int32 StartEdgeID,int32 ForwardCornerID,TSet<int32> & EdgeSet) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672853)

<a id="sym-674836"></a>

## FGroupTopologyUtils::GetNextBoundaryLoopEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 109 · prototype

```
bool FGroupTopologyUtils::GetNextBoundaryLoopEdge(int32 IncomingEdgeID,int32 CornerID,int32 & NextEdgeIDOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672854)

<a id="sym-674837"></a>

## FGroupTopologyUtils::AddNewEdgeRingEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 110 · prototype

```
void FGroupTopologyUtils::AddNewEdgeRingEdges(int32 StartEdgeID,int32 ForwardGroupID,TSet<int32> & EdgeSet) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672855)

<a id="sym-674838"></a>

## FGroupTopologyUtils::GetQuadOppositeEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 111 · prototype

```
bool FGroupTopologyUtils::GetQuadOppositeEdge(int32 EdgeIDIn,int32 GroupID,int32 & OppositeEdgeIDOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672856)

<a id="sym-674839"></a>

## FGroupTopologyUtils::GetEdgeEndpointCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 112 · prototype

```
FIndex2i FGroupTopologyUtils::GetEdgeEndpointCorners(int EdgeID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672857)

<a id="sym-674840"></a>

## FGroupTopologyUtils::GetEdgeGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 113 · prototype

```
FIndex2i FGroupTopologyUtils::GetEdgeGroups(int EdgeID) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672858)

<a id="sym-674841"></a>

## FGroupTopologySelector::FGroupTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 128 · prototype

```
FGroupTopologySelector::FGroupTopologySelector()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674842"></a>

## FGroupTopologySelector::FGroupTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 134 · prototype

```
UE_API FGroupTopologySelector::FGroupTopologySelector(const FDynamicMesh3 * Mesh,const FGroupTopology * Topology)
```

[Разбор связанной реализации](symbols-0673.md#sym-672862)

Комментарий исходника

```
Create the selector with the given Mesh and Topology.
This does not create the internal data structures, this happens lazily on GetGeometrySet()
```

<a id="sym-674843"></a>

## FGroupTopologySelector::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 140 · prototype

```
UE_API void FGroupTopologySelector::Initialize(const FDynamicMesh3 * Mesh,const FGroupTopology * Topology)
```

[Разбор связанной реализации](symbols-0673.md#sym-672863)

Комментарий исходника

```
Initialize the selector with the given Mesh and Topology.
This does not create the internal data structures, this happens lazily on GetGeometrySet()
```

<a id="sym-674844"></a>

## FGroupTopologySelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 142 · prototype

```
UE_API void FGroupTopologySelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle=ECornerDrawStyle::Point)
```

[Разбор связанной реализации](symbols-0673.md#sym-672864)

<a id="sym-674845"></a>

## FGroupTopologySelector::ExpandSelectionByEdgeLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 153 · prototype

```
UE_API bool FGroupTopologySelector::ExpandSelectionByEdgeLoops(FGroupTopologySelection & Selection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672859)

Комментарий исходника

```
Using the edges in the given selection as starting points, add any "edge loops" containing the edges. An
edge loop is a sequence of edges that passes through valence-4 corners through the opposite edge, and may
not actually form a complete loop if they hit a non-valence-4 corner.

@param Selection Selection to expand.
@returns true if selection was modified (i.e., were the already selected edges part of any edge loops whose
 member edges were not yet all selected).
```

<a id="sym-674846"></a>

## FGroupTopologySelector::ExpandSelectionByBoundaryLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 164 · prototype

```
UE_API bool FGroupTopologySelector::ExpandSelectionByBoundaryLoops(FGroupTopologySelection & Selection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672860)

Комментарий исходника

```
Using the edges in the given selection as starting points, add any "boundary loops" containing the edges. A
boundary loop is just the sequence of edges that surrounds a hole in the mesh, or the outside of an open mesh.
The loop may not complete if it hits a bowtie vertex (a vertex with more than two incident boundary edges).

@param Selection Selection to expand.
@returns true if selection was modified (i.e., were the already selected edges part of any boundary loops whose
 member edges were not yet all selected).
```

<a id="sym-674847"></a>

## FGroupTopologySelector::ExpandSelectionByEdgeRings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/GroupTopologySelector.h, строка 175 · prototype

```
UE_API bool FGroupTopologySelector::ExpandSelectionByEdgeRings(FGroupTopologySelection & Selection)
```

[Разбор связанной реализации](symbols-0673.md#sym-672861)

Комментарий исходника

```
Using the edges in the given selection as starting points, add any "edge rings" containing the edges. An
edge ring is a sequence of edges that lie on opposite sides of quad-like faces, meaning faces that have four
corners.

@param Selection Selection to expand.
@returns true if selection was modified (i.e., were the already selected edges part of any edge rings whose
 member edges were not yet all selected).
```

<a id="sym-674848"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 29 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FCompactMaps)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674849"></a>

## UMeshTopologySelectionMechanicProperties::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 115 · prototype

```
UE_API void UMeshTopologySelectionMechanicProperties::InvertSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672866)

Комментарий исходника

```
Invert current selection. If selection is empty, has same effect as Select All, and is similarly dependent on selection filter.
```

<a id="sym-674850"></a>

## UMeshTopologySelectionMechanicProperties::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 119 · prototype

```
UE_API void UMeshTopologySelectionMechanicProperties::SelectAll()
```

[Разбор связанной реализации](symbols-0673.md#sym-672867)

Комментарий исходника

```
Select all elements. Depends on selection filter, where vertices are preferred to edges to faces.
```

<a id="sym-674851"></a>

## UMeshTopologySelectionMechanicProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 121 · function

```
void UMeshTopologySelectionMechanicProperties::Initialize(UMeshTopologySelectionMechanic * MechanicIn)
```

Выполняет присваивание Mechanic из MechanicIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в Mechanic значение MechanicIn
```

<a id="sym-674852"></a>

## UMeshTopologySelectionMechanic::~UMeshTopologySelectionMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 169 · prototype

```
UE_API UMeshTopologySelectionMechanic::~UMeshTopologySelectionMechanic()
```

[Разбор связанной реализации](symbols-0673.md#sym-672868)

<a id="sym-674853"></a>

## UMeshTopologySelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 174 · prototype

```
UE_API void UMeshTopologySelectionMechanic::Initialize(const FDynamicMesh3 * MeshIn,FTransform3d TargetTransformIn,UWorld * WorldIn,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFuncIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672935)

<a id="sym-674854"></a>

## UMeshTopologySelectionMechanic::CreateProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 179 · prototype

```
UE_API UMeshTopologySelectionMechanicProperties * UMeshTopologySelectionMechanic::CreateProperties()
```

[Разбор связанной реализации](symbols-0673.md#sym-672869)

<a id="sym-674855"></a>

## UMeshTopologySelectionMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 181 · prototype

```
UE_API void UMeshTopologySelectionMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-0673.md#sym-672870)

<a id="sym-674856"></a>

## UMeshTopologySelectionMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 182 · prototype

```
UE_API void UMeshTopologySelectionMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0673.md#sym-672877)

<a id="sym-674857"></a>

## UMeshTopologySelectionMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 184 · prototype

```
UE_API void UMeshTopologySelectionMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672885)

<a id="sym-674858"></a>

## UMeshTopologySelectionMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 185 · prototype

```
UE_API void UMeshTopologySelectionMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672886)

<a id="sym-674859"></a>

## UMeshTopologySelectionMechanic::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 187 · prototype

```
UE_API void UMeshTopologySelectionMechanic::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0673.md#sym-672887)

<a id="sym-674860"></a>

## UMeshTopologySelectionMechanic::DisableBehaviors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 198 · prototype

```
UE_API void UMeshTopologySelectionMechanic::DisableBehaviors(UInteractiveTool * ParentToolIn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672878)

Комментарий исходника

```
Removes the mechanic's own click/hover handlers, which means that the parent tool
will need to call UpdateSelection(), UpdateHighlight(), ClearHighlight(), and 
ClearSelection() from its own hover/click handlers.

Must be called during tool Setup() after calling Setup() on the mechanic to have an effect.

@param ParentToolIn The parent tool, needed to be able to remove the behaviors.
```

<a id="sym-674861"></a>

## UMeshTopologySelectionMechanic::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 207 · prototype

```
UE_API void UMeshTopologySelectionMechanic::SetIsEnabled(bool bBehaviorsEnabled,bool bRenderTopology=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672879)

Комментарий исходника

```
Enable/disable the selection behaviors in the mechanic without permanently removing them or
 shutting the mechanic down.
@param bBehaviorsEnabled Determines whether the mechanic selection behaviors are active
@param bRenderTopology Determines whether the topology is rendered, which is independent
  of the behaviors being active.
```

<a id="sym-674862"></a>

## UMeshTopologySelectionMechanic::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 212 · prototype

```
UE_API void UMeshTopologySelectionMechanic::SetTransform(const FTransform3d & InTargetTransform)
```

[Разбор связанной реализации](symbols-0673.md#sym-672880)

Комментарий исходника

```
Update the location of the mesh after Initialize()
```

<a id="sym-674863"></a>

## UMeshTopologySelectionMechanic::SetMarqueeSelectionUpdateType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 219 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void UMeshTopologySelectionMechanic::SetMarqueeSelectionUpdateType(EMarqueeSelectionUpdateType InType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672881)

<a id="sym-674864"></a>

## UMeshTopologySelectionMechanic::SetSelectionDragToolUpdateType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 225 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void UMeshTopologySelectionMechanic::SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType InType)
```

[Разбор связанной реализации](symbols-0673.md#sym-672882)

Комментарий исходника

```
Sets how/when the selection updates are handled.
```

<a id="sym-674865"></a>

## UMeshTopologySelectionMechanic::SetBasePriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 233 · prototype

```
UE_API void UMeshTopologySelectionMechanic::SetBasePriority(const FInputCapturePriority & Priority)
```

[Разбор связанной реализации](symbols-0673.md#sym-672883)

Комментарий исходника

```
Sets the base priority so that tools can make sure that their own behaviors are higher
priority. The mechanic will not use any priority value higher than this, but it may use
lower if it needs to stagger the priorities of behaviors it uses.
Can be called before or after Setup().
```

<a id="sym-674866"></a>

## UMeshTopologySelectionMechanic::GetPriorityRange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 239 · prototype

```
UE_API TPair<FInputCapturePriority,FInputCapturePriority> UMeshTopologySelectionMechanic::GetPriorityRange() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672884)

Комментарий исходника

```
Gets the current priority range used by behaviors in the mechanic. The returned pair will
have the base (highest) priority as the key, and the lowest priority as the value.
```

<a id="sym-674867"></a>

## UMeshTopologySelectionMechanic::SetShouldSelectEdgeLoopsFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 242 · function

```
void UMeshTopologySelectionMechanic::SetShouldSelectEdgeLoopsFunc(TFunction<bool (void)> Func)
```

Выполняет присваивание ShouldSelectEdgeLoopsFunc из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в ShouldSelectEdgeLoopsFunc значение Func
```

<a id="sym-674868"></a>

## UMeshTopologySelectionMechanic::SetShouldSelectEdgeRingsFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 247 · function

```
void UMeshTopologySelectionMechanic::SetShouldSelectEdgeRingsFunc(TFunction<bool (void)> Func)
```

Выполняет присваивание ShouldSelectEdgeRingsFunc из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в ShouldSelectEdgeRingsFunc значение Func
```

<a id="sym-674869"></a>

## UMeshTopologySelectionMechanic::SetShouldAddToSelectionFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 256 · function

```
void UMeshTopologySelectionMechanic::SetShouldAddToSelectionFunc(TFunction<bool (void)> Func)
```

Выполняет присваивание ShouldAddToSelectionFunc из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в ShouldAddToSelectionFunc значение Func
```

<a id="sym-674870"></a>

## UMeshTopologySelectionMechanic::SetShouldRemoveFromSelectionFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 265 · function

```
void UMeshTopologySelectionMechanic::SetShouldRemoveFromSelectionFunc(TFunction<bool (void)> Func)
```

Выполняет присваивание ShouldRemoveFromSelectionFunc из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 265–268

```
267 Записывает в ShouldRemoveFromSelectionFunc значение Func
```

<a id="sym-674871"></a>

## UMeshTopologySelectionMechanic::NotifyMeshChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 274 · prototype

```
UE_API void UMeshTopologySelectionMechanic::NotifyMeshChanged(bool bTopologyModified)
```

[Разбор связанной реализации](symbols-0673.md#sym-672889)

Комментарий исходника

```
Notify internal data structures that the associated MeshComponent has been modified.
@param bTopologyModified if true, the underlying mesh topology has been changed. This clears the current selection.
```

<a id="sym-674872"></a>

## UMeshTopologySelectionMechanic::TopologyHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 287 · prototype

```
UE_API bool UMeshTopologySelectionMechanic::TopologyHitTest(const FRay & WorldRay,FHitResult & OutHit,FGroupTopologySelection & OutSelection,bool bUseOrthoSettings=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672891)

Комментарий исходника

```
Perform a hit test on the topology using the current selection settings. Note that to work properly,
 the mechanic requires that Render() be called on it, as it needs to cache camera state.
In cases of hitting edges and corners, OutHit contains the following:
  OutHit.FaceIndex: edge or corner id in the topology
  OutHit.ImpactPoint: closest point on the ray to the hit element (Note: not a point on the element!)
  OutHit.Distance: distance along the ray to ImpactPoint
  OutHit.Item: if hit item was an edge, index of the segment within the edge polyline. Otherwise undefined.

@param bUseOrthoSettings If true, the ortho-relevant settings for selection are used (selecting down the view ray, etc)
```

<a id="sym-674873"></a>

## UMeshTopologySelectionMechanic::TopologyHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 288 · prototype

```
UE_API bool UMeshTopologySelectionMechanic::TopologyHitTest(const FRay & WorldRay,FHitResult & OutHit,bool bUseOrthoSettings=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672890)

<a id="sym-674874"></a>

## UMeshTopologySelectionMechanic::GetTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 290 · function

```
TSharedPtr<FMeshTopologySelector,ESPMode::ThreadSafe> UMeshTopologySelectionMechanic::GetTopologySelector()
```

AST · строки 290–290

```
290 Возвращает TopoSelector
```

<a id="sym-674875"></a>

## UMeshTopologySelectionMechanic::UpdateHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 300 · prototype

```
bool UMeshTopologySelectionMechanic::UpdateHighlight(const FRay & WorldRay)
```

Явное объявление · строки 300–300

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-674876"></a>

## UMeshTopologySelectionMechanic::ClearHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 305 · prototype

```
UE_API void UMeshTopologySelectionMechanic::ClearHighlight()
```

[Разбор связанной реализации](symbols-0673.md#sym-672888)

Комментарий исходника

```
Clear current hover-highlight
```

<a id="sym-674877"></a>

## UMeshTopologySelectionMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 316 · prototype

```
bool UMeshTopologySelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

Явное объявление · строки 316–316

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-674878"></a>

## UMeshTopologySelectionMechanic::SetSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 324 · prototype

```
UE_API void UMeshTopologySelectionMechanic::SetSelection(const FGroupTopologySelection & Selection,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0673.md#sym-672895)

Комментарий исходника

```
Replace the current selection with an external selection. 
@warning does not check that the selection is valid!

@param bBroadcast If true, issues an OnSelectionChanged delegate broadcast.
```

<a id="sym-674879"></a>

## UMeshTopologySelectionMechanic::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 329 · prototype

```
UE_API void UMeshTopologySelectionMechanic::ClearSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672896)

Комментарий исходника

```
Clear the current selection.
```

<a id="sym-674880"></a>

## UMeshTopologySelectionMechanic::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 331 · prototype

```
UE_API void UMeshTopologySelectionMechanic::InvertSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672897)

<a id="sym-674881"></a>

## UMeshTopologySelectionMechanic::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 332 · prototype

```
UE_API void UMeshTopologySelectionMechanic::SelectAll()
```

[Разбор связанной реализации](symbols-0673.md#sym-672898)

<a id="sym-674882"></a>

## UMeshTopologySelectionMechanic::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 335 · function

```
void UMeshTopologySelectionMechanic::GrowSelection()
```

Границы Ctags · строки 335–335

```
335 Пустое тело функции.
```

<a id="sym-674883"></a>

## UMeshTopologySelectionMechanic::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 337 · function

```
void UMeshTopologySelectionMechanic::ShrinkSelection()
```

Границы Ctags · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-674884"></a>

## UMeshTopologySelectionMechanic::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 339 · function

```
void UMeshTopologySelectionMechanic::FloodSelection()
```

Границы Ctags · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-674885"></a>

## UMeshTopologySelectionMechanic::ConvertSelectionToBorder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 341 · function

```
void UMeshTopologySelectionMechanic::ConvertSelectionToBorder()
```

Границы Ctags · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-674886"></a>

## UMeshTopologySelectionMechanic::HasSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 346 · prototype

```
UE_API bool UMeshTopologySelectionMechanic::HasSelection() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672894)

Комментарий исходника

```
@return true if the current selection is non-empty
```

<a id="sym-674887"></a>

## UMeshTopologySelectionMechanic::GetActiveSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 351 · function

```
const FGroupTopologySelection & UMeshTopologySelectionMechanic::GetActiveSelection() const
```

Границы Ctags · строки 351–351

```
351 Возвращает PersistentSelection
```

<a id="sym-674888"></a>

## UMeshTopologySelectionMechanic::GetClickedHitPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 357 · prototype

```
UE_API void UMeshTopologySelectionMechanic::GetClickedHitPosition(FVector3d & PositionOut,FVector3d & NormalOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672926)

Комментарий исходника

```
Can be used by in an OnSelectionChanged event to inspect the clicked location (i.e., the
values returned by the UpdateSelection() function when the click happened).
```

<a id="sym-674889"></a>

## UMeshTopologySelectionMechanic::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 363 · prototype

```
UE_API FFrame3d UMeshTopologySelectionMechanic::GetSelectionFrame(bool bWorld,FFrame3d * InitialLocalFrame=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672927)

Комментарий исходника

```
@return The best-guess 3D frame for the current select
@param bWorld if true, local-to-world transform of the target MeshComponent is applied to the frame
```

<a id="sym-674890"></a>

## UMeshTopologySelectionMechanic::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 369 · prototype

```
UE_API FAxisAlignedBox3d UMeshTopologySelectionMechanic::GetSelectionBounds(bool bWorld) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672928)

Комментарий исходника

```
@return Bounding box for the current selection
@param bWorld if true, the box is in world space, otherwise it is in local space of the target MeshComponent
```

<a id="sym-674891"></a>

## UMeshTopologySelectionMechanic::SetShowSelectableCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 371 · prototype

```
UE_API void UMeshTopologySelectionMechanic::SetShowSelectableCorners(bool bShowCorners)
```

[Разбор связанной реализации](symbols-0673.md#sym-672931)

<a id="sym-674892"></a>

## UMeshTopologySelectionMechanic::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 380 · prototype

```
UE_API void UMeshTopologySelectionMechanic::BeginChange()
```

[Разбор связанной реализации](symbols-0673.md#sym-672923)

Комментарий исходника

```
Begin a change record. Internally creates a FCommandChange and initializes it with current state
```

<a id="sym-674893"></a>

## UMeshTopologySelectionMechanic::EndChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 385 · prototype

```
UE_API TUniquePtr<FToolCommandChange> UMeshTopologySelectionMechanic::EndChange()
```

[Разбор связанной реализации](symbols-0673.md#sym-672924)

Комментарий исходника

```
End the active change and return it. Returns empty change if the selection was not modified!
```

<a id="sym-674894"></a>

## UMeshTopologySelectionMechanic::EndChangeAndEmitIfModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 390 · prototype

```
UE_API bool UMeshTopologySelectionMechanic::EndChangeAndEmitIfModified()
```

[Разбор связанной реализации](symbols-0673.md#sym-672925)

Комментарий исходника

```
Ends the active change and emits it via the parent tool, if the selection has been modified.
```

<a id="sym-674895"></a>

## UMeshTopologySelectionMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 393 · prototype

```
UE_API FInputRayHit UMeshTopologySelectionMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672900)

Комментарий исходника

```
IClickBehaviorTarget implementation
```

<a id="sym-674896"></a>

## UMeshTopologySelectionMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 394 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672901)

<a id="sym-674897"></a>

## UMeshTopologySelectionMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 397 · prototype

```
UE_API FInputRayHit UMeshTopologySelectionMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672902)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-674898"></a>

## UMeshTopologySelectionMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 398 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672903)

<a id="sym-674899"></a>

## UMeshTopologySelectionMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 399 · prototype

```
UE_API bool UMeshTopologySelectionMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0673.md#sym-672904)

<a id="sym-674900"></a>

## UMeshTopologySelectionMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 400 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnEndHover()
```

[Разбор связанной реализации](symbols-0673.md#sym-672905)

<a id="sym-674901"></a>

## UMeshTopologySelectionMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 401 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0673.md#sym-672906)

<a id="sym-674902"></a>

## UMeshTopologySelectionMechanic::OnSelectionToolDragStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 405 · prototype

```
void UMeshTopologySelectionMechanic::OnSelectionToolDragStarted()
```

[Разбор связанной реализации](symbols-0673.md#sym-672907)

Комментарий исходника

```
common handling of the selection tools (marquee/lasso)
```

<a id="sym-674903"></a>

## UMeshTopologySelectionMechanic::OnSelectionToolDragFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 406 · prototype

```
void UMeshTopologySelectionMechanic::OnSelectionToolDragFinished()
```

[Разбор связанной реализации](symbols-0673.md#sym-672908)

<a id="sym-674904"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 409 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnDragRectangleStarted()
```

[Разбор связанной реализации](symbols-0673.md#sym-672909)

Комментарий исходника

```
These get bound to marquee mechanic delegates.
```

<a id="sym-674905"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 410 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnDragRectangleChanged(const FCameraRectangle & CurrentRectangle)
```

[Разбор связанной реализации](symbols-0673.md#sym-672910)

<a id="sym-674906"></a>

## UMeshTopologySelectionMechanic::OnDragRectangleFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 411 · prototype

```
UE_API void UMeshTopologySelectionMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

[Разбор связанной реализации](symbols-0673.md#sym-672912)

<a id="sym-674907"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 414 · prototype

```
void UMeshTopologySelectionMechanic::OnPolyLassoStarted()
```

[Разбор связанной реализации](symbols-0673.md#sym-672913)

Комментарий исходника

```
These get bound to lasso mechanic delegates.
```

<a id="sym-674908"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 415 · prototype

```
void UMeshTopologySelectionMechanic::OnPolyLassoChanged(const FCameraPolyLasso & Lasso)
```

[Разбор связанной реализации](symbols-0673.md#sym-672914)

<a id="sym-674909"></a>

## UMeshTopologySelectionMechanic::OnPolyLassoFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 416 · prototype

```
void UMeshTopologySelectionMechanic::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

[Разбор связанной реализации](symbols-0673.md#sym-672917)

<a id="sym-674910"></a>

## UMeshTopologySelectionMechanic::UpdateSelectorEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 418 · prototype

```
void UMeshTopologySelectionMechanic::UpdateSelectorEnabled()
```

[Разбор связанной реализации](symbols-0673.md#sym-672919)

<a id="sym-674911"></a>

## UMeshTopologySelectionMechanic::UpdateMarqueeEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 420 · prototype

```
UE_API void UMeshTopologySelectionMechanic::UpdateMarqueeEnabled()
```

[Разбор связанной реализации](symbols-0673.md#sym-672920)

<a id="sym-674912"></a>

## UMeshTopologySelectionMechanic::UpdateLassoEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 421 · prototype

```
UE_API void UMeshTopologySelectionMechanic::UpdateLassoEnabled()
```

[Разбор связанной реализации](symbols-0673.md#sym-672921)

<a id="sym-674913"></a>

## UMeshTopologySelectionMechanic::IsCurrentlyMarqueeDragging

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 441 · function

```
bool UMeshTopologySelectionMechanic::IsCurrentlyMarqueeDragging()
```

AST · строки 441–441

```
441 Возвращает bCurrentlyMarqueeDragging
```

<a id="sym-674914"></a>

## UMeshTopologySelectionMechanic::RenderMarquee

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 446 · prototype

```
UE_API void UMeshTopologySelectionMechanic::RenderMarquee(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0673.md#sym-672922)

Комментарий исходника

```
Render only the MarqueeMechanic, without rendering the current selection
```

<a id="sym-674915"></a>

## UMeshTopologySelectionMechanic::SetShowEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 451 · function

```
void UMeshTopologySelectionMechanic::SetShowEdges(const bool bRenderEdges)
```

Выполняет присваивание bShowEdges из bRenderEdges. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 451–451

```
451 Записывает в bShowEdges значение bRenderEdges
```

<a id="sym-674916"></a>

## UMeshTopologySelectionMechanic::__anonb530bdc30102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 505 · function

```
UMeshTopologySelectionMechanic::__anonb530bdc30102()
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — []
505 Возвращает true
```

<a id="sym-674917"></a>

## UMeshTopologySelectionMechanic::__anonb530bdc30202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 510 · function

```
UMeshTopologySelectionMechanic::__anonb530bdc30202()
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — []
510 Возвращает true
```

<a id="sym-674918"></a>

## UMeshTopologySelectionMechanic::__anonb530bdc30302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 512 · function

```
UMeshTopologySelectionMechanic::__anonb530bdc30302()
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [this]
512 Возвращает bShiftToggle
```

<a id="sym-674919"></a>

## UMeshTopologySelectionMechanic::__anonb530bdc30402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 513 · function

```
UMeshTopologySelectionMechanic::__anonb530bdc30402()
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [this]
513 Возвращает bCtrlToggle
```

<a id="sym-674920"></a>

## UMeshTopologySelectionMechanic::HandleRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 521 · prototype

```
UE_API void UMeshTopologySelectionMechanic::HandleRectangleChanged(const FCameraRectangle & InRectangle)
```

[Разбор связанной реализации](symbols-0673.md#sym-672892)

Комментарий исходника

```
Calls actual selection using the input marquee rectangle. *
```

<a id="sym-674921"></a>

## UMeshTopologySelectionMechanic::HandleLassoChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 523 · prototype

```
void UMeshTopologySelectionMechanic::HandleLassoChanged(const FCameraPolyLasso & InLasso)
```

[Разбор связанной реализации](symbols-0673.md#sym-672918)

<a id="sym-674922"></a>

## UMeshTopologySelectionMechanic::GetTopoSelectorSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 531 · prototype

```
UE_API FGroupTopologySelector::FSelectionSettings UMeshTopologySelectionMechanic::GetTopoSelectorSettings(bool bUseOrthoSettings=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672893)

Комментарий исходника

```
Get the topology selector settings to use given the current selection settings.

@param bUseOrthoSettings If true, the topology selector will be configured to use ortho settings,
 which are generally different to allow for selection of projected elements, etc.
```

<a id="sym-674923"></a>

## FMeshTopologySelectionMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 588 · prototype

```
UE_API void FMeshTopologySelectionMechanicSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672932)

<a id="sym-674924"></a>

## FMeshTopologySelectionMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 589 · prototype

```
UE_API void FMeshTopologySelectionMechanicSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0673.md#sym-672933)

<a id="sym-674925"></a>

## FMeshTopologySelectionMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelectionMechanic.h, строка 590 · prototype

```
UE_API FString FMeshTopologySelectionMechanicSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0673.md#sym-672934)

<a id="sym-674926"></a>

## FTopologyProvider::~FTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 40 · prototype

```
FTopologyProvider::~FTopologyProvider()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674927"></a>

## FTopologyProvider::GetNumCorners

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 42 · prototype

```
int FTopologyProvider::GetNumCorners() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674928"></a>

## FTopologyProvider::GetCornerVertexID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 43 · prototype

```
int FTopologyProvider::GetCornerVertexID(int CornerID) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674929"></a>

## FTopologyProvider::GetNumEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 45 · prototype

```
int FTopologyProvider::GetNumEdges() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674930"></a>

## FTopologyProvider::GetEdgePolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 46 · prototype

```
void FTopologyProvider::GetEdgePolyline(int EdgeID,FPolyline3d & OutPolyline) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674931"></a>

## FTopologyProvider::FindGroupEdgeID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 47 · prototype

```
int FTopologyProvider::FindGroupEdgeID(int MeshEdgeID) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674932"></a>

## FTopologyProvider::GetGroupEdgeEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 49 · prototype

```
const TArray<int> & FTopologyProvider::GetGroupEdgeEdges(int GroupEdgeID) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674933"></a>

## FTopologyProvider::GetGroupEdgeVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 50 · prototype

```
const TArray<int> & FTopologyProvider::GetGroupEdgeVertices(int GroupEdgeID) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674934"></a>

## FTopologyProvider::GetNumGroups

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 52 · prototype

```
int FTopologyProvider::GetNumGroups() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674935"></a>

## FTopologyProvider::GetGroupIDAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 53 · prototype

```
int FTopologyProvider::GetGroupIDAt(int GroupIndex) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674936"></a>

## FTopologyProvider::GetGroupIDForTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 54 · prototype

```
int FTopologyProvider::GetGroupIDForTriangle(int TriangleID) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674937"></a>

## FTopologyProvider::ForGroupSetEdges

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 56 · prototype

```
void FTopologyProvider::ForGroupSetEdges(const TSet<int32> & GroupIDs,const TFunction<void (int EdgeID)> & EdgeFunc) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674938"></a>

## FTopologyProvider::GetSelectionFrame

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 58 · prototype

```
FFrame3d FTopologyProvider::GetSelectionFrame(const FGroupTopologySelection & Selection,FFrame3d * InitialLocalFrame=nullptr) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674939"></a>

## FTopologyProvider::GetSelectionBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 59 · prototype

```
FAxisAlignedBox3d FTopologyProvider::GetSelectionBounds(const FGroupTopologySelection & Selection,TFunctionRef<FVector3d (const FVector3d &)> TransformFunc) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674940"></a>

## FMeshTopologySelector::~FMeshTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 83 · prototype

```
FMeshTopologySelector::~FMeshTopologySelector()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-674941"></a>

## FMeshTopologySelector::FMeshTopologySelector

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 125 · prototype

```
UE_API FMeshTopologySelector::FMeshTopologySelector()
```

[Разбор связанной реализации](symbols-0673.md#sym-672939)

<a id="sym-674942"></a>

## FMeshTopologySelector::SetSpatialSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 132 · function

```
void FMeshTopologySelector::SetSpatialSource(TFunction<FDynamicMeshAABBTree3 * (void)> GetSpatialFunc)
```

Выполняет присваивание GetSpatial из GetSpatialFunc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в GetSpatial значение GetSpatialFunc
```

<a id="sym-674943"></a>

## FMeshTopologySelector::Invalidate

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 142 · prototype

```
UE_API void FMeshTopologySelector::Invalidate(bool bTopologyDeformed,bool bTopologyModified)
```

[Разбор связанной реализации](symbols-0673.md#sym-672942)

Комментарий исходника

```
Notify the Selector that the mesh has changed. 
@param bTopologyDeformed if this is true, the mesh vertices have been moved so we need to update bounding boxes/etc
@param bTopologyModified if this is true, topology has changed and we need to rebuild spatial data structures from scratch
```

<a id="sym-674944"></a>

## FMeshTopologySelector::GetGeometrySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 147 · prototype

```
UE_API const FGeometrySet3 & FMeshTopologySelector::GetGeometrySet()
```

[Разбор связанной реализации](symbols-0673.md#sym-672943)

Комментарий исходника

```
@return the internal GeometrySet. This does lazy updating of the GeometrySet, so this function may take some time.
```

<a id="sym-674945"></a>

## FMeshTopologySelector::FindSelectedElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 163 · prototype

```
UE_API bool FMeshTopologySelector::FindSelectedElement(const FSelectionSettings & Settings,const FRay3d & Ray,FGroupTopologySelection & ResultOut,FVector3d & SelectedPositionOut,FVector3d & SelectedNormalOut,int32 * EdgeSegmentIdOut=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672944)

Комментарий исходника

```
Find which element was selected for a given ray.

@param Settings settings that determine what can be selected.
@param Ray hit-test ray
@param ResultOut resulting selection. Will not be cleared before use. At most one of the Groups/Corners/Edges
 members will be added to.
@param SelectedPositionOut The point on the ray nearest to the selected element
@param SelectedNormalOut the normal at that point if ResultOut contains a selected face, otherwise uninitialized
@param EdgeSegmentIdOut When not null, if the selected element is a group edge, the segment id of the segment
  that was actually clicked within the edge polyline will be stored here.

@return true if something was selected
```

<a id="sym-674946"></a>

## FMeshTopologySelector::FindSelectedElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 184 · prototype

```
UE_API bool FMeshTopologySelector::FindSelectedElement(const FSelectionSettings & Settings,const FCameraRectangle & CameraRectangle,FTransform3d TargetTransform,FGroupTopologySelection & ResultOut,TMap<int32,bool> * TriIsOccludedCache=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672953)

Комментарий исходника

```
Given a camera rectangle (from a marquee selection) gives the corners/edges/groups that are contained in
the rectangle. Only selects one of the types, and prefers corners to edges to groups.

For group edges, occlusion is checked at endpoints, and if either is occluded, the edge is considered occluded.
For faces, occlusion is checked at triangle centroids.

@param Settings Settings that determine what is selected and whether occlusion is tested.
@param CameraRectangle The camera rectangle.
@param TargetTransform Transform from points to world space, since the rectangle is in world space.
@param ResultOut Output selection (cleared before use).
@param TriIsOccludedCache Cached values of whether a given Tid has an occluded centroid, since occlusion 
 values will stay the same if the rectangle is resized as long as the camera is not moved. This should
 be used when doing occlusion-based marquee face selection on meshes with many triangles, because the 
 occlusion checks are expensive.

@return true if something was selected.
```

<a id="sym-674947"></a>

## FMeshTopologySelector::FindSelectedElement

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 206 · prototype

```
UE_API bool FMeshTopologySelector::FindSelectedElement(const FSelectionSettings & Settings,const FCameraPolyLasso & CameraLasso,FTransform3d TargetTransform,FGroupTopologySelection & ResultOut,TMap<int32,bool> * TriIsOccludedCache=nullptr)
```

[Разбор связанной реализации](symbols-0673.md#sym-672959)

Комментарий исходника

```
Given a camera lasso (from a lasso selection) gives the corners/edges/groups that are contained in
the closed lasso curve. Only selects one of the types, and prefers corners to edges to groups.

For group edges, occlusion is checked at endpoints, and if either is occluded, the edge is considered occluded.
For faces, occlusion is checked at triangle centroids.

@param Settings Settings that determine what is selected and whether occlusion is tested.
@param CameraLasso The camera lasso .
@param TargetTransform Transform from points to world space, since the rectangle is in world space.
@param ResultOut Output selection (cleared before use).
@param TriIsOccludedCache Cached values of whether a given Tid has an occluded centroid, since occlusion
 values will stay the same if the rectangle is resized as long as the camera is not moved. This should
 be used when doing occlusion-based marquee face selection on meshes with many triangles, because the
 occlusion checks are expensive.

@return true if something was selected.
```

<a id="sym-674948"></a>

## FMeshTopologySelector::DrawSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 221 · prototype

```
void FMeshTopologySelector::DrawSelection(const FGroupTopologySelection & Selection,FToolDataVisualizer * Renderer,const FViewCameraState * CameraState,ECornerDrawStyle CornerDrawStyle=ECornerDrawStyle::Point)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-674949"></a>

## FMeshTopologySelector::GetTopologyProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 223 · function

```
const FTopologyProvider * FMeshTopologySelector::GetTopologyProvider()
```

Возвращает результат TopologyProvider.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает TopologyProvider.Get()
```

<a id="sym-674950"></a>

## FMeshTopologySelector::DoCornerBasedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 244 · prototype

```
UE_API bool FMeshTopologySelector::DoCornerBasedSelection(const FSelectionSettings & Settings,const FRay3d & Ray,FDynamicMeshAABBTree3 * Spatial,const FGeometrySet3 & TopoSpatial,FGroupTopologySelection & ResultOut,FVector3d & SelectedPositionOut,int32 * EdgeSegmentIdOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672946)

<a id="sym-674951"></a>

## FMeshTopologySelector::DoEdgeBasedSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/MeshTopologySelector.h, строка 247 · prototype

```
UE_API bool FMeshTopologySelector::DoEdgeBasedSelection(const FSelectionSettings & Settings,const FRay3d & Ray,FDynamicMeshAABBTree3 * Spatial,const FGeometrySet3 & TopoSpatial,FGroupTopologySelection & ResultOut,FVector3d & SelectedPositionOut,int32 * EdgeSegmentIdOut) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672948)

<a id="sym-674952"></a>

## PREDECLARE_USE_GEOMETRY_STRUCT

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 12 · prototype

```
PREDECLARE_USE_GEOMETRY_STRUCT(FGroupTopologySelection)
```

[Одноимённые определения макроса](macros.md#macro-1655)

<a id="sym-674953"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 13 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674954"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 14 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FCompactMaps)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674955"></a>

## FGenericMeshSelection::GetGroupIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 74 · function

```
const TArray<int32> & FGenericMeshSelection::GetGroupIDs() const
```

Границы Ctags · строки 74–74

```
74 Возвращает FaceIDs
```

<a id="sym-674956"></a>

## FGenericMeshSelection::IsEmpty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 77 · function

```
bool FGenericMeshSelection::IsEmpty() const
```

AST · строки 77–80

```
79 Возвращает VertexIDs.IsEmpty() && EdgeIDs.IsEmpty() && FaceIDs.IsEmpty()
```

<a id="sym-674957"></a>

## FGenericMeshSelection::HasRenderableLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 83 · function

```
bool FGenericMeshSelection::HasRenderableLines() const
```

AST · строки 83–83

```
83 Возвращает RenderEdges.Num() > 0
```

<a id="sym-674958"></a>

## FGenericMeshSelection::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PersistentMeshSelection.h, строка 86 · function

```
bool FGenericMeshSelection::operator ==(const FGenericMeshSelection & Other) const
```

AST · строки 86–93

```
88 Возвращает SourceComponent == Other.SourceComponent && TopologyType == Other.TopologyType && VertexIDs == Other.VertexIDs && EdgeIDs == Other.EdgeIDs && FaceIDs == Other.FaceIDs
```

<a id="sym-674959"></a>

## UPolygonSelectionMechanicProperties::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 21 · prototype

```
UE_API void UPolygonSelectionMechanicProperties::GrowSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672967)

Комментарий исходника

```
Grow current selection. If selection is empty, nothing happens
```

<a id="sym-674960"></a>

## UPolygonSelectionMechanicProperties::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 25 · prototype

```
UE_API void UPolygonSelectionMechanicProperties::ShrinkSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672968)

Комментарий исходника

```
Shrink current selection. If selection is empty, nothing happens
```

<a id="sym-674961"></a>

## UPolygonSelectionMechanicProperties::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 29 · prototype

```
UE_API void UPolygonSelectionMechanicProperties::FloodSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672969)

Комментарий исходника

```
Expands selection to encompass connected components.
```

<a id="sym-674962"></a>

## UPolygonSelectionMechanicProperties::ConvertToBorder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 33 · prototype

```
UE_API void UPolygonSelectionMechanicProperties::ConvertToBorder()
```

[Разбор связанной реализации](symbols-0673.md#sym-672970)

Комментарий исходника

```
Converts selection to a vertex/corner selection of just the boundary vertices/corners.
```

<a id="sym-674963"></a>

## UPolygonSelectionMechanicProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 35 · function

```
void UPolygonSelectionMechanicProperties::Initialize(UPolygonSelectionMechanic * MechanicIn)
```

Выполняет присваивание Mechanic из MechanicIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Mechanic значение MechanicIn
```

<a id="sym-674964"></a>

## UPolygonSelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 53 · prototype

```
UE_API void UPolygonSelectionMechanic::Initialize(const FDynamicMesh3 * Mesh,FTransform3d TargetTransform,UWorld * World,const FGroupTopology * Topology,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672971)

<a id="sym-674965"></a>

## UPolygonSelectionMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 60 · prototype

```
UE_API void UPolygonSelectionMechanic::Initialize(UDynamicMeshComponent * MeshComponent,const FGroupTopology * Topology,TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialSourceFunc)
```

[Разбор связанной реализации](symbols-0673.md#sym-672972)

<a id="sym-674966"></a>

## UPolygonSelectionMechanic::CreateProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 64 · prototype

```
UE_API UMeshTopologySelectionMechanicProperties * UPolygonSelectionMechanic::CreateProperties()
```

[Разбор связанной реализации](symbols-0673.md#sym-672973)

<a id="sym-674967"></a>

## UPolygonSelectionMechanic::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 72 · prototype

```
UE_API void UPolygonSelectionMechanic::GrowSelection(bool bAsTriangleTopology)
```

[Разбор связанной реализации](symbols-0673.md#sym-672979)

Комментарий исходника

```
Expands selection at the borders.

@param bAsTriangleTopology Can be set true if the topology type is FTriangleGroupTopology, to
 perform the operation a bit more efficiently by using the mesh topology directly.
```

<a id="sym-674968"></a>

## UPolygonSelectionMechanic::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 79 · prototype

```
UE_API void UPolygonSelectionMechanic::ShrinkSelection(bool bAsTriangleTopology)
```

[Разбор связанной реализации](symbols-0673.md#sym-672982)

Комментарий исходника

```
Shrinks selection at the borders.

@param bAsTriangleTopology Can be set true if the topology type is FTriangleGroupTopology, to
 perform the operation a bit more efficiently by using the mesh topology directly.
```

<a id="sym-674969"></a>

## UPolygonSelectionMechanic::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 87 · prototype

```
UE_API void UPolygonSelectionMechanic::InvertSelection(bool bAsTriangleTopology)
```

[Разбор связанной реализации](symbols-0673.md#sym-672985)

Комментарий исходника

```
Invert selection

@param bAsTriangleTopology Can be set true if the topology type is FTriangleGroupTopology, to
 perform the operation a bit more efficiently by using the mesh topology directly.
```

<a id="sym-674970"></a>

## UPolygonSelectionMechanic::ConvertSelectionToBorderVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 95 · prototype

```
UE_API void UPolygonSelectionMechanic::ConvertSelectionToBorderVertices(bool bAsTriangleTopology)
```

[Разбор связанной реализации](symbols-0673.md#sym-672988)

Комментарий исходника

```
Converts selection to a vertex/corner selection of just the boundary vertices/corners

@param bAsTriangleTopology Can be set true if the topology type is FTriangleGroupTopology, to
 perform the operation a bit more efficiently by using the mesh topology directly.
```

<a id="sym-674971"></a>

## UPolygonSelectionMechanic::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 100 · prototype

```
UE_API void UPolygonSelectionMechanic::FloodSelection()
```

[Разбор связанной реализации](symbols-0673.md#sym-672990)

Комментарий исходника

```
Expands selection to encompass connected components.
```

<a id="sym-674972"></a>

## UPolygonSelectionMechanic::UpdateHighlight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 103 · prototype

```
UE_API bool UPolygonSelectionMechanic::UpdateHighlight(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0673.md#sym-672994)

Комментарий исходника

```
UMeshTopologySelectionMechanic
```

<a id="sym-674973"></a>

## UPolygonSelectionMechanic::UpdateSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 104 · prototype

```
UE_API bool UPolygonSelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672995)

<a id="sym-674974"></a>

## UPolygonSelectionMechanic::GetSelection_AsGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 109 · prototype

```
UE_API void UPolygonSelectionMechanic::GetSelection_AsGroupTopology(UE::Geometry::FGeometrySelection & SelectionOut,const FCompactMaps * CompactMapsToApply=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672974)

Комментарий исходника

```
Convert the Active Selection to a PolyGroup-topology FGeometrySelection, with optional CompactMaps
```

<a id="sym-674975"></a>

## UPolygonSelectionMechanic::GetSelection_AsTriangleTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 114 · prototype

```
UE_API void UPolygonSelectionMechanic::GetSelection_AsTriangleTopology(UE::Geometry::FGeometrySelection & SelectionOut,const FCompactMaps * CompactMapsToApply=nullptr) const
```

[Разбор связанной реализации](symbols-0673.md#sym-672975)

Комментарий исходника

```
Convert the Active Selection to a Triangle-topology FGeometrySelection, with optional CompactMaps
```

<a id="sym-674976"></a>

## UPolygonSelectionMechanic::SetSelection_AsGroupTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 120 · prototype

```
UE_API void UPolygonSelectionMechanic::SetSelection_AsGroupTopology(const UE::Geometry::FGeometrySelection & Selection,const bool bBroadcastSelectionChanged=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672976)

Комментарий исходника

```
Initialize the Active Selection based on the provided PolyGroup-topology FGeometrySelection
```

<a id="sym-674977"></a>

## UPolygonSelectionMechanic::SetSelection_AsTriangleTopology

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 125 · prototype

```
UE_API void UPolygonSelectionMechanic::SetSelection_AsTriangleTopology(const UE::Geometry::FGeometrySelection & Selection,const bool bBroadcastSelectionChanged=false)
```

[Разбор связанной реализации](symbols-0673.md#sym-672977)

Комментарий исходника

```
Initialize the Active Selection based on the provided Triangle-topology FGeometrySelection
```

<a id="sym-674978"></a>

## UPolygonSelectionMechanic::ExecuteActionThroughGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/PolygonSelectionMechanic.h, строка 134 · prototype

```
bool UPolygonSelectionMechanic::ExecuteActionThroughGeometrySelection(bool bAsTriangleTopology,const FText & TransactionName,TFunctionRef<bool (UE::Geometry::FGeometrySelection & SelectionToModifyInPlace)> SelectionProcessor)
```

[Разбор связанной реализации](symbols-0673.md#sym-672978)

Комментарий исходника

```
Helper to execute selection actions through existing geometry selection code.
```

<a id="sym-674979"></a>

## FSelectClickedAction::DoRayCast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectClickedAction.h, строка 17 · prototype

```
FInputRayHit FSelectClickedAction::DoRayCast(const FInputDeviceRay & ClickPos,bool callbackOnHit)
```

[Разбор связанной реализации](symbols-0673.md#sym-672996)

<a id="sym-674980"></a>

## FSelectClickedAction::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectClickedAction.h, строка 34 · function

```
FInputRayHit FSelectClickedAction::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 34–41

```
36 Если (ExternalCanClickPredicate && ExternalCanClickPredicate() == false)
38   Возвращает FInputRayHit()
40 Возвращает DoRayCast(ClickPos, false)
```

<a id="sym-674981"></a>

## FSelectClickedAction::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectClickedAction.h, строка 43 · function

```
void FSelectClickedAction::OnClicked(const FInputDeviceRay & ClickPos)
```

Передаёт управление DoRayCast с аргументами ClickPos, true. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает DoRayCast(ClickPos, true)
```

<a id="sym-674982"></a>

## FSelectClickedAction::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectClickedAction.h, строка 49 · function

```
void FSelectClickedAction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 49–55

```
51 Если (ModifierID == ShiftModifier)
53   Записывает в bShiftModifierToggle значение bIsOn
```

<a id="sym-674983"></a>

## UGeometrySelectionEditCommandArguments::IsSelectionEmpty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 21 · function

```
bool UGeometrySelectionEditCommandArguments::IsSelectionEmpty() const
```

AST · строки 21–24

```
23 Возвращает SelectionHandle.Selection == nullptr || SelectionHandle.Selection->IsEmpty()
```

<a id="sym-674984"></a>

## UGeometrySelectionEditCommandArguments::IsMatchingType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 26 · function

```
bool UGeometrySelectionEditCommandArguments::IsMatchingType(FGeometryIdentifier::ETargetType TargetType,FGeometryIdentifier::EObjectType EngineType) const
```

AST · строки 26–30

```
28 Возвращает SelectionHandle.Identifier.TargetType == TargetType || SelectionHandle.Identifier.ObjectType == EngineType
```

<a id="sym-674985"></a>

## UGeometrySelectionEditCommand::AllowEmptySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 54 · function

```
bool UGeometrySelectionEditCommand::AllowEmptySelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-674986"></a>

## UGeometrySelectionEditCommand::IsModifySelectionCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 55 · function

```
bool UGeometrySelectionEditCommand::IsModifySelectionCommand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-674987"></a>

## UGeometrySelectionEditCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 57 · function

```
bool UGeometrySelectionEditCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * SelectionArgs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-674988"></a>

## UGeometrySelectionEditCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 62 · function

```
void UGeometrySelectionEditCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments,UInteractiveCommandResult ** Result=nullptr)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-674989"></a>

## UGeometrySelectionEditCommand::CanExecuteCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 71 · function

```
bool UGeometrySelectionEditCommand::CanExecuteCommand(UInteractiveCommandArguments * Arguments)
```

AST · строки 71–79

```
73 Объявляет — UGeometrySelectionEditCommandArguments* SelectionArgs = Cast<UGeometrySelectionEditCommandArguments>(Arguments);
74 Если (SelectionArgs && (SelectionArgs->IsSelectionEmpty() == false || AllowEmptySelection()) )
76   Возвращает CanExecuteCommandForSelection(SelectionArgs)
78 Возвращает false
```

<a id="sym-674990"></a>

## UGeometrySelectionEditCommand::ExecuteCommand

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/SelectionEditInteractiveCommand.h, строка 81 · function

```
void UGeometrySelectionEditCommand::ExecuteCommand(UInteractiveCommandArguments * Arguments,UInteractiveCommandResult ** Result=nullptr)
```

AST · строки 81–88

```
83 Объявляет — UGeometrySelectionEditCommandArguments* SelectionArgs = Cast<UGeometrySelectionEditCommandArguments>(Arguments);
84 Если ( SelectionArgs && (SelectionArgs->IsSelectionEmpty() == false || AllowEmptySelection()) )
86   Вызывает ExecuteCommandForSelection(SelectionArgs, Result)
```

<a id="sym-674991"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 13 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674992"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 14 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FCompactMaps)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-674993"></a>

## UE::Geometry::HaveAvailableGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 26 · prototype

```
bool UE::Geometry::HaveAvailableGeometrySelection(const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-0673.md#sym-672997)

Комментарий исходника

```
@return true if there is currently any geometry selection available in the SceneState
```

<a id="sym-674994"></a>

## UE::Geometry::GetCurrentGeometrySelectionForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 33 · prototype

```
bool UE::Geometry::GetCurrentGeometrySelectionForTarget(const FToolBuilderState & SceneState,UToolTarget * Target,FGeometrySelection & SelectionOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672998)

Комментарий исходника

```
Given a FToolBuilderState, find an available FGeometrySelection for the given ToolTarget (via the UGeometrySelectionManager in the ContextObjectStore)
@param SelectionOut non-empty selection will be returned here
@return true if a non-empty selection was found
```

<a id="sym-674995"></a>

## UE::Geometry::GetCurrentGeometrySelectionForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 41 · prototype

```
bool UE::Geometry::GetCurrentGeometrySelectionForTarget(UInteractiveToolManager * ToolManager,UToolTarget * Target,FGeometrySelection & SelectionOut)
```

[Разбор связанной реализации](symbols-0673.md#sym-672999)

Комментарий исходника

```
Find an available FGeometrySelection for the given ToolTarget (via the UGeometrySelectionManager in the ContextObjectStore)
@param SelectionOut non-empty selection will be returned here
@return true if a non-empty selection was found
```

<a id="sym-674996"></a>

## UE::Geometry::GetCurrentSelectionWorldFrameBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 52 · prototype

```
bool UE::Geometry::GetCurrentSelectionWorldFrameBounds(const FToolBuilderState & SceneState,FFrame3d & OutWorldFrame,FAxisAlignedBox3d & OutWorldBounds,bool & bOutIsElementSelection)
```

[Разбор связанной реализации](symbols-0673.md#sym-673000)

Комментарий исходника

```
Find the frame and bounds representative of the current selection, if there is one.
@param SceneState				Scene state info, including current selection
@param OutWorldFrame				Frame centered on the current selection and (when sensible) aligned to the selected elements
@param OutWorldBounds			Bounds of the current selection
@param bOutIsElementSelection	Whether the selection is a mesh element selection, or a regular editor/actor selection
@return	true if a selection was found, false otherwise.
```

<a id="sym-674997"></a>

## UE::Geometry::SetToolOutputGeometrySelectionForTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 60 · prototype

```
bool UE::Geometry::SetToolOutputGeometrySelectionForTarget(UInteractiveTool * Tool,UToolTarget * Target,const FGeometrySelection & OutputSelection)
```

[Разбор связанной реализации](symbols-0674.md#sym-673001)

Комментарий исходника

```
Allow a Tool to return an "output" FGeometrySelection for the given ToolTarget (presumably on Tool Shutdown)
Target must be an "active" selection target in the current UGeometrySelectionManager.
This function will emit a selection-change transaction and should in most cases be nested inside a tool-shutdown transaction.
@return true if the selection could be set, ie Target was valid
```

<a id="sym-674998"></a>

## UE::Geometry::FMeshEdgesFromTriangleSubIndices::InitializeFromEdgeIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 79 · function

```
void UE::Geometry::FMeshEdgesFromTriangleSubIndices::InitializeFromEdgeIDs(const FDynamicMesh3 & Mesh,const EidContainerType & Eids)
```

AST · строки 79–91

```
81 Вызывает EdgeTriIndexPairs.Reset(Eids.Num())
82 Перебор — for (int32 Eid : Eids)
84   Если (ensure(Mesh.IsEdge(Eid)))
86     Объявляет — int32 Tid = Mesh.GetEdgeT(Eid).A;
87     Объявляет — FIndex3i TriEids = Mesh.GetTriEdges(Tid);
88     Вызывает EdgeTriIndexPairs.Add(TPair<int32, int8>(Tid, IndexUtil::FindTriIndex(Eid, TriEids)))
```

<a id="sym-674999"></a>

## UE::Geometry::FMeshEdgesFromTriangleSubIndices::GetEdgeIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 94 · function

```
void UE::Geometry::FMeshEdgesFromTriangleSubIndices::GetEdgeIDs(const FDynamicMesh3 & Mesh,EidContainerType & EidsOut)
```

AST · строки 94–107

```
97 Вызывает EidsOut.Reset()
98 Перебор — for (const TPair<int32, int8>& VidPair : EdgeTriIndexPairs)
100   Если (ensure(Mesh.IsTriangle(VidPair.Key)))
102     Объявляет — int32 Eid = Mesh.GetTriEdges(VidPair.Key)[VidPair.Value];
103     Вызывает checkSlow(Eid != IndexConstants::InvalidID)
104     Вызывает EidsOut.Add(Eid)
```

<a id="sym-675000"></a>

## UE::Geometry::FMeshEdgesFromTriangleSubIndices::IsEmpty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Public/Selection/StoredMeshSelectionUtil.h, строка 109 · function

```
bool UE::Geometry::FMeshEdgesFromTriangleSubIndices::IsEmpty() const
```

Возвращает результат EdgeTriIndexPairs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает EdgeTriIndexPairs.IsEmpty()
```

