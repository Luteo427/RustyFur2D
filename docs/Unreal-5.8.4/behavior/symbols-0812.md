# Записи 811001–812000

[По модулям](README.md) · [Предыдущий том](symbols-0811.md) · [Следующий том](symbols-0813.md)

<a id="sym-811001"></a>

## FDisplayClusterScenePreviewProxyManager::GetProxyRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 36 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::GetProxyRootActor(int32 RendererId) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810994)

Комментарий исходника

```
Get the DCRA proxy for the renderer by id.

@param RendererId - ID of renderer that uses this DCRA

@return - A reference to the RootActor proxy, if it exists, or nullptr.

Note: You must call SetSceneRootActorForRenderer() for the renderer and the root actor being used before using this function.
```

<a id="sym-811002"></a>

## FDisplayClusterScenePreviewProxyManager::GetSceneRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 46 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::GetSceneRootActor(int32 RendererId) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810995)

Комментарий исходника

```
Get the DCRA in scene used to create a proxy for the renderer by id.

@param RendererId - ID of renderer that uses this DCRA

@return - A reference to the RootActor in scene, if it exists, or nullptr.

Note: You must call SetSceneRootActorForRenderer() for the renderer and the root actor being used before using this function.
```

<a id="sym-811003"></a>

## FDisplayClusterScenePreviewProxyManager::TickPreviewWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 49 · prototype

```
void FDisplayClusterScenePreviewProxyManager::TickPreviewWorld(float DeltaTime)
```

[Разбор связанной реализации](symbols-0811.md#sym-810988)

Комментарий исходника

```
Run the Tick() function for the preview world.
```

<a id="sym-811004"></a>

## FDisplayClusterScenePreviewProxyManager::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 52 · prototype

```
void FDisplayClusterScenePreviewProxyManager::Release()
```

[Разбор связанной реализации](symbols-0811.md#sym-810983)

Комментарий исходника

```
Release all internal data.
```

<a id="sym-811005"></a>

## FDisplayClusterScenePreviewProxyManager::OnTick

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 56 · prototype

```
void FDisplayClusterScenePreviewProxyManager::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0811.md#sym-810989)

Комментарий исходника

```
This function calls Tick() for a preview world with proxy root actors, which triggers rendering of previews for them.
```

<a id="sym-811006"></a>

## FDisplayClusterScenePreviewProxyManager::CreatePreviewWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 57 · prototype

```
void FDisplayClusterScenePreviewProxyManager::CreatePreviewWorld()
```

[Разбор связанной реализации](symbols-0811.md#sym-810984)

<a id="sym-811007"></a>

## FDisplayClusterScenePreviewProxyManager::DestroyPreviewWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 58 · prototype

```
void FDisplayClusterScenePreviewProxyManager::DestroyPreviewWorld()
```

[Разбор связанной реализации](symbols-0811.md#sym-810985)

<a id="sym-811008"></a>

## FDisplayClusterScenePreviewProxyManager::CreateRootActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 61 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::CreateRootActorProxy(int32 RendererId,ADisplayClusterRootActor * SceneRootActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810990)

Комментарий исходника

```
Create RootActor proxy.
```

<a id="sym-811009"></a>

## FDisplayClusterScenePreviewProxyManager::DestroyRootActorProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 63 · prototype

```
void FDisplayClusterScenePreviewProxyManager::DestroyRootActorProxy(ADisplayClusterRootActor * ProxyRootActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810992)

<a id="sym-811010"></a>

## FDisplayClusterScenePreviewProxyManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 66 · prototype

```
void FDisplayClusterScenePreviewProxyManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0811.md#sym-810986)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-811011"></a>

## FDisplayClusterScenePreviewProxyManager::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 67 · prototype

```
FString FDisplayClusterScenePreviewProxyManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810987)

<a id="sym-811012"></a>

## FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetProxyRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 75 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetProxyRootActor() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810997)

Комментарий исходника

```
Get value from the ProxyRootActorWeakPtr variable.
```

<a id="sym-811013"></a>

## FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetSceneRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 78 · prototype

```
ADisplayClusterRootActor * FDisplayClusterScenePreviewProxyManager::FRendererProxy::GetSceneRootActor() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810998)

Комментарий исходника

```
Get value from the SceneRootActorWeakPtr variable.
```

<a id="sym-811014"></a>

## FDisplayClusterScenePreviewProxyManager::FRendererProxy::TickProxyRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Private/DisplayClusterScenePreviewProxyManager.h, строка 81 · prototype

```
void FDisplayClusterScenePreviewProxyManager::FRendererProxy::TickProxyRootActor() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810996)

Комментарий исходника

```
Update ProxyRootActor.
```

<a id="sym-811015"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 47 · prototype

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates(const FVector & CartesianPosition)
```

[Разбор связанной реализации](symbols-0811.md#sym-810825)

Комментарий исходника

```
Constructors
```

<a id="sym-811016"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 48 · prototype

```
FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::FSphericalCoordinates()
```

[Разбор связанной реализации](symbols-0811.md#sym-810826)

<a id="sym-811017"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::AsCartesian

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 51 · prototype

```
FVector FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::AsCartesian() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810827)

Комментарий исходника

```
Return equivalent cartesian coordinates
```

<a id="sym-811018"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator +

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 54 · prototype

```
FSphericalCoordinates FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator +(FSphericalCoordinates const & Other) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810828)

Комментарий исходника

```
Addition operator
```

<a id="sym-811019"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator -

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 57 · prototype

```
FSphericalCoordinates FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::operator -(FSphericalCoordinates const & Other) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810829)

Комментарий исходника

```
Subtraction operator
```

<a id="sym-811020"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::Conform

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 60 · prototype

```
void FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::Conform()
```

[Разбор связанной реализации](symbols-0811.md#sym-810830)

Комментарий исходника

```
Conform parameters to their normal ranges
```

<a id="sym-811021"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::GetConformed

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 63 · prototype

```
FSphericalCoordinates FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::GetConformed() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810831)

Комментарий исходника

```
Returns a conformed version of this struct without changing the current one
```

<a id="sym-811022"></a>

## FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::IsPointingAtPole

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 66 · prototype

```
bool FDisplayClusterLightCardEditorHelper::FSphericalCoordinates::IsPointingAtPole(double Margin=1e-6) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810832)

Комментарий исходника

```
Returns true if the inclination is pointing at north or south poles, within the given margin (in radians)
```

<a id="sym-811023"></a>

## FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 75 · prototype

```
FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper()
```

[Разбор связанной реализации](symbols-0811.md#sym-810833)

Комментарий исходника

```
Create a projection helper that automatically creates its own preview renderer for normal map generation.
```

<a id="sym-811024"></a>

## FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 78 · prototype

```
FDisplayClusterLightCardEditorHelper::FDisplayClusterLightCardEditorHelper(int32 RendererId)
```

[Разбор связанной реализации](symbols-0811.md#sym-810834)

Комментарий исходника

```
Create a projection helper that uses an existing preview renderer for normal map generation.
```

<a id="sym-811025"></a>

## FDisplayClusterLightCardEditorHelper::~FDisplayClusterLightCardEditorHelper

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 81 · prototype

```
FDisplayClusterLightCardEditorHelper::~FDisplayClusterLightCardEditorHelper()
```

[Разбор связанной реализации](symbols-0811.md#sym-810835)

Комментарий исходника

```
Clean up the projection renderer and any data used by the helper.
```

<a id="sym-811026"></a>

## FDisplayClusterLightCardEditorHelper::SetEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 85 · prototype

```
void FDisplayClusterLightCardEditorHelper::SetEditorViewportClient(TWeakPtr<FEditorViewportClient> InViewportClient)
```

[Разбор связанной реализации](symbols-0811.md#sym-810836)

Комментарий исходника

```
Set the viewport client for which this is handling rendering. If set, its data will be included in the SceneViewInitOptions generated by this helper.
```

<a id="sym-811027"></a>

## FDisplayClusterLightCardEditorHelper::SetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 89 · prototype

```
void FDisplayClusterLightCardEditorHelper::SetProjectionMode(EDisplayClusterMeshProjectionType Value)
```

[Разбор связанной реализации](symbols-0811.md#sym-810837)

Комментарий исходника

```
Set the projection mode to use.
```

<a id="sym-811028"></a>

## FDisplayClusterLightCardEditorHelper::GetProjectionMode

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 92 · prototype

```
EDisplayClusterMeshProjectionType FDisplayClusterLightCardEditorHelper::GetProjectionMode() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810838)

Комментарий исходника

```
Get the projection mode to use.
```

<a id="sym-811029"></a>

## FDisplayClusterLightCardEditorHelper::SetIsOrthographic

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 95 · prototype

```
void FDisplayClusterLightCardEditorHelper::SetIsOrthographic(bool bValue)
```

[Разбор связанной реализации](symbols-0811.md#sym-810839)

Комментарий исходника

```
Set whether to use an orthographic projection.
```

<a id="sym-811030"></a>

## FDisplayClusterLightCardEditorHelper::GetIsOrthographic

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 98 · prototype

```
bool FDisplayClusterLightCardEditorHelper::GetIsOrthographic() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810840)

Комментарий исходника

```
Get whether this is using an orthographic projection.
```

<a id="sym-811031"></a>

## FDisplayClusterLightCardEditorHelper::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 104 · prototype

```
void FDisplayClusterLightCardEditorHelper::SetRootActor(ADisplayClusterRootActor & NewRootActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810841)

Комментарий исходника

```
Set the root actor of the DisplayCluster being controlled. This will also update the renderer's root actor.
Don't call this if the helper was created with an existing preview renderer, as it will automatically the root actor from that renderer.
```

<a id="sym-811032"></a>

## FDisplayClusterLightCardEditorHelper::SetLevelInstanceRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 109 · prototype

```
void FDisplayClusterLightCardEditorHelper::SetLevelInstanceRootActor(ADisplayClusterRootActor & NewRootActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810842)

Комментарий исходника

```
If the root actor is a proxy, use this to set the corresponding level instance that is being proxied.
```

<a id="sym-811033"></a>

## FDisplayClusterLightCardEditorHelper::GetNormalMapTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 117 · prototype

```
const UTexture2D * FDisplayClusterLightCardEditorHelper::GetNormalMapTexture(bool bShowNorthMap)
```

[Разбор связанной реализации](symbols-0811.md#sym-810843)

Комментарий исходника

```
Get (or generate) a visualization of one of the helper's normal maps.

@param bShowNorthMap If true, return the texture for the north normal map. Otherwise, return the texture for the south normal map.
```

<a id="sym-811034"></a>

## FDisplayClusterLightCardEditorHelper::MoveActorsToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 126 · prototype

```
void FDisplayClusterLightCardEditorHelper::MoveActorsToPixel(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & SceneView)
```

[Разбор связанной реализации](symbols-0811.md#sym-810844)

Комментарий исходника

```
Moves the given light cards to the specified pixel position within the provided scene view.

@param Actors The actors that we are moving
@param PixelPos The pixel location to move the actors to
@param SceneView The scene view used to convert from pixel position to 3D position
```

<a id="sym-811035"></a>

## FDisplayClusterLightCardEditorHelper::MoveActorsTo

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 134 · prototype

```
void FDisplayClusterLightCardEditorHelper::MoveActorsTo(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FSphericalCoordinates & SphericalCoords)
```

[Разбор связанной реализации](symbols-0811.md#sym-810845)

Комментарий исходника

```
Moves specified actors to desired coordinates. Actual radius will be based on flush constraint and actor's RadialOffset.

@param Actors The actors that we are moving
@param SphericalCoords The desired location of the actors in spherical coordinates with respect to origin.
```

<a id="sym-811036"></a>

## FDisplayClusterLightCardEditorHelper::DragActors

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 147 · prototype

```
void FDisplayClusterLightCardEditorHelper::DragActors(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & SceneView,ECoordinateSystem CoordinateSystem,const FVector & DragWidgetOffset,EAxisList::Type DragAxis,FDisplayClusterWeakStageActorPtr PrimaryActor=nullptr)
```

[Разбор связанной реализации](symbols-0811.md#sym-810846)

Комментарий исходника

```
Moves specified cards to a coordinate in viewport space as if dragged by a translate widget.

@param Actors The actors that we are moving
@param PixelPos The screen pixel position of the widget
@param SceneView The scene view used to convert from pixel position to 3D position
@param CoordinateSystem The coordinate system to use when computing drag constraints
@param DragWidgetOffset The offset between the actual cursor position and the position of the widget when the drag action started
@param DragAxis The axis along which the widget is being dragged
@param PrimaryActor The actor used to calculate the translation/rotation delta. If not provided, the last entry in Actors will be used.
```

<a id="sym-811037"></a>

## FDisplayClusterLightCardEditorHelper::DragUVActors

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 160 · prototype

```
void FDisplayClusterLightCardEditorHelper::DragUVActors(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & SceneView,const FVector & DragWidgetOffset,EAxisList::Type DragAxis,FDisplayClusterWeakStageActorPtr PrimaryActor=nullptr)
```

[Разбор связанной реализации](symbols-0811.md#sym-810847)

Комментарий исходника

```
Moves specified UV actors to a coordinate in viewport space as if dragged by a translate widget.

@param Actors The actors that we are moving
@param PixelPos The screen pixel position of the widget
@param SceneView The scene view used to convert from pixel position to 3D position
@param DragWidgetOffset The offset between the actual cursor position and the position of the widget when the drag action started
@param DragAxis The axis along which the widget is being dragged
@param PrimaryActor The actor used to calculate the translation/rotation delta. If not provided, the last entry in Actors will be used.
```

<a id="sym-811038"></a>

## FDisplayClusterLightCardEditorHelper::VerifyAndFixActorOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 164 · prototype

```
void FDisplayClusterLightCardEditorHelper::VerifyAndFixActorOrigin(const FDisplayClusterWeakStageActorPtr & Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810848)

Комментарий исходника

```
Ensures that the actor root component is at the same location as the projection/origin
```

<a id="sym-811039"></a>

## FDisplayClusterLightCardEditorHelper::CalculateNormalAndPositionInDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 176 · prototype

```
bool FDisplayClusterLightCardEditorHelper::CalculateNormalAndPositionInDirection(const FVector & InOrigin,const FVector & InDirection,FVector & OutWorldPosition,FVector & OutRelativeNormal,double InDesiredDistanceFromFlush=0.)
```

[Разбор связанной реализации](symbols-0811.md#sym-810849)

Комментарий исходника

```
Calculates the relative normal vector and world position in the specified direction from the given origin.

@param InOrigin The origin point of the view.
@param InDirection The direction in which check the normal.
@param OutWorldPosition The world-space coordinates of the calculated position.
@param OutRelativeNormal The normal vector at the calculated position.
@param InDesiredDistanceFromFlush The desired flush distance from the initial calculated position.
@return true if the position was found, or false if the normal maps need to be updated first.
```

<a id="sym-811040"></a>

## FDisplayClusterLightCardEditorHelper::CalculateOriginAndDirectionFromPixelPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 189 · prototype

```
bool FDisplayClusterLightCardEditorHelper::CalculateOriginAndDirectionFromPixelPosition(const FIntPoint & InPixelPos,const FSceneView & InSceneView,const FVector & InOriginOffset,FVector & OutOrigin,FVector & OutDirection)
```

[Разбор связанной реализации](symbols-0811.md#sym-810850)

Комментарий исходника

```
Calculates the desired direction from the origin given a pixel position within the view.

@param InPixelPos The desired position within the view in pixels.
@param InSceneView The view that was displayed when the pixel position was chosen.
@param InOriginOffset An offset to apply to the origin before calling TraceScreenRay (if this is in orthographic mode).
@param OutOrigin The origin point of the view.
@param OutDirection The direction relative to the origin.
@return true if the direction was found
```

<a id="sym-811041"></a>

## FDisplayClusterLightCardEditorHelper::PixelToWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 193 · prototype

```
void FDisplayClusterLightCardEditorHelper::PixelToWorld(const FSceneView & View,const FIntPoint & PixelPos,FVector & OutOrigin,FVector & OutDirection) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810851)

Комментарий исходника

```
Converts a pixel coordinate into a point and direction vector in world space
```

<a id="sym-811042"></a>

## FDisplayClusterLightCardEditorHelper::WorldToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 196 · prototype

```
bool FDisplayClusterLightCardEditorHelper::WorldToPixel(const FSceneView & View,const FVector & WorldPos,FVector2D & OutPixelPos) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810852)

Комментарий исходника

```
Converts a world coordinate into a point in screen space, and returns true if the world position is on the screen.
```

<a id="sym-811043"></a>

## FDisplayClusterLightCardEditorHelper::WorldToPixel

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 199 · prototype

```
bool FDisplayClusterLightCardEditorHelper::WorldToPixel(const FSceneView & View,const FVector & WorldPos,FVector2D & OutPixelPos,EDisplayClusterMeshProjectionType OverrideProjectionMode) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810853)

Комментарий исходника

```
Converts a world coordinate into a point in screen space using a specific projection mode, and returns true if the world position is on the screen.
```

<a id="sym-811044"></a>

## FDisplayClusterLightCardEditorHelper::GetSceneViewInitOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 205 · prototype

```
void FDisplayClusterLightCardEditorHelper::GetSceneViewInitOptions(FSceneViewInitOptions & OutViewInitOptions,float InFOV,const FIntPoint & InViewportSize,const FVector & InLocation,const FRotator & InRotation,const EAspectRatioAxisConstraint InAspectRatioAxisConstraint=EAspectRatioAxisConstraint::AspectRatio_MaintainYFOV,float InNearClipPlane=GNearClippingPlane,const FMatrix * InRotationMatrix=nullptr,float InDPIScale=1.f)
```

[Разбор связанной реализации](symbols-0811.md#sym-810854)

Комментарий исходника

```
Sets up FSceneViewInitOptions' basic settings in a consistent way for preview renders.
If RotationMatrix is not provided, one will be automatically generated based on the view rotation.
```

<a id="sym-811045"></a>

## FDisplayClusterLightCardEditorHelper::ConfigureRenderProjectionSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 221 · prototype

```
void FDisplayClusterLightCardEditorHelper::ConfigureRenderProjectionSettings(FDisplayClusterMeshProjectionRenderSettings & OutRenderSettings,FVector ViewLocation=FVector::ZeroVector) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810855)

Комментарий исходника

```
Sets up projection-related settings of a preview render in a consistent way. 
This includes the ProjectionType and its related ProjectionTypeSettings.
If provided, the UV projection's panning settings will updated to reflect the ViewLocation passed in.
```

<a id="sym-811046"></a>

## FDisplayClusterLightCardEditorHelper::GetActorCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 224 · prototype

```
FSphericalCoordinates FDisplayClusterLightCardEditorHelper::GetActorCoordinates(const FDisplayClusterWeakStageActorPtr & Actor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810856)

Комментарий исходника

```
Gets the spherical coordinates of the specified actor.
```

<a id="sym-811047"></a>

## FDisplayClusterLightCardEditorHelper::CreateDefaultShouldRenderPrimitiveFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 230 · prototype

```
FDisplayClusterMeshProjectionPrimitiveFilter::FPrimitiveFilter FDisplayClusterLightCardEditorHelper::CreateDefaultShouldRenderPrimitiveFilter() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810857)

Комментарий исходника

```
Creates the default ShouldRenderPrimitive filter that most FDisplayClusterMeshProjectionRenderSettings will use.
Filters actors so that only UV lightcards are shown in UV mode, and only non-UV light cards are shown otherwise.
```

<a id="sym-811048"></a>

## FDisplayClusterLightCardEditorHelper::CreateDefaultShouldApplyProjectionToPrimitiveFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 236 · prototype

```
FDisplayClusterMeshProjectionPrimitiveFilter::FPrimitiveFilter FDisplayClusterLightCardEditorHelper::CreateDefaultShouldApplyProjectionToPrimitiveFilter() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810859)

Комментарий исходника

```
Creates the default ShouldApplyProjectionToPrimitive filter that most FDisplayClusterMeshProjectionRenderSettings will use.
Filters actors so that in UV projection mode, UV light cards are rendered linearly.
```

<a id="sym-811049"></a>

## FDisplayClusterLightCardEditorHelper::FAddLightCardArgs::FAddLightCardArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 248 · function

```
FDisplayClusterLightCardEditorHelper::FAddLightCardArgs::FAddLightCardArgs()
```

AST · строки 248–251

```
248 Инициализирует — : LabelConfiguration()
250 Пустое тело функции.
```

<a id="sym-811050"></a>

## FDisplayClusterLightCardEditorHelper::FSpawnActorArgs::FSpawnActorArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 280 · function

```
FDisplayClusterLightCardEditorHelper::FSpawnActorArgs::FSpawnActorArgs()
```

AST · строки 280–287

```
280 Инициализирует — : RootActor(nullptr), Template(nullptr), ActorName(NAME_None), ProjectionMode(), Level(nullptr), bIsPreview(false)
287 Пустое тело функции.
```

<a id="sym-811051"></a>

## FDisplayClusterLightCardEditorHelper::SpawnStageActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 291 · prototype

```
AActor * FDisplayClusterLightCardEditorHelper::SpawnStageActor(const FSpawnActorArgs & InSpawnArgs)
```

[Разбор связанной реализации](symbols-0811.md#sym-810861)

Комментарий исходника

```
Spawns a new actor for stage use and adds it to the root actor if it is a light card
```

<a id="sym-811052"></a>

## FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 294 · prototype

```
void FDisplayClusterLightCardEditorHelper::AddLightCardsToRootActor(const TArray<ADisplayClusterLightCardActor * > & LightCards,ADisplayClusterRootActor * RootActor,const FAddLightCardArgs & AddLightCardArgs=FAddLightCardArgs ())
```

[Разбор связанной реализации](symbols-0811.md#sym-810862)

Комментарий исходника

```
Adds the given Light Card to the root actor
```

<a id="sym-811053"></a>

## FDisplayClusterLightCardEditorHelper::UpdateRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 302 · prototype

```
ADisplayClusterRootActor * FDisplayClusterLightCardEditorHelper::UpdateRootActor()
```

[Разбор связанной реализации](symbols-0811.md#sym-810865)

Комментарий исходника

```
Update the cached pointer to the root actor from the associated preview renderer and, if the actor has changed, update related data.
Returns the root actor.
```

<a id="sym-811054"></a>

## FDisplayClusterLightCardEditorHelper::UpdateProjectionOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 308 · prototype

```
USceneComponent * FDisplayClusterLightCardEditorHelper::UpdateProjectionOriginComponent()
```

[Разбор связанной реализации](symbols-0811.md#sym-810866)

Комментарий исходника

```
Update the cached pointer to the component marking the origin point of the projection and return it.
Note that this has a cost, so avoid calling it frequently.
```

<a id="sym-811055"></a>

## FDisplayClusterLightCardEditorHelper::GetProjectionOrigin

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 311 · prototype

```
FVector FDisplayClusterLightCardEditorHelper::GetProjectionOrigin() const
```

[Разбор связанной реализации](symbols-0811.md#sym-810867)

Комментарий исходника

```
Get the origin point of the projection from the ProjectionOriginComponent (or root actor as a fallback).
```

<a id="sym-811056"></a>

## FDisplayClusterLightCardEditorHelper::GetActorRotationDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 314 · prototype

```
FRotator FDisplayClusterLightCardEditorHelper::GetActorRotationDelta(const FIntPoint & PixelPos,const FSceneView & View,const FDisplayClusterWeakStageActorPtr & Actor,ECoordinateSystem CoordinateSystem,EAxisList::Type DragAxis,const FVector & DragWidgetOffset)
```

[Разбор связанной реализации](symbols-0811.md#sym-810868)

Комментарий исходника

```
Determines the appropriate delta rotation needed to move the specified light card to the given position within the view.
```

<a id="sym-811057"></a>

## FDisplayClusterLightCardEditorHelper::GetActorTranslationDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 318 · prototype

```
FSphericalCoordinates FDisplayClusterLightCardEditorHelper::GetActorTranslationDelta(const FIntPoint & PixelPos,const FSceneView & View,const FDisplayClusterWeakStageActorPtr & Actor,ECoordinateSystem CoordinateSystem,EAxisList::Type DragAxis,const FVector & DragWidgetOffset)
```

[Разбор связанной реализации](symbols-0811.md#sym-810869)

Комментарий исходника

```
Determines the appropriate delta in spherical coordinates needed to move the specified actor to the given position within the view.
```

<a id="sym-811058"></a>

## FDisplayClusterLightCardEditorHelper::GetUVActorTranslationDelta

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 322 · prototype

```
FVector2D FDisplayClusterLightCardEditorHelper::GetUVActorTranslationDelta(const FIntPoint & PixelPos,const FSceneView & View,const FDisplayClusterWeakStageActorPtr & Actor,EAxisList::Type DragAxis,const FVector & DragWidgetOffset)
```

[Разбор связанной реализации](symbols-0811.md#sym-810870)

Комментарий исходника

```
Determines the appropriate delta in UV coordinates needed to move the specified UV actor to the given position within the view.
```

<a id="sym-811059"></a>

## FDisplayClusterLightCardEditorHelper::InternalMoveActorTo

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 326 · prototype

```
void FDisplayClusterLightCardEditorHelper::InternalMoveActorTo(const FDisplayClusterWeakStageActorPtr & Actor,const FSphericalCoordinates & Position,bool bIsFinalChange) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810871)

Комментарий исходника

```
Moves specified actor to desired coordinates immediately using the current normal maps. Requires valid normal maps.
```

<a id="sym-811060"></a>

## FDisplayClusterLightCardEditorHelper::InternalDragActors

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 329 · prototype

```
void FDisplayClusterLightCardEditorHelper::InternalDragActors(const TArray<FDisplayClusterWeakStageActorPtr> & Actors,const FIntPoint & PixelPos,const FSceneView & View,ECoordinateSystem CoordinateSystem,const FVector & DragWidgetOffset,EAxisList::Type DragAxis,FDisplayClusterWeakStageActorPtr PrimaryActor)
```

[Разбор связанной реализации](symbols-0811.md#sym-810872)

Комментарий исходника

```
Moves specified actors to a coordinate in viewport space as if dragged by a widget. Requires valid normal maps.
```

<a id="sym-811061"></a>

## FDisplayClusterLightCardEditorHelper::SetActorCoordinates

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 333 · prototype

```
void FDisplayClusterLightCardEditorHelper::SetActorCoordinates(const FDisplayClusterWeakStageActorPtr & Actor,const FSphericalCoordinates & SphericalCoords) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810873)

Комментарий исходника

```
Sets the actor position to the given spherical coordinates
```

<a id="sym-811062"></a>

## FDisplayClusterLightCardEditorHelper::TraceStage

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 336 · prototype

```
bool FDisplayClusterLightCardEditorHelper::TraceStage(const FVector & RayStart,const FVector & RayEnd,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-0811.md#sym-810874)

Комментарий исходника

```
Performs a ray trace against the stage's geometry, and returns the hit point.
```

<a id="sym-811063"></a>

## FDisplayClusterLightCardEditorHelper::TraceScreenRay

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 339 · prototype

```
FVector FDisplayClusterLightCardEditorHelper::TraceScreenRay(const FVector & RayOrigin,const FVector & RayDirection,const FVector & ViewOrigin)
```

[Разбор связанной реализации](symbols-0811.md#sym-810875)

Комментарий исходника

```
Traces the world geometry to find the best direction vector from the origin to a valid point in space using a screen ray. Requires valid normal maps.
```

<a id="sym-811064"></a>

## FDisplayClusterLightCardEditorHelper::CalculateFinalLightCardDistance

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 342 · prototype

```
double FDisplayClusterLightCardEditorHelper::CalculateFinalLightCardDistance(double FlushDistance,double DesiredOffsetFromFlush=0.) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810876)

Комментарий исходника

```
Calculates the final distance from the origin of a light card, given its flush distance and a desired offset
```

<a id="sym-811065"></a>

## FDisplayClusterLightCardEditorHelper::InvalidateNormalMap

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 345 · prototype

```
void FDisplayClusterLightCardEditorHelper::InvalidateNormalMap()
```

[Разбор связанной реализации](symbols-0811.md#sym-810877)

Комментарий исходника

```
Invalidates the viewport's normal map, forcing it to be re-rendered before using it next
```

<a id="sym-811066"></a>

## FDisplayClusterLightCardEditorHelper::UpdateNormalMaps

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 348 · prototype

```
bool FDisplayClusterLightCardEditorHelper::UpdateNormalMaps()
```

[Разбор связанной реализации](symbols-0811.md#sym-810878)

Комментарий исходника

```
Update the normal maps and mesh if necessary. Returns true if there are now valid normal maps to read from.
```

<a id="sym-811067"></a>

## FDisplayClusterLightCardEditorHelper::UpdateNormalMapMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 351 · prototype

```
void FDisplayClusterLightCardEditorHelper::UpdateNormalMapMesh()
```

[Разбор связанной реализации](symbols-0811.md#sym-810879)

Комментарий исходника

```
Update the normal map mesh. Only call this once both maps are valid.
```

<a id="sym-811068"></a>

## FDisplayClusterLightCardEditorHelper::OnWorldCleanup

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 354 · prototype

```
void FDisplayClusterLightCardEditorHelper::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0811.md#sym-810880)

Комментарий исходника

```
Called when a world beings cleanup. We destroy our preview scene if the world containing the root actor is cleaned up.
```

<a id="sym-811069"></a>

## FDisplayClusterLightCardEditorHelper::OnActorPropertyChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 358 · prototype

```
void FDisplayClusterLightCardEditorHelper::OnActorPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0811.md#sym-810881)

Комментарий исходника

```
Called when any actor properties changed, so we can invalidate normals if it is the root actor.
```

<a id="sym-811070"></a>

## FDisplayClusterLightCardEditorHelper::OnRootActorBlueprintCompiled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 361 · prototype

```
void FDisplayClusterLightCardEditorHelper::OnRootActorBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0811.md#sym-810882)

Комментарий исходника

```
Called when the root actor's blueprint is compiled so we can invalidate normals.
```

<a id="sym-811071"></a>

## FDisplayClusterLightCardEditorHelper::PostEditChangePropertiesForMovedActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterLightCardEditorHelper.h, строка 366 · prototype

```
void FDisplayClusterLightCardEditorHelper::PostEditChangePropertiesForMovedActor(const FDisplayClusterWeakStageActorPtr & Actor) const
```

[Разбор связанной реализации](symbols-0811.md#sym-810883)

Комментарий исходника

```
Send property change events for any properties that may have changed due to a actor being moved.
```

<a id="sym-811072"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/DisplayClusterScenePreviewEnums.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterScenePreviewFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-811073"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FRenderResultDelegate,FRenderTarget *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FRenderResultDelegate,FRenderTarget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-811074"></a>

## IDisplayClusterScenePreview::~IDisplayClusterScenePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 27 · prototype

```
IDisplayClusterScenePreview::~IDisplayClusterScenePreview()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811075"></a>

## IDisplayClusterScenePreview::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 35 · function

```
IDisplayClusterScenePreview & IDisplayClusterScenePreview::Get()
```

Границы Ctags · строки 35–38

```
37 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterScenePreview>(ModuleName)
```

<a id="sym-811076"></a>

## IDisplayClusterScenePreview::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 45 · function

```
bool IDisplayClusterScenePreview::IsAvailable()
```

AST · строки 45–48

```
47 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-811077"></a>

## IDisplayClusterScenePreview::CreateRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 53 · prototype

```
int32 IDisplayClusterScenePreview::CreateRenderer()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811078"></a>

## IDisplayClusterScenePreview::DestroyRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 60 · prototype

```
bool IDisplayClusterScenePreview::DestroyRenderer(int32 RendererId)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811079"></a>

## IDisplayClusterScenePreview::SetRendererRootActorPath

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 71 · prototype

```
bool IDisplayClusterScenePreview::SetRendererRootActorPath(int32 RendererId,const FString & ActorPath,const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides,const EDisplayClusterScenePreviewFlags PreviewFlags=EDisplayClusterScenePreviewFlags::None)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811080"></a>

## IDisplayClusterScenePreview::SetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 83 · prototype

```
bool IDisplayClusterScenePreview::SetRendererRootActor(int32 RendererId,ADisplayClusterRootActor * Actor,const FDisplayClusterRootActorPropertyOverrides & InPropertyOverrides,const EDisplayClusterScenePreviewFlags PreviewFlags=EDisplayClusterScenePreviewFlags::None)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811081"></a>

## IDisplayClusterScenePreview::GetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 90 · prototype

```
ADisplayClusterRootActor * IDisplayClusterScenePreview::GetRendererRootActor(int32 RendererId)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811082"></a>

## IDisplayClusterScenePreview::GetRendererRootActorOrProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 97 · prototype

```
ADisplayClusterRootActor * IDisplayClusterScenePreview::GetRendererRootActorOrProxy(int32 RendererId)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811083"></a>

## IDisplayClusterScenePreview::GetActorsInRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 107 · prototype

```
bool IDisplayClusterScenePreview::GetActorsInRendererScene(int32 RendererId,bool bIncludeRoot,TArray<AActor * > & OutActors)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811084"></a>

## IDisplayClusterScenePreview::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 115 · prototype

```
bool IDisplayClusterScenePreview::AddActorToRenderer(int32 RendererId,AActor * Actor)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811085"></a>

## IDisplayClusterScenePreview::AddActorToRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 124 · prototype

```
bool IDisplayClusterScenePreview::AddActorToRenderer(int32 RendererId,AActor * Actor,const TFunctionRef<bool (const UPrimitiveComponent *)> & PrimitiveFilter)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811086"></a>

## IDisplayClusterScenePreview::RemoveActorFromRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 132 · prototype

```
bool IDisplayClusterScenePreview::RemoveActorFromRenderer(int32 RendererId,AActor * Actor)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811087"></a>

## IDisplayClusterScenePreview::ClearRendererScene

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 139 · prototype

```
bool IDisplayClusterScenePreview::ClearRendererScene(int32 RendererId)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811088"></a>

## IDisplayClusterScenePreview::SetRendererActorSelectedDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 148 · prototype

```
bool IDisplayClusterScenePreview::SetRendererActorSelectedDelegate(int32 RendererId,FDisplayClusterMeshProjectionRenderer::FSelection ActorSelectedDelegate)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811089"></a>

## IDisplayClusterScenePreview::SetRendererRenderSimpleElementsDelegate

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 157 · prototype

```
bool IDisplayClusterScenePreview::SetRendererRenderSimpleElementsDelegate(int32 RendererId,FDisplayClusterMeshProjectionRenderer::FSimpleElementPass RenderSimpleElementsDelegate)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811090"></a>

## IDisplayClusterScenePreview::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 166 · prototype

```
bool IDisplayClusterScenePreview::Render(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,FCanvas & Canvas)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811091"></a>

## IDisplayClusterScenePreview::RenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 176 · prototype

```
bool IDisplayClusterScenePreview::RenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,const FIntPoint & Size,FRenderResultDelegate ResultDelegate)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811092"></a>

## IDisplayClusterScenePreview::RenderQueued

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 186 · prototype

```
bool IDisplayClusterScenePreview::RenderQueued(int32 RendererId,FDisplayClusterMeshProjectionRenderSettings & RenderSettings,TWeakPtr<FCanvas> Canvas,FRenderResultDelegate ResultDelegate)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811093"></a>

## IDisplayClusterScenePreview::IsRealTimePreviewEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 191 · prototype

```
bool IDisplayClusterScenePreview::IsRealTimePreviewEnabled() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811094"></a>

## IDisplayClusterScenePreview::SetRendererRootActorPath

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 202 · function

```
bool IDisplayClusterScenePreview::SetRendererRootActorPath(int32 RendererId,const FString & ActorPath,bool bAutoUpdateLightcards=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–205

```
204 Возвращает false
```

<a id="sym-811095"></a>

## IDisplayClusterScenePreview::SetRendererRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 217 · function

```
bool IDisplayClusterScenePreview::SetRendererRootActor(int32 RendererId,ADisplayClusterRootActor * Actor,bool bAutoUpdateLightcards=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–220

```
219 Возвращает false
```

<a id="sym-811096"></a>

## IDisplayClusterScenePreview::SetRendererUsePostProcessTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/Public/IDisplayClusterScenePreview.h, строка 229 · function

```
bool IDisplayClusterScenePreview::SetRendererUsePostProcessTexture(int32 RendererId,bool bUsePostProcessTexture)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–232

```
231 Возвращает false
```

<a id="sym-811097"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterShaders)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-811098"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterShaders,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-811099"></a>

## FDisplayClusterShadersModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 27 · function

```
void FDisplayClusterShadersModule::StartupModule()
```

AST · строки 27–34

```
29 Если (!AllShaderSourceDirectoryMappings().Contains(NDISPLAY_SHADERS_MAP))
31   Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("nDisplay"))->GetBaseDir(), TEXT("Shaders"));
32   Вызывает AddShaderSourceDirectoryMapping(NDISPLAY_SHADERS_MAP, PluginShaderDir)
```

<a id="sym-811100"></a>

## FDisplayClusterShadersModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 36 · function

```
void FDisplayClusterShadersModule::ShutdownModule()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-811101"></a>

## FDisplayClusterShadersModule::RenderWarpBlend_MPCDI

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 40 · function

```
bool FDisplayClusterShadersModule::RenderWarpBlend_MPCDI(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters) const
```

Возвращает результат FDisplayClusterShadersWarpblend_MPCDI::RenderWarpBlend_MPCDI с аргументами RHICmdList, InWarpBlendParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FDisplayClusterShadersWarpblend_MPCDI::RenderWarpBlend_MPCDI(RHICmdList, InWarpBlendParameters)
```

<a id="sym-811102"></a>

## FDisplayClusterShadersModule::RenderWarpBlend_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 45 · function

```
bool FDisplayClusterShadersModule::RenderWarpBlend_ICVFX(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters,const FDisplayClusterShaderParameters_ICVFX & InICVFXParameters) const
```

Возвращает результат FDisplayClusterShadersWarpblend_ICVFX::RenderWarpBlend_ICVFX с аргументами RHICmdList, InWarpBlendParameters, InICVFXParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FDisplayClusterShadersWarpblend_ICVFX::RenderWarpBlend_ICVFX(RHICmdList, InWarpBlendParameters, InICVFXParameters)
```

<a id="sym-811103"></a>

## FDisplayClusterShadersModule::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 50 · function

```
bool FDisplayClusterShadersModule::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,const FDisplayClusterShaderParameters_UVLightCards & InParameters) const
```

Возвращает результат FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards с аргументами RHICmdList, InScene, InRenderTarget, InParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards(RHICmdList, InScene, InRenderTarget, InParameters)
```

<a id="sym-811104"></a>

## FDisplayClusterShadersModule::RenderPostprocess_OutputRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 55 · function

```
bool FDisplayClusterShadersModule::RenderPostprocess_OutputRemap(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const IDisplayClusterRender_MeshComponentProxy & MeshProxy) const
```

Возвращает результат FDisplayClusterShadersPostprocess_OutputRemap::RenderPostprocess_OutputRemap с аргументами RHICmdList, InSourceTexture, InRenderTargetableDestTexture, MeshProxy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FDisplayClusterShadersPostprocess_OutputRemap::RenderPostprocess_OutputRemap(RHICmdList, InSourceTexture, InRenderTargetableDestTexture, MeshProxy)
```

<a id="sym-811105"></a>

## FDisplayClusterShadersModule::RenderPostprocess_Blur

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 60 · function

```
bool FDisplayClusterShadersModule::RenderPostprocess_Blur(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const FDisplayClusterShaderParameters_PostprocessBlur & InSettings) const
```

Возвращает результат FDisplayClusterShadersPostprocess_Blur::RenderPostprocess_Blur с аргументами RHICmdList, InSourceTexture, InRenderTargetableDestTexture, InSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FDisplayClusterShadersPostprocess_Blur::RenderPostprocess_Blur(RHICmdList, InSourceTexture, InRenderTargetableDestTexture, InSettings)
```

<a id="sym-811106"></a>

## FDisplayClusterShadersModule::GenerateMips

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 65 · function

```
bool FDisplayClusterShadersModule::GenerateMips(FRHICommandListImmediate & RHICmdList,FRHITexture * InOutMipsTexture,const FDisplayClusterShaderParameters_GenerateMips & InSettings) const
```

Возвращает результат FDisplayClusterShadersGenerateMips::GenerateMips с аргументами RHICmdList, InOutMipsTexture, InSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FDisplayClusterShadersGenerateMips::GenerateMips(RHICmdList, InOutMipsTexture, InSettings)
```

<a id="sym-811107"></a>

## FDisplayClusterShadersModule::AddLinearToPQPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 70 · function

```
void FDisplayClusterShadersModule::AddLinearToPQPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters) const
```

Передаёт управление FDisplayClusterShadersMedia::AddLinearToPQPass с аргументами GraphBuilder, Parameters. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает FDisplayClusterShadersMedia::AddLinearToPQPass(GraphBuilder, Parameters)
```

<a id="sym-811108"></a>

## FDisplayClusterShadersModule::AddPQToLinearPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 75 · function

```
void FDisplayClusterShadersModule::AddPQToLinearPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters) const
```

Передаёт управление FDisplayClusterShadersMedia::AddPQToLinearPass с аргументами GraphBuilder, Parameters. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает FDisplayClusterShadersMedia::AddPQToLinearPass(GraphBuilder, Parameters)
```

<a id="sym-811109"></a>

## FDisplayClusterShadersModule::AddDrawOverlayPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 80 · function

```
void FDisplayClusterShadersModule::AddDrawOverlayPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_Overlay & Parameters) const
```

Передаёт управление FDisplayClusterShadersOverlay::AddOverlayBlendingPass с аргументами GraphBuilder, Parameters. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает FDisplayClusterShadersOverlay::AddOverlayBlendingPass(GraphBuilder, Parameters)
```

<a id="sym-811110"></a>

## FDisplayClusterShadersModule::AddTransformTexturePass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 85 · function

```
void FDisplayClusterShadersModule::AddTransformTexturePass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & Parameters) const
```

Передаёт управление FDisplayClusterShadersTransformTexture::AddTransformTexturePass с аргументами GraphBuilder, Parameters. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает FDisplayClusterShadersTransformTexture::AddTransformTexturePass(GraphBuilder, Parameters)
```

<a id="sym-811111"></a>

## FDisplayClusterShadersModule::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 90 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersModule::CreateTextureUtils_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

Возвращает результат FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread с аргументами RHICmdList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread(RHICmdList)
```

<a id="sym-811112"></a>

## FDisplayClusterShadersModule::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 95 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersModule::CreateTextureUtils_RenderThread(FRDGBuilder & GraphBuilder) const
```

Возвращает результат FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread(GraphBuilder)
```

<a id="sym-811113"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.cpp, строка 100 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterShadersModule,DisplayClusterShaders)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-811114"></a>

## FDisplayClusterShadersModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 14 · prototype

```
void FDisplayClusterShadersModule::StartupModule()
```

[Разбор связанной реализации](symbols-0812.md#sym-811099)

Комментарий исходника

```

IModuleInterface
```

<a id="sym-811115"></a>

## FDisplayClusterShadersModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 15 · prototype

```
void FDisplayClusterShadersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0812.md#sym-811100)

<a id="sym-811116"></a>

## FDisplayClusterShadersModule::RenderWarpBlend_MPCDI

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 19 · prototype

```
bool FDisplayClusterShadersModule::RenderWarpBlend_MPCDI(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811101)

Комментарий исходника

```
~Begin IDisplayClusterShaders
```

<a id="sym-811117"></a>

## FDisplayClusterShadersModule::RenderWarpBlend_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 20 · prototype

```
bool FDisplayClusterShadersModule::RenderWarpBlend_ICVFX(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters,const FDisplayClusterShaderParameters_ICVFX & InICVFXParameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811102)

<a id="sym-811118"></a>

## FDisplayClusterShadersModule::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 21 · function

```
bool FDisplayClusterShadersModule::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,float ProjectionPlaneSize,bool bRenderFinalColor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-811119"></a>

## FDisplayClusterShadersModule::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 22 · prototype

```
bool FDisplayClusterShadersModule::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,const FDisplayClusterShaderParameters_UVLightCards & InParameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811103)

<a id="sym-811120"></a>

## FDisplayClusterShadersModule::RenderPostprocess_OutputRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 23 · prototype

```
bool FDisplayClusterShadersModule::RenderPostprocess_OutputRemap(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const IDisplayClusterRender_MeshComponentProxy & MeshProxy) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811104)

<a id="sym-811121"></a>

## FDisplayClusterShadersModule::RenderPostprocess_Blur

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 24 · prototype

```
bool FDisplayClusterShadersModule::RenderPostprocess_Blur(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const FDisplayClusterShaderParameters_PostprocessBlur & InSettings) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811105)

<a id="sym-811122"></a>

## FDisplayClusterShadersModule::GenerateMips

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 25 · prototype

```
bool FDisplayClusterShadersModule::GenerateMips(FRHICommandListImmediate & RHICmdList,FRHITexture * InOutMipsTexture,const FDisplayClusterShaderParameters_GenerateMips & InSettings) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811106)

<a id="sym-811123"></a>

## FDisplayClusterShadersModule::AddLinearToPQPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 26 · prototype

```
void FDisplayClusterShadersModule::AddLinearToPQPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811107)

<a id="sym-811124"></a>

## FDisplayClusterShadersModule::AddPQToLinearPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 27 · prototype

```
void FDisplayClusterShadersModule::AddPQToLinearPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811108)

<a id="sym-811125"></a>

## FDisplayClusterShadersModule::AddDrawOverlayPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 28 · prototype

```
void FDisplayClusterShadersModule::AddDrawOverlayPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_Overlay & Parameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811109)

<a id="sym-811126"></a>

## FDisplayClusterShadersModule::AddTransformTexturePass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 29 · prototype

```
void FDisplayClusterShadersModule::AddTransformTexturePass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & Parameters) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811110)

<a id="sym-811127"></a>

## FDisplayClusterShadersModule::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 31 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersModule::CreateTextureUtils_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811111)

<a id="sym-811128"></a>

## FDisplayClusterShadersModule::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersModule.h, строка 32 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersModule::CreateTextureUtils_RenderThread(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811112)

<a id="sym-811129"></a>

## UE::DisplayClusterShaders::Private::GetDisplayClusterViewportResourceTypeName

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 16 · function

```
auto UE::DisplayClusterShaders::Private::GetDisplayClusterViewportResourceTypeName(const EDisplayClusterViewportResourceType InResourceType)
```

AST · строки 16–40

```
18 Выбор ветви — switch (InResourceType)
20   Ветка EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource
20     Возвращает TEXT("nDisplay.InternalRenderTargetEntireRectResource")
21   Ветка EDisplayClusterViewportResourceType::InternalRenderTargetResource
21     Возвращает TEXT("nDisplay.InternalRenderTargetResource")
23   Ветка EDisplayClusterViewportResourceType::InputShaderResource
23     Возвращает TEXT("nDisplay.InputShaderResource")
24   Ветка EDisplayClusterViewportResourceType::MipsShaderResource
24     Возвращает TEXT("nDisplay.MipsShaderResource")
25   Ветка EDisplayClusterViewportResourceType::AdditionalTargetableResource
25     Возвращает TEXT("nDisplay.AdditionalTargetableResource")
27   Ветка EDisplayClusterViewportResourceType::BeforeWarpBlendTargetableResource
27     Возвращает TEXT("nDisplay.BeforeWarpBlendTargetableResource")
28   Ветка EDisplayClusterViewportResourceType::AfterWarpBlendTargetableResource
28     Возвращает TEXT("nDisplay.AfterWarpBlendTargetableResource")
30   Ветка EDisplayClusterViewportResourceType::OutputTargetableResource
30     Возвращает TEXT("nDisplay.OutputTargetableResource")
31   Ветка EDisplayClusterViewportResourceType::OutputPreviewTargetableResource
31     Возвращает TEXT("nDisplay.OutputPreviewTargetableResource")
33   Ветка EDisplayClusterViewportResourceType::OutputFrameTargetableResource
33     Возвращает TEXT("nDisplay.OutputFrameTargetableResource")
34   Ветка EDisplayClusterViewportResourceType::AdditionalFrameTargetableResource
34     Возвращает TEXT("nDisplay.AdditionalFrameTargetableResource")
35   Ветка default
36     Выходит из ближайшего цикла или switch — break;
39 Возвращает TEXT("")
```

<a id="sym-811130"></a>

## UE::DisplayClusterShaders::Private::GetPixelFormat

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 43 · function

```
EPixelFormat UE::DisplayClusterShaders::Private::GetPixelFormat(const FDisplayClusterShadersTextureViewport & In)
```

AST · строки 43–55

```
45 Если (In.TextureRHI)
47   Возвращает In.TextureRHI->GetDesc().Format
49 Иначе
49   Если (In.TextureRDG)
51     Возвращает In.TextureRDG->Desc.Format
54 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-811131"></a>

## UE::DisplayClusterShaders::Private::GetTextureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 58 · function

```
FIntPoint UE::DisplayClusterShaders::Private::GetTextureSize(const FDisplayClusterShadersTextureViewport & In)
```

AST · строки 58–70

```
60 Если (In.TextureRHI)
62   Возвращает In.TextureRHI->GetDesc().Extent
64 Иначе
64   Если (In.TextureRDG)
66     Возвращает In.TextureRDG->Desc.Extent
69 Возвращает FIntPoint::ZeroValue
```

<a id="sym-811132"></a>

## UE::DisplayClusterShaders::Private::CloneTextureViewportResource

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 81 · function

```
bool UE::DisplayClusterShaders::Private::CloneTextureViewportResource(FRHICommandListImmediate & RHICmdList,FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,TArray<TRefCountPtr<IPooledRenderTarget>> & InOutPooledRenderTargets,const TCHAR * InDebugName)
```

AST · строки 81–117

```
88 Объявляет — const FIntPoint Size = GetTextureSize(InTextureViewport);
89 Объявляет — const EPixelFormat Format = GetPixelFormat(InTextureViewport);
91 Если (Size.GetMin() > 0 && Format != EPixelFormat::PF_Unknown)
94   Объявляет — const FPooledRenderTargetDesc NewResourceDesc = FPooledRenderTargetDesc::Create2DDesc( Size, Format, FClearValueBinding::None, TexCreate_None, TexCreate_RenderTargetable | TexCreate_ShaderResource, false);
98   Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTargetPoolResource;
99   Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, NewResourceDesc, RenderTargetPoolResource, InDebugName)
101   Если (RenderTargetPoolResource.IsValid())
103     Если (FRHITexture* RHITexture = RenderTargetPoolResource->GetRHI())
107       Вызывает InOutPooledRenderTargets.Add(RenderTargetPoolResource)
109       Записывает в OutTextureViewport значение FDisplayClusterShadersTextureViewport(RHITexture, FIntRect(FIntPoint::ZeroValue, Size))
111       Возвращает true
116 Возвращает false
```

<a id="sym-811133"></a>

## UE::DisplayClusterShaders::Private::InitializeTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 125 · function

```
bool UE::DisplayClusterShaders::Private::InitializeTextureViewport(FRHICommandListImmediate & RHICmdList,FDisplayClusterShadersTextureViewport & InOutTextureViewport)
```

AST · строки 125–145

```
129 Если (InOutTextureViewport.TextureRDG && HasBeenProduced(InOutTextureViewport.TextureRDG))
131   Если (FRHITexture* TextureRHI = InOutTextureViewport.TextureRDG->GetRHI())
133     Записывает в InOutTextureViewport.TextureRHI значение TextureRHI
134     Записывает в InOutTextureViewport.TextureRDG значение nullptr
136     Возвращает true
139 Иначе
139   Если (InOutTextureViewport.TextureRHI)
141     Возвращает true
144 Возвращает false
```

<a id="sym-811134"></a>

## UE::DisplayClusterShaders::Private::CloneTextureViewportResource

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 155 · function

```
bool UE::DisplayClusterShaders::Private::CloneTextureViewportResource(FRDGBuilder & GraphBuilder,FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,const TCHAR * InDebugName)
```

AST · строки 155–180

```
161 Объявляет — const FIntPoint Size = GetTextureSize(InTextureViewport);
162 Объявляет — const EPixelFormat Format = GetPixelFormat(InTextureViewport);
164 Если (Size.GetMin() > 0 && Format != EPixelFormat::PF_Unknown)
167   Объявляет — const FRDGTextureDesc TemporaryTextureDesc = FRDGTextureDesc::Create2D( Size, Format, FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource);
171   Если (FRDGTextureRef RDGTexture = GraphBuilder.CreateTexture(TemporaryTextureDesc, InDebugName))
173     Записывает в OutTextureViewport значение FDisplayClusterShadersTextureViewport(RDGTexture, FIntRect(FIntPoint::ZeroValue, Size))
175     Возвращает true
179 Возвращает false
```

<a id="sym-811135"></a>

## UE::DisplayClusterShaders::Private::InitializeTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 189 · function

```
bool UE::DisplayClusterShaders::Private::InitializeTextureViewport(FRDGBuilder & GraphBuilder,FDisplayClusterShadersTextureViewport & InOutTextureViewport,const TCHAR * InDebugName)
```

AST · строки 189–212

```
194 Если (InOutTextureViewport.TextureRHI)
196   Объявляет — const TCHAR* DebugName = (InOutTextureViewport.DebugName && InOutTextureViewport.DebugName[0]) ? InOutTextureViewport.DebugName : InDebugName;
199   Записывает в InOutTextureViewport.bExternalTextureRDG значение true
201   Записывает в InOutTextureViewport.TextureRDG значение RegisterExternalTexture(GraphBuilder, InOutTextureViewport.TextureRHI->GetTexture2D(), DebugName)
202   Записывает в InOutTextureViewport.TextureRHI значение nullptr
204   Возвращает true
206 Иначе
206   Если (InOutTextureViewport.bExternalTextureRDG || HasBeenProduced(InOutTextureViewport.TextureRDG))
208     Возвращает true
211 Возвращает false
```

<a id="sym-811136"></a>

## UE::DisplayClusterShaders::Private::UpdateResourcesRectsForResolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 225 · function

```
bool UE::DisplayClusterShaders::Private::UpdateResourcesRectsForResolve(FDisplayClusterShadersTextureViewport & InOutSource,FDisplayClusterShadersTextureViewport & InOutDestination,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 225–310

```
230 Объявляет — using namespace UE::DisplayClusterShaders::Private;
232 Объявляет — const FIntPoint InputTextureSize = GetTextureSize(InOutSource);
233 Объявляет — const FIntPoint OutputTextureSize = GetTextureSize(InOutDestination);
236 Если (InputTextureSize.GetMin() <= 0 || OutputTextureSize.GetMin() <= 0)
238   Возвращает false
241 Если (InOutSource.Rect.IsEmpty())
243   Записывает в InOutSource.Rect значение FIntRect(FIntPoint(0, 0), InputTextureSize)
245 Если (InOutDestination.Rect.IsEmpty())
247   Записывает в InOutDestination.Rect значение FIntRect(FIntPoint(0, 0), OutputTextureSize)
250 Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::DisableUpdateResourcesRectsForResolve))
252   Возвращает true
255 Объявляет — FIntRect InputRect(InOutSource.Rect);
256 Объявляет — FIntRect OutputRect(InOutDestination.Rect);
259 Обновляет OutputRect.Min операцией += с FIntPoint( FMath::Max(0, -InOutSource.Rect.Min.X), FMath::Max(0, -InOutSource.Rect.Min.Y))
264 Обновляет InputRect.Min операцией += с FIntPoint( FMath::Max(0, -InOutDestination.Rect.Min.X), FMath::Max(0, -InOutDestination.Rect.Min.Y))
270 Записывает в InputRect.Min.X значение FMath::Clamp(InputRect.Min.X, 0, InputTextureSize.X)
271 Записывает в InputRect.Min.Y значение FMath::Clamp(InputRect.Min.Y, 0, InputTextureSize.Y)
273 Записывает в InputRect.Max.X значение FMath::Clamp(InputRect.Max.X, 0, InputTextureSize.X)
274 Записывает в InputRect.Max.Y значение FMath::Clamp(InputRect.Max.Y, 0, InputTextureSize.Y)
276 Записывает в OutputRect.Min.X значение FMath::Clamp(OutputRect.Min.X, 0, OutputTextureSize.X)
277 Записывает в OutputRect.Min.Y значение FMath::Clamp(OutputRect.Min.Y, 0, OutputTextureSize.Y)
279 Записывает в OutputRect.Max.X значение FMath::Clamp(OutputRect.Max.X, 0, OutputTextureSize.X)
280 Записывает в OutputRect.Max.Y значение FMath::Clamp(OutputRect.Max.Y, 0, OutputTextureSize.Y)
286 Если (InputRect.Size().GetMin() <= 0 || OutputRect.Size().GetMin() <= 0)
290   Возвращает false
294 Если (EnumHasAnyFlags(Settings.Flags, EDisplayClusterShaderTextureUtilsFlags::DisableResize))
296   Объявляет — const FIntPoint MinSize( FMath::Min(InputRect.Size().X, OutputRect.Size().X), FMath::Min(InputRect.Size().Y, OutputRect.Size().Y));
301   Записывает в InputRect.Max значение InputRect.Min + MinSize
302   Записывает в OutputRect.Max значение OutputRect.Min + MinSize
306 Записывает в InOutSource.Rect значение InputRect
307 Записывает в InOutDestination.Rect значение OutputRect
309 Возвращает true
```

<a id="sym-811137"></a>

## FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 316 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 316–321

```
318 Вызывает check(IsInRenderingThread())
320 Возвращает MakeShared<FDisplayClusterShadersRHITextureUtils>(RHICmdList)
```

<a id="sym-811138"></a>

## FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 323 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread(FRDGBuilder & GraphBuilder)
```

AST · строки 323–328

```
325 Вызывает check(IsInRenderingThread())
327 Возвращает MakeShared<FDisplayClusterShadersRDGTextureUtils>(GraphBuilder)
```

<a id="sym-811139"></a>

## FDisplayClusterShadersTextureUtils::ResolveTextureContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 330 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ResolveTextureContext(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output)
```

AST · строки 330–333

```
332 Возвращает ResolveTextureContext(FDisplayClusterShadersTextureUtilsSettings(), Input, Output)
```

<a id="sym-811140"></a>

## FDisplayClusterShadersTextureUtils::Resolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 335 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::Resolve()
```

AST · строки 335–338

```
337 Возвращает Resolve(FDisplayClusterShadersTextureUtilsSettings())
```

<a id="sym-811141"></a>

## FDisplayClusterShadersTextureUtils::ImplementTextureContextResolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 340 · function

```
bool FDisplayClusterShadersTextureUtils::ImplementTextureContextResolve(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 340–366

```
346 Если (!ShouldUseResampleShader(Input, Output, Settings))
348   Возвращает TransitionAndCopyTexture(Input, Output, Settings)
350 Иначе
350   Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::DisableResampleShader))
353     Возвращает false
357 Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput))
359   Если (!TransitionAndCopyTexture(Output, Input, Settings))
361     Возвращает false
365 Возвращает ResampleColorEncodingCopyRect(Input, Output, Settings)
```

<a id="sym-811142"></a>

## FDisplayClusterShadersTextureUtils::Resolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 368 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::Resolve(const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 368–376

```
370 Возвращает ForEachContextByPredicate([&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { ImplementTextureContextResolve(Input, Output, Settings); })
```

<a id="sym-811143"></a>

## FDisplayClusterShadersTextureUtils::Resolve::__anonfae115ec0102

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 373 · function

```
FDisplayClusterShadersTextureUtils::Resolve::__anonfae115ec0102( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 373–375

```
370 Захват лямбды — [&]
374 Вызывает ImplementTextureContextResolve(Input, Output, Settings)
```

<a id="sym-811144"></a>

## FDisplayClusterShadersTextureUtils::ResolveTextureContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 378 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ResolveTextureContext(const FDisplayClusterShadersTextureUtilsSettings & Settings,const FDisplayClusterShadersTextureViewportContext & InputContext,const FDisplayClusterShadersTextureViewportContext & OutputContext)
```

AST · строки 378–397

```
380 Объявляет — using namespace UE::DisplayClusterShaders::Private;
382 Объявляет — FDisplayClusterShadersTextureViewportContext Input(InputContext);
383 Объявляет — FDisplayClusterShadersTextureViewportContext Output(OutputContext);
385 Если (InitializeTextureViewportForRenderPass(Output, TEXT("nDisplay.Output")))
387   Объявляет — const bool bInputInitialized = Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput) ? CloneTextureViewportResourceForRenderPass(Input, Output, TEXT("nDisplay.OutputClone")) : InitializeTextureViewportForRenderPass(Input, TEXT("nDisplay.Input"));
390   Если (bInputInitialized && UpdateResourcesRectsForResolve(Input, Output, Settings))
392     Вызывает ImplementTextureContextResolve(Input, Output, Settings)
396 Возвращает SharedThis(this)
```

<a id="sym-811145"></a>

## FDisplayClusterShadersTextureUtils::GetTextureParametersFromViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 399 · function

```
FDisplayClusterShadersTextureParameters FDisplayClusterShadersTextureUtils::GetTextureParametersFromViewport(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType)
```

AST · строки 399–430

```
403 Объявляет — using namespace UE::DisplayClusterShaders::Private;
405 Объявляет — FDisplayClusterShadersTextureParameters OutTextureParameters;
407 Объявляет — TArray<FRHITexture*> Textures;
408 Объявляет — TArray<FIntRect> TextureRects;
409 Если (InViewportProxy && InViewportProxy->GetResourcesWithRects_RenderThread(InResourceType, Textures, TextureRects) && Textures.Num() == TextureRects.Num())
413   Записывает в OutTextureParameters.ColorEncoding значение InViewportProxy->GetResourceColorEncoding_RenderThread(InResourceType)
416   Цикл — for (int32 ContextNum = 0; ContextNum < Textures.Num(); ContextNum++)
418     Если (Textures[ContextNum])
420       Вызывает OutTextureParameters.TextureViewports.Emplace(ContextNum, FDisplayClusterShadersTextureViewport( Textures[ContextNum], TextureRects[ContextNum], GetDisplayClusterViewportResourceTypeName(InResourceType)))
429 Возвращает OutTextureParameters
```

<a id="sym-811146"></a>

## FDisplayClusterShadersTextureUtils::SetInputEncoding

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 432 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetInputEncoding(const FDisplayClusterColorEncoding & InColorEncoding)
```

AST · строки 432–437

```
434 Записывает в InputTextureParameters.ColorEncoding значение InColorEncoding
436 Возвращает SharedThis(this)
```

<a id="sym-811147"></a>

## FDisplayClusterShadersTextureUtils::SetOutputEncoding

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 438 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetOutputEncoding(const FDisplayClusterColorEncoding & InColorEncoding)
```

AST · строки 438–443

```
440 Записывает в OutputTextureParameters.ColorEncoding значение InColorEncoding
442 Возвращает SharedThis(this)
```

<a id="sym-811148"></a>

## FDisplayClusterShadersTextureUtils::SetInput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 446 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetInput(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType,const int32 InContextNum)
```

AST · строки 446–470

```
451 Объявляет — const FDisplayClusterShadersTextureParameters NewTextureParameters = GetTextureParametersFromViewport(InViewportProxy, InResourceType);
453 Если (InContextNum == INDEX_NONE)
456   Вызывает SetInputEncoding(NewTextureParameters.ColorEncoding)
457   Перебор — for (const TPair<uint32, FDisplayClusterShadersTextureViewport>& TextureIt : NewTextureParameters.TextureViewports)
459     Вызывает SetInput(TextureIt.Value, TextureIt.Key)
462 Иначе
462   Если (NewTextureParameters.TextureViewports.Contains(InContextNum))
464     Вызывает SetInputEncoding(NewTextureParameters.ColorEncoding)
465     Вызывает SetInput(NewTextureParameters.TextureViewports[InContextNum], InContextNum)
469 Возвращает SharedThis(this)
```

<a id="sym-811149"></a>

## FDisplayClusterShadersTextureUtils::SetOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 472 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetOutput(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType,const int32 InContextNum)
```

AST · строки 472–495

```
477 Объявляет — const FDisplayClusterShadersTextureParameters NewTextureParameters = GetTextureParametersFromViewport(InViewportProxy, InResourceType);
479 Если (InContextNum == INDEX_NONE)
482   Вызывает SetOutputEncoding(NewTextureParameters.ColorEncoding)
483   Перебор — for (const TPair<uint32, FDisplayClusterShadersTextureViewport>& TextureIt : NewTextureParameters.TextureViewports)
485     Вызывает SetOutput(TextureIt.Value, TextureIt.Key)
488 Иначе
488   Если (NewTextureParameters.TextureViewports.Contains(InContextNum))
490     Вызывает SetOutputEncoding(NewTextureParameters.ColorEncoding)
491     Вызывает SetOutput(NewTextureParameters.TextureViewports[InContextNum], InContextNum)
494 Возвращает SharedThis(this)
```

<a id="sym-811150"></a>

## FDisplayClusterShadersTextureUtils::SetInput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 497 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetInput(const FDisplayClusterShadersTextureViewport & InTextureViewport,const int32 InContextNum)
```

AST · строки 497–503

```
499 Объявляет — const uint32 ContextNum = InContextNum > 0 ? InContextNum : 0;
500 Вызывает InputTextureParameters.TextureViewports.Emplace(ContextNum, InTextureViewport)
502 Возвращает SharedThis(this)
```

<a id="sym-811151"></a>

## FDisplayClusterShadersTextureUtils::SetOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 505 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetOutput(const FDisplayClusterShadersTextureViewport & InTextureViewport,const int32 InContextNum)
```

AST · строки 505–511

```
507 Объявляет — const uint32 ContextNum = InContextNum > 0 ? InContextNum : 0;
508 Вызывает OutputTextureParameters.TextureViewports.Emplace(ContextNum, InTextureViewport)
510 Возвращает SharedThis(this)
```

<a id="sym-811152"></a>

## FDisplayClusterShadersTextureUtils::ImplForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 514 · function

```
void FDisplayClusterShadersTextureUtils::ImplForEachContextByPredicate(const FDisplayClusterShadersTextureUtilsSettings & Settings,TFunctionDisplayClusterShaders_TextureContextIterator && TextureContextIteratorFunc)
```

AST · строки 514–587

```
518 Объявляет — using namespace UE::DisplayClusterShaders::Private;
520 Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::UseOutputTextureAsInput))
522   Перебор — for (const TPair<uint32, FDisplayClusterShadersTextureViewport>& OutputTextureIt : OutputTextureParameters.TextureViewports)
524     Объявляет — const uint32 OutputContextNum = OutputTextureIt.Key;
525     Объявляет — FDisplayClusterShadersTextureViewportContext Output(OutputTextureIt.Value, OutputTextureParameters.ColorEncoding, OutputContextNum);
526     Если (InitializeTextureViewportForRenderPass(Output, TEXT("nDisplay.Output")))
528       Объявляет — FDisplayClusterShadersTextureViewportContext Input;
529       Если (CloneTextureViewportResourceForRenderPass(Input, Output, TEXT("nDisplay.OutputClone")))
532         Записывает в Input.ColorEncoding значение InputTextureParameters.ColorEncoding
533         Записывает в Input.ContextNum значение OutputContextNum
535         Если (InitializeTextureViewportForRenderPass(Input, TEXT("nDisplay.Input")))
537           Если (UpdateResourcesRectsForResolve(Input, Output, Settings))
540             Вызывает TransitionAndCopyTexture(Output, Input, Settings)
543             Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::InvertDirection))
545               Вызывает TextureContextIteratorFunc(Output, Input)
547             Иначе
549               Вызывает TextureContextIteratorFunc(Input, Output)
556   Завершает вызов без значения
560 Перебор — for (const TPair<uint32, FDisplayClusterShadersTextureViewport>& OutputTextureIt : OutputTextureParameters.TextureViewports)
563   Объявляет — const uint32 OutputContextNum = OutputTextureIt.Key;
564   Объявляет — const uint32 InputContextNum = InputTextureParameters.TextureViewports.Contains(OutputContextNum) ? OutputContextNum : 0;
566   Если (const FDisplayClusterShadersTextureViewport* InputTexturePtr = InputTextureParameters.TextureViewports.Find(InputContextNum))
568     Объявляет — FDisplayClusterShadersTextureViewportContext Output(OutputTextureIt.Value, OutputTextureParameters.ColorEncoding, OutputContextNum);
569     Объявляет — FDisplayClusterShadersTextureViewportContext Input(*InputTexturePtr, InputTextureParameters.ColorEncoding, InputContextNum);
571     Если (UpdateResourcesRectsForResolve(Input, Output, Settings) && InitializeTextureViewportForRenderPass(Input, TEXT("nDisplay.Input")) && InitializeTextureViewportForRenderPass(Output, TEXT("nDisplay.Output")))
576       Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::InvertDirection))
578         Вызывает TextureContextIteratorFunc(Output, Input)
580       Иначе
582         Вызывает TextureContextIteratorFunc(Input, Output)
```

<a id="sym-811153"></a>

## FDisplayClusterShadersTextureUtils::ForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 589 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ForEachContextByPredicate(TFunctionDisplayClusterShaders_TextureContextIterator && InFunction)
```

AST · строки 589–601

```
591 Объявляет — const FDisplayClusterShadersTextureUtilsSettings DefaultSettings;
593 Вызывает ImplForEachContextByPredicate(DefaultSettings, [&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { InFunction(Input, Output); })
600 Возвращает SharedThis(this)
```

<a id="sym-811154"></a>

## FDisplayClusterShadersTextureUtils::ForEachContextByPredicate::__anonfae115ec0202

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 596 · function

```
FDisplayClusterShadersTextureUtils::ForEachContextByPredicate::__anonfae115ec0202( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 596–598

```
593 Захват лямбды — [&]
597 Вызывает InFunction(Input, Output)
```

<a id="sym-811155"></a>

## FDisplayClusterShadersTextureUtils::ForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 603 · function

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ForEachContextByPredicate(const FDisplayClusterShadersTextureUtilsSettings & Settings,TFunctionDisplayClusterShaders_TextureContextIterator && InFunction)
```

AST · строки 603–615

```
607 Вызывает ImplForEachContextByPredicate(Settings, [&]( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output) { InFunction(Input, Output); })
614 Возвращает SharedThis(this)
```

<a id="sym-811156"></a>

## FDisplayClusterShadersTextureUtils::ForEachContextByPredicate::__anonfae115ec0302

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 610 · function

```
FDisplayClusterShadersTextureUtils::ForEachContextByPredicate::__anonfae115ec0302( const FDisplayClusterShadersTextureViewportContext& Input, const FDisplayClusterShadersTextureViewportContext& Output)
```

Лямбда AST · строки 610–612

```
607 Захват лямбды — [&]
611 Вызывает InFunction(Input, Output)
```

<a id="sym-811157"></a>

## FDisplayClusterShadersTextureUtils::ShouldUseResampleShader

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 617 · function

```
bool FDisplayClusterShadersTextureUtils::ShouldUseResampleShader(const FDisplayClusterShadersTextureViewportContext & InputTextureContext,const FDisplayClusterShadersTextureViewportContext & OutputTextureContext,const FDisplayClusterShadersTextureUtilsSettings & Settings) const
```

AST · строки 617–663

```
622 Объявляет — using namespace UE::DisplayClusterShaders::Private;
624 Если (Settings.HasAnyFlags( EDisplayClusterShaderTextureUtilsFlags::EnableLinearAlphaFeather | EDisplayClusterShaderTextureUtilsFlags::EnableSmoothAlphaFeather))
629   Возвращает true
632 Если (Settings.ColorMask != EColorWriteMask::CW_RGBA)
635   Возвращает true
638 Если (Settings.OverrideAlpha != EDisplayClusterShaderTextureUtilsOverrideAlpha::None)
641   Возвращает true
644 Если (InputTextureContext.Rect.Size() != OutputTextureContext.Rect.Size())
647   Возвращает true
650 Если (GetPixelFormat(InputTextureContext) != GetPixelFormat(OutputTextureContext))
653   Возвращает true
656 Если (InputTextureContext.ColorEncoding != OutputTextureContext.ColorEncoding)
659   Возвращает true
662 Возвращает false
```

<a id="sym-811158"></a>

## FDisplayClusterShadersRHITextureUtils::TransitionAndCopyTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 668 · function

```
bool FDisplayClusterShadersRHITextureUtils::TransitionAndCopyTexture(const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 668–680

```
670 Если (Input.TextureRDG && Output.TextureRDG)
672   Возвращает FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread(GetOrCreateRDGBuilder(), Input, Output, Settings)
674 Иначе
674   Если (Input.TextureRHI && Output.TextureRHI)
676     Возвращает FDisplayClusterShadersCopyTexture::TransitionAndCopyTexture_RenderThread(RHICmdList, Input, Output, Settings)
679 Возвращает false
```

<a id="sym-811159"></a>

## FDisplayClusterShadersRHITextureUtils::ResampleColorEncodingCopyRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 682 · function

```
bool FDisplayClusterShadersRHITextureUtils::ResampleColorEncodingCopyRect(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 682–694

```
684 Если (Input.TextureRDG && Output.TextureRDG)
686   Возвращает FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread(GetOrCreateRDGBuilder(), Input, Output, Settings)
688 Иначе
688   Если (Input.TextureRHI && Output.TextureRHI)
690     Возвращает FDisplayClusterShadersCopyTexture::ColorEncodingCopyRect_RenderThread(RHICmdList, Input, Output, Settings)
693 Возвращает false
```

<a id="sym-811160"></a>

## FDisplayClusterShadersRHITextureUtils::CloneTextureViewportResourceForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 696 · function

```
bool FDisplayClusterShadersRHITextureUtils::CloneTextureViewportResourceForRenderPass(FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,const TCHAR * InDebugName)
```

AST · строки 696–709

```
701 Объявляет — using namespace UE::DisplayClusterShaders::Private;
703 Если (ShouldUseRDG() || InTextureViewport.TextureRDG)
705   Возвращает CloneTextureViewportResource(GetOrCreateRDGBuilder(), OutTextureViewport, InTextureViewport, InDebugName)
708 Возвращает CloneTextureViewportResource(RHICmdList, OutTextureViewport, InTextureViewport, PooledRenderTargets, InDebugName)
```

<a id="sym-811161"></a>

## FDisplayClusterShadersRHITextureUtils::InitializeTextureViewportForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 711 · function

```
bool FDisplayClusterShadersRHITextureUtils::InitializeTextureViewportForRenderPass(FDisplayClusterShadersTextureViewport & InOutTextureViewport,const TCHAR * InDebugName)
```

AST · строки 711–723

```
715 Объявляет — using namespace UE::DisplayClusterShaders::Private;
717 Если (ShouldUseRDG() || InOutTextureViewport.TextureRDG)
719   Возвращает InitializeTextureViewport(GetOrCreateRDGBuilder(), InOutTextureViewport, InDebugName)
722 Возвращает InitializeTextureViewport(RHICmdList, InOutTextureViewport)
```

<a id="sym-811162"></a>

## FDisplayClusterShadersRDGTextureUtils::CloneTextureViewportResourceForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 728 · function

```
bool FDisplayClusterShadersRDGTextureUtils::CloneTextureViewportResourceForRenderPass(FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,const TCHAR * InDebugName)
```

AST · строки 728–736

```
733 Объявляет — using namespace UE::DisplayClusterShaders::Private;
735 Возвращает CloneTextureViewportResource(GraphBuilder, OutTextureViewport, InTextureViewport, InDebugName)
```

<a id="sym-811163"></a>

## FDisplayClusterShadersRDGTextureUtils::InitializeTextureViewportForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 738 · function

```
bool FDisplayClusterShadersRDGTextureUtils::InitializeTextureViewportForRenderPass(FDisplayClusterShadersTextureViewport & InOutTextureViewport,const TCHAR * InDebugName)
```

AST · строки 738–745

```
742 Объявляет — using namespace UE::DisplayClusterShaders::Private;
744 Возвращает InitializeTextureViewport(GraphBuilder, InOutTextureViewport, InDebugName)
```

<a id="sym-811164"></a>

## FDisplayClusterShadersRDGTextureUtils::TransitionAndCopyTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 747 · function

```
bool FDisplayClusterShadersRDGTextureUtils::TransitionAndCopyTexture(const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

Возвращает результат FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread с аргументами GraphBuilder, Input, Output, Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread(GraphBuilder, Input, Output, Settings)
```

<a id="sym-811165"></a>

## FDisplayClusterShadersRDGTextureUtils::ResampleColorEncodingCopyRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.cpp, строка 752 · function

```
bool FDisplayClusterShadersRDGTextureUtils::ResampleColorEncodingCopyRect(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

Возвращает результат FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread с аргументами GraphBuilder, Input, Output, Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread(GraphBuilder, Input, Output, Settings)
```

<a id="sym-811166"></a>

## FDisplayClusterShadersTextureUtils::~FDisplayClusterShadersTextureUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 17 · prototype

```
FDisplayClusterShadersTextureUtils::~FDisplayClusterShadersTextureUtils()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811167"></a>

## FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 24 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0812.md#sym-811137)

Комментарий исходника

```
Return new instance of the resource utils.

@param RHICmdList   - RHI API
```

<a id="sym-811168"></a>

## FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 30 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::CreateTextureUtils_RenderThread(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0812.md#sym-811138)

Комментарий исходника

```
Return new instance of the resource utils.
@param GraphBuilder - RDG builder
```

<a id="sym-811169"></a>

## FDisplayClusterShadersTextureUtils::ResolveTextureContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 35 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ResolveTextureContext(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output)
```

[Разбор связанной реализации](symbols-0812.md#sym-811139)

Комментарий исходника

```
~Begin IDisplayClusterShadersTextureUtils
```

<a id="sym-811170"></a>

## FDisplayClusterShadersTextureUtils::ResolveTextureContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 36 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ResolveTextureContext(const FDisplayClusterShadersTextureUtilsSettings & InSettings,const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output)
```

[Разбор связанной реализации](symbols-0812.md#sym-811144)

<a id="sym-811171"></a>

## FDisplayClusterShadersTextureUtils::Resolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 38 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::Resolve()
```

[Разбор связанной реализации](symbols-0812.md#sym-811140)

<a id="sym-811172"></a>

## FDisplayClusterShadersTextureUtils::Resolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 39 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::Resolve(const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811142)

<a id="sym-811173"></a>

## FDisplayClusterShadersTextureUtils::ForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 41 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ForEachContextByPredicate(TFunctionDisplayClusterShaders_TextureContextIterator && InFunction)
```

[Разбор связанной реализации](symbols-0812.md#sym-811153)

<a id="sym-811174"></a>

## FDisplayClusterShadersTextureUtils::ForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 42 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::ForEachContextByPredicate(const FDisplayClusterShadersTextureUtilsSettings & Settings,TFunctionDisplayClusterShaders_TextureContextIterator && InFunction)
```

[Разбор связанной реализации](symbols-0812.md#sym-811155)

<a id="sym-811175"></a>

## FDisplayClusterShadersTextureUtils::SetInput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 44 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetInput(const FDisplayClusterShadersTextureViewport & InTextureViewport,const int32 InContextNum=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0812.md#sym-811150)

<a id="sym-811176"></a>

## FDisplayClusterShadersTextureUtils::SetOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 45 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetOutput(const FDisplayClusterShadersTextureViewport & InTextureViewport,const int32 InContextNum=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0812.md#sym-811151)

<a id="sym-811177"></a>

## FDisplayClusterShadersTextureUtils::SetInput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 47 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetInput(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType,const int32 InContextNum=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0812.md#sym-811148)

<a id="sym-811178"></a>

## FDisplayClusterShadersTextureUtils::SetOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 48 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetOutput(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType,const int32 InContextNum=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0812.md#sym-811149)

<a id="sym-811179"></a>

## FDisplayClusterShadersTextureUtils::SetInputEncoding

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 51 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetInputEncoding(const FDisplayClusterColorEncoding & InColorEncoding)
```

[Разбор связанной реализации](symbols-0812.md#sym-811146)

<a id="sym-811180"></a>

## FDisplayClusterShadersTextureUtils::SetOutputEncoding

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 52 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> FDisplayClusterShadersTextureUtils::SetOutputEncoding(const FDisplayClusterColorEncoding & InColorEncoding)
```

[Разбор связанной реализации](symbols-0812.md#sym-811147)

<a id="sym-811181"></a>

## FDisplayClusterShadersTextureUtils::GetInputTextureParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 54 · function

```
const FDisplayClusterShadersTextureParameters & FDisplayClusterShadersTextureUtils::GetInputTextureParameters() const
```

Границы Ctags · строки 54–57

```
56 Возвращает InputTextureParameters
```

<a id="sym-811182"></a>

## FDisplayClusterShadersTextureUtils::GetOutputTextureParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 58 · function

```
const FDisplayClusterShadersTextureParameters & FDisplayClusterShadersTextureUtils::GetOutputTextureParameters() const
```

Границы Ctags · строки 58–61

```
60 Возвращает OutputTextureParameters
```

<a id="sym-811183"></a>

## FDisplayClusterShadersTextureUtils::ShouldUseRDG

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 67 · function

```
bool FDisplayClusterShadersTextureUtils::ShouldUseRDG() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-811184"></a>

## FDisplayClusterShadersTextureUtils::TransitionAndCopyTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 81 · function

```
bool FDisplayClusterShadersTextureUtils::TransitionAndCopyTexture(const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–87

```
86 Возвращает false
```

<a id="sym-811185"></a>

## FDisplayClusterShadersTextureUtils::ResampleColorEncodingCopyRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 98 · function

```
bool FDisplayClusterShadersTextureUtils::ResampleColorEncodingCopyRect(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–104

```
103 Возвращает false
```

<a id="sym-811186"></a>

## FDisplayClusterShadersTextureUtils::CloneTextureViewportResourceForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 114 · function

```
bool FDisplayClusterShadersTextureUtils::CloneTextureViewportResourceForRenderPass(FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,const TCHAR * InDebugName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–120

```
119 Возвращает false
```

<a id="sym-811187"></a>

## FDisplayClusterShadersTextureUtils::InitializeTextureViewportForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 125 · function

```
bool FDisplayClusterShadersTextureUtils::InitializeTextureViewportForRenderPass(FDisplayClusterShadersTextureViewport & InOutTextureViewport,const TCHAR * InDebugName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–130

```
129 Возвращает true
```

<a id="sym-811188"></a>

## FDisplayClusterShadersTextureUtils::ImplementTextureContextResolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 141 · prototype

```
bool FDisplayClusterShadersTextureUtils::ImplementTextureContextResolve(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811141)

Комментарий исходника

```
Implements texture context resolving

@param Input    - Input texture with rect
@param Output   - Output texture with rect
@param Settings - current settings

@return false, if it isn't possible
```

<a id="sym-811189"></a>

## FDisplayClusterShadersTextureUtils::GetTextureParametersFromViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 154 · prototype

```
FDisplayClusterShadersTextureParameters FDisplayClusterShadersTextureUtils::GetTextureParametersFromViewport(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType)
```

[Разбор связанной реализации](symbols-0812.md#sym-811145)

Комментарий исходника

```
Get texture parameter from the nDisplay viewport resourece

@param InViewportProxy  - viewport proxy object with resources to retrieve
@param InResourceType   - Type of the viewport resource

@return themself
```

<a id="sym-811190"></a>

## FDisplayClusterShadersTextureUtils::ShouldUseResampleShader

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 164 · prototype

```
bool FDisplayClusterShadersTextureUtils::ShouldUseResampleShader(const FDisplayClusterShadersTextureViewportContext & InputTextureContext,const FDisplayClusterShadersTextureViewportContext & OutputTextureContext,const FDisplayClusterShadersTextureUtilsSettings & Settings) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811157)

Комментарий исходника

```
Returns true if a resampling shader should be used to copy this texture.

@param InputTextureContext  - input texture context
@param OutputTextureContext - output texture context
@param Settings             - current settings
```

<a id="sym-811191"></a>

## FDisplayClusterShadersTextureUtils::ImplForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 171 · prototype

```
void FDisplayClusterShadersTextureUtils::ImplForEachContextByPredicate(const FDisplayClusterShadersTextureUtilsSettings & Settings,TFunctionDisplayClusterShaders_TextureContextIterator && TextureContextIteratorFunc)
```

[Разбор связанной реализации](symbols-0812.md#sym-811152)

Комментарий исходника

```
Iterate through contexts matching these settings.
```

<a id="sym-811192"></a>

## FDisplayClusterShadersRHITextureUtils::~FDisplayClusterShadersRHITextureUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 190 · function

```
FDisplayClusterShadersRHITextureUtils::~FDisplayClusterShadersRHITextureUtils()
```

AST · строки 190–201

```
192 Если (GraphBuilderUniquePtr)
195   Вызывает GraphBuilderUniquePtr->Execute()
196   Вызывает GraphBuilderUniquePtr.Reset()
200 Вызывает PooledRenderTargets.Reset()
```

<a id="sym-811193"></a>

## FDisplayClusterShadersRHITextureUtils::FDisplayClusterShadersRHITextureUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 203 · function

```
FDisplayClusterShadersRHITextureUtils::FDisplayClusterShadersRHITextureUtils(FRHICommandListImmediate & InRHICmdList)
```

AST · строки 203–205

```
204 Инициализирует — : FDisplayClusterShadersTextureUtils(), RHICmdList(InRHICmdList)
205 Пустое тело функции.
```

<a id="sym-811194"></a>

## FDisplayClusterShadersRHITextureUtils::GetOrCreateRDGBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 209 · function

```
FRDGBuilder & FDisplayClusterShadersRHITextureUtils::GetOrCreateRDGBuilder()
```

Границы Ctags · строки 209–217

```
211 Если (!GraphBuilderUniquePtr.IsValid())
213   Записывает в GraphBuilderUniquePtr значение MakeUnique<FRDGBuilder>(RHICmdList)
216 Возвращает *GraphBuilderUniquePtr
```

<a id="sym-811195"></a>

## FDisplayClusterShadersRHITextureUtils::TransitionAndCopyTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 222 · prototype

```
bool FDisplayClusterShadersRHITextureUtils::TransitionAndCopyTexture(const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811158)

Комментарий исходника

```
~Begin FDisplayClusterShadersTextureUtils
```

<a id="sym-811196"></a>

## FDisplayClusterShadersRHITextureUtils::ResampleColorEncodingCopyRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 223 · prototype

```
bool FDisplayClusterShadersRHITextureUtils::ResampleColorEncodingCopyRect(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811159)

<a id="sym-811197"></a>

## FDisplayClusterShadersRHITextureUtils::CloneTextureViewportResourceForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 224 · prototype

```
bool FDisplayClusterShadersRHITextureUtils::CloneTextureViewportResourceForRenderPass(FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811160)

<a id="sym-811198"></a>

## FDisplayClusterShadersRHITextureUtils::InitializeTextureViewportForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 225 · prototype

```
bool FDisplayClusterShadersRHITextureUtils::InitializeTextureViewportForRenderPass(FDisplayClusterShadersTextureViewport & InOutTextureViewport,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811161)

<a id="sym-811199"></a>

## FDisplayClusterShadersRHITextureUtils::ShouldUseRDG

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 227 · function

```
bool FDisplayClusterShadersRHITextureUtils::ShouldUseRDG() const
```

Возвращает результат GraphBuilderUniquePtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает GraphBuilderUniquePtr.IsValid()
```

<a id="sym-811200"></a>

## FDisplayClusterShadersRDGTextureUtils::~FDisplayClusterShadersRDGTextureUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 252 · prototype

```
FDisplayClusterShadersRDGTextureUtils::~FDisplayClusterShadersRDGTextureUtils()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811201"></a>

## FDisplayClusterShadersRDGTextureUtils::FDisplayClusterShadersRDGTextureUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 253 · function

```
FDisplayClusterShadersRDGTextureUtils::FDisplayClusterShadersRDGTextureUtils(FRDGBuilder & InGraphBuilder)
```

AST · строки 253–255

```
254 Инициализирует — : FDisplayClusterShadersTextureUtils(), GraphBuilder(InGraphBuilder)
255 Пустое тело функции.
```

<a id="sym-811202"></a>

## FDisplayClusterShadersRDGTextureUtils::GetOrCreateRDGBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 259 · function

```
FRDGBuilder & FDisplayClusterShadersRDGTextureUtils::GetOrCreateRDGBuilder()
```

Границы Ctags · строки 259–262

```
261 Возвращает GraphBuilder
```

<a id="sym-811203"></a>

## FDisplayClusterShadersRDGTextureUtils::TransitionAndCopyTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 267 · prototype

```
bool FDisplayClusterShadersRDGTextureUtils::TransitionAndCopyTexture(const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811164)

Комментарий исходника

```
~Begin FDisplayClusterShadersTextureUtils
```

<a id="sym-811204"></a>

## FDisplayClusterShadersRDGTextureUtils::ResampleColorEncodingCopyRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 268 · prototype

```
bool FDisplayClusterShadersRDGTextureUtils::ResampleColorEncodingCopyRect(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811165)

<a id="sym-811205"></a>

## FDisplayClusterShadersRDGTextureUtils::CloneTextureViewportResourceForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 269 · prototype

```
bool FDisplayClusterShadersRDGTextureUtils::CloneTextureViewportResourceForRenderPass(FDisplayClusterShadersTextureViewport & OutTextureViewport,const FDisplayClusterShadersTextureViewport & InTextureViewport,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811162)

<a id="sym-811206"></a>

## FDisplayClusterShadersRDGTextureUtils::InitializeTextureViewportForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 270 · prototype

```
bool FDisplayClusterShadersRDGTextureUtils::InitializeTextureViewportForRenderPass(FDisplayClusterShadersTextureViewport & InOutTextureViewport,const TCHAR * InDebugName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811163)

<a id="sym-811207"></a>

## FDisplayClusterShadersRDGTextureUtils::ShouldUseRDG

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/DisplayClusterShadersTextureUtils.h, строка 271 · function

```
bool FDisplayClusterShadersRDGTextureUtils::ShouldUseRDG() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–274

```
273 Возвращает true
```

<a id="sym-811208"></a>

## UE::DisplayClusterShaders::Private::GetBlendStateRHI

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 38 · function

```
FRHIBlendState * UE::DisplayClusterShaders::Private::GetBlendStateRHI(const EColorWriteMask InColorMask)
```

AST · строки 38–53

```
40 Если (InColorMask == EColorWriteMask::CW_ALPHA)
43   Возвращает TStaticBlendState <CW_ALPHA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
46 Иначе
46   Если (InColorMask == EColorWriteMask::CW_RGB)
49     Возвращает TStaticBlendState <CW_RGB, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
52 Возвращает TStaticBlendState<>::GetRHI()
```

<a id="sym-811209"></a>

## UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPSPermutation::ShouldCompileCommonPSPermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 103 · function

```
bool UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPSPermutation::ShouldCompileCommonPSPermutation(const FCommonPSDomain & PermutationVector)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-811210"></a>

## UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 140 · prototype

```
UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::DECLARE_GLOBAL_SHADER(FColorEncodingCopyRectPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811211"></a>

## UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 141 · prototype

```
UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::SHADER_USE_PARAMETER_STRUCT(FColorEncodingCopyRectPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811212"></a>

## UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 146 · function

```
bool UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 146–155

```
149 Если (!IsPCPlatform(Parameters.Platform))
151   Возвращает false
154 Возвращает FColorEncodingCopyRectPSPermutation::ShouldCompileCommonPSPermutation(FPermutationDomain(Parameters.PermutationId))
```

<a id="sym-811213"></a>

## UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::InitializeShaderParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 158 · function

```
bool UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::InitializeShaderParameters(const FDisplayClusterShadersTextureViewportContext & Input,const FIntPoint & InputTextureSize,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings,FParameters & OutParameters,FColorEncodingCopyRectPSPermutation::FCommonPSDomain & OutPermutationVector)
```

AST · строки 158–374

```
166 Записывает в OutParameters.InputTextureSampler значение (Input.Rect.Size() == Output.Rect.Size()) ? TStaticSamplerState<SF_Point>::GetRHI() // Use the 'Point' sampler if the input and output texture sizes are equal : TStaticSamplerState<SF_Bilinear>::GetRHI()
173 Записывает в OutParameters.Encodings значение FUint32Vector::ZeroValue
174 Записывает в OutParameters.DisplayGamma значение FVector3f(1.f, 1.f, 1.f)
177 Записывает в OutParameters.InnerFeatherMargins значение OutParameters.OuterFeatherMargins = FVector4f::Zero()
180 Объявляет — const bool UseGammaEncoding = (Settings.ColorMask & EColorWriteMask::CW_RGB) && !Input.ColorEncoding.IsEqualsGammaEncoding(Output.ColorEncoding);
184 Если (UseGammaEncoding)
187   Объявляет — const float DefaultDisplayGamma = UTextureRenderTarget::GetDefaultDisplayGamma();
188   Объявляет — const float SrcGamma = (Input.ColorEncoding.GammaValue > 0) ? Input.ColorEncoding.GammaValue : DefaultDisplayGamma;
189   Объявляет — const float DestGamma = (Output.ColorEncoding.GammaValue > 0) ? Output.ColorEncoding.GammaValue : DefaultDisplayGamma;
191   Если (Input.ColorEncoding.Encoding == Output.ColorEncoding.Encoding && Input.ColorEncoding.Encoding == EDisplayClusterColorEncoding::Gamma)
195     Записывает в OutParameters.Encodings.X значение static_cast<uint32>(ESourceEncoding::Gamma)
196     Записывает в OutParameters.DisplayGamma.X значение SrcGamma / DestGamma
197     Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeInput>(true)
199   Иначе
202     Выбор ветви — switch (Input.ColorEncoding.Encoding)
204       Ветка EDisplayClusterColorEncoding::Gamma
205         Записывает в OutParameters.Encodings.X значение static_cast<uint32>(ESourceEncoding::Gamma)
206         Записывает в OutParameters.DisplayGamma.X значение SrcGamma
207         Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeInput>(true)
208         Выходит из ближайшего цикла или switch — break;
210       Ветка EDisplayClusterColorEncoding::sRGB
211         Записывает в OutParameters.Encodings.X значение static_cast<uint32>(ESourceEncoding::sRGB)
212         Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeInput>(true)
213         Выходит из ближайшего цикла или switch — break;
215       Ветка EDisplayClusterColorEncoding::MediaPQ
216         Записывает в OutParameters.Encodings.X значение static_cast<uint32>(ESourceEncoding::MediaPQ)
217         Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeInput>(true)
218         Выходит из ближайшего цикла или switch — break;
220       Ветка default
221         Выходит из ближайшего цикла или switch — break;
225     Выбор ветви — switch (Output.ColorEncoding.Encoding)
227       Ветка EDisplayClusterColorEncoding::Gamma
228         Записывает в OutParameters.Encodings.Y значение static_cast<uint32>(ESourceEncoding::Gamma)
229         Записывает в OutParameters.DisplayGamma.Y значение 1.0f / DestGamma
230         Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeOutput>(true)
231         Выходит из ближайшего цикла или switch — break;
233       Ветка EDisplayClusterColorEncoding::sRGB
234         Записывает в OutParameters.Encodings.Y значение static_cast<uint32>(ESourceEncoding::sRGB)
235         Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeOutput>(true)
236         Выходит из ближайшего цикла или switch — break;
238       Ветка EDisplayClusterColorEncoding::MediaPQ
239         Записывает в OutParameters.Encodings.Y значение static_cast<uint32>(ESourceEncoding::MediaPQ)
240         Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationEncodeOutput>(true)
241         Выходит из ближайшего цикла или switch — break;
243       Ветка default
244         Выходит из ближайшего цикла или switch — break;
250 Записывает в OutParameters.ColorPremultiply значение FUint32Vector::ZeroValue
252 Если (Input.ColorEncoding.Premultiply != Output.ColorEncoding.Premultiply || (UseGammaEncoding && Input.ColorEncoding.Premultiply != EDisplayClusterColorPremultiply::None))
255   Выбор ветви — switch (Input.ColorEncoding.Premultiply)
257     Ветка EDisplayClusterColorPremultiply::Premultiply
258       Записывает в OutParameters.ColorPremultiply.X значение static_cast<uint32>(EColorPremultiply::Alpha)
259       Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationColorPremultiply>(true)
260       Выходит из ближайшего цикла или switch — break;
261     Ветка EDisplayClusterColorPremultiply::InvertPremultiply
262       Записывает в OutParameters.ColorPremultiply.X значение static_cast<uint32>(EColorPremultiply::InvertedAlpha)
263       Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationColorPremultiply>(true)
264       Выходит из ближайшего цикла или switch — break;
265     Ветка default
266       Выходит из ближайшего цикла или switch — break;
268   Выбор ветви — switch (Output.ColorEncoding.Premultiply)
270     Ветка EDisplayClusterColorPremultiply::Premultiply
271       Записывает в OutParameters.ColorPremultiply.Y значение static_cast<uint32>(EColorPremultiply::Alpha)
272       Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationColorPremultiply>(true)
273       Выходит из ближайшего цикла или switch — break;
274     Ветка EDisplayClusterColorPremultiply::InvertPremultiply
275       Записывает в OutParameters.ColorPremultiply.Y значение static_cast<uint32>(EColorPremultiply::InvertedAlpha)
276       Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationColorPremultiply>(true)
277       Выходит из ближайшего цикла или switch — break;
278     Ветка default
279       Выходит из ближайшего цикла или switch — break;
284 Выбор ветви — switch(Settings.OverrideAlpha)
286   Ветка EDisplayClusterShaderTextureUtilsOverrideAlpha::Invert_Alpha
287     Записывает в OutParameters.Encodings.Z значение static_cast<uint32>(EOverrideAlpha::Invert)
288     Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationOverrideAlpha>(true)
289     Выходит из ближайшего цикла или switch — break;
291   Ветка EDisplayClusterShaderTextureUtilsOverrideAlpha::Set_Alpha_One
292     Записывает в OutParameters.Encodings.Z значение static_cast<uint32>(EOverrideAlpha::One)
293     Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationOverrideAlpha>(true)
294     Выходит из ближайшего цикла или switch — break;
296   Ветка EDisplayClusterShaderTextureUtilsOverrideAlpha::Set_Alpha_Zero
297     Записывает в OutParameters.Encodings.Z значение static_cast<uint32>(EOverrideAlpha::Zero)
298     Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationOverrideAlpha>(true)
299     Выходит из ближайшего цикла или switch — break;
303 Если (Settings.HasAnyFlags( EDisplayClusterShaderTextureUtilsFlags::EnableLinearAlphaFeather | EDisplayClusterShaderTextureUtilsFlags::EnableSmoothAlphaFeather))
308   Вызывает OutPermutationVector.Set<FColorEncodingCopyRectPSPermutation::FPermutationOverrideAlpha>(true)
311   Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::EnableLinearAlphaFeather))
314     Записывает в OutParameters.ColorPremultiply.Z значение static_cast<uint32>(ESideFeather::Linear)
316   Иначе
316     Если (Settings.HasAnyFlags(EDisplayClusterShaderTextureUtilsFlags::EnableSmoothAlphaFeather))
319       Записывает в OutParameters.ColorPremultiply.Z значение static_cast<uint32>(ESideFeather::Smooth)
340   Объявляет — FIntRect InnerRect = Input.Rect;
341   Вызывает Settings.SideMargins.ApplyClampedInsetToRect(InnerRect)
343   Объявляет — const FIntRect OuterRect = Input.Rect;
345   Объявляет — const float Width = static_cast<float>(InputTextureSize.X);
346   Объявляет — const float Height = static_cast<float>(InputTextureSize.Y);
349   Записывает в OutParameters.InnerFeatherMargins.X значение float(InnerRect.Min.X) / Width
350   Записывает в OutParameters.OuterFeatherMargins.X значение float(OuterRect.Min.X) / Width
353   Записывает в OutParameters.InnerFeatherMargins.Y значение 1.0f - (float(InnerRect.Max.X) / Width)
354   Записывает в OutParameters.OuterFeatherMargins.Y значение 1.0f - (float(OuterRect.Max.X) / Width)
357   Записывает в OutParameters.InnerFeatherMargins.Z значение float(InnerRect.Min.Y) / Height
358   Записывает в OutParameters.OuterFeatherMargins.Z значение float(OuterRect.Min.Y) / Height
361   Записывает в OutParameters.InnerFeatherMargins.W значение 1.0f - (float(InnerRect.Max.Y) / Height)
362   Записывает в OutParameters.OuterFeatherMargins.W значение 1.0f - (float(OuterRect.Max.Y) / Height)
366 Если (!FColorEncodingCopyRectPSPermutation::ShouldCompileCommonPSPermutation(OutPermutationVector))
368   Вызывает UE_LOGF(LogDisplayClusterShaders, Warning, "Invalid permutation vector %d for shader `FColorEncodingCopyRectPS`", OutPermutationVector.ToDimensionValueId())
370   Возвращает false
373 Возвращает true
```

<a id="sym-811214"></a>

## UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::RenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 377 · function

```
bool UE::DisplayClusterShaders::Private::FColorEncodingCopyRectPS::RenderPass(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DestTexture,const FDisplayClusterShadersTextureViewportContext & InputContext,const FDisplayClusterShadersTextureViewportContext & OutputContext,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 377–465

```
385 Если (!SrcTexture || !DestTexture)
387   Возвращает false
390 Ветка препроцессора — #if UE_BUILD_DEBUG
392   Вызывает check(EnumHasAnyFlags(DestTexture->GetDesc().Flags, ETextureCreateFlags::RenderTargetable))
395 Объявляет — const FIntPoint& SrcTextureSize = SrcTexture->GetDesc().Extent;
396 Объявляет — const FIntPoint& DestTextureSize = DestTexture->GetDesc().Extent;
399 Объявляет — FParameters PixelShaderParameters;
400 Объявляет — FColorEncodingCopyRectPSPermutation::FCommonPSDomain PermutationVector;
401 Если (!InitializeShaderParameters(InputContext, SrcTextureSize, OutputContext, Settings, PixelShaderParameters, PermutationVector))
403   Возвращает false
405 Записывает в PixelShaderParameters.InputTexture значение SrcTexture
407 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
408 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
409 Объявляет — TShaderMapRef<FColorEncodingCopyRectPS> PixelShader(ShaderMap, PermutationVector);
410 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
413   Возвращает false
416 Объявляет — const FIntRect& SrcRect = InputContext.Rect;
417 Объявляет — const FIntRect& DestRect = OutputContext.Rect;
419 Объявляет — FRHIRenderPassInfo RPInfo(DestTexture, ERenderTargetActions::Load_Store);
420 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay.Shaders.ColorEncodingCopyRect"))
423 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, DestTextureSize.X, DestTextureSize.Y, 1.0f)
425 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
426 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
428 Если (Settings.HasAnyFlags( EDisplayClusterShaderTextureUtilsFlags::EnableLinearAlphaFeather | EDisplayClusterShaderTextureUtilsFlags::EnableSmoothAlphaFeather))
433   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_One, BF_One>::GetRHI()
435 Иначе
437   Записывает в GraphicsPSOInit.BlendState значение GetBlendStateRHI(Settings.ColorMask)
440 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
441 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
443 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
444 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
445 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
446 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
448 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
450 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PixelShaderParameters)
452 Вызывает UE::Renderer::PostProcess::DrawRectangle( RHICmdList, VertexShader, DestRect.Min.X, DestRect.Min.Y, DestRect.Size().X, DestRect.Size().Y, SrcRect.Min.X, SrcRect.Min.Y, SrcRect.Size().X, SrcRect.Size().Y, DestTextureSize, SrcTextureSize )
462 Вызывает RHICmdList.EndRenderPass()
464 Возвращает true
```

<a id="sym-811215"></a>

## UE::DisplayClusterShaders::Private::GetRHICopyTextureInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 471 · function

```
FRHICopyTextureInfo UE::DisplayClusterShaders::Private::GetRHICopyTextureInfo(const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

AST · строки 471–487

```
476 Объявляет — FRHICopyTextureInfo OutCopyInfo;
478 Записывает в OutCopyInfo.SourceSliceIndex значение InSettings.SourceSliceIndex
479 Записывает в OutCopyInfo.DestSliceIndex значение InSettings.DestSliceIndex
481 Записывает в OutCopyInfo.SourcePosition значение FIntVector(Input.Rect.Min.X, Input.Rect.Min.Y, 0)
482 Записывает в OutCopyInfo.DestPosition значение FIntVector(Output.Rect.Min.X, Output.Rect.Min.Y, 0)
484 Записывает в OutCopyInfo.Size значение FIntVector(Output.Rect.Width(), Output.Rect.Height(), 1)
486 Возвращает OutCopyInfo
```

<a id="sym-811216"></a>

## FDisplayClusterShadersCopyTexture::ColorEncodingCopyRect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 490 · function

```
bool FDisplayClusterShadersCopyTexture::ColorEncodingCopyRect_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 490–506

```
496 Объявляет — using namespace UE::DisplayClusterShaders::Private;
498 Вызывает RHICmdList.Transition(FRHITransitionInfo(Input.TextureRHI, ERHIAccess::Unknown, ERHIAccess::SRVMask))
499 Вызывает RHICmdList.Transition(FRHITransitionInfo(Output.TextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
501 Объявляет — bool bResult = FColorEncodingCopyRectPS::RenderPass(RHICmdList, Input.TextureRHI, Output.TextureRHI, Input, Output, Settings);
503 Вызывает RHICmdList.Transition(FRHITransitionInfo(Output.TextureRHI, ERHIAccess::Unknown, ERHIAccess::SRVMask))
505 Возвращает bResult
```

<a id="sym-811217"></a>

## FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 511 · function

```
bool FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 511–552

```
517 Объявляет — using namespace UE::DisplayClusterShaders::Private;
519 Если (!Input.TextureRDG || !Output.TextureRDG)
521   Возвращает false
525 Объявляет — FDisplayClusterScreenPixelShaderTextureParameters* Parameters = GraphBuilder.AllocParameters<FDisplayClusterScreenPixelShaderTextureParameters>();
526 Записывает в Parameters->Input значение Input.TextureRDG
527 Записывает в Parameters->Output значение Output.TextureRDG
529 Если (Input.bExternalTextureRDG)
531   Вызывает GraphBuilder.SetTextureAccessFinal(Input.TextureRDG, ERHIAccess::SRVGraphics)
533 Если (Output.bExternalTextureRDG)
535   Вызывает GraphBuilder.SetTextureAccessFinal(Output.TextureRDG, ERHIAccess::RTV)
538 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("nDisplayShaders.ResampleTexture"), Parameters, ERDGPassFlags::Raster | ERDGPassFlags::SkipRenderPass | ERDGPassFlags::NeverCull, [Parameters, Input, Output, Settings](FRHICommandListImmediate& RHICmdList) { FColorEncodingCopyRectPS::RenderPass( RHICmdList, Parameters->Input->GetRHI(), Parameters->Output->GetRHI(), Input, Output, Settings); })
551 Возвращает true
```

<a id="sym-811218"></a>

## FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread::__anon25882def0102

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 543 · function

```
FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread::__anon25882def0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 543–549

```
542 Захват лямбды — [Parameters, Input, Output, Settings]
544 Вызывает FColorEncodingCopyRectPS::RenderPass( RHICmdList, Parameters->Input->GetRHI(), Parameters->Output->GetRHI(), Input, Output, Settings)
```

<a id="sym-811219"></a>

## FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 557 · function

```
bool FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & Settings)
```

AST · строки 557–595

```
563 Объявляет — using namespace UE::DisplayClusterShaders::Private;
565 Если (!Input.TextureRDG || !Output.TextureRDG)
567   Возвращает false
570 Если (Input.Rect.Size() != Output.Rect.Size())
572   Возвращает false
576 Объявляет — FDisplayClusterCopyTextureParameters* Parameters = GraphBuilder.AllocParameters<FDisplayClusterCopyTextureParameters>();
577 Записывает в Parameters->Input значение Input.TextureRDG
578 Записывает в Parameters->Output значение Output.TextureRDG
580 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("nDisplayShaders.CopyTexture"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [ Input, Output, Settings](FRHICommandListImmediate& RHICmdList) { FRHITexture* Src = Input.TextureRDG->GetRHI(); FRHITexture* Dest = Output.TextureRDG->GetRHI(); if (Src && Dest) { TransitionAndCopyTexture(RHICmdList, Src, Dest, GetRHICopyTextureInfo(Input, Output, Settings)); } })
594 Возвращает true
```

<a id="sym-811220"></a>

## FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread::__anon25882def0202

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 585 · function

```
FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread::__anon25882def0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 585–592

```
584 Захват лямбды — [ Input, Output, Settings]
586 Объявляет — FRHITexture* Src = Input.TextureRDG->GetRHI();
587 Объявляет — FRHITexture* Dest = Output.TextureRDG->GetRHI();
588 Если (Src && Dest)
590   Вызывает TransitionAndCopyTexture(RHICmdList, Src, Dest, GetRHICopyTextureInfo(Input, Output, Settings))
```

<a id="sym-811221"></a>

## FDisplayClusterShadersCopyTexture::TransitionAndCopyTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.cpp, строка 597 · function

```
bool FDisplayClusterShadersCopyTexture::TransitionAndCopyTexture_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

AST · строки 597–621

```
603 Объявляет — using namespace UE::DisplayClusterShaders::Private;
605 Если (!Input.TextureRHI || !Output.TextureRHI)
607   Возвращает false
610 Если (Input.Rect.Size() != Output.Rect.Size())
612   Возвращает false
615 Вызывает TransitionAndCopyTexture(RHICmdList, Input.TextureRHI, Output.TextureRHI, GetRHICopyTextureInfo(Input, Output, InSettings))
620 Возвращает true
```

<a id="sym-811222"></a>

## FDisplayClusterShadersCopyTexture::ColorEncodingCopyRect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.h, строка 24 · prototype

```
bool FDisplayClusterShadersCopyTexture::ColorEncodingCopyRect_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811216)

Комментарий исходника

```
Implements texture copy via pixel shader.

@param RHICmdList   - RHI API
@param Input        - input texture context
@param Output       - output texture context
@param InSettings

@return - true if success
```

<a id="sym-811223"></a>

## FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.h, строка 39 · prototype

```
bool FDisplayClusterShadersCopyTexture::AddPassColorEncodingCopyRect_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output,const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811217)

Комментарий исходника

```
Implements texture copy via pixel shader.

@param RHICmdList   - RHI API
@param Input        - input texture context
@param Output       - output texture context
@param InSettings

@return - true if success
```

<a id="sym-811224"></a>

## FDisplayClusterShadersCopyTexture::TransitionAndCopyTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.h, строка 55 · prototype

```
bool FDisplayClusterShadersCopyTexture::TransitionAndCopyTexture_RenderThread(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811221)

Комментарий исходника

```
Call TransitionAndCopyTexture()

@param RHICmdList   - RHI API
@param Input        - input texture context
@param Output       - output texture context
@param InSettings

@return - true if success
```

<a id="sym-811225"></a>

## FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersCopyTexture.h, строка 71 · prototype

```
bool FDisplayClusterShadersCopyTexture::AddPassTransitionAndCopyTexture_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterShadersTextureViewport & Input,const FDisplayClusterShadersTextureViewport & Output,const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811219)

Комментарий исходника

```
Call TransitionAndCopyTexture()

@param GraphBuilder - RDG builder
@param Input        - input texture context
@param Output       - output texture context
@param InSettings

@return - true if success
```

<a id="sym-811226"></a>

## FDisplayClusterShadersGenerateMips::GenerateMips

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersGenerateMips.cpp, строка 10 · function

```
bool FDisplayClusterShadersGenerateMips::GenerateMips(FRHICommandListImmediate & RHICmdList,FRHITexture * InOutMipsTexture,const FDisplayClusterShaderParameters_GenerateMips & InSettings)
```

AST · строки 10–34

```
12 Если (InSettings.IsEnabled())
14   Вызывает check(InOutMipsTexture)
16   Объявляет — FGenerateMipsParams GenerateMipsParams{ InSettings.MipsSamplerFilter == TF_Nearest ? SF_Point : (InSettings.MipsSamplerFilter == TF_Trilinear ? SF_Trilinear : SF_Bilinear), InSettings.MipsAddressU == TA_Wrap ? AM_Wrap : (InSettings.MipsAddressU == TA_Mirror ? AM_Mirror : AM_Clamp), InSettings.MipsAddressV == TA_Wrap ? AM_Wrap : (InSettings.MipsAddressV == TA_Mirror ? AM_Mirror : AM_Clamp) };
20   Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
21   Объявляет — TRefCountPtr<IPooledRenderTarget> PoolRenderTarget = CreateRenderTarget(InOutMipsTexture, TEXT("nDisplayViewportMips"));
22   Объявляет — FRDGTextureRef MipOutputTexture = GraphBuilder.RegisterExternalTexture(PoolRenderTarget);
25   Объявляет — ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
26   Вызывает FGenerateMips::Execute(GraphBuilder, FeatureLevel, MipOutputTexture, GenerateMipsParams)
28   Вызывает GraphBuilder.Execute()
30   Возвращает true
33 Возвращает false
```

<a id="sym-811227"></a>

## FDisplayClusterShadersGenerateMips::GenerateMips

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersGenerateMips.h, строка 14 · prototype

```
bool FDisplayClusterShadersGenerateMips::GenerateMips(FRHICommandListImmediate & RHICmdList,FRHITexture * InOutMipsTexture,const FDisplayClusterShaderParameters_GenerateMips & InSettings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811226)

<a id="sym-811228"></a>

## UE::DisplayClusterShaders::Private::FLinearToPQPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 26 · prototype

```
UE::DisplayClusterShaders::Private::FLinearToPQPS::DECLARE_SHADER_TYPE(FLinearToPQPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811229"></a>

## UE::DisplayClusterShaders::Private::FLinearToPQPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 27 · prototype

```
UE::DisplayClusterShaders::Private::FLinearToPQPS::SHADER_USE_PARAMETER_STRUCT(FLinearToPQPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811230"></a>

## UE::DisplayClusterShaders::Private::FLinearToPQPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 37 · function

```
bool UE::DisplayClusterShaders::Private::FLinearToPQPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

AST · строки 37–46

```
40 Если (!IsPCPlatform(InParameters.Platform))
42   Возвращает false
45 Возвращает true
```

<a id="sym-811231"></a>

## UE::DisplayClusterShaders::Private::FLinearToPQPS::AllocateAndSetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 48 · function

```
FParameters * UE::DisplayClusterShaders::Private::FLinearToPQPS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,FRDGTextureRef InLinearTexture,FRDGTextureRef InOutputPQTexture)
```

AST · строки 48–55

```
50 Объявляет — FParameters* Parameters = InGraphBuilder.AllocParameters<FParameters>();
51 Записывает в Parameters->InputTexture значение InLinearTexture
52 Записывает в Parameters->InputSampler значение TStaticSamplerState<>::GetRHI()
53 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ InOutputPQTexture, ERenderTargetLoadAction::ENoAction }
54 Возвращает Parameters
```

<a id="sym-811232"></a>

## UE::DisplayClusterShaders::Private::FPQToLinearPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 65 · prototype

```
UE::DisplayClusterShaders::Private::FPQToLinearPS::DECLARE_SHADER_TYPE(FPQToLinearPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811233"></a>

## UE::DisplayClusterShaders::Private::FPQToLinearPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 66 · prototype

```
UE::DisplayClusterShaders::Private::FPQToLinearPS::SHADER_USE_PARAMETER_STRUCT(FPQToLinearPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811234"></a>

## UE::DisplayClusterShaders::Private::FPQToLinearPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 76 · function

```
bool UE::DisplayClusterShaders::Private::FPQToLinearPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

AST · строки 76–86

```
79 Если (!IsPCPlatform(InParameters.Platform))
81   Возвращает false
85 Возвращает true
```

<a id="sym-811235"></a>

## UE::DisplayClusterShaders::Private::FPQToLinearPS::AllocateAndSetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 88 · function

```
FParameters * UE::DisplayClusterShaders::Private::FPQToLinearPS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,FRDGTextureRef InPQTexture,FRDGTextureRef InOutputLinearTexture)
```

AST · строки 88–95

```
90 Объявляет — FParameters* Parameters = InGraphBuilder.AllocParameters<FParameters>();
91 Записывает в Parameters->InputTexture значение InPQTexture
92 Записывает в Parameters->InputSampler значение TStaticSamplerState<>::GetRHI()
93 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ InOutputLinearTexture, ERenderTargetLoadAction::ENoAction }
94 Возвращает Parameters
```

<a id="sym-811236"></a>

## UE::DisplayClusterShaders::Private::AddPQPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 103 · function

```
void UE::DisplayClusterShaders::Private::AddPQPass(FRDGBuilder & GraphBuilder,const FString & PassName,const FDisplayClusterShaderParameters_MediaPQ & Parameters)
```

AST · строки 103–133

```
106 Объявляет — const FIntRect ViewRect(Parameters.InputRect);
109 Объявляет — const FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)).SetTime(FGameTime()));
110 Объявляет — FSceneViewInitOptions ViewInitOptions;
111 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
112 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
113 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
114 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
115 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
116 Объявляет — FSceneView ViewInfo(ViewInitOptions);
118 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
119 Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
120 Объявляет — const TShaderMapRef<TPixelShaderType> PixelShader(GlobalShaderMap);
121 Объявляет — class TPixelShaderType::FParameters* PixelShaderParameters = PixelShader->AllocateAndSetParameters(GraphBuilder, Parameters.InputTexture, Parameters.OutputTexture);
123 Вызывает AddDrawScreenPass( GraphBuilder, FRDGEventName(*PassName), ViewInfo, FScreenPassTextureViewport{ Parameters.OutputTexture, Parameters.OutputRect }, FScreenPassTextureViewport{ Parameters.InputTexture, Parameters.InputRect }, VertexShader, PixelShader, PixelShaderParameters )
```

<a id="sym-811237"></a>

## FDisplayClusterShadersMedia::AddLinearToPQPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 136 · function

```
void FDisplayClusterShadersMedia::AddLinearToPQPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters)
```

AST · строки 136–142

```
138 Объявляет — using namespace UE::DisplayClusterShaders::Private;
141 Вызывает AddPQPass<FLinearToPQPS>(GraphBuilder, TEXT("FDCShadersMedia::LinearToPQ"), Parameters)
```

<a id="sym-811238"></a>

## FDisplayClusterShadersMedia::AddPQToLinearPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.cpp, строка 144 · function

```
void FDisplayClusterShadersMedia::AddPQToLinearPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters)
```

AST · строки 144–150

```
146 Объявляет — using namespace UE::DisplayClusterShaders::Private;
149 Вызывает AddPQPass<FPQToLinearPS>(GraphBuilder, TEXT("FDCShadersMedia::PQToLinear"), Parameters)
```

<a id="sym-811239"></a>

## FDisplayClusterShadersMedia::AddLinearToPQPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.h, строка 19 · prototype

```
void FDisplayClusterShadersMedia::AddLinearToPQPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811237)

Комментарий исходника

```
Adds Linear-To-PQ encoding pass (API wrapper)
```

<a id="sym-811240"></a>

## FDisplayClusterShadersMedia::AddPQToLinearPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersMedia.h, строка 22 · prototype

```
void FDisplayClusterShadersMedia::AddPQToLinearPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811238)

Комментарий исходника

```
Adds PQ-To-Linear decoding pass (API wrapper)
```

<a id="sym-811241"></a>

## UE::DisplayClusterShaders::Private::FDrawOverlayPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersOverlay.cpp, строка 30 · prototype

```
UE::DisplayClusterShaders::Private::FDrawOverlayPS::DECLARE_SHADER_TYPE(FDrawOverlayPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811242"></a>

## UE::DisplayClusterShaders::Private::FDrawOverlayPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersOverlay.cpp, строка 31 · prototype

```
UE::DisplayClusterShaders::Private::FDrawOverlayPS::SHADER_USE_PARAMETER_STRUCT(FDrawOverlayPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811243"></a>

## UE::DisplayClusterShaders::Private::FDrawOverlayPS::AllocateAndSetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersOverlay.cpp, строка 44 · function

```
FParameters * UE::DisplayClusterShaders::Private::FDrawOverlayPS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,const FDisplayClusterShaderParameters_Overlay & InParameters)
```

AST · строки 44–58

```
46 Объявляет — FParameters* Parameters = InGraphBuilder.AllocParameters<FParameters>();
49 Записывает в Parameters->TextureBase значение InParameters.BaseTexture
50 Записывает в Parameters->TextureOverlay значение InParameters.OverlayTexture
51 Записывает в Parameters->SamplerBase значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp>::GetRHI()
52 Записывает в Parameters->SamplerOverlay значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp>::GetRHI()
55 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ InParameters.OutputTexture, ERenderTargetLoadAction::ENoAction }
57 Возвращает Parameters
```

<a id="sym-811244"></a>

## FDisplayClusterShadersOverlay::AddOverlayBlendingPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersOverlay.cpp, строка 64 · function

```
void FDisplayClusterShadersOverlay::AddOverlayBlendingPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_Overlay & InParameters)
```

AST · строки 64–93

```
66 Объявляет — using namespace UE::DisplayClusterShaders::Private;
69 Если (!InParameters.IsValidData())
71   Завершает вызов без значения
75 Объявляет — const FGlobalShaderMap* const GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
76 Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
77 Объявляет — const TShaderMapRef<FDrawOverlayPS> PixelShader(GlobalShaderMap);
80 Объявляет — FDrawOverlayPS::FParameters* PassParameters = PixelShader->AllocateAndSetParameters(GraphBuilder, InParameters);
83 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("nDisplay.DrawOverlay_PS"), FScreenPassViewInfo(), FScreenPassTextureViewport(FIntRect({ 0, 0 }, InParameters.OutputTexture->Desc.Extent)), FScreenPassTextureViewport(FIntRect({ 0, 0 }, InParameters.BaseTexture->Desc.Extent)), VertexShader, PixelShader, PassParameters )
```

<a id="sym-811245"></a>

## FDisplayClusterShadersOverlay::AddOverlayBlendingPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersOverlay.h, строка 19 · prototype

```
void FDisplayClusterShadersOverlay::AddOverlayBlendingPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_Overlay & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811244)

Комментарий исходника

```
Draws overlay on top of the base texture (refer function arguments)
```

<a id="sym-811246"></a>

## FDirectProjectionVS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 37 · prototype

```
FDirectProjectionVS::DECLARE_SHADER_TYPE(FDirectProjectionVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811247"></a>

## FDirectProjectionVS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 39 · function

```
bool FDirectProjectionVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 39–48

```
42 Если (!IsPCPlatform(Parameters.Platform))
44   Возвращает false
47 Возвращает true
```

<a id="sym-811248"></a>

## FDirectProjectionVS::FDirectProjectionVS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 51 · prototype

```
FDirectProjectionVS::FDirectProjectionVS()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811249"></a>

## FDirectProjectionVS::FDirectProjectionVS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 55 · function

```
FDirectProjectionVS::FDirectProjectionVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 55–58

```
56 Инициализирует — : FGlobalShader(Initializer)
57 Пустое тело функции.
```

<a id="sym-811250"></a>

## FPicpBlurPostProcessPS::SHADER_PARAMETER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 65 · prototype

```
FParameters, FPicpBlurPostProcessPS::SHADER_PARAMETER(FVector2f,SampleOffset)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-811251"></a>

## FPicpBlurPostProcessPS::FPicpBlurPostProcessPS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 73 · function

```
FPicpBlurPostProcessPS::FPicpBlurPostProcessPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 73–76

```
74 Инициализирует — : FGlobalShader(Initializer)
75 Пустое тело функции.
```

<a id="sym-811252"></a>

## FPicpBlurPostProcessPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 78 · function

```
bool FPicpBlurPostProcessPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 78–87

```
81 Если (!IsPCPlatform(Parameters.Platform))
83   Возвращает false
86 Возвращает true
```

<a id="sym-811253"></a>

## FPicpBlurPostProcessPS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 89 · function

```
void FPicpBlurPostProcessPS::ModifyCompilationEnvironment(uint32 ShaderType,const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 89–106

```
91 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
93 Выбор ветви — switch (static_cast<EDisplayClusterShaderParameters_PostprocessBlur>(ShaderType))
95   Ветка EDisplayClusterShaderParameters_PostprocessBlur::Dilate
96     Вызывает OutEnvironment.SetDefine(TEXT("BLUR_DILATE"), true)
97     Выходит из ближайшего цикла или switch — break;
99   Ветка EDisplayClusterShaderParameters_PostprocessBlur::Gaussian
100     Вызывает OutEnvironment.SetDefine(TEXT("BLUR_GAUSSIAN"), true)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка default
104     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-811254"></a>

## TPicpBlurPostProcessPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 113 · prototype

```
TPicpBlurPostProcessPS::DECLARE_SHADER_TYPE(TPicpBlurPostProcessPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811255"></a>

## TPicpBlurPostProcessPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 114 · prototype

```
TPicpBlurPostProcessPS::SHADER_USE_PARAMETER_STRUCT(TPicpBlurPostProcessPS,FPicpBlurPostProcessPS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811256"></a>

## TPicpBlurPostProcessPS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 118 · function

```
void TPicpBlurPostProcessPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление FPicpBlurPostProcessPS::ModifyCompilationEnvironment с аргументами ShaderType, Parameters, OutEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает FPicpBlurPostProcessPS::ModifyCompilationEnvironment(ShaderType, Parameters, OutEnvironment)
```

<a id="sym-811257"></a>

## PicpBlurPostProcess_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 134 · function

```
void PicpBlurPostProcess_RenderThread(FRHICommandListImmediate & RHICmdList,FRHITexture * InShaderTexture,FRHITexture * OutRenderTargetableTexture,const FDisplayClusterShaderParameters_PostprocessBlur & InSettings)
```

AST · строки 134–208

```
140 Вызывает check(IsInRenderingThread())
142 Объявляет — const ERHIFeatureLevel::Type RenderFeatureLevel = GMaxRHIFeatureLevel;
143 Объявляет — const auto GlobalShaderMap = GetGlobalShaderMap(RenderFeatureLevel);
145 Объявляет — const FIntPoint TargetSizeXY = InShaderTexture->GetSizeXY();
147 Объявляет — TShaderMapRef<FDirectProjectionVS> VertexShader(GlobalShaderMap);
148 Объявляет — TShaderMapRef<TPicpBlurPostProcessPS<ShaderType>> PixelShader(GlobalShaderMap);
149 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
152   Завершает вызов без значения
155 Объявляет — FPicpBlurPostProcessPS::FParameters PsParameters{};
156 Записывает в PsParameters.SrcTexture значение InShaderTexture
157 Записывает в PsParameters.BilinearClampTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
158 Записывает в PsParameters.KernelRadius значение InSettings.KernelRadius
160 Объявляет — FRHIRenderPassInfo RPInfo(OutRenderTargetableTexture, ERenderTargetActions::DontLoad_Store);
161 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutRenderTargetableTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
163 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay_PicpPostProcessBlur"))
165 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
166 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
167 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
168 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
169 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
170 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
171 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
172 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
173 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
174 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
177 Записывает в PsParameters.SampleOffset значение FVector2f(InSettings.KernelScale / TargetSizeXY.X, 0.0f)
178 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PsParameters)
180 Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
182 Вызывает RHICmdList.EndRenderPass()
184 Вызывает RHICmdList.Transition({ FRHITransitionInfo(OutRenderTargetableTexture, ERHIAccess::RTV, ERHIAccess::CopySrc), FRHITransitionInfo(InShaderTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest), })
189 Вызывает RHICmdList.CopyTexture(OutRenderTargetableTexture, InShaderTexture, {})
191 Вызывает RHICmdList.Transition({ FRHITransitionInfo(OutRenderTargetableTexture, ERHIAccess::CopySrc, ERHIAccess::RTV), FRHITransitionInfo(InShaderTexture, ERHIAccess::CopyDest, ERHIAccess::SRVMask), })
196 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay_PicpPostProcessBlur"))
199 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
201 Записывает в PsParameters.SampleOffset значение FVector2f(0.0f, InSettings.KernelScale / TargetSizeXY.Y)
202 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PsParameters)
204 Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
206 Вызывает RHICmdList.EndRenderPass()
207 Вызывает RHICmdList.Transition(FRHITransitionInfo(OutRenderTargetableTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
```

<a id="sym-811258"></a>

## FDisplayClusterShadersPostprocess_Blur::RenderPostprocess_Blur

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.cpp, строка 213 · function

```
bool FDisplayClusterShadersPostprocess_Blur::RenderPostprocess_Blur(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const FDisplayClusterShaderParameters_PostprocessBlur & InSettings)
```

AST · строки 213–240

```
215 Вызывает check(IsInRenderingThread())
217 Если (CVarEnablePostprocessBlur.GetValueOnRenderThread() == 0)
220   Возвращает false
223 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_Picp_PostProcess_Blur, "nDisplay_Picp_PostProcess_Blur")
225 Выбор ветви — switch (InSettings.Mode)
227   Ветка EDisplayClusterShaderParameters_PostprocessBlur::Gaussian
228     Вызывает PicpBlurPostProcess_RenderThread<(int32)EDisplayClusterShaderParameters_PostprocessBlur::Gaussian>(RHICmdList, InSourceTexture, InRenderTargetableDestTexture, InSettings)
229     Возвращает true
231   Ветка EDisplayClusterShaderParameters_PostprocessBlur::Dilate
232     Вызывает PicpBlurPostProcess_RenderThread<(int32)EDisplayClusterShaderParameters_PostprocessBlur::Dilate>(RHICmdList, InSourceTexture, InRenderTargetableDestTexture, InSettings)
233     Возвращает true
235   Ветка default
236     Выходит из ближайшего цикла или switch — break;
239 Возвращает false
```

<a id="sym-811259"></a>

## FDisplayClusterShadersPostprocess_Blur::RenderPostprocess_Blur

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_Blur.h, строка 14 · prototype

```
bool FDisplayClusterShadersPostprocess_Blur::RenderPostprocess_Blur(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const FDisplayClusterShaderParameters_PostprocessBlur & InSettings)
```

[Разбор связанной реализации](symbols-0812.md#sym-811258)

<a id="sym-811260"></a>

## FOutputRemapPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 63 · prototype

```
FOutputRemapPS::DECLARE_GLOBAL_SHADER(FOutputRemapPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811261"></a>

## FOutputRemapPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 64 · prototype

```
FOutputRemapPS::SHADER_USE_PARAMETER_STRUCT(FOutputRemapPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811262"></a>

## FOutputRemapPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 68 · function

```
bool FOutputRemapPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 68–77

```
71 Если (!IsPCPlatform(Parameters.Platform))
73   Возвращает false
76 Возвращает true
```

<a id="sym-811263"></a>

## FOutputRemapVS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 85 · prototype

```
FOutputRemapVS::DECLARE_GLOBAL_SHADER(FOutputRemapVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811264"></a>

## FOutputRemapVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 86 · prototype

```
FOutputRemapVS::SHADER_USE_PARAMETER_STRUCT(FOutputRemapVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811265"></a>

## FOutputRemapVS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 90 · function

```
bool FOutputRemapVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 90–99

```
93 Если (!IsPCPlatform(Parameters.Platform))
95   Возвращает false
98 Возвращает true
```

<a id="sym-811266"></a>

## FDisplayClusterShadersPostprocess_OutputRemap::RenderPostprocess_OutputRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.cpp, строка 106 · function

```
bool FDisplayClusterShadersPostprocess_OutputRemap::RenderPostprocess_OutputRemap(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const IDisplayClusterRender_MeshComponentProxy & InMeshProxy)
```

AST · строки 106–206

```
108 Вызывает check(IsInRenderingThread())
110 Если (InSourceTexture == nullptr || InRenderTargetableDestTexture == nullptr)
112   Возвращает false
115 Объявляет — IDisplayClusterRender_MeshComponentProxy const* MeshProxy = &InMeshProxy;
117 Объявляет — const EVarOutputRemapShaderType ShaderType = (EVarOutputRemapShaderType)CVarOutputRemapShaderType.GetValueOnAnyThread();
118 Выбор ветви — switch (ShaderType)
120   Ветка EVarOutputRemapShaderType::Passthrough
123     Объявляет — static TSharedPtr<IDisplayClusterRender_MeshComponent, ESPMode::ThreadSafe> TestMesh_Passthrough = IDisplayCluster::Get().GetRenderMgr()->CreateMeshComponent();
125     Если (TestMesh_Passthrough.IsValid())
127       Объявляет — IDisplayClusterRender_MeshComponentProxy* TestMeshMeshComponentProxy = TestMesh_Passthrough->GetMeshComponentProxy_RenderThread();
128       Если (TestMeshMeshComponentProxy != nullptr)
130         Если (!TestMeshMeshComponentProxy->IsEnabled_RenderThread())
133           Объявляет — FDisplayClusterRender_MeshGeometry PassthroughMeshGeometry(EDisplayClusterRender_MeshGeometryCreateType::Passthrough);
134           Вызывает TestMesh_Passthrough->AssignMeshGeometry_RenderThread(&PassthroughMeshGeometry, EDisplayClusterRender_MeshComponentProxyDataFunc::OutputRemapScreenSpace)
137         Записывает в MeshProxy значение TestMeshMeshComponentProxy
141     Выходит из ближайшего цикла или switch — break;
144   Ветка EVarOutputRemapShaderType::Default
145     Выходит из ближайшего цикла или switch — break;
147   Ветка EVarOutputRemapShaderType::Disable
148   Ветка default
149     Возвращает false
150 Операция — ;
152 Объявляет — bool bResult = false;
154 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_PostProcess_OutputRemap, "nDisplay_PostProcess_OutputRemap")
156 Объявляет — FRHIRenderPassInfo RPInfo(InRenderTargetableDestTexture, ERenderTargetActions::Load_Store);
157 Вызывает RHICmdList.Transition(FRHITransitionInfo(InRenderTargetableDestTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
159 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay_OutputRemap"))
161 Объявляет — const FIntPoint TargetSizeXY = InRenderTargetableDestTexture->GetSizeXY();
162 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, TargetSizeXY.X, TargetSizeXY.Y, 1.0f)
164 Объявляет — const ERHIFeatureLevel::Type RenderFeatureLevel = GMaxRHIFeatureLevel;
165 Объявляет — const auto GlobalShaderMap = GetGlobalShaderMap(RenderFeatureLevel);
167 Объявляет — TShaderMapRef<FOutputRemapVS> VertexShader(GlobalShaderMap);
168 Объявляет — TShaderMapRef<FOutputRemapPS> PixelShader(GlobalShaderMap);
169 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
172   Возвращает false
175 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
177 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
179 Если (MeshProxy->BeginRender_RenderThread(RHICmdList, GraphicsPSOInit))
181   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
182   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
184   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
185   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
187   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
188   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <>::GetRHI()
189   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
191   Объявляет — FOutputRemapPixelShaderParameters PSParameters;
193   Записывает в PSParameters.PostprocessInput0 значение InSourceTexture
194   Записывает в PSParameters.PostprocessInput0Sampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
196   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters)
198   Вызывает MeshProxy->FinishRender_RenderThread(RHICmdList)
199   Записывает в bResult значение true
202 Вызывает RHICmdList.EndRenderPass()
203 Вызывает RHICmdList.Transition(FRHITransitionInfo(InRenderTargetableDestTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
205 Возвращает bResult
```

<a id="sym-811267"></a>

## FDisplayClusterShadersPostprocess_OutputRemap::RenderPostprocess_OutputRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPostprocess_OutputRemap.h, строка 14 · prototype

```
bool FDisplayClusterShadersPostprocess_OutputRemap::RenderPostprocess_OutputRemap(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const IDisplayClusterRender_MeshComponentProxy & MeshProxy)
```

[Разбор связанной реализации](symbols-0812.md#sym-811266)

<a id="sym-811268"></a>

## FUVLightCardVS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 28 · prototype

```
FUVLightCardVS::DECLARE_SHADER_TYPE(FUVLightCardVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811269"></a>

## FUVLightCardVS::FUVLightCardVS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 30 · function

```
FUVLightCardVS::FUVLightCardVS()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-811270"></a>

## FUVLightCardVS::FUVLightCardVS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 31 · function

```
FUVLightCardVS::FUVLightCardVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 31–35

```
32 Инициализирует — : FMeshMaterialShader(Initializer)
34 Вызывает PassUniformBuffer.Bind(Initializer.ParameterMap, FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName())
```

<a id="sym-811271"></a>

## FUVLightCardVS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 37 · function

```
bool FUVLightCardVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 37–46

```
40 Если (!IsPCPlatform(Parameters.Platform))
42   Возвращает false
45 Возвращает Parameters.VertexFactoryType == FindVertexFactoryType(TEXT("FLocalVertexFactory"))
```

<a id="sym-811272"></a>

## FUVLightCardPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 54 · prototype

```
FUVLightCardPS::DECLARE_SHADER_TYPE(FUVLightCardPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811273"></a>

## FUVLightCardPS::FUVLightCardPS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 56 · function

```
FUVLightCardPS::FUVLightCardPS()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-811274"></a>

## FUVLightCardPS::FUVLightCardPS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 57 · function

```
FUVLightCardPS::FUVLightCardPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 57–61

```
58 Инициализирует — : FMeshMaterialShader(Initializer)
60 Вызывает PassUniformBuffer.Bind(Initializer.ParameterMap, FSceneTextureUniformParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName())
```

<a id="sym-811275"></a>

## FUVLightCardPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 63 · function

```
bool FUVLightCardPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 63–72

```
66 Если (!IsPCPlatform(Parameters.Platform))
68   Возвращает false
71 Возвращает Parameters.VertexFactoryType == FindVertexFactoryType(TEXT("FLocalVertexFactory"))
```

<a id="sym-811276"></a>

## FUVLightCardPassProcessor::GetRenderSceneFromView

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 83 · function

```
const FScene * FUVLightCardPassProcessor::GetRenderSceneFromView(const FSceneView * InView)
```

AST · строки 83–91

```
85 Если (InView && InView->Family && InView->Family->Scene)
87   Возвращает InView->Family->Scene->GetRenderScene()
90 Возвращает nullptr
```

<a id="sym-811277"></a>

## FUVLightCardPassProcessor::FUVLightCardPassProcessor

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 94 · function

```
FUVLightCardPassProcessor::FUVLightCardPassProcessor(const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 94–101

```
95 Инициализирует — : FMeshPassProcessor( EMeshPass::Num, GetRenderSceneFromView(InView), InView ? InView->GetFeatureLevel() : GMaxRHIFeatureLevel, InView, InDrawListContext)
101 Пустое тело функции.
```

<a id="sym-811278"></a>

## FUVLightCardPassProcessor::AddMeshBatch

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 103 · function

```
void FUVLightCardPassProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

AST · строки 103–180

```
105 Объявляет — const FMaterialRenderProxy* FallbackMaterialRenderProxy = nullptr;
106 Объявляет — const FMaterial& Material = MeshBatch.MaterialRenderProxy->GetMaterialWithFallback(FeatureLevel, FallbackMaterialRenderProxy);
107 Объявляет — const FMaterialRenderProxy& MaterialRenderProxy = FallbackMaterialRenderProxy ? *FallbackMaterialRenderProxy : *MeshBatch.MaterialRenderProxy;
109 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
111 Объявляет — TMeshProcessorShaders<FUVLightCardVS, FUVLightCardPS> PassShaders;
113 Объявляет — FMaterialShaderTypes ShaderTypes;
114 Вызывает ShaderTypes.AddShaderType<FUVLightCardVS>()
115 Вызывает ShaderTypes.AddShaderType<FUVLightCardPS>()
117 Объявляет — FMaterialShaders Shaders;
118 Если (!Material.TryGetShaders(ShaderTypes, VertexFactory->GetType(), Shaders))
120   Завершает вызов без значения
123 Если (!Shaders.TryGetVertexShader(PassShaders.VertexShader) || !Shaders.TryGetPixelShader(PassShaders.PixelShader))
126   Завершает вызов без значения
129 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
130 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(Material, OverrideSettings);
131 Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(Material, OverrideSettings);
133 Объявляет — FMeshPassProcessorRenderState DrawRenderState;
135 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
137 Объявляет — const EBlendMode BlendMode = Material.GetBlendMode();
138 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(BlendMode);
142 Если (bIsTranslucent && Material.IsSubstrateMaterial())
146   Вызывает DrawRenderState.SetBlendState( TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI())
151 Иначе
155   Вызывает DrawRenderState.SetBlendState( TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI())
162 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
163 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
165 Объявляет — FMeshDrawCommandSortKey SortKey = CreateMeshSortKey(MeshBatch, PrimitiveSceneProxy, Material, PassShaders.VertexShader.GetShader(), PassShaders.PixelShader.GetShader());
167 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, Material, DrawRenderState, PassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
```

<a id="sym-811279"></a>

## FUVLightCardPassProcessor::CreateMeshSortKey

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 183 · function

```
FMeshDrawCommandSortKey FUVLightCardPassProcessor::CreateMeshSortKey(const FMeshBatch & RESTRICT MeshBatch,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterial & Material,const FMeshMaterialShader * VertexShader,const FMeshMaterialShader * PixelShader)
```

AST · строки 183–211

```
189 Объявляет — FMeshDrawCommandSortKey SortKey = FMeshDrawCommandSortKey::Default;
191 Объявляет — uint16 SortKeyPriority = 0;
192 Объявляет — float Distance = 0.0f;
194 Если (PrimitiveSceneProxy)
196   Объявляет — const FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo();
197   Записывает в SortKeyPriority значение (uint16)((int32)PrimitiveSceneInfo->Proxy->GetTranslucencySortPriority() - (int32)SHRT_MIN)
200   Объявляет — const float DistanceOffset = PrimitiveSceneInfo->Proxy->GetTranslucencySortDistanceOffset();
201   Объявляет — const FVector BoundsOrigin = PrimitiveSceneProxy->GetBounds().Origin;
202   Объявляет — const FVector ViewOrigin = this->ViewIfDynamicMeshCommand->ViewMatrices.GetViewOrigin();
203   Записывает в Distance значение (BoundsOrigin - ViewOrigin).Size() + DistanceOffset
206 Записывает в SortKey.Translucent.MeshIdInPrimitive значение MeshBatch.MeshIdInPrimitive
207 Записывает в SortKey.Translucent.Priority значение SortKeyPriority
208 Записывает в SortKey.Translucent.Distance значение (uint32)~BitInvertIfNegativeFloat(*(uint32*)&Distance)
210 Возвращает SortKey
```

<a id="sym-811280"></a>

## FUVLightCardPassProcessor::BitInvertIfNegativeFloat

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 215 · function

```
uint32 FUVLightCardPassProcessor::BitInvertIfNegativeFloat(uint32 FloatBit)
```

AST · строки 215–219

```
217 Объявляет — unsigned Mask = -int32(FloatBit >> 31) | 0x80000000;
218 Возвращает FloatBit ^ Mask
```

<a id="sym-811281"></a>

## FGammaCorrectionPS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 232 · prototype

```
FGammaCorrectionPS::DECLARE_SHADER_TYPE(FGammaCorrectionPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811282"></a>

## FGammaCorrectionPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 233 · prototype

```
FGammaCorrectionPS::SHADER_USE_PARAMETER_STRUCT(FGammaCorrectionPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811283"></a>

## FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 246 · function

```
bool FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,const FDisplayClusterShaderParameters_UVLightCards & InParameters)
```

AST · строки 246–373

```
248 Вызывает check(IsInRenderingThread())
250 Если (InRenderTarget == nullptr || InParameters.PrimitivesToRender.IsEmpty())
252   Возвращает false
255 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_UVLightCards_Render, "nDisplay_UVLightCards_Render")
257 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
259 Объявляет — FEngineShowFlags EngineShowFlags(ESFIM_Game);
260 Вызывает IDisplayClusterViewportManager::SetupEngineShowFlags(EDisplayClusterViewportCaptureMode::Lightcard, EngineShowFlags)
262 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InRenderTarget, InScene, EngineShowFlags) .SetResolveScene(true) .SetTime(FGameTime::GetTimeSinceAppStart()));
269 Объявляет — FScenePrimitiveRenderingContextScopeHelper ScenePrimitiveRenderingContextScopeHelper(GetRendererModule().BeginScenePrimitiveRendering(GraphBuilder, &ViewFamily));
271 Объявляет — FSceneViewInitOptions ViewInitOptions;
273 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
274 Записывает в ViewInitOptions.ViewLocation значение FVector::ZeroVector
275 Записывает в ViewInitOptions.ViewRotation значение FRotator::ZeroRotator
276 Записывает в ViewInitOptions.ViewOrigin значение ViewInitOptions.ViewLocation
278 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(FIntPoint(0, 0), InRenderTarget->GetSizeXY()))
280 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(ViewInitOptions.ViewRotation) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
286 Объявляет — const float ZScale = 0.5f / UE_OLD_HALF_WORLD_MAX;
287 Объявляет — const float ZOffset = UE_OLD_HALF_WORLD_MAX;
288 Объявляет — const float OrthoSize = 0.5f * InParameters.ProjectionPlaneSize;
290 Записывает в ViewInitOptions.ProjectionMatrix значение FReversedZOrthoMatrix( OrthoSize, OrthoSize, ZScale, ZOffset )
297 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
299 Вызывает GetRendererModule().CreateAndInitSingleView(RHICmdList, &ViewFamily, &ViewInitOptions)
300 Объявляет — FSceneView* View = (FSceneView*)ViewFamily.Views[0];
302 Записывает в ViewFamily.SceneCaptureCompositeMode значение ESceneCaptureCompositeMode::SCCM_Overwrite
305 Вызывает IDisplayClusterViewportManager::SetupSceneView(EDisplayClusterViewportCaptureMode::Lightcard, ViewFamily, *View)
307 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InRenderTarget->GetRenderTargetTexture(), TEXT("UVLightCardRenderTarget")));
308 Объявляет — FRenderTargetBinding OutputRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::EClear);
311 Объявляет — FRDGTextureRef ColorTexture = GraphBuilder.CreateTexture(OutputTexture->Desc, TEXT("DisplayClusterUVLightCards.ColorTexture"));
312 Объявляет — FRenderTargetBinding ColorRenderTargetBinding(ColorTexture, ERenderTargetLoadAction::EClear);
315 Объявляет — FUVLightCardPassParameters* PassParameters = GraphBuilder.AllocParameters<FUVLightCardPassParameters>();
316 Записывает в PassParameters->View значение View->ViewUniformBuffer
317 Записывает в PassParameters->Scene значение GetSceneUniformBufferRef(GraphBuilder, *View)
318 Записывает в PassParameters->InstanceCulling значение FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(GraphBuilder)
319 Записывает в PassParameters->RenderTargets[0] значение ColorRenderTargetBinding
321 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("DisplayClusterUVLightCards::Render"), PassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [View, &InParameters](FRHICommandList& RHICmdList) { FIntRect ViewRect = View->UnscaledViewRect; RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f); DrawDynamicMeshPass(*View, RHICmdList, [View, &InParameters](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FUVLightCardPassProcessor MeshPassProcessor(View, DynamicMeshPassContext); for (FPrimitiveSceneProxy* SceneProxy : InParameters.PrimitivesToRender) { if (const FMeshBatch* MeshBatch = SceneProxy->GetPrimitiveSceneInfo()->GetMeshBatch(SceneProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1)) { MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); const uint64 BatchElementMask = ~0ull; MeshPassProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, SceneProxy); } } }); })
346 Объявляет — FGammaCorrectionPS::FParameters* GammaCorrectionParameters = GraphBuilder.AllocParameters<FGammaCorrectionPS::FParameters>();
347 Записывает в GammaCorrectionParameters->InputTexture значение ColorTexture
348 Записывает в GammaCorrectionParameters->InputSampler значение TStaticSamplerState<>::GetRHI()
349 Записывает в GammaCorrectionParameters->RenderTargets[0] значение OutputRenderTargetBinding
351 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(View->FeatureLevel);
352 Объявляет — TShaderMapRef<FScreenPassVS> ScreenPassVS(GlobalShaderMap);
353 Объявляет — TShaderMapRef<FGammaCorrectionPS> GammaCorrectionPS(GlobalShaderMap);
354 Если (!ScreenPassVS.IsValid() || !GammaCorrectionPS.IsValid())
357   Возвращает false
360 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("DisplayClusterUVLightCards::GammaCorrection"), FScreenPassViewInfo(*View), FScreenPassTextureViewport(OutputTexture), FScreenPassTextureViewport(ColorTexture), ScreenPassVS, GammaCorrectionPS, GammaCorrectionParameters)
370 Вызывает GraphBuilder.Execute()
372 Возвращает true
```

<a id="sym-811284"></a>

## FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards::__anoncecf44d80102

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 325 · function

```
FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards::__anoncecf44d80102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 325–343

```
324 Захват лямбды — [View, &InParameters]
326 Объявляет — FIntRect ViewRect = View->UnscaledViewRect;
327 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
329 Вызывает DrawDynamicMeshPass(*View, RHICmdList, [View, &InParameters](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FUVLightCardPassProcessor MeshPassProcessor(View, DynamicMeshPassContext); for (FPrimitiveSceneProxy* SceneProxy : InParameters.PrimitivesToRender) { if (const FMeshBatch* MeshBatch = SceneProxy->GetPrimitiveSceneInfo()->GetMeshBatch(SceneProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1)) { MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel()); const uint64 BatchElementMask = ~0ull; MeshPassProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, SceneProxy); } } })
```

<a id="sym-811285"></a>

## FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards::__anoncecf44d80102::__anoncecf44d80202

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.cpp, строка 330 · function

```
FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards::__anoncecf44d80102::__anoncecf44d80202(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 330–342

```
329 Захват лямбды — [View, &InParameters]
331 Объявляет — FUVLightCardPassProcessor MeshPassProcessor(View, DynamicMeshPassContext);
332 Перебор — for (FPrimitiveSceneProxy* SceneProxy : InParameters.PrimitivesToRender)
334   Если (const FMeshBatch* MeshBatch = SceneProxy->GetPrimitiveSceneInfo()->GetMeshBatch(SceneProxy->GetPrimitiveSceneInfo()->StaticMeshes.Num() - 1))
336     Вызывает MeshBatch->MaterialRenderProxy->UpdateUniformExpressionCacheIfNeeded(View->GetFeatureLevel())
338     Объявляет — const uint64 BatchElementMask = ~0ull;
339     Вызывает MeshPassProcessor.AddMeshBatch(*MeshBatch, BatchElementMask, SceneProxy)
```

<a id="sym-811286"></a>

## FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersPreprocess_UVLightCards.h, строка 15 · prototype

```
bool FDisplayClusterShadersPreprocess_UVLightCards::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,const FDisplayClusterShaderParameters_UVLightCards & InParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811283)

<a id="sym-811287"></a>

## UE::DisplayClusterShaders::Private::FTransformTexturePS::DECLARE_SHADER_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 29 · prototype

```
UE::DisplayClusterShaders::Private::FTransformTexturePS::DECLARE_SHADER_TYPE(FTransformTexturePS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-811288"></a>

## UE::DisplayClusterShaders::Private::FTransformTexturePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 30 · prototype

```
UE::DisplayClusterShaders::Private::FTransformTexturePS::SHADER_USE_PARAMETER_STRUCT(FTransformTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811289"></a>

## UE::DisplayClusterShaders::Private::FTransformTexturePS::AllocateAndSetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 42 · function

```
FParameters * UE::DisplayClusterShaders::Private::FTransformTexturePS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & InParameters)
```

AST · строки 42–55

```
44 Объявляет — FParameters* Parameters = InGraphBuilder.AllocParameters<FParameters>();
47 Записывает в Parameters->Texture значение InParameters.InputTexture
48 Записывает в Parameters->Sampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp>::GetRHI()
49 Записывает в Parameters->TransformMatrix значение FDisplayClusterShadersTransformTexture::GetTransformationMatrix(InParameters)
52 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ InParameters.OutputTexture, ERenderTargetLoadAction::ENoAction }
54 Возвращает Parameters
```

<a id="sym-811290"></a>

## FDisplayClusterShadersTransformTexture::AddTransformTexturePass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 61 · function

```
void FDisplayClusterShadersTransformTexture::AddTransformTexturePass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & InParameters)
```

AST · строки 61–116

```
63 Объявляет — using namespace UE::DisplayClusterShaders::Private;
66 Если (!InParameters.IsValidData())
68   Завершает вызов без значения
72 Если (InParameters.TranformationType == FDisplayClusterShaderParameters_TransformTexture::ETranformation::None)
74   Завершает вызов без значения
78 Если (!InParameters.OutputTexture)
80   Вызывает CreateOutputTexture(GraphBuilder, InParameters)
85 Объявляет — const FIntPoint ExpectedSize = FDisplayClusterShadersTransformTexture::GetOutputTextureSize(InParameters);
86 Если (!InParameters.OutputTexture || (InParameters.OutputTexture->Desc.Extent != ExpectedSize))
88   Завершает вызов без значения
93 Объявляет — const FGlobalShaderMap* const GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
94 Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
95 Объявляет — const TShaderMapRef<FTransformTexturePS> PixelShader(GlobalShaderMap);
98 Объявляет — FTransformTexturePS::FParameters* const PassParameters = PixelShader->AllocateAndSetParameters(GraphBuilder, InParameters);
101 Объявляет — const FIntRect InputViewportRect = InParameters.InputRegion.IsSet() ? InParameters.InputRegion.GetValue() // explicit subrect : FIntRect{ FIntPoint::ZeroValue, InParameters.InputTexture->Desc.Extent };
106 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("nDisplay.TransformTexture_PS"), FScreenPassViewInfo(), FScreenPassTextureViewport(InParameters.OutputTexture, FIntRect({ 0, 0 }, InParameters.OutputTexture->Desc.Extent)), FScreenPassTextureViewport(InParameters.InputTexture, InputViewportRect), VertexShader, PixelShader, PassParameters )
```

<a id="sym-811291"></a>

## FDisplayClusterShadersTransformTexture::CreateOutputTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 118 · function

```
void FDisplayClusterShadersTransformTexture::CreateOutputTexture(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

AST · строки 118–130

```
121 Объявляет — const TCHAR* const Name = TEXT("nD.TranslateTexture.Output");
122 Объявляет — const FIntPoint Size = GetOutputTextureSize(Parameters);
123 Объявляет — const EPixelFormat PixelFormat = Parameters.InputTexture->Desc.Format;
124 Объявляет — const ETextureCreateFlags CreateFlags = TexCreate_ShaderResource | TexCreate_RenderTargetable;
125 Объявляет — const FClearValueBinding ClearValueBinding = FClearValueBinding::None;
128 Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(Size, PixelFormat, ClearValueBinding, CreateFlags);
129 Записывает в Parameters.OutputTexture значение GraphBuilder.CreateTexture(Desc, Name)
```

<a id="sym-811292"></a>

## FDisplayClusterShadersTransformTexture::GetOutputTextureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 132 · function

```
FIntPoint FDisplayClusterShadersTransformTexture::GetOutputTextureSize(const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

AST · строки 132–147

```
135 Объявляет — const FIntPoint InputSize = Parameters.InputRegion.IsSet() ? FIntPoint{ Parameters.InputRegion.GetValue().Width(), Parameters.InputRegion.GetValue().Height() } : Parameters.InputTexture->Desc.Extent;
140 Если (Parameters.TranformationType == FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_90 || Parameters.TranformationType == FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_270)
143   Возвращает FIntPoint(InputSize.Y, InputSize.X)
146 Возвращает InputSize
```

<a id="sym-811293"></a>

## FDisplayClusterShadersTransformTexture::GetTransformationMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.cpp, строка 149 · function

```
FVector4f FDisplayClusterShadersTransformTexture::GetTransformationMatrix(const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

AST · строки 149–170

```
153 Выбор ветви — switch (Parameters.TranformationType)
155   Ветка FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_90
156     Возвращает FVector4f(0, -1, 1, 0)
157   Ветка FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_180
158     Возвращает FVector4f(-1, 0, 0, -1)
159   Ветка FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_270
160     Возвращает FVector4f(0, 1, -1, 0)
161   Ветка FDisplayClusterShaderParameters_TransformTexture::ETranformation::Flip_H
162     Возвращает FVector4f(-1, 0, 0, 1)
163   Ветка FDisplayClusterShaderParameters_TransformTexture::ETranformation::Flip_V
164     Возвращает FVector4f(1, 0, 0, -1)
166   Ветка FDisplayClusterShaderParameters_TransformTexture::ETranformation::None
167   Ветка default
168     Возвращает FVector4f(1, 0, 0, 1)
```

<a id="sym-811294"></a>

## FDisplayClusterShadersTransformTexture::AddTransformTexturePass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.h, строка 19 · prototype

```
void FDisplayClusterShadersTransformTexture::AddTransformTexturePass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811290)

Комментарий исходника

```
Adds a texture transformation pass with the specified parameters
```

<a id="sym-811295"></a>

## FDisplayClusterShadersTransformTexture::CreateOutputTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.h, строка 22 · prototype

```
void FDisplayClusterShadersTransformTexture::CreateOutputTexture(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811291)

Комментарий исходника

```
Creates output texture based on the requested transformation
```

<a id="sym-811296"></a>

## FDisplayClusterShadersTransformTexture::GetOutputTextureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.h, строка 25 · prototype

```
FIntPoint FDisplayClusterShadersTransformTexture::GetOutputTextureSize(const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811292)

Комментарий исходника

```
Finds output texture size according to the input data
```

<a id="sym-811297"></a>

## FDisplayClusterShadersTransformTexture::GetTransformationMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersTransformTexture.h, строка 28 · prototype

```
FVector4f FDisplayClusterShadersTransformTexture::GetTransformationMatrix(const FDisplayClusterShaderParameters_TransformTexture & Parameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811293)

Комментарий исходника

```
Returns transformation matrix according to the input data
```

<a id="sym-811298"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 114 · prototype

```
ENUM_CLASS_FLAGS(EIcvfxPassRenderState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-811299"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 140 · prototype

```
ENUM_CLASS_FLAGS(EShaderParameterLightCardMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-811300"></a>

## IcvfxShaderPermutation::ShouldCompileCommonPSPermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 179 · function

```
bool IcvfxShaderPermutation::ShouldCompileCommonPSPermutation(const FCommonPSDomain & PermutationVector)
```

AST · строки 179–234

```
181 Если (!PermutationVector.Get<FIcvfxShaderMeshWarp>())
184   Если (PermutationVector.Get<FIcvfxShaderChromakeyMarker>())
186     Возвращает false
190 Если (PermutationVector.Get<FIcvfxShaderInnerCameraOverlap>())
193   Если (!PermutationVector.Get<FIcvfxShaderChromakeyFrameColor>())
195     Возвращает false
200 Если (PermutationVector.Get<FIcvfxShaderChromakey>() && PermutationVector.Get<FIcvfxShaderChromakeyFrameColor>())
202   Возвращает false
205 Если (!PermutationVector.Get<FIcvfxShaderViewportInput>())
207   Если (PermutationVector.Get<FIcvfxShaderViewportInputAlpha>())
209     Возвращает false
213 Если (!PermutationVector.Get<FIcvfxShaderInnerCamera>())
216   Если (PermutationVector.Get<FIcvfxShaderInnerCameraOverlap>() || PermutationVector.Get<FIcvfxShaderChromakey>() || PermutationVector.Get<FIcvfxShaderChromakeyFrameColor>() || PermutationVector.Get<FIcvfxShaderChromakeyMarker>())
221     Возвращает false
225 Если (PermutationVector.Get<FIcvfxShaderChromakeyMarker>())
227   Если (!PermutationVector.Get<FIcvfxShaderChromakey>() && !PermutationVector.Get<FIcvfxShaderChromakeyFrameColor>())
229     Возвращает false
233 Возвращает true
```

<a id="sym-811301"></a>

## IcvfxShaderPermutation::ShouldCompileCommonVSPermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 236 · function

```
bool IcvfxShaderPermutation::ShouldCompileCommonVSPermutation(const FCommonVSDomain & PermutationVector)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-811302"></a>

## FIcvfxWarpVS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 312 · prototype

```
FIcvfxWarpVS::DECLARE_GLOBAL_SHADER(FIcvfxWarpVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811303"></a>

## FIcvfxWarpVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 313 · prototype

```
FIcvfxWarpVS::SHADER_USE_PARAMETER_STRUCT(FIcvfxWarpVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811304"></a>

## FIcvfxWarpVS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 318 · function

```
bool FIcvfxWarpVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 318–327

```
321 Если (!IsPCPlatform(Parameters.Platform))
323   Возвращает false
326 Возвращает IcvfxShaderPermutation::ShouldCompileCommonVSPermutation(FPermutationDomain(Parameters.PermutationId))
```

<a id="sym-811305"></a>

## FIcvfxWarpPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 335 · prototype

```
FIcvfxWarpPS::DECLARE_GLOBAL_SHADER(FIcvfxWarpPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811306"></a>

## FIcvfxWarpPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 336 · prototype

```
FIcvfxWarpPS::SHADER_USE_PARAMETER_STRUCT(FIcvfxWarpPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811307"></a>

## FIcvfxWarpPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 341 · function

```
bool FIcvfxWarpPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 341–350

```
344 Если (!IsPCPlatform(Parameters.Platform))
346   Возвращает false
349 Возвращает IcvfxShaderPermutation::ShouldCompileCommonPSPermutation(FPermutationDomain(Parameters.PermutationId))
```

<a id="sym-811308"></a>

## FIcvfxWarpPS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 352 · function

```
void FIcvfxWarpPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 352–357

```
354 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
356 Вызывает OutEnvironment.SetDefine(TEXT("MAX_INNER_CAMERAS_AMOUNT"), MAX_INNER_CAMERAS_AMOUNT)
```

<a id="sym-811309"></a>

## FIcvfxPassthroughPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 365 · prototype

```
FIcvfxPassthroughPS::DECLARE_GLOBAL_SHADER(FIcvfxPassthroughPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811310"></a>

## FIcvfxPassthroughPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 366 · prototype

```
FIcvfxPassthroughPS::SHADER_USE_PARAMETER_STRUCT(FIcvfxPassthroughPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811311"></a>

## FIcvfxPassthroughPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 369 · function

```
bool FIcvfxPassthroughPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 369–378

```
372 Если (!IsPCPlatform(Parameters.Platform))
374   Возвращает false
377 Возвращает true
```

<a id="sym-811312"></a>

## FIcvfxPassthroughPS::ModifyCompilationEnvironment

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 380 · function

```
void FIcvfxPassthroughPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 380–385

```
382 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
384 Вызывает OutEnvironment.SetDefine(TEXT("MAX_INNER_CAMERAS_AMOUNT"), MAX_INNER_CAMERAS_AMOUNT)
```

<a id="sym-811313"></a>

## FIcvfxPassRenderer::FIcvfxPassRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 403 · function

```
FIcvfxPassRenderer::FIcvfxPassRenderer(const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters,const FDisplayClusterShaderParameters_ICVFX & InICVFXParameters)
```

AST · строки 403–454

```
404 Инициализирует — : WarpBlendParameters(InWarpBlendParameters) , ICVFXParameters(InICVFXParameters)
407 Если (ICVFXParameters.IsLightCardOverUsed() && GDisplayClusterShadersICVFXEnableLightCard)
409   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::LightCardOver)
412 Если (ICVFXParameters.IsLightCardUnderUsed() && GDisplayClusterShadersICVFXEnableLightCard)
414   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::LightCardUnder)
417 Если (ICVFXParameters.IsUVLightCardOverUsed() && GDisplayClusterShadersICVFXEnableUVLightCard)
419   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::UVLightCardOver)
422 Если (ICVFXParameters.IsUVLightCardUnderUsed() && GDisplayClusterShadersICVFXEnableUVLightCard)
424   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::UVLightCardUnder)
428 Если (ICVFXParameters.OverrideUVLightCardRenderMode != EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None && EnumHasAllFlags(RenderState, EIcvfxPassRenderState::UVLightCardUnder | EIcvfxPassRenderState::UVLightCardOver))
431   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::UVLightCardMerged)
434   Выбор ветви — switch (ICVFXParameters.OverrideUVLightCardRenderMode)
436     Ветка EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
437       Вызывает EnumRemoveFlags(RenderState, EIcvfxPassRenderState::UVLightCardOver)
438       Выходит из ближайшего цикла или switch — break;
440     Ветка EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
441       Вызывает EnumRemoveFlags(RenderState, EIcvfxPassRenderState::UVLightCardUnder)
442       Выходит из ближайшего цикла или switch — break;
444     Ветка default
445       Выходит из ближайшего цикла или switch — break;
450 Если (ICVFXParameters.CameraOverlappingRenderMode != EDisplayClusterShaderParametersICVFX_CameraOverlappingRenderMode::None && ICVFXParameters.IsMultiCamerasUsed())
452   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::EnableInnerFrustumChromakeyOverlap)
```

<a id="sym-811314"></a>

## FIcvfxPassRenderer::GetStereoMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 470 · function

```
FMatrix FIcvfxPassRenderer::GetStereoMatrix() const
```

AST · строки 470–482

```
472 Объявляет — FIntPoint WarpDataSrcSize = WarpBlendParameters.Src.Texture->GetSizeXY();
473 Объявляет — FIntPoint WarpDataDstSize = WarpBlendParameters.Dest.Texture->GetSizeXY();
475 Объявляет — FMatrix StereoMatrix = FMatrix::Identity;
476 Записывает в StereoMatrix.M[0][0] значение float(WarpBlendParameters.Src.Rect.Width()) / float(WarpDataSrcSize.X)
477 Записывает в StereoMatrix.M[1][1] значение float(WarpBlendParameters.Src.Rect.Height()) / float(WarpDataSrcSize.Y)
478 Записывает в StereoMatrix.M[3][0] значение float(WarpBlendParameters.Src.Rect.Min.X) / float(WarpDataSrcSize.X)
479 Записывает в StereoMatrix.M[3][1] значение float(WarpBlendParameters.Src.Rect.Min.Y) / float(WarpDataSrcSize.Y)
481 Возвращает StereoMatrix
```

<a id="sym-811315"></a>

## FIcvfxPassRenderer::GetViewportRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 484 · function

```
FIntRect FIcvfxPassRenderer::GetViewportRect() const
```

AST · строки 484–492

```
486 Объявляет — const int32 PosX = WarpBlendParameters.Dest.Rect.Min.X;
487 Объявляет — const int32 PosY = WarpBlendParameters.Dest.Rect.Min.Y;
488 Объявляет — const int32 SizeX = WarpBlendParameters.Dest.Rect.Width();
489 Объявляет — const int32 SizeY = WarpBlendParameters.Dest.Rect.Height();
491 Возвращает FIntRect(FIntPoint(PosX, PosY), FIntPoint(PosX + SizeX, PosY + SizeY))
```

<a id="sym-811316"></a>

## FIcvfxPassRenderer::GetPixelShaderType

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 494 · function

```
EIcvfxShaderType FIcvfxPassRenderer::GetPixelShaderType()
```

AST · строки 494–512

```
496 Если (WarpBlendParameters.WarpInterface.IsValid())
498   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpProfileType())
500     Ветка EDisplayClusterWarpProfileType::warp_2D
501     Ветка EDisplayClusterWarpProfileType::warp_A3D
502       Возвращает EIcvfxShaderType::WarpAndBlend
503     Ветка препроцессора — #if 0
504       Ветка EDisplayClusterWarpProfileType::warp_SL
505       Ветка EDisplayClusterWarpProfileType::warp_3D
507     Ветка default
508       Возвращает EIcvfxShaderType::Passthrough
509   Операция — ;
511 Возвращает EIcvfxShaderType::Invalid
```

<a id="sym-811317"></a>

## FIcvfxPassRenderer::EnumAddLightCardModeFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 514 · function

```
void FIcvfxPassRenderer::EnumAddLightCardModeFlags(FIcvfxRenderPassData & RenderPassData,const EShaderParameterLightCardMode InFlags)
```

AST · строки 514–519

```
516 Объявляет — EShaderParameterLightCardMode NewLightCardMode = (EShaderParameterLightCardMode)RenderPassData.PSParameters.LightCardMode;
517 Вызывает EnumAddFlags(NewLightCardMode, InFlags)
518 Записывает в RenderPassData.PSParameters.LightCardMode значение (int32)NewLightCardMode
```

<a id="sym-811318"></a>

## FIcvfxPassRenderer::EnumHasAnyLightCardModeFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 521 · function

```
bool FIcvfxPassRenderer::EnumHasAnyLightCardModeFlags(FIcvfxRenderPassData & RenderPassData,const EShaderParameterLightCardMode InFlags) const
```

AST · строки 521–525

```
523 Объявляет — EShaderParameterLightCardMode LightCardMode = (EShaderParameterLightCardMode)RenderPassData.PSParameters.LightCardMode;
524 Возвращает EnumHasAnyFlags(LightCardMode, InFlags)
```

<a id="sym-811319"></a>

## FIcvfxPassRenderer::GetViewportParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 529 · function

```
bool FIcvfxPassRenderer::GetViewportParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 529–560

```
531 Если (RenderPass == EIcvfxPassRenderPass::Base)
535   Записывает в RenderPassData.PSParameters.InputTexture значение WarpBlendParameters.Src.Texture
536   Записывает в RenderPassData.PSParameters.InputSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
538   Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderViewportInput>(true)
540   Если (WarpBlendParameters.bRenderAlphaChannel)
542     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderViewportInputAlpha>(true)
547 Объявляет — FIntPoint WarpDataSrcSize = WarpBlendParameters.Src.Texture->GetSizeXY();
548 Объявляет — FIntPoint WarpDataDstSize = WarpBlendParameters.Dest.Texture->GetSizeXY();
550 Объявляет — float U = WarpBlendParameters.Src.Rect.Min.X / (float)WarpDataSrcSize.X;
551 Объявляет — float V = WarpBlendParameters.Src.Rect.Min.Y / (float)WarpDataSrcSize.Y;
552 Объявляет — float USize = WarpBlendParameters.Src.Rect.Width() / (float)WarpDataSrcSize.X;
553 Объявляет — float VSize = WarpBlendParameters.Src.Rect.Height() / (float)WarpDataSrcSize.Y;
555 Записывает в RenderPassData.VSParameters.DrawRectanglePosScaleBias значение FVector4f(1, 1, 0, 0)
556 Записывает в RenderPassData.VSParameters.DrawRectangleInvTargetSizeAndTextureSize значение FVector4f(1, 1, 1, 1)
557 Записывает в RenderPassData.VSParameters.DrawRectangleUVScaleBias значение FVector4f(USize, VSize, U, V)
559 Возвращает true
```

<a id="sym-811320"></a>

## FIcvfxPassRenderer::GetWarpMapParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 562 · function

```
bool FIcvfxPassRenderer::GetWarpMapParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 562–601

```
564 Записывает в RenderPassData.PSParameters.ViewportTextureProjectionMatrix значение FMatrix44f(LocalUVMatrix * GetStereoMatrix())
566 Если (WarpBlendParameters.WarpInterface.IsValid())
568   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpGeometryType())
570     Ветка EDisplayClusterWarpGeometryType::WarpMesh
571     Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
574       Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderMeshWarp>(true)
575       Вызывает RenderPassData.VSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderMeshWarp>(true)
577       Записывает в RenderPassData.VSParameters.MeshToStageProjectionMatrix значение FMatrix44f(WarpBlendParameters.Context.MeshToStageMatrix)
579       Выходит из ближайшего цикла или switch — break;
582     Ветка EDisplayClusterWarpGeometryType::WarpMap
584       Объявляет — FRHITexture* WarpMap = WarpBlendParameters.WarpInterface->GetTexture(EDisplayClusterWarpBlendTextureType::WarpMap);
585       Если (WarpMap == nullptr)
587         Возвращает false
590       Записывает в RenderPassData.PSParameters.WarpMapTexture значение WarpMap
591       Записывает в RenderPassData.PSParameters.WarpMapSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
593       Выходит из ближайшего цикла или switch — break;
597   Возвращает true
600 Возвращает false
```

<a id="sym-811321"></a>

## FIcvfxPassRenderer::GetWarpBlendParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 603 · function

```
bool FIcvfxPassRenderer::GetWarpBlendParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 603–637

```
605 Если (WarpBlendParameters.WarpInterface.IsValid())
607   Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> AlphaMap = WarpBlendParameters.WarpInterface->GetTextureInterface(EDisplayClusterWarpBlendTextureType::AlphaMap);
608   Если (FRHITexture* AlphaMapTexture = AlphaMap.IsValid() ? AlphaMap->GetRHITexture() : nullptr)
610     Записывает в RenderPassData.PSParameters.AlphaMapTexture значение AlphaMapTexture
611     Записывает в RenderPassData.PSParameters.AlphaMapSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
612     Записывает в RenderPassData.PSParameters.AlphaMapComponentDepth значение AlphaMap->GetComponentDepth()
613     Записывает в RenderPassData.PSParameters.AlphaMapGammaEmbedded значение WarpBlendParameters.WarpInterface->GetAlphaMapEmbeddedGamma()
615     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderAlphaMapBlending>(true)
618   Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> BetaMap = WarpBlendParameters.WarpInterface->GetTextureInterface(EDisplayClusterWarpBlendTextureType::BetaMap);
619   Если (FRHITexture* BetaMapTexture = BetaMap.IsValid() ? BetaMap->GetRHITexture() : nullptr)
621     Записывает в RenderPassData.PSParameters.BetaMapTexture значение BetaMapTexture
622     Записывает в RenderPassData.PSParameters.BetaMapSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
623     Записывает в RenderPassData.PSParameters.BetaMapComponentDepth значение BetaMap->GetComponentDepth()
628     Записывает в RenderPassData.PSParameters.AlphaMapGammaEmbedded значение WarpBlendParameters.WarpInterface->GetAlphaMapEmbeddedGamma()
630     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderBetaMapBlending>(true)
633   Возвращает true
636 Возвращает false
```

<a id="sym-811322"></a>

## FIcvfxPassRenderer::InitializeLightCardParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 639 · function

```
void FIcvfxPassRenderer::InitializeLightCardParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 639–657

```
641 Записывает в RenderPassData.PSParameters.LightCardMode значение (int32)EShaderParameterLightCardMode::None
646 Записывает в RenderPassData.PSParameters.LightCardUnderSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
647 Записывает в RenderPassData.PSParameters.LightCardUnderTexture значение WarpBlendParameters.Src.Texture
649 Записывает в RenderPassData.PSParameters.LightCardOverSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
650 Записывает в RenderPassData.PSParameters.LightCardOverTexture значение WarpBlendParameters.Src.Texture
652 Записывает в RenderPassData.PSParameters.UVLightCardUnderSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
653 Записывает в RenderPassData.PSParameters.UVLightCardUnderTexture значение WarpBlendParameters.Src.Texture
655 Записывает в RenderPassData.PSParameters.UVLightCardOverSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
656 Записывает в RenderPassData.PSParameters.UVLightCardOverTexture значение WarpBlendParameters.Src.Texture
```

<a id="sym-811323"></a>

## FIcvfxPassRenderer::GetLightCardParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 659 · function

```
bool FIcvfxPassRenderer::GetLightCardParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 659–699

```
661 Записывает в RenderPassData.PSParameters.OverlayProjectionMatrix значение FMatrix44f(LocalUVMatrix)
663 Выбор ветви — switch (RenderPass)
665   Ветка EIcvfxPassRenderPass::Base
666     Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::LightCardUnder))
669       Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::LIGHTCARD_UNDER)
672     Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::LightCardOver) && !ICVFXParameters.IsMultiCamerasUsed())
675       Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::LIGHTCARD_OVER)
677     Выходит из ближайшего цикла или switch — break;
679   Ветка EIcvfxPassRenderPass::LightCardOver
680     Если (EnumHasAllFlags(RenderState, EIcvfxPassRenderState::LightCardOver))
682       Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::LIGHTCARD_OVER)
684     Выходит из ближайшего цикла или switch — break;
686   Ветка default
687     Выходит из ближайшего цикла или switch — break;
690 Если (EnumHasAnyLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::LIGHTCARD_UNDER | EShaderParameterLightCardMode::LIGHTCARD_OVER))
692   Записывает в RenderPassData.PSParameters.LightCardUnderTexture значение ICVFXParameters.LightCardUnder.Texture ? ICVFXParameters.LightCardUnder.Texture : ICVFXParameters.LightCardOver.Texture
693   Записывает в RenderPassData.PSParameters.LightCardOverTexture значение ICVFXParameters.LightCardOver.Texture ? ICVFXParameters.LightCardOver.Texture : ICVFXParameters.LightCardUnder.Texture
695   Возвращает true
698 Возвращает false
```

<a id="sym-811324"></a>

## FIcvfxPassRenderer::GetUVLightCardParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 701 · function

```
bool FIcvfxPassRenderer::GetUVLightCardParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 701–750

```
704 Если (!RenderPassData.VSPermutationVector.Get<IcvfxShaderPermutation::FIcvfxShaderMeshWarp>())
706   Возвращает false
709 Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::UVLightCardMerged))
711   Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::UVLIGHTCARD_MERGE)
714 Выбор ветви — switch (RenderPass)
716   Ветка EIcvfxPassRenderPass::Base
717     Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::UVLightCardUnder))
720       Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::UVLIGHTCARD_UNDER)
723     Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::UVLightCardOver) && !ICVFXParameters.IsMultiCamerasUsed())
726       Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::UVLIGHTCARD_OVER)
728     Выходит из ближайшего цикла или switch — break;
730   Ветка EIcvfxPassRenderPass::LightCardOver
731     Если (EnumHasAllFlags(RenderState, EIcvfxPassRenderState::UVLightCardOver))
733       Вызывает EnumAddLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::UVLIGHTCARD_OVER)
735     Выходит из ближайшего цикла или switch — break;
737   Ветка default
738     Выходит из ближайшего цикла или switch — break;
741 Если (EnumHasAnyLightCardModeFlags(RenderPassData, EShaderParameterLightCardMode::UVLIGHTCARD_UNDER | EShaderParameterLightCardMode::UVLIGHTCARD_OVER))
743   Записывает в RenderPassData.PSParameters.UVLightCardUnderTexture значение ICVFXParameters.UVLightCardUnder.Texture ? ICVFXParameters.UVLightCardUnder.Texture : ICVFXParameters.UVLightCardOver.Texture
744   Записывает в RenderPassData.PSParameters.UVLightCardOverTexture значение ICVFXParameters.UVLightCardOver.Texture ? ICVFXParameters.UVLightCardOver.Texture : ICVFXParameters.UVLightCardUnder.Texture
746   Возвращает true
749 Возвращает false
```

<a id="sym-811325"></a>

## FIcvfxPassRenderer::GetOverlappedInnerCameras

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 752 · function

```
int32 FIcvfxPassRenderer::GetOverlappedInnerCameras(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 752–780

```
754 Объявляет — static const FMatrix Game2Render( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
761 Объявляет — int32 OutOverlapCameraNum = 0;
763 Цикл — for (int32 CameraIndex = 0; CameraIndex < ActiveCameraIndex && ICVFXParameters.Cameras.IsValidIndex(CameraIndex) && CameraIndex < MAX_INNER_CAMERAS_AMOUNT; CameraIndex++)
765   Объявляет — const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& Camera = ICVFXParameters.Cameras[CameraIndex];
766   Объявляет — const FRotationTranslationMatrix CameraTranslationMatrix(Camera.ViewProjection.ViewRotation, Camera.ViewProjection.ViewLocation);
768   Объявляет — const FMatrix WorldToCamera = CameraTranslationMatrix.Inverse();
769   Объявляет — const FMatrix UVMatrix = WorldToCamera * Game2Render * Camera.ViewProjection.PrjMatrix;
770   Объявляет — const FMatrix InnerCameraProjectionMatrix = UVMatrix * WarpBlendParameters.Context.TextureMatrix;
772   Записывает в RenderPassData.PSParameters.OverlappedInnerCamerasProjectionMatrices[CameraIndex] значение FMatrix44f(InnerCameraProjectionMatrix)
773   Записывает в RenderPassData.PSParameters.OverlappedInnerCameraSoftEdges[CameraIndex] значение GDisplayClusterShadersICVFXOverlapInnerFrustumSoftEdges ? FVector4f(Camera.SoftEdge) : FVector4f(0, 0, 0, 0)
776   Операция — OutOverlapCameraNum++
779 Возвращает OutOverlapCameraNum
```

<a id="sym-811326"></a>

## FIcvfxPassRenderer::GetCameraOverlapParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 782 · function

```
EDisplayClusterShaderParametersICVFX_ChromakeySource FIcvfxPassRenderer::GetCameraOverlapParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 782–821

```
784 Объявляет — int32 OverlapCameraNum = 0;
785 Объявляет — EDisplayClusterShaderParametersICVFX_ChromakeySource OutChromakeySource = EDisplayClusterShaderParametersICVFX_ChromakeySource::Default;
787 Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::EnableInnerFrustumChromakeyOverlap))
789   Выбор ветви — switch (RenderPass)
791     Ветка EIcvfxPassRenderPass::InnerFrustumIterator
793       Если (!GDisplayClusterShadersICVFXEnableInnerFrustumUnderOverlap)
795         Записывает в OverlapCameraNum значение GetOverlappedInnerCameras(RenderPassData)
797       Выходит из ближайшего цикла или switch — break;
799     Ветка EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator
802       Записывает в OutChromakeySource значение EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor
805       Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderInnerCameraOverlap>(true)
808       Записывает в OverlapCameraNum значение GetOverlappedInnerCameras(RenderPassData)
810       Выходит из ближайшего цикла или switch — break;
813     Ветка default
814       Выходит из ближайшего цикла или switch — break;
818 Записывает в RenderPassData.PSParameters.OverlappedInnerCamerasNum значение OverlapCameraNum
820 Возвращает OutChromakeySource
```

<a id="sym-811327"></a>

## FIcvfxPassRenderer::GetCameraParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 823 · function

```
bool FIcvfxPassRenderer::GetCameraParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 823–866

```
825 Если (!ICVFXParameters.IsCameraUsed(ActiveCameraIndex))
827   Возвращает false
830 Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderInnerCamera>(true)
832 Объявляет — const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& Camera = ICVFXParameters.Cameras[ActiveCameraIndex];
834 Объявляет — static const FMatrix Game2Render( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
840 Объявляет — const FRotationTranslationMatrix CameraTranslationMatrix(Camera.ViewProjection.ViewRotation, Camera.ViewProjection.ViewLocation);
842 Объявляет — const FMatrix WorldToCamera = CameraTranslationMatrix.Inverse();
843 Объявляет — const FMatrix UVMatrix = WorldToCamera * Game2Render * Camera.ViewProjection.PrjMatrix;
844 Объявляет — const FMatrix InnerCameraProjectionMatrix = UVMatrix * WarpBlendParameters.Context.TextureMatrix;
846 Записывает в RenderPassData.PSParameters.InnerCameraTexture значение Camera.Resource.Texture
847 Записывает в RenderPassData.PSParameters.InnerCameraSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
849 Записывает в RenderPassData.PSParameters.InnerCameraProjectionMatrix значение FMatrix44f(InnerCameraProjectionMatrix)
851 Объявляет — float InnerCameraFrameAspectRatio = 1.f;
852 Если (Camera.Resource.Texture)
855   Объявляет — const FIntPoint InnerCameraTextureSize = Camera.Resource.Texture->GetSizeXY();
856   Записывает в InnerCameraFrameAspectRatio значение float(InnerCameraTextureSize.X) / InnerCameraTextureSize.Y
859 Записывает в RenderPassData.PSParameters.InnerCameraSoftEdge значение FVector4f(Camera.SoftEdge)
861 Записывает в RenderPassData.PSParameters.InnerCameraBorderColor значение Camera.InnerCameraBorderColor
862 Записывает в RenderPassData.PSParameters.InnerCameraBorderThickness значение Camera.InnerCameraBorderThickness
863 Записывает в RenderPassData.PSParameters.InnerCameraFrameAspectRatio значение InnerCameraFrameAspectRatio
865 Возвращает true
```

<a id="sym-811328"></a>

## FIcvfxPassRenderer::GetCameraChromakeyParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 868 · function

```
bool FIcvfxPassRenderer::GetCameraChromakeyParameters(FIcvfxRenderPassData & RenderPassData,const EDisplayClusterShaderParametersICVFX_ChromakeySource InChromakeySource)
```

AST · строки 868–942

```
870 Если (!ICVFXParameters.IsCameraUsed(ActiveCameraIndex))
872   Возвращает false
875 Объявляет — const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& Camera = ICVFXParameters.Cameras[ActiveCameraIndex];
877 Объявляет — EDisplayClusterShaderParametersICVFX_ChromakeySource ChromakeySource = Camera.ChromakeySource;
880 Если (InChromakeySource != EDisplayClusterShaderParametersICVFX_ChromakeySource::Default)
882   Записывает в ChromakeySource значение InChromakeySource
883 Операция — ;
886 Выбор ветви — switch (ChromakeySource)
888   Ветка EDisplayClusterShaderParametersICVFX_ChromakeySource::ChromakeyLayers
891     Если (RenderPassData.PSParameters.InnerCameraTexture == nullptr || Camera.Chromakey.Texture == nullptr)
895       Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderInnerCamera>(false)
897       Возвращает false
900     Записывает в RenderPassData.PSParameters.ChromakeyColor значение Camera.ChromakeyColor
901     Записывает в RenderPassData.PSParameters.ChromakeyCameraTexture значение Camera.Chromakey.Texture
902     Записывает в RenderPassData.PSParameters.ChromakeyCameraSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
904     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderChromakey>(true)
906     Возвращает true
909   Ветка EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor
911     Если (RenderPass == EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator)
913       Записывает в RenderPassData.PSParameters.ChromakeyColor значение Camera.OverlapChromakeyColor
915     Иначе
917       Записывает в RenderPassData.PSParameters.ChromakeyColor значение Camera.ChromakeyColor
920     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderChromakeyFrameColor>(true)
922     Возвращает true
925   Ветка EDisplayClusterShaderParametersICVFX_ChromakeySource::Default
927   Ветка EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
928   Ветка default
929     Выходит из ближайшего цикла или switch — break;
933 Если (RenderPassData.PSParameters.InnerCameraTexture == nullptr)
936   Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderInnerCamera>(false)
938   Возвращает false
941 Возвращает false
```

<a id="sym-811329"></a>

## FIcvfxPassRenderer::GetCameraChromakeyMarkerParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 944 · function

```
bool FIcvfxPassRenderer::GetCameraChromakeyMarkerParameters(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 944–989

```
946 Если (!ICVFXParameters.IsCameraUsed(ActiveCameraIndex))
948   Возвращает false
951 Объявляет — const FDisplayClusterShaderParameters_ICVFX::FCameraSettings& Camera = ICVFXParameters.Cameras[ActiveCameraIndex];
953 Если (RenderPass == EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator)
955   Если (Camera.IsOverlapChromakeyMarkerUsed())
957     Записывает в RenderPassData.PSParameters.ChromakeyMarkerColor значение Camera.OverlapChromakeyMarkersColor
959     Записывает в RenderPassData.PSParameters.ChromakeyMarkerTexture значение Camera.OverlapChromakeyMarkerTextureRHI
960     Записывает в RenderPassData.PSParameters.ChromakeyMarkerSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
962     Записывает в RenderPassData.PSParameters.ChromakeyMarkerScale значение Camera.OverlapChromakeyMarkersScale
963     Записывает в RenderPassData.PSParameters.ChromakeyMarkerDistance значение Camera.OverlapChromakeyMarkersDistance
964     Записывает в RenderPassData.PSParameters.ChromakeyMarkerOffset значение FVector2f(Camera.OverlapChromakeyMarkersOffset)
966     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderChromakeyMarker>(true)
967     Возвращает true
970 Иначе
972   Если (Camera.IsChromakeyMarkerUsed())
974     Записывает в RenderPassData.PSParameters.ChromakeyMarkerColor значение Camera.ChromakeyMarkersColor
976     Записывает в RenderPassData.PSParameters.ChromakeyMarkerTexture значение Camera.ChromakeMarkerTextureRHI
977     Записывает в RenderPassData.PSParameters.ChromakeyMarkerSampler значение TStaticSamplerState<SF_Trilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
979     Записывает в RenderPassData.PSParameters.ChromakeyMarkerScale значение Camera.ChromakeyMarkersScale
980     Записывает в RenderPassData.PSParameters.ChromakeyMarkerDistance значение Camera.ChromakeyMarkersDistance
981     Записывает в RenderPassData.PSParameters.ChromakeyMarkerOffset значение FVector2f(Camera.ChromakeyMarkersOffset)
983     Вызывает RenderPassData.PSPermutationVector.Set<IcvfxShaderPermutation::FIcvfxShaderChromakeyMarker>(true)
984     Возвращает true
988 Возвращает false
```

<a id="sym-811330"></a>

## FIcvfxPassRenderer::InitRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 991 · function

```
void FIcvfxPassRenderer::InitRenderPass(FIcvfxRenderPassData & RenderPassData)
```

AST · строки 991–1040

```
994 Вызывает GetViewportParameters(RenderPassData)
997 Если (WarpBlendParameters.WarpInterface.IsValid())
999   Вызывает GetWarpMapParameters(RenderPassData)
1001   Если (!EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::BlendDisabled))
1003     Вызывает GetWarpBlendParameters(RenderPassData)
1012   Если (ICVFXParameters.LightCardGamma > KINDA_SMALL_NUMBER)
1014     Записывает в RenderPassData.PSParameters.LightCardGamma значение 1.0f / ICVFXParameters.LightCardGamma
1016   Иначе
1018     Записывает в RenderPassData.PSParameters.LightCardGamma значение 1.0f
1022   Вызывает InitializeLightCardParameters(RenderPassData)
1023   Вызывает GetLightCardParameters(RenderPassData)
1024   Вызывает GetUVLightCardParameters(RenderPassData)
1027   Если (GetCameraParameters(RenderPassData))
1030     Объявляет — EDisplayClusterShaderParametersICVFX_ChromakeySource ChromakeySourceOverride = GetCameraOverlapParameters(RenderPassData);
1033     Если (GetCameraChromakeyParameters(RenderPassData, ChromakeySourceOverride))
1036       Вызывает GetCameraChromakeyMarkerParameters(RenderPassData)
```

<a id="sym-811331"></a>

## FIcvfxPassRenderer::ImplBeginRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1042 · function

```
bool FIcvfxPassRenderer::ImplBeginRenderPass(FRHICommandListImmediate & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit) const
```

AST · строки 1042–1068

```
1044 Если (WarpBlendParameters.WarpInterface.IsValid())
1046   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpGeometryType())
1048     Ветка EDisplayClusterWarpGeometryType::WarpMap
1049       Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
1050       Возвращает true
1052     Ветка EDisplayClusterWarpGeometryType::WarpMesh
1053     Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
1055       Объявляет — const IDisplayClusterRender_MeshComponentProxy* WarpMeshProxy = WarpBlendParameters.WarpInterface->GetWarpMeshProxy_RenderThread();
1056       Если (WarpMeshProxy != nullptr)
1058         Возвращает WarpMeshProxy->BeginRender_RenderThread(RHICmdList, GraphicsPSOInit)
1060       Выходит из ближайшего цикла или switch — break;
1062     Ветка default
1063       Выходит из ближайшего цикла или switch — break;
1067 Возвращает false
```

<a id="sym-811332"></a>

## FIcvfxPassRenderer::ImplFinishRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1070 · function

```
bool FIcvfxPassRenderer::ImplFinishRenderPass(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 1070–1097

```
1072 Если (WarpBlendParameters.WarpInterface.IsValid())
1074   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpGeometryType())
1076     Ветка EDisplayClusterWarpGeometryType::WarpMap
1078       Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
1079       Возвращает true
1081     Ветка EDisplayClusterWarpGeometryType::WarpMesh
1082     Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
1084       Объявляет — const IDisplayClusterRender_MeshComponentProxy* WarpMeshProxy = WarpBlendParameters.WarpInterface->GetWarpMeshProxy_RenderThread();
1085       Если (WarpMeshProxy != nullptr)
1087         Возвращает WarpMeshProxy->FinishRender_RenderThread(RHICmdList)
1089       Выходит из ближайшего цикла или switch — break;
1091     Ветка default
1092       Выходит из ближайшего цикла или switch — break;
1096 Возвращает false
```

<a id="sym-811333"></a>

## FIcvfxPassRenderer::RenderPassthrough

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1099 · function

```
bool FIcvfxPassRenderer::RenderPassthrough(FRHICommandListImmediate & RHICmdList,FIcvfxRenderPassData & RenderPassData)
```

AST · строки 1099–1144

```
1101 Если (WarpBlendParameters.WarpInterface.IsValid() == false)
1103   Возвращает false
1107 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1108 Объявляет — TShaderMapRef<FIcvfxWarpVS> VertexShader(ShaderMap, RenderPassData.VSPermutationVector);
1109 Объявляет — TShaderMapRef<FIcvfxPassthroughPS> PixelShader(ShaderMap);
1110 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
1113   Возвращает false
1116 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1118 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1120 Если (ImplBeginRenderPass(RHICmdList, GraphicsPSOInit))
1124   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1125   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
1127   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1128   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1130   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1131   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <>::GetRHI()
1132   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1135   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), RenderPassData.VSParameters)
1136   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), RenderPassData.PSParameters)
1138   Вызывает ImplFinishRenderPass(RHICmdList)
1140   Возвращает true
1143 Возвращает false
```

<a id="sym-811334"></a>

## FIcvfxPassRenderer::RenderCurentPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1146 · function

```
bool FIcvfxPassRenderer::RenderCurentPass(FRHICommandListImmediate & RHICmdList,FIcvfxRenderPassData & RenderPassData)
```

AST · строки 1146–1226

```
1148 Если (WarpBlendParameters.WarpInterface.IsValid() == false)
1150   Возвращает false
1154 Если (!IcvfxShaderPermutation::ShouldCompileCommonPSPermutation(RenderPassData.PSPermutationVector))
1156   Вызывает UE_LOGF(LogDisplayClusterShaders, Warning, "Invalid permutation vector %d for shader FIcvfxWarpPS", RenderPassData.PSPermutationVector.ToDimensionValueId())
1158   Возвращает false
1161 Если (!IcvfxShaderPermutation::ShouldCompileCommonVSPermutation(RenderPassData.VSPermutationVector))
1163   Вызывает UE_LOGF(LogDisplayClusterShaders, Warning, "Invalid permutation vector %d for shader FIcvfxWarpVS", RenderPassData.VSPermutationVector.ToDimensionValueId())
1165   Возвращает false
1169 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1170 Объявляет — TShaderMapRef<FIcvfxWarpVS> VertexShader(ShaderMap, RenderPassData.VSPermutationVector);
1171 Объявляет — TShaderMapRef<FIcvfxWarpPS> PixelShader(ShaderMap, RenderPassData.PSPermutationVector);
1173 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
1175   Вызывает UE_LOGF(LogDisplayClusterShaders, Warning, "ICVFX shaders are not initialized properly.")
1177   Возвращает false
1180 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1182 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1183 Если (ImplBeginRenderPass(RHICmdList, GraphicsPSOInit))
1186   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
1187   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
1189   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1190   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1192   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1194   Выбор ветви — switch (RenderPass)
1196     Ветка EIcvfxPassRenderPass::InnerFrustumIterator
1197     Ветка EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator
1199       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
1200       Выходит из ближайшего цикла или switch — break;
1202     Ветка EIcvfxPassRenderPass::LightCardOver
1204       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <CW_RGBA, BO_Add, BF_One, BF_SourceAlpha, BO_Add, BF_Zero, BF_One>::GetRHI()
1205       Выходит из ближайшего цикла или switch — break;
1207     Ветка EIcvfxPassRenderPass::Base
1208     Ветка default
1210       Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <>::GetRHI()
1211       Выходит из ближайшего цикла или switch — break;
1214   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1217   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), RenderPassData.VSParameters)
1218   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), RenderPassData.PSParameters)
1220   Вызывает ImplFinishRenderPass(RHICmdList)
1222   Возвращает true
1225 Возвращает false
```

<a id="sym-811335"></a>

## FIcvfxPassRenderer::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1228 · function

```
bool FIcvfxPassRenderer::Initialize()
```

AST · строки 1228–1269

```
1230 Если (WarpBlendParameters.WarpInterface.IsValid() == false)
1232   Возвращает false
1236 Записывает в PixelShaderType значение GetPixelShaderType()
1237 Если (EIcvfxShaderType::Invalid == PixelShaderType)
1239   Возвращает false
1242 Если (WarpBlendParameters.WarpInterface->GetTexture(EDisplayClusterWarpBlendTextureType::AlphaMap) == nullptr)
1244   Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::BlendDisabled)
1245 Операция — ;
1247 Объявляет — const EVarIcvfxMPCDIShaderType ShaderType = (EVarIcvfxMPCDIShaderType)CVarIcvfxMPCDIShaderType.GetValueOnAnyThread();
1249 Выбор ветви — switch (ShaderType)
1251   Ветка EVarIcvfxMPCDIShaderType::DefaultNoBlend
1252     Вызывает EnumAddFlags(RenderState, EIcvfxPassRenderState::BlendDisabled)
1253     Выходит из ближайшего цикла или switch — break;
1255   Ветка EVarIcvfxMPCDIShaderType::Passthrough
1256     Записывает в PixelShaderType значение EIcvfxShaderType::Passthrough
1257     Выходит из ближайшего цикла или switch — break;
1259   Ветка EVarIcvfxMPCDIShaderType::Disable
1260     Возвращает false
1262   Ветка EVarIcvfxMPCDIShaderType::Default
1263   Ветка default
1265     Выходит из ближайшего цикла или switch — break;
1266 Операция — ;
1268 Возвращает true
```

<a id="sym-811336"></a>

## FIcvfxPassRenderer::SetRenderPass_LightCardOver

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1271 · function

```
bool FIcvfxPassRenderer::SetRenderPass_LightCardOver()
```

AST · строки 1271–1283

```
1273 Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::LightCardOver | EIcvfxPassRenderState::UVLightCardOver))
1276   Записывает в ActiveCameraIndex значение INDEX_NONE
1277   Записывает в RenderPass значение EIcvfxPassRenderPass::LightCardOver
1279   Возвращает true
1282 Возвращает false
```

<a id="sym-811337"></a>

## FIcvfxPassRenderer::SetRenderPass_InnerFrustumChromakeyOverlapIterator

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1285 · function

```
bool FIcvfxPassRenderer::SetRenderPass_InnerFrustumChromakeyOverlapIterator()
```

AST · строки 1285–1298

```
1288 Если (EnumHasAnyFlags(RenderState, EIcvfxPassRenderState::EnableInnerFrustumChromakeyOverlap))
1291   Записывает в ActiveCameraIndex значение 1
1292   Записывает в RenderPass значение EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator
1294   Возвращает true
1297 Возвращает false
```

<a id="sym-811338"></a>

## FIcvfxPassRenderer::DoRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1301 · function

```
bool FIcvfxPassRenderer::DoRenderPass(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1301–1405

```
1303 Выбор ветви — switch (RenderPass)
1305   Ветка EIcvfxPassRenderPass::None
1306     Записывает в RenderPass значение EIcvfxPassRenderPass::Base
1307     Если (ICVFXParameters.IsAnyCameraUsed())
1309       Записывает в ActiveCameraIndex значение 0
1311     Выходит из ближайшего цикла или switch — break;
1313   Ветка EIcvfxPassRenderPass::Base
1314     Если (ICVFXParameters.IsMultiCamerasUsed())
1317       Записывает в RenderPass значение EIcvfxPassRenderPass::InnerFrustumIterator
1318       Записывает в ActiveCameraIndex значение 1
1319       Выходит из ближайшего цикла или switch — break;
1323     Записывает в RenderPass значение EIcvfxPassRenderPass::None
1324     Возвращает false
1326   Ветка EIcvfxPassRenderPass::InnerFrustumIterator
1327     Если (!ICVFXParameters.IsCameraUsed(++ActiveCameraIndex))
1330       Если (!SetRenderPass_InnerFrustumChromakeyOverlapIterator() && !SetRenderPass_LightCardOver())
1333         Записывает в RenderPass значение EIcvfxPassRenderPass::None
1334         Возвращает false
1337     Выходит из ближайшего цикла или switch — break;
1339   Ветка EIcvfxPassRenderPass::LightCardOver
1341     Записывает в RenderPass значение EIcvfxPassRenderPass::None
1343     Возвращает false
1345   Ветка EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator
1346     Если (!ICVFXParameters.IsCameraUsed(++ActiveCameraIndex))
1348       Если (!SetRenderPass_LightCardOver())
1351         Записывает в RenderPass значение EIcvfxPassRenderPass::None
1352         Возвращает false
1355     Выходит из ближайшего цикла или switch — break;
1357   Ветка default
1358     Возвращает false
1362 Объявляет — FIcvfxRenderPassData RenderPassData;
1363 Вызывает InitRenderPass(RenderPassData)
1365 Выбор ветви — switch (RenderPass)
1367   Ветка EIcvfxPassRenderPass::Base
1369     Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_IcvfxRenderPass_Base, "nDisplay_IcvfxRenderPass_Base")
1371     Вызывает RenderCurentPass(RHICmdList, RenderPassData)
1373     Выходит из ближайшего цикла или switch — break;
1375   Ветка EIcvfxPassRenderPass::InnerFrustumIterator
1377     Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_IcvfxRenderPass_InnerFrustumIterator, "nDisplay_IcvfxRenderPass_InnerFrustumIterator")
1379     Вызывает RenderCurentPass(RHICmdList, RenderPassData)
1381     Выходит из ближайшего цикла или switch — break;
1383   Ветка EIcvfxPassRenderPass::InnerFrustumChromakeyOverlapIterator
1385     Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_IcvfxRenderPass_InnerFrustumChromakeyOverlapIterator, "nDisplay_IcvfxRenderPass_InnerFrustumChromakeyOverlapIterator")
1387     Вызывает RenderCurentPass(RHICmdList, RenderPassData)
1389     Выходит из ближайшего цикла или switch — break;
1391   Ветка EIcvfxPassRenderPass::LightCardOver
1393     Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_IcvfxRenderPass_LightCardOver, "nDisplay_IcvfxRenderPass_LightCardOver")
1395     Вызывает RenderCurentPass(RHICmdList, RenderPassData)
1397     Выходит из ближайшего цикла или switch — break;
1399   Ветка default
1400     Вызывает RenderCurentPass(RHICmdList, RenderPassData)
1401     Выходит из ближайшего цикла или switch — break;
1404 Возвращает true
```

<a id="sym-811339"></a>

## FIcvfxPassRenderer::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1407 · function

```
bool FIcvfxPassRenderer::Render(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1407–1437

```
1410 Объявляет — FIntRect MPCDIViewportRect = GetViewportRect();
1411 Вызывает RHICmdList.SetViewport(MPCDIViewportRect.Min.X, MPCDIViewportRect.Min.Y, 0.0f, MPCDIViewportRect.Max.X, MPCDIViewportRect.Max.Y, 1.0f)
1414 Выбор ветви — switch (PixelShaderType)
1416   Ветка EIcvfxShaderType::Passthrough
1418     Записывает в LocalUVMatrix значение FMatrix::Identity
1419     Объявляет — FIcvfxRenderPassData RenderPassData;
1420     Вызывает InitRenderPass(RenderPassData)
1421     Вызывает RenderPassthrough(RHICmdList, RenderPassData)
1422     Выходит из ближайшего цикла или switch — break;
1425   Ветка EIcvfxShaderType::WarpAndBlend
1427     Записывает в LocalUVMatrix значение WarpBlendParameters.Context.UVMatrix * WarpBlendParameters.Context.TextureMatrix * WarpBlendParameters.Context.RegionMatrix
1430     Цикл с условием — while (DoRenderPass(RHICmdList))
1430       Операция — ;
1432     Выходит из ближайшего цикла или switch — break;
1436 Возвращает true
```

<a id="sym-811340"></a>

## FDisplayClusterShadersWarpblend_ICVFX::RenderWarpBlend_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.cpp, строка 1442 · function

```
bool FDisplayClusterShadersWarpblend_ICVFX::RenderWarpBlend_ICVFX(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters,const FDisplayClusterShaderParameters_ICVFX & InICVFXParameters)
```

AST · строки 1442–1468

```
1444 Вызывает check(IsInRenderingThread())
1446 Объявляет — FIcvfxPassRenderer IcvfxPassRenderer(InWarpBlendParameters, InICVFXParameters);
1448 Если (!IcvfxPassRenderer.Initialize())
1450   Возвращает false
1453 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_Icvfx_WarpBlend, "nDisplay_Icvfx_WarpBlend")
1456 Объявляет — bool bIsRenderSuccess = false;
1457 Объявляет — FRHIRenderPassInfo RPInfo(InWarpBlendParameters.Dest.Texture, ERenderTargetActions::Load_Store);
1458 Вызывает RHICmdList.Transition(FRHITransitionInfo(InWarpBlendParameters.Dest.Texture, ERHIAccess::Unknown, ERHIAccess::RTV))
1460 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay_IcvfxWarpBlend"))
1462 Записывает в bIsRenderSuccess значение IcvfxPassRenderer.Render(RHICmdList)
1464 Вызывает RHICmdList.EndRenderPass()
1465 Вызывает RHICmdList.Transition(FRHITransitionInfo(InWarpBlendParameters.Dest.Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
1467 Возвращает bIsRenderSuccess
```

<a id="sym-811341"></a>

## FDisplayClusterShadersWarpblend_ICVFX::RenderWarpBlend_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_ICVFX.h, строка 17 · prototype

```
bool FDisplayClusterShadersWarpblend_ICVFX::RenderWarpBlend_ICVFX(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters,const FDisplayClusterShaderParameters_ICVFX & InICVFXParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811340)

<a id="sym-811342"></a>

## MpcdiShaderPermutation::ShouldCompileCommonPSPermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 78 · function

```
bool MpcdiShaderPermutation::ShouldCompileCommonPSPermutation(const FGlobalShaderPermutationParameters & Parameters,const FCommonPSDomain & PermutationVector)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-811343"></a>

## MpcdiShaderPermutation::ShouldCompileCommonVSPermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 83 · function

```
bool MpcdiShaderPermutation::ShouldCompileCommonVSPermutation(const FGlobalShaderPermutationParameters & Parameters,const FCommonVSDomain & PermutationVector)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-811344"></a>

## FMpcdiWarpVS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 119 · prototype

```
FMpcdiWarpVS::DECLARE_GLOBAL_SHADER(FMpcdiWarpVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811345"></a>

## FMpcdiWarpVS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 120 · prototype

```
FMpcdiWarpVS::SHADER_USE_PARAMETER_STRUCT(FMpcdiWarpVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811346"></a>

## FMpcdiWarpVS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 125 · function

```
bool FMpcdiWarpVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 125–134

```
128 Если (!IsPCPlatform(Parameters.Platform))
130   Возвращает false
133 Возвращает MpcdiShaderPermutation::ShouldCompileCommonVSPermutation(Parameters, FPermutationDomain(Parameters.PermutationId))
```

<a id="sym-811347"></a>

## FMpcdiWarpPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 142 · prototype

```
FMpcdiWarpPS::DECLARE_GLOBAL_SHADER(FMpcdiWarpPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811348"></a>

## FMpcdiWarpPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 143 · prototype

```
FMpcdiWarpPS::SHADER_USE_PARAMETER_STRUCT(FMpcdiWarpPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811349"></a>

## FMpcdiWarpPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 148 · function

```
bool FMpcdiWarpPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 148–157

```
151 Если (!IsPCPlatform(Parameters.Platform))
153   Возвращает false
156 Возвращает MpcdiShaderPermutation::ShouldCompileCommonPSPermutation(Parameters, FPermutationDomain(Parameters.PermutationId))
```

<a id="sym-811350"></a>

## FMpcdiPassthroughPS::DECLARE_GLOBAL_SHADER

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 165 · prototype

```
FMpcdiPassthroughPS::DECLARE_GLOBAL_SHADER(FMpcdiPassthroughPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-811351"></a>

## FMpcdiPassthroughPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 166 · prototype

```
FMpcdiPassthroughPS::SHADER_USE_PARAMETER_STRUCT(FMpcdiPassthroughPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-811352"></a>

## FMpcdiPassthroughPS::ShouldCompilePermutation

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 169 · function

```
bool FMpcdiPassthroughPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 169–178

```
172 Если (!IsPCPlatform(Parameters.Platform))
174   Возвращает false
177 Возвращает true
```

<a id="sym-811353"></a>

## FMpcdiPassRenderer::FMpcdiPassRenderer

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 196 · function

```
FMpcdiPassRenderer::FMpcdiPassRenderer(const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters)
```

AST · строки 196–198

```
197 Инициализирует — : WarpBlendParameters(InWarpBlendParameters)
198 Пустое тело функции.
```

<a id="sym-811354"></a>

## FMpcdiPassRenderer::GetStereoMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 210 · function

```
FMatrix FMpcdiPassRenderer::GetStereoMatrix() const
```

AST · строки 210–222

```
212 Объявляет — FIntPoint WarpDataSrcSize = WarpBlendParameters.Src.Texture->GetSizeXY();
213 Объявляет — FIntPoint WarpDataDstSize = WarpBlendParameters.Dest.Texture->GetSizeXY();
215 Объявляет — FMatrix StereoMatrix = FMatrix::Identity;
216 Записывает в StereoMatrix.M[0][0] значение float(WarpBlendParameters.Src.Rect.Width()) / float(WarpDataSrcSize.X)
217 Записывает в StereoMatrix.M[1][1] значение float(WarpBlendParameters.Src.Rect.Height()) / float(WarpDataSrcSize.Y)
218 Записывает в StereoMatrix.M[3][0] значение float(WarpBlendParameters.Src.Rect.Min.X) / float(WarpDataSrcSize.X)
219 Записывает в StereoMatrix.M[3][1] значение float(WarpBlendParameters.Src.Rect.Min.Y) / float(WarpDataSrcSize.Y)
221 Возвращает StereoMatrix
```

<a id="sym-811355"></a>

## FMpcdiPassRenderer::GetViewportRect

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 224 · function

```
FIntRect FMpcdiPassRenderer::GetViewportRect() const
```

AST · строки 224–232

```
226 Объявляет — const int32 PosX = WarpBlendParameters.Dest.Rect.Min.X;
227 Объявляет — const int32 PosY = WarpBlendParameters.Dest.Rect.Min.Y;
228 Объявляет — const int32 SizeX = WarpBlendParameters.Dest.Rect.Width();
229 Объявляет — const int32 SizeY = WarpBlendParameters.Dest.Rect.Height();
231 Возвращает FIntRect(FIntPoint(PosX, PosY), FIntPoint(PosX + SizeX, PosY + SizeY))
```

<a id="sym-811356"></a>

## FMpcdiPassRenderer::GetPixelShaderType

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 234 · function

```
EMpcdiShaderType FMpcdiPassRenderer::GetPixelShaderType()
```

AST · строки 234–253

```
236 Если (WarpBlendParameters.WarpInterface.IsValid())
238   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpProfileType())
240     Ветка EDisplayClusterWarpProfileType::warp_2D
241     Ветка EDisplayClusterWarpProfileType::warp_A3D
242       Возвращает EMpcdiShaderType::WarpAndBlend
243     Ветка препроцессора — #if 0
244       Ветка EDisplayClusterWarpProfileType::warp_SL
245       Ветка EDisplayClusterWarpProfileType::warp_3D
247     Ветка default
248       Возвращает EMpcdiShaderType::Passthrough
249   Операция — ;
252 Возвращает EMpcdiShaderType::Invalid
```

<a id="sym-811357"></a>

## FMpcdiPassRenderer::GetViewportParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 257 · function

```
bool FMpcdiPassRenderer::GetViewportParameters(FMpcdiRenderPassData & RenderPassData)
```

AST · строки 257–276

```
260 Записывает в RenderPassData.PSParameters.InputTexture значение WarpBlendParameters.Src.Texture
261 Записывает в RenderPassData.PSParameters.InputSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
264 Объявляет — FIntPoint WarpDataSrcSize = WarpBlendParameters.Src.Texture->GetSizeXY();
265 Объявляет — FIntPoint WarpDataDstSize = WarpBlendParameters.Dest.Texture->GetSizeXY();
267 Объявляет — float U = WarpBlendParameters.Src.Rect.Min.X / (float)WarpDataSrcSize.X;
268 Объявляет — float V = WarpBlendParameters.Src.Rect.Min.Y / (float)WarpDataSrcSize.Y;
269 Объявляет — float USize = WarpBlendParameters.Src.Rect.Width() / (float)WarpDataSrcSize.X;
270 Объявляет — float VSize = WarpBlendParameters.Src.Rect.Height() / (float)WarpDataSrcSize.Y;
272 Записывает в RenderPassData.VSParameters.DrawRectanglePosScaleBias значение FVector4f(1, 1, 0, 0)
273 Записывает в RenderPassData.VSParameters.DrawRectangleInvTargetSizeAndTextureSize значение FVector4f(1, 1, 1, 1)
274 Записывает в RenderPassData.VSParameters.DrawRectangleUVScaleBias значение FVector4f(USize, VSize, U, V)
275 Возвращает true
```

<a id="sym-811358"></a>

## FMpcdiPassRenderer::GetWarpMapParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 278 · function

```
bool FMpcdiPassRenderer::GetWarpMapParameters(FMpcdiRenderPassData & RenderPassData)
```

AST · строки 278–320

```
280 Записывает в RenderPassData.PSParameters.ViewportTextureProjectionMatrix значение FMatrix44f(LocalUVMatrix * GetStereoMatrix())
282 Если (WarpBlendParameters.WarpInterface.IsValid())
284   Если (WarpBlendParameters.bRenderAlphaChannel)
286     Вызывает RenderPassData.PSPermutationVector.Set<MpcdiShaderPermutation::FMpcdiShaderViewportInputAlpha>(true)
289   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpGeometryType())
291     Ветка EDisplayClusterWarpGeometryType::WarpMesh
292     Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
295       Вызывает RenderPassData.PSPermutationVector.Set<MpcdiShaderPermutation::FMpcdiShaderMeshWarp>(true)
296       Вызывает RenderPassData.VSPermutationVector.Set<MpcdiShaderPermutation::FMpcdiShaderMeshWarp>(true)
298       Записывает в RenderPassData.VSParameters.MeshToStageProjectionMatrix значение FMatrix44f(WarpBlendParameters.Context.MeshToStageMatrix)
299       Выходит из ближайшего цикла или switch — break;
302     Ветка EDisplayClusterWarpGeometryType::WarpMap
304       Объявляет — FRHITexture* WarpMap = WarpBlendParameters.WarpInterface->GetTexture(EDisplayClusterWarpBlendTextureType::WarpMap);
305       Если (WarpMap == nullptr)
307         Возвращает false
310       Записывает в RenderPassData.PSParameters.WarpMapTexture значение WarpMap
311       Записывает в RenderPassData.PSParameters.WarpMapSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
312       Выходит из ближайшего цикла или switch — break;
316   Возвращает true
319 Возвращает false
```

<a id="sym-811359"></a>

## FMpcdiPassRenderer::GetWarpBlendParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 322 · function

```
bool FMpcdiPassRenderer::GetWarpBlendParameters(FMpcdiRenderPassData & RenderPassData)
```

AST · строки 322–356

```
324 Если (WarpBlendParameters.WarpInterface.IsValid())
326   Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> AlphaMap = WarpBlendParameters.WarpInterface->GetTextureInterface(EDisplayClusterWarpBlendTextureType::AlphaMap);
327   Если (FRHITexture* AlphaMapTexture = AlphaMap.IsValid() ? AlphaMap->GetRHITexture() : nullptr)
329     Записывает в RenderPassData.PSParameters.AlphaMapTexture значение AlphaMapTexture
330     Записывает в RenderPassData.PSParameters.AlphaMapSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
331     Записывает в RenderPassData.PSParameters.AlphaMapComponentDepth значение AlphaMap->GetComponentDepth()
332     Записывает в RenderPassData.PSParameters.AlphaMapGammaEmbedded значение WarpBlendParameters.WarpInterface->GetAlphaMapEmbeddedGamma()
334     Вызывает RenderPassData.PSPermutationVector.Set<MpcdiShaderPermutation::FMpcdiShaderAlphaMapBlending>(true)
337   Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> BetaMap = WarpBlendParameters.WarpInterface->GetTextureInterface(EDisplayClusterWarpBlendTextureType::BetaMap);
338   Если (FRHITexture* BetaMapTexture = BetaMap.IsValid() ? BetaMap->GetRHITexture() : nullptr)
340     Записывает в RenderPassData.PSParameters.BetaMapTexture значение BetaMapTexture
341     Записывает в RenderPassData.PSParameters.BetaMapSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
342     Записывает в RenderPassData.PSParameters.BetaMapComponentDepth значение BetaMap->GetComponentDepth()
347     Записывает в RenderPassData.PSParameters.AlphaMapGammaEmbedded значение WarpBlendParameters.WarpInterface->GetAlphaMapEmbeddedGamma()
349     Вызывает RenderPassData.PSPermutationVector.Set<MpcdiShaderPermutation::FMpcdiShaderBetaMapBlending>(true)
352   Возвращает true
355 Возвращает false
```

<a id="sym-811360"></a>

## FMpcdiPassRenderer::InitRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 358 · function

```
void FMpcdiPassRenderer::InitRenderPass(FMpcdiRenderPassData & RenderPassData)
```

AST · строки 358–373

```
361 Вызывает GetViewportParameters(RenderPassData)
364 Если (WarpBlendParameters.WarpInterface.IsValid())
366   Вызывает GetWarpMapParameters(RenderPassData)
368   Если (!bIsBlendDisabled)
370     Вызывает GetWarpBlendParameters(RenderPassData)
```

<a id="sym-811361"></a>

## FMpcdiPassRenderer::ImplBeginRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 376 · function

```
bool FMpcdiPassRenderer::ImplBeginRenderPass(FRHICommandListImmediate & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit) const
```

AST · строки 376–402

```
378 Если (WarpBlendParameters.WarpInterface.IsValid())
380   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpGeometryType())
382     Ветка EDisplayClusterWarpGeometryType::WarpMap
383       Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
384       Возвращает true
386     Ветка EDisplayClusterWarpGeometryType::WarpMesh
387     Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
389       Объявляет — const IDisplayClusterRender_MeshComponentProxy* WarpMeshProxy = WarpBlendParameters.WarpInterface->GetWarpMeshProxy_RenderThread();
390       Если (WarpMeshProxy != nullptr)
392         Возвращает WarpMeshProxy->BeginRender_RenderThread(RHICmdList, GraphicsPSOInit)
394       Выходит из ближайшего цикла или switch — break;
396     Ветка default
397       Выходит из ближайшего цикла или switch — break;
401 Возвращает false
```

<a id="sym-811362"></a>

## FMpcdiPassRenderer::ImplFinishRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 404 · function

```
bool FMpcdiPassRenderer::ImplFinishRenderPass(FRHICommandListImmediate & RHICmdList) const
```

AST · строки 404–431

```
406 Если (WarpBlendParameters.WarpInterface.IsValid())
408   Выбор ветви — switch (WarpBlendParameters.WarpInterface->GetWarpGeometryType())
410     Ветка EDisplayClusterWarpGeometryType::WarpMap
412       Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
413       Возвращает true
415     Ветка EDisplayClusterWarpGeometryType::WarpMesh
416     Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
418       Объявляет — const IDisplayClusterRender_MeshComponentProxy* WarpMeshProxy = WarpBlendParameters.WarpInterface->GetWarpMeshProxy_RenderThread();
419       Если (WarpMeshProxy != nullptr)
421         Возвращает WarpMeshProxy->FinishRender_RenderThread(RHICmdList)
423       Выходит из ближайшего цикла или switch — break;
425     Ветка default
426       Выходит из ближайшего цикла или switch — break;
430 Возвращает false
```

<a id="sym-811363"></a>

## FMpcdiPassRenderer::RenderPassthrough

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 433 · function

```
bool FMpcdiPassRenderer::RenderPassthrough(FRHICommandListImmediate & RHICmdList,FMpcdiRenderPassData & RenderPassData)
```

AST · строки 433–478

```
435 Если (WarpBlendParameters.WarpInterface.IsValid() == false)
437   Возвращает false
441 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
442 Объявляет — TShaderMapRef<FMpcdiWarpVS> VertexShader(ShaderMap, RenderPassData.VSPermutationVector);
443 Объявляет — TShaderMapRef<FMpcdiPassthroughPS> PixelShader(ShaderMap);
444 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
447   Возвращает false
450 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
452 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
454 Если (ImplBeginRenderPass(RHICmdList, GraphicsPSOInit))
458   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
459   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
461   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
462   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
464   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
465   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <>::GetRHI()
466   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
469   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), RenderPassData.VSParameters)
470   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), RenderPassData.PSParameters)
472   Вызывает ImplFinishRenderPass(RHICmdList)
474   Возвращает true
477 Возвращает false
```

<a id="sym-811364"></a>

## FMpcdiPassRenderer::RenderCurentPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 480 · function

```
bool FMpcdiPassRenderer::RenderCurentPass(FRHICommandListImmediate & RHICmdList,FMpcdiRenderPassData & RenderPassData)
```

AST · строки 480–528

```
482 Если (WarpBlendParameters.WarpInterface.IsValid() == false)
484   Возвращает false
488 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
489 Объявляет — TShaderMapRef<FMpcdiWarpVS> VertexShader(ShaderMap, RenderPassData.VSPermutationVector);
490 Объявляет — TShaderMapRef<FMpcdiWarpPS> PixelShader(ShaderMap, RenderPassData.PSPermutationVector);
491 Если (!VertexShader.IsValid() || !PixelShader.IsValid())
494   Возвращает false
497 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
499 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
501 Если (ImplBeginRenderPass(RHICmdList, GraphicsPSOInit))
505   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
506   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
508   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
509   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
511   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
514   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState <>::GetRHI()
516   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
519   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), RenderPassData.VSParameters)
520   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), RenderPassData.PSParameters)
522   Вызывает ImplFinishRenderPass(RHICmdList)
524   Возвращает true
527 Возвращает false
```

<a id="sym-811365"></a>

## FMpcdiPassRenderer::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 530 · function

```
bool FMpcdiPassRenderer::Initialize()
```

AST · строки 530–563

```
532 Если (WarpBlendParameters.WarpInterface.IsValid() == false)
534   Возвращает false
538 Записывает в PixelShaderType значение GetPixelShaderType()
539 Если (EMpcdiShaderType::Invalid == PixelShaderType)
541   Возвращает false
544 Записывает в bIsBlendDisabled значение WarpBlendParameters.WarpInterface->GetTexture(EDisplayClusterWarpBlendTextureType::AlphaMap) == nullptr
546 Объявляет — const EVarMPCDIShaderType ShaderType = (EVarMPCDIShaderType)CVarMPCDIShaderType.GetValueOnAnyThread();
548 Выбор ветви — switch (ShaderType)
550   Ветка EVarMPCDIShaderType::DisableBlend
551     Записывает в bIsBlendDisabled значение true
552     Выходит из ближайшего цикла или switch — break;
554   Ветка EVarMPCDIShaderType::Passthrough
555     Записывает в PixelShaderType значение EMpcdiShaderType::Passthrough
556     Выходит из ближайшего цикла или switch — break;
558   Ветка EVarMPCDIShaderType::Disable
559     Возвращает false
560 Операция — ;
562 Возвращает true
```

<a id="sym-811366"></a>

## FMpcdiPassRenderer::Render

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 565 · function

```
bool FMpcdiPassRenderer::Render(FRHICommandListImmediate & RHICmdList)
```

AST · строки 565–599

```
568 Объявляет — FIntRect MPCDIViewportRect = GetViewportRect();
569 Вызывает RHICmdList.SetViewport(MPCDIViewportRect.Min.X, MPCDIViewportRect.Min.Y, 0.0f, MPCDIViewportRect.Max.X, MPCDIViewportRect.Max.Y, 1.0f)
572 Выбор ветви — switch (PixelShaderType)
574   Ветка EMpcdiShaderType::Passthrough
576     Записывает в LocalUVMatrix значение FMatrix::Identity
577     Объявляет — FMpcdiRenderPassData RenderPassData;
578     Вызывает InitRenderPass(RenderPassData)
579     Вызывает RenderPassthrough(RHICmdList, RenderPassData)
581     Выходит из ближайшего цикла или switch — break;
584   Ветка EMpcdiShaderType::WarpAndBlend
586     Записывает в LocalUVMatrix значение WarpBlendParameters.Context.UVMatrix * WarpBlendParameters.Context.TextureMatrix * WarpBlendParameters.Context.RegionMatrix
587     Объявляет — FMpcdiRenderPassData RenderPassData;
588     Вызывает InitRenderPass(RenderPassData)
589     Вызывает RenderCurentPass(RHICmdList, RenderPassData)
591     Выходит из ближайшего цикла или switch — break;
594   Ветка default
595     Возвращает false
598 Возвращает true
```

<a id="sym-811367"></a>

## FDisplayClusterShadersWarpblend_MPCDI::RenderWarpBlend_MPCDI

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.cpp, строка 604 · function

```
bool FDisplayClusterShadersWarpblend_MPCDI::RenderWarpBlend_MPCDI(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters)
```

AST · строки 604–630

```
606 Вызывает check(IsInRenderingThread())
608 Объявляет — FMpcdiPassRenderer MpcdiPassRenderer(InWarpBlendParameters);
610 Если (!MpcdiPassRenderer.Initialize())
612   Возвращает false
615 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, nDisplay_Mpcdi_WarpBlend, "nDisplay_Mpcdi_WarpBlend")
618 Объявляет — bool bIsRenderSuccess = false;
619 Объявляет — FRHIRenderPassInfo RPInfo(InWarpBlendParameters.Dest.Texture, ERenderTargetActions::Load_Store);
620 Вызывает RHICmdList.Transition(FRHITransitionInfo(InWarpBlendParameters.Dest.Texture, ERHIAccess::Unknown, ERHIAccess::RTV))
622 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("nDisplay_MpcdiWarpBlend"))
624 Записывает в bIsRenderSuccess значение MpcdiPassRenderer.Render(RHICmdList)
626 Вызывает RHICmdList.EndRenderPass()
627 Вызывает RHICmdList.Transition(FRHITransitionInfo(InWarpBlendParameters.Dest.Texture, ERHIAccess::Unknown, ERHIAccess::SRVMask))
629 Возвращает bIsRenderSuccess
```

<a id="sym-811368"></a>

## FDisplayClusterShadersWarpblend_MPCDI::RenderWarpBlend_MPCDI

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Private/Shaders/DisplayClusterShadersWarpblend_MPCDI.h, строка 14 · prototype

```
bool FDisplayClusterShadersWarpblend_MPCDI::RenderWarpBlend_MPCDI(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811367)

<a id="sym-811369"></a>

## FMPCDIGeometryExportData::PostAddFace

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Blueprints/MPCDIGeometryData.h, строка 44 · prototype

```
void FMPCDIGeometryExportData::PostAddFace(int32 f0,int32 f1,int32 f2)
```

Реализация для этой записи пока не установлена.

<a id="sym-811370"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 73 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterShaderTextureUtilsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-811371"></a>

## FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 96 · prototype

```
FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811372"></a>

## FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 98 · function

```
FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport(FRHITexture * InTextureRHI,const TCHAR * InDebugName=nullptr)
```

AST · строки 98–99

```
99 Инициализирует — : TextureRHI(InTextureRHI), TextureRDG(nullptr), DebugName(InDebugName)
99 Пустое тело функции.
```

<a id="sym-811373"></a>

## FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 101 · function

```
FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport(FRDGTextureRef InTextureRDG)
```

AST · строки 101–102

```
102 Инициализирует — : TextureRHI(nullptr), TextureRDG(InTextureRDG)
102 Пустое тело функции.
```

<a id="sym-811374"></a>

## FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 104 · function

```
FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport(FRHITexture * InTextureRHI,const FIntRect & InTextureRect,const TCHAR * InDebugName=nullptr)
```

AST · строки 104–105

```
105 Инициализирует — : TextureRHI(InTextureRHI), TextureRDG(nullptr), Rect(InTextureRect), DebugName(InDebugName)
105 Пустое тело функции.
```

<a id="sym-811375"></a>

## FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 107 · function

```
FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport(FRDGTextureRef InTextureRDG,const FIntRect & InTextureRect)
```

AST · строки 107–108

```
108 Инициализирует — : TextureRHI(nullptr), TextureRDG(InTextureRDG), Rect(InTextureRect)
108 Пустое тело функции.
```

<a id="sym-811376"></a>

## FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 110 · function

```
FDisplayClusterShadersTextureViewport::FDisplayClusterShadersTextureViewport(const FScreenPassTexture & InScreenPass)
```

AST · строки 110–111

```
111 Инициализирует — : TextureRHI(nullptr), TextureRDG(InScreenPass.Texture), Rect(InScreenPass.ViewRect)
111 Пустое тело функции.
```

<a id="sym-811377"></a>

## FDisplayClusterShadersTextureViewport::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 114 · function

```
bool FDisplayClusterShadersTextureViewport::IsValid() const
```

AST · строки 114–117

```
116 Возвращает (TextureRHI || TextureRDG) && !Rect.IsEmpty()
```

<a id="sym-811378"></a>

## FDisplayClusterShadersTextureViewport::ToScreenPassTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 120 · function

```
FScreenPassTexture FDisplayClusterShadersTextureViewport::ToScreenPassTexture() const
```

Возвращает результат FScreenPassTexture с аргументами TextureRDG, Rect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FScreenPassTexture(TextureRDG, Rect)
```

<a id="sym-811379"></a>

## FDisplayClusterShadersTextureViewport::ToScreenPassTextureViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 126 · function

```
FScreenPassTextureViewport FDisplayClusterShadersTextureViewport::ToScreenPassTextureViewport() const
```

Возвращает результат FScreenPassTextureViewport с аргументами TextureRDG, Rect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FScreenPassTextureViewport(TextureRDG, Rect)
```

<a id="sym-811380"></a>

## FDisplayClusterShadersTextureParameters::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 154 · function

```
bool FDisplayClusterShadersTextureParameters::IsValid() const
```

AST · строки 154–167

```
157 Перебор — for (const TPair<uint32, FDisplayClusterShadersTextureViewport>& TextureIt : TextureViewports)
159   Если (!TextureIt.Value.IsValid())
161     Возвращает false
166 Возвращает !TextureViewports.IsEmpty()
```

<a id="sym-811381"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 182 · prototype

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811382"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 184 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const FDisplayClusterShadersTextureUtilsSettings & InSettigns,const EDisplayClusterShaderTextureUtilsFlags InFlags,const uint32 InDestSliceIndex=0)
```

AST · строки 184–192

```
188 Инициализирует — : FDisplayClusterShadersTextureUtilsSettings(InSettigns)
190 Записывает в Flags значение InFlags
191 Записывает в DestSliceIndex значение InDestSliceIndex
```

<a id="sym-811383"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 194 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const EColorWriteMask InColorMask)
```

AST · строки 194–195

```
195 Инициализирует — : ColorMask(InColorMask)
195 Пустое тело функции.
```

<a id="sym-811384"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 197 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const FDisplayClusterShadersTextureUtilsSettings & InSettigns,const EColorWriteMask InColorMask)
```

AST · строки 197–203

```
200 Инициализирует — : FDisplayClusterShadersTextureUtilsSettings(InSettigns)
202 Записывает в ColorMask значение InColorMask
```

<a id="sym-811385"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 205 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const EDisplayClusterShaderTextureUtilsOverrideAlpha InOverrideAlpha)
```

AST · строки 205–206

```
206 Инициализирует — : OverrideAlpha(InOverrideAlpha)
206 Пустое тело функции.
```

<a id="sym-811386"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 208 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const EColorWriteMask InColorMask,const EDisplayClusterShaderTextureUtilsFlags InFlags,const uint32 InDestSliceIndex=0)
```

AST · строки 208–212

```
212 Инициализирует — : ColorMask(InColorMask), Flags(InFlags), DestSliceIndex(InDestSliceIndex)
212 Пустое тело функции.
```

<a id="sym-811387"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 214 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const EDisplayClusterShaderTextureUtilsFlags InFlags,const FIntMarginSet & InSideMargins)
```

AST · строки 214–217

```
217 Инициализирует — : Flags(InFlags), SideMargins(InSideMargins)
217 Пустое тело функции.
```

<a id="sym-811388"></a>

## FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 219 · function

```
FDisplayClusterShadersTextureUtilsSettings::FDisplayClusterShadersTextureUtilsSettings(const EDisplayClusterShaderTextureUtilsFlags InFlags,const uint32 InDestSliceIndex=0)
```

AST · строки 219–223

```
222 Инициализирует — : Flags(InFlags), DestSliceIndex(InDestSliceIndex)
222 Пустое тело функции.
```

<a id="sym-811389"></a>

## FDisplayClusterShadersTextureUtilsSettings::HasAnyFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 225 · function

```
bool FDisplayClusterShadersTextureUtilsSettings::HasAnyFlags(const EDisplayClusterShaderTextureUtilsFlags InFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает EnumHasAnyFlags(Flags, InFlags)
```

<a id="sym-811390"></a>

## FDisplayClusterShadersTextureUtilsSettings::AddFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 230 · function

```
void FDisplayClusterShadersTextureUtilsSettings::AddFlags(const EDisplayClusterShaderTextureUtilsFlags InFlags)
```

Возвращает результат EnumAddFlags с аргументами Flags, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает EnumAddFlags(Flags, InFlags)
```

<a id="sym-811391"></a>

## FDisplayClusterShadersTextureViewportContext::FDisplayClusterShadersTextureViewportContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 256 · prototype

```
FDisplayClusterShadersTextureViewportContext::FDisplayClusterShadersTextureViewportContext()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811392"></a>

## FDisplayClusterShadersTextureViewportContext::FDisplayClusterShadersTextureViewportContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 258 · function

```
FDisplayClusterShadersTextureViewportContext::FDisplayClusterShadersTextureViewportContext(const FDisplayClusterShadersTextureViewport & InTextureViewport,const uint32 InContextNum=0)
```

AST · строки 258–261

```
261 Инициализирует — : FDisplayClusterShadersTextureViewport(InTextureViewport), ContextNum(InContextNum)
261 Пустое тело функции.
```

<a id="sym-811393"></a>

## FDisplayClusterShadersTextureViewportContext::FDisplayClusterShadersTextureViewportContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/Containers/DisplayClusterShaderContainers_TextureUtils.h, строка 263 · function

```
FDisplayClusterShadersTextureViewportContext::FDisplayClusterShadersTextureViewportContext(const FDisplayClusterShadersTextureViewport & InTextureViewport,const FDisplayClusterColorEncoding & InColorEncoding,const uint32 InContextNum=0)
```

AST · строки 263–267

```
267 Инициализирует — : FDisplayClusterShadersTextureViewport(InTextureViewport), ContextNum(InContextNum), ColorEncoding(InColorEncoding)
267 Пустое тело функции.
```

<a id="sym-811394"></a>

## IDisplayClusterShaders::~IDisplayClusterShaders

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 36 · prototype

```
IDisplayClusterShaders::~IDisplayClusterShaders()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811395"></a>

## IDisplayClusterShaders::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 45 · function

```
IDisplayClusterShaders & IDisplayClusterShaders::Get()
```

Границы Ctags · строки 45–48

```
47 Возвращает FModuleManager::LoadModuleChecked<IDisplayClusterShaders>(IDisplayClusterShaders::ModuleName)
```

<a id="sym-811396"></a>

## IDisplayClusterShaders::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 55 · function

```
bool IDisplayClusterShaders::IsAvailable()
```

AST · строки 55–58

```
57 Возвращает FModuleManager::Get().IsModuleLoaded(IDisplayClusterShaders::ModuleName)
```

<a id="sym-811397"></a>

## IDisplayClusterShaders::RenderWarpBlend_MPCDI

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 69 · prototype

```
bool IDisplayClusterShaders::RenderWarpBlend_MPCDI(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811398"></a>

## IDisplayClusterShaders::RenderWarpBlend_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 80 · prototype

```
bool IDisplayClusterShaders::RenderWarpBlend_ICVFX(FRHICommandListImmediate & RHICmdList,const FDisplayClusterShaderParameters_WarpBlend & InWarpBlendParameters,const FDisplayClusterShaderParameters_ICVFX & InICVFXParameters) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811399"></a>

## IDisplayClusterShaders::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 93 · prototype

```
bool IDisplayClusterShaders::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,float ProjectionPlaneSize,bool bRenderFinalColor) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811400"></a>

## IDisplayClusterShaders::RenderPreprocess_UVLightCards

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 105 · prototype

```
bool IDisplayClusterShaders::RenderPreprocess_UVLightCards(FRHICommandListImmediate & RHICmdList,FSceneInterface * InScene,FRenderTarget * InRenderTarget,const FDisplayClusterShaderParameters_UVLightCards & InParameters) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811401"></a>

## IDisplayClusterShaders::RenderPostprocess_OutputRemap

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 117 · prototype

```
bool IDisplayClusterShaders::RenderPostprocess_OutputRemap(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const IDisplayClusterRender_MeshComponentProxy & MeshProxy) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811402"></a>

## IDisplayClusterShaders::RenderPostprocess_Blur

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 129 · prototype

```
bool IDisplayClusterShaders::RenderPostprocess_Blur(FRHICommandListImmediate & RHICmdList,FRHITexture * InSourceTexture,FRHITexture * InRenderTargetableDestTexture,const FDisplayClusterShaderParameters_PostprocessBlur & InSettings) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811403"></a>

## IDisplayClusterShaders::GenerateMips

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 140 · prototype

```
bool IDisplayClusterShaders::GenerateMips(FRHICommandListImmediate & RHICmdList,FRHITexture * InOutMipsTexture,const FDisplayClusterShaderParameters_GenerateMips & InSettings) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811404"></a>

## IDisplayClusterShaders::AddLinearToPQPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 148 · prototype

```
void IDisplayClusterShaders::AddLinearToPQPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811405"></a>

## IDisplayClusterShaders::AddPQToLinearPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 156 · prototype

```
void IDisplayClusterShaders::AddPQToLinearPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_MediaPQ & Parameters) const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811406"></a>

## IDisplayClusterShaders::AddDrawOverlayPass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 164 · prototype

```
void IDisplayClusterShaders::AddDrawOverlayPass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_Overlay & Parameters) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811407"></a>

## IDisplayClusterShaders::AddTransformTexturePass

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 172 · prototype

```
void IDisplayClusterShaders::AddTransformTexturePass(FRDGBuilder & GraphBuilder,const FDisplayClusterShaderParameters_TransformTexture & Parameters) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811408"></a>

## IDisplayClusterShaders::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 179 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShaders::CreateTextureUtils_RenderThread(FRHICommandListImmediate & RHICmdList) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811409"></a>

## IDisplayClusterShaders::CreateTextureUtils_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShaders.h, строка 185 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShaders::CreateTextureUtils_RenderThread(FRDGBuilder & GraphBuilder) const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811410"></a>

## IDisplayClusterShadersTextureUtils::~IDisplayClusterShadersTextureUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 21 · prototype

```
IDisplayClusterShadersTextureUtils::~IDisplayClusterShadersTextureUtils()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811411"></a>

## IDisplayClusterShadersTextureUtils::SetInput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 31 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::SetInput(const FDisplayClusterShadersTextureViewport & InTextureViewport,const int32 InContextNum=INDEX_NONE)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811412"></a>

## IDisplayClusterShadersTextureUtils::SetOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 41 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::SetOutput(const FDisplayClusterShadersTextureViewport & InTextureViewport,const int32 InContextNum=INDEX_NONE)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811413"></a>

## IDisplayClusterShadersTextureUtils::SetInput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 51 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::SetInput(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType,const int32 InContextNum=INDEX_NONE)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811414"></a>

## IDisplayClusterShadersTextureUtils::SetOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 64 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::SetOutput(const IDisplayClusterViewportProxy * InViewportProxy,const EDisplayClusterViewportResourceType InResourceType,const int32 InContextNum=INDEX_NONE)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811415"></a>

## IDisplayClusterShadersTextureUtils::SetInputEncoding

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 75 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::SetInputEncoding(const FDisplayClusterColorEncoding & InColorEncoding)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811416"></a>

## IDisplayClusterShadersTextureUtils::SetOutputEncoding

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 83 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::SetOutputEncoding(const FDisplayClusterColorEncoding & InColorEncoding)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811417"></a>

## IDisplayClusterShadersTextureUtils::GetInputTextureParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 87 · prototype

```
const FDisplayClusterShadersTextureParameters & IDisplayClusterShadersTextureUtils::GetInputTextureParameters() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811418"></a>

## IDisplayClusterShadersTextureUtils::GetOutputTextureParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 90 · prototype

```
const FDisplayClusterShadersTextureParameters & IDisplayClusterShadersTextureUtils::GetOutputTextureParameters() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811419"></a>

## IDisplayClusterShadersTextureUtils::Resolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 97 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::Resolve()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811420"></a>

## IDisplayClusterShadersTextureUtils::Resolve

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 107 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::Resolve(const FDisplayClusterShadersTextureUtilsSettings & InSettings)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811421"></a>

## IDisplayClusterShadersTextureUtils::ResolveTextureContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 117 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::ResolveTextureContext(const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811422"></a>

## IDisplayClusterShadersTextureUtils::ResolveTextureContext

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 130 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::ResolveTextureContext(const FDisplayClusterShadersTextureUtilsSettings & InSettings,const FDisplayClusterShadersTextureViewportContext & Input,const FDisplayClusterShadersTextureViewportContext & Output)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811423"></a>

## IDisplayClusterShadersTextureUtils::ForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 145 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::ForEachContextByPredicate(TFunctionDisplayClusterShaders_TextureContextIterator && TextureContextIteratorFunc)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811424"></a>

## IDisplayClusterShadersTextureUtils::ForEachContextByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 158 · prototype

```
TSharedRef<IDisplayClusterShadersTextureUtils> IDisplayClusterShadersTextureUtils::ForEachContextByPredicate(const FDisplayClusterShadersTextureUtilsSettings & InSettings,TFunctionDisplayClusterShaders_TextureContextIterator && TextureContextIteratorFunc)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811425"></a>

## IDisplayClusterShadersTextureUtils::GetOrCreateRDGBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/IDisplayClusterShadersTextureUtils.h, строка 166 · prototype

```
FRDGBuilder & IDisplayClusterShadersTextureUtils::GetOrCreateRDGBuilder()
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811426"></a>

## FDisplayClusterShaderParameters_GenerateMips::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_GenerateMips.h, строка 26 · function

```
void FDisplayClusterShaderParameters_GenerateMips::Reset()
```

Выполняет присваивание bAutoGenerateMips из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в bAutoGenerateMips значение false
```

<a id="sym-811427"></a>

## FDisplayClusterShaderParameters_GenerateMips::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_GenerateMips.h, строка 31 · function

```
bool FDisplayClusterShaderParameters_GenerateMips::IsEnabled() const
```

AST · строки 31–34

```
33 Возвращает bAutoGenerateMips && (MaxNumMipsLimit < 0 || MaxNumMipsLimit > 1)
```

<a id="sym-811428"></a>

## FDisplayClusterShaderParameters_GenerateMips::GetRequiredNumMips

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_GenerateMips.h, строка 36 · function

```
int32 FDisplayClusterShaderParameters_GenerateMips::GetRequiredNumMips(const FIntPoint & InDim) const
```

AST · строки 36–55

```
38 Объявляет — int32 CurrentNumMips = 0;
40 Если (IsEnabled())
43   Записывает в CurrentNumMips значение FGenericPlatformMath::FloorToInt( FGenericPlatformMath::Log2(float(FGenericPlatformMath::Min(InDim.X, InDim.Y))) )
47   Объявляет — const int32 MipsLimit = MaxNumMipsLimit;
48   Если (MipsLimit >= 0)
50     Записывает в CurrentNumMips значение FMath::Min(CurrentNumMips, MipsLimit)
54 Возвращает CurrentNumMips
```

<a id="sym-811429"></a>

## FDisplayClusterShaderParametersICVFX_ViewportResource::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 27 · function

```
bool FDisplayClusterShaderParametersICVFX_ViewportResource::IsValid() const
```

AST · строки 27–30

```
29 Возвращает Texture != nullptr && Texture->IsValid()
```

<a id="sym-811430"></a>

## FDisplayClusterShaderParametersICVFX_ViewportResource::IsDefined

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 32 · function

```
bool FDisplayClusterShaderParametersICVFX_ViewportResource::IsDefined() const
```

AST · строки 32–35

```
34 Возвращает ViewportId.IsEmpty() == false
```

<a id="sym-811431"></a>

## FDisplayClusterShaderParametersICVFX_ViewportResource::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 37 · function

```
void FDisplayClusterShaderParametersICVFX_ViewportResource::Reset()
```

AST · строки 37–41

```
39 Вызывает ViewportId.Empty()
40 Записывает в Texture значение nullptr
```

<a id="sym-811432"></a>

## FDisplayClusterShaderParameters_ICVFX::FDisplayClusterShaderParameters_ICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 57 · function

```
FDisplayClusterShaderParameters_ICVFX::FDisplayClusterShaderParameters_ICVFX()
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-811433"></a>

## FDisplayClusterShaderParameters_ICVFX::IsLightCardOverUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 61 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsLightCardOverUsed() const
```

Возвращает результат LightCardOver.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LightCardOver.IsValid()
```

<a id="sym-811434"></a>

## FDisplayClusterShaderParameters_ICVFX::IsLightCardUnderUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 66 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsLightCardUnderUsed() const
```

Возвращает результат LightCardUnder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LightCardUnder.IsValid()
```

<a id="sym-811435"></a>

## FDisplayClusterShaderParameters_ICVFX::IsUVLightCardOverUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 71 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsUVLightCardOverUsed() const
```

Возвращает результат UVLightCardOver.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает UVLightCardOver.IsValid()
```

<a id="sym-811436"></a>

## FDisplayClusterShaderParameters_ICVFX::IsUVLightCardUnderUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 76 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsUVLightCardUnderUsed() const
```

Возвращает результат UVLightCardUnder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает UVLightCardUnder.IsValid()
```

<a id="sym-811437"></a>

## FDisplayClusterShaderParameters_ICVFX::IsCameraUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 81 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsCameraUsed(int32 CameraIndex) const
```

AST · строки 81–84

```
83 Возвращает Cameras.IsValidIndex(CameraIndex) && Cameras[CameraIndex].IsUsed()
```

<a id="sym-811438"></a>

## FDisplayClusterShaderParameters_ICVFX::IsAnyCameraUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 86 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsAnyCameraUsed() const
```

AST · строки 86–89

```
88 Возвращает !Cameras.IsEmpty()
```

<a id="sym-811439"></a>

## FDisplayClusterShaderParameters_ICVFX::IsMultiCamerasUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 91 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsMultiCamerasUsed() const
```

AST · строки 91–94

```
93 Возвращает Cameras.Num() > 1
```

<a id="sym-811440"></a>

## FDisplayClusterShaderParameters_ICVFX::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 96 · function

```
bool FDisplayClusterShaderParameters_ICVFX::IsValid() const
```

AST · строки 96–104

```
98 Если (LightCardOver.IsValid() || UVLightCardOver.IsValid() || LightCardUnder.IsValid() || UVLightCardUnder.IsValid())
100   Возвращает true
103 Возвращает IsAnyCameraUsed()
```

<a id="sym-811441"></a>

## FDisplayClusterShaderParameters_ICVFX::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 107 · function

```
void FDisplayClusterShaderParameters_ICVFX::Reset()
```

AST · строки 107–119

```
109 Вызывает Cameras.Empty()
111 Вызывает LightCardUnder.Reset()
112 Вызывает LightCardOver.Reset()
113 Вызывает UVLightCardUnder.Reset()
114 Вызывает UVLightCardOver.Reset()
115 Вызывает EnforcedCameraOrder.Reset()
117 Записывает в OverrideUVLightCardRenderMode значение EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None
118 Записывает в LightCardGamma значение 2.2f
```

<a id="sym-811442"></a>

## FDisplayClusterShaderParameters_ICVFX::SetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 122 · function

```
void FDisplayClusterShaderParameters_ICVFX::SetParameters(const FDisplayClusterShaderParameters_ICVFX & InParameters)
```

AST · строки 122–140

```
124 Вызывает Reset()
126 Записывает в Cameras значение InParameters.Cameras
128 Записывает в CameraOverlappingRenderMode значение InParameters.CameraOverlappingRenderMode
130 Записывает в LightCardUnder значение InParameters.LightCardUnder
131 Записывает в LightCardOver значение InParameters.LightCardOver
133 Записывает в UVLightCardUnder значение InParameters.UVLightCardUnder
134 Записывает в UVLightCardOver значение InParameters.UVLightCardOver
135 Записывает в OverrideUVLightCardRenderMode значение InParameters.OverrideUVLightCardRenderMode
137 Записывает в LightCardGamma значение InParameters.LightCardGamma
139 Записывает в EnforcedCameraOrder значение InParameters.EnforcedCameraOrder
```

<a id="sym-811443"></a>

## FDisplayClusterShaderParameters_ICVFX::SortCamerasRenderOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 142 · function

```
void FDisplayClusterShaderParameters_ICVFX::SortCamerasRenderOrder(const bool bReverseOrder=false)
```

AST · строки 142–203

```
145 Объявляет — auto DefaultCameraSort = [](const FCameraSettings& It1, const FCameraSettings& It2) { if (It1.RenderOrder == It2.RenderOrder) { return It1.Resource.ViewportId.Compare(It2.Resource.ViewportId, ESearchCase::IgnoreCase) < 0; } return It1.RenderOrder < It2.RenderOrder; };
155 Если (!EnforcedCameraOrder.IsEmpty())
157   Объявляет — TArray<FCameraSettings> EnforcedCameras;
158   Объявляет — TArray<FCameraSettings> RemainingCameras;
161   Перебор — for (const FCameraSettings& CameraIt : Cameras)
163     Объявляет — const int32 EnforcedIndex = EnforcedCameraOrder.IndexOfByKey(CameraIt.Resource.ViewportId);
164     Если (EnforcedIndex != INDEX_NONE)
166       Вызывает EnforcedCameras.Add(CameraIt)
168     Иначе
170       Вызывает RemainingCameras.Add(CameraIt)
175   Вызывает RemainingCameras.Sort(DefaultCameraSort)
180   Вызывает EnforcedCameras.Sort([this](const FCameraSettings& It1, const FCameraSettings& It2) { const int32 Index1 = EnforcedCameraOrder.IndexOfByKey(It1.Resource.ViewportId); const int32 Index2 = EnforcedCameraOrder.IndexOfByKey(It2.Resource.ViewportId); return Index1 > Index2; // Reverse: lower index renders later (on top) })
189   Записывает в Cameras значение RemainingCameras
190   Вызывает Cameras.Append(EnforcedCameras)
192 Иначе
195   Вызывает Cameras.Sort(DefaultCameraSort)
199 Если (bReverseOrder)
201   Вызывает Algo::Reverse(Cameras)
```

<a id="sym-811444"></a>

## FDisplayClusterShaderParameters_ICVFX::SortCamerasRenderOrder::__anondd3ff44d0102

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 146 · function

```
FDisplayClusterShaderParameters_ICVFX::SortCamerasRenderOrder::__anondd3ff44d0102(const FCameraSettings& It1, const FCameraSettings& It2)
```

Лямбда AST · строки 146–152

```
145 Захват лямбды — []
147 Если (It1.RenderOrder == It2.RenderOrder)
149   Возвращает It1.Resource.ViewportId.Compare(It2.Resource.ViewportId, ESearchCase::IgnoreCase) < 0
151 Возвращает It1.RenderOrder < It2.RenderOrder
```

<a id="sym-811445"></a>

## FDisplayClusterShaderParameters_ICVFX::SortCamerasRenderOrder::__anondd3ff44d0202

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 181 · function

```
FDisplayClusterShaderParameters_ICVFX::SortCamerasRenderOrder::__anondd3ff44d0202(const FCameraSettings& It1, const FCameraSettings& It2)
```

Лямбда AST · строки 181–185

```
180 Захват лямбды — [this]
182 Объявляет — const int32 Index1 = EnforcedCameraOrder.IndexOfByKey(It1.Resource.ViewportId);
183 Объявляет — const int32 Index2 = EnforcedCameraOrder.IndexOfByKey(It2.Resource.ViewportId);
184 Возвращает Index1 > Index2
```

<a id="sym-811446"></a>

## FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IsUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 211 · function

```
bool FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IsUsed() const
```

AST · строки 211–214

```
213 Возвращает (ChromakeySource == EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor) || Resource.IsValid()
```

<a id="sym-811447"></a>

## FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IsChromakeyMarkerUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 216 · function

```
bool FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IsChromakeyMarkerUsed() const
```

Возвращает результат ChromakeMarkerTextureRHI.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает ChromakeMarkerTextureRHI.IsValid()
```

<a id="sym-811448"></a>

## FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IsOverlapChromakeyMarkerUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 222 · function

```
bool FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IsOverlapChromakeyMarkerUsed() const
```

Возвращает результат OverlapChromakeyMarkerTextureRHI.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает OverlapChromakeyMarkerTextureRHI.IsValid()
```

<a id="sym-811449"></a>

## FDisplayClusterShaderParameters_ICVFX::FCameraSettings::SetViewProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 227 · function

```
void FDisplayClusterShaderParameters_ICVFX::FCameraSettings::SetViewProjection(const FDisplayClusterShaderParametersICVFX_CameraViewProjection & InCameraViewProjection,const FTransform & InOrigin2WorldTransform)
```

AST · строки 227–234

```
231 Записывает в ViewProjection.ViewRotation значение InOrigin2WorldTransform.InverseTransformRotation(InCameraViewProjection.ViewRotation.Quaternion()).Rotator()
232 Записывает в ViewProjection.ViewLocation значение InOrigin2WorldTransform.InverseTransformPosition(InCameraViewProjection.ViewLocation)
233 Записывает в ViewProjection.PrjMatrix значение InCameraViewProjection.PrjMatrix
```

<a id="sym-811450"></a>

## FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IterateViewportResourcesByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 240 · function

```
void FDisplayClusterShaderParameters_ICVFX::FCameraSettings::IterateViewportResourcesByPredicate(Predicate Pred)
```

AST · строки 240–251

```
242 Если (Resource.IsDefined())
244   Вызывает ::Invoke(Pred, Resource)
247 Если (Chromakey.IsDefined())
249   Вызывает ::Invoke(Pred, Chromakey)
```

<a id="sym-811451"></a>

## FDisplayClusterShaderParameters_ICVFX::FCameraSettings::SetCameraSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 260 · function

```
void FDisplayClusterShaderParameters_ICVFX::FCameraSettings::SetCameraSettings(const FCameraSettings & InCameraSettings,const bool bIncludeResources)
```

AST · строки 260–292

```
262 Если (bIncludeResources)
264   Записывает в Resource значение InCameraSettings.Resource
265   Записывает в Chromakey значение InCameraSettings.Chromakey
266   Записывает в ChromakeMarkerTextureRHI значение InCameraSettings.ChromakeMarkerTextureRHI
267   Записывает в OverlapChromakeyMarkerTextureRHI значение InCameraSettings.OverlapChromakeyMarkerTextureRHI
270 Записывает в SoftEdge значение InCameraSettings.SoftEdge
272 Записывает в InnerCameraBorderColor значение InCameraSettings.InnerCameraBorderColor
273 Записывает в InnerCameraBorderThickness значение InCameraSettings.InnerCameraBorderThickness
275 Записывает в ViewProjection значение InCameraSettings.ViewProjection
277 Записывает в ChromakeySource значение InCameraSettings.ChromakeySource
278 Записывает в ChromakeyColor значение InCameraSettings.ChromakeyColor
279 Записывает в OverlapChromakeyColor значение InCameraSettings.OverlapChromakeyColor
281 Записывает в ChromakeyMarkersColor значение InCameraSettings.ChromakeyMarkersColor
282 Записывает в ChromakeyMarkersScale значение InCameraSettings.ChromakeyMarkersScale
283 Записывает в ChromakeyMarkersDistance значение InCameraSettings.ChromakeyMarkersDistance
284 Записывает в ChromakeyMarkersOffset значение InCameraSettings.ChromakeyMarkersOffset
286 Записывает в OverlapChromakeyMarkersColor значение InCameraSettings.OverlapChromakeyMarkersColor
287 Записывает в OverlapChromakeyMarkersScale значение InCameraSettings.OverlapChromakeyMarkersScale
288 Записывает в OverlapChromakeyMarkersDistance значение InCameraSettings.OverlapChromakeyMarkersDistance
289 Записывает в OverlapChromakeyMarkersOffset значение InCameraSettings.OverlapChromakeyMarkersOffset
291 Записывает в RenderOrder значение InCameraSettings.RenderOrder
```

<a id="sym-811452"></a>

## FDisplayClusterShaderParameters_ICVFX::IterateViewportResourcesByPredicate

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 348 · function

```
void FDisplayClusterShaderParameters_ICVFX::IterateViewportResourcesByPredicate(Predicate Pred)
```

AST · строки 348–374

```
350 Если (LightCardUnder.IsDefined())
352   Вызывает ::Invoke(Pred, LightCardUnder)
355 Если (LightCardOver.IsDefined())
357   Вызывает ::Invoke(Pred, LightCardOver)
360 Если (UVLightCardUnder.IsDefined())
362   Вызывает ::Invoke(Pred, UVLightCardUnder)
365 Если (UVLightCardOver.IsDefined())
367   Вызывает ::Invoke(Pred, UVLightCardOver)
370 Перебор — for (FCameraSettings& CameraIt : Cameras)
372   Вызывает CameraIt.IterateViewportResourcesByPredicate(Pred)
```

<a id="sym-811453"></a>

## FDisplayClusterShaderParameters_ICVFX::FindCameraByName

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 379 · function

```
FCameraSettings * FDisplayClusterShaderParameters_ICVFX::FindCameraByName(const FString & InViewportId)
```

AST · строки 379–385

```
381 Возвращает Cameras.FindByPredicate([InViewportId](const FCameraSettings& CameraIt) { return CameraIt.Resource.ViewportId == InViewportId; })
```

<a id="sym-811454"></a>

## FDisplayClusterShaderParameters_ICVFX::FindCameraByName::__anondd3ff44d0302

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 382 · function

```
FDisplayClusterShaderParameters_ICVFX::FindCameraByName::__anondd3ff44d0302(const FCameraSettings& CameraIt)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [InViewportId]
383 Возвращает CameraIt.Resource.ViewportId == InViewportId
```

<a id="sym-811455"></a>

## FDisplayClusterShaderParameters_ICVFX::CleanupCamerasForRender

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_ICVFX.h, строка 388 · function

```
bool FDisplayClusterShaderParameters_ICVFX::CleanupCamerasForRender()
```

AST · строки 388–402

```
390 Объявляет — const TArray<FCameraSettings> InCameras = Cameras;
391 Вызывает Cameras.Empty()
393 Перебор — for (const FCameraSettings& CameraIt : InCameras)
395   Если (CameraIt.IsUsed())
397     Вызывает Cameras.Add(CameraIt)
401 Возвращает Cameras.Num() == InCameras.Num()
```

<a id="sym-811456"></a>

## FDisplayClusterShaderParameters_Overlay::IsValidData

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_Overlay.h, строка 27 · function

```
bool FDisplayClusterShaderParameters_Overlay::IsValidData() const
```

AST · строки 27–30

```
29 Возвращает BaseTexture && OverlayTexture && OutputTexture
```

<a id="sym-811457"></a>

## FDisplayClusterShaderParameters_Override::FDisplayClusterShaderParameters_Override

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_Override.h, строка 13 · function

```
FDisplayClusterShaderParameters_Override::FDisplayClusterShaderParameters_Override()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-811458"></a>

## FDisplayClusterShaderParameters_Override::~FDisplayClusterShaderParameters_Override

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_Override.h, строка 16 · function

```
FDisplayClusterShaderParameters_Override::~FDisplayClusterShaderParameters_Override()
```

Передаёт управление TextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает TextureRHI.SafeRelease()
```

<a id="sym-811459"></a>

## FDisplayClusterShaderParameters_Override::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_Override.h, строка 22 · function

```
bool FDisplayClusterShaderParameters_Override::IsEnabled() const
```

Возвращает результат TextureRHI.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TextureRHI.IsValid()
```

<a id="sym-811460"></a>

## FDisplayClusterShaderParameters_Override::SetParameters

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_Override.h, строка 28 · function

```
void FDisplayClusterShaderParameters_Override::SetParameters(const FDisplayClusterShaderParameters_Override & InParameters)
```

AST · строки 28–34

```
30 Вызывает TextureRHI.SafeRelease()
31 Записывает в TextureRHI значение InParameters.TextureRHI
33 Записывает в Rect значение InParameters.Rect
```

<a id="sym-811461"></a>

## FDisplayClusterShaderParameters_Override::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_Override.h, строка 36 · function

```
void FDisplayClusterShaderParameters_Override::Reset()
```

Передаёт управление TextureRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает TextureRHI.SafeRelease()
```

<a id="sym-811462"></a>

## FDisplayClusterShaderParameters_PostprocessBlur::Reset

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_PostprocessBlur.h, строка 29 · function

```
void FDisplayClusterShaderParameters_PostprocessBlur::Reset()
```

Выполняет присваивание Mode из EDisplayClusterShaderParameters_PostprocessBlur::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в Mode значение EDisplayClusterShaderParameters_PostprocessBlur::None
```

<a id="sym-811463"></a>

## FDisplayClusterShaderParameters_PostprocessBlur::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_PostprocessBlur.h, строка 34 · function

```
bool FDisplayClusterShaderParameters_PostprocessBlur::IsEnabled() const
```

Результат определяет оператор != для левого операнда Mode и правого операнда EDisplayClusterShaderParameters_PostprocessBlur::None.

AST · строки 34–37

```
36 Возвращает Mode != EDisplayClusterShaderParameters_PostprocessBlur::None
```

<a id="sym-811464"></a>

## FDisplayClusterShaderParameters_TransformTexture::IsValidData

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_TransformTexture.h, строка 46 · function

```
bool FDisplayClusterShaderParameters_TransformTexture::IsValidData() const
```

AST · строки 46–74

```
49 Если (!InputTexture)
51   Возвращает false
55 Если (InputRegion.IsSet())
57   Объявляет — const FIntRect& InputRect = InputRegion.GetValue();
59   Объявляет — const bool bValidRegion = InputRect.Min.X >= 0 && InputRect.Min.Y >= 0 && InputRect.Max.X <= InputTexture->Desc.Extent.X && InputRect.Max.Y <= InputTexture->Desc.Extent.Y && InputRect.Width() > 0 && InputRect.Height() > 0;
67   Если (!bValidRegion)
69     Возвращает false
73 Возвращает true
```

<a id="sym-811465"></a>

## FDisplayClusterShaderParameters_WarpBlend::FResourceWithRect::Set

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/Public/ShaderParameters/DisplayClusterShaderParameters_WarpBlend.h, строка 19 · function

```
void FDisplayClusterShaderParameters_WarpBlend::FResourceWithRect::Set(FRHITexture * InTexture,const FIntRect & InRect)
```

AST · строки 19–23

```
21 Записывает в Texture значение InTexture
22 Записывает в Rect значение InRect
```

<a id="sym-811466"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.cpp, строка 28 · function

```
PRAGMA_DISABLE_NONPORTABLE_INCLUDE_PATH_WARNING PRAGMA_ENABLE_NONPORTABLE_INCLUDE_PATH_WARNING DEFINE_LOG_CATEGORY_STATIC(LogDisplayClusterStageMonitoringDWM,Log,All)
```

Границы Ctags · строки 28–36

```
33 Вызывает UE_LOGF(LogDisplayClusterStageMonitoringDWM, Log, "DWM Sync watchdog active")
34 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPreSynchronization_RHIThread().AddRaw(this, &FDWMSyncWatchdog::OnPresentationPreSynchronization_RHIThread)
35 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPostSynchronization_RHIThread().AddRaw(this, &FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread)
```

<a id="sym-811467"></a>

## FDWMSyncWatchdog::~FDWMSyncWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.cpp, строка 38 · function

```
FDWMSyncWatchdog::~FDWMSyncWatchdog()
```

AST · строки 38–42

```
40 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPreSynchronization_RHIThread().RemoveAll(this)
41 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPostSynchronization_RHIThread().RemoveAll(this)
```

<a id="sym-811468"></a>

## FDWMSyncWatchdog::OnPresentationPreSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.cpp, строка 44 · function

```
void FDWMSyncWatchdog::OnPresentationPreSynchronization_RHIThread(FRHIViewport * Viewport)
```

AST · строки 44–68

```
46 Объявляет — const uint64 PreSyncCycles = FPlatformTime::Cycles64();
47 Записывает в LastPreSyncDeltaCycles значение PreSyncCycles - LastPreSyncCycles
48 Записывает в LastPreSyncCycles значение PreSyncCycles
51 Если (IDXGISwapChain* const SwapChain = static_cast<IDXGISwapChain*>(Viewport->GetNativeSwapChain()))
53   Объявляет — DXGI_FRAME_STATISTICS Stats;
54   Если (SwapChain->GetFrameStatistics(&Stats) == S_OK)
56     Объявляет — uint32 ThisPresentId = 0;
57     Если (SwapChain->GetLastPresentCount(&ThisPresentId) == S_OK)
59       Вызывает UE_LOGF(LogDisplayClusterStageMonitoringDWM, VeryVerbose, "PreSync(%d): PresentCount: %u, LastPresentCount: %u, PresentRefreshCount: %u, SyncRefreshCount: %u" , GFrameNumberRenderThread , Stats.PresentCount , ThisPresentId , Stats.PresentRefreshCount , Stats.SyncRefreshCount)
```

<a id="sym-811469"></a>

## FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.cpp, строка 70 · function

```
void FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread(FRHIViewport * Viewport)
```

AST · строки 70–126

```
72 Объявляет — const uint64 PostSyncCycles = FPlatformTime::Cycles64();
74 Объявляет — bool bIsValidFrame = false;
76 Если (IDXGISwapChain* const SwapChain = static_cast<IDXGISwapChain*>(Viewport->GetNativeSwapChain()))
78   Объявляет — DXGI_FRAME_STATISTICS Stats;
79   Если (SwapChain->GetFrameStatistics(&Stats) == S_OK)
81     Объявляет — uint32 LastPresentCount = 0;
82     Если (SwapChain->GetLastPresentCount(&LastPresentCount) == S_OK)
84       Записывает в bIsValidFrame значение true
86       Вызывает UE_LOGF(LogDisplayClusterStageMonitoringDWM, VeryVerbose, "PostSync(%d): PresentCount: %u, LastPresentCount: %u, PresentRefreshCount: %u, SyncRefreshCount: %u" , GFrameNumberRenderThread , Stats.PresentCount , LastPresentCount , Stats.PresentRefreshCount , Stats.SyncRefreshCount)
94       Если (PreviousFrameCount.IsSet())
96         Объявляет — const uint32 DeltaFrame = Stats.PresentRefreshCount >= PreviousFrameCount.GetValue() ? Stats.PresentRefreshCount - PreviousFrameCount.GetValue() : MAX_uint32 - PreviousFrameCount.GetValue() + Stats.PresentRefreshCount + 1;
102         Если (DeltaFrame > 1)
105           Объявляет — const uint32 MissedFrames = DeltaFrame - 1;
106           Объявляет — const uint32 PresentCount = Stats.PresentCount;
107           Объявляет — const uint32 PresentRefreshCount = Stats.PresentRefreshCount;
109           Вызывает UE_LOGF(LogDisplayClusterStageMonitoringDWM, Warning, "'%d' VBlanks were missed.", MissedFrames)
110           Вызывает AsyncTask(ENamedThreads::GameThread, [MissedFrames, PresentCount, LastPresentCount, PresentRefreshCount]() { IStageDataProvider::SendMessage<FDWMSyncEvent>(EStageMessageFlags::Reliable, MissedFrames, PresentCount, LastPresentCount, PresentRefreshCount); })
117       Записывает в PreviousFrameCount значение Stats.PresentRefreshCount
122 Если (bIsValidFrame == false)
124   Вызывает PreviousFrameCount.Reset()
```

<a id="sym-811470"></a>

## FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread::__anon35bc2b6e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.cpp, строка 111 · function

```
FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread::__anon35bc2b6e0102()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [MissedFrames, PresentCount, LastPresentCount, PresentRefreshCount]
112 Вызывает IStageDataProvider::SendMessage<FDWMSyncEvent>(EStageMessageFlags::Reliable, MissedFrames, PresentCount, LastPresentCount, PresentRefreshCount)
```

<a id="sym-811471"></a>

## FDWMSyncEvent::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.cpp, строка 128 · function

```
FString FDWMSyncEvent::ToString() const
```

AST · строки 128–131

```
130 Возвращает FString::Printf(TEXT("Missed %d sync signals between two custom present."), MissedFrames)
```

<a id="sym-811472"></a>

## FDWMSyncEvent::FDWMSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 17 · prototype

```
FDWMSyncEvent::FDWMSyncEvent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811473"></a>

## FDWMSyncEvent::FDWMSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 19 · function

```
FDWMSyncEvent::FDWMSyncEvent(uint32 InMissedFrames,uint32 InPresentCount,uint32 InLastPresentCount,uint32 InPresentRefreshCount)
```

AST · строки 19–24

```
20 Инициализирует — : MissedFrames(InMissedFrames) , PresentCount(InPresentCount) , LastPresentCount(InLastPresentCount) , PresentRefreshCount(InPresentRefreshCount)
24 Пустое тело функции.
```

<a id="sym-811474"></a>

## FDWMSyncEvent::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 27 · prototype

```
FString FDWMSyncEvent::ToString() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811471)

<a id="sym-811475"></a>

## FDWMSyncWatchdog::FDWMSyncWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 52 · prototype

```
FDWMSyncWatchdog::FDWMSyncWatchdog()
```

Реализация для этой записи пока не установлена.

<a id="sym-811476"></a>

## FDWMSyncWatchdog::~FDWMSyncWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 53 · prototype

```
FDWMSyncWatchdog::~FDWMSyncWatchdog()
```

[Разбор связанной реализации](symbols-0812.md#sym-811467)

<a id="sym-811477"></a>

## FDWMSyncWatchdog::OnCustomPresentCreated

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 57 · prototype

```
void FDWMSyncWatchdog::OnCustomPresentCreated()
```

Реализация для этой записи пока не установлена.

<a id="sym-811478"></a>

## FDWMSyncWatchdog::OnPresentationPreSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 58 · prototype

```
void FDWMSyncWatchdog::OnPresentationPreSynchronization_RHIThread(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811468)

<a id="sym-811479"></a>

## FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DWMSyncWatchdog.h, строка 59 · prototype

```
void FDWMSyncWatchdog::OnPresentationPostSynchronization_RHIThread(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811469)

<a id="sym-811480"></a>

## FDisplayClusterStageMonitoringModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringModule.cpp, строка 22 · function

```
void FDisplayClusterStageMonitoringModule::StartupModule()
```

AST · строки 22–25

```
24 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().AddRaw(this, &FDisplayClusterStageMonitoringModule::OnDisplayClusterStartSession)
```

<a id="sym-811481"></a>

## FDisplayClusterStageMonitoringModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringModule.cpp, строка 27 · function

```
void FDisplayClusterStageMonitoringModule::ShutdownModule()
```

AST · строки 27–33

```
29 Если (IDisplayCluster::IsAvailable())
31   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().RemoveAll(this)
```

<a id="sym-811482"></a>

## FDisplayClusterStageMonitoringModule::OnDisplayClusterStartSession

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringModule.cpp, строка 36 · function

```
void FDisplayClusterStageMonitoringModule::OnDisplayClusterStartSession()
```

AST · строки 36–73

```
38 Вызывает NvidiaSyncWatchdog.Reset()
40 Если (IDisplayCluster::IsAvailable())
42   Объявляет — static const FName NvidiaPolicy = DisplayClusterConfigurationStrings::config::cluster::render_sync::Nvidia;
43   Объявляет — static const FName EthernetPolicy = DisplayClusterConfigurationStrings::config::cluster::render_sync::Ethernet;
44   Объявляет — static const FName None = DisplayClusterConfigurationStrings::config::cluster::render_sync::None;
45   Объявляет — static const FName NvidiaSwapBarrier = DisplayClusterConfigurationStrings::config::cluster::render_sync::NvidiaSwapBarrier;
46   Объявляет — static const FName NvidiaSwapGroup = DisplayClusterConfigurationStrings::config::cluster::render_sync::NvidiaSwapGroup;
47   Объявляет — TSharedPtr<IDisplayClusterRenderSyncPolicy> CurrentSyncPolicy = IDisplayCluster::Get().GetRenderMgr()->GetCurrentSynchronizationPolicy();
48   Если (CurrentSyncPolicy.IsValid())
50     Объявляет — const FName CurrentSyncPolicyName = CurrentSyncPolicy->GetName();
51     Если (CurrentSyncPolicyName == NvidiaPolicy)
53       Если (GetDefault<UDisplayClusterStageMonitoringSettings>()->ShouldEnableNvidiaWatchdog() && WITH_NVAPI)
55         Записывает в NvidiaSyncWatchdog значение MakeUnique<FNvidiaSyncWatchdog>()
60     Иначе
60       Если (CurrentSyncPolicyName != None && CurrentSyncPolicyName != NvidiaPolicy && CurrentSyncPolicyName != NvidiaSwapGroup && CurrentSyncPolicyName != NvidiaSwapBarrier)
65         Если (GetDefault<UDisplayClusterStageMonitoringSettings>()->ShouldEnableDWMWatchdog())
68           Записывает в DWMSyncWatchdog значение MakeUnique<FDWMSyncWatchdog>()
```

<a id="sym-811483"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringModule.cpp, строка 85 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterStageMonitoringModule,DisplayClusterStageMonitoring)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-811484"></a>

## UDisplayClusterStageMonitoringSettings::UDisplayClusterStageMonitoringSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.cpp, строка 7 · function

```
UDisplayClusterStageMonitoringSettings::UDisplayClusterStageMonitoringSettings()
```

AST · строки 7–19

```
9 Объявляет — int32 CommandLineEnableHitchVar = 0;
10 Если (FParse::Value(FCommandLine::Get(), TEXT("-EnableDisplayClusterNvidiaHitchDetect="), CommandLineEnableHitchVar))
12   Записывает в CommandLineEnableNvidiaHitch значение CommandLineEnableHitchVar == 1 ? true : false
15 Если (FParse::Value(FCommandLine::Get(), TEXT("-EnableDisplayClusterDWMHitchDetect="), CommandLineEnableHitchVar))
17   Записывает в CommandLineEnableDWMHitch значение CommandLineEnableHitchVar == 1 ? true : false
```

<a id="sym-811485"></a>

## UDisplayClusterStageMonitoringSettings::GetCategoryName

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.cpp, строка 21 · function

```
FName UDisplayClusterStageMonitoringSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("Plugins")
```

<a id="sym-811486"></a>

## UDisplayClusterStageMonitoringSettings::GetSectionText

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.cpp, строка 27 · function

```
FText UDisplayClusterStageMonitoringSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "nDisplayPlugin", "nDisplayStageMonitoring", "nDisplay Stage Monitoring". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает NSLOCTEXT("nDisplayPlugin", "nDisplayStageMonitoring", "nDisplay Stage Monitoring")
```

<a id="sym-811487"></a>

## UDisplayClusterStageMonitoringSettings::ShouldEnableNvidiaWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.cpp, строка 33 · function

```
bool UDisplayClusterStageMonitoringSettings::ShouldEnableNvidiaWatchdog() const
```

AST · строки 33–41

```
35 Если (CommandLineEnableNvidiaHitch.IsSet())
37   Возвращает CommandLineEnableNvidiaHitch.GetValue()
40 Возвращает bEnableNvidiaHitchDetection
```

<a id="sym-811488"></a>

## UDisplayClusterStageMonitoringSettings::ShouldEnableDWMWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.cpp, строка 43 · function

```
bool UDisplayClusterStageMonitoringSettings::ShouldEnableDWMWatchdog() const
```

AST · строки 43–51

```
45 Если (CommandLineEnableDWMHitch.IsSet())
47   Возвращает CommandLineEnableDWMHitch.GetValue()
50 Возвращает bEnableDWMHitchDetection
```

<a id="sym-811489"></a>

## UDisplayClusterStageMonitoringSettings::UDisplayClusterStageMonitoringSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.h, строка 19 · prototype

```
UDisplayClusterStageMonitoringSettings::UDisplayClusterStageMonitoringSettings()
```

[Разбор связанной реализации](symbols-0812.md#sym-811484)

<a id="sym-811490"></a>

## UDisplayClusterStageMonitoringSettings::GetCategoryName

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.h, строка 22 · prototype

```
FName UDisplayClusterStageMonitoringSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811485)

Комментарий исходника

```
~ Begin UDevelopperSettings interface
```

<a id="sym-811491"></a>

## UDisplayClusterStageMonitoringSettings::GetSectionText

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.h, строка 24 · prototype

```
FText UDisplayClusterStageMonitoringSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811486)

<a id="sym-811492"></a>

## UDisplayClusterStageMonitoringSettings::ShouldEnableNvidiaWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.h, строка 31 · prototype

```
bool UDisplayClusterStageMonitoringSettings::ShouldEnableNvidiaWatchdog() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811487)

Комментарий исходника

```
Whether nvidia hitch detection should be enabled or not
```

<a id="sym-811493"></a>

## UDisplayClusterStageMonitoringSettings::ShouldEnableDWMWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/DisplayClusterStageMonitoringSettings.h, строка 35 · prototype

```
bool UDisplayClusterStageMonitoringSettings::ShouldEnableDWMWatchdog() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811488)

Комментарий исходника

```
Whether DWM hitch detection should be enabled or not
```

<a id="sym-811494"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 28 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogDisplayClusterStageMonitoring,Log,All)
```

Границы Ctags · строки 28–34

```
33 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterCustomPresentSet().AddRaw(this, &FNvidiaSyncWatchdog::OnCustomPresentCreated)
```

<a id="sym-811495"></a>

## FNvidiaSyncWatchdog::~FNvidiaSyncWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 36 · function

```
FNvidiaSyncWatchdog::~FNvidiaSyncWatchdog()
```

AST · строки 36–48

```
38 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterCustomPresentSet().RemoveAll(this)
40 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPreSynchronization_RHIThread().RemoveAll(this)
41 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPostSynchronization_RHIThread().RemoveAll(this)
44 Если (AsyncFrameCountFuture.IsValid())
46   Вызывает AsyncFrameCountFuture.WaitFor(FTimespan::FromMilliseconds(100.0))
```

<a id="sym-811496"></a>

## FNvidiaSyncWatchdog::OnCustomPresentCreated

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 50 · function

```
void FNvidiaSyncWatchdog::OnCustomPresentCreated()
```

AST · строки 50–65

```
52 Записывает в D3DDevice значение nullptr
53 Выбор ветви — switch (RHIGetInterfaceType())
55   Ветка ERHIInterfaceType::D3D11
55     Записывает в D3DDevice значение GetID3D11DynamicRHI()->RHIGetDevice()
55     Выходит из ближайшего цикла или switch — break;
56   Ветка ERHIInterfaceType::D3D12
56     Записывает в D3DDevice значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()
56     Выходит из ближайшего цикла или switch — break;
59 Если (D3DDevice)
61   Вызывает UE_LOGF(LogDisplayClusterStageMonitoring, VeryVerbose, "Nvidia Sync watchdog active")
62   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPreSynchronization_RHIThread().AddRaw(this, &FNvidiaSyncWatchdog::OnPresentationPreSynchronization_RHIThread)
63   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPresentationPostSynchronization_RHIThread().AddRaw(this, &FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread)
```

<a id="sym-811497"></a>

## FNvidiaSyncWatchdog::OnPresentationPreSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 67 · function

```
void FNvidiaSyncWatchdog::OnPresentationPreSynchronization_RHIThread(FRHIViewport * Viewport)
```

AST · строки 67–72

```
69 Объявляет — const uint64 PreSyncCycles = FPlatformTime::Cycles64();
70 Записывает в LastPreSyncDeltaCycles значение PreSyncCycles - LastPreSyncCycles
71 Записывает в LastPreSyncCycles значение PreSyncCycles
```

<a id="sym-811498"></a>

## FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 74 · function

```
void FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread(FRHIViewport * Viewport)
```

AST · строки 74–142

```
76 Ветка препроцессора — #if WITH_NVAPI
77   Объявляет — const uint64 PostSyncCycles = FPlatformTime::Cycles64();
80   Если (AsyncFrameCountFuture.IsValid())
85     Если (AsyncFrameCountFuture.IsReady())
87       Объявляет — const FQueryFrameCounterResult FutureResult = AsyncFrameCountFuture.Get();
88       Если (FutureResult.QueryResult != NVAPI_OK)
90         Вызывает UE_LOGF(LogDisplayClusterStageMonitoring, Verbose, "Couldn't query frame count from nvapi, error code 0x%x", FutureResult.QueryResult)
91         Вызывает PreviousFrameCount.Reset()
93       Иначе
96         Если (PreviousFrameCount.IsSet())
98           Объявляет — const uint32 DeltaFrame = FutureResult.FrameCount >= PreviousFrameCount.GetValue() ? FutureResult.FrameCount - PreviousFrameCount.GetValue() : MAX_uint32 - PreviousFrameCount.GetValue() + FutureResult.FrameCount + 1;
102           Если (DeltaFrame != 1)
105             Объявляет — const float LastFrameTimeMS = FPlatformTime::ToMilliseconds64(LastPreSyncDeltaCycles);
106             Объявляет — const float SynchronizationTimeMS = FPlatformTime::ToMilliseconds64(PostSyncCycles - LastPreSyncCycles);
107             Объявляет — const int32 MissedFrames = DeltaFrame - 1;
109             Вызывает UE_LOGF(LogDisplayClusterStageMonitoring, Verbose, "Missed '%d' frames. Last frame took '%0.5f' ms and waited '%0.5f' for the hardware sync", MissedFrames, LastFrameTimeMS, SynchronizationTimeMS)
110             Вызывает AsyncTask(ENamedThreads::GameThread, [MissedFrames, LastFrameTimeMS, SynchronizationTimeMS]() { IStageDataProvider::SendMessage<FNvidiaSyncEvent>(EStageMessageFlags::Reliable, MissedFrames, LastFrameTimeMS, SynchronizationTimeMS); })
118       Записывает в PreviousFrameCount значение FutureResult.FrameCount
120     Иначе
122       Вызывает UE_LOGF(LogDisplayClusterStageMonitoring, Warning, "Could not completed query of NvAPI frame counter inside a frame")
127   Объявляет — const uint64 PreAsyncTaskCycles = FPlatformTime::Cycles64();
128   Записывает в AsyncFrameCountFuture значение Async(EAsyncExecution::ThreadPool, [AsyncD3DDevice = D3DDevice, PreAsyncTaskCycles]() { FQueryFrameCounterResult Result; Result.QueryResult = NvAPI_D3D1x_QueryFrameCount(AsyncD3DDevice, reinterpret_cast<NvU32*>(&Result.FrameCount)); const float KickTaskToCompletionMilliseconds = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - PreAsyncTaskCycles); if (Result.QueryResult == NVAPI_OK) { UE_LOGF(LogDisplayClusterStageMonitoring, VeryVerbose, "New NvAPI FrameCount = '%d'. Took %0.6fms to complete", Result.FrameCount, KickTaskToCompletionMilliseconds); } return Result; })
```

<a id="sym-811499"></a>

## FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread::__anon12f442e10102

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 111 · function

```
FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread::__anon12f442e10102()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [MissedFrames, LastFrameTimeMS, SynchronizationTimeMS]
112 Вызывает IStageDataProvider::SendMessage<FNvidiaSyncEvent>(EStageMessageFlags::Reliable, MissedFrames, LastFrameTimeMS, SynchronizationTimeMS)
```

<a id="sym-811500"></a>

## FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread::__anon12f442e10202

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 129 · function

```
FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread::__anon12f442e10202()
```

Лямбда AST · строки 129–140

```
128 Захват лямбды — [AsyncD3DDevice = D3DDevice, PreAsyncTaskCycles]
130 Объявляет — FQueryFrameCounterResult Result;
131 Записывает в Result.QueryResult значение NvAPI_D3D1x_QueryFrameCount(AsyncD3DDevice, reinterpret_cast<NvU32*>(&Result.FrameCount))
133 Объявляет — const float KickTaskToCompletionMilliseconds = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - PreAsyncTaskCycles);
134 Если (Result.QueryResult == NVAPI_OK)
136   Вызывает UE_LOGF(LogDisplayClusterStageMonitoring, VeryVerbose, "New NvAPI FrameCount = '%d'. Took %0.6fms to complete", Result.FrameCount, KickTaskToCompletionMilliseconds)
139 Возвращает Result
```

<a id="sym-811501"></a>

## FNvidiaSyncEvent::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.cpp, строка 144 · function

```
FString FNvidiaSyncEvent::ToString() const
```

AST · строки 144–147

```
146 Возвращает FString::Printf(TEXT("Missed %d sync signals between two custom present."), MissedFrames)
```

<a id="sym-811502"></a>

## FNvidiaSyncEvent::FNvidiaSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 21 · prototype

```
FNvidiaSyncEvent::FNvidiaSyncEvent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811503"></a>

## FNvidiaSyncEvent::FNvidiaSyncEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 23 · function

```
FNvidiaSyncEvent::FNvidiaSyncEvent(int32 InMissedFrames,float InFrameDuration,float InSynchronizationDuration)
```

AST · строки 23–27

```
24 Инициализирует — : MissedFrames(InMissedFrames) , LastFrameDuration(InFrameDuration) , SynchronizationDuration(InSynchronizationDuration)
27 Пустое тело функции.
```

<a id="sym-811504"></a>

## FNvidiaSyncEvent::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 30 · prototype

```
FString FNvidiaSyncEvent::ToString() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811501)

<a id="sym-811505"></a>

## FNvidiaSyncWatchdog::FNvidiaSyncWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 52 · prototype

```
FNvidiaSyncWatchdog::FNvidiaSyncWatchdog()
```

Реализация для этой записи пока не установлена.

<a id="sym-811506"></a>

## FNvidiaSyncWatchdog::~FNvidiaSyncWatchdog

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 53 · prototype

```
FNvidiaSyncWatchdog::~FNvidiaSyncWatchdog()
```

[Разбор связанной реализации](symbols-0812.md#sym-811495)

<a id="sym-811507"></a>

## FNvidiaSyncWatchdog::OnCustomPresentCreated

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 57 · prototype

```
void FNvidiaSyncWatchdog::OnCustomPresentCreated()
```

[Разбор связанной реализации](symbols-0812.md#sym-811496)

<a id="sym-811508"></a>

## FNvidiaSyncWatchdog::OnPresentationPreSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 58 · prototype

```
void FNvidiaSyncWatchdog::OnPresentationPreSynchronization_RHIThread(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811497)

<a id="sym-811509"></a>

## FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/Private/NvidiaSyncWatchdog.h, строка 59 · prototype

```
void FNvidiaSyncWatchdog::OnPresentationPostSynchronization_RHIThread(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811498)

<a id="sym-811510"></a>

## DoPropertyPropagationTest

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 146 · prototype

```
void DoPropertyPropagationTest(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,TFunction<ValueType ()> AssetValueFn,TFunction<ValueType ()> InstanceValueFn,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,TFunction<void (OwnerType *)> EnableFunc,bool bDoInstanceOverrideTest,bool bAllowInstanceOverrideTest)
```

Комментарий исходника

```
Register a test (using It) confirming that a property's value is propagated from the asset to its instance.

@param OwnerType The type of object that the property exists on.
@param ValueType The type of the property that we want to test.
@param HandleOverrideType The type to cast the passed value to before trying to set the property handle's value.

@param AssetOwnerAccessor Function returning a pointer to the asset that owns the property.
@param InstancedOwnerAccessor Function returning a pointer to the instance that owns the property.
@param AssetValueFn Function which returns the value to set on the asset, and which should be propagated to the instance.
@param InstanceValueFn Function which returns the value to set on the instance if this is an instance override test. If not, this is ignored.
@param OwnerName The name to refer to the owner by in the test description.
@param FieldNames A list of field names leading to the property, where the first name is the top-most field starting from the owner, and subsequent names are nested fields (e.g. a field within a struct).
@param BeforeTestAction A function to call after the property is set on the asset, but before the value is checked on the instance.
@param EnableFunc Function to call before setting the property's value (e.g. to enable override for the field).
@param bDoInstanceOverrideTest If false, test that the value is propagated from the asset to the instance. If true, set the instance's value first, then test that the value is *not* propagated from the asset to the instance.
@param bAllowInstanceOverrideTest If false and bDoInstanceOverrideTest is true, don't register a test.
```

<a id="sym-811511"></a>

## DoColorGradingSettingsPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 164 · prototype

```
void DoColorGradingSettingsPropagationTests(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,TFunction<FDisplayClusterConfigurationViewport_ColorGradingSettings * (OwnerType *)> AssetSettingsAccessor,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,bool bDoInstanceOverrideTest)
```

Комментарий исходника

```
Register tests for property propagation of an FDisplayClusterConfigurationViewport_ColorGradingSettings.

@param OwnerType The type of object that the settings struct exists on.

@param AssetOwnerAccessor Function returning a pointer to the asset that owns the property.
@param InstancedOwnerAccessor Function returning a pointer to the instance that owns the property.
@param AssetSettingsAccessor Function returning a pointer to the given owner's copy of the settings object.
@param OwnerName The name to refer to the owner by in the test description.
@param FieldNames A list of field names leading to the settings' property, where the first name is the top-most field starting from the owner, and subsequent names are nested fields (e.g. a field within a struct).
@param BeforeTestAction A function to call after the property is set on the asset, but before the value is checked on the instance.
@param bDoInstanceOverrideTest If false, test that the value is propagated from the asset to the instance. If true, set the instance's value first, then test that the value is *not* propagated from the asset to the instance.
```

<a id="sym-811512"></a>

## DoColorGradingRenderingSettingsPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 182 · prototype

```
void DoColorGradingRenderingSettingsPropagationTests(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,TFunction<FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * (OwnerType *)> AssetSettingsAccessor,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,bool bDoInstanceOverrideTest)
```

Комментарий исходника

```
Register tests for property propagation of an FDisplayClusterConfigurationViewport_ColorGradingSettings.

@param OwnerType The type of object that the settings struct exists on.

@param AssetOwnerAccessor Function returning a pointer to the asset that owns the property.
@param InstancedOwnerAccessor Function returning a pointer to the instance that owns the property.
@param AssetSettingsAccessor Function returning a pointer to the given owner's copy of the settings object.
@param OwnerName The name to refer to the owner by in the test description.
@param FieldNames A list of field names leading to the settings' property, where the first name is the top-most field starting from the owner, and subsequent names are nested fields (e.g. a field within a struct).
@param BeforeTestAction A function to call after the property is set on the asset, but before the value is checked on the instance.
@param bDoInstanceOverrideTest If false, test that the value is propagated from the asset to the instance. If true, set the instance's value first, then test that the value is *not* propagated from the asset to the instance.
```

<a id="sym-811513"></a>

## DoOCIOConfigurationPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 199 · prototype

```
void DoOCIOConfigurationPropagationTests(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,bool bDoInstanceOverrideTest)
```

Комментарий исходника

```
Register tests for property propagation of an FOpenColorIODisplayConfiguration.

@param OwnerType The type of object that the configuration struct exists on.

@param AssetOwnerAccessor Function returning a pointer to the asset that owns the property.
@param InstancedOwnerAccessor Function returning a pointer to the instance that owns the property.
@param OwnerName The name to refer to the owner by in the test description.
@param FieldNames A list of field names leading to the configuration's property, where the first name is the top-most field starting from the owner, and subsequent names are nested fields (e.g. a field within a struct).
@param BeforeTestAction A function to call after the property is set on the asset, but before the value is checked on the instance.
@param bDoInstanceOverrideTest If false, test that the value is propagated from the asset to the instance. If true, set the instance's value first, then test that the value is *not* propagated from the asset to the instance.
```

<a id="sym-811514"></a>

## __anon93346e620102

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 210 · function

```
__anon93346e620102
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Пустое тело функции.
```

<a id="sym-811515"></a>

## RegisterPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 210 · prototype

```
void RegisterPropagationTests(TFunction<void ()> BeforeTestAction=[]{})
```

Комментарий исходника

```
Register all tests for property or subobject propagation.

Tests for property and subobject propagation are collected in this function so we can reuse the same test logic with
both Unreal and custom property propagation.

@param BeforeTestAction An optional action to run after the logic has executed, but before the tests are performed.
```

<a id="sym-811516"></a>

## __anon93346e620202

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 218 · function

```
__anon93346e620202
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — []
218 Пустое тело функции.
```

<a id="sym-811517"></a>

## RegisterPropertyPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 218 · prototype

```
void RegisterPropertyPropagationTests(bool bDoInstanceOverrideTest,TFunction<void ()> BeforeTestAction=[]{})
```

Комментарий исходника

```
Register tests for property propagation (excluding subobject propagation).

@param bDoInstanceOverrideTest If false, test that the value is propagated from the asset to the instance. If true, set the instance's value first, then test that the value is *not* propagated from the asset to the instance.
@param BeforeTestAction An optional action to run after the logic has executed, but before the tests are performed.
```

<a id="sym-811518"></a>

## CacheAssetClusterNodeAndViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 225 · prototype

```
void CacheAssetClusterNodeAndViewport()
```

Комментарий исходника

```
Cache the pointers to the asset's first cluster node and viewport.
These pointers may be invalidated when the asset's node/viewport maps change, so this function lets us update
the pointers to the new locations.
```

<a id="sym-811519"></a>

## CacheInstancedClusterPointers

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 235 · prototype

```
void CacheInstancedClusterPointers(bool bFindActor=false,bool bCacheTestNodeAndViewport=true)
```

Комментарий исходника

```
Cache pointers to the instanced cluster's data.
These pointers may be invalidated under some circumstances such as compiling (and therefore reinstancing),
so this function lets us update the pointers to the new locations.

@param bFindActor If true, find the ClusterActor in the world by name. This is useful after compiling in case the actor has been reinstanced.
@param bCacheTestNodeAndViewport If false, this will not attempt to cache pointers to the test node and viewports and they will be set to null. This should be set to false if they haven't been created yet.
```

<a id="sym-811520"></a>

## TriggerCustomPropagation

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 240 · prototype

```
void TriggerCustomPropagation()
```

Комментарий исходника

```
Make a change to instanced data so that the custom DisplayCluster property propagation will be used.
```

<a id="sym-811521"></a>

## TestEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 246 · prototype

```
bool TestEqual(const TCHAR * What,T Actual,T Expected)
```

Комментарий исходника

```
Generic TestEqual function so we can add extra specializations for types we commonly compare.
```

<a id="sym-811522"></a>

## END_DEFINE_SPEC

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 248 · function

```
END_DEFINE_SPEC(FDisplayClusterSpec)
```

Границы Ctags · строки 248–432

```
252 Вызывает BeforeEach([this]() { ClusterAsset = DisplayClusterTestUtils::CreateDisplayClusterAsset(); if (ClusterAsset) { AssetClusterConfig = ClusterAsset->GetOrLoadConfig(); if (AssetClusterConfig) { AssetRootCluster = AssetClusterConfig->Cluster; } } })
265 Вызывает Describe("Creation", [this]() { Describe("From factory", [this]() { It("should create a valid UDisplayClusterBlueprint", [this]() { TestNotNull(TEXT("Asset is a valid UDisplayClusterBlueprint"), ClusterAsset); if (ClusterAsset) { const UClass* GeneratedClass = ClusterAsset->GetGeneratedClass(); TestNotNull(TEXT("Generated class is a subclass of UDisplayClusterBlueprintGeneratedClass"), Cast<UDisplayClusterBlueprintGeneratedClass>(GeneratedClass)); } }); It("should create one nDisplay screen component", [this]() { int32 ScreenNodeCount = 0; if (ClusterAsset) { const TArray<USCS_Node*>& SCSNodes = ClusterAsset->SimpleConstructionScript->GetAllNodes(); for (const USCS_Node* Node : SCSNodes) { if (Node && Node->ComponentClass == UDisplayClusterScreenComponent::StaticClass()) { ++ScreenNodeCount; } } } TestEqual(TEXT("Exactly one nDisplay screen component present in construction script"), ScreenNodeCount, 1); }); It("should produce a valid config", [this]() { TestNotNull(TEXT("Asset returns a config"), AssetClusterConfig); TestNotNull(TEXT("Returned config contains a valid Cluster"), AssetRootCluster); }); }); })
307 Вызывает Describe("Property propagation", [this]() { BeforeEach([this]() { // Add some data to the root cluster so we can compare properties later AssetClusterNode = DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster, TestNodeName); AssetViewport = DisplayClusterTestUtils::AddViewportToClusterNode(ClusterAsset, AssetClusterNode, TestViewportName); // Create a world and spawn an instance of the cluster actor into it World = DisplayClusterTestUtils::CreateWorld(); TestNotNull(TEXT("Created world"), World); FActorSpawnParameters ActorSpawnParams; ActorSpawnParams.Name = FName(TestActorName); ClusterActor = World->SpawnActor<ADisplayClusterRootActor>(ClusterAsset->GetGeneratedClass(), ActorSpawnParams); if (TestNotNull(TEXT("Created display cluster actor"), ClusterActor)) { CacheInstancedClusterPointers(); } AltActor = World->SpawnActor<AActor>(); }); It("should keep the instance and CDO node maps in sync after compile", [this]() { // Repro for UE-136629: // 1. Create new nDisplay BP. // 2. Add two cluster nodes in the editor. // 3. Delete the first cluster node. // 4. Compile. // 5. Add a new cluster node. This crashes the editor. // // The crash happens because the map property keys for the instance don't match the CDO, so propagating
			// a new node to the instance's map results in an invalid access. This test catches DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster); UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(AssetClusterNode); FKismetEditorUtilities::CompileBlueprint(ClusterAsset); // We recompiled, so reacquire the instanced pointers CacheInstancedClusterPointers(true, false); DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster); TestEqual(TEXT("instance key count (compared to CDO key count)"), InstancedRootCluster->Nodes.Num(), AssetRootCluster->Nodes.Num()); for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes) { if (TestTrue("Instance has entry corresponding to CDO key", InstancedRootCluster->Nodes.Contains(Pair.Key))) { TestNotNull("Instance has valid entry corresponding to CDO key", ToRawPtr(InstancedRootCluster->Nodes[Pair.Key])); } } }); Describe("Unreal propagation", [this] { Describe("Propagation from asset to instance", [this] { RegisterPropagationTests(); }); Describe("Instance override prevents propagation from asset", [this] { RegisterPropertyPropagationTests(true); }); }); Describe("Custom propagation", [this] { BeforeEach([this]() { TriggerCustomPropagation(); }); Describe("Propagation from asset to instance", [this] { RegisterPropagationTests(); }); Describe("Instance override prevents propagation from asset", [this] { RegisterPropertyPropagationTests(true); }); }); Describe("Custom propagation + compilation", [this] { BeforeEach([this]() { TriggerCustomPropagation(); }); auto BeforeTestAction = [this] { FKismetEditorUtilities::CompileBlueprint(ClusterAsset); CacheInstancedClusterPointers(true); TestNotNull("Cluster actor after reinstancing", ClusterActor); }; Describe("Propagation from asset to instance", [this, BeforeTestAction] { RegisterPropagationTests(BeforeTestAction); }); Describe("Instance override prevents propagation from asset", [this, BeforeTestAction] { RegisterPropertyPropagationTests(true, BeforeTestAction); }); }); })
421 Вызывает AfterEach([this]() { DisplayClusterTestUtils::CleanUpAssetAndPackage(ClusterAsset); ClusterAsset = nullptr; if (World) { DisplayClusterTestUtils::CleanUpWorld(World); World = nullptr; } })
```

<a id="sym-811523"></a>

## END_DEFINE_SPEC::__anon93346e620302

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 253 · function

```
END_DEFINE_SPEC::__anon93346e620302()
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [this]
254 Записывает в ClusterAsset значение DisplayClusterTestUtils::CreateDisplayClusterAsset()
255 Если (ClusterAsset)
257   Записывает в AssetClusterConfig значение ClusterAsset->GetOrLoadConfig()
258   Если (AssetClusterConfig)
260     Записывает в AssetRootCluster значение AssetClusterConfig->Cluster
```

<a id="sym-811524"></a>

## END_DEFINE_SPEC::__anon93346e620402

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 266 · function

```
END_DEFINE_SPEC::__anon93346e620402()
```

Лямбда AST · строки 266–305

```
265 Захват лямбды — [this]
267 Вызывает Describe("From factory", [this]() { It("should create a valid UDisplayClusterBlueprint", [this]() { TestNotNull(TEXT("Asset is a valid UDisplayClusterBlueprint"), ClusterAsset); if (ClusterAsset) { const UClass* GeneratedClass = ClusterAsset->GetGeneratedClass(); TestNotNull(TEXT("Generated class is a subclass of UDisplayClusterBlueprintGeneratedClass"), Cast<UDisplayClusterBlueprintGeneratedClass>(GeneratedClass)); } }); It("should create one nDisplay screen component", [this]() { int32 ScreenNodeCount = 0; if (ClusterAsset) { const TArray<USCS_Node*>& SCSNodes = ClusterAsset->SimpleConstructionScript->GetAllNodes(); for (const USCS_Node* Node : SCSNodes) { if (Node && Node->ComponentClass == UDisplayClusterScreenComponent::StaticClass()) { ++ScreenNodeCount; } } } TestEqual(TEXT("Exactly one nDisplay screen component present in construction script"), ScreenNodeCount, 1); }); It("should produce a valid config", [this]() { TestNotNull(TEXT("Asset returns a config"), AssetClusterConfig); TestNotNull(TEXT("Returned config contains a valid Cluster"), AssetRootCluster); }); })
```

<a id="sym-811525"></a>

## END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 268 · function

```
END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502()
```

Лямбда AST · строки 268–304

```
267 Захват лямбды — [this]
269 Вызывает It("should create a valid UDisplayClusterBlueprint", [this]() { TestNotNull(TEXT("Asset is a valid UDisplayClusterBlueprint"), ClusterAsset); if (ClusterAsset) { const UClass* GeneratedClass = ClusterAsset->GetGeneratedClass(); TestNotNull(TEXT("Generated class is a subclass of UDisplayClusterBlueprintGeneratedClass"), Cast<UDisplayClusterBlueprintGeneratedClass>(GeneratedClass)); } })
280 Вызывает It("should create one nDisplay screen component", [this]() { int32 ScreenNodeCount = 0; if (ClusterAsset) { const TArray<USCS_Node*>& SCSNodes = ClusterAsset->SimpleConstructionScript->GetAllNodes(); for (const USCS_Node* Node : SCSNodes) { if (Node && Node->ComponentClass == UDisplayClusterScreenComponent::StaticClass()) { ++ScreenNodeCount; } } } TestEqual(TEXT("Exactly one nDisplay screen component present in construction script"), ScreenNodeCount, 1); })
299 Вызывает It("should produce a valid config", [this]() { TestNotNull(TEXT("Asset returns a config"), AssetClusterConfig); TestNotNull(TEXT("Returned config contains a valid Cluster"), AssetRootCluster); })
```

<a id="sym-811526"></a>

## END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502::__anon93346e620602

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 270 · function

```
END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502::__anon93346e620602()
```

Лямбда AST · строки 270–278

```
269 Захват лямбды — [this]
271 Вызывает TestNotNull(TEXT("Asset is a valid UDisplayClusterBlueprint"), ClusterAsset)
273 Если (ClusterAsset)
275   Объявляет — const UClass* GeneratedClass = ClusterAsset->GetGeneratedClass();
276   Вызывает TestNotNull(TEXT("Generated class is a subclass of UDisplayClusterBlueprintGeneratedClass"), Cast<UDisplayClusterBlueprintGeneratedClass>(GeneratedClass))
```

<a id="sym-811527"></a>

## END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502::__anon93346e620702

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 281 · function

```
END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502::__anon93346e620702()
```

Лямбда AST · строки 281–297

```
280 Захват лямбды — [this]
282 Объявляет — int32 ScreenNodeCount = 0;
284 Если (ClusterAsset)
286   Объявляет — const TArray<USCS_Node*>& SCSNodes = ClusterAsset->SimpleConstructionScript->GetAllNodes();
287   Перебор — for (const USCS_Node* Node : SCSNodes)
289     Если (Node && Node->ComponentClass == UDisplayClusterScreenComponent::StaticClass())
291       Операция — ++ScreenNodeCount
296 Вызывает TestEqual(TEXT("Exactly one nDisplay screen component present in construction script"), ScreenNodeCount, 1)
```

<a id="sym-811528"></a>

## END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502::__anon93346e620802

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 300 · function

```
END_DEFINE_SPEC::__anon93346e620402::__anon93346e620502::__anon93346e620802()
```

Лямбда AST · строки 300–303

```
299 Захват лямбды — [this]
301 Вызывает TestNotNull(TEXT("Asset returns a config"), AssetClusterConfig)
302 Вызывает TestNotNull(TEXT("Returned config contains a valid Cluster"), AssetRootCluster)
```

<a id="sym-811529"></a>

## END_DEFINE_SPEC::__anon93346e620902

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 308 · function

```
END_DEFINE_SPEC::__anon93346e620902()
```

Лямбда AST · строки 308–419

```
307 Захват лямбды — [this]
309 Вызывает BeforeEach([this]() { // Add some data to the root cluster so we can compare properties later AssetClusterNode = DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster, TestNodeName); AssetViewport = DisplayClusterTestUtils::AddViewportToClusterNode(ClusterAsset, AssetClusterNode, TestViewportName); // Create a world and spawn an instance of the cluster actor into it World = DisplayClusterTestUtils::CreateWorld(); TestNotNull(TEXT("Created world"), World); FActorSpawnParameters ActorSpawnParams; ActorSpawnParams.Name = FName(TestActorName); ClusterActor = World->SpawnActor<ADisplayClusterRootActor>(ClusterAsset->GetGeneratedClass(), ActorSpawnParams); if (TestNotNull(TEXT("Created display cluster actor"), ClusterActor)) { CacheInstancedClusterPointers(); } AltActor = World->SpawnActor<AActor>(); })
331 Вызывает It("should keep the instance and CDO node maps in sync after compile", [this]() { // Repro for UE-136629: // 1. Create new nDisplay BP. // 2. Add two cluster nodes in the editor. // 3. Delete the first cluster node. // 4. Compile. // 5. Add a new cluster node. This crashes the editor. // // The crash happens because the map property keys for the instance don't match the CDO, so propagating
			// a new node to the instance's map results in an invalid access. This test catches DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster); UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(AssetClusterNode); FKismetEditorUtilities::CompileBlueprint(ClusterAsset); // We recompiled, so reacquire the instanced pointers CacheInstancedClusterPointers(true, false); DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster); TestEqual(TEXT("instance key count (compared to CDO key count)"), InstancedRootCluster->Nodes.Num(), AssetRootCluster->Nodes.Num()); for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes) { if (TestTrue("Instance has entry corresponding to CDO key", InstancedRootCluster->Nodes.Contains(Pair.Key))) { TestNotNull("Instance has valid entry corresponding to CDO key", ToRawPtr(InstancedRootCluster->Nodes[Pair.Key])); } } })
362 Вызывает Describe("Unreal propagation", [this] { Describe("Propagation from asset to instance", [this] { RegisterPropagationTests(); }); Describe("Instance override prevents propagation from asset", [this] { RegisterPropertyPropagationTests(true); }); })
375 Вызывает Describe("Custom propagation", [this] { BeforeEach([this]() { TriggerCustomPropagation(); }); Describe("Propagation from asset to instance", [this] { RegisterPropagationTests(); }); Describe("Instance override prevents propagation from asset", [this] { RegisterPropertyPropagationTests(true); }); })
393 Вызывает Describe("Custom propagation + compilation", [this] { BeforeEach([this]() { TriggerCustomPropagation(); }); auto BeforeTestAction = [this] { FKismetEditorUtilities::CompileBlueprint(ClusterAsset); CacheInstancedClusterPointers(true); TestNotNull("Cluster actor after reinstancing", ClusterActor); }; Describe("Propagation from asset to instance", [this, BeforeTestAction] { RegisterPropagationTests(BeforeTestAction); }); Describe("Instance override prevents propagation from asset", [this, BeforeTestAction] { RegisterPropertyPropagationTests(true, BeforeTestAction); }); })
```

<a id="sym-811530"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620a02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 310 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620a02()
```

Лямбда AST · строки 310–329

```
309 Захват лямбды — [this]
312 Записывает в AssetClusterNode значение DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster, TestNodeName)
313 Записывает в AssetViewport значение DisplayClusterTestUtils::AddViewportToClusterNode(ClusterAsset, AssetClusterNode, TestViewportName)
316 Записывает в World значение DisplayClusterTestUtils::CreateWorld()
317 Вызывает TestNotNull(TEXT("Created world"), World)
319 Объявляет — FActorSpawnParameters ActorSpawnParams;
320 Записывает в ActorSpawnParams.Name значение FName(TestActorName)
322 Записывает в ClusterActor значение World->SpawnActor<ADisplayClusterRootActor>(ClusterAsset->GetGeneratedClass(), ActorSpawnParams)
323 Если (TestNotNull(TEXT("Created display cluster actor"), ClusterActor))
325   Вызывает CacheInstancedClusterPointers()
328 Записывает в AltActor значение World->SpawnActor<AActor>()
```

<a id="sym-811531"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620b02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 332 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620b02()
```

Лямбда AST · строки 332–360

```
331 Захват лямбды — [this]
343 Вызывает DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster)
344 Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(AssetClusterNode)
345 Вызывает FKismetEditorUtilities::CompileBlueprint(ClusterAsset)
348 Вызывает CacheInstancedClusterPointers(true, false)
350 Вызывает DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster)
352 Вызывает TestEqual(TEXT("instance key count (compared to CDO key count)"), InstancedRootCluster->Nodes.Num(), AssetRootCluster->Nodes.Num())
353 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes)
355   Если (TestTrue("Instance has entry corresponding to CDO key", InstancedRootCluster->Nodes.Contains(Pair.Key)))
357     Вызывает TestNotNull("Instance has valid entry corresponding to CDO key", ToRawPtr(InstancedRootCluster->Nodes[Pair.Key]))
```

<a id="sym-811532"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620c02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 363 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620c02
```

Лямбда AST · строки 363–373

```
362 Захват лямбды — [this]
364 Вызывает Describe("Propagation from asset to instance", [this] { RegisterPropagationTests(); })
369 Вызывает Describe("Instance override prevents propagation from asset", [this] { RegisterPropertyPropagationTests(true); })
```

<a id="sym-811533"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620c02::__anon93346e620d02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 365 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620c02::__anon93346e620d02
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [this]
366 Вызывает RegisterPropagationTests()
```

<a id="sym-811534"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620c02::__anon93346e620e02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 370 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620c02::__anon93346e620e02
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Вызывает RegisterPropertyPropagationTests(true)
```

<a id="sym-811535"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 376 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02
```

Лямбда AST · строки 376–391

```
375 Захват лямбды — [this]
377 Вызывает BeforeEach([this]() { TriggerCustomPropagation(); })
382 Вызывает Describe("Propagation from asset to instance", [this] { RegisterPropagationTests(); })
387 Вызывает Describe("Instance override prevents propagation from asset", [this] { RegisterPropertyPropagationTests(true); })
```

<a id="sym-811536"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02::__anon93346e621002

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 378 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02::__anon93346e621002()
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — [this]
379 Вызывает TriggerCustomPropagation()
```

<a id="sym-811537"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02::__anon93346e621102

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 383 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02::__anon93346e621102
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — [this]
384 Вызывает RegisterPropagationTests()
```

<a id="sym-811538"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02::__anon93346e621202

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 388 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e620f02::__anon93346e621202
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [this]
389 Вызывает RegisterPropertyPropagationTests(true)
```

<a id="sym-811539"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 394 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302
```

Лямбда AST · строки 394–418

```
393 Захват лямбды — [this]
395 Вызывает BeforeEach([this]() { TriggerCustomPropagation(); })
400 Объявляет — auto BeforeTestAction = [this] { FKismetEditorUtilities::CompileBlueprint(ClusterAsset); CacheInstancedClusterPointers(true); TestNotNull("Cluster actor after reinstancing", ClusterActor); };
409 Вызывает Describe("Propagation from asset to instance", [this, BeforeTestAction] { RegisterPropagationTests(BeforeTestAction); })
414 Вызывает Describe("Instance override prevents propagation from asset", [this, BeforeTestAction] { RegisterPropertyPropagationTests(true, BeforeTestAction); })
```

<a id="sym-811540"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621402

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 396 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621402()
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this]
397 Вызывает TriggerCustomPropagation()
```

<a id="sym-811541"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621502

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 401 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621502
```

Лямбда AST · строки 401–407

```
400 Захват лямбды — [this]
402 Вызывает FKismetEditorUtilities::CompileBlueprint(ClusterAsset)
404 Вызывает CacheInstancedClusterPointers(true)
406 Вызывает TestNotNull("Cluster actor after reinstancing", ClusterActor)
```

<a id="sym-811542"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621602

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 410 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621602
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [this, BeforeTestAction]
411 Вызывает RegisterPropagationTests(BeforeTestAction)
```

<a id="sym-811543"></a>

## END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621702

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 415 · function

```
END_DEFINE_SPEC::__anon93346e620902::__anon93346e621302::__anon93346e621702
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [this, BeforeTestAction]
416 Вызывает RegisterPropertyPropagationTests(true, BeforeTestAction)
```

<a id="sym-811544"></a>

## END_DEFINE_SPEC::__anon93346e621802

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 422 · function

```
END_DEFINE_SPEC::__anon93346e621802()
```

Лямбда AST · строки 422–431

```
421 Захват лямбды — [this]
423 Вызывает DisplayClusterTestUtils::CleanUpAssetAndPackage(ClusterAsset)
424 Записывает в ClusterAsset значение nullptr
426 Если (World)
428   Вызывает DisplayClusterTestUtils::CleanUpWorld(World)
429   Записывает в World значение nullptr
```

<a id="sym-811545"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 434 · function

```
void FDisplayClusterSpec::RegisterPropertyPropagationTests(bool bDoInstanceOverrideTest,TFunction<void ()> BeforeTestAction)
```

AST · строки 434–708

```
437 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, 7.f, 4.2f, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, RenderFrameSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRenderFrame, ClusterICVFXOuterViewportBufferRatioMult) }))
441 Вызывает PROPAGATION_TEST_SIMPLE_NO_INSTANCE_OVERRIDE(ClusterConfig, false, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, bEnableInnerFrustums) }))
444 Вызывает PROPAGATION_TEST_SIMPLE_NO_INSTANCE_OVERRIDE(ClusterConfig, false, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, AllViewportsOCIOConfiguration), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOConfiguration, bIsEnabled) }))
453 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, FName("TestName"), FName("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, HideList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, ActorLayers), GET_MEMBER_NAME_CHECKED(FActorLayer, Name) }))
457 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, static_cast<UObject*>(ClusterActor), static_cast<UObject*>(AltActor), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, HideList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, Actors) }))
462 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, FName("TestName"), FName("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, OuterViewportHideList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, ActorLayers), GET_MEMBER_NAME_CHECKED(FActorLayer, Name) }))
466 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, static_cast<UObject*>(ClusterActor), static_cast<UObject*>(AltActor), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, OuterViewportHideList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, Actors) }))
471 Вызывает PROPAGATION_TEST_SIMPLE(ClusterNode, 42, 17, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, WindowRect), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationRectangle, X) }))
475 Вызывает PROPAGATION_TEST_SIMPLE(Viewport, 112.f, 87.f, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, RenderSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_RenderSettings, Overscan), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_Overscan, Right) }))
480 Вызывает Describe("AllViewportsOCIOConfiguration", [this, BeforeTestAction, bDoInstanceOverrideTest]() { PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, AllViewportsOCIOConfiguration) })); })
491 Вызывает Describe("PerViewportOCIOProfiles", [this, BeforeTestAction, bDoInstanceOverrideTest]() { BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, bIsEnabled) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); }); PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles) })); PROPAGATION_TEST_SIMPLE(ClusterConfig, FString("TestEntry"), FString("OverrideEntry"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, ApplyOCIOToObjects) })); })
526 Вызывает Describe("Lightcard.AllViewportsOCIOConfiguration", [this, BeforeTestAction, bDoInstanceOverrideTest]() { PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, AllViewportsOCIOConfiguration) })); })
539 Вызывает Describe("Lightcard.PerViewportOCIOProfiles", [this, BeforeTestAction, bDoInstanceOverrideTest]() { BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, bIsEnabled) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); }); PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles) })); PROPAGATION_TEST_SIMPLE(ClusterConfig, FString("TestEntry"), FString("OverrideEntry"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, ApplyOCIOToObjects) })); })
579 Вызывает Describe("EntireClusterColorGrading", [this, BeforeTestAction, bDoInstanceOverrideTest]() { BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, EntireClusterColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, bEnableEntireClusterColorGrading) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); TestTrue("Entire cluster color grading enabled on asset", AssetClusterConfig->StageSettings.EntireClusterColorGrading.bEnableEntireClusterColorGrading); TestTrue("Entire cluster color grading enabled on instance", InstancedClusterConfig->StageSettings.EntireClusterColorGrading.bEnableEntireClusterColorGrading); }); PROPAGATION_TEST_COLOR_GRADING_RENDERING_SETTINGS(ClusterConfig, StageSettings.EntireClusterColorGrading.ColorGradingSettings, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, EntireClusterColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, ColorGradingSettings) })); })
598 Вызывает Describe("PerViewportColorGrading", [this, BeforeTestAction, bDoInstanceOverrideTest]() { BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEnabled) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); TestTrue("Entire cluster color grading enabled on asset", AssetClusterConfig->StageSettings.PerViewportColorGrading[0].bIsEnabled); TestTrue("Entire cluster color grading enabled on instance", InstancedClusterConfig->StageSettings.PerViewportColorGrading[0].bIsEnabled); }); PROPAGATION_TEST_COLOR_GRADING_RENDERING_SETTINGS(ClusterConfig, StageSettings.PerViewportColorGrading[0].ColorGradingSettings, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ColorGradingSettings) })); PROPAGATION_TEST_SIMPLE_NO_INSTANCE_OVERRIDE(ClusterConfig, false, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEntireClusterEnabled) })); PROPAGATION_TEST_SIMPLE(ClusterConfig, AssetViewport->GetName(), FString("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ApplyPostProcessToObjects) })); })
625 Вызывает Describe("Lightcard settings", [this, BeforeTestAction, bDoInstanceOverrideTest]() { BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, bEnable) }, true); TestTrue("Successfully enabled lightcard", bSuccessfullyEnabled); }); PROPAGATION_TEST_SIMPLE_NO_INSTANCE_OVERRIDE(ClusterConfig, false, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, bEnable) })); PROPAGATION_TEST_ENUM_NO_INSTANCE_OVERRIDE(ClusterConfig, EDisplayClusterConfigurationICVFX_LightcardRenderMode::Over, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, Blendingmode) })); PROPAGATION_TEST_SIMPLE(ClusterConfig, FName("TestName"), FName("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, ShowOnlyList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, ActorLayers), GET_MEMBER_NAME_CHECKED(FActorLayer, Name) })); PROPAGATION_TEST_SIMPLE(ClusterConfig, static_cast<UObject*>(ClusterActor), static_cast<UObject*>(AltActor), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, ShowOnlyList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, Actors) })); })
654 Вызывает Describe("Component propagation", [this, BeforeTestAction, bDoInstanceOverrideTest]() { BeforeEach([this]() { // Add a component to the CDO USCS_Node* NewNode = ClusterAsset->SimpleConstructionScript->CreateNode(UDisplayClusterXformComponent::StaticClass(), FName(TestComponentName)); FComponentAssetBrokerage::AssignAssetToComponent(NewNode->ComponentTemplate, ClusterAsset); AssetComponent = CastChecked<UDisplayClusterXformComponent>(NewNode->GetActualComponentTemplate(ClusterAsset->GetGeneratedClass())); ClusterAsset->SimpleConstructionScript->GetRootNodes()[0]->AddChildNode(NewNode); FKismetEditorUtilities::GenerateBlueprintSkeleton(ClusterAsset, true); FBlueprintEditorUtils::PostEditChangeBlueprintActors(ClusterAsset); InstancedComponent = ClusterActor->GetComponentByName<UDisplayClusterXformComponent>(TestComponentName); TestNotNull("Component exists on instance", InstancedComponent); TestNotNull("Component exists on asset", AssetComponent); }); It("should propagate component data", [this, BeforeTestAction, bDoInstanceOverrideTest]() { const FVector RelativeLocationOverride = FVector(-200.f, 325.f, 610.f); if (bDoInstanceOverrideTest) { InstancedComponent->SetRelativeLocation(RelativeLocationOverride); } // DisplayCluster utils for working with property handles don't play nice outside the context of the cluster config,
			// so instead we set the value manually here and force it to propagate
			const FVector OldRelativeLocation = AssetComponent->GetRelativeLocation();
			const FVector RelativeLocation = FVector(300.f, -150.f, 42.f);
			AssetComponent->SetRelativeLocation(RelativeLocation);

			const FProperty* Property = FindFProperty<FProperty>(UDisplayClusterXformComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
			TSet<USceneComponent*> UpdatedInstances;
			FComponentEditorUtils::PropagateDefaultValueChange(AssetComponent, Property, OldRelativeLocation, RelativeLocation, UpdatedInstances);

			BeforeTestAction();

			// Get the instanced component again in case BeforeTestAction invalidated the pointer
			InstancedComponent = ClusterActor->GetComponentByName<UDisplayClusterXformComponent>(TestComponentName);

			if (bDoInstanceOverrideTest)
			{
				TestEqual(TEXT("Set asset component's location"), AssetComponent->GetRelativeLocation(), RelativeLocation);
				TestEqual(TEXT("Did not propagate over overridden instance location"), InstancedComponent->GetRelativeLocation(), RelativeLocationOverride);
			}
			else
			{
				TestEqual(TEXT("Propagated asset component's location to instance"), InstancedComponent->GetRelativeLocation(), RelativeLocation); } }); })
```

<a id="sym-811546"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621902

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 481 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621902()
```

Лямбда AST · строки 481–488

```
480 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
482 Вызывает PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, AllViewportsOCIOConfiguration) }))
```

<a id="sym-811547"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621a02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 492 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621a02()
```

Лямбда AST · строки 492–521

```
491 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
493 Вызывает BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, bIsEnabled) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); })
507 Вызывает PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles) }))
514 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, FString("TestEntry"), FString("OverrideEntry"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, ApplyOCIOToObjects) }))
```

<a id="sym-811548"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621a02::__anon93346e621b02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 494 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621a02::__anon93346e621b02()
```

Лямбда AST · строки 494–505

```
493 Захват лямбды — [this]
495 Объявляет — const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, ViewportOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_ViewportOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, bIsEnabled) }, true);
504 Вызывает TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled)
```

<a id="sym-811549"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621c02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 527 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621c02()
```

Лямбда AST · строки 527–536

```
526 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
528 Вызывает PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, AllViewportsOCIOConfiguration) }))
```

<a id="sym-811550"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621d02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 540 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621d02()
```

Лямбда AST · строки 540–575

```
539 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
541 Вызывает BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, bIsEnabled) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); })
557 Вызывает PROPAGATION_TEST_OCIO_CONFIG(ClusterConfig, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles) }))
566 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, FString("TestEntry"), FString("OverrideEntry"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, ApplyOCIOToObjects) }))
```

<a id="sym-811551"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621d02::__anon93346e621e02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 542 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621d02::__anon93346e621e02()
```

Лямбда AST · строки 542–555

```
541 Захват лямбды — [this]
543 Объявляет — const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, LightcardOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardOCIO, CustomOCIO), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardCustomOCIO, PerViewportOCIOProfiles), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationOCIOProfile, bIsEnabled) }, true);
554 Вызывает TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled)
```

<a id="sym-811552"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621f02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 580 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621f02()
```

Лямбда AST · строки 580–595

```
579 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
581 Вызывает BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, EntireClusterColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, bEnableEntireClusterColorGrading) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); TestTrue("Entire cluster color grading enabled on asset", AssetClusterConfig->StageSettings.EntireClusterColorGrading.bEnableEntireClusterColorGrading); TestTrue("Entire cluster color grading enabled on instance", InstancedClusterConfig->StageSettings.EntireClusterColorGrading.bEnableEntireClusterColorGrading); })
592 Вызывает PROPAGATION_TEST_COLOR_GRADING_RENDERING_SETTINGS(ClusterConfig, StageSettings.EntireClusterColorGrading.ColorGradingSettings, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, EntireClusterColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, ColorGradingSettings) }))
```

<a id="sym-811553"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621f02::__anon93346e622002

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 582 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e621f02::__anon93346e622002()
```

Лямбда AST · строки 582–590

```
581 Захват лямбды — [this]
583 Объявляет — const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, EntireClusterColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, bEnableEntireClusterColorGrading) }, true);
587 Вызывает TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled)
588 Вызывает TestTrue("Entire cluster color grading enabled on asset", AssetClusterConfig->StageSettings.EntireClusterColorGrading.bEnableEntireClusterColorGrading)
589 Вызывает TestTrue("Entire cluster color grading enabled on instance", InstancedClusterConfig->StageSettings.EntireClusterColorGrading.bEnableEntireClusterColorGrading)
```

<a id="sym-811554"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622102

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 599 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622102()
```

Лямбда AST · строки 599–622

```
598 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
600 Вызывает BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEnabled) }, true); TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled); TestTrue("Entire cluster color grading enabled on asset", AssetClusterConfig->StageSettings.PerViewportColorGrading[0].bIsEnabled); TestTrue("Entire cluster color grading enabled on instance", InstancedClusterConfig->StageSettings.PerViewportColorGrading[0].bIsEnabled); })
611 Вызывает PROPAGATION_TEST_COLOR_GRADING_RENDERING_SETTINGS(ClusterConfig, StageSettings.PerViewportColorGrading[0].ColorGradingSettings, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ColorGradingSettings) }))
615 Вызывает PROPAGATION_TEST_SIMPLE_NO_INSTANCE_OVERRIDE(ClusterConfig, false, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEntireClusterEnabled) }))
619 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, AssetViewport->GetName(), FString("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ApplyPostProcessToObjects) }))
```

<a id="sym-811555"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622102::__anon93346e622202

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 601 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622102::__anon93346e622202()
```

Лямбда AST · строки 601–609

```
600 Захват лямбды — [this]
602 Объявляет — const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, PerViewportColorGrading), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEnabled) }, true);
606 Вызывает TestTrue("Successfully enabled OCIO profile", bSuccessfullyEnabled)
607 Вызывает TestTrue("Entire cluster color grading enabled on asset", AssetClusterConfig->StageSettings.PerViewportColorGrading[0].bIsEnabled)
608 Вызывает TestTrue("Entire cluster color grading enabled on instance", InstancedClusterConfig->StageSettings.PerViewportColorGrading[0].bIsEnabled)
```

<a id="sym-811556"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622302

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 626 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622302()
```

Лямбда AST · строки 626–652

```
625 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
627 Вызывает BeforeEach([this]() { const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, bEnable) }, true); TestTrue("Successfully enabled lightcard", bSuccessfullyEnabled); })
636 Вызывает PROPAGATION_TEST_SIMPLE_NO_INSTANCE_OVERRIDE(ClusterConfig, false, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, bEnable) }))
640 Вызывает PROPAGATION_TEST_ENUM_NO_INSTANCE_OVERRIDE(ClusterConfig, EDisplayClusterConfigurationICVFX_LightcardRenderMode::Over, TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, Blendingmode) }))
644 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, FName("TestName"), FName("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, ShowOnlyList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, ActorLayers), GET_MEMBER_NAME_CHECKED(FActorLayer, Name) }))
649 Вызывает PROPAGATION_TEST_SIMPLE(ClusterConfig, static_cast<UObject*>(ClusterActor), static_cast<UObject*>(AltActor), TArray({ GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, ShowOnlyList), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_VisibilityList, Actors) }))
```

<a id="sym-811557"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622302::__anon93346e622402

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 628 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622302::__anon93346e622402()
```

Лямбда AST · строки 628–634

```
627 Захват лямбды — [this]
629 Объявляет — const bool bSuccessfullyEnabled = DisplayClusterTestUtils::SetBlueprintPropertyValue(AssetClusterConfig, ClusterAsset, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, Lightcard), GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_LightcardSettings, bEnable) }, true);
633 Вызывает TestTrue("Successfully enabled lightcard", bSuccessfullyEnabled)
```

<a id="sym-811558"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622502

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 655 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622502()
```

Лямбда AST · строки 655–707

```
654 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
656 Вызывает BeforeEach([this]() { // Add a component to the CDO USCS_Node* NewNode = ClusterAsset->SimpleConstructionScript->CreateNode(UDisplayClusterXformComponent::StaticClass(), FName(TestComponentName)); FComponentAssetBrokerage::AssignAssetToComponent(NewNode->ComponentTemplate, ClusterAsset); AssetComponent = CastChecked<UDisplayClusterXformComponent>(NewNode->GetActualComponentTemplate(ClusterAsset->GetGeneratedClass())); ClusterAsset->SimpleConstructionScript->GetRootNodes()[0]->AddChildNode(NewNode); FKismetEditorUtilities::GenerateBlueprintSkeleton(ClusterAsset, true); FBlueprintEditorUtils::PostEditChangeBlueprintActors(ClusterAsset); InstancedComponent = ClusterActor->GetComponentByName<UDisplayClusterXformComponent>(TestComponentName); TestNotNull("Component exists on instance", InstancedComponent); TestNotNull("Component exists on asset", AssetComponent); })
674 Вызывает It("should propagate component data", [this, BeforeTestAction, bDoInstanceOverrideTest]() { const FVector RelativeLocationOverride = FVector(-200.f, 325.f, 610.f); if (bDoInstanceOverrideTest) { InstancedComponent->SetRelativeLocation(RelativeLocationOverride); } // DisplayCluster utils for working with property handles don't play nice outside the context of the cluster config,
			// so instead we set the value manually here and force it to propagate
			const FVector OldRelativeLocation = AssetComponent->GetRelativeLocation();
			const FVector RelativeLocation = FVector(300.f, -150.f, 42.f);
			AssetComponent->SetRelativeLocation(RelativeLocation);

			const FProperty* Property = FindFProperty<FProperty>(UDisplayClusterXformComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
			TSet<USceneComponent*> UpdatedInstances;
			FComponentEditorUtils::PropagateDefaultValueChange(AssetComponent, Property, OldRelativeLocation, RelativeLocation, UpdatedInstances);

			BeforeTestAction();

			// Get the instanced component again in case BeforeTestAction invalidated the pointer
			InstancedComponent = ClusterActor->GetComponentByName<UDisplayClusterXformComponent>(TestComponentName);

			if (bDoInstanceOverrideTest)
			{
				TestEqual(TEXT("Set asset component's location"), AssetComponent->GetRelativeLocation(), RelativeLocation);
				TestEqual(TEXT("Did not propagate over overridden instance location"), InstancedComponent->GetRelativeLocation(), RelativeLocationOverride);
			}
			else
			{
				TestEqual(TEXT("Propagated asset component's location to instance"), InstancedComponent->GetRelativeLocation(), RelativeLocation); } })
```

<a id="sym-811559"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622502::__anon93346e622602

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 657 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622502::__anon93346e622602()
```

Лямбда AST · строки 657–672

```
656 Захват лямбды — [this]
659 Объявляет — USCS_Node* NewNode = ClusterAsset->SimpleConstructionScript->CreateNode(UDisplayClusterXformComponent::StaticClass(), FName(TestComponentName));
660 Вызывает FComponentAssetBrokerage::AssignAssetToComponent(NewNode->ComponentTemplate, ClusterAsset)
662 Записывает в AssetComponent значение CastChecked<UDisplayClusterXformComponent>(NewNode->GetActualComponentTemplate(ClusterAsset->GetGeneratedClass()))
663 Вызывает ClusterAsset->SimpleConstructionScript->GetRootNodes()[0]->AddChildNode(NewNode)
665 Вызывает FKismetEditorUtilities::GenerateBlueprintSkeleton(ClusterAsset, true)
666 Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(ClusterAsset)
668 Записывает в InstancedComponent значение ClusterActor->GetComponentByName<UDisplayClusterXformComponent>(TestComponentName)
670 Вызывает TestNotNull("Component exists on instance", InstancedComponent)
671 Вызывает TestNotNull("Component exists on asset", AssetComponent)
```

<a id="sym-811560"></a>

## FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622502::__anon93346e622702

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 675 · function

```
FDisplayClusterSpec::RegisterPropertyPropagationTests::__anon93346e622502::__anon93346e622702()
```

Лямбда AST · строки 675–706

```
674 Захват лямбды — [this, BeforeTestAction, bDoInstanceOverrideTest]
676 Объявляет — const FVector RelativeLocationOverride = FVector(-200.f, 325.f, 610.f);
677 Если (bDoInstanceOverrideTest)
679   Вызывает InstancedComponent->SetRelativeLocation(RelativeLocationOverride)
684 Объявляет — const FVector OldRelativeLocation = AssetComponent->GetRelativeLocation();
685 Объявляет — const FVector RelativeLocation = FVector(300.f, -150.f, 42.f);
686 Вызывает AssetComponent->SetRelativeLocation(RelativeLocation)
688 Объявляет — const FProperty* Property = FindFProperty<FProperty>(UDisplayClusterXformComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
689 Объявляет — TSet<USceneComponent*> UpdatedInstances;
690 Вызывает FComponentEditorUtils::PropagateDefaultValueChange(AssetComponent, Property, OldRelativeLocation, RelativeLocation, UpdatedInstances)
692 Вызывает BeforeTestAction()
695 Записывает в InstancedComponent значение ClusterActor->GetComponentByName<UDisplayClusterXformComponent>(TestComponentName)
697 Если (bDoInstanceOverrideTest)
699   Вызывает TestEqual(TEXT("Set asset component's location"), AssetComponent->GetRelativeLocation(), RelativeLocation)
700   Вызывает TestEqual(TEXT("Did not propagate over overridden instance location"), InstancedComponent->GetRelativeLocation(), RelativeLocationOverride)
702 Иначе
704   Вызывает TestEqual(TEXT("Propagated asset component's location to instance"), InstancedComponent->GetRelativeLocation(), RelativeLocation)
```

<a id="sym-811561"></a>

## FDisplayClusterSpec::RegisterPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 710 · function

```
void FDisplayClusterSpec::RegisterPropagationTests(TFunction<void ()> BeforeTestAction)
```

AST · строки 710–759

```
712 Вызывает RegisterPropertyPropagationTests(false, BeforeTestAction)
714 Вызывает It("should propagate a new cluster node", [this, BeforeTestAction]() { DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster); BeforeTestAction(); if (TestEqual(TEXT("Both nodes are present in asset's cluster"), AssetRootCluster->Nodes.Num(), 2)) { for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes) { TestNotNull(TEXT("All asset nodes are valid"), ToRawPtr(Pair.Value)); } } if (TestEqual(TEXT("Both nodes are present in instanced cluster"), InstancedRootCluster->Nodes.Num(), 2)) { for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes) { TestNotNull(TEXT("All instance nodes are valid"), ToRawPtr(Pair.Value)); } } })
737 Вызывает It("should propagate a new viewport", [this, BeforeTestAction]() { DisplayClusterTestUtils::AddViewportToClusterNode(ClusterAsset, AssetClusterNode); BeforeTestAction(); if (TestEqual(TEXT("Both viewports are present in asset's node"), AssetClusterNode->Viewports.Num(), 2)) { for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Pair : AssetClusterNode->Viewports) { TestNotNull(TEXT("All asset viewports are valid"), ToRawPtr(Pair.Value)); } } if (TestEqual(TEXT("Both viewports are present in instanced node"), InstancedClusterNode->Viewports.Num(), 2)) { for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Pair : AssetClusterNode->Viewports) { TestNotNull(TEXT("All instanced viewports are valid"), ToRawPtr(Pair.Value)); } } })
```

<a id="sym-811562"></a>

## FDisplayClusterSpec::RegisterPropagationTests::__anon93346e622802

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 715 · function

```
FDisplayClusterSpec::RegisterPropagationTests::__anon93346e622802()
```

Лямбда AST · строки 715–735

```
714 Захват лямбды — [this, BeforeTestAction]
716 Вызывает DisplayClusterTestUtils::AddClusterNodeToCluster(ClusterAsset, AssetRootCluster)
718 Вызывает BeforeTestAction()
720 Если (TestEqual(TEXT("Both nodes are present in asset's cluster"), AssetRootCluster->Nodes.Num(), 2))
722   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes)
724     Вызывает TestNotNull(TEXT("All asset nodes are valid"), ToRawPtr(Pair.Value))
728 Если (TestEqual(TEXT("Both nodes are present in instanced cluster"), InstancedRootCluster->Nodes.Num(), 2))
730   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Pair : AssetRootCluster->Nodes)
732     Вызывает TestNotNull(TEXT("All instance nodes are valid"), ToRawPtr(Pair.Value))
```

<a id="sym-811563"></a>

## FDisplayClusterSpec::RegisterPropagationTests::__anon93346e622902

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 738 · function

```
FDisplayClusterSpec::RegisterPropagationTests::__anon93346e622902()
```

Лямбда AST · строки 738–758

```
737 Захват лямбды — [this, BeforeTestAction]
739 Вызывает DisplayClusterTestUtils::AddViewportToClusterNode(ClusterAsset, AssetClusterNode)
741 Вызывает BeforeTestAction()
743 Если (TestEqual(TEXT("Both viewports are present in asset's node"), AssetClusterNode->Viewports.Num(), 2))
745   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Pair : AssetClusterNode->Viewports)
747     Вызывает TestNotNull(TEXT("All asset viewports are valid"), ToRawPtr(Pair.Value))
751 Если (TestEqual(TEXT("Both viewports are present in instanced node"), InstancedClusterNode->Viewports.Num(), 2))
753   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Pair : AssetClusterNode->Viewports)
755     Вызывает TestNotNull(TEXT("All instanced viewports are valid"), ToRawPtr(Pair.Value))
```

<a id="sym-811564"></a>

## FDisplayClusterSpec::DoPropertyPropagationTest

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 766 · function

```
void FDisplayClusterSpec::DoPropertyPropagationTest(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,TFunction<ValueType ()> AssetValueFn,TFunction<ValueType ()> InstanceValueFn,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,TFunction<void (OwnerType *)> EnableFunc,bool bDoInstanceOverrideTest,bool bAllowInstanceOverrideTest)
```

AST · строки 766–868

```
770 Если (bDoInstanceOverrideTest && !bAllowInstanceOverrideTest)
772   Завершает вызов без значения
775 Объявляет — FString CombinedFieldName = FieldNames[0].ToString();
776 Цикл — for (int i = 1; i < FieldNames.Num(); ++i)
779   Обновляет CombinedFieldName операцией += с "->" + FieldNames[i].ToString()
782 Объявляет — const FString ItDescription = FString("should propagate " + OwnerName + "'s " + CombinedFieldName + " from asset to instance");
784 Вызывает It(*ItDescription, [this, AssetOwnerAccessor, InstancedOwnerAccessor, AssetValueFn, InstanceValueFn, FieldNames, BeforeTestAction, EnableFunc, bDoInstanceOverrideTest] { OwnerType* AssetOwner = AssetOwnerAccessor(); OwnerType* InstancedOwner = InstancedOwnerAccessor(); if (!(TestNotNull(TEXT("Asset owner exists"), AssetOwner) && TestNotNull(TEXT("Instanced owner exists"), InstancedOwner))) { return; } if (bDoInstanceOverrideTest) { if (EnableFunc) { EnableFunc(InstancedOwner); } // Confirm that the values aren't already the same since this wouldn't trigger propagation in the first place HandleOverrideType PrevInstanceValue; DisplayClusterTestUtils::GetBlueprintPropertyValue(InstancedOwner, FieldNames, PrevInstanceValue); const ValueType NewInstanceValue = InstanceValueFn(); if (!TestNotEqual("Test value for instance must not equal default value", static_cast<HandleOverrideType>(NewInstanceValue), PrevInstanceValue)) { return; } // We want to test that the value does *NOT* propagate when the instanced value already has an override, so // set the value on the instance first. const bool bWasSetOnInstance = DisplayClusterTestUtils::SetBlueprintPropertyValue<HandleOverrideType>(InstancedOwnerAccessor(), nullptr, FieldNames, static_cast<HandleOverrideType>(NewInstanceValue)); if (!TestTrue(TEXT("Successfully set property value on instance"), bWasSetOnInstance)) { return; } } // Enable value on asset if necessary if (EnableFunc) { EnableFunc(AssetOwner); // We can't access edit condition properties through a PropertyHandle, so instead, make sure we trigger the
			// code path for changing this as a Blueprint property. This will notify the instance that it should be
			// updated.
			ClusterAsset->MarkPackageDirty();
			FBlueprintEditorUtils::PostEditChangeBlueprintActors(ClusterAsset);
		}

		// Confirm that the values aren't already the same since this wouldn't trigger propagation in the first place
		HandleOverrideType PrevAssetValue;
		DisplayClusterTestUtils::GetBlueprintPropertyValue(AssetOwner, FieldNames, PrevAssetValue);
		const ValueType NewAssetValue = AssetValueFn();
		if (!TestNotEqual("Test value for asset must not equal default value", static_cast<HandleOverrideType>(NewAssetValue), PrevAssetValue))
		{
			return;
		}
	
		// Set the value on the asset
		const bool bWasSetOnAsset = DisplayClusterTestUtils::SetBlueprintPropertyValue<HandleOverrideType>(AssetOwner,
			ClusterAsset, FieldNames, static_cast<HandleOverrideType>(NewAssetValue));
			
		if (TestTrue(TEXT("Successfully set property value on asset"), bWasSetOnAsset))
		{
			BeforeTestAction();

			// Get the instanced owner again in case it was changed by e.g. reinstancing
			InstancedOwner = InstancedOwnerAccessor();
			
			HandleOverrideType AssetValue, InstanceValue;
			TestTrue(TEXT("Succesfully retrieved asset value"), DisplayClusterTestUtils::GetBlueprintPropertyValue(AssetOwner, FieldNames, AssetValue));
			TestTrue(TEXT("Succesfully retrieved instanced value"), DisplayClusterTestUtils::GetBlueprintPropertyValue(InstancedOwner, FieldNames, InstanceValue));

			if (bDoInstanceOverrideTest)
			{
				TestEqual(TEXT("Asset's value matches expected value"), AssetValue, static_cast<HandleOverrideType>(AssetValueFn()));
				TestEqual(TEXT("Instance's value was not changed"), InstanceValue, static_cast<HandleOverrideType>(InstanceValueFn()));
			}
			else
			{
				TestEqual(TEXT("Instance's value matches asset's"), InstanceValue, AssetValue); } } })
```

<a id="sym-811565"></a>

## FDisplayClusterSpec::DoPropertyPropagationTest::__anon93346e622a02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 785 · function

```
FDisplayClusterSpec::DoPropertyPropagationTest::__anon93346e622a02
```

Лямбда AST · строки 785–867

```
784 Захват лямбды — [this, AssetOwnerAccessor, InstancedOwnerAccessor, AssetValueFn, InstanceValueFn, FieldNames, BeforeTestAction, EnableFunc, bDoInstanceOverrideTest]
786 Объявляет — OwnerType* AssetOwner = AssetOwnerAccessor();
787 Объявляет — OwnerType* InstancedOwner = InstancedOwnerAccessor();
789 Если (!(TestNotNull(TEXT("Asset owner exists"), AssetOwner) && TestNotNull(TEXT("Instanced owner exists"), InstancedOwner)))
791   Завершает вызов без значения
794 Если (bDoInstanceOverrideTest)
796   Если (EnableFunc)
798     Вызывает EnableFunc(InstancedOwner)
802   Объявляет — HandleOverrideType PrevInstanceValue;
803   Вызывает DisplayClusterTestUtils::GetBlueprintPropertyValue(InstancedOwner, FieldNames, PrevInstanceValue)
804   Объявляет — const ValueType NewInstanceValue = InstanceValueFn();
805   Если (!TestNotEqual("Test value for instance must not equal default value", static_cast<HandleOverrideType>(NewInstanceValue), PrevInstanceValue))
807     Завершает вызов без значения
812   Объявляет — const bool bWasSetOnInstance = DisplayClusterTestUtils::SetBlueprintPropertyValue<HandleOverrideType>(InstancedOwnerAccessor(), nullptr, FieldNames, static_cast<HandleOverrideType>(NewInstanceValue));
815   Если (!TestTrue(TEXT("Successfully set property value on instance"), bWasSetOnInstance))
817     Завершает вызов без значения
822 Если (EnableFunc)
824   Вызывает EnableFunc(AssetOwner)
829   Вызывает ClusterAsset->MarkPackageDirty()
830   Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(ClusterAsset)
834 Объявляет — HandleOverrideType PrevAssetValue;
835 Вызывает DisplayClusterTestUtils::GetBlueprintPropertyValue(AssetOwner, FieldNames, PrevAssetValue)
836 Объявляет — const ValueType NewAssetValue = AssetValueFn();
837 Если (!TestNotEqual("Test value for asset must not equal default value", static_cast<HandleOverrideType>(NewAssetValue), PrevAssetValue))
839   Завершает вызов без значения
843 Объявляет — const bool bWasSetOnAsset = DisplayClusterTestUtils::SetBlueprintPropertyValue<HandleOverrideType>(AssetOwner, ClusterAsset, FieldNames, static_cast<HandleOverrideType>(NewAssetValue));
846 Если (TestTrue(TEXT("Successfully set property value on asset"), bWasSetOnAsset))
848   Вызывает BeforeTestAction()
851   Записывает в InstancedOwner значение InstancedOwnerAccessor()
853   Объявляет — HandleOverrideType AssetValue, InstanceValue;
854   Вызывает TestTrue(TEXT("Succesfully retrieved asset value"), DisplayClusterTestUtils::GetBlueprintPropertyValue(AssetOwner, FieldNames, AssetValue))
855   Вызывает TestTrue(TEXT("Succesfully retrieved instanced value"), DisplayClusterTestUtils::GetBlueprintPropertyValue(InstancedOwner, FieldNames, InstanceValue))
857   Если (bDoInstanceOverrideTest)
859     Вызывает TestEqual(TEXT("Asset's value matches expected value"), AssetValue, static_cast<HandleOverrideType>(AssetValueFn()))
860     Вызывает TestEqual(TEXT("Instance's value was not changed"), InstanceValue, static_cast<HandleOverrideType>(InstanceValueFn()))
862   Иначе
864     Вызывает TestEqual(TEXT("Instance's value matches asset's"), InstanceValue, AssetValue)
```

<a id="sym-811566"></a>

## FDisplayClusterSpec::DoColorGradingSettingsPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 871 · function

```
void FDisplayClusterSpec::DoColorGradingSettingsPropagationTests(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,TFunction<FDisplayClusterConfigurationViewport_ColorGradingSettings * (OwnerType *)> AssetSettingsAccessor,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,bool bDoInstanceOverrideTest)
```

AST · строки 871–902

```
875 Операция — #define COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(VECTOR_NAME) \ { \ TArray<FName> SubFieldNames = FieldNames; \ SubFieldNames.Add(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, VECTOR_NAME)); \ \ DoPropertyPropagationTest<OwnerType, FVector4>( \ AssetOwnerAccessor, \ InstancedOwnerAccessor, \ []() { return FVector4(0.5f, 0.1f, 0.9f, 0.4f); }, \ []() { return FVector4(0.2f, 0.9f, 0.3f, 0.6f); }, \ OwnerName, \ SubFieldNames, \ BeforeTestAction, \ [AssetSettingsAccessor] (OwnerType* Owner) { AssetSettingsAccessor(Owner)->bOverride_ ## VECTOR_NAME = true; }, \ bDoInstanceOverrideTest, \ true); \ }
893 Объявляет — const FString GroupName = FString::Printf(TEXT("Color grading settings (%s)"), *FieldNames.Last().ToString());
894 Вызывает Describe(*GroupName, [this, FieldNames, BeforeTestAction, AssetOwnerAccessor, InstancedOwnerAccessor, AssetSettingsAccessor, OwnerName, bDoInstanceOverrideTest] { COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Saturation); COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Contrast); COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Gamma); COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Gain); COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Offset); })
```

<a id="sym-811567"></a>

## FDisplayClusterSpec::DoColorGradingSettingsPropagationTests::__anon93346e622b02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 895 · function

```
FDisplayClusterSpec::DoColorGradingSettingsPropagationTests::__anon93346e622b02
```

Лямбда AST · строки 895–901

```
894 Захват лямбды — [this, FieldNames, BeforeTestAction, AssetOwnerAccessor, InstancedOwnerAccessor, AssetSettingsAccessor, OwnerName, bDoInstanceOverrideTest]
896 Вызывает COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Saturation)
897 Вызывает COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Contrast)
898 Вызывает COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Gamma)
899 Вызывает COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Gain)
900 Вызывает COLOR_GRADING_SETTINGS_VECTOR_TEST_INTERNAL(Offset)
```

<a id="sym-811568"></a>

## FDisplayClusterSpec::DoColorGradingRenderingSettingsPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 905 · function

```
void FDisplayClusterSpec::DoColorGradingRenderingSettingsPropagationTests(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,TFunction<FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings * (OwnerType *)> AssetSettingsAccessor,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,bool bDoInstanceOverrideTest)
```

AST · строки 905–975

```
909 Операция — #define COLOR_GRADING_RENDERING_SETTINGS_SETTINGS_TEST_INTERNAL(SETTINGS_NAME) \ { \ TArray<FName> SETTINGS_NAME ## FieldNames = FieldNames; \ SETTINGS_NAME ## FieldNames.Add(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, SETTINGS_NAME)); \ \ DoColorGradingSettingsPropagationTests<OwnerType>( \ AssetOwnerAccessor, \ InstancedOwnerAccessor, \ [AssetSettingsAccessor](OwnerType* Owner) { return &AssetSettingsAccessor(Owner)->SETTINGS_NAME; }, \ OwnerName, \ SETTINGS_NAME ## FieldNames, \ BeforeTestAction, \ bDoInstanceOverrideTest); \ }
924 Операция — #define COLOR_GRADING_RENDERING_SETTINGS_TEST_INTERNAL(OWNER_TYPE, ASSET_VALUE, INSTANCE_VALUE, FIELD_NAME) \ { \ TArray<FName> SubFieldNames = FieldNames; \ SubFieldNames.Add(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, FIELD_NAME)); \ \ DoPropertyPropagationTest<OWNER_TYPE, decltype(ASSET_VALUE)>( \ AssetOwnerAccessor, \ InstancedOwnerAccessor, \ []() { return ASSET_VALUE; }, \ []() { return INSTANCE_VALUE; }, \ OwnerName, \ SubFieldNames, \ BeforeTestAction, \ [AssetSettingsAccessor] (OwnerType* Owner) { AssetSettingsAccessor(Owner)->bOverride_ ## FIELD_NAME = true; }, \ bDoInstanceOverrideTest, \ true); \ }
942 Операция — #define COLOR_GRADING_RENDERING_SETTINGS_MISC_TEST_INTERNAL(OWNER_TYPE, ASSET_VALUE, INSTANCE_VALUE, FIELD_NAME) \ { \ TArray<FName> SubFieldNames = FieldNames; \ SubFieldNames.Append({ \ GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, Misc), \ GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, FIELD_NAME) \ }); \ \ DoPropertyPropagationTest<OWNER_TYPE, decltype(ASSET_VALUE)>( \ AssetOwnerAccessor, \ InstancedOwnerAccessor, \ []() { return ASSET_VALUE; }, \ []() { return INSTANCE_VALUE; }, \ OwnerName, \ SubFieldNames, \ BeforeTestAction, \ [AssetSettingsAccessor] (OwnerType* Owner) { AssetSettingsAccessor(Owner)->Misc.bOverride_ ## FIELD_NAME = true; }, \ bDoInstanceOverrideTest, \ true); \ }
963 Вызывает COLOR_GRADING_RENDERING_SETTINGS_SETTINGS_TEST_INTERNAL(Global)
964 Вызывает COLOR_GRADING_RENDERING_SETTINGS_SETTINGS_TEST_INTERNAL(Shadows)
965 Вызывает COLOR_GRADING_RENDERING_SETTINGS_SETTINGS_TEST_INTERNAL(Midtones)
966 Вызывает COLOR_GRADING_RENDERING_SETTINGS_SETTINGS_TEST_INTERNAL(Highlights)
968 Вызывает COLOR_GRADING_RENDERING_SETTINGS_TEST_INTERNAL(UDisplayClusterConfigurationData, 13.7f, 11.5f, AutoExposureBias)
969 Вызывает COLOR_GRADING_RENDERING_SETTINGS_TEST_INTERNAL(UDisplayClusterConfigurationData, 0.78f, 0.6f, ColorCorrectionShadowsMax)
970 Вызывает COLOR_GRADING_RENDERING_SETTINGS_TEST_INTERNAL(UDisplayClusterConfigurationData, -0.34f, -0.2f, ColorCorrectionHighlightsMin)
971 Вызывает COLOR_GRADING_RENDERING_SETTINGS_TEST_INTERNAL(UDisplayClusterConfigurationData, 1.34f, 3.2f, ColorCorrectionHighlightsMax)
972 Вызывает COLOR_GRADING_RENDERING_SETTINGS_MISC_TEST_INTERNAL(UDisplayClusterConfigurationData, 0.22f, 0.42f, BlueCorrection)
973 Вызывает COLOR_GRADING_RENDERING_SETTINGS_MISC_TEST_INTERNAL(UDisplayClusterConfigurationData, 0.67f, 0.45f, ExpandGamut)
974 Вызывает COLOR_GRADING_RENDERING_SETTINGS_MISC_TEST_INTERNAL(UDisplayClusterConfigurationData, FLinearColor(0.6f, 0.2f, 0.9f, 0.3f), FLinearColor(0.2f, 0.5f, 0.1f, 0.8f), SceneColorTint)
```

<a id="sym-811569"></a>

## FDisplayClusterSpec::DoOCIOConfigurationPropagationTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 978 · function

```
void FDisplayClusterSpec::DoOCIOConfigurationPropagationTests(TFunction<OwnerType * ()> AssetOwnerAccessor,TFunction<OwnerType * ()> InstancedOwnerAccessor,FString OwnerName,const TArray<FName> & FieldNames,TFunction<void ()> BeforeTestAction,bool bDoInstanceOverrideTest)
```

AST · строки 978–1033

```
981 Операция — #define OCIO_CONFIG_TEST_INTERNAL(ASSET_VALUE, INSTANCE_VALUE, APPENDED_FIELD_NAMES) \ { \ TArray<FName> SubFieldNames = FieldNames; \ SubFieldNames.Append(APPENDED_FIELD_NAMES); \ \ DoPropertyPropagationTest<OwnerType, decltype(ASSET_VALUE)>( \ AssetOwnerAccessor, \ InstancedOwnerAccessor, \ [this]() { return ASSET_VALUE; }, \ [this]() { return INSTANCE_VALUE; }, \ OwnerName, \ SubFieldNames, \ BeforeTestAction, \ nullptr, \ bDoInstanceOverrideTest, \ true); \ }
999 Вызывает BeforeEach([this]() { OCIOConfig = NewObject<UOpenColorIOConfiguration>(ClusterAsset->GetPackage(), FName("TestOCIOConfig"), RF_Transient | RF_Public); OCIOConfig->AddToRoot(); FAssetRegistryModule::AssetCreated(OCIOConfig.Get()); AltOCIOConfig = NewObject<UOpenColorIOConfiguration>(ClusterAsset->GetPackage(), FName("TestOCIOConfig"), RF_Transient | RF_Public); AltOCIOConfig->AddToRoot(); FAssetRegistryModule::AssetCreated(AltOCIOConfig.Get()); })
1010 Объявляет — const FString GroupName = FString::Printf(TEXT("Color grading settings (%s)"), *FieldNames.Last().ToString());
1011 Вызывает Describe(*GroupName, [this, FieldNames, BeforeTestAction, AssetOwnerAccessor, InstancedOwnerAccessor, OwnerName, bDoInstanceOverrideTest] { OCIO_CONFIG_TEST_INTERNAL(static_cast<UObject*>(OCIOConfig.Get()), static_cast<UObject*>(AltOCIOConfig.Get()), TArray({ GET_MEMBER_NAME_CHECKED(FOpenColorIODisplayConfiguration, ColorConfiguration), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, ConfigurationSource) })); OCIO_CONFIG_TEST_INTERNAL(FString("TestName"), FString("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(FOpenColorIODisplayConfiguration, ColorConfiguration), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, DestinationColorSpace), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorSpace, ColorSpaceName) })); OCIO_CONFIG_TEST_INTERNAL(FString("TestName"), FString("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(FOpenColorIODisplayConfiguration, ColorConfiguration), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, SourceColorSpace), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorSpace, ColorSpaceName) })); })
1025 Вызывает AfterEach([this]() { DisplayClusterTestUtils::CleanUpAsset(OCIOConfig.Get()); OCIOConfig.Reset(); DisplayClusterTestUtils::CleanUpAsset(AltOCIOConfig.Get()); AltOCIOConfig.Reset(); })
```

<a id="sym-811570"></a>

## FDisplayClusterSpec::DoOCIOConfigurationPropagationTests::__anon93346e622c02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1000 · function

```
FDisplayClusterSpec::DoOCIOConfigurationPropagationTests::__anon93346e622c02()
```

Лямбда AST · строки 1000–1008

```
999 Захват лямбды — [this]
1001 Записывает в OCIOConfig значение NewObject<UOpenColorIOConfiguration>(ClusterAsset->GetPackage(), FName("TestOCIOConfig"), RF_Transient | RF_Public)
1002 Вызывает OCIOConfig->AddToRoot()
1003 Вызывает FAssetRegistryModule::AssetCreated(OCIOConfig.Get())
1005 Записывает в AltOCIOConfig значение NewObject<UOpenColorIOConfiguration>(ClusterAsset->GetPackage(), FName("TestOCIOConfig"), RF_Transient | RF_Public)
1006 Вызывает AltOCIOConfig->AddToRoot()
1007 Вызывает FAssetRegistryModule::AssetCreated(AltOCIOConfig.Get())
```

<a id="sym-811571"></a>

## FDisplayClusterSpec::DoOCIOConfigurationPropagationTests::__anon93346e622d02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1012 · function

```
FDisplayClusterSpec::DoOCIOConfigurationPropagationTests::__anon93346e622d02
```

Лямбда AST · строки 1012–1023

```
1011 Захват лямбды — [this, FieldNames, BeforeTestAction, AssetOwnerAccessor, InstancedOwnerAccessor, OwnerName, bDoInstanceOverrideTest]
1013 Вызывает OCIO_CONFIG_TEST_INTERNAL(static_cast<UObject*>(OCIOConfig.Get()), static_cast<UObject*>(AltOCIOConfig.Get()), TArray({ GET_MEMBER_NAME_CHECKED(FOpenColorIODisplayConfiguration, ColorConfiguration), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, ConfigurationSource) }))
1016 Вызывает OCIO_CONFIG_TEST_INTERNAL(FString("TestName"), FString("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(FOpenColorIODisplayConfiguration, ColorConfiguration), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, DestinationColorSpace), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorSpace, ColorSpaceName) }))
1020 Вызывает OCIO_CONFIG_TEST_INTERNAL(FString("TestName"), FString("OverrideName"), TArray({ GET_MEMBER_NAME_CHECKED(FOpenColorIODisplayConfiguration, ColorConfiguration), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorConversionSettings, SourceColorSpace), GET_MEMBER_NAME_CHECKED(FOpenColorIOColorSpace, ColorSpaceName) }))
```

<a id="sym-811572"></a>

## FDisplayClusterSpec::DoOCIOConfigurationPropagationTests::__anon93346e622e02

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1026 · function

```
FDisplayClusterSpec::DoOCIOConfigurationPropagationTests::__anon93346e622e02()
```

Лямбда AST · строки 1026–1032

```
1025 Захват лямбды — [this]
1027 Вызывает DisplayClusterTestUtils::CleanUpAsset(OCIOConfig.Get())
1028 Вызывает OCIOConfig.Reset()
1030 Вызывает DisplayClusterTestUtils::CleanUpAsset(AltOCIOConfig.Get())
1031 Вызывает AltOCIOConfig.Reset()
```

<a id="sym-811573"></a>

## FDisplayClusterSpec::CacheAssetClusterNodeAndViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1039 · function

```
void FDisplayClusterSpec::CacheAssetClusterNodeAndViewport()
```

AST · строки 1039–1049

```
1041 Записывает в AssetViewport значение nullptr
1042 Записывает в AssetClusterNode значение AssetRootCluster->Nodes.FindChecked(TestNodeName)
1044 Если (TestNotNull(TEXT("Got valid cluster node for Asset data"), AssetClusterNode) && AssetClusterNode->Viewports.Num() > 0)
1046   Записывает в AssetViewport значение AssetClusterNode->Viewports.FindChecked(TestViewportName)
1047   Вызывает TestNotNull(TEXT("Got valid viewport for Asset data"), AssetViewport)
```

<a id="sym-811574"></a>

## FDisplayClusterSpec::CacheInstancedClusterPointers

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1051 · function

```
void FDisplayClusterSpec::CacheInstancedClusterPointers(bool bFindActor,bool bCacheTestNodeAndViewport)
```

AST · строки 1051–1097

```
1053 Если (bFindActor)
1057   Записывает в ClusterActor значение nullptr
1058   Цикл — for (TActorIterator<ADisplayClusterRootActor> It(World); It; ++It)
1060     Если (It->GetName() == TestActorName)
1062       Записывает в ClusterActor значение *It
1063       Выходит из ближайшего цикла или switch — break;
1068 Записывает в InstancedClusterConfig значение nullptr
1069 Записывает в InstancedRootCluster значение nullptr
1070 Записывает в InstancedClusterNode значение nullptr
1071 Записывает в InstancedViewport значение nullptr
1073 Если (TestNotNull(TEXT("Got valid cluster actor"), ClusterActor))
1076   Записывает в InstancedClusterConfig значение ClusterActor->GetConfigData()
1077   Если (TestNotNull(TEXT("Got valid config for instanced data"), InstancedClusterConfig))
1079     Записывает в InstancedRootCluster значение InstancedClusterConfig->Cluster
1081     Если (TestNotNull(TEXT("Got valid root cluster for instanced data"), InstancedRootCluster) && InstancedRootCluster->Nodes.Num() > 0)
1083       Если (bCacheTestNodeAndViewport)
1085         Записывает в InstancedClusterNode значение InstancedRootCluster->Nodes.FindChecked(TestNodeName)
1087         Если (TestNotNull(TEXT("Got valid cluster node for instanced data"), InstancedClusterNode) && InstancedClusterNode->Viewports.Num() > 0)
1089           Записывает в InstancedViewport значение InstancedClusterNode->Viewports.FindChecked(TestViewportName)
1091           Вызывает TestNotNull(TEXT("Got valid viewport for instanced data"), InstancedViewport)
```

<a id="sym-811575"></a>

## FDisplayClusterSpec::TriggerCustomPropagation

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1099 · function

```
void FDisplayClusterSpec::TriggerCustomPropagation()
```

AST · строки 1099–1107

```
1102 Объявляет — const bool bSuccess = DisplayClusterTestUtils::SetBlueprintPropertyValue(InstancedViewport, nullptr, { GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, RenderSettings), GET_MEMBER_NAME_CHECKED(FDisplayClusterViewport_RenderSettings, BufferRatio) }, 3.f);
1106 Вызывает TestTrue(TEXT("Successfully set BufferRatio value"), bSuccess)
```

<a id="sym-811576"></a>

## FDisplayClusterSpec::TestEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1110 · function

```
bool FDisplayClusterSpec::TestEqual(const TCHAR * What,T Actual,T Expected)
```

Возвращает результат FAutomationTestBase::TestEqual с аргументами What, Actual, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1110–1113

```
1112 Возвращает FAutomationTestBase::TestEqual(What, Actual, Expected)
```

<a id="sym-811577"></a>

## FDisplayClusterSpec::TestEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayCluster.spec.cpp, строка 1117 · function

```
bool FDisplayClusterSpec::TestEqual(const TCHAR * What,FVector4 Actual,FVector4 Expected)
```

AST · строки 1117–1126

```
1119 Объявляет — constexpr float Tolerance = KINDA_SMALL_NUMBER;
1120 Если (!Expected.Equals(Actual, Tolerance))
1122   Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s within tolerance %f."), What, *Expected.ToString(), *Actual.ToString(), Tolerance), 1)
1123   Возвращает false
1125 Возвращает true
```

<a id="sym-811578"></a>

## DisplayClusterTestUtils::CreateDisplayClusterAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 23 · function

```
UDisplayClusterBlueprint * DisplayClusterTestUtils::CreateDisplayClusterAsset()
```

AST · строки 23–74

```
25 Объявляет — UObject* Asset = nullptr;
26 Объявляет — UPackage* Package = nullptr;
28 Если (UDisplayClusterConfiguratorFactory* Factory = NewObject<UDisplayClusterConfiguratorFactory>())
30   Объявляет — const FString AssetName("NewClusterAsset");
31   Записывает в Package значение CreatePackage(*FString::Printf(TEXT("/Temp/%s"), *AssetName))
32   Если (Package)
34     Объявляет — constexpr EObjectFlags ObjectFlags = RF_Transient | RF_Public;
35     Записывает в Asset значение Factory->FactoryCreateNew(UDisplayClusterBlueprint::StaticClass(), Package, FName(*AssetName), ObjectFlags, nullptr, GWarn)
37     Если (Asset)
39       Вызывает FAssetRegistryModule::AssetCreated(Asset)
41     Иначе
43       Вызывает UE_LOGF(LogDisplayClusterTests, Error, "Failed to create asset")
46   Иначе
48     Вызывает UE_LOGF(LogDisplayClusterTests, Error, "Failed to create package")
51 Иначе
53   Вызывает UE_LOGF(LogDisplayClusterTests, Error, "Failed to create factory")
56 Объявляет — UDisplayClusterBlueprint* DisplayClusterBlueprint = Cast<UDisplayClusterBlueprint>(Asset);
57 Если (!DisplayClusterBlueprint)
61   Вызывает CleanUpPackage(Package)
63   Если (Asset)
65     Вызывает CleanUpAsset(Asset)
70 Вызывает Asset->AddToRoot()
71 Вызывает Package->AddToRoot()
73 Возвращает DisplayClusterBlueprint
```

<a id="sym-811579"></a>

## DisplayClusterTestUtils::AddClusterNodeToCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 76 · function

```
UDisplayClusterConfigurationClusterNode * DisplayClusterTestUtils::AddClusterNodeToCluster(UBlueprint * Blueprint,UDisplayClusterConfigurationCluster * RootCluster,FString Name,bool bCallPostEditChange)
```

AST · строки 76–95

```
78 Объявляет — UDisplayClusterConfigurationClusterNode* NodeTemplate = NewObject<UDisplayClusterConfigurationClusterNode>(Blueprint);
81 Вызывает NodeTemplate->SetFlags(RF_Transactional)
83 Объявляет — UDisplayClusterConfigurationClusterNode* NewNode = UE::DisplayClusterConfiguratorClusterUtils::AddClusterNodeToCluster(NodeTemplate, RootCluster, Name);
86 Вызывает NodeTemplate->MarkAsGarbage()
88 Если (bCallPostEditChange)
91   Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(Blueprint)
94 Возвращает NewNode
```

<a id="sym-811580"></a>

## DisplayClusterTestUtils::AddViewportToClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 97 · function

```
UDisplayClusterConfigurationViewport * DisplayClusterTestUtils::AddViewportToClusterNode(UBlueprint * Blueprint,UDisplayClusterConfigurationClusterNode * Node,FString Name,bool bCallPostEditChange)
```

AST · строки 97–116

```
99 Объявляет — UDisplayClusterConfigurationViewport* ViewportTemplate = NewObject<UDisplayClusterConfigurationViewport>(Blueprint);
102 Вызывает ViewportTemplate->SetFlags(RF_Transactional)
104 Объявляет — UDisplayClusterConfigurationViewport* NewViewport = UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode(ViewportTemplate, Node, Name);
107 Вызывает ViewportTemplate->MarkAsGarbage()
109 Если (bCallPostEditChange)
112   Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(Blueprint)
115 Возвращает NewViewport
```

<a id="sym-811581"></a>

## DisplayClusterTestUtils::CreateWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 118 · function

```
UWorld * DisplayClusterTestUtils::CreateWorld()
```

AST · строки 118–130

```
120 Объявляет — UWorld* World = UWorld::CreateWorld(EWorldType::Game, false, FName(TEXT("DisplayClusterTestWorld")));
122 Объявляет — UPackage* Package = World->GetPackage();
123 Вызывает Package->SetFlags(RF_Transient | RF_Public)
124 Вызывает Package->AddToRoot()
126 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(EWorldType::Game);
127 Вызывает WorldContext.SetCurrentWorld(World)
129 Возвращает World
```

<a id="sym-811582"></a>

## DisplayClusterTestUtils::CleanUpPackage

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 132 · function

```
void DisplayClusterTestUtils::CleanUpPackage(UPackage * Package)
```

AST · строки 132–150

```
134 Если (!Package)
136   Завершает вызов без значения
139 Вызывает Package->RemoveFromRoot()
141 Объявляет — TArray<UPackage*> PackagesToDelete;
142 Вызывает PackagesToDelete.Add(Package)
144 Вызывает GUnrealEd->GetPackageAutoSaver().OnPackagesDeleted(PackagesToDelete)
146 Вызывает Package->SetDirtyFlag(false)
149 Вызывает UPackageTools::UnloadPackages(PackagesToDelete)
```

<a id="sym-811583"></a>

## DisplayClusterTestUtils::CleanUpAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 152 · function

```
void DisplayClusterTestUtils::CleanUpAsset(UObject * Asset)
```

AST · строки 152–182

```
154 Если (!Asset)
156   Завершает вызов без значения
163 Вызывает FAutomationEditorCommonUtils::NullReferencesToObject(Asset)
164 Вызывает Asset->RemoveFromRoot()
166 Объявляет — UBlueprint* BlueprintObject = Cast<UBlueprint>(Asset);
167 Если (BlueprintObject && BlueprintObject->GeneratedClass && BlueprintObject->GeneratedClass->GetDefaultObject(false))
169   Объявляет — TArray<UObject*> InstancesToDelete;
170   Вызывает BlueprintObject->GeneratedClass->GetDefaultObject(false)->GetArchetypeInstances( InstancesToDelete )
172   Цикл — for (TArray<UObject*>::TConstIterator InstanceItr( InstancesToDelete ); InstanceItr; ++InstanceItr)
174     Объявляет — UObject* CurrentInstance = *InstanceItr;
175     Вызывает FAutomationEditorCommonUtils::NullReferencesToObject(CurrentInstance)
176     Вызывает CurrentInstance->MarkAsGarbage()
180 Вызывает Asset->MarkAsGarbage()
181 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-811584"></a>

## DisplayClusterTestUtils::CleanUpAssetAndPackage

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 184 · function

```
void DisplayClusterTestUtils::CleanUpAssetAndPackage(UObject * Asset)
```

AST · строки 184–195

```
186 Если (!Asset)
188   Завершает вызов без значения
191 Объявляет — UPackage* Package = Asset->GetPackage();
193 Вызывает CleanUpAsset(Asset)
194 Вызывает CleanUpPackage(Package)
```

<a id="sym-811585"></a>

## DisplayClusterTestUtils::CleanUpWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 197 · function

```
void DisplayClusterTestUtils::CleanUpWorld(UWorld * World)
```

AST · строки 197–208

```
199 Объявляет — UPackage* Package = World->GetPackage();
201 Вызывает World->RemoveFromRoot()
202 Вызывает GEngine->DestroyWorldContext(World)
203 Вызывает World->DestroyWorld(false)
204 Вызывает World->MarkAsGarbage()
205 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
207 Вызывает CleanUpPackage(Package)
```

<a id="sym-811586"></a>

## DisplayClusterTestUtils::GetPropertyViewAndHandleFromFieldNames

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.cpp, строка 210 · function

```
bool DisplayClusterTestUtils::GetPropertyViewAndHandleFromFieldNames(UObject * Owner,const TArray<FName> & FieldNames,bool bAllowAdd,TSharedPtr<ISinglePropertyView> & PropertyView,TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 210–282

```
212 Если (FieldNames.Num() == 0)
214   Возвращает false
218 Объявляет — const FSinglePropertyParams InitParams;
219 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
220 Записывает в PropertyView значение PropertyEditorModule.CreateSingleProperty( Owner, FieldNames[0], InitParams)
225 Если (!PropertyView.IsValid())
227   Возвращает false
230 Записывает в PropertyHandle значение PropertyView->GetPropertyHandle()
232 Если (!PropertyHandle.IsValid())
234   Возвращает false
238 Цикл — for (int i = 1; i < FieldNames.Num(); ++i)
240   Записывает в PropertyHandle значение PropertyHandle->GetChildHandle(FieldNames[i])
242   Если (!PropertyHandle.IsValid())
244     Возвращает false
247   Если (const TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray())
250     Объявляет — uint32 NumElements;
251     Если (!ArrayHandle->GetNumElements(NumElements))
253       Возвращает false
256     Если (NumElements == 0)
258       Если (!bAllowAdd)
261         Возвращает false
265       Если (ArrayHandle->AddItem() != FPropertyAccess::Success)
267         Возвращает false
272     Записывает в PropertyHandle значение PropertyHandle->GetChildHandle(0)
274     Если (!PropertyHandle.IsValid())
276       Возвращает false
281 Возвращает true
```

<a id="sym-811587"></a>

## DisplayClusterTestUtils::CreateDisplayClusterAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 26 · prototype

```
UDisplayClusterBlueprint * DisplayClusterTestUtils::CreateDisplayClusterAsset()
```

[Разбор связанной реализации](symbols-0812.md#sym-811578)

Комментарий исходника

```
Create a display cluster asset using a new UDisplayClusterConfiguratorFactory.
If the asset is invalid or not a UDisplayClusterBlueprint, the package will be immediately cleaned up.
```

<a id="sym-811588"></a>

## DisplayClusterTestUtils::AddClusterNodeToCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 32 · prototype

```
UDisplayClusterConfigurationClusterNode * DisplayClusterTestUtils::AddClusterNodeToCluster(UBlueprint * Blueprint,UDisplayClusterConfigurationCluster * RootCluster,FString Name="",bool bCallPostEditChange=true)
```

[Разбор связанной реализации](symbols-0812.md#sym-811579)

Комментарий исходника

```
Add a cluster node to a cluster asset. This will automatically create the template node and discard it when
finished.
```

<a id="sym-811589"></a>

## DisplayClusterTestUtils::AddViewportToClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 38 · prototype

```
UDisplayClusterConfigurationViewport * DisplayClusterTestUtils::AddViewportToClusterNode(UBlueprint * Blueprint,UDisplayClusterConfigurationClusterNode * Node,FString Name="",bool bCallPostEditChange=true)
```

[Разбор связанной реализации](symbols-0812.md#sym-811580)

Комментарий исходника

```
Add a viewport to a cluster asset. This will automatically create the template viewport and discard it when
finished.
```

<a id="sym-811590"></a>

## DisplayClusterTestUtils::CreateWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 43 · prototype

```
UWorld * DisplayClusterTestUtils::CreateWorld()
```

[Разбор связанной реализации](symbols-0812.md#sym-811581)

Комментарий исходника

```
Create a world and set it as the current world.
```

<a id="sym-811591"></a>

## DisplayClusterTestUtils::CleanUpPackage

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 48 · prototype

```
void DisplayClusterTestUtils::CleanUpPackage(UPackage * Package)
```

[Разбор связанной реализации](symbols-0812.md#sym-811582)

Комментарий исходника

```
Clean up a package that was created during a test.
```

<a id="sym-811592"></a>

## DisplayClusterTestUtils::CleanUpAsset

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 53 · prototype

```
void DisplayClusterTestUtils::CleanUpAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0812.md#sym-811583)

Комментарий исходника

```
Clean up an asset that was created during a test.
```

<a id="sym-811593"></a>

## DisplayClusterTestUtils::CleanUpAssetAndPackage

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 58 · prototype

```
void DisplayClusterTestUtils::CleanUpAssetAndPackage(UObject * Asset)
```

[Разбор связанной реализации](symbols-0812.md#sym-811584)

Комментарий исходника

```
Clean up an asset that was created during a test as well as its containing package (if the package exists).
```

<a id="sym-811594"></a>

## DisplayClusterTestUtils::CleanUpWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 63 · prototype

```
void DisplayClusterTestUtils::CleanUpWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0812.md#sym-811585)

Комментарий исходника

```
Clean up a world that was created during a test.
```

<a id="sym-811595"></a>

## DisplayClusterTestUtils::GetPropertyViewAndHandleFromFieldNames

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 76 · prototype

```
bool DisplayClusterTestUtils::GetPropertyViewAndHandleFromFieldNames(UObject * Owner,const TArray<FName> & FieldNames,bool bAllowAdd,TSharedPtr<ISinglePropertyView> & OutPropertyView,TSharedPtr<IPropertyHandle> & OutPropertyHandle)
```

[Разбор связанной реализации](symbols-0812.md#sym-811586)

Комментарий исходника

```
Get a property view based on a list of nested field names.

@param Owner The root owner of the field.
@param FieldNames A list of field names, where the first name is the top-most field, and subsequent names are nested fields (e.g. a field within a struct).
@param bAllowAdd If true and one of the fields encountered is a container, an element will be added. If false, this will return false in the same situation.
@param OutPropertyView The property will be stored here.
@param OutPropertyHandle The property handle will be stored here.

@return Whether the property view and handle were successfully found.
```

<a id="sym-811596"></a>

## DisplayClusterTestUtils::SetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 82 · prototype

```
FPropertyAccess::Result DisplayClusterTestUtils::SetPropertyHandleValue(TSharedPtr<IPropertyHandle> Handle,const T & Value)
```

[Разбор связанной реализации](symbols-0812.md#sym-811600)

Комментарий исходника

```
Set the value of a property handle.
```

<a id="sym-811597"></a>

## DisplayClusterTestUtils::GetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 88 · prototype

```
FPropertyAccess::Result DisplayClusterTestUtils::GetPropertyHandleValue(TSharedPtr<IPropertyHandle> Handle,T & OutValue)
```

[Разбор связанной реализации](symbols-0812.md#sym-811601)

Комментарий исходника

```
Get the value of a property handle.
```

<a id="sym-811598"></a>

## DisplayClusterTestUtils::SetBlueprintPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 102 · prototype

```
bool DisplayClusterTestUtils::SetBlueprintPropertyValue(UObject * Owner,UBlueprint * Blueprint,const TArray<FName> & FieldNames,const T & Value)
```

[Разбор связанной реализации](symbols-0812.md#sym-811604)

Комментарий исходника

```
Set a property (or nested property) of an object using a PropertyView and notify its root blueprint of any
changes as if the change happened through the Blueprint editor.

@param Owner The root owner of the field.
@param Blueprint The Blueprint asset to notify after changing the value (optional).
@param FieldNames A list of field names, where the first name is the top-most field, and subsequent names are nested fields (e.g. a field within a struct).
@param Value The value to set the field to.

@return Whether the field was successfully found and set.
```

<a id="sym-811599"></a>

## DisplayClusterTestUtils::GetBlueprintPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 114 · prototype

```
bool DisplayClusterTestUtils::GetBlueprintPropertyValue(UObject * Owner,const TArray<FName> & FieldNames,T & OutValue)
```

[Разбор связанной реализации](symbols-0812.md#sym-811605)

Комментарий исходника

```
Get the value of a property (or nested property) of an object using a PropertyView.

@param Owner The root owner of the field.
@param FieldNames A list of field names, where the first name is the top-most field, and subsequent names are nested fields (e.g. a field within a struct).
@param OutValue The value of the property will be stored here.

@return Whether the value was successfully retrieved.
```

<a id="sym-811600"></a>

## DisplayClusterTestUtils::SetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 118 · function

```
FPropertyAccess::Result DisplayClusterTestUtils::SetPropertyHandleValue(TSharedPtr<IPropertyHandle> Handle,const T & Value)
```

Возвращает результат Handle->SetValue с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Handle->SetValue(Value)
```

<a id="sym-811601"></a>

## DisplayClusterTestUtils::GetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 124 · function

```
FPropertyAccess::Result DisplayClusterTestUtils::GetPropertyHandleValue(TSharedPtr<IPropertyHandle> Handle,T & OutValue)
```

Возвращает результат Handle->GetValue с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Handle->GetValue(OutValue)
```

<a id="sym-811602"></a>

## DisplayClusterTestUtils::SetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 131 · function

```
FPropertyAccess::Result DisplayClusterTestUtils::SetPropertyHandleValue(TSharedPtr<IPropertyHandle> Handle,const FLinearColor & Value)
```

AST · строки 131–134

```
133 Возвращает Handle->SetValueFromFormattedString(Value.ToString())
```

<a id="sym-811603"></a>

## DisplayClusterTestUtils::GetPropertyHandleValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 137 · function

```
FPropertyAccess::Result DisplayClusterTestUtils::GetPropertyHandleValue(TSharedPtr<IPropertyHandle> Handle,FLinearColor & Value)
```

AST · строки 137–151

```
139 Объявляет — FString StringData;
140 Объявляет — const FPropertyAccess::Result Result = Handle->GetValueAsFormattedString(StringData);
141 Если (Result == FPropertyAccess::Success)
143   Вызывает Value.InitFromString(StringData)
145 Иначе
147   Записывает в Value значение FLinearColor()
150 Возвращает Result
```

<a id="sym-811604"></a>

## DisplayClusterTestUtils::SetBlueprintPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 154 · function

```
bool DisplayClusterTestUtils::SetBlueprintPropertyValue(UObject * Owner,UBlueprint * Blueprint,const TArray<FName> & FieldNames,const T & OutValue)
```

AST · строки 154–177

```
156 Объявляет — TSharedPtr<ISinglePropertyView> PropertyView;
157 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
158 Если (!GetPropertyViewAndHandleFromFieldNames(Owner, FieldNames, true, PropertyView, PropertyHandle))
160   Возвращает false
163 Объявляет — const FPropertyAccess::Result Result = SetPropertyHandleValue<T>(PropertyHandle, OutValue);
165 Если (Result != FPropertyAccess::Success)
167   Возвращает false
170 Если (Blueprint)
173   Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(Blueprint)
176 Возвращает true
```

<a id="sym-811605"></a>

## DisplayClusterTestUtils::GetBlueprintPropertyValue

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestUtils.h, строка 180 · function

```
bool DisplayClusterTestUtils::GetBlueprintPropertyValue(UObject * Owner,const TArray<FName> & FieldNames,T & OutValue)
```

AST · строки 180–190

```
182 Объявляет — TSharedPtr<ISinglePropertyView> PropertyView;
183 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
184 Если (!GetPropertyViewAndHandleFromFieldNames(Owner, FieldNames, false, PropertyView, PropertyHandle))
186   Возвращает false
189 Возвращает GetPropertyHandleValue<T>(PropertyHandle, OutValue) == FPropertyAccess::Success
```

<a id="sym-811606"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestsModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterTests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-811607"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestsModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterTestsModule,DisplayClusterTests)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-811608"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestsModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-811609"></a>

## FDisplayClusterTestsModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/Private/DisplayClusterTestsModule.h, строка 12 · function

```
void FDisplayClusterTestsModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-811610"></a>

## FDisplayClusterWarpGeometryOBJ::PostAddFace

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Blueprints/DisplayClusterWarpGeometry.cpp, строка 8 · function

```
void FDisplayClusterWarpGeometryOBJ::PostAddFace(int32 f0,int32 f1,int32 f2)
```

AST · строки 8–23

```
10 Вызывает Triangles.Add(f0)
11 Вызывает Triangles.Add(f1)
12 Вызывает Triangles.Add(f2)
15 Объявляет — const FVector FaceDir1 = Vertices[f1] - Vertices[f0];
16 Объявляет — const FVector FaceDir2 = Vertices[f2] - Vertices[f0];
18 Объявляет — const FVector FaceNornal = FVector::CrossProduct(FaceDir1, FaceDir2);
20 Записывает в Normal[f0] значение FaceNornal
21 Записывает в Normal[f1] значение FaceNornal
22 Записывает в Normal[f2] значение FaceNornal
```

<a id="sym-811611"></a>

## UE::DisplayClusterWarp::ViewPointComponent::ImplCreateWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 31 · function

```
TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> UE::DisplayClusterWarp::ViewPointComponent::ImplCreateWarpPolicy(const FString & InWarpPolicyType,const FString & InWarpPolicyName)
```

AST · строки 31–44

```
33 Объявляет — static IDisplayCluster& DisplayClusterSingleton = IDisplayCluster::Get();
34 Если (IDisplayClusterRenderManager* const DCRenderManager = DisplayClusterSingleton.GetRenderMgr())
36   Объявляет — TSharedPtr<IDisplayClusterWarpPolicyFactory> WarpPolicyFactory = DCRenderManager->GetWarpPolicyFactory(InWarpPolicyType);
37   Если (WarpPolicyFactory.IsValid())
39     Возвращает WarpPolicyFactory->Create(InWarpPolicyType, InWarpPolicyName)
43 Возвращает nullptr
```

<a id="sym-811612"></a>

## UDisplayClusterInFrustumFitCameraComponent::UDisplayClusterInFrustumFitCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 50 · function

```
UDisplayClusterInFrustumFitCameraComponent::UDisplayClusterInFrustumFitCameraComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–57

```
51 Инициализирует — : UDisplayClusterCameraComponent(ObjectInitializer)
53 Записывает в PrimaryComponentTick.bCanEverTick значение true
54 Записывает в PrimaryComponentTick.TickGroup значение TG_PostUpdateWork
55 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
56 Записывает в bAutoActivate значение true
```

<a id="sym-811613"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetDisplayDeviceMaterial

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 59 · function

```
TObjectPtr<UMaterial> UDisplayClusterInFrustumFitCameraComponent::GetDisplayDeviceMaterial(const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType) const
```

AST · строки 59–85

```
62 Если (IsEnabled() && WarpPolicy.IsValid())
65   Если (InMeshType == EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh)
67     Объявляет — static TObjectPtr<UMaterial> InFrustumFitMaterial = LoadObject<UMaterial>(nullptr, UE::DisplayClusterWarpStrings::InFrustumFit::material::Name, nullptr, LOAD_None, nullptr);
68     Если (InFrustumFitMaterial && InMeshType == EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh)
70       Выбор ветви — switch (InMaterialType)
72         Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshMaterial
73         Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshTechvisMaterial
75           Возвращает InFrustumFitMaterial.Get()
77         Ветка default
78           Выходит из ближайшего цикла или switch — break;
84 Возвращает nullptr
```

<a id="sym-811614"></a>

## UDisplayClusterInFrustumFitCameraComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 87 · function

```
void UDisplayClusterInFrustumFitCameraComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

AST · строки 87–106

```
89 Если (IsEnabled() && WarpPolicy.IsValid())
92   Если (InMeshComponent && InMeshMaterialInstance && InMeshType == EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh)
94     Выбор ветви — switch (InMaterialType)
96       Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshMaterial
97       Ветка EDisplayClusterDisplayDeviceMaterialType::PreviewMeshTechvisMaterial
98         Вызывает WarpPolicy->OnUpdateDisplayDeviceMeshAndMaterialInstance(InViewportPreview, InMeshType, InMaterialType, InMeshComponent, InMeshMaterialInstance)
99         Выходит из ближайшего цикла или switch — break;
101       Ветка default
102         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-811615"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetConfigurationInFrustumFitCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 108 · function

```
const UDisplayClusterInFrustumFitCameraComponent & UDisplayClusterInFrustumFitCameraComponent::GetConfigurationInFrustumFitCameraComponent(IDisplayClusterViewportConfiguration & InViewportConfiguration) const
```

Границы Ctags · строки 108–122

```
110 Если (ADisplayClusterRootActor* ConfigurationRootActor = InViewportConfiguration.GetRootActor(EDisplayClusterRootActorType::Configuration))
112   Если (ConfigurationRootActor != GetOwner())
114     Если (UDisplayClusterInFrustumFitCameraComponent* ConfigurationCameraComponent = ConfigurationRootActor->GetComponentByName<UDisplayClusterInFrustumFitCameraComponent>(GetName()))
116       Возвращает *ConfigurationCameraComponent
121 Возвращает *this
```

<a id="sym-811616"></a>

## UDisplayClusterInFrustumFitCameraComponent::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 124 · function

```
bool UDisplayClusterInFrustumFitCameraComponent::IsEnabled() const
```

AST · строки 124–127

```
126 Возвращает bEnableCameraProjection
```

<a id="sym-811617"></a>

## UDisplayClusterInFrustumFitCameraComponent::IsICVFXCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 129 · function

```
bool UDisplayClusterInFrustumFitCameraComponent::IsICVFXCameraBeingUsed() const
```

AST · строки 129–138

```
132 Если (IsEnabled())
134   Возвращает false
137 Возвращает Super::IsICVFXCameraBeingUsed()
```

<a id="sym-811618"></a>

## UDisplayClusterInFrustumFitCameraComponent::IsViewPointOverrideCameraPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 140 · function

```
bool UDisplayClusterInFrustumFitCameraComponent::IsViewPointOverrideCameraPosition() const
```

AST · строки 140–149

```
143 Если (IsEnabled())
145   Возвращает false
148 Возвращает Super::IsViewPointOverrideCameraPosition()
```

<a id="sym-811619"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetEyePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 152 · function

```
void UDisplayClusterInFrustumFitCameraComponent::GetEyePosition(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FVector & OutViewLocation,FRotator & OutViewRotation)
```

AST · строки 152–162

```
154 Вызывает Super::GetEyePosition(InViewportConfiguration, OutViewLocation, OutViewRotation)
157 Если (IsEnabled())
159   Записывает в OutViewLocation значение GetComponentLocation()
160   Записывает в OutViewRotation значение GetComponentRotation()
```

<a id="sym-811620"></a>

## UDisplayClusterInFrustumFitCameraComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 164 · function

```
void UDisplayClusterInFrustumFitCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 164–177

```
167 Если (WarpPolicy.IsValid())
169   Если (ADisplayClusterRootActor* ParentRootActor = Cast<ADisplayClusterRootActor>(GetOwner()))
171     Если (IDisplayClusterViewportManager* ViewportManager = ParentRootActor->GetViewportManager())
173       Вызывает WarpPolicy->Tick(ViewportManager, DeltaTime)
```

<a id="sym-811621"></a>

## UDisplayClusterInFrustumFitCameraComponent::ShouldUseEntireClusterViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 179 · function

```
bool UDisplayClusterInFrustumFitCameraComponent::ShouldUseEntireClusterViewports(IDisplayClusterViewportManager * InViewportManager) const
```

AST · строки 179–185

```
181 Объявляет — const UDisplayClusterInFrustumFitCameraComponent& ConfigurationCameraComponent = InViewportManager ? GetConfigurationInFrustumFitCameraComponent(InViewportManager->GetConfiguration()) : *this;
184 Возвращает ConfigurationCameraComponent.IsEnabled()
```

<a id="sym-811622"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 187 · function

```
IDisplayClusterWarpPolicy * UDisplayClusterInFrustumFitCameraComponent::GetWarpPolicy(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 187–206

```
189 Объявляет — using namespace UE::DisplayClusterWarp::ViewPointComponent;
192 Объявляет — const FString NewWaprPolicyType = UE::DisplayClusterWarpStrings::warp::InFrustumFit;
195 Если (WarpPolicy.IsValid() && WarpPolicy->GetType() != NewWaprPolicyType)
197   Вызывает WarpPolicy.Reset()
200 Если (!WarpPolicy.IsValid())
202   Записывает в WarpPolicy значение ImplCreateWarpPolicy(NewWaprPolicyType, GetName())
205 Возвращает WarpPolicy.Get()
```

<a id="sym-811623"></a>

## UDisplayClusterInFrustumFitCameraComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 208 · function

```
void UDisplayClusterInFrustumFitCameraComponent::OnRegister()
```

AST · строки 208–225

```
210 Вызывает Super::OnRegister()
213 Ветка препроцессора — #if WITH_EDITOR
214   Если (GIsEditor && !IsRunningCommandlet())
216     Если (SpriteComponent)
218       Записывает в SpriteComponent->SpriteInfo.Category значение TEXT("NDisplayCameraViewOrigin")
219       Записывает в SpriteComponent->SpriteInfo.DisplayName значение NSLOCTEXT("DisplayClusterInFrustumFitCameraComponent", "DisplayClusterInFrustumFitCameraComponentSpriteInfo", "nDisplay InFrustumFit View Point")
223   Вызывает RefreshVisualRepresentation()
```

<a id="sym-811624"></a>

## UDisplayClusterInFrustumFitCameraComponent::CanEditChange

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 228 · function

```
bool UDisplayClusterInFrustumFitCameraComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 228–243

```
231 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
232 Если (bIsEditable && InProperty)
235   Объявляет — const FName PropertyName = InProperty->GetFName();
236   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, ICVFXCameraComponentName))
238     Возвращает !IsEnabled()
242 Возвращает bIsEditable
```

<a id="sym-811625"></a>

## UDisplayClusterInFrustumFitCameraComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Components/DisplayClusterInFrustumFitCameraComponent.cpp, строка 245 · function

```
void UDisplayClusterInFrustumFitCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 245–261

```
247 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
249 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterCameraComponent, TargetCameraType) || PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterInFrustumFitCameraComponent, bEnableCameraProjection))
252   Если (IsEnabled() && TargetCameraType == EDisplayClusterTargetCameraType::ICVFXCameraComponent)
256     Записывает в TargetCameraType значение EDisplayClusterTargetCameraType::None
260 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-811626"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterWarp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-811627"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterWarpBlend)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-811628"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterWarpInFrustumFitPolicy)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-811629"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterWarp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-811630"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterWarpBlend,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-811631"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterWarpInFrustumFitPolicy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-811632"></a>

## FDisplayClusterWarpModule::FDisplayClusterWarpModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.cpp, строка 15 · function

```
FDisplayClusterWarpModule::FDisplayClusterWarpModule()
```

AST · строки 15–24

```
17 Объявляет — TSharedPtr<IDisplayClusterWarpPolicyFactory> Factory;
20 Записывает в Factory значение MakeShared<FDisplayClusterWarpInFrustumFitPolicyFactory>()
21 Вызывает WarpPolicyFactories.Emplace(UE::DisplayClusterWarpStrings::warp::InFrustumFit, Factory)
23 Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Warp module has been instantiated")
```

<a id="sym-811633"></a>

## FDisplayClusterWarpModule::~FDisplayClusterWarpModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.cpp, строка 26 · function

```
FDisplayClusterWarpModule::~FDisplayClusterWarpModule()
```

Передаёт управление UE_LOGF с аргументами LogDisplayClusterWarp, Log, "Warp module has been destroyed". Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Warp module has been destroyed")
```

<a id="sym-811634"></a>

## FDisplayClusterWarpModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.cpp, строка 31 · function

```
void FDisplayClusterWarpModule::StartupModule()
```

AST · строки 31–50

```
33 Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Warp module startup")
35 Объявляет — IDisplayClusterRenderManager* RenderMgr = IDisplayCluster::Get().GetRenderMgr();
36 Если (RenderMgr)
38   Цикл — for (auto it = WarpPolicyFactories.CreateIterator(); it; ++it)
40     Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Registering <%ls> warp policy factory...", *it->Key)
42     Если (!RenderMgr->RegisterWarpPolicyFactory(it->Key, it->Value))
44       Вызывает UE_LOGF(LogDisplayClusterWarp, Warning, "Couldn't register <%ls> warp policy factory", *it->Key)
49 Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Warp module has started")
```

<a id="sym-811635"></a>

## FDisplayClusterWarpModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.cpp, строка 52 · function

```
void FDisplayClusterWarpModule::ShutdownModule()
```

AST · строки 52–71

```
54 Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Warp module shutdown")
56 Объявляет — IDisplayClusterRenderManager* RenderMgr = IDisplayCluster::Get().GetRenderMgr();
57 Если (RenderMgr)
59   Цикл — for (auto it = WarpPolicyFactories.CreateConstIterator(); it; ++it)
61     Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Un-registering <%ls> warp factory...", *it->Key)
63     Если (!RenderMgr->UnregisterWarpPolicyFactory(it->Key))
65       Вызывает UE_LOGF(LogDisplayClusterWarp, Warning, "An error occurred during un-registering the <%ls> warp factory", *it->Key)
70 Вызывает UE_LOGF(LogDisplayClusterWarp, Log, "Warp module has been shutdown.")
```

<a id="sym-811636"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.cpp, строка 73 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterWarpModule,DisplayClusterWarp)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-811637"></a>

## FDisplayClusterWarpModule::FDisplayClusterWarpModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 17 · prototype

```
FDisplayClusterWarpModule::FDisplayClusterWarpModule()
```

[Разбор связанной реализации](symbols-0812.md#sym-811632)

<a id="sym-811638"></a>

## FDisplayClusterWarpModule::~FDisplayClusterWarpModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 18 · prototype

```
FDisplayClusterWarpModule::~FDisplayClusterWarpModule()
```

[Разбор связанной реализации](symbols-0812.md#sym-811633)

<a id="sym-811639"></a>

## FDisplayClusterWarpModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 24 · prototype

```
void FDisplayClusterWarpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0812.md#sym-811634)

Комментарий исходника

```

IModuleInterface
```

<a id="sym-811640"></a>

## FDisplayClusterWarpModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 25 · prototype

```
void FDisplayClusterWarpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0812.md#sym-811635)

<a id="sym-811641"></a>

## FDisplayClusterWarpModule::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 28 · function

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpModule::Create(const FDisplayClusterWarpInitializer_MPCDIFile & InConstructParameters) const
```

Возвращает результат FDisplayClusterWarpBlendLoader_MPCDI::Create с аргументами InConstructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FDisplayClusterWarpBlendLoader_MPCDI::Create(InConstructParameters)
```

<a id="sym-811642"></a>

## FDisplayClusterWarpModule::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 33 · function

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpModule::Create(const FDisplayClusterWarpInitializer_MPCDIFile_Profile2DScreen & InConstructParameters) const
```

Возвращает результат FDisplayClusterWarpBlendLoader_MPCDI::Create с аргументами InConstructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FDisplayClusterWarpBlendLoader_MPCDI::Create(InConstructParameters)
```

<a id="sym-811643"></a>

## FDisplayClusterWarpModule::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 38 · function

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpModule::Create(const FDisplayClusterWarpInitializer_PFMFile & InConstructParameters) const
```

Возвращает результат FDisplayClusterWarpBlendLoader_MPCDI::Create с аргументами InConstructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FDisplayClusterWarpBlendLoader_MPCDI::Create(InConstructParameters)
```

<a id="sym-811644"></a>

## FDisplayClusterWarpModule::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 43 · function

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpModule::Create(const FDisplayClusterWarpInitializer_StaticMesh & InConstructParameters) const
```

Возвращает результат FDisplayClusterWarpBlendLoader_MeshComponent::Create с аргументами InConstructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FDisplayClusterWarpBlendLoader_MeshComponent::Create(InConstructParameters)
```

<a id="sym-811645"></a>

## FDisplayClusterWarpModule::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 48 · function

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpModule::Create(const FDisplayClusterWarpInitializer_ProceduralMesh & InConstructParameters) const
```

Возвращает результат FDisplayClusterWarpBlendLoader_MeshComponent::Create с аргументами InConstructParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FDisplayClusterWarpBlendLoader_MeshComponent::Create(InConstructParameters)
```

<a id="sym-811646"></a>

## FDisplayClusterWarpModule::ReadMPCDFileStructure

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/DisplayClusterWarpModule.h, строка 53 · function

```
bool FDisplayClusterWarpModule::ReadMPCDFileStructure(const FString & InMPCDIFileName,TMap<FString,TMap<FString,FDisplayClusterWarpMPCDIAttributes>> & OutMPCDIFileStructure) const
```

Возвращает результат FDisplayClusterWarpBlendLoader_MPCDI::ReadMPCDFileStructure с аргументами InMPCDIFileName, OutMPCDIFileStructure. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FDisplayClusterWarpBlendLoader_MPCDI::ReadMPCDFileStructure(InMPCDIFileName, OutMPCDIFileStructure)
```

<a id="sym-811647"></a>

## FDisplayClusterWarpPolicyBase::FDisplayClusterWarpPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/DisplayClusterWarpPolicyBase.cpp, строка 16 · function

```
FDisplayClusterWarpPolicyBase::FDisplayClusterWarpPolicyBase(const FString & InType,const FString & InWarpPolicyName)
```

AST · строки 16–18

```
17 Инициализирует — : PolicyInstanceId(FString::Printf(TEXT("WarpPolicy_%s_%s"), *InType, *InWarpPolicyName))
18 Пустое тело функции.
```

<a id="sym-811648"></a>

## FDisplayClusterWarpPolicyBase::FDisplayClusterWarpPolicyBase

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/DisplayClusterWarpPolicyBase.h, строка 18 · prototype

```
FDisplayClusterWarpPolicyBase::FDisplayClusterWarpPolicyBase(const FString & InType,const FString & InWarpPolicyName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811647)

<a id="sym-811649"></a>

## FDisplayClusterWarpPolicyBase::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/DisplayClusterWarpPolicyBase.h, строка 20 · function

```
TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> FDisplayClusterWarpPolicyBase::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает AsShared()
```

<a id="sym-811650"></a>

## FDisplayClusterWarpPolicyBase::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/DisplayClusterWarpPolicyBase.h, строка 25 · function

```
TSharedPtr<const IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> FDisplayClusterWarpPolicyBase::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает AsShared()
```

<a id="sym-811651"></a>

## FDisplayClusterWarpPolicyBase::GetId

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/DisplayClusterWarpPolicyBase.h, строка 31 · function

```
const FString & FDisplayClusterWarpPolicyBase::GetId() const
```

Границы Ctags · строки 31–34

```
33 Возвращает PolicyInstanceId
```

<a id="sym-811652"></a>

## FDisplayClusterWarpInFrustumFitPolicy::FDisplayClusterWarpInFrustumFitPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 31 · function

```
FDisplayClusterWarpInFrustumFitPolicy::FDisplayClusterWarpInFrustumFitPolicy(const FString & InWarpPolicyName)
```

AST · строки 31–33

```
32 Инициализирует — : FDisplayClusterWarpPolicyBase(GetType(), InWarpPolicyName)
33 Пустое тело функции.
```

<a id="sym-811653"></a>

## FDisplayClusterWarpInFrustumFitPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 35 · function

```
const FString & FDisplayClusterWarpInFrustumFitPolicy::GetType() const
```

Границы Ctags · строки 35–40

```
37 Объявляет — static const FString Type(UE::DisplayClusterWarpStrings::warp::InFrustumFit);
39 Возвращает Type
```

<a id="sym-811654"></a>

## FDisplayClusterWarpInFrustumFitPolicy::HandleNewFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 42 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::HandleNewFrame(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports)
```

AST · строки 42–167

```
49 Вызывает OptUnitedGeometryWorldAABB.Reset()
52 Вызывает OptUnitedGeometryWarpProjection.Reset()
53 Вызывает OptOverrideWorldViewTarget.Reset()
56 Если (InViewports.IsEmpty() || !InViewports[0].IsValid())
58   Завершает вызов без значения
61 Объявляет — UDisplayClusterInFrustumFitCameraComponent* ConfigurationCameraComponent = Cast<UDisplayClusterInFrustumFitCameraComponent>(InViewports[0]->GetViewPointCameraComponent(EDisplayClusterRootActorType::Configuration));
62 Объявляет — UDisplayClusterInFrustumFitCameraComponent* SceneCameraComponent = Cast<UDisplayClusterInFrustumFitCameraComponent>(InViewports[0]->GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene));
63 Если (!ConfigurationCameraComponent || !SceneCameraComponent)
65   Завершает вызов без значения
69 Объявляет — const uint32 ContextNum = 0;
71 Объявляет — const float WorldToMeters = InViewports[0]->GetConfiguration().GetWorldToMeters();
72 Объявляет — const float WorldScale = WorldToMeters / 100.f;
74 Выбор ветви — switch (ConfigurationCameraComponent->CameraViewTarget)
76   Ветка EDisplayClusterWarpCameraViewTarget::GeometricCenter
89     Объявляет — FDisplayClusterWarpAABB UnitedGeometryWorldAABBox;
90     Если (!CalcUnitedGeometryWorldAABBox(InViewports, WorldScale, UnitedGeometryWorldAABBox))
92       Завершает вызов без значения
94     Записывает в OptUnitedGeometryWorldAABB значение UnitedGeometryWorldAABBox
97     Записывает в OptOverrideWorldViewTarget значение UnitedGeometryWorldAABBox.GetCenter()
102     Объявляет — FSymmetricFrustumData FrustumData(WorldScale, SceneCameraComponent->GetComponentTransform());
103     Цикл с условием — while (true)
105       Если (CalcUnitedGeometrySymmetricFrustum(InViewports, ContextNum, FrustumData))
108         Записывает в OptUnitedGeometryWarpProjection значение *FrustumData.NewUnitedSymmetricWarpProjection
109         Выходит из ближайшего цикла или switch — break;
113       Если (FrustumData.IterationNum == INDEX_NONE || !FrustumData.NewWorldViewTarget.IsSet())
117         Если (FrustumData.BestSymmetricWarpProjection.IsSet())
119           Вызывает check(FrustumData.BestWorldViewTarget.IsSet())
121           Записывает в OptUnitedGeometryWarpProjection значение FrustumData.BestSymmetricWarpProjection->Value
122           Записывает в OptOverrideWorldViewTarget значение *FrustumData.BestWorldViewTarget
125         Выходит из ближайшего цикла или switch — break;
129       Записывает в OptOverrideWorldViewTarget значение *FrustumData.NewWorldViewTarget
133     Выходит из ближайшего цикла или switch — break;
136   Ветка EDisplayClusterWarpCameraViewTarget::MatchViewOrigin
140     Объявляет — FDisplayClusterWarpProjection UnitedWarpProjection;
141     Если (CalcUnitedGeometryFrustum(InViewports, ContextNum, WorldScale, UnitedWarpProjection))
147       Объявляет — const double MaxHorizontal = FMath::Max(FMath::Abs(UnitedWarpProjection.Left), FMath::Abs(UnitedWarpProjection.Right));
148       Объявляет — const double MaxVertical = FMath::Max(FMath::Abs(UnitedWarpProjection.Top), FMath::Abs(UnitedWarpProjection.Bottom));
150       Объявляет — FDisplayClusterWarpProjection UnitedWarpSymmetricProjection = UnitedWarpProjection;
152       Записывает в UnitedWarpSymmetricProjection.Left значение -MaxHorizontal
153       Записывает в UnitedWarpSymmetricProjection.Right значение MaxHorizontal
155       Записывает в UnitedWarpSymmetricProjection.Bottom значение -MaxVertical
156       Записывает в UnitedWarpSymmetricProjection.Top значение MaxVertical
159       Записывает в OptUnitedGeometryWarpProjection значение UnitedWarpSymmetricProjection
161     Выходит из ближайшего цикла или switch — break;
164   Ветка default
165     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-811655"></a>

## FDisplayClusterWarpInFrustumFitPolicy::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 169 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::Tick(IDisplayClusterViewportManager * InViewportManager,float DeltaSeconds)
```

AST · строки 169–193

```
171 Ветка препроцессора — #if WITH_EDITOR
172   Если (GDisplayClusterWarpInFrustumFitPolicyDrawFrustum)
174     Если (TArray<TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>> Viewports = InViewportManager->GetEntireClusterViewportsForWarpPolicy(SharedThis(this)); Viewports.Num() > 0)
177       Объявляет — const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport = Viewports[0];
178       Если (UDisplayClusterInFrustumFitCameraComponent* SceneCameraComponent = Cast<UDisplayClusterInFrustumFitCameraComponent>(Viewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene)))
180         Если (ADisplayClusterRootActor* SceneRootActor = InViewportManager->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Scene))
182           Если (SceneCameraComponent)
184             Вызывает DrawDebugGroupFrustum(SceneRootActor, SceneCameraComponent, FColor::Blue)
187           Вызывает DrawDebugGroupBoundingBox(SceneRootActor, FColor::Red)
```

<a id="sym-811656"></a>

## FDisplayClusterWarpInFrustumFitPolicy::HasPreviewEditableMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 195 · function

```
bool FDisplayClusterWarpInFrustumFitPolicy::HasPreviewEditableMesh(IDisplayClusterViewport * InViewport)
```

AST · строки 195–227

```
199 Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend;
200 Если (!InViewport || !InViewport->GetProjectionPolicy().IsValid() || !InViewport->GetProjectionPolicy()->GetWarpBlendInterface(WarpBlend))
202   Возвращает false
206 Если (!InViewport->GetConfiguration().IsPreviewRendering() || InViewport->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Preview) == nullptr)
208   Возвращает false
212 Если (InViewport->GetConfiguration().IsRootActorWorldHasAnyType(EDisplayClusterRootActorType::Preview, EWorldType::EditorPreview))
214   Возвращает false
218 Если (UDisplayClusterInFrustumFitCameraComponent* ConfigurationCameraComponent = Cast<UDisplayClusterInFrustumFitCameraComponent>(InViewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Configuration)))
220   Если (ConfigurationCameraComponent->bShowPreviewFrustumFit)
222     Возвращает true
226 Возвращает false
```

<a id="sym-811657"></a>

## FDisplayClusterWarpInFrustumFitPolicy::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 229 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

AST · строки 229–279

```
232 Вызывает check(InMeshComponent && InMeshMaterialInstance)
234 Если (InMeshType != EDisplayClusterDisplayDeviceMeshType::PreviewEditableMesh)
237   Завершает вызов без значения
241 Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend;
242 Объявляет — TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe> OwningViewport = InViewportPreview.GetOwningViewport();
243 Если (!OwningViewport .IsValid()|| !OwningViewport->GetProjectionPolicy().IsValid() || !OwningViewport->GetProjectionPolicy()->GetWarpBlendInterface(WarpBlend))
245   Завершает вызов без значения
249 Объявляет — const FDisplayClusterWarpData& WarpData = WarpBlend->GetWarpData(0);
250 Если (WarpData.bValid && WarpData.bHasWarpPolicyChanges)
252   Объявляет — const FTransform CameraTransform(WarpData.WarpProjection.CameraRotation.Quaternion(), WarpData.WarpProjection.CameraLocation);
254   Объявляет — const float HScale = (WarpData.WarpProjection.Left - WarpData.WarpProjection.Right) / (WarpData.GeometryWarpProjection.Left - WarpData.GeometryWarpProjection.Right);
255   Объявляет — const float VScale = (WarpData.WarpProjection.Top - WarpData.WarpProjection.Bottom) / (WarpData.GeometryWarpProjection.Top - WarpData.GeometryWarpProjection.Bottom);
257   Вызывает checkf(FMath::IsNearlyEqual(HScale, VScale), TEXT("Streching the stage geometry to fit a different aspect ratio is not supported!"))
258   Объявляет — const FVector Scale(1, HScale, HScale);
260   Объявляет — const FMatrix CameraBasis = FRotationMatrix::Make(WarpData.WarpProjection.CameraRotation).Inverse();
263   Объявляет — FTransform RelativeTransform = FTransform(WarpData.WarpContext.MeshToStageMatrix * WarpData.Local2World.Inverse());
264   Вызывает RelativeTransform.ScaleTranslation(Scale)
268   Объявляет — const FTransform FinalTransform = RelativeTransform * CameraTransform;
269   Вызывает InMeshComponent->SetRelativeTransform(FinalTransform)
274   Вызывает InMeshMaterialInstance->SetVectorParameterValue(UE::DisplayClusterWarpStrings::InFrustumFit::material::attr::GlobalScale, Scale)
275   Вызывает InMeshMaterialInstance->SetVectorParameterValue(UE::DisplayClusterWarpStrings::InFrustumFit::material::attr::GlobalForward, CameraBasis.GetUnitAxis(EAxis::X))
276   Вызывает InMeshMaterialInstance->SetVectorParameterValue(UE::DisplayClusterWarpStrings::InFrustumFit::material::attr::GlobalRight, CameraBasis.GetUnitAxis(EAxis::Y))
277   Вызывает InMeshMaterialInstance->SetVectorParameterValue(UE::DisplayClusterWarpStrings::InFrustumFit::material::attr::GlobalUp, CameraBasis.GetUnitAxis(EAxis::Z))
```

<a id="sym-811658"></a>

## FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupBoundingBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 284 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupBoundingBox(ADisplayClusterRootActor * SceneRootActor,const FLinearColor & Color)
```

AST · строки 284–298

```
287 Объявляет — ULineBatchComponent* LineBatcher = SceneRootActor ? SceneRootActor->GetLineBatchComponent() : nullptr;
288 Объявляет — UWorld* World = SceneRootActor ? SceneRootActor->GetWorld() : nullptr;
289 Если (LineBatcher && World && OptUnitedGeometryWorldAABB.IsSet())
291   Объявляет — const float Thickness = 1.f;
292   Объявляет — const float PointSize = 5.f;
293   Объявляет — const FBox WorldBox = *OptUnitedGeometryWorldAABB;
295   Вызывает LineBatcher->DrawBox(WorldBox.GetCenter(), WorldBox.GetExtent(), Color, 0, SDPG_World, Thickness)
296   Вызывает LineBatcher->DrawPoint(WorldBox.GetCenter(), Color, PointSize, SDPG_World)
```

<a id="sym-811659"></a>

## FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.cpp, строка 300 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupFrustum(ADisplayClusterRootActor * SceneRootActor,UDisplayClusterInFrustumFitCameraComponent * CameraComponent,const FLinearColor & Color)
```

AST · строки 300–385

```
302 Если (!OptUnitedGeometryWarpProjection.IsSet())
305   Завершает вызов без значения
309 Объявляет — ULineBatchComponent* LineBatcher = SceneRootActor ? SceneRootActor->GetLineBatchComponent() : nullptr;
310 Если (LineBatcher && CameraComponent)
312   Объявляет — UWorld* World = SceneRootActor->GetWorld();
313   Объявляет — IDisplayClusterViewportConfiguration* ViewportConfiguration = SceneRootActor->GetViewportConfiguration();
314   Если (ViewportConfiguration && World)
316     Объявляет — const float Thickness = 1.0f;
319     Объявляет — const UDisplayClusterInFrustumFitCameraComponent& ConfigurationCameraComponent = CameraComponent->GetConfigurationInFrustumFitCameraComponent(*ViewportConfiguration);
321     Объявляет — const float NearPlane = 10;
322     Объявляет — const float FarPlane = 1000;
325     Объявляет — const FVector CameraLoc = CameraComponent->GetComponentLocation();
326     Объявляет — FVector ViewDirection;
328     Если (ConfigurationCameraComponent.CameraViewTarget == EDisplayClusterWarpCameraViewTarget::MatchViewOrigin)
330       Записывает в ViewDirection значение CameraComponent->GetComponentRotation().RotateVector(FVector::XAxisVector)
332     Иначе
332       Если (OptUnitedGeometryWorldAABB.IsSet())
334         Объявляет — const FVector ViewTarget = OptOverrideWorldViewTarget.IsSet() ? *OptOverrideWorldViewTarget : OptUnitedGeometryWorldAABB->GetCenter();
335         Записывает в ViewDirection значение (ViewTarget - CameraComponent->GetComponentLocation()).GetSafeNormal()
337       Иначе
339         Завершает вызов без значения
343     Объявляет — FDisplayClusterWarpProjection UnitedGeometryWarpProjection = *OptUnitedGeometryWarpProjection;
345     Объявляет — const FRotator ViewRotator = ViewDirection.ToOrientationRotator();
346     Объявляет — const FVector FrustumTopLeft = ViewRotator.RotateVector(FVector(UnitedGeometryWarpProjection.ZNear, UnitedGeometryWarpProjection.Left, UnitedGeometryWarpProjection.Top) / UnitedGeometryWarpProjection.ZNear);
347     Объявляет — const FVector FrustumTopRight = ViewRotator.RotateVector(FVector(UnitedGeometryWarpProjection.ZNear, UnitedGeometryWarpProjection.Right, UnitedGeometryWarpProjection.Top) / UnitedGeometryWarpProjection.ZNear);
348     Объявляет — const FVector FrustumBottomLeft = ViewRotator.RotateVector(FVector(UnitedGeometryWarpProjection.ZNear, UnitedGeometryWarpProjection.Left, UnitedGeometryWarpProjection.Bottom) / UnitedGeometryWarpProjection.ZNear);
349     Объявляет — const FVector FrustumBottomRight = ViewRotator.RotateVector(FVector(UnitedGeometryWarpProjection.ZNear, UnitedGeometryWarpProjection.Right, UnitedGeometryWarpProjection.Bottom) / UnitedGeometryWarpProjection.ZNear);
351     Объявляет — const FVector FrustumVertices[8] = { CameraLoc + FrustumTopLeft * NearPlane, CameraLoc + FrustumTopRight * NearPlane, CameraLoc + FrustumBottomRight * NearPlane, CameraLoc + FrustumBottomLeft * NearPlane, CameraLoc + FrustumTopLeft * FarPlane, CameraLoc + FrustumTopRight * FarPlane, CameraLoc + FrustumBottomRight * FarPlane, CameraLoc + FrustumBottomLeft * FarPlane, };
364     Вызывает LineBatcher->DrawLine(CameraLoc, CameraLoc + ViewDirection * 50, Color, SDPG_World, Thickness, 0.f)
367     Вызывает LineBatcher->DrawLine(FrustumVertices[0], FrustumVertices[1], Color, SDPG_World, Thickness, 0.f)
368     Вызывает LineBatcher->DrawLine(FrustumVertices[1], FrustumVertices[2], Color, SDPG_World, Thickness, 0.f)
369     Вызывает LineBatcher->DrawLine(FrustumVertices[2], FrustumVertices[3], Color, SDPG_World, Thickness, 0.f)
370     Вызывает LineBatcher->DrawLine(FrustumVertices[3], FrustumVertices[0], Color, SDPG_World, Thickness, 0.f)
373     Вызывает LineBatcher->DrawLine(FrustumVertices[0], FrustumVertices[4], Color, SDPG_World, Thickness, 0.f)
374     Вызывает LineBatcher->DrawLine(FrustumVertices[1], FrustumVertices[5], Color, SDPG_World, Thickness, 0.f)
375     Вызывает LineBatcher->DrawLine(FrustumVertices[2], FrustumVertices[6], Color, SDPG_World, Thickness, 0.f)
376     Вызывает LineBatcher->DrawLine(FrustumVertices[3], FrustumVertices[7], Color, SDPG_World, Thickness, 0.f)
379     Вызывает LineBatcher->DrawLine(FrustumVertices[4], FrustumVertices[5], Color, SDPG_World, Thickness, 0.f)
380     Вызывает LineBatcher->DrawLine(FrustumVertices[5], FrustumVertices[6], Color, SDPG_World, Thickness, 0.f)
381     Вызывает LineBatcher->DrawLine(FrustumVertices[6], FrustumVertices[7], Color, SDPG_World, Thickness, 0.f)
382     Вызывает LineBatcher->DrawLine(FrustumVertices[7], FrustumVertices[4], Color, SDPG_World, Thickness, 0.f)
```

<a id="sym-811660"></a>

## FDisplayClusterWarpInFrustumFitPolicy::FDisplayClusterWarpInFrustumFitPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 22 · prototype

```
FDisplayClusterWarpInFrustumFitPolicy::FDisplayClusterWarpInFrustumFitPolicy(const FString & InWarpPolicyName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811652)

<a id="sym-811661"></a>

## FDisplayClusterWarpInFrustumFitPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 26 · prototype

```
const FString & FDisplayClusterWarpInFrustumFitPolicy::GetType() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811653)

Комментарий исходника

```
~ Begin IDisplayClusterWarpPolicy
```

<a id="sym-811662"></a>

## FDisplayClusterWarpInFrustumFitPolicy::HandleNewFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 27 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::HandleNewFrame(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports)
```

[Разбор связанной реализации](symbols-0812.md#sym-811654)

<a id="sym-811663"></a>

## FDisplayClusterWarpInFrustumFitPolicy::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 28 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::Tick(IDisplayClusterViewportManager * InViewportManager,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0812.md#sym-811655)

<a id="sym-811664"></a>

## FDisplayClusterWarpInFrustumFitPolicy::BeginCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 30 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::BeginCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0812.md#sym-811680)

<a id="sym-811665"></a>

## FDisplayClusterWarpInFrustumFitPolicy::EndCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 31 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::EndCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0812.md#sym-811681)

<a id="sym-811666"></a>

## FDisplayClusterWarpInFrustumFitPolicy::HasPreviewEditableMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 33 · prototype

```
bool FDisplayClusterWarpInFrustumFitPolicy::HasPreviewEditableMesh(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811656)

<a id="sym-811667"></a>

## FDisplayClusterWarpInFrustumFitPolicy::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 35 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811657)

<a id="sym-811668"></a>

## FDisplayClusterWarpInFrustumFitPolicy::ApplyInFrustumFit

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 40 · prototype

```
FDisplayClusterWarpProjection FDisplayClusterWarpInFrustumFitPolicy::ApplyInFrustumFit(IDisplayClusterViewport * InViewport,const FTransform & World2OriginTransform,const FDisplayClusterWarpProjection & InWarpProjection) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811682)

Комментарий исходника

```
Apply frustum fit to the specified warp projection
```

<a id="sym-811669"></a>

## FDisplayClusterWarpInFrustumFitPolicy::FindFrustumFit

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 43 · prototype

```
FVector2D FDisplayClusterWarpInFrustumFitPolicy::FindFrustumFit(const EDisplayClusterWarpCameraProjectionMode InProjectionMode,const FVector2D & InCameraFOV,const FVector2D & InGeometryFOV) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811683)

Комментарий исходника

```
Find final projection scale.
```

<a id="sym-811670"></a>

## FDisplayClusterWarpInFrustumFitPolicy::GetWarpBlendAPI

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 46 · prototype

```
bool FDisplayClusterWarpInFrustumFitPolicy::GetWarpBlendAPI(IDisplayClusterViewport * InViewport,const uint32 ContextNum,TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlend,TObjectPtr<UDisplayClusterInFrustumFitCameraComponent> & OutConfigurationCameraComponent) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811679)

Комментарий исходника

```
Return true, if this viewport context can be processed.
```

<a id="sym-811671"></a>

## FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryWorldAABBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 49 · prototype

```
bool FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryWorldAABBox(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,const float WorldScale,FDisplayClusterWarpAABB & OutUnitedGeometryWorldAABBox) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811684)

Комментарий исходника

```
Calculate united AABB for group of viewports:
```

<a id="sym-811672"></a>

## FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 58 · prototype

```
bool FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryFrustum(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,const int32 InContextNum,const float WorldScale,FDisplayClusterWarpProjection & OutUnitedGeometryWarpProjection)
```

[Разбор связанной реализации](symbols-0812.md#sym-811685)

Комментарий исходника

```
Calculate united geometry frustum for group of viewports

@param InViewports - viewports with warp geometry
@param InContextNum - context number (i.e., eye index)
@param WorldScale - world scale
@param OutUnitedGeometryWarpProjection (out) calculated
```

<a id="sym-811673"></a>

## FDisplayClusterWarpInFrustumFitPolicy::FSymmetricFrustumData::FSymmetricFrustumData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 64 · function

```
FDisplayClusterWarpInFrustumFitPolicy::FSymmetricFrustumData::FSymmetricFrustumData(const float InWorldScale,const FTransform & InCameraComponent2WorldTransform)
```

AST · строки 64–66

```
65 Инициализирует — : WorldScale(InWorldScale), CameraComponent2WorldTransform(InCameraComponent2WorldTransform)
66 Пустое тело функции.
```

<a id="sym-811674"></a>

## FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometrySymmetricFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 102 · prototype

```
bool FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometrySymmetricFrustum(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,const int32 InContextNum,FSymmetricFrustumData & InOutSymmetricFrustumData)
```

[Разбор связанной реализации](symbols-0812.md#sym-811686)

Комментарий исходника

```
Calculate united symmetric frustum for group of viewports:

@param InViewports - viewports with warp geometry
@param InContextNum - context number (i.e., eye index)
@param InOutSymmetricFrustumData - (in, out) data used by the iteration step logic.
```

<a id="sym-811675"></a>

## FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupBoundingBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 107 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupBoundingBox(ADisplayClusterRootActor * RootActor,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0812.md#sym-811658)

Комментарий исходника

```
Renders a debug visualization for the group bounding box
```

<a id="sym-811676"></a>

## FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy.h, строка 110 · prototype

```
void FDisplayClusterWarpInFrustumFitPolicy::DrawDebugGroupFrustum(ADisplayClusterRootActor * RootActor,UDisplayClusterInFrustumFitCameraComponent * CameraComponent,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0812.md#sym-811659)

Комментарий исходника

```
Renders a debug visualization for the group frustum
```

<a id="sym-811677"></a>

## FDisplayClusterWarpInFrustumFitPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicyFactory.cpp, строка 12 · function

```
TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> FDisplayClusterWarpInFrustumFitPolicyFactory::Create(const FString & InWarpPolicyType,const FString & InWarpPolicyName)
```

AST · строки 12–27

```
14 Объявляет — TSharedPtr<IDisplayClusterWarpPolicy, ESPMode::ThreadSafe> Result;
16 Если (InWarpPolicyType == UE::DisplayClusterWarpStrings::warp::InFrustumFit)
18   Записывает в Result значение MakeShared<FDisplayClusterWarpInFrustumFitPolicy, ESPMode::ThreadSafe>(InWarpPolicyName)
21 Если (Result.IsValid())
23   Вызывает UE_LOGF(LogDisplayClusterWarpInFrustumFitPolicy, Verbose, "Instantiating warp policy <%ls> id='%ls'", *InWarpPolicyType, *InWarpPolicyName)
26 Возвращает Result
```

<a id="sym-811678"></a>

## FDisplayClusterWarpInFrustumFitPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicyFactory.h, строка 16 · prototype

```
TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> FDisplayClusterWarpInFrustumFitPolicyFactory::Create(const FString & InWarpPolicyType,const FString & InWarpPolicyName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811677)

Комментарий исходника

```

IDisplayClusterWarpPolicyFactory
```

<a id="sym-811679"></a>

## FDisplayClusterWarpInFrustumFitPolicy::GetWarpBlendAPI

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 58 · function

```
bool FDisplayClusterWarpInFrustumFitPolicy::GetWarpBlendAPI(IDisplayClusterViewport * InViewport,const uint32 ContextNum,TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlend,TObjectPtr<UDisplayClusterInFrustumFitCameraComponent> & OutConfigurationCameraComponent) const
```

AST · строки 58–84

```
60 Если (!InViewport || !InViewport->GetProjectionPolicy().IsValid())
62   Возвращает false
66 Если (ContextNum != 0)
68   Возвращает false
72 Если (!InViewport->GetProjectionPolicy()->GetWarpBlendInterface(OutWarpBlend))
74   Возвращает false
77 Записывает в OutConfigurationCameraComponent значение Cast<UDisplayClusterInFrustumFitCameraComponent>(InViewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Configuration))
78 Если (!OutConfigurationCameraComponent)
80   Возвращает false
83 Возвращает true
```

<a id="sym-811680"></a>

## FDisplayClusterWarpInFrustumFitPolicy::BeginCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 86 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::BeginCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

AST · строки 86–135

```
88 Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend;
89 Объявляет — TObjectPtr<UDisplayClusterInFrustumFitCameraComponent> ConfigurationCameraComponent;
90 Если (!GetWarpBlendAPI(InViewport, ContextNum, WarpBlend, ConfigurationCameraComponent))
93   Завершает вызов без значения
96 Объявляет — FDisplayClusterWarpData& WarpData = WarpBlend->GetWarpData(ContextNum);
99 Если (WarpData.WarpEye.IsValid())
102   Если (GDisplayClusterWarpInFrustumFitPolicyUseStaticViewDirectionForMPCDIProfile2D && WarpBlend->GetWarpProfileType() == EDisplayClusterWarpProfileType::warp_2D)
105     Записывает в WarpData.WarpEye->OverrideViewDirection значение FVector(1, 0, 0)
107   Иначе
107     Если (ConfigurationCameraComponent->CameraViewTarget == EDisplayClusterWarpCameraViewTarget::MatchViewOrigin)
111       Записывает в WarpData.WarpEye->OverrideViewDirection значение WarpData.WarpEye->ViewPoint.Rotation.RotateVector(FVector::XAxisVector)
113     Иначе
113       Если (OptOverrideWorldViewTarget.IsSet())
115         Если (const USceneComponent* const OriginComp = InViewport->GetProjectionPolicy()->GetOriginComponent())
118           Объявляет — const FTransform World2OriginTransform = OriginComp->GetComponentTransform();
121           Объявляет — const FVector OriginViewTarget = World2OriginTransform.InverseTransformPosition(*OptOverrideWorldViewTarget);
122           Записывает в WarpData.WarpEye->OverrideViewTarget значение OriginViewTarget
125       Иначе
129         Завершает вызов без значения
134 Записывает в WarpData.bEnabledRotateFrustumToFitContextSize значение false
```

<a id="sym-811681"></a>

## FDisplayClusterWarpInFrustumFitPolicy::EndCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 137 · function

```
void FDisplayClusterWarpInFrustumFitPolicy::EndCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

AST · строки 137–165

```
139 Если (!OptUnitedGeometryWarpProjection.IsSet())
142   Завершает вызов без значения
145 Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend;
146 Объявляет — TObjectPtr<UDisplayClusterInFrustumFitCameraComponent> ConfigurationCameraComponent;
147 Если (!GetWarpBlendAPI(InViewport, ContextNum, WarpBlend, ConfigurationCameraComponent))
150   Завершает вызов без значения
153 Объявляет — FDisplayClusterWarpData& WarpData = WarpBlend->GetWarpData(ContextNum);
156 Объявляет — FDisplayClusterWarpProjection NewWarpProjection = ApplyInFrustumFit(InViewport, WarpData.WarpEye->World2LocalTransform, WarpData.WarpProjection);
157 Если (NewWarpProjection.IsValidProjection())
159   Записывает в WarpData.WarpProjection значение NewWarpProjection
163   Записывает в WarpData.bHasWarpPolicyChanges значение true
```

<a id="sym-811682"></a>

## FDisplayClusterWarpInFrustumFitPolicy::ApplyInFrustumFit

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 167 · function

```
FDisplayClusterWarpProjection FDisplayClusterWarpInFrustumFitPolicy::ApplyInFrustumFit(IDisplayClusterViewport * InViewport,const FTransform & World2OriginTransform,const FDisplayClusterWarpProjection & InWarpProjection) const
```

AST · строки 167–226

```
169 Вызывает check(OptUnitedGeometryWarpProjection.IsSet())
171 Объявляет — UDisplayClusterInFrustumFitCameraComponent* SceneCameraComponent = Cast<UDisplayClusterInFrustumFitCameraComponent>(InViewport->GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene));
172 Если (!SceneCameraComponent)
175   Возвращает FDisplayClusterWarpProjection()
179 Объявляет — const UDisplayClusterInFrustumFitCameraComponent& ConfigurationCameraComponent = SceneCameraComponent->GetConfigurationInFrustumFitCameraComponent(InViewport->GetConfiguration());
181 Объявляет — FDisplayClusterWarpProjection OutWarpProjection(InWarpProjection);
184 Объявляет — FMinimalViewInfo CameraViewInfo;
185 Вызывает SceneCameraComponent->GetDesiredView(InViewport->GetConfiguration(), CameraViewInfo)
188 Если (GDisplayClusterWarpInFrustumFitPolicyEnableCameraPositionFit)
190   Записывает в OutWarpProjection.CameraRotation значение World2OriginTransform.InverseTransformRotation(CameraViewInfo.Rotation.Quaternion()).Rotator()
191   Записывает в OutWarpProjection.CameraLocation значение World2OriginTransform.InverseTransformPosition(CameraViewInfo.Location)
196 Объявляет — FDisplayClusterWarpProjection ViewportAngles = InWarpProjection;
197 Объявляет — FDisplayClusterWarpProjection UnitedGeometryWarpProjection = *OptUnitedGeometryWarpProjection;
199 Объявляет — const FVector2D GeometryFOV(FMath::Abs( UnitedGeometryWarpProjection.Right - UnitedGeometryWarpProjection.Left), FMath::Abs(UnitedGeometryWarpProjection.Top - UnitedGeometryWarpProjection.Bottom));
204 Объявляет — const FVector2D ViewportMin((ViewportAngles.Left - UnitedGeometryWarpProjection.Left) / GeometryFOV.X, (ViewportAngles.Bottom - UnitedGeometryWarpProjection.Bottom) / GeometryFOV.Y);
205 Объявляет — const FVector2D ViewportMax((ViewportAngles.Right - UnitedGeometryWarpProjection.Left) / GeometryFOV.X, (ViewportAngles.Top - UnitedGeometryWarpProjection.Bottom) / GeometryFOV.Y);
208 Объявляет — const float CameraHalfFOVDegrees = CameraViewInfo.FOV * 0.5f;
209 Объявляет — const float CameraHalfFOVProjection = UnitedGeometryWarpProjection.ConvertDegreesToProjection(CameraHalfFOVDegrees);
210 Объявляет — const FVector2D CameraHalfFOV(CameraHalfFOVProjection, CameraHalfFOVProjection / CameraViewInfo.AspectRatio);
211 Объявляет — const FVector2D GeometryHalfFOV = GeometryFOV * 0.5;
214 Объявляет — const FVector2D FinalHalfFOV = FindFrustumFit(ConfigurationCameraComponent.CameraProjectionMode, CameraHalfFOV, GeometryHalfFOV);
216 Если (GDisplayClusterWarpInFrustumFitPolicyEnableProjectionAnglesFit)
219   Записывает в OutWarpProjection.Left значение -FinalHalfFOV.X + ViewportMin.X * FinalHalfFOV.X * 2
220   Записывает в OutWarpProjection.Right значение -FinalHalfFOV.X + ViewportMax.X * FinalHalfFOV.X * 2
221   Записывает в OutWarpProjection.Top значение -FinalHalfFOV.Y + ViewportMax.Y * FinalHalfFOV.Y * 2
222   Записывает в OutWarpProjection.Bottom значение -FinalHalfFOV.Y + ViewportMin.Y * FinalHalfFOV.Y * 2
225 Возвращает OutWarpProjection
```

<a id="sym-811683"></a>

## FDisplayClusterWarpInFrustumFitPolicy::FindFrustumFit

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 228 · function

```
FVector2D FDisplayClusterWarpInFrustumFitPolicy::FindFrustumFit(const EDisplayClusterWarpCameraProjectionMode InProjectionMode,const FVector2D & InCameraFOV,const FVector2D & InGeometryFOV) const
```

AST · строки 228–268

```
230 Объявляет — FVector2D OutFOV(InCameraFOV);
232 Объявляет — double DestAspectRatio = InGeometryFOV.X / InGeometryFOV.Y;
234 Выбор ветви — switch (InProjectionMode)
236   Ветка EDisplayClusterWarpCameraProjectionMode::Fit
237     Если (InCameraFOV.Y * DestAspectRatio < InCameraFOV.X)
239       Записывает в OutFOV.Y значение InCameraFOV.Y
240       Записывает в OutFOV.X значение OutFOV.Y * DestAspectRatio
242     Иначе
245       Записывает в OutFOV.X значение InCameraFOV.X
246       Записывает в OutFOV.Y значение OutFOV.X / DestAspectRatio
248     Выходит из ближайшего цикла или switch — break;
250   Ветка EDisplayClusterWarpCameraProjectionMode::Fill
251     Если (InCameraFOV.Y * DestAspectRatio > InCameraFOV.X)
253       Записывает в OutFOV.Y значение InCameraFOV.Y
254       Записывает в OutFOV.X значение OutFOV.Y * DestAspectRatio
258     Иначе
261       Записывает в OutFOV.X значение InCameraFOV.X
262       Записывает в OutFOV.Y значение OutFOV.X / DestAspectRatio
264     Выходит из ближайшего цикла или switch — break;
267 Возвращает OutFOV
```

<a id="sym-811684"></a>

## FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryWorldAABBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 270 · function

```
bool FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryWorldAABBox(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,const float WorldScale,FDisplayClusterWarpAABB & OutUnitedGeometryWorldAABBox) const
```

AST · строки 270–298

```
273 Записывает в OutUnitedGeometryWorldAABBox значение FDisplayClusterWarpAABB()
275 Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : InViewports)
277   Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend;
278   Если (!Viewport.IsValid() || !Viewport->GetProjectionPolicy().IsValid() || !Viewport->GetProjectionPolicy()->GetWarpBlendInterface(WarpBlend) || !WarpBlend->UpdateGeometryContext(WorldScale))
283     Возвращает false
286   Объявляет — const USceneComponent* const OriginComp = Viewport->GetProjectionPolicy()->GetOriginComponent();
287   Если (!OriginComp)
289     Возвращает false
293   Объявляет — const FBox WorldSpaceAABBox = WarpBlend->GetGeometryContext().AABBox.TransformBy(OriginComp->GetComponentTransform());
294   Обновляет OutUnitedGeometryWorldAABBox операцией += с WorldSpaceAABBox
297 Возвращает true
```

<a id="sym-811685"></a>

## FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 300 · function

```
bool FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometryFrustum(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,const int32 InContextNum,const float WorldScale,FDisplayClusterWarpProjection & OutUnitedGeometryWarpProjection)
```

AST · строки 300–359

```
304 Вызывает check(!OptUnitedGeometryWarpProjection.IsSet())
306 Вызывает OutUnitedGeometryWarpProjection.ResetProjectionAngles()
308 Объявляет — bool bResult = true;
309 Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& Viewport : InViewports)
311   Объявляет — TSharedPtr<IDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend;
312   Если (!Viewport.IsValid() || !Viewport->GetProjectionPolicy().IsValid() || !Viewport->GetProjectionPolicy()->GetWarpBlendInterface(WarpBlend))
316     Возвращает false
321   Объявляет — FVector ViewOffset = FVector::ZeroVector;
322   Объявляет — FVector ViewLocation;
323   Объявляет — FRotator ViewRotation;
324   Если (!Viewport->GetViewPointCameraEye(InContextNum, ViewLocation, ViewRotation, ViewOffset))
326     Возвращает false
329   Объявляет — const USceneComponent* const OriginComp = Viewport->GetProjectionPolicy()->GetOriginComponent();
330   Если (!OriginComp)
332     Возвращает false
336   Объявляет — TSharedPtr<FDisplayClusterWarpEye, ESPMode::ThreadSafe> WarpEye = MakeShared<FDisplayClusterWarpEye, ESPMode::ThreadSafe>(Viewport, 0);
338   Записывает в WarpEye->World2LocalTransform значение (OriginComp ? OriginComp->GetComponentTransform() : FTransform::Identity)
341   Записывает в WarpEye->ViewPoint.Location значение WarpEye->World2LocalTransform.InverseTransformPosition(ViewLocation - ViewOffset)
342   Записывает в WarpEye->ViewPoint.EyeOffset значение WarpEye->World2LocalTransform.InverseTransformPosition(ViewLocation) - WarpEye->ViewPoint.Location
343   Записывает в WarpEye->ViewPoint.Rotation значение WarpEye->World2LocalTransform.InverseTransformRotation(ViewRotation.Quaternion()).Rotator()
345   Записывает в WarpEye->WorldScale значение WorldScale
346   Записывает в WarpEye->WarpPolicy значение SharedThis(this)
348   Если (!WarpBlend->CalcFrustumContext(WarpEye))
350     Записывает в bResult значение false
354   Объявляет — const FDisplayClusterWarpData& WarpData = WarpBlend->GetWarpData(InContextNum);
355   Вызывает OutUnitedGeometryWarpProjection.ExpandProjectionAngles(WarpData.GeometryWarpProjection)
358 Возвращает bResult
```

<a id="sym-811686"></a>

## FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometrySymmetricFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/Policy/InFrustumFit/DisplayClusterWarpInFrustumFitPolicy_Math.cpp, строка 361 · function

```
bool FDisplayClusterWarpInFrustumFitPolicy::CalcUnitedGeometrySymmetricFrustum(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports,const int32 InContextNum,FSymmetricFrustumData & InOutSymmetricFrustumData)
```

AST · строки 361–462

```
363 Вызывает check(OptOverrideWorldViewTarget.IsSet())
365 Если (++InOutSymmetricFrustumData.IterationNum > GDisplayClusterWarpInFrustumFitPolicySymmetricMaxIterations)
368   Записывает в InOutSymmetricFrustumData.IterationNum значение INDEX_NONE
370   Возвращает false
374 Вызывает InOutSymmetricFrustumData.NewWorldViewTarget.Reset()
375 Вызывает InOutSymmetricFrustumData.NewUnitedSymmetricWarpProjection.Reset()
378 Объявляет — FDisplayClusterWarpProjection UnitedGeometryWarpProjection;
380 Объявляет — const double OffsetH = 0.5 * (UnitedGeometryWarpProjection.Left + UnitedGeometryWarpProjection.Right);
381 Объявляет — const double OffsetV = 0.5 * (UnitedGeometryWarpProjection.Bottom + UnitedGeometryWarpProjection.Top);
383 Объявляет — const double OffsetDegreesH = UnitedGeometryWarpProjection.ConvertProjectionToDegrees(OffsetH);
384 Объявляет — const double OffsetDegreesV = UnitedGeometryWarpProjection.ConvertProjectionToDegrees(OffsetV);
386 Объявляет — const bool bFrustumValid = CalcUnitedGeometryFrustum(InViewports, InContextNum, InOutSymmetricFrustumData.WorldScale, UnitedGeometryWarpProjection);
387 Если (bFrustumValid)
389   Объявляет — const double MaxOffset = FMath::Max(FMath::Abs(OffsetH), FMath::Abs(OffsetV));
392   Если (!InOutSymmetricFrustumData.BestSymmetricWarpProjection.IsSet() || InOutSymmetricFrustumData.BestSymmetricWarpProjection->Key > MaxOffset)
395     Записывает в InOutSymmetricFrustumData.BestSymmetricWarpProjection значение { MaxOffset , UnitedGeometryWarpProjection }
396     Записывает в InOutSymmetricFrustumData.BestWorldViewTarget значение *OptOverrideWorldViewTarget
399   Если (InOutSymmetricFrustumData.BestSymmetricWarpProjection->Key < MaxOffset)
404     Записывает в InOutSymmetricFrustumData.IterationNum значение INDEX_NONE
406     Возвращает false
410   Если (FMath::Max(FMath::Abs(OffsetDegreesH), FMath::Abs(OffsetDegreesV)) <= FMath::Abs(GDisplayClusterWarpInFrustumFitPolicySymmetricPrecision))
413     Записывает в InOutSymmetricFrustumData.NewUnitedSymmetricWarpProjection значение UnitedGeometryWarpProjection
415     Возвращает true
418 Иначе
421   Если (InOutSymmetricFrustumData.IterationNum > 1)
424     Возвращает false
429 Объявляет — const FVector ViewTarget = InOutSymmetricFrustumData.CameraComponent2WorldTransform.InverseTransformPosition(*OptOverrideWorldViewTarget);
430 Объявляет — const double ViewTargetSize = ViewTarget.Length();
434 Объявляет — const FVector ViewDirection = ViewTarget.GetSafeNormal();
435 Объявляет — const FMatrix Projection2Local = (FMath::Abs(ViewDirection.Z) < (1.f - KINDA_SMALL_NUMBER)) ? FRotationMatrix::MakeFromXZ(ViewDirection, FVector(0.f, 0.f, 1.f)) : FRotationMatrix::MakeFromXY(ViewDirection, FVector(0.f, 1.f, 0.f));
440 Объявляет — const FRotator CorrectionRotator(OffsetDegreesV, OffsetDegreesH, 0);
441 Объявляет — const FVector ProjectionNewViewDirection = CorrectionRotator.RotateVector(FVector::XAxisVector);
444 Объявляет — const FVector NewViewDirection = Projection2Local.GetUnitAxis(EAxis::X) * ProjectionNewViewDirection.X + Projection2Local.GetUnitAxis(EAxis::Y) * ProjectionNewViewDirection.Y + Projection2Local.GetUnitAxis(EAxis::Z) * ProjectionNewViewDirection.Z;
450 Объявляет — const FVector NewViewTarget = NewViewDirection * ViewTargetSize;
453 Объявляет — const FVector NewWorldViewTarget = InOutSymmetricFrustumData.CameraComponent2WorldTransform.TransformPosition(NewViewTarget);
456 Записывает в InOutSymmetricFrustumData.NewWorldViewTarget значение NewWorldViewTarget
459 Записывает в InOutSymmetricFrustumData.NewUnitedSymmetricWarpProjection значение UnitedGeometryWarpProjection
461 Возвращает false
```

<a id="sym-811687"></a>

## FDisplayClusterWarpBlend::FDisplayClusterWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 40 · function

```
FDisplayClusterWarpBlend::FDisplayClusterWarpBlend()
```

Передаёт управление WarpData.AddDefaulted с аргументами 2. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает WarpData.AddDefaulted(2)
```

<a id="sym-811688"></a>

## FDisplayClusterWarpBlend::~FDisplayClusterWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 45 · function

```
FDisplayClusterWarpBlend::~FDisplayClusterWarpBlend()
```

Передаёт управление GeometryContext.GeometryProxy.ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает GeometryContext.GeometryProxy.ReleaseResources()
```

<a id="sym-811689"></a>

## FDisplayClusterWarpBlend::MarkWarpGeometryComponentDirty

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 51 · function

```
bool FDisplayClusterWarpBlend::MarkWarpGeometryComponentDirty(const FName & InComponentName)
```

Возвращает результат GeometryContext.GeometryProxy.MarkWarpFrustumGeometryComponentDirty с аргументами InComponentName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GeometryContext.GeometryProxy.MarkWarpFrustumGeometryComponentDirty(InComponentName)
```

<a id="sym-811690"></a>

## FDisplayClusterWarpBlend::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 56 · function

```
bool FDisplayClusterWarpBlend::ShouldSupportICVFX() const
```

AST · строки 56–64

```
58 Если (GetWarpProfileType() == EDisplayClusterWarpProfileType::warp_A3D)
60   Возвращает true
63 Возвращает false
```

<a id="sym-811691"></a>

## FDisplayClusterWarpBlend::UpdateGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 66 · function

```
bool FDisplayClusterWarpBlend::UpdateGeometryContext(const float InWorldScale)
```

Возвращает результат GeometryContext.UpdateGeometryContext с аргументами InWorldScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GeometryContext.UpdateGeometryContext(InWorldScale)
```

<a id="sym-811692"></a>

## FDisplayClusterWarpBlend::GetGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 71 · function

```
const FDisplayClusterWarpGeometryContext & FDisplayClusterWarpBlend::GetGeometryContext() const
```

Границы Ctags · строки 71–74

```
73 Возвращает GeometryContext.Context
```

<a id="sym-811693"></a>

## FDisplayClusterWarpBlend::CalcFrustumContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 76 · function

```
bool FDisplayClusterWarpBlend::CalcFrustumContext(const TSharedPtr<FDisplayClusterWarpEye,ESPMode::ThreadSafe> & InWarpEye)
```

AST · строки 76–113

```
78 Вызывает check(WarpData.IsValidIndex(InWarpEye->ContextNum))
81 Объявляет — FDisplayClusterWarpData& CurrentWarpData = WarpData[InWarpEye->ContextNum];
83 Записывает в CurrentWarpData.WarpEye значение InWarpEye
85 Записывает в CurrentWarpData.bValid значение false
86 Записывает в CurrentWarpData.bHasWarpPolicyChanges значение false
88 Если (!InWarpEye.IsValid())
90   Возвращает false
93 Объявляет — FDisplayClusterWarpBlendMath_Frustum Frustum(CurrentWarpData, GeometryContext);
95 Если (!GeometryContext.UpdateGeometryContext(InWarpEye->WorldScale))
98   Возвращает false
102 Вызывает BeginCalcFrustum(InWarpEye)
104 Если (!Frustum.CalcFrustum())
106   Возвращает false
110 Записывает в CurrentWarpData.bValid значение true
112 Возвращает true
```

<a id="sym-811694"></a>

## FDisplayClusterWarpBlend::BeginCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 115 · function

```
void FDisplayClusterWarpBlend::BeginCalcFrustum(const TSharedPtr<FDisplayClusterWarpEye,ESPMode::ThreadSafe> & InWarpEye)
```

AST · строки 115–126

```
117 Вызывает check(InWarpEye.IsValid())
119 Если (InWarpEye->WarpPolicy.IsValid())
121   Если (IDisplayClusterViewport* Viewport = InWarpEye->GetViewport())
123     Вызывает InWarpEye->WarpPolicy->BeginCalcFrustum(Viewport, InWarpEye->ContextNum)
```

<a id="sym-811695"></a>

## FDisplayClusterWarpBlend::GetWarpData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 128 · function

```
FDisplayClusterWarpData & FDisplayClusterWarpBlend::GetWarpData(const uint32 ContextNum)
```

Границы Ctags · строки 128–134

```
130 Вызывает check(WarpData.IsValidIndex(ContextNum))
132 Возвращает WarpData[ContextNum]
```

<a id="sym-811696"></a>

## FDisplayClusterWarpBlend::GetWarpData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 136 · function

```
const FDisplayClusterWarpData & FDisplayClusterWarpBlend::GetWarpData(const uint32 ContextNum) const
```

Границы Ctags · строки 136–142

```
138 Вызывает check(WarpData.IsValidIndex(ContextNum))
140 Возвращает WarpData[ContextNum]
```

<a id="sym-811697"></a>

## FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 144 · function

```
UMeshComponent * FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bExistingComponent) const
```

Возвращает результат GetOrCreatePreviewMeshComponentImpl с аргументами InViewport, false, bExistingComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает GetOrCreatePreviewMeshComponentImpl(InViewport, false, bExistingComponent)
```

<a id="sym-811698"></a>

## FDisplayClusterWarpBlend::GetOrCreatePreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 149 · function

```
UMeshComponent * FDisplayClusterWarpBlend::GetOrCreatePreviewEditableMeshComponent(IDisplayClusterViewport * InViewport) const
```

AST · строки 149–153

```
151 Объявляет — bool bExistingComponentDummy;
152 Возвращает GetOrCreatePreviewMeshComponentImpl(InViewport, true, bExistingComponentDummy)
```

<a id="sym-811699"></a>

## FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponentImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 155 · function

```
UMeshComponent * FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponentImpl(IDisplayClusterViewport * InViewport,bool bEditableMesh,bool & bExistingComponent) const
```

AST · строки 155–260

```
157 Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe> ProjectionPolicy = InViewport ? InViewport->GetProjectionPolicy() : nullptr;
159 Выбор ветви — switch(GetWarpGeometryType())
161   Ветка EDisplayClusterWarpGeometryType::WarpMesh
162   Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
164     Если (USceneComponent* PreviewMeshComponent = GeometryContext.GeometryProxy.PreviewMeshComponentRef.GetOrFindSceneComponent())
166       Если (PreviewMeshComponent->IsA<UMeshComponent>())
168         Объявляет — UMeshComponent* ExistMeshComponent = static_cast<UMeshComponent*>(PreviewMeshComponent);
170         Если (bEditableMesh)
173           Записывает в bExistingComponent значение false
176           Объявляет — USceneComponent* SceneOriginComp = ProjectionPolicy->GetPreviewEditableMeshOriginComponent(InViewport);
178           Объявляет — const FString CompName = FString::Printf(TEXT("DCWarpBlend_EditableMesh_%s"), *ProjectionPolicy->GetId());
179           Объявляет — const EObjectFlags ObjectFlags = EObjectFlags::RF_DuplicateTransient | RF_Transient | RF_TextExportTransient;
180           Если (UMeshComponent* PreviewMeshComponentCopy = NewObject<UMeshComponent>(SceneOriginComp, ExistMeshComponent->GetClass(), *CompName, ObjectFlags, ExistMeshComponent))
182             Вызывает PreviewMeshComponentCopy->RegisterComponent()
183             Вызывает PreviewMeshComponentCopy->AttachToComponent(SceneOriginComp, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
184             Вызывает PreviewMeshComponentCopy->SetHiddenInGame(true)
186             Ветка препроцессора — #if WITH_EDITOR
187               Вызывает PreviewMeshComponentCopy->SetIsVisualizationComponent(true)
190             Возвращает PreviewMeshComponentCopy
193         Иначе
195           Записывает в bExistingComponent значение true
197           Возвращает ExistMeshComponent
203     Возвращает nullptr
205   Ветка EDisplayClusterWarpGeometryType::WarpMap
206     Если (ProjectionPolicy.IsValid())
209       Если (USceneComponent* PreviewMeshComponent = GeometryContext.GeometryProxy.PreviewMeshComponentRef.GetOrFindSceneComponent())
211         Если (PreviewMeshComponent->IsA<UMeshComponent>())
213           Объявляет — UMeshComponent* ExistMeshComponent = static_cast<UMeshComponent*>(PreviewMeshComponent);
215           Записывает в bExistingComponent значение true
216           Возвращает ExistMeshComponent
221       Записывает в bExistingComponent значение false
224       Объявляет — const uint32 PreviewGeometryDimLimit = 128;
226       Объявляет — USceneComponent* PreviewOriginComp = bEditableMesh ? ProjectionPolicy->GetPreviewEditableMeshOriginComponent(InViewport) : ProjectionPolicy->GetPreviewMeshOriginComponent(InViewport);
229       Объявляет — FDisplayClusterWarpGeometryOBJ MeshData;
230       Если (PreviewOriginComp && ExportWarpMapGeometry(MeshData, PreviewGeometryDimLimit))
232         Объявляет — const FString CompName = FString::Printf(TEXT("DCWarpBlend_PFM_%s_mesh"), *ProjectionPolicy->GetId());
235         Объявляет — UProceduralMeshComponent* MeshComp = NewObject<UProceduralMeshComponent>(PreviewOriginComp, FName(*CompName), EObjectFlags::RF_DuplicateTransient | RF_Transient | RF_TextExportTransient);
236         Если (MeshComp)
238           Вызывает MeshComp->RegisterComponent()
239           Вызывает MeshComp->AttachToComponent(PreviewOriginComp, FAttachmentTransformRules(EAttachmentRule::KeepRelative, false))
240           Вызывает MeshComp->CreateMeshSection(0, MeshData.Vertices, MeshData.Triangles, MeshData.Normal, MeshData.UV, TArray<FColor>(), TArray<FProcMeshTangent>(), false)
241           Ветка препроцессора — #if WITH_EDITOR
242             Вызывает MeshComp->SetIsVisualizationComponent(true)
246           Вызывает MeshComp->SetHiddenInGame(true)
248           Возвращает MeshComp
253     Выходит из ближайшего цикла или switch — break;
255   Ветка default
256     Выходит из ближайшего цикла или switch — break;
259 Возвращает nullptr
```

<a id="sym-811700"></a>

## FDisplayClusterWarpBlend::ExportWarpMapGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 262 · function

```
bool FDisplayClusterWarpBlend::ExportWarpMapGeometry(FDisplayClusterWarpGeometryOBJ & OutMeshData,uint32 InMaxDimension) const
```

Возвращает результат FDisplayClusterWarpBlendExporter_WarpMap::ExportWarpMap с аргументами GeometryContext, OutMeshData, InMaxDimension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FDisplayClusterWarpBlendExporter_WarpMap::ExportWarpMap(GeometryContext, OutMeshData, InMaxDimension)
```

<a id="sym-811701"></a>

## FDisplayClusterWarpBlend::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 267 · function

```
bool FDisplayClusterWarpBlend::HandleStartScene(IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–270

```
269 Возвращает true
```

<a id="sym-811702"></a>

## FDisplayClusterWarpBlend::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.cpp, строка 272 · function

```
void FDisplayClusterWarpBlend::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 272–273

```
273 Пустое тело функции.
```

<a id="sym-811703"></a>

## FDisplayClusterWarpBlend::FDisplayClusterWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 18 · prototype

```
FDisplayClusterWarpBlend::FDisplayClusterWarpBlend()
```

[Разбор связанной реализации](symbols-0812.md#sym-811687)

<a id="sym-811704"></a>

## FDisplayClusterWarpBlend::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 23 · function

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlend::ToSharedPtr()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AsShared()
```

<a id="sym-811705"></a>

## FDisplayClusterWarpBlend::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 28 · function

```
TSharedPtr<const IDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlend::ToSharedPtr() const
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает AsShared()
```

<a id="sym-811706"></a>

## FDisplayClusterWarpBlend::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 33 · prototype

```
bool FDisplayClusterWarpBlend::HandleStartScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811701)

<a id="sym-811707"></a>

## FDisplayClusterWarpBlend::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 34 · prototype

```
void FDisplayClusterWarpBlend::HandleEndScene(IDisplayClusterViewport * InViewport)
```

[Разбор связанной реализации](symbols-0812.md#sym-811702)

<a id="sym-811708"></a>

## FDisplayClusterWarpBlend::MarkWarpGeometryComponentDirty

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 36 · prototype

```
bool FDisplayClusterWarpBlend::MarkWarpGeometryComponentDirty(const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811689)

<a id="sym-811709"></a>

## FDisplayClusterWarpBlend::UpdateGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 38 · prototype

```
bool FDisplayClusterWarpBlend::UpdateGeometryContext(const float InWorldScale)
```

[Разбор связанной реализации](symbols-0812.md#sym-811691)

<a id="sym-811710"></a>

## FDisplayClusterWarpBlend::GetGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 39 · prototype

```
const FDisplayClusterWarpGeometryContext & FDisplayClusterWarpBlend::GetGeometryContext() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811692)

<a id="sym-811711"></a>

## FDisplayClusterWarpBlend::CalcFrustumContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 41 · prototype

```
bool FDisplayClusterWarpBlend::CalcFrustumContext(const TSharedPtr<FDisplayClusterWarpEye,ESPMode::ThreadSafe> & InWarpEye)
```

[Разбор связанной реализации](symbols-0812.md#sym-811693)

<a id="sym-811712"></a>

## FDisplayClusterWarpBlend::GetTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 44 · function

```
class:FRHITexture * FDisplayClusterWarpBlend::GetTexture(EDisplayClusterWarpBlendTextureType TextureType) const
```

AST · строки 44–48

```
46 Объявляет — const TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> pTexture = GeometryContext.GeometryProxy.ImplGetTexture(TextureType);
47 Возвращает pTexture.IsValid() ? pTexture->GetRHITexture() : nullptr
```

<a id="sym-811713"></a>

## FDisplayClusterWarpBlend::GetTextureInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 50 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlend::GetTextureInterface(EDisplayClusterWarpBlendTextureType InTextureType) const
```

Возвращает результат GeometryContext.GeometryProxy.ImplGetTexture с аргументами InTextureType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GeometryContext.GeometryProxy.ImplGetTexture(InTextureType)
```

<a id="sym-811714"></a>

## FDisplayClusterWarpBlend::GetAlphaMapEmbeddedGamma

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 55 · function

```
float FDisplayClusterWarpBlend::GetAlphaMapEmbeddedGamma() const
```

AST · строки 55–58

```
57 Возвращает GeometryContext.GeometryProxy.AlphaMapEmbeddedGamma
```

<a id="sym-811715"></a>

## FDisplayClusterWarpBlend::GetWarpMeshProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 60 · function

```
const IDisplayClusterRender_MeshComponentProxy * FDisplayClusterWarpBlend::GetWarpMeshProxy_RenderThread() const
```

Возвращает результат GeometryContext.GeometryProxy.GetWarpMeshProxy_RenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает GeometryContext.GeometryProxy.GetWarpMeshProxy_RenderThread()
```

<a id="sym-811716"></a>

## FDisplayClusterWarpBlend::GetWarpProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 66 · function

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlend::GetWarpProfileType() const
```

AST · строки 66–69

```
68 Возвращает GeometryContext.GeometryProxy.MPCDIAttributes.ProfileType
```

<a id="sym-811717"></a>

## FDisplayClusterWarpBlend::GetWarpGeometryType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 71 · function

```
EDisplayClusterWarpGeometryType FDisplayClusterWarpBlend::GetWarpGeometryType() const
```

AST · строки 71–74

```
73 Возвращает GeometryContext.GeometryProxy.GeometryType
```

<a id="sym-811718"></a>

## FDisplayClusterWarpBlend::GetWarpFrustumGeometryType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 76 · function

```
EDisplayClusterWarpFrustumGeometryType FDisplayClusterWarpBlend::GetWarpFrustumGeometryType() const
```

AST · строки 76–79

```
78 Возвращает GeometryContext.GeometryProxy.FrustumGeometryType
```

<a id="sym-811719"></a>

## FDisplayClusterWarpBlend::GetMPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 81 · function

```
const FDisplayClusterWarpMPCDIAttributes & FDisplayClusterWarpBlend::GetMPCDIAttributes() const
```

Границы Ctags · строки 81–84

```
83 Возвращает GeometryContext.GeometryProxy.MPCDIAttributes
```

<a id="sym-811720"></a>

## FDisplayClusterWarpBlend::ExportWarpMapGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 86 · prototype

```
bool FDisplayClusterWarpBlend::ExportWarpMapGeometry(FDisplayClusterWarpGeometryOBJ & OutMeshData,uint32 InMaxDimension=0) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811700)

<a id="sym-811721"></a>

## FDisplayClusterWarpBlend::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 88 · prototype

```
bool FDisplayClusterWarpBlend::ShouldSupportICVFX() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811690)

<a id="sym-811722"></a>

## FDisplayClusterWarpBlend::GetWarpData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 90 · prototype

```
FDisplayClusterWarpData & FDisplayClusterWarpBlend::GetWarpData(const uint32 ContextNum)
```

[Разбор связанной реализации](symbols-0812.md#sym-811695)

<a id="sym-811723"></a>

## FDisplayClusterWarpBlend::GetWarpData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 91 · prototype

```
const FDisplayClusterWarpData & FDisplayClusterWarpBlend::GetWarpData(const uint32 ContextNum) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811696)

<a id="sym-811724"></a>

## FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 93 · prototype

```
UMeshComponent * FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bExistingComponent) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811697)

<a id="sym-811725"></a>

## FDisplayClusterWarpBlend::GetOrCreatePreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 94 · prototype

```
UMeshComponent * FDisplayClusterWarpBlend::GetOrCreatePreviewEditableMeshComponent(IDisplayClusterViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811698)

<a id="sym-811726"></a>

## FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponentImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 106 · prototype

```
UMeshComponent * FDisplayClusterWarpBlend::GetOrCreatePreviewMeshComponentImpl(IDisplayClusterViewport * InViewport,bool bEditableMesh,bool & bExistingComponent) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811699)

Комментарий исходника

```
Get or create a mesh component for previewing

@param InViewport - The viewport that do this request 
@param bCreateCopy - true to always create a copy of the mesh
@param bExistingComponent - (out) true if the mesh component is not a copy
```

<a id="sym-811727"></a>

## FDisplayClusterWarpBlend::BeginCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend.h, строка 109 · prototype

```
void FDisplayClusterWarpBlend::BeginCalcFrustum(const TSharedPtr<FDisplayClusterWarpEye,ESPMode::ThreadSafe> & InWarpEye)
```

[Разбор связанной реализации](symbols-0812.md#sym-811694)

Комментарий исходника

```
Begin frustum calc.
```

<a id="sym-811728"></a>

## FDisplayClusterWarpBlend_GeometryContext::UpdateGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.cpp, строка 9 · function

```
bool FDisplayClusterWarpBlend_GeometryContext::UpdateGeometryContext(const double InWorldScale)
```

AST · строки 9–30

```
11 Если (!GeometryProxy.UpdateFrustumGeometry())
13   Возвращает false
17 Записывает в Context.GeometryToOrigin значение GeometryProxy.GeometryCache.GeometryToOrigin.ToMatrixWithScale()
19 Записывает в Context.SurfaceViewNormal значение Context.GeometryToOrigin.TransformVector(GeometryProxy.GeometryCache.SurfaceViewNormal)
20 Записывает в Context.SurfaceViewPlane значение Context.GeometryToOrigin.TransformVector(GeometryProxy.GeometryCache.SurfaceViewPlane)
24 Объявляет — FBox TransformedBox = GeometryProxy.GeometryCache.AABBox.TransformBy(Context.GeometryToOrigin);
26 Записывает в Context.AABBox.Max значение TransformedBox.Max * InWorldScale
27 Записывает в Context.AABBox.Min значение TransformedBox.Min * InWorldScale
29 Возвращает true
```

<a id="sym-811729"></a>

## FDisplayClusterWarpBlend_GeometryContext::GetTextureMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.cpp, строка 32 · function

```
FMatrix FDisplayClusterWarpBlend_GeometryContext::GetTextureMatrix() const
```

AST · строки 32–57

```
34 Выбор ветви — switch (GetWarpProfileType())
36   Ветка EDisplayClusterWarpProfileType::warp_A3D
38     Возвращает FMatrix( FPlane(0.5f, 0, 0, 0), FPlane(0, -0.5f, 0, 0), FPlane(0, 0, 1, 0), FPlane(0.5f, 0.5f, 0, 1))
44   Ветка EDisplayClusterWarpProfileType::warp_2D
46     Возвращает FMatrix( FPlane(1, 0, 0, 0), FPlane(0, -1, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 1, 0, 1))
52   Ветка default
53     Выходит из ближайшего цикла или switch — break;
56 Возвращает FMatrix::Identity
```

<a id="sym-811730"></a>

## FDisplayClusterWarpBlend_GeometryContext::GetRegionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.cpp, строка 59 · function

```
FMatrix FDisplayClusterWarpBlend_GeometryContext::GetRegionMatrix() const
```

AST · строки 59–75

```
61 Если (Context.bUseRegionMatrix)
63   Объявляет — const FVector2D& Size = GeometryProxy.MPCDIAttributes.Region.Size;
64   Объявляет — const FVector2D& Pos = GeometryProxy.MPCDIAttributes.Region.Pos;
67   Возвращает FMatrix( FPlane(Size.X, 0, 0, 0), FPlane(0, Size.Y, 0, 0), FPlane(0, 0, 1, 0), FPlane(Pos.X, Pos.Y, 0, 1))
74 Возвращает FMatrix::Identity
```

<a id="sym-811731"></a>

## FDisplayClusterWarpBlend_GeometryContext::FDisplayClusterWarpBlend_GeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 14 · function

```
FDisplayClusterWarpBlend_GeometryContext::FDisplayClusterWarpBlend_GeometryContext()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-811732"></a>

## FDisplayClusterWarpBlend_GeometryContext::~FDisplayClusterWarpBlend_GeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 17 · function

```
FDisplayClusterWarpBlend_GeometryContext::~FDisplayClusterWarpBlend_GeometryContext()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-811733"></a>

## FDisplayClusterWarpBlend_GeometryContext::UpdateGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 23 · prototype

```
bool FDisplayClusterWarpBlend_GeometryContext::UpdateGeometryContext(const double InWorldScale)
```

[Разбор связанной реализации](symbols-0812.md#sym-811728)

Комментарий исходника

```
Update internal geometry context (AABB, matrices, etc)
```

<a id="sym-811734"></a>

## FDisplayClusterWarpBlend_GeometryContext::GetTextureMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 26 · prototype

```
FMatrix FDisplayClusterWarpBlend_GeometryContext::GetTextureMatrix() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811729)

Комментарий исходника

```
Get matrix for WarpMap texture.
```

<a id="sym-811735"></a>

## FDisplayClusterWarpBlend_GeometryContext::GetRegionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 29 · prototype

```
FMatrix FDisplayClusterWarpBlend_GeometryContext::GetRegionMatrix() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811730)

Комментарий исходника

```
Obtaining a matrix for the area on the input texture (mpcdi 2d profile).
```

<a id="sym-811736"></a>

## FDisplayClusterWarpBlend_GeometryContext::GetWarpProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 32 · function

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlend_GeometryContext::GetWarpProfileType() const
```

AST · строки 32–35

```
34 Возвращает GeometryProxy.MPCDIAttributes.ProfileType
```

<a id="sym-811737"></a>

## FDisplayClusterWarpBlend_GeometryContext::SetWarpProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryContext.h, строка 38 · function

```
void FDisplayClusterWarpBlend_GeometryContext::SetWarpProfileType(const EDisplayClusterWarpProfileType InWarpProfileType)
```

Выполняет присваивание GeometryProxy.MPCDIAttributes.ProfileType из InWarpProfileType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в GeometryProxy.MPCDIAttributes.ProfileType значение InWarpProfileType
```

<a id="sym-811738"></a>

## FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 16 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometry()
```

AST · строки 16–48

```
18 Записывает в bIsGeometryValid значение false
19 Выбор ветви — switch (FrustumGeometryType)
21   Ветка EDisplayClusterWarpFrustumGeometryType::WarpMesh
22     Записывает в bIsGeometryValid значение ImplUpdateFrustumGeometry_WarpMesh()
23     Выходит из ближайшего цикла или switch — break;
25   Ветка EDisplayClusterWarpFrustumGeometryType::WarpProceduralMesh
26     Записывает в bIsGeometryValid значение ImplUpdateFrustumGeometry_WarpProceduralMesh()
27     Выходит из ближайшего цикла или switch — break;
29   Ветка EDisplayClusterWarpFrustumGeometryType::WarpMap
30     Записывает в bIsGeometryValid значение ImplUpdateFrustumGeometry_WarpMap()
31     Выходит из ближайшего цикла или switch — break;
33   Ветка EDisplayClusterWarpFrustumGeometryType::MPCDIAttributes
34     Записывает в bIsGeometryValid значение ImplUpdateFrustumGeometry_MPCDIAttributes()
35     Выходит из ближайшего цикла или switch — break;
37   Ветка default
38     Выходит из ближайшего цикла или switch — break;
41 Если (!bIsGeometryValid)
44   Записывает в bIsGeometryCacheValid значение false
47 Возвращает bIsGeometryValid
```

<a id="sym-811739"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetWarpMeshProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 50 · function

```
const IDisplayClusterRender_MeshComponentProxy * FDisplayClusterWarpBlend_GeometryProxy::GetWarpMeshProxy_RenderThread() const
```

AST · строки 50–65

```
52 Вызывает check(IsInRenderingThread())
54 Выбор ветви — switch (GeometryType)
56   Ветка EDisplayClusterWarpGeometryType::WarpMesh
57   Ветка EDisplayClusterWarpGeometryType::WarpProceduralMesh
58     Возвращает WarpMeshComponent.IsValid() ? WarpMeshComponent->GetMeshComponentProxy_RenderThread() : nullptr
60   Ветка default
61     Выходит из ближайшего цикла или switch — break;
64 Возвращает nullptr
```

<a id="sym-811740"></a>

## FDisplayClusterWarpBlend_GeometryProxy::MarkWarpFrustumGeometryComponentDirty

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 67 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::MarkWarpFrustumGeometryComponentDirty(const FName & InComponentName)
```

AST · строки 67–87

```
69 Выбор ветви — switch (FrustumGeometryType)
71   Ветка EDisplayClusterWarpFrustumGeometryType::WarpMesh
72   Ветка EDisplayClusterWarpFrustumGeometryType::WarpProceduralMesh
73     Если (WarpMeshComponent.IsValid())
75       Если (InComponentName == NAME_None || WarpMeshComponent->EqualsMeshComponentName(InComponentName))
77         Вызывает WarpMeshComponent->MarkMeshComponentRefGeometryDirty()
78         Возвращает true
81     Выходит из ближайшего цикла или switch — break;
82   Ветка default
83     Выходит из ближайшего цикла или switch — break;
86 Возвращает false
```

<a id="sym-811741"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_MPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 89 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_MPCDIAttributes()
```

AST · строки 89–94

```
91 Записывает в GeometryCache.GeometryToOrigin значение FTransform::Identity
93 Возвращает ImplUpdateFrustumGeometryCache_MPCDIAttributes()
```

<a id="sym-811742"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 96 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMap()
```

AST · строки 96–101

```
98 Записывает в GeometryCache.GeometryToOrigin значение FTransform::Identity
100 Возвращает ImplUpdateFrustumGeometryCache_WarpMap()
```

<a id="sym-811743"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 103 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMesh()
```

AST · строки 103–149

```
105 Если (!WarpMeshComponent.IsValid())
107   Возвращает false
110 Объявляет — UStaticMeshComponent* StaticMeshComponent = WarpMeshComponent->GetStaticMeshComponent();
111 Объявляет — USceneComponent* OriginComponent = WarpMeshComponent->GetOriginComponent();
113 Объявляет — const FStaticMeshLODResources* StaticMeshLODResources = (StaticMeshComponent!=nullptr) ? WarpMeshComponent->GetStaticMeshComponentLODResources(StaticMeshComponentLODIndex) : nullptr;
114 Если (StaticMeshLODResources == nullptr)
117   Вызывает WarpMeshComponent->ReleaseProxyGeometry()
118   Записывает в bIsMeshComponentLost значение true
120   Возвращает false
121 Операция — ;
124 Если (WarpMeshComponent->IsMeshComponentRefGeometryDirty() || bIsMeshComponentLost)
126   Вызывает WarpMeshComponent->AssignStaticMeshComponentRefs(StaticMeshComponent, WarpMeshUVs, OriginComponent, StaticMeshComponentLODIndex)
127   Записывает в bIsMeshComponentLost значение false
131 Если (!ImplUpdateFrustumGeometryCache_WarpMesh())
133   Возвращает false
136 Если (OriginComponent)
138   Объявляет — FMatrix MeshToWorldMatrix = StaticMeshComponent->GetComponentTransform().ToMatrixWithScale();
139   Объявляет — FMatrix WorldToOriginMatrix = OriginComponent->GetComponentTransform().ToInverseMatrixWithScale();
141   Вызывает GeometryCache.GeometryToOrigin.SetFromMatrix(MeshToWorldMatrix * WorldToOriginMatrix)
143 Иначе
145   Записывает в GeometryCache.GeometryToOrigin значение StaticMeshComponent->GetRelativeTransform()
148 Возвращает true
```

<a id="sym-811744"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 151 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpProceduralMesh()
```

AST · строки 151–199

```
153 Если (!WarpMeshComponent.IsValid())
155   Возвращает false
158 Объявляет — UProceduralMeshComponent* ProceduralMeshComponent = WarpMeshComponent->GetProceduralMeshComponent();
159 Объявляет — USceneComponent* OriginComponent = WarpMeshComponent->GetOriginComponent();
161 Объявляет — const FProcMeshSection* ProcMeshSection = (ProceduralMeshComponent != nullptr) ? WarpMeshComponent->GetProceduralMeshComponentSection(ProceduralMeshComponentSectionIndex) : nullptr;
162 Если (ProcMeshSection == nullptr)
165   Вызывает WarpMeshComponent->ReleaseProxyGeometry()
166   Записывает в bIsMeshComponentLost значение true
167   Возвращает false
168 Операция — ;
171 Если (WarpMeshComponent->IsMeshComponentRefGeometryDirty() || bIsMeshComponentLost)
173   Вызывает WarpMeshComponent->AssignProceduralMeshComponentRefs(ProceduralMeshComponent, WarpMeshUVs, OriginComponent, ProceduralMeshComponentSectionIndex)
174   Записывает в bIsMeshComponentLost значение false
178 Если (!ImplUpdateFrustumGeometryCache_WarpProceduralMesh())
180   Возвращает false
183 Объявляет — FMatrix GeometryToOriginMatrix;
184 Если (OriginComponent)
186   Объявляет — FMatrix MeshToWorldMatrix = ProceduralMeshComponent->GetComponentTransform().ToMatrixWithScale();
187   Объявляет — FMatrix WorldToOriginMatrix = OriginComponent->GetComponentTransform().ToInverseMatrixWithScale();
189   Записывает в GeometryToOriginMatrix значение MeshToWorldMatrix * WorldToOriginMatrix
191 Иначе
193   Записывает в GeometryToOriginMatrix значение ProceduralMeshComponent->GetRelativeTransform().ToMatrixWithScale()
196 Вызывает GeometryCache.GeometryToOrigin.SetFromMatrix(GeometryToOriginMatrix)
198 Возвращает true
```

<a id="sym-811745"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 201 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMesh()
```

AST · строки 201–227

```
203 Если (WarpMeshComponent.IsValid())
205   Объявляет — const FStaticMeshLODResources* StaticMeshLODResources = WarpMeshComponent->GetStaticMeshComponentLODResources(StaticMeshComponentLODIndex);
206   Если (StaticMeshLODResources != nullptr)
208     Если (bIsGeometryCacheValid)
210       Возвращает true
213     Объявляет — FDisplayClusterWarpBlendMath_WarpMesh MeshHelper(*StaticMeshLODResources);
215     Записывает в GeometryCache.AABBox значение MeshHelper.CalcAABBox()
216     Вызывает MeshHelper.CalcSurfaceVectors(GeometryCache.SurfaceViewNormal, GeometryCache.SurfaceViewPlane)
218     Записывает в bIsGeometryCacheValid значение true
220     Возвращает true
224 Записывает в bIsGeometryCacheValid значение false
226 Возвращает false
```

<a id="sym-811746"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 229 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpProceduralMesh()
```

AST · строки 229–255

```
231 Если (WarpMeshComponent.IsValid())
233   Объявляет — const FProcMeshSection* ProcMeshSection = WarpMeshComponent->GetProceduralMeshComponentSection(ProceduralMeshComponentSectionIndex);
234   Если (ProcMeshSection != nullptr)
236     Если (bIsGeometryCacheValid)
238       Возвращает true
241     Объявляет — FDisplayClusterWarpBlendMath_WarpProceduralMesh ProceduralMeshHelper(*ProcMeshSection);
243     Записывает в GeometryCache.AABBox значение ProceduralMeshHelper.CalcAABBox()
244     Вызывает ProceduralMeshHelper.CalcSurfaceVectors(GeometryCache.SurfaceViewNormal, GeometryCache.SurfaceViewPlane)
246     Записывает в bIsGeometryCacheValid значение true
248     Возвращает true
252 Записывает в bIsGeometryCacheValid значение false
254 Возвращает false
```

<a id="sym-811747"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 257 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMap()
```

AST · строки 257–285

```
260 Если (WarpMapTexture.IsValid() && WarpMapTexture->IsEnabled())
262   Если (bIsGeometryCacheValid)
265     Возвращает true
269   Объявляет — FDisplayClusterWarpBlendMath_WarpMap DataHelper(WarpMapTexture.ToSharedRef());
270   Если (DataHelper.CanBeUsed())
272     Записывает в GeometryCache.AABBox значение DataHelper.GetAABBox()
273     Записывает в GeometryCache.SurfaceViewNormal значение DataHelper.GetSurfaceViewNormal()
274     Записывает в GeometryCache.SurfaceViewPlane значение DataHelper.GetSurfaceViewPlane()
276     Записывает в bIsGeometryCacheValid значение true
278     Возвращает true
282 Записывает в bIsGeometryCacheValid значение false
284 Возвращает false
```

<a id="sym-811748"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_MPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 287 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_MPCDIAttributes()
```

AST · строки 287–324

```
289 Выбор ветви — switch (MPCDIAttributes.ProfileType)
291   Ветка EDisplayClusterWarpProfileType::warp_2D
292     Если (bIsGeometryCacheValid)
295       Возвращает true
299     Записывает в GeometryCache.SurfaceViewNormal значение FVector(1, 0, 0)
300     Записывает в GeometryCache.SurfaceViewPlane значение FVector(1, 0, 0)
304     Объявляет — TArray<FVector> ScreenPoints;
305     Вызывает FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry(MPCDIAttributes, ScreenPoints)
307     Объявляет — FDisplayClusterWarpAABB WarpAABB;
308     Вызывает WarpAABB.UpdateAABB(ScreenPoints)
310     Записывает в GeometryCache.AABBox значение WarpAABB
313     Записывает в bIsGeometryCacheValid значение true
315     Возвращает true
317   Ветка default
318     Выходит из ближайшего цикла или switch — break;
321 Записывает в bIsGeometryCacheValid значение false
323 Возвращает false
```

<a id="sym-811749"></a>

## FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometryLOD

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 326 · function

```
bool FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometryLOD(const FIntPoint & InSizeLOD)
```

AST · строки 326–347

```
328 Вызывает check(InSizeLOD.X > 0 && InSizeLOD.Y > 0)
330 Вызывает GeometryCache.IndexLOD.Empty()
332 Если (WarpMapTexture.IsValid() && WarpMapTexture->IsEnabled())
334   Выбор ветви — switch (FrustumGeometryType)
336     Ветка EDisplayClusterWarpFrustumGeometryType::WarpMap
339       Возвращает FDisplayClusterWarpBlendMath_WarpMap(WarpMapTexture.ToSharedRef()).BuildIndexLOD(InSizeLOD, GeometryCache.IndexLOD)
341     Ветка default
342       Выходит из ближайшего цикла или switch — break;
346 Возвращает false
```

<a id="sym-811750"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetStaticMeshComponentLODResources

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 349 · function

```
const FStaticMeshLODResources * FDisplayClusterWarpBlend_GeometryProxy::GetStaticMeshComponentLODResources() const
```

AST · строки 349–352

```
351 Возвращает WarpMeshComponent.IsValid() ? WarpMeshComponent->GetStaticMeshComponentLODResources(StaticMeshComponentLODIndex) : nullptr
```

<a id="sym-811751"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetProceduralMeshComponentSection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 354 · function

```
const FProcMeshSection * FDisplayClusterWarpBlend_GeometryProxy::GetProceduralMeshComponentSection() const
```

AST · строки 354–357

```
356 Возвращает WarpMeshComponent.IsValid() ? WarpMeshComponent->GetProceduralMeshComponentSection(ProceduralMeshComponentSectionIndex) : nullptr
```

<a id="sym-811752"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ReleaseResources

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.cpp, строка 359 · function

```
void FDisplayClusterWarpBlend_GeometryProxy::ReleaseResources()
```

AST · строки 359–366

```
361 Вызывает WarpMapTexture.Reset()
362 Вызывает AlphaMapTexture.Reset()
363 Вызывает BetaMapTexture.Reset()
364 Вызывает WarpMeshComponent.Reset()
365 Вызывает PreviewMeshComponentRef.ResetSceneComponent()
```

<a id="sym-811753"></a>

## FDisplayClusterWarpBlend_GeometryProxy::FDisplayClusterWarpBlend_GeometryProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 19 · function

```
FDisplayClusterWarpBlend_GeometryProxy::FDisplayClusterWarpBlend_GeometryProxy()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-811754"></a>

## FDisplayClusterWarpBlend_GeometryProxy::~FDisplayClusterWarpBlend_GeometryProxy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 22 · function

```
FDisplayClusterWarpBlend_GeometryProxy::~FDisplayClusterWarpBlend_GeometryProxy()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ReleaseResources()
```

<a id="sym-811755"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplGetTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 29 · function

```
const TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlend_GeometryProxy::ImplGetTexture(EDisplayClusterWarpBlendTextureType TextureType) const
```

AST · строки 29–46

```
31 Выбор ветви — switch (TextureType)
33   Ветка EDisplayClusterWarpBlendTextureType::WarpMap
34     Возвращает WarpMapTexture
36   Ветка EDisplayClusterWarpBlendTextureType::AlphaMap
37     Возвращает AlphaMapTexture
39   Ветка EDisplayClusterWarpBlendTextureType::BetaMap
40     Возвращает BetaMapTexture
42   Ветка default
43     Выходит из ближайшего цикла или switch — break;
45 Возвращает nullptr
```

<a id="sym-811756"></a>

## FDisplayClusterWarpBlend_GeometryProxy::MarkWarpFrustumGeometryComponentDirty

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 48 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::MarkWarpFrustumGeometryComponentDirty(const FName & InComponentName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811740)

<a id="sym-811757"></a>

## FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 50 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometry()
```

[Разбор связанной реализации](symbols-0812.md#sym-811738)

<a id="sym-811758"></a>

## FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometryLOD

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 51 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::UpdateFrustumGeometryLOD(const FIntPoint & InSizeLOD)
```

[Разбор связанной реализации](symbols-0812.md#sym-811749)

<a id="sym-811759"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetWarpMeshProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 53 · prototype

```
const IDisplayClusterRender_MeshComponentProxy * FDisplayClusterWarpBlend_GeometryProxy::GetWarpMeshProxy_RenderThread() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811739)

<a id="sym-811760"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetStaticMeshComponentLODResources

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 55 · prototype

```
const FStaticMeshLODResources * FDisplayClusterWarpBlend_GeometryProxy::GetStaticMeshComponentLODResources() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811750)

<a id="sym-811761"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetProceduralMeshComponentSection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 56 · prototype

```
const FProcMeshSection * FDisplayClusterWarpBlend_GeometryProxy::GetProceduralMeshComponentSection() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811751)

<a id="sym-811762"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 59 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMesh()
```

[Разбор связанной реализации](symbols-0812.md#sym-811743)

<a id="sym-811763"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 60 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpProceduralMesh()
```

[Разбор связанной реализации](symbols-0812.md#sym-811744)

<a id="sym-811764"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 61 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_WarpMap()
```

[Разбор связанной реализации](symbols-0812.md#sym-811742)

<a id="sym-811765"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_MPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 62 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometry_MPCDIAttributes()
```

[Разбор связанной реализации](symbols-0812.md#sym-811741)

<a id="sym-811766"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ReleaseResources

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 74 · prototype

```
void FDisplayClusterWarpBlend_GeometryProxy::ReleaseResources()
```

[Разбор связанной реализации](symbols-0812.md#sym-811752)

<a id="sym-811767"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 100 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMesh()
```

[Разбор связанной реализации](symbols-0812.md#sym-811745)

<a id="sym-811768"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 101 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpProceduralMesh()
```

[Разбор связанной реализации](symbols-0812.md#sym-811746)

<a id="sym-811769"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 102 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_WarpMap()
```

[Разбор связанной реализации](symbols-0812.md#sym-811747)

<a id="sym-811770"></a>

## FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_MPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 103 · prototype

```
bool FDisplayClusterWarpBlend_GeometryProxy::ImplUpdateFrustumGeometryCache_MPCDIAttributes()
```

[Разбор связанной реализации](symbols-0812.md#sym-811748)

<a id="sym-811771"></a>

## FDisplayClusterWarpBlend_GeometryProxy::GetWarpProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/DisplayClusterWarpBlend_GeometryProxy.h, строка 105 · function

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlend_GeometryProxy::GetWarpProfileType() const
```

AST · строки 105–108

```
107 Возвращает MPCDIAttributes.ProfileType
```

<a id="sym-811772"></a>

## UE::DisplayClusterWarp::PFM::ExportProfileA3

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Exporter/DisplayClusterWarpBlendExporter_WarpMap.cpp, строка 11 · function

```
bool UE::DisplayClusterWarp::PFM::ExportProfileA3(const TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> & InWarpMap,struct FDisplayClusterWarpGeometryOBJ & Dst,uint32 InMaxDimension)
```

AST · строки 11–116

```
13 Если (!InWarpMap.IsValid() || !InWarpMap->IsEnabled())
15   Возвращает false
18 Объявляет — const uint32 Width = InWarpMap->GetWidth();
19 Объявляет — const uint32 Height = InWarpMap->GetHeight();
21 Объявляет — const FVector4f* WarpData = (FVector4f*)InWarpMap->GetData();
23 Объявляет — uint32 DownScaleFactor = 1;
25 Если (InMaxDimension > 0)
27   Объявляет — uint32 MeshDimension = FMath::Max(Width, Height);
28   Если (MeshDimension > InMaxDimension)
30     Записывает в DownScaleFactor значение FMath::RoundToInt(float(MeshDimension) / InMaxDimension)
35 Объявляет — TMap<int32, int32> VIndexMap;
36 Объявляет — int32 VIndex = 0;
38 Объявляет — const uint32 MaxHeight = Height / DownScaleFactor;
39 Объявляет — const uint32 MaxWidth = Width / DownScaleFactor;
43 Объявляет — const float ScaleU = 1.0f / float(MaxWidth);
44 Объявляет — const float ScaleV = 1.0f / float(MaxHeight);
46 Цикл — for (uint32 j = 0; j < MaxHeight; ++j)
48   Объявляет — const uint32 MeshY = (j == (MaxHeight - 1)) ? Height : (j * DownScaleFactor);
49   Цикл — for (uint32 i = 0; i < MaxWidth; ++i)
51     Объявляет — const uint32 MeshX = (i == (MaxWidth - 1)) ? Width : (i * DownScaleFactor);
53     Объявляет — const int32 SrcIdx = MeshX + (MeshY)*Width;
54     Объявляет — const FVector4f& v = WarpData[SrcIdx];
55     Если (v.W > 0)
57       Вызывает Dst.Vertices.Add(FVector(v.X, v.Y, v.Z))
58       Вызывает VIndexMap.Add(SrcIdx, VIndex++)
60       Вызывает Dst.UV.Add(FVector2D( float(i) * ScaleU, float(j) * ScaleV ))
65       Вызывает Dst.Normal.Add(FVector(0, 0, 0))
73 Цикл — for (uint32 j = 0; j < MaxHeight - 1; ++j)
75   Объявляет — const uint32 MeshY = (j == (MaxHeight - 1)) ? Height : (j * DownScaleFactor);
76   Объявляет — const uint32 NextMeshY = ((j + 1) == (MaxHeight - 1)) ? Height : ((j + 1) * DownScaleFactor);
78   Цикл — for (uint32 i = 0; i < MaxWidth - 1; ++i)
80     Объявляет — const uint32 MeshX = (i == (MaxWidth - 1)) ? Width : (i * DownScaleFactor);
81     Объявляет — const uint32 NextMeshX = ((i + 1) == (MaxWidth - 1)) ? Width : ((i + 1) * DownScaleFactor);
83     Объявляет — int32 idx[4];
85     Записывает в idx[0] значение (MeshX + MeshY * Width)
86     Записывает в idx[1] значение (NextMeshX + MeshY * Width)
87     Записывает в idx[2] значение (MeshX + NextMeshY * Width)
88     Записывает в idx[3] значение (NextMeshX + NextMeshY * Width)
90     Цикл — for (int32 a = 0; a < 4; a++)
92       Если (VIndexMap.Contains(idx[a]))
94         Записывает в idx[a] значение VIndexMap[idx[a]]
96       Иначе
98         Записывает в idx[a] значение -1
102     Если (idx[0] >= 0 && idx[2] >= 0 && idx[3] >= 0)
104       Вызывает Dst.PostAddFace(idx[0], idx[2], idx[3])
107     Если (idx[3] >= 0 && idx[1] >= 0 && idx[0] >= 0)
109       Вызывает Dst.PostAddFace(idx[3], idx[1], idx[0])
115 Возвращает true
```

<a id="sym-811773"></a>

## FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Exporter/DisplayClusterWarpBlendExporter_WarpMap.cpp, строка 123 · function

```
void FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry(const FDisplayClusterWarpMPCDIAttributes & InAttributes,TArray<FVector> & OutGeometryPoints,TArray<FVector> * OutNormal,TArray<FVector2D> * OutUV)
```

AST · строки 123–161

```
125 Объявляет — FVector ScreenPosition;
126 Объявляет — FVector2D ScreenSize;
127 Если (!InAttributes.CalcProfile2DScreen(ScreenPosition, ScreenSize))
129   Завершает вызов без значения
133 Объявляет — const float X = ScreenPosition.X;
134 Объявляет — const float Y0 = ScreenPosition.Y - (ScreenSize.X * 0.5f);
135 Объявляет — const float Y1 = ScreenPosition.Y + (ScreenSize.X * 0.5f);
136 Объявляет — const float Z0 = ScreenPosition.Z - (ScreenSize.Y * 0.5f);
137 Объявляет — const float Z1 = ScreenPosition.Z + (ScreenSize.Y * 0.5f);
141 Вызывает OutGeometryPoints.Add(FVector(X, Y0, Z1))
142 Вызывает OutGeometryPoints.Add(FVector(X, Y1, Z1))
143 Вызывает OutGeometryPoints.Add(FVector(X, Y0, Z0))
144 Вызывает OutGeometryPoints.Add(FVector(X, Y1, Z0))
146 Если (OutNormal)
148   Вызывает OutNormal->Add(FVector(-1, 0, 0))
149   Вызывает OutNormal->Add(FVector(-1, 0, 0))
150   Вызывает OutNormal->Add(FVector(-1, 0, 0))
151   Вызывает OutNormal->Add(FVector(-1, 0, 0))
154 Если (OutUV)
156   Вызывает OutUV->Add(FVector2D(0, 0))
157   Вызывает OutUV->Add(FVector2D(1, 0))
158   Вызывает OutUV->Add(FVector2D(0, 1))
159   Вызывает OutUV->Add(FVector2D(1, 1))
```

<a id="sym-811774"></a>

## FDisplayClusterWarpBlendExporter_WarpMap::ExportWarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Exporter/DisplayClusterWarpBlendExporter_WarpMap.cpp, строка 163 · function

```
bool FDisplayClusterWarpBlendExporter_WarpMap::ExportWarpMap(const FDisplayClusterWarpBlend_GeometryContext & InContext,struct FDisplayClusterWarpGeometryOBJ & Dst,uint32 InMaxDimension)
```

AST · строки 163–192

```
165 Выбор ветви — switch (InContext.GetWarpProfileType())
167   Ветка EDisplayClusterWarpProfileType::warp_2D
168     Вызывает FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry(InContext.GeometryProxy.MPCDIAttributes, Dst.Vertices, &Dst.Normal, &Dst.UV)
171     Вызывает Dst.PostAddFace(0, 2, 3)
172     Вызывает Dst.PostAddFace(3, 1, 0)
174     Возвращает true
176   Ветка EDisplayClusterWarpProfileType::warp_3D
178     Возвращает false
180   Ветка EDisplayClusterWarpProfileType::warp_A3D
181     Возвращает InContext.GeometryProxy.WarpMapTexture.IsValid() ? ExportProfileA3(InContext.GeometryProxy.WarpMapTexture, Dst, InMaxDimension) : false
183   Ветка EDisplayClusterWarpProfileType::warp_SL
185     Возвращает false
187   Ветка default
188     Выходит из ближайшего цикла или switch — break;
191 Возвращает false
```

<a id="sym-811775"></a>

## FDisplayClusterWarpBlendExporter_WarpMap::ExportWarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Exporter/DisplayClusterWarpBlendExporter_WarpMap.h, строка 15 · prototype

```
bool FDisplayClusterWarpBlendExporter_WarpMap::ExportWarpMap(const class FDisplayClusterWarpBlend_GeometryContext & InContext,struct FDisplayClusterWarpGeometryOBJ & Dst,uint32 InMaxDimension=0)
```

[Разбор связанной реализации](symbols-0812.md#sym-811774)

Комментарий исходника

```
Exprot WarpMap texture geometry into the memory structure.
For a 2D profile the geometry does not exist and is created based on the definition of <buffer> and <region>.
```

<a id="sym-811776"></a>

## FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Exporter/DisplayClusterWarpBlendExporter_WarpMap.h, строка 18 · prototype

```
void FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry(const struct FDisplayClusterWarpMPCDIAttributes & InMPCDIAttributes,TArray<FVector> & OutGeometryPoints,TArray<FVector> * OutNormal=nullptr,TArray<FVector2D> * OutUV=nullptr)
```

[Разбор связанной реализации](symbols-0812.md#sym-811773)

Комментарий исходника

```
[2D] Return fake geometry points for region in mpcdi 2D profile.
```

<a id="sym-811777"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.cpp, строка 15 · function

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MPCDI::Create(const FDisplayClusterWarpInitializer_MPCDIFile & InConstructParameters)
```

AST · строки 15–27

```
17 Объявляет — FDisplayClusterWarpBlendMPCDIRegionLoader MPCDIRegionLoader;
18 Если (MPCDIRegionLoader.LoadRegionFromMPCDIFile(InConstructParameters.MPCDIFileName, InConstructParameters.BufferId, InConstructParameters.RegionId))
21   Возвращает MPCDIRegionLoader.CreateWarpBlendInterface()
24 Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Error, "Can't load region '%ls' buffer '%ls' from mpcdi file '%ls'", *InConstructParameters.RegionId, *InConstructParameters.BufferId, *InConstructParameters.MPCDIFileName)
26 Возвращает nullptr
```

<a id="sym-811778"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::ReadMPCDFileStructure

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.cpp, строка 29 · function

```
bool FDisplayClusterWarpBlendLoader_MPCDI::ReadMPCDFileStructure(const FString & InMPCDIFileName,TMap<FString,TMap<FString,FDisplayClusterWarpMPCDIAttributes>> & OutMPCDIFileStructure)
```

AST · строки 29–40

```
31 Объявляет — TSharedPtr<FDisplayClusterWarpBlendMPCDIFileLoader, ESPMode::ThreadSafe> FileLoader = FDisplayClusterWarpBlendMPCDIFileLoader::GetOrCreateCachedMPCDILoader(InMPCDIFileName);
32 Если (FileLoader.IsValid())
34   Возвращает FileLoader->ReadMPCDFileStructure(OutMPCDIFileStructure)
37 Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Error, "Can't load MPCDI file structure from mpcdi file '%ls'", *InMPCDIFileName)
39 Возвращает false
```

<a id="sym-811779"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.cpp, строка 42 · function

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MPCDI::Create(const FDisplayClusterWarpInitializer_PFMFile & InConstructParameters)
```

AST · строки 42–70

```
44 Объявляет — FDisplayClusterWarpBlendMPCDIRegionLoader RegionLoader;
47 Записывает в RegionLoader.AlphaMapGammaEmbedded значение InConstructParameters.AlphaMapEmbeddedAlpha
48 Записывает в RegionLoader.MPCDIAttributes значение InConstructParameters.MPCDIAttributes
50 Записывает в RegionLoader.WarpMap значение RegionLoader.CreateTextureFromPFMFile(InConstructParameters.PFMFileName, InConstructParameters.PFMScale, InConstructParameters.bIsUnrealGameSpace)
51 Если (RegionLoader.WarpMap.IsValid())
53   Если (InConstructParameters.AlphaMapFileName.IsEmpty() == false)
55     Записывает в RegionLoader.AlphaMap значение RegionLoader.CreateTextureFromFile(InConstructParameters.AlphaMapFileName)
58   Если (InConstructParameters.BetaMapFileName.IsEmpty() == false)
60     Записывает в RegionLoader.BetaMap значение RegionLoader.CreateTextureFromFile(InConstructParameters.BetaMapFileName)
64   Возвращает RegionLoader.CreateWarpBlendInterface()
67 Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Error, "Can't load PFM file '%ls'", *InConstructParameters.PFMFileName)
69 Возвращает nullptr
```

<a id="sym-811780"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.cpp, строка 72 · function

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MPCDI::Create(const FDisplayClusterWarpInitializer_MPCDIFile_Profile2DScreen & InConstructParameters)
```

AST · строки 72–97

```
75 Объявляет — const FDisplayClusterWarpInitializer_MPCDIFile& InitializerFromFile = InConstructParameters;
76 Объявляет — TSharedPtr<FDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend = Create(InitializerFromFile);
78 Если (WarpBlend.IsValid() && WarpBlend->GetWarpProfileType() == EDisplayClusterWarpProfileType::warp_2D)
81   Объявляет — FDisplayClusterWarpBlend_GeometryProxy& Proxy = WarpBlend->GeometryContext.GeometryProxy;
83   Объявляет — FDisplayClusterMeshUVs MeshUVs;
85   Вызывает Proxy.PreviewMeshComponentRef.SetSceneComponent(InConstructParameters.PreviewMeshComponent)
87   Записывает в Proxy.WarpMeshComponent значение FDisplayClusterWarpBlendLoader_MeshComponent::CreateMeshComponent()
88   Вызывает Proxy.WarpMeshComponent->AssignStaticMeshComponentRefs(InConstructParameters.WarpMeshComponent, MeshUVs, InConstructParameters.OriginComponent, 0)
90   Записывает в Proxy.WarpMeshUVs значение MeshUVs
93   Записывает в Proxy.FrustumGeometryType значение EDisplayClusterWarpFrustumGeometryType::WarpMesh
96 Возвращает WarpBlend
```

<a id="sym-811781"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.h, строка 14 · prototype

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MPCDI::Create(const FDisplayClusterWarpInitializer_MPCDIFile & InConstructParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811777)

Комментарий исходника

```
Create WarpBlend interface from the MPCDI file.
```

<a id="sym-811782"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.h, строка 17 · prototype

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MPCDI::Create(const FDisplayClusterWarpInitializer_PFMFile & InConstructParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811779)

Комментарий исходника

```
Create WarpBlend interface from the PFM file.
```

<a id="sym-811783"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.h, строка 20 · prototype

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MPCDI::Create(const FDisplayClusterWarpInitializer_MPCDIFile_Profile2DScreen & InConstructParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811780)

Комментарий исходника

```
Create WarpBlend interface from MPCDI file and DisplayClusterScreen component.
```

<a id="sym-811784"></a>

## FDisplayClusterWarpBlendLoader_MPCDI::ReadMPCDFileStructure

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDI.h, строка 30 · prototype

```
bool FDisplayClusterWarpBlendLoader_MPCDI::ReadMPCDFileStructure(const FString & InMPCDIFileName,TMap<FString,TMap<FString,FDisplayClusterWarpMPCDIAttributes>> & OutMPCDIFileStructure)
```

[Разбор связанной реализации](symbols-0812.md#sym-811778)

Комментарий исходника

```
Read MPCDI file structure

@param InMPCDIFileName        - (in)  filename of the MPCDI file
@param OutMPCDIFileStructure  - (out) readed mpcdi structure in format: TMap<BufferId, TArray<RegionId, MPCDIAttributes>>

@return true if success
```

<a id="sym-811785"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::FDisplayClusterWarpBlendMPCDIFileLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 46 · function

```
FDisplayClusterWarpBlendMPCDIFileLoader::FDisplayClusterWarpBlendMPCDIFileLoader(const FString & InUniqueName,const FString & InFilePath)
```

AST · строки 46–76

```
47 Инициализирует — : UniqueName(InUniqueName)
51 Записывает в Profile значение mpcdi::Profile::CreateProfile()
52 Если (!Profile)
54   Завершает вызов без значения
58 Если (mpcdi::Reader* NewReader = mpcdi::Reader::CreateReader())
60   Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Log, "Loading MPCDI file %ls.", *InFilePath)
62   Объявляет — std::string version = NewReader->GetSupportedVersions();
63   Объявляет — FString Version = version.c_str();
64   Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Verbose, "MPCDI library version: %ls", *Version)
66   Объявляет — mpcdi::MPCDI_Error mpcdi_err = NewReader->Read(TCHAR_TO_ANSI(*InFilePath), Profile);
67   Операция — delete NewReader
69   Если (MPCDI_FAILED(mpcdi_err))
71     Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Error, "Error %d reading MPCDI file", int32(mpcdi_err))
72     Вызывает Release()
```

<a id="sym-811786"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::~FDisplayClusterWarpBlendMPCDIFileLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 78 · function

```
FDisplayClusterWarpBlendMPCDIFileLoader::~FDisplayClusterWarpBlendMPCDIFileLoader()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Release()
```

<a id="sym-811787"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 83 · function

```
void FDisplayClusterWarpBlendMPCDIFileLoader::Release()
```

AST · строки 83–90

```
85 Если (Profile)
87   Операция — delete Profile
88   Записывает в Profile значение nullptr
```

<a id="sym-811788"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::FindRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 92 · function

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::FindRegion(const FString & InBufferName,const FString & InRegionId,mpcdi::Buffer * & OutBufferData,mpcdi::Region * & OutRegionData) const
```

AST · строки 92–122

```
94 Если (IsValid())
97   Цикл — for (mpcdi::Display::BufferIterator itBuffer = Profile->GetDisplay()->GetBufferBegin(); itBuffer != Profile->GetDisplay()->GetBufferEnd(); ++itBuffer)
99     Объявляет — mpcdi::Buffer* mpcdiBuffer = itBuffer->second;
101     Объявляет — FString BufferId(mpcdiBuffer->GetId().c_str());
102     Если (InBufferName.Equals(BufferId, ESearchCase::IgnoreCase))
104       Цикл — for (mpcdi::Buffer::RegionIterator it = mpcdiBuffer->GetRegionBegin(); it != mpcdiBuffer->GetRegionEnd(); ++it)
106         Объявляет — mpcdi::Region* mpcdiRegion = it->second;
107         Объявляет — FString RegionId(mpcdiRegion->GetId().c_str());
109         Если (InRegionId.Equals(RegionId, ESearchCase::IgnoreCase))
111           Записывает в OutBufferData значение mpcdiBuffer
112           Записывает в OutRegionData значение mpcdiRegion
114           Возвращает true
121 Возвращает false
```

<a id="sym-811789"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::ReadMPCDFileStructure

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 124 · function

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::ReadMPCDFileStructure(TMap<FString,TMap<FString,FDisplayClusterWarpMPCDIAttributes>> & OutMPCDIFileStructure)
```

AST · строки 124–153

```
126 Если (IsValid())
129   Цикл — for (mpcdi::Display::BufferIterator itBuffer = Profile->GetDisplay()->GetBufferBegin(); itBuffer != Profile->GetDisplay()->GetBufferEnd(); ++itBuffer)
131     Объявляет — mpcdi::Buffer* mpcdiBuffer = itBuffer->second;
133     Объявляет — FString BufferId(mpcdiBuffer->GetId().c_str());
134     Вызывает OutMPCDIFileStructure.Add(BufferId)
136     Цикл — for (mpcdi::Buffer::RegionIterator it = mpcdiBuffer->GetRegionBegin(); it != mpcdiBuffer->GetRegionEnd(); ++it)
138       Объявляет — mpcdi::Region* mpcdiRegion = it->second;
139       Объявляет — FString RegionId(mpcdiRegion->GetId().c_str());
141       Объявляет — FDisplayClusterWarpMPCDIAttributes MPCDIAttributes;
142       Вызывает LoadMPCDIAttributes(mpcdiBuffer, mpcdiRegion, MPCDIAttributes)
144       Вызывает OutMPCDIFileStructure[BufferId].Emplace(RegionId, MPCDIAttributes)
149   Возвращает true
152 Возвращает false
```

<a id="sym-811790"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::LoadMPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 155 · function

```
void FDisplayClusterWarpBlendMPCDIFileLoader::LoadMPCDIAttributes(mpcdi::Buffer * mpcdiBuffer,mpcdi::Region * mpcdiRegion,FDisplayClusterWarpMPCDIAttributes & MPCDIAttributes) const
```

AST · строки 155–195

```
158 Записывает в MPCDIAttributes.ProfileType значение GetProfileType()
160 Записывает в MPCDIAttributes.Buffer.Resolution.X значение mpcdiBuffer->GetXresolution()
161 Записывает в MPCDIAttributes.Buffer.Resolution.Y значение mpcdiBuffer->GetYresolution()
163 Записывает в MPCDIAttributes.Region.Resolution.X значение mpcdiRegion->GetXresolution()
164 Записывает в MPCDIAttributes.Region.Resolution.Y значение mpcdiRegion->GetYresolution()
166 Записывает в MPCDIAttributes.Region.Pos.X значение mpcdiRegion->GetX()
167 Записывает в MPCDIAttributes.Region.Pos.Y значение mpcdiRegion->GetY()
168 Записывает в MPCDIAttributes.Region.Size.X значение mpcdiRegion->GetXsize()
169 Записывает в MPCDIAttributes.Region.Size.Y значение mpcdiRegion->GetYsize()
171 Если (const mpcdi::Frustum* Frustum = mpcdiRegion->GetFrustum())
173   Вызывает EnumAddFlags(MPCDIAttributes.Flags, EDisplayClusterWarpMPCDIAttributesFlags::HasFrustum)
175   Записывает в MPCDIAttributes.Frustum.Rotator.Pitch значение Frustum->GetPitch()
176   Записывает в MPCDIAttributes.Frustum.Rotator.Yaw значение Frustum->GetYaw()
177   Записывает в MPCDIAttributes.Frustum.Rotator.Roll значение Frustum->GetRoll()
180   Записывает в MPCDIAttributes.Frustum.Angles.X значение Frustum->GetLeftAngle()
181   Записывает в MPCDIAttributes.Frustum.Angles.Y значение Frustum->GetRightAngle()
182   Записывает в MPCDIAttributes.Frustum.Angles.Z значение Frustum->GetUpAngle()
183   Записывает в MPCDIAttributes.Frustum.Angles.W значение Frustum->GetDownAngle()
186 Если (mpcdi::CoordinateFrame* CoordinateFrame = mpcdiRegion->GetCoordinateFrame())
188   Вызывает EnumAddFlags(MPCDIAttributes.Flags, EDisplayClusterWarpMPCDIAttributesFlags::HasCoordinateFrame)
190   Записывает в MPCDIAttributes.CoordinateFrame.Pos значение FVector(CoordinateFrame->GetPosx(), CoordinateFrame->GetPosy(), CoordinateFrame->GetPosz())
191   Записывает в MPCDIAttributes.CoordinateFrame.Yaw значение FVector(CoordinateFrame->GetYawx(), CoordinateFrame->GetYawy(), CoordinateFrame->GetYawz())
192   Записывает в MPCDIAttributes.CoordinateFrame.Pitch значение FVector(CoordinateFrame->GetPitchx(), CoordinateFrame->GetPitchy(), CoordinateFrame->GetPitchz())
193   Записывает в MPCDIAttributes.CoordinateFrame.Roll значение FVector(CoordinateFrame->GetRollx(), CoordinateFrame->GetRolly(), CoordinateFrame->GetRollz())
```

<a id="sym-811791"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 197 · function

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlendMPCDIFileLoader::GetProfileType() const
```

AST · строки 197–214

```
199 Если (Profile)
201   Выбор ветви — switch (Profile->GetProfileType())
203     Ветка mpcdi::ProfileType2d
203       Возвращает EDisplayClusterWarpProfileType::warp_2D
204     Ветка mpcdi::ProfileType3d
204       Возвращает EDisplayClusterWarpProfileType::warp_3D
205     Ветка mpcdi::ProfileTypea3
205       Возвращает EDisplayClusterWarpProfileType::warp_A3D
206     Ветка mpcdi::ProfileTypesl
206       Возвращает EDisplayClusterWarpProfileType::warp_SL
207     Ветка default
209       Выходит из ближайшего цикла или switch — break;
213 Возвращает EDisplayClusterWarpProfileType::Invalid
```

<a id="sym-811792"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 216 · function

```
FString FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile(const FString & InFilePath)
```

AST · строки 216–233

```
219 Объявляет — FString OutFileName = InFilePath;
220 Если (FPaths::IsRelative(InFilePath))
222   Записывает в OutFileName значение DisplayClusterHelpers::filesystem::GetFullPathForConfigResource(InFilePath)
225 Если (!FPaths::FileExists(OutFileName))
227   Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Error, "file '%ls' not found", *OutFileName)
229   Вызывает OutFileName.Empty()
232 Возвращает OutFileName
```

<a id="sym-811793"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 235 · function

```
int32 FDisplayClusterWarpBlendMPCDIFileLoader::GetDataCacheTimeOutInFrames()
```

Возвращает результат FMath::Max с аргументами 0, GDisplayClusterRender_MPCDILoaderCacheTimeOutInFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает FMath::Max(0, GDisplayClusterRender_MPCDILoaderCacheTimeOutInFrames)
```

<a id="sym-811794"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 240 · function

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::IsDataCacheEnabled()
```

Результат определяет оператор != для левого операнда GDisplayClusterRender_MPCDILoaderCacheEnable и правого операнда 0.

AST · строки 240–243

```
242 Возвращает GDisplayClusterRender_MPCDILoaderCacheEnable != 0
```

<a id="sym-811795"></a>

## FDisplayClusterWarpBlendMPCDIFileLoaderCache::GetOrCreateMPCDIFileLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 252 · function

```
TSharedPtr<FDisplayClusterWarpBlendMPCDIFileLoader,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIFileLoaderCache::GetOrCreateMPCDIFileLoader(const FString & InFilePath)
```

AST · строки 252–272

```
254 Объявляет — static FDisplayClusterWarpBlendMPCDIFileLoaderCache MPCDIFileLoaderCacheSingleton;
256 Объявляет — const FString FullPath = FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile(InFilePath);
257 Если (FullPath.IsEmpty())
259   Возвращает nullptr
262 Объявляет — const FString UniqueName = HashString(FullPath);
264 Объявляет — TSharedPtr<FDisplayClusterWarpBlendMPCDIFileLoader, ESPMode::ThreadSafe> TextureRef = MPCDIFileLoaderCacheSingleton.Find(UniqueName);
265 Если (!TextureRef.IsValid())
267   Записывает в TextureRef значение MakeShared<FDisplayClusterWarpBlendMPCDIFileLoader, ESPMode::ThreadSafe>(UniqueName, FullPath)
268   Вызывает MPCDIFileLoaderCacheSingleton.Add(TextureRef)
271 Возвращает TextureRef
```

<a id="sym-811796"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetOrCreateCachedMPCDILoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.cpp, строка 275 · function

```
TSharedPtr<FDisplayClusterWarpBlendMPCDIFileLoader,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIFileLoader::GetOrCreateCachedMPCDILoader(const FString & InFilePath)
```

Возвращает результат FDisplayClusterWarpBlendMPCDIFileLoaderCache::GetOrCreateMPCDIFileLoader с аргументами InFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FDisplayClusterWarpBlendMPCDIFileLoaderCache::GetOrCreateMPCDIFileLoader(InFilePath)
```

<a id="sym-811797"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::FDisplayClusterWarpBlendMPCDIFileLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 20 · prototype

```
FDisplayClusterWarpBlendMPCDIFileLoader::FDisplayClusterWarpBlendMPCDIFileLoader(const FString & InUniqueName,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0812.md#sym-811785)

<a id="sym-811798"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::~FDisplayClusterWarpBlendMPCDIFileLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 21 · prototype

```
FDisplayClusterWarpBlendMPCDIFileLoader::~FDisplayClusterWarpBlendMPCDIFileLoader()
```

[Разбор связанной реализации](symbols-0812.md#sym-811786)

<a id="sym-811799"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 25 · function

```
const FString & FDisplayClusterWarpBlendMPCDIFileLoader::GetName() const
```

Границы Ctags · строки 25–28

```
27 Возвращает UniqueName
```

<a id="sym-811800"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::FindRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 38 · prototype

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::FindRegion(const FString & InBufferName,const FString & InRegionId,mpcdi::Buffer * & OutBufferData,mpcdi::Region * & OutRegionData) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811788)

Комментарий исходника

```
Find MPCDI buffer and region by name.
@param InBufferName - buffer name from the xml file inside the mpcdi file
@param InRegionId - region name under the buffer name from the xml file inside the mpcdi file
@param OutBufferData - (out) loaded buffer data
@param OutRegionData - (out) loaded region data

@return false if no buffer or region exists
```

<a id="sym-811801"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::ReadMPCDFileStructure

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 47 · prototype

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::ReadMPCDFileStructure(TMap<FString,TMap<FString,FDisplayClusterWarpMPCDIAttributes>> & OutMPCDIFileStructure)
```

[Разбор связанной реализации](symbols-0812.md#sym-811789)

Комментарий исходника

```
Read MPCDI file structure

@param OutMPCDIFileStructure  - (out) readed mpcdi structure in format: TMap<BufferId, TArray<RegionId, MPCDIAttributes>>

@return true if success
```

<a id="sym-811802"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 50 · function

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::IsValid() const
```

Результат определяет оператор != для левого операнда Profile и правого операнда nullptr.

AST · строки 50–53

```
52 Возвращает Profile != nullptr
```

<a id="sym-811803"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::LoadMPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 58 · prototype

```
void FDisplayClusterWarpBlendMPCDIFileLoader::LoadMPCDIAttributes(mpcdi::Buffer * mpcdiBuffer,mpcdi::Region * mpcdiRegion,FDisplayClusterWarpMPCDIAttributes & OutMPCDIAttributes) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811790)

Комментарий исходника

```
Load attributes
```

<a id="sym-811804"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 61 · prototype

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlendMPCDIFileLoader::GetProfileType() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811791)

Комментарий исходника

```
Get mpcdi profile type.
```

<a id="sym-811805"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 64 · prototype

```
FString FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0812.md#sym-811792)

Комментарий исходника

```
Convert full file path from relative path to mpcdi files.
```

<a id="sym-811806"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetOrCreateCachedMPCDILoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 67 · prototype

```
TSharedPtr<FDisplayClusterWarpBlendMPCDIFileLoader,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIFileLoader::GetOrCreateCachedMPCDILoader(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0812.md#sym-811796)

Комментарий исходника

```
Get or create an MPCDI loader in the cache.
```

<a id="sym-811807"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetDataCacheTimeOutInFrames

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 72 · prototype

```
int32 FDisplayClusterWarpBlendMPCDIFileLoader::GetDataCacheTimeOutInFrames()
```

[Разбор связанной реализации](symbols-0812.md#sym-811793)

Комментарий исходника

```
Return DataCache timeout in frames.
```

<a id="sym-811808"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::IsDataCacheEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 75 · prototype

```
bool FDisplayClusterWarpBlendMPCDIFileLoader::IsDataCacheEnabled()
```

[Разбор связанной реализации](symbols-0812.md#sym-811794)

Комментарий исходника

```
Return true if DataCache is enabled.
```

<a id="sym-811809"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::GetDataCacheName

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 78 · function

```
const FString & FDisplayClusterWarpBlendMPCDIFileLoader::GetDataCacheName() const
```

Границы Ctags · строки 78–81

```
80 Возвращает UniqueName
```

<a id="sym-811810"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::ReleaseDataCacheItem

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 84 · function

```
void FDisplayClusterWarpBlendMPCDIFileLoader::ReleaseDataCacheItem()
```

AST · строки 84–85

```
85 Пустое тело функции.
```

<a id="sym-811811"></a>

## FDisplayClusterWarpBlendMPCDIFileLoader::Release

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIFileLoader.h, строка 89 · prototype

```
void FDisplayClusterWarpBlendMPCDIFileLoader::Release()
```

[Разбор связанной реализации](symbols-0812.md#sym-811787)

<a id="sym-811812"></a>

## UE::DisplayClusterWarp::MPCDIRegionLoader::GetOrCreateCachedTextureImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 33 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> UE::DisplayClusterWarp::MPCDIRegionLoader::GetOrCreateCachedTextureImpl(const FString & InUniqueTextureName)
```

AST · строки 33–38

```
35 Объявляет — static IDisplayCluster& DisplayClusterAPI = IDisplayCluster::Get();
37 Возвращает DisplayClusterAPI.GetRenderMgr()->GetOrCreateCachedTexture(InUniqueTextureName)
```

<a id="sym-811813"></a>

## UE::DisplayClusterWarp::MPCDIRegionLoader::InitializeTextureFromDataMapImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 40 · function

```
void UE::DisplayClusterWarp::MPCDIRegionLoader::InitializeTextureFromDataMapImpl(TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> & InTexture,mpcdi::DataMap * InDataMap)
```

AST · строки 40–56

```
42 Вызывает check(InDataMap)
44 Если (InTexture.IsValid() && !InTexture->IsEnabled())
47   Объявляет — const int32 ComponentDepth = InDataMap->GetComponentDepth();
48   Объявляет — const int32 BitDepth = InDataMap->GetBitDepth();
49   Объявляет — const uint32_t Width = InDataMap->GetSizeX();
50   Объявляет — const uint32_t Height = InDataMap->GetSizeY();
51   Объявляет — const void* TextureData = reinterpret_cast<void*>(InDataMap->GetData()->data());
52   Объявляет — const bool bHasCPUAccess = false;
54   Вызывает InTexture->CreateTexture(TextureData, ComponentDepth, BitDepth, Width, Height, bHasCPUAccess)
```

<a id="sym-811814"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateWarpBlendInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 63 · function

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateWarpBlendInterface()
```

AST · строки 63–93

```
65 Объявляет — TSharedPtr<FDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend = MakeShared<FDisplayClusterWarpBlend, ESPMode::ThreadSafe>();
67 Записывает в WarpBlend->GeometryContext.GeometryProxy.GeometryType значение EDisplayClusterWarpGeometryType::WarpMap
68 Записывает в WarpBlend->GeometryContext.GeometryProxy.MPCDIAttributes значение MPCDIAttributes
71 Выбор ветви — switch (MPCDIAttributes.ProfileType)
73   Ветка EDisplayClusterWarpProfileType::warp_2D
74   Ветка EDisplayClusterWarpProfileType::warp_3D
76     Записывает в WarpBlend->GeometryContext.GeometryProxy.FrustumGeometryType значение EDisplayClusterWarpFrustumGeometryType::MPCDIAttributes
77     Выходит из ближайшего цикла или switch — break;
79   Ветка default
80     Записывает в WarpBlend->GeometryContext.GeometryProxy.FrustumGeometryType значение EDisplayClusterWarpFrustumGeometryType::WarpMap
81     Выходит из ближайшего цикла или switch — break;
84 Объявляет — FDisplayClusterWarpBlend_GeometryProxy& Proxy = WarpBlend->GeometryContext.GeometryProxy;
85 Записывает в Proxy.WarpMapTexture значение WarpMap
86 Записывает в Proxy.AlphaMapEmbeddedGamma значение AlphaMapGammaEmbedded
87 Записывает в Proxy.AlphaMapTexture значение AlphaMap
88 Записывает в Proxy.BetaMapTexture значение BetaMap
90 Вызывает ReleaseResources()
92 Возвращает WarpBlend
```

<a id="sym-811815"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::ReleaseResources

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 95 · function

```
void FDisplayClusterWarpBlendMPCDIRegionLoader::ReleaseResources()
```

AST · строки 95–100

```
97 Вызывает AlphaMap.Reset()
98 Вызывает BetaMap.Reset()
99 Вызывает WarpMap.Reset()
```

<a id="sym-811816"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromDataMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 102 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromDataMap(const FString & InUniqueTextureName,mpcdi::DataMap * InDataMap)
```

AST · строки 102–110

```
104 Вызывает check(InDataMap)
106 Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> Texture = GetOrCreateCachedTextureImpl(InUniqueTextureName);
107 Вызывает InitializeTextureFromDataMapImpl(Texture, InDataMap)
109 Возвращает Texture.IsValid() && Texture->IsEnabled() ? Texture : nullptr
```

<a id="sym-811817"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 112 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromGeometry(const FString & InUniqueTextureName,mpcdi::GeometryWarpFile * InGeometryWarp)
```

AST · строки 112–126

```
114 Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> Texture = GetOrCreateCachedTextureImpl(InUniqueTextureName);
115 Если (Texture && !Texture->IsEnabled())
118   Объявляет — FDisplayClusterWarpBlendLoader WarpMapData;
119   Если (WarpMapData.LoadFromGeometryWarpFile(GetWarpProfileType(), InGeometryWarp))
121     Вызывает Texture->CreateTexture(WarpMapData.GetWarpData(), 4, 32, WarpMapData.GetWidth(), WarpMapData.GetHeight(), true)
125 Возвращает Texture.IsValid() && Texture->IsEnabled() ? Texture : nullptr
```

<a id="sym-811818"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 128 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromFile(const FString & InFileName)
```

AST · строки 128–151

```
131 Объявляет — const FString TextureFileFullPath = FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile(InFileName);
132 Если (TextureFileFullPath.IsEmpty())
134   Возвращает nullptr
137 Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> Texture = GetOrCreateCachedTextureImpl(TextureFileFullPath);
138 Если (Texture && !Texture->IsEnabled())
141   Объявляет — const std::string PNGFileName = TCHAR_TO_ANSI(*TextureFileFullPath);
142   Объявляет — mpcdi::DataMap* PngData;
143   Объявляет — mpcdi::MPCDI_Error res = mpcdi::PNGReadWrite::Read(PNGFileName, PngData);
144   Если (mpcdi::MPCDI_SUCCESS == res && PngData)
146     Вызывает InitializeTextureFromDataMapImpl(Texture, PngData)
150 Возвращает Texture.IsValid() && Texture->IsEnabled() ? Texture : nullptr
```

<a id="sym-811819"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromPFMFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 153 · function

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromPFMFile(const FString & InPFMFile,float PFMScale,bool bIsUnrealGameSpace)
```

AST · строки 153–182

```
156 Объявляет — const FString FullPath2PFMFile = FDisplayClusterWarpBlendMPCDIFileLoader::GetFullPathToFile(InPFMFile);
157 Если (FullPath2PFMFile.IsEmpty())
159   Возвращает nullptr
162 Объявляет — const FString UniqueName = FString::Printf(TEXT("%s=%f"), *FMD5::HashAnsiString(*FullPath2PFMFile.ToLower()), PFMScale);
164 Объявляет — TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe> Texture = GetOrCreateCachedTextureImpl(UniqueName);
165 Если (Texture && !Texture->IsEnabled())
167   Объявляет — bool bResult = false;
168   Объявляет — const std::string FileName = TCHAR_TO_ANSI(*FullPath2PFMFile);
169   Объявляет — mpcdi::PFM* PFMData;
170   Объявляет — mpcdi::MPCDI_Error res = mpcdi::PfmIO::Read(FileName, PFMData);
171   Если (mpcdi::MPCDI_SUCCESS == res && PFMData)
173     Объявляет — FDisplayClusterWarpBlendLoader WarpMapData;
174     Если (WarpMapData.LoadFromPFM(GetWarpProfileType(), PFMData, PFMScale, bIsUnrealGameSpace))
176       Вызывает Texture->CreateTexture(WarpMapData.GetWarpData(), 4, 32, WarpMapData.GetWidth(), WarpMapData.GetHeight(), true)
181 Возвращает Texture.IsValid() && Texture->IsEnabled() ? Texture : nullptr
```

<a id="sym-811820"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::LoadRegionFromMPCDIFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.cpp, строка 184 · function

```
bool FDisplayClusterWarpBlendMPCDIRegionLoader::LoadRegionFromMPCDIFile(const FString & InFilePath,const FString & InBufferName,const FString & InRegionName)
```

AST · строки 184–234

```
186 Объявляет — TSharedPtr<FDisplayClusterWarpBlendMPCDIFileLoader, ESPMode::ThreadSafe> FileLoader = FDisplayClusterWarpBlendMPCDIFileLoader::GetOrCreateCachedMPCDILoader(InFilePath);
187 Если (FileLoader.IsValid())
189   Объявляет — mpcdi::Buffer* mpcdiBuffer = nullptr;
190   Объявляет — mpcdi::Region* mpcdiRegion = nullptr;
191   Если (FileLoader->FindRegion(InBufferName, InRegionName, mpcdiBuffer, mpcdiRegion))
194     Вызывает FileLoader->LoadMPCDIAttributes(mpcdiBuffer, mpcdiRegion, MPCDIAttributes)
197     Объявляет — const FString UniqueName = FString::Printf(TEXT("%s.%s.%s"), *FileLoader->GetName(), *InBufferName, *InRegionName);
200     Объявляет — mpcdi::AlphaMap* AlphaMapSource = mpcdiRegion->GetFileSet()->GetAlphaMap();
201     Если (AlphaMapSource != nullptr)
203       Записывает в AlphaMap значение CreateTextureFromDataMap(FString::Printf(TEXT("%s.AlphaMap"), *UniqueName), AlphaMapSource)
204       Записывает в AlphaMapGammaEmbedded значение AlphaMapSource->GetGammaEmbedded()
208     Объявляет — mpcdi::BetaMap* BetaMapSource = mpcdiRegion->GetFileSet()->GetBetaMap();
209     Если (BetaMapSource != nullptr)
211       Записывает в BetaMap значение CreateTextureFromDataMap(FString::Printf(TEXT("%s.BetaMap"), *UniqueName), BetaMapSource)
215     Если (GetWarpProfileType() != EDisplayClusterWarpProfileType::warp_SL)
217       Объявляет — mpcdi::GeometryWarpFile* WarpMapSource = mpcdiRegion->GetFileSet()->GetGeometryWarpFile();
218       Если (WarpMapSource)
220         Записывает в WarpMap значение CreateTextureFromGeometry(FString::Printf(TEXT("%s.WarpMap"), *UniqueName), WarpMapSource)
221         Если (WarpMap.IsValid())
223           Возвращает true
229     Вызывает ReleaseResources()
233 Возвращает false
```

<a id="sym-811821"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::FDisplayClusterWarpBlendMPCDIRegionLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 21 · prototype

```
FDisplayClusterWarpBlendMPCDIRegionLoader::FDisplayClusterWarpBlendMPCDIRegionLoader()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811822"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::~FDisplayClusterWarpBlendMPCDIRegionLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 22 · function

```
FDisplayClusterWarpBlendMPCDIRegionLoader::~FDisplayClusterWarpBlendMPCDIRegionLoader()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает ReleaseResources()
```

<a id="sym-811823"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromDataMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 29 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromDataMap(const FString & InUniqueTextureName,mpcdi::DataMap * InDataMap)
```

[Разбор связанной реализации](symbols-0812.md#sym-811816)

Комментарий исходника

```
Creates a WarpMap texture from the DataMap.
```

<a id="sym-811824"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromGeometry

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 32 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromGeometry(const FString & InUniqueTextureName,mpcdi::GeometryWarpFile * InGeometryWarp)
```

[Разбор связанной реализации](symbols-0812.md#sym-811817)

Комментарий исходника

```
Creates a WarpMap texture from the GeometryWarp.
```

<a id="sym-811825"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromPFMFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 35 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromPFMFile(const FString & InPFMFile,float PFMScale,bool bIsUnrealGameSpace)
```

[Разбор связанной реализации](symbols-0812.md#sym-811819)

Комментарий исходника

```
Creates a WarpMap texture from the PFM file.
```

<a id="sym-811826"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 40 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateTextureFromFile(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811818)

Комментарий исходника

```
Creates a texture from the file.
Supported image formats: PNG.
```

<a id="sym-811827"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::LoadRegionFromMPCDIFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 45 · prototype

```
bool FDisplayClusterWarpBlendMPCDIRegionLoader::LoadRegionFromMPCDIFile(const FString & InFilePath,const FString & InBufferName,const FString & InRegionName)
```

[Разбор связанной реализации](symbols-0812.md#sym-811820)

Комментарий исходника

```
Load region data from the MPCDI file into the internal data of this class.
```

<a id="sym-811828"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::CreateWarpBlendInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 51 · prototype

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendMPCDIRegionLoader::CreateWarpBlendInterface()
```

[Разбор связанной реализации](symbols-0812.md#sym-811814)

Комментарий исходника

```
Creates the WarpBlend interface from the internal data of this class.
This function should be called at the end when all internal data is initialized.
```

<a id="sym-811829"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::ReleaseResources

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 55 · prototype

```
void FDisplayClusterWarpBlendMPCDIRegionLoader::ReleaseResources()
```

[Разбор связанной реализации](symbols-0812.md#sym-811815)

Комментарий исходника

```
Release internal resources.
```

<a id="sym-811830"></a>

## FDisplayClusterWarpBlendMPCDIRegionLoader::GetWarpProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MPCDIRegionLoader.h, строка 57 · function

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlendMPCDIRegionLoader::GetWarpProfileType() const
```

AST · строки 57–60

```
59 Возвращает MPCDIAttributes.ProfileType
```

<a id="sym-811831"></a>

## FDisplayClusterWarpBlendLoader_MeshComponent::CreateMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MeshComponent.cpp, строка 27 · function

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MeshComponent::CreateMeshComponent()
```

AST · строки 27–32

```
29 Объявляет — static IDisplayCluster& DisplayClusterAPI = IDisplayCluster::Get();
31 Возвращает DisplayClusterAPI.GetRenderMgr()->CreateMeshComponent()
```

<a id="sym-811832"></a>

## FDisplayClusterWarpBlendLoader_MeshComponent::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MeshComponent.cpp, строка 34 · function

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MeshComponent::Create(const FDisplayClusterWarpInitializer_StaticMesh & InConstructParameters)
```

AST · строки 34–62

```
36 Если (InConstructParameters.WarpMeshComponent != nullptr)
39   Объявляет — TSharedPtr<FDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend = MakeShared<FDisplayClusterWarpBlend, ESPMode::ThreadSafe>();
41   Вызывает WarpBlend->GeometryContext.SetWarpProfileType(EDisplayClusterWarpProfileType::warp_A3D)
43   Объявляет — FDisplayClusterWarpBlend_GeometryProxy& Proxy = WarpBlend->GeometryContext.GeometryProxy;
45   Объявляет — FDisplayClusterMeshUVs MeshUVs(InConstructParameters.BaseUVIndex, InConstructParameters.ChromakeyUVIndex);
47   Вызывает Proxy.PreviewMeshComponentRef.SetSceneComponent(InConstructParameters.PreviewMeshComponent)
49   Записывает в Proxy.WarpMeshComponent значение CreateMeshComponent()
50   Вызывает Proxy.WarpMeshComponent->AssignStaticMeshComponentRefs(InConstructParameters.WarpMeshComponent, MeshUVs, InConstructParameters.OriginComponent, InConstructParameters.StaticMeshComponentLODIndex)
52   Записывает в Proxy.StaticMeshComponentLODIndex значение InConstructParameters.StaticMeshComponentLODIndex
53   Записывает в Proxy.WarpMeshUVs значение MeshUVs
55   Записывает в Proxy.GeometryType значение EDisplayClusterWarpGeometryType::WarpMesh
56   Записывает в Proxy.FrustumGeometryType значение EDisplayClusterWarpFrustumGeometryType::WarpMesh
58   Возвращает WarpBlend
61 Возвращает nullptr
```

<a id="sym-811833"></a>

## FDisplayClusterWarpBlendLoader_MeshComponent::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MeshComponent.cpp, строка 64 · function

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MeshComponent::Create(const FDisplayClusterWarpInitializer_ProceduralMesh & InConstructParameters)
```

AST · строки 64–93

```
66 Если (InConstructParameters.WarpMeshComponent != nullptr)
69   Объявляет — TSharedPtr<FDisplayClusterWarpBlend, ESPMode::ThreadSafe> WarpBlend = MakeShared<FDisplayClusterWarpBlend, ESPMode::ThreadSafe>();
71   Вызывает WarpBlend->GeometryContext.SetWarpProfileType(EDisplayClusterWarpProfileType::warp_A3D)
73   Объявляет — FDisplayClusterWarpBlend_GeometryProxy& Proxy = WarpBlend->GeometryContext.GeometryProxy;
75   Объявляет — FDisplayClusterMeshUVs MeshUVs(InConstructParameters.BaseUVIndex, InConstructParameters.ChromakeyUVIndex);
77   Вызывает Proxy.PreviewMeshComponentRef.SetSceneComponent(InConstructParameters.PreviewMeshComponent)
80   Записывает в Proxy.WarpMeshComponent значение CreateMeshComponent()
81   Вызывает Proxy.WarpMeshComponent->AssignProceduralMeshComponentRefs(InConstructParameters.WarpMeshComponent, MeshUVs, InConstructParameters.OriginComponent, InConstructParameters.ProceduralMeshComponentSectionIndex)
83   Записывает в Proxy.ProceduralMeshComponentSectionIndex значение InConstructParameters.ProceduralMeshComponentSectionIndex
84   Записывает в Proxy.WarpMeshUVs значение MeshUVs
86   Записывает в Proxy.GeometryType значение EDisplayClusterWarpGeometryType::WarpProceduralMesh
87   Записывает в Proxy.FrustumGeometryType значение EDisplayClusterWarpFrustumGeometryType::WarpProceduralMesh
89   Возвращает WarpBlend
92 Возвращает nullptr
```

<a id="sym-811834"></a>

## FDisplayClusterWarpBlendLoader_MeshComponent::CreateMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MeshComponent.h, строка 16 · prototype

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MeshComponent::CreateMeshComponent()
```

[Разбор связанной реализации](symbols-0812.md#sym-811831)

Комментарий исходника

```
Create mesh component instance.
```

<a id="sym-811835"></a>

## FDisplayClusterWarpBlendLoader_MeshComponent::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MeshComponent.h, строка 19 · prototype

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MeshComponent::Create(const FDisplayClusterWarpInitializer_StaticMesh & InConstructParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811832)

Комментарий исходника

```
Create WarpBlend interface from the StaticMesh component.
```

<a id="sym-811836"></a>

## FDisplayClusterWarpBlendLoader_MeshComponent::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_MeshComponent.h, строка 22 · prototype

```
TSharedPtr<FDisplayClusterWarpBlend,ESPMode::ThreadSafe> FDisplayClusterWarpBlendLoader_MeshComponent::Create(const FDisplayClusterWarpInitializer_ProceduralMesh & InConstructParameters)
```

[Разбор связанной реализации](symbols-0812.md#sym-811833)

Комментарий исходника

```
Create WarpBlend interface from the ProceduralMesh component.
```

<a id="sym-811837"></a>

## UE::DisplayClusterWarp::PFMHelpers::GetUnitToCentimeter

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 24 · function

```
float UE::DisplayClusterWarp::PFMHelpers::GetUnitToCentimeter(mpcdi::GeometricUnit GeomUnit)
```

AST · строки 24–50

```
26 Выбор ветви — switch (GeomUnit)
28   Ветка mpcdi::GeometricUnitmm
29     Возвращает 1.f / 10.f
30   Ветка mpcdi::GeometricUnitcm
31     Возвращает 1.f
32   Ветка mpcdi::GeometricUnitdm
33     Возвращает 10.f
34   Ветка mpcdi::GeometricUnitm
35     Возвращает 100.f
36   Ветка mpcdi::GeometricUnitin
37     Возвращает 2.54f
38   Ветка mpcdi::GeometricUnitft
39     Возвращает 30.48f
40   Ветка mpcdi::GeometricUnityd
41     Возвращает 91.44f
42   Ветка mpcdi::GeometricUnitunknown
43     Возвращает 1.f
44   Ветка mpcdi::GeometricUnit2D
45     Возвращает 1.f
46   Ветка default
47     Вызывает checkSlow(false)
48     Возвращает 1.f
```

<a id="sym-811838"></a>

## UE::DisplayClusterWarp::PFMHelpers::GetMPCDI2UEConventionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 52 · function

```
FMatrix UE::DisplayClusterWarp::PFMHelpers::GetMPCDI2UEConventionMatrix(const EDisplayClusterWarpProfileType InProfileType,const float UnitToCentemeter)
```

AST · строки 52–73

```
54 Выбор ветви — switch (InProfileType)
56   Ветка EDisplayClusterWarpProfileType::warp_A3D
57   Ветка EDisplayClusterWarpProfileType::warp_SL
62     Возвращает FMatrix( FPlane(0.f, UnitToCentemeter, 0.f, 0.f), FPlane(0.f, 0.f, UnitToCentemeter, 0.f), FPlane(-UnitToCentemeter, 0.f, 0.f, 0.f), FPlane(0.f, 0.f, 0.f, 1.f))
68   Ветка default
69     Выходит из ближайшего цикла или switch — break;
70 Операция — ;
72 Возвращает FMatrix::Identity
```

<a id="sym-811839"></a>

## UE::DisplayClusterWarp::PFMHelpers::GetUE2UEConventionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 75 · function

```
FMatrix UE::DisplayClusterWarp::PFMHelpers::GetUE2UEConventionMatrix(const float WorldScale)
```

AST · строки 75–82

```
77 Возвращает FMatrix( FPlane(WorldScale, 0.f, 0.f, 0.f), FPlane(0.f, WorldScale, 0.f, 0.f), FPlane(0.f, 0.f, WorldScale, 0.f), FPlane(0.f, 0.f, 0.f, 1.f))
```

<a id="sym-811840"></a>

## UE::DisplayClusterWarp::PFMHelpers::ImportMPCDINode

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 84 · function

```
FVector UE::DisplayClusterWarp::PFMHelpers::ImportMPCDINode(const EDisplayClusterWarpProfileType InProfileType,const mpcdi::NODE & InNode)
```

AST · строки 84–98

```
86 Выбор ветви — switch (InProfileType)
88   Ветка EDisplayClusterWarpProfileType::warp_A3D
89   Ветка EDisplayClusterWarpProfileType::warp_SL
90     Возвращает FVector(InNode.r, InNode.g, InNode.b)
92   Ветка default
93     Выходит из ближайшего цикла или switch — break;
97 Возвращает FVector(InNode.r, InNode.g, 0)
```

<a id="sym-811841"></a>

## UE::DisplayClusterWarp::PFMHelpers::IsMPCDINodeValid

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 105 · function

```
bool UE::DisplayClusterWarp::PFMHelpers::IsMPCDINodeValid(const FVector & InNode)
```

AST · строки 105–118

```
107 Если (FMath::Abs(InNode.X) < kEpsilon && FMath::Abs(InNode.Y) < kEpsilon && FMath::Abs(InNode.Z) < kEpsilon)
109   Возвращает false
112 Если (FMath::IsNaN(InNode.X) || FMath::IsNaN(InNode.Y) || FMath::IsNaN(InNode.Z))
114   Возвращает false
117 Возвращает true
```

<a id="sym-811842"></a>

## FDisplayClusterWarpBlendLoader::LoadFromGeometryWarpFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 125 · function

```
bool FDisplayClusterWarpBlendLoader::LoadFromGeometryWarpFile(const EDisplayClusterWarpProfileType InProfileType,mpcdi::GeometryWarpFile * SourceWarpMap)
```

AST · строки 125–162

```
127 Вызывает check(SourceWarpMap)
129 Если (!InitializeWarpDataImpl(SourceWarpMap->GetSizeX(), SourceWarpMap->GetSizeY()))
131   Возвращает false
134 Объявляет — const FMatrix ConventionMatrix = GetMPCDI2UEConventionMatrix(InProfileType, GetUnitToCentimeter(SourceWarpMap->GetGeometricUnit()));
135 Цикл — for (int32 WarpMapY = 0; WarpMapY < Height; ++WarpMapY)
137   Цикл — for (int32 WarpMapX = 0; WarpMapX < Width; ++WarpMapX)
139     Объявляет — FVector4f& OutPts = WarpData[WarpMapX + WarpMapY * Width];
141     Объявляет — FVector InputPts = ImportMPCDINode(InProfileType, (*SourceWarpMap)(WarpMapX, WarpMapY));
142     Если (IsMPCDINodeValid(InputPts))
144       Объявляет — const FVector ScaledPts = ConventionMatrix.TransformPosition(InputPts);
146       Записывает в OutPts.X значение ScaledPts.X
147       Записывает в OutPts.Y значение ScaledPts.Y
148       Записывает в OutPts.Z значение ScaledPts.Z
149       Записывает в OutPts.W значение 1
151     Иначе
153       Записывает в OutPts значение FVector4f(0.f, 0.f, 0.f, -1.f)
159 Вызывает ClearNoise(InProfileType)
161 Возвращает true
```

<a id="sym-811843"></a>

## FDisplayClusterWarpBlendLoader::LoadFromPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 164 · function

```
bool FDisplayClusterWarpBlendLoader::LoadFromPoint(const EDisplayClusterWarpProfileType InProfileType,const TArray<FVector> & InPoints,int32 WarpX,int32 WarpY,float WorldScale,bool bIsUnrealGameSpace)
```

AST · строки 164–174

```
166 Если (!InitializeWarpDataImpl(WarpX, WarpY))
168   Возвращает false
171 Вызывает LoadGeometryImpl(InProfileType, InPoints, WorldScale, bIsUnrealGameSpace)
173 Возвращает true
```

<a id="sym-811844"></a>

## FDisplayClusterWarpBlendLoader::LoadFromPFM

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 176 · function

```
bool FDisplayClusterWarpBlendLoader::LoadFromPFM(const EDisplayClusterWarpProfileType InProfileType,mpcdi::PFM * SourcePFM,float PFMScale,bool bIsUnrealGameSpace)
```

AST с фрагментами · строки 176–203

```
178 Если (InProfileType == EDisplayClusterWarpProfileType::Invalid)
180   Возвращает false
183 Вызывает check(SourcePFM)
184 Если (!InitializeWarpDataImpl(SourcePFM->GetSizeX(), SourcePFM->GetSizeY()))
186   Возвращает false
189 Объявляет — TArray<FVector> WarpMeshPoints;
190 Вызывает WarpMeshPoints.Reserve(Width * Height)
192 Цикл — for (int32 WarpMapY = 0; WarpMapY < Height; ++WarpMapY)
194   Цикл — for (int32 WarpMapX = 0; WarpMapX < Width; ++WarpMapX)
196     Вызывает WarpMeshPoints.Add(ImportMPCDINode(InProfileType, SourcePFM->operator()(WarpMapX, WarpMapY)))
200 Вызывает LoadGeometryImpl(InProfileType, WarpMeshPoints, PFMScale, bIsUnrealGameSpace)
202 Возвращает true
```

<a id="sym-811845"></a>

## FDisplayClusterWarpBlendLoader::InitializeWarpDataImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 205 · function

```
bool FDisplayClusterWarpBlendLoader::InitializeWarpDataImpl(int32 InWidth,int32 InHeight)
```

AST · строки 205–219

```
207 Если (FMath::Min(InWidth, InHeight) <= 1 || FMath::Max(InWidth, InHeight) >= GMaxTextureDimensions)
209   Вызывает UE_LOGF(LogDisplayClusterWarpBlend, Error, "Invalid PFM warpmap data size '%d x %d'", InWidth, InHeight)
211   Возвращает false
214 Записывает в Width значение InWidth
215 Записывает в Height значение InHeight
216 Записывает в WarpData значение new FVector4f[Width * Height]
218 Возвращает true
```

<a id="sym-811846"></a>

## FDisplayClusterWarpBlendLoader::~FDisplayClusterWarpBlendLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 221 · function

```
FDisplayClusterWarpBlendLoader::~FDisplayClusterWarpBlendLoader()
```

AST · строки 221–228

```
223 Если (WarpData != nullptr)
225   Операция — delete WarpData
226   Записывает в WarpData значение nullptr
```

<a id="sym-811847"></a>

## FDisplayClusterWarpBlendLoader::LoadGeometryImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 230 · function

```
void FDisplayClusterWarpBlendLoader::LoadGeometryImpl(EDisplayClusterWarpProfileType ProfileType,const TArray<FVector> & InPoints,float WorldScale,bool bIsUnrealGameSpace)
```

AST · строки 230–258

```
232 Вызывает check(InPoints.Num() == (Width * Height))
234 Объявляет — FMatrix ConventionMatrix = bIsUnrealGameSpace ? GetUE2UEConventionMatrix(WorldScale) : GetMPCDI2UEConventionMatrix(ProfileType, WorldScale);
236 Объявляет — FVector4f* WarpDataPointIt = WarpData;
237 Перебор — for (const FVector& PointIt : InPoints)
239   Объявляет — const FVector& InPts = PointIt;
241   Объявляет — FVector4f& OutPts = *WarpDataPointIt;
242   Операция — WarpDataPointIt++
244   Если (IsMPCDINodeValid(InPts))
246     Объявляет — const FVector ScaledPts = ConventionMatrix.TransformPosition(InPts);
248     Записывает в OutPts.X значение ScaledPts.X
249     Записывает в OutPts.Y значение ScaledPts.Y
250     Записывает в OutPts.Z значение ScaledPts.Z
251     Записывает в OutPts.W значение 1
253   Иначе
255     Записывает в OutPts значение FVector4f(0.f, 0.f, 0.f, -1.f)
```

<a id="sym-811848"></a>

## FDisplayClusterWarpBlendLoader::Is3DPointValid

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 260 · function

```
bool FDisplayClusterWarpBlendLoader::Is3DPointValid(int32 X,int32 Y) const
```

AST · строки 260–270

```
262 Если (WarpData && X >= 0 && X < Width && Y >= 0 && Y < Height)
264   Объявляет — const FVector4f& Point = WarpData[X + Y * Width];
266   Возвращает Point.W > 0
269 Возвращает false
```

<a id="sym-811849"></a>

## FDisplayClusterWarpBlendLoader::ClearNoise

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 272 · function

```
void FDisplayClusterWarpBlendLoader::ClearNoise(const EDisplayClusterWarpProfileType InProfileType)
```

AST · строки 272–303

```
274 Выбор ветви — switch (InProfileType)
276   Ветка EDisplayClusterWarpProfileType::warp_A3D
277   Ветка EDisplayClusterWarpProfileType::warp_SL
279     Выходит из ближайшего цикла или switch — break;
281   Ветка default
282     Завершает вызов без значения
286 Объявляет — const FIntPoint SearchXYDepth(3, 3);
287 Объявляет — const FIntPoint AllowedXYDepthRules(2, 3);
288 Объявляет — const int32 MinGridSize = 10;
289 Объявляет — const int32 MaxLoopsNum = 50;
291 Если (Width > MinGridSize && Height > MinGridSize)
294   Объявляет — int32 MaxLoops = MaxLoopsNum;
295   Цикл с условием — while (MaxLoops-- > 0)
297     Если (!ClearNoiseImpl(SearchXYDepth, AllowedXYDepthRules))
299       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-811850"></a>

## FDisplayClusterWarpBlendLoader::ClearNoiseImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.cpp, строка 305 · function

```
int32 FDisplayClusterWarpBlendLoader::ClearNoiseImpl(const FIntPoint & SearchLen,const FIntPoint & RemoveRule)
```

AST · строки 305–370

```
307 Объявляет — const int32 SearchX = SearchLen.X * Width / 100;
308 Объявляет — const int32 SearchY = SearchLen.Y * Height / 100;
309 Объявляет — const int32 Rule1X = RemoveRule.X * Width / 100;
310 Объявляет — const int32 Rule1Y = RemoveRule.Y * Height / 100;
312 Объявляет — int32 TotalChangesCount = 0;
313 Объявляет — static const int32 DirIndexValue[] = { -1, 1 };
315 Цикл — for (int32 Y = 0; Y < Height; ++Y)
317   Цикл — for (int32 X = 0; X < Width; ++X)
319     Если (Is3DPointValid(X, Y))
321       Объявляет — int32 XLen = 0;
322       Объявляет — int32 YLen = 0;
324       Цикл — for (int32 DirIndex = 0; DirIndex < 2; DirIndex++)
326         Объявляет — int32 dx = 0;
327         Объявляет — int32 dy = 0;
329         Цикл — for (int32 Offset = 1; Offset <= SearchX; Offset++)
331           Если (Is3DPointValid(X + DirIndexValue[DirIndex] * Offset, Y))
333             Операция — dx++
335           Иначе
337             Выходит из ближайшего цикла или switch — break;
340         Цикл — for (int32 Offset = 1; Offset <= SearchY; Offset++)
342           Если (Is3DPointValid(X, Y + DirIndexValue[DirIndex] * Offset))
344             Операция — dy++
346           Иначе
348             Выходит из ближайшего цикла или switch — break;
352         Записывает в XLen значение FMath::Max(XLen, dx)
353         Записывает в YLen значение FMath::Max(YLen, dy)
356       Объявляет — const bool Test1 = XLen >= Rule1X && YLen >= Rule1Y;
357       Объявляет — const bool Test2 = YLen >= Rule1X && XLen >= Rule1Y;
359       Если (!Test1 && !Test2)
362         Записывает в WarpData[X + Y * Width] значение FVector4f(0.f, 0.f, 0.f, -1.f)
363         Операция — TotalChangesCount++
369 Возвращает TotalChangesCount
```

<a id="sym-811851"></a>

## FDisplayClusterWarpBlendLoader::FDisplayClusterWarpBlendLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 18 · prototype

```
FDisplayClusterWarpBlendLoader::FDisplayClusterWarpBlendLoader()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811852"></a>

## FDisplayClusterWarpBlendLoader::~FDisplayClusterWarpBlendLoader

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 19 · prototype

```
FDisplayClusterWarpBlendLoader::~FDisplayClusterWarpBlendLoader()
```

[Разбор связанной реализации](symbols-0812.md#sym-811846)

<a id="sym-811853"></a>

## FDisplayClusterWarpBlendLoader::GetWidth

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 23 · function

```
int32 FDisplayClusterWarpBlendLoader::GetWidth() const
```

AST · строки 23–26

```
25 Возвращает Width
```

<a id="sym-811854"></a>

## FDisplayClusterWarpBlendLoader::GetHeight

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 29 · function

```
int32 FDisplayClusterWarpBlendLoader::GetHeight() const
```

AST · строки 29–32

```
31 Возвращает Height
```

<a id="sym-811855"></a>

## FDisplayClusterWarpBlendLoader::GetWarpData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 35 · function

```
const FVector4f * FDisplayClusterWarpBlendLoader::GetWarpData() const
```

AST · строки 35–38

```
37 Возвращает WarpData
```

<a id="sym-811856"></a>

## FDisplayClusterWarpBlendLoader::LoadFromGeometryWarpFile

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 41 · prototype

```
bool FDisplayClusterWarpBlendLoader::LoadFromGeometryWarpFile(const EDisplayClusterWarpProfileType InProfileType,mpcdi::GeometryWarpFile * SourceWarpMap)
```

[Разбор связанной реализации](symbols-0812.md#sym-811842)

Комментарий исходника

```
Load WarpMap from GeometryWarpFile structure.
```

<a id="sym-811857"></a>

## FDisplayClusterWarpBlendLoader::LoadFromPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 44 · prototype

```
bool FDisplayClusterWarpBlendLoader::LoadFromPoint(const EDisplayClusterWarpProfileType InProfileType,const TArray<FVector> & InPoints,int32 WarpX,int32 WarpY,float WorldScale,bool bIsUnrealGameSpace)
```

[Разбор связанной реализации](symbols-0812.md#sym-811843)

Комментарий исходника

```
Load WarpMap from points.
```

<a id="sym-811858"></a>

## FDisplayClusterWarpBlendLoader::LoadFromPFM

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 47 · prototype

```
bool FDisplayClusterWarpBlendLoader::LoadFromPFM(const EDisplayClusterWarpProfileType InProfileType,mpcdi::PFM * SourcePFM,float PFMScale,bool bIsUnrealGameSpace)
```

[Разбор связанной реализации](symbols-0812.md#sym-811844)

Комментарий исходника

```
Load WarpMap from PFM structure.
```

<a id="sym-811859"></a>

## FDisplayClusterWarpBlendLoader::InitializeWarpDataImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 51 · prototype

```
bool FDisplayClusterWarpBlendLoader::InitializeWarpDataImpl(int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0812.md#sym-811845)

Комментарий исходника

```
Initializes WarpData and returns true if successful.
```

<a id="sym-811860"></a>

## FDisplayClusterWarpBlendLoader::LoadGeometryImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 54 · prototype

```
void FDisplayClusterWarpBlendLoader::LoadGeometryImpl(EDisplayClusterWarpProfileType ProfileType,const TArray<FVector> & InPoints,float WorldScale,bool bIsUnrealGameSpace)
```

[Разбор связанной реализации](symbols-0812.md#sym-811847)

Комментарий исходника

```
Load data from points with scaling and space conversion.
```

<a id="sym-811861"></a>

## FDisplayClusterWarpBlendLoader::Is3DPointValid

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 57 · prototype

```
bool FDisplayClusterWarpBlendLoader::Is3DPointValid(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811848)

Комментарий исходника

```
Returns true if this point can be used in the warp.
```

<a id="sym-811862"></a>

## FDisplayClusterWarpBlendLoader::ClearNoise

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 63 · prototype

```
void FDisplayClusterWarpBlendLoader::ClearNoise(const EDisplayClusterWarpProfileType InProfileType)
```

[Разбор связанной реализации](symbols-0812.md#sym-811849)

Комментарий исходника

```
Helper: The calibration data is not perfect and contains noise.
This function deletes disconnected point areas.
Useful for large warp nets.
```

<a id="sym-811863"></a>

## FDisplayClusterWarpBlendLoader::ClearNoiseImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Loader/DisplayClusterWarpBlendLoader_WarpMap.h, строка 66 · prototype

```
int32 FDisplayClusterWarpBlendLoader::ClearNoiseImpl(const FIntPoint & SearchLen,const FIntPoint & RemoveRule)
```

[Разбор связанной реализации](symbols-0812.md#sym-811850)

Комментарий исходника

```
Implementation of the ClearNoice().
```

<a id="sym-811864"></a>

## FDisplayClusterWarpBlendMath_Frustum::FDisplayClusterWarpBlendMath_Frustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 82 · function

```
FDisplayClusterWarpBlendMath_Frustum::FDisplayClusterWarpBlendMath_Frustum(FDisplayClusterWarpData & InWarpData,FDisplayClusterWarpBlend_GeometryContext & InGeometryContext)
```

AST · строки 82–95

```
83 Инициализирует — : GeometryContext(InGeometryContext) , WarpData(InWarpData)
86 Вызывает check(WarpData.WarpEye.IsValid())
89 Записывает в WarpData.bEnabledRotateFrustumToFitContextSize значение GDisplayClusterWarpBlendRotateFrustumToFitContextSize != 0
90 Записывает в WarpData.bFindBestProjectionType значение GDisplayClusterWarpBlendMPCDIProjectionAuto != 0
91 Записывает в WarpData.FrustumType значение (EDisplayClusterWarpBlendFrustumType)(GDisplayClusterWarpBlendMPCDIFrustumMethod)
92 Записывает в WarpData.StereoMode значение (EDisplayClusterWarpBlendStereoMode)(GDisplayClusterWarpBlendMPCDIStereoMode)
94 Вызывает SetParameter((EDisplayClusterWarpBlendProjectionType)(GDisplayClusterWarpBlendMPCDIProjectionMode))
```

<a id="sym-811865"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 97 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustum()
```

AST · строки 97–132

```
100 Вызывает InitializeWarpProjectionData()
103 Если (ShouldHandleOverrideCalcFrustum())
105   Если (OverrideCalcFrustum())
107     Возвращает EndCalcFrustum()
110   Возвращает false
113 Выбор ветви — switch (GeometryContext.GetWarpProfileType())
115   Ветка EDisplayClusterWarpProfileType::warp_2D
116     Возвращает CalcFrustum2D()
118   Ветка EDisplayClusterWarpProfileType::warp_3D
119     Возвращает CalcFrustum3D()
121   Ветка EDisplayClusterWarpProfileType::warp_A3D
122     Возвращает CalcFrustumA3D()
124   Ветка EDisplayClusterWarpProfileType::warp_SL
125     Возвращает CalcFrustumSL()
127   Ветка default
128     Выходит из ближайшего цикла или switch — break;
131 Возвращает false
```

<a id="sym-811866"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 134 · function

```
FMatrix FDisplayClusterWarpBlendMath_Frustum::CalcProjectionMatrix(const FDisplayClusterWarpProjection & InWarpProjection)
```

AST с фрагментами · строки 134–156

```
136 Вызывает check(WarpData.WarpEye.IsValid())
138 Если (IDisplayClusterViewport* Viewport = WarpData.WarpEye->GetViewport())
140   Объявляет — const uint32 ContextNum = WarpData.WarpEye->ContextNum;
141   Если (Viewport->GetContexts().IsValidIndex(ContextNum))
144     Объявляет — const bool bIsAnglesInput = InWarpProjection.DataType == EDisplayClusterWarpAngleUnit::Degrees;
146     Вызывает Viewport->CalculateProjectionMatrix(ContextNum, InWarpProjection.Left, InWarpProjection.Right, InWarpProjection.Top, InWarpProjection.Bottom, InWarpProjection.ZNear, InWarpProjection.ZFar, bIsAnglesInput)
151     Возвращает Viewport->GetContexts()[ContextNum].ProjectionMatrix
155 Возвращает FMatrix::Identity
```

<a id="sym-811867"></a>

## FDisplayClusterWarpBlendMath_Frustum::ShouldRotateFrustumToFitContextSize

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 158 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ShouldRotateFrustumToFitContextSize() const
```

AST · строки 158–161

```
160 Возвращает WarpData.bEnabledRotateFrustumToFitContextSize && WarpData.bRotateFrustumToFitContextSize
```

<a id="sym-811868"></a>

## FDisplayClusterWarpBlendMath_Frustum::EndCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 163 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::EndCalcFrustum()
```

AST · строки 163–230

```
166 Вызывает ImplFitFrustumToContextSize()
169 Записывает в WarpData.GeometryWarpProjection.CameraLocation значение WarpData.GeometryWarpProjection.EyeLocation
170 Записывает в WarpData.GeometryWarpProjection.CameraRotation значение WarpData.Local2World.Rotator()
173 Записывает в WarpData.WarpProjection значение WarpData.GeometryWarpProjection
175 Вызывает check(WarpData.WarpEye.IsValid())
177 Если (WarpData.WarpEye->WarpPolicy.IsValid())
179   Если (IDisplayClusterViewport* Viewport = WarpData.WarpEye->GetViewport())
181     Вызывает WarpData.WarpEye->WarpPolicy->EndCalcFrustum(Viewport, WarpData.WarpEye->ContextNum)
187 Объявляет — FRotator CameraRotation = WarpData.WarpProjection.CameraRotation;
188 Объявляет — FMatrix RegionMatrix = GeometryContext.GetRegionMatrix();
191 Записывает в WarpData.WarpContext.bFrustumRotated значение ShouldRotateFrustumToFitContextSize()
192 Если (WarpData.WarpContext.bFrustumRotated)
194   Объявляет — static FQuat PostRotation = FRotator(0, 0, -90).Quaternion();
197   Записывает в CameraRotation значение (CameraRotation.Quaternion() * PostRotation).Rotator()
200   Вызывает WarpData.WarpProjection.RotateProjectionAngles90Degree()
203   Объявляет — static FMatrix Rotate90DegreeCCW( FPlane(0, 1, 0, 0), FPlane(-1, 0, 0, 0), FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 1));
209   Записывает в RegionMatrix значение RegionMatrix * Rotate90DegreeCCW
213 Записывает в WarpData.WarpContext.GeometryProjectionMatrix значение CalcProjectionMatrix(WarpData.GeometryWarpProjection)
214 Записывает в WarpData.WarpContext.ProjectionMatrix значение CalcProjectionMatrix(WarpData.WarpProjection)
217 Записывает в WarpData.WarpContext.Rotation значение CameraRotation
218 Записывает в WarpData.WarpContext.Location значение WarpData.WarpProjection.CameraLocation
220 Записывает в WarpData.WarpContext.UVMatrix значение GetUVMatrix(WarpData.WarpContext.GeometryProjectionMatrix)
222 Записывает в WarpData.WarpContext.TextureMatrix значение GeometryContext.GetTextureMatrix()
223 Записывает в WarpData.WarpContext.RegionMatrix значение RegionMatrix
225 Записывает в WarpData.WarpContext.MeshToStageMatrix значение GeometryContext.Context.GeometryToOrigin
227 Записывает в WarpData.WarpContext.bIsValid значение true
229 Возвращает true
```

<a id="sym-811869"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplFitFrustumToContextSize

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 232 · function

```
void FDisplayClusterWarpBlendMath_Frustum::ImplFitFrustumToContextSize()
```

AST · строки 232–290

```
234 Вызывает check(WarpData.WarpEye.IsValid())
236 Объявляет — const uint32 ContextNum = WarpData.WarpEye->ContextNum;
237 Объявляет — const IDisplayClusterViewport* Viewport = WarpData.WarpEye->GetViewport();
238 Если (!Viewport || !Viewport->GetContexts().IsValidIndex(ContextNum))
240   Завершает вызов без значения
243 Объявляет — const FIntPoint ContextSize = Viewport->GetContexts()[ContextNum].ContextSize;
246 Объявляет — FDisplayClusterWarpProjection CurrentWarpProjection = WarpData.GeometryWarpProjection;
247 Если (ShouldRotateFrustumToFitContextSize())
249   Вызывает CurrentWarpProjection.RotateProjectionAngles90Degree()
253 Объявляет — const float HFoV = FMath::Abs(CurrentWarpProjection.Right - CurrentWarpProjection.Left);
254 Объявляет — const float VFoV = FMath::Abs(CurrentWarpProjection.Top - CurrentWarpProjection.Bottom);
258 Объявляет — const bool bValidValues = !FMath::IsNearlyZero(HFoV) && !FMath::IsNearlyZero(VFoV) && (ContextSize.X > 0) && (ContextSize.Y > 0);
264 Если (!bValidValues)
266   Завершает вызов без значения
269 Объявляет — const bool bFrustumIsWide = HFoV > VFoV;
270 Объявляет — const bool bContextSizeIsWide = ContextSize.X > ContextSize.Y;
273 Если (bContextSizeIsWide == bFrustumIsWide)
275   Завершает вызов без значения
283 Если (FMath::IsNearlyEqual(HFoV / VFoV, 1.0, GDisplayClusterFrustumOrientationFitHysteresis))
285   Завершает вызов без значения
289 Записывает в WarpData.bRotateFrustumToFitContextSize значение !WarpData.bRotateFrustumToFitContextSize
```

<a id="sym-811870"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetUVMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 292 · function

```
FMatrix FDisplayClusterWarpBlendMath_Frustum::GetUVMatrix(const FMatrix & InProjectionMatrix) const
```

AST · строки 292–312

```
296 Объявляет — static const FMatrix Game2Render( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
302 Выбор ветви — switch (GeometryContext.GetWarpProfileType())
304   Ветка EDisplayClusterWarpProfileType::warp_A3D
305     Возвращает WarpData.Local2World.Inverse() * Game2Render * InProjectionMatrix
307   Ветка default
308     Выходит из ближайшего цикла или switch — break;
311 Возвращает FMatrix::Identity
```

<a id="sym-811871"></a>

## FDisplayClusterWarpBlendMath_Frustum::ShouldUseCustomViewDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 314 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ShouldUseCustomViewDirection() const
```

AST · строки 314–317

```
316 Возвращает WarpData.WarpEye->OverrideViewTarget.IsSet() || WarpData.WarpEye->OverrideViewDirection.IsSet()
```

<a id="sym-811872"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetViewTarget

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 319 · function

```
FVector FDisplayClusterWarpBlendMath_Frustum::GetViewTarget() const
```

AST · строки 319–322

```
321 Возвращает WarpData.WarpEye->OverrideViewTarget.IsSet() ? WarpData.WarpEye->OverrideViewTarget.GetValue() : GeometryContext.Context.AABBox.GetCenter()
```

<a id="sym-811873"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetViewDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 324 · function

```
FVector FDisplayClusterWarpBlendMath_Frustum::GetViewDirection()
```

AST · строки 324–344

```
326 Вызывает check(WarpData.WarpEye.IsValid())
328 Если (WarpData.WarpEye->OverrideViewDirection.IsSet())
330   Возвращает WarpData.WarpEye->OverrideViewDirection.GetValue()
334 Объявляет — const FVector ViewTargetLocation = GetViewTarget();
337 Если (WarpData.StereoMode == EDisplayClusterWarpBlendStereoMode::AsymmetricAABB)
340   Возвращает (ViewTargetLocation - WarpData.WarpEye->ViewPoint.GetEyeLocation()).GetSafeNormal()
343 Возвращает (ViewTargetLocation - WarpData.WarpEye->ViewPoint.Location).GetSafeNormal()
```

<a id="sym-811874"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetProjectionClip

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 346 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::GetProjectionClip(const FVector4 & InPoint,const FMatrix & InGeometryToFrustumA3D,FDisplayClusterWarpProjection & InOutWarpProjection)
```

AST · строки 346–372

```
348 Если (InPoint.W > 0)
350   Объявляет — FVector4 ProjectedVertice = InGeometryToFrustumA3D.TransformFVector4(InPoint);
353   Если (isnan(ProjectedVertice.X) || isnan(ProjectedVertice.Y) || isnan(ProjectedVertice.Z) || ProjectedVertice.X <= 0 || FMath::IsNearlyZero(ProjectedVertice.X, (FVector4::FReal)1.e-6f))
356     Возвращает false
359   Объявляет — const double Scale = InOutWarpProjection.ZNear / ProjectedVertice.X;
361   Обновляет ProjectedVertice.Y операцией *= с Scale
362   Обновляет ProjectedVertice.Z операцией *= с Scale
364   Записывает в InOutWarpProjection.Left значение FMath::Min(InOutWarpProjection.Left, ProjectedVertice.Y)
365   Записывает в InOutWarpProjection.Right значение FMath::Max(InOutWarpProjection.Right, ProjectedVertice.Y)
367   Записывает в InOutWarpProjection.Top значение FMath::Max(InOutWarpProjection.Top, ProjectedVertice.Z)
368   Записывает в InOutWarpProjection.Bottom значение FMath::Min(InOutWarpProjection.Bottom, ProjectedVertice.Z)
371 Возвращает true
```

<a id="sym-811875"></a>

## FDisplayClusterWarpBlendMath_Frustum::ShouldHandleOverrideCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 374 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ShouldHandleOverrideCalcFrustum() const
```

AST · строки 374–387

```
376 Вызывает check(WarpData.WarpEye.IsValid())
378 Если (WarpData.WarpEye->WarpPolicy.IsValid())
380   Если (IDisplayClusterViewport* Viewport = WarpData.WarpEye->GetViewport())
382     Возвращает WarpData.WarpEye->WarpPolicy->ShouldOverrideCalcFrustum(Viewport)
386 Возвращает false
```

<a id="sym-811876"></a>

## FDisplayClusterWarpBlendMath_Frustum::OverrideCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.cpp, строка 389 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::OverrideCalcFrustum()
```

AST · строки 389–402

```
391 Вызывает check(WarpData.WarpEye.IsValid())
393 Если (WarpData.WarpEye->WarpPolicy.IsValid())
395   Если (IDisplayClusterViewport* Viewport = WarpData.WarpEye->GetViewport())
397     Возвращает WarpData.WarpEye->WarpPolicy->OverrideCalcFrustum(Viewport, WarpData.WarpEye->ContextNum)
401 Возвращает false
```

<a id="sym-811877"></a>

## FDisplayClusterWarpBlendMath_Frustum::FDisplayClusterWarpBlendMath_Frustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 16 · prototype

```
FDisplayClusterWarpBlendMath_Frustum::FDisplayClusterWarpBlendMath_Frustum(FDisplayClusterWarpData & InWarpData,FDisplayClusterWarpBlend_GeometryContext & InGeometryContext)
```

[Разбор связанной реализации](symbols-0812.md#sym-811864)

<a id="sym-811878"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 20 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustum()
```

[Разбор связанной реализации](symbols-0812.md#sym-811865)

Комментарий исходника

```
Entry point.
```

<a id="sym-811879"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustum2D

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 24 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustum2D()
```

[Разбор связанной реализации](symbols-0812.md#sym-811913)

Комментарий исходника

```
Math for mpcdi 2D profile.
```

<a id="sym-811880"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustum3D

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 27 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustum3D()
```

[Разбор связанной реализации](symbols-0812.md#sym-811914)

Комментарий исходника

```
Math for mpcdi 3D profile.
```

<a id="sym-811881"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustumA3D

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 30 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustumA3D()
```

[Разбор связанной реализации](symbols-0812.md#sym-811915)

Комментарий исходника

```
Math for mpcdi A3D profile.
```

<a id="sym-811882"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustumSL

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 33 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustumSL()
```

[Разбор связанной реализации](symbols-0812.md#sym-811916)

Комментарий исходника

```
Math for mpcdi SL profile.
```

<a id="sym-811883"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 37 · prototype

```
FMatrix FDisplayClusterWarpBlendMath_Frustum::CalcProjectionMatrix(const FDisplayClusterWarpProjection & InWarpProjection)
```

[Разбор связанной реализации](symbols-0812.md#sym-811866)

Комментарий исходника

```
Calculate projection matrix from angles
```

<a id="sym-811884"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetWarpProfileType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 40 · function

```
EDisplayClusterWarpProfileType FDisplayClusterWarpBlendMath_Frustum::GetWarpProfileType() const
```

Возвращает результат GeometryContext.GetWarpProfileType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GeometryContext.GetWarpProfileType()
```

<a id="sym-811885"></a>

## FDisplayClusterWarpBlendMath_Frustum::SetParameter

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 46 · function

```
void FDisplayClusterWarpBlendMath_Frustum::SetParameter(EDisplayClusterWarpBlendProjectionType InParameterValue)
```

AST · строки 46–56

```
48 Записывает в WarpData.ProjectionType значение InParameterValue
51 Если (WarpData.ProjectionType >= EDisplayClusterWarpBlendProjectionType::RuntimeProjectionModes)
54   Записывает в WarpData.ProjectionType значение EDisplayClusterWarpBlendProjectionType::DynamicAABBCenter
```

<a id="sym-811886"></a>

## FDisplayClusterWarpBlendMath_Frustum::ShouldRotateFrustumToFitContextSize

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 59 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ShouldRotateFrustumToFitContextSize() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811867)

<a id="sym-811887"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplUpdateProjectionType

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 61 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplUpdateProjectionType()
```

AST · строки 61–84

```
63 Выбор ветви — switch (WarpData.ProjectionType)
66   Ветка EDisplayClusterWarpBlendProjectionType::DynamicAABBCenter
67     Выходит из ближайшего цикла или switch — break;
69   Ветка EDisplayClusterWarpBlendProjectionType::StaticSurfaceNormal
70     Записывает в WarpData.ProjectionType значение EDisplayClusterWarpBlendProjectionType::RuntimeStaticSurfaceNormalInverted
71     Возвращает true
73   Ветка EDisplayClusterWarpBlendProjectionType::StaticSurfacePlane
74     Записывает в WarpData.ProjectionType значение EDisplayClusterWarpBlendProjectionType::RuntimeStaticSurfacePlaneInverted
75     Возвращает true
77   Ветка default
78     Записывает в WarpData.ProjectionType значение EDisplayClusterWarpBlendProjectionType::DynamicAABBCenter
79     Возвращает true
83 Возвращает false
```

<a id="sym-811888"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetUVMatrix

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 86 · prototype

```
FMatrix FDisplayClusterWarpBlendMath_Frustum::GetUVMatrix(const FMatrix & InProjectionMatrix) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811870)

<a id="sym-811889"></a>

## FDisplayClusterWarpBlendMath_Frustum::ShouldUseCustomViewDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 88 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ShouldUseCustomViewDirection() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811871)

<a id="sym-811890"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetViewTarget

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 90 · prototype

```
FVector FDisplayClusterWarpBlendMath_Frustum::GetViewTarget() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811872)

<a id="sym-811891"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetViewDirection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 93 · prototype

```
FVector FDisplayClusterWarpBlendMath_Frustum::GetViewDirection()
```

[Разбор связанной реализации](symbols-0812.md#sym-811873)

Комментарий исходника

```
Get view direction.
```

<a id="sym-811892"></a>

## FDisplayClusterWarpBlendMath_Frustum::InitializeWarpProjectionData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 96 · prototype

```
void FDisplayClusterWarpBlendMath_Frustum::InitializeWarpProjectionData()
```

[Разбор связанной реализации](symbols-0812.md#sym-811908)

Комментарий исходника

```
Initialize warp projection data before search.
```

<a id="sym-811893"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcViewProjectionMatrices

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 99 · prototype

```
void FDisplayClusterWarpBlendMath_Frustum::ImplCalcViewProjectionMatrices()
```

[Разбор связанной реализации](symbols-0812.md#sym-811907)

Комментарий исходника

```
build projection plane matrices.
```

<a id="sym-811894"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 102 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection()
```

[Разбор связанной реализации](symbols-0812.md#sym-811905)

Комментарий исходника

```
Frustum build logics:
```

<a id="sym-811895"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_AABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 103 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_AABB(const FMatrix & InGeometryToFrustumMatrix)
```

[Разбор связанной реализации](symbols-0812.md#sym-811909)

<a id="sym-811896"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 104 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMap(const FMatrix & InGeometryToFrustumMatrix)
```

[Разбор связанной реализации](symbols-0812.md#sym-811910)

<a id="sym-811897"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 105 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMesh(const FMatrix & InGeometryToFrustumMatrix)
```

[Разбор связанной реализации](symbols-0812.md#sym-811911)

<a id="sym-811898"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 106 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpProceduralMesh(const FMatrix & InGeometryToFrustumMatrix)
```

[Разбор связанной реализации](symbols-0812.md#sym-811912)

<a id="sym-811899"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_MPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 107 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_MPCDIAttributes(const FMatrix & InGeometryToFrustumMatrix)
```

[Разбор связанной реализации](symbols-0812.md#sym-811906)

<a id="sym-811900"></a>

## FDisplayClusterWarpBlendMath_Frustum::EndCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 109 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::EndCalcFrustum()
```

[Разбор связанной реализации](symbols-0812.md#sym-811868)

<a id="sym-811901"></a>

## FDisplayClusterWarpBlendMath_Frustum::ShouldHandleOverrideCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 113 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::ShouldHandleOverrideCalcFrustum() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811875)

<a id="sym-811902"></a>

## FDisplayClusterWarpBlendMath_Frustum::OverrideCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 114 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::OverrideCalcFrustum()
```

[Разбор связанной реализации](symbols-0812.md#sym-811876)

<a id="sym-811903"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplFitFrustumToContextSize

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 119 · prototype

```
void FDisplayClusterWarpBlendMath_Frustum::ImplFitFrustumToContextSize()
```

[Разбор связанной реализации](symbols-0812.md#sym-811869)

Комментарий исходника

```
When necessary, rotates by 90 deg. the frustum to better fit the aspect ratio of the viewport.
```

<a id="sym-811904"></a>

## FDisplayClusterWarpBlendMath_Frustum::GetProjectionClip

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum.h, строка 122 · prototype

```
bool FDisplayClusterWarpBlendMath_Frustum::GetProjectionClip(const FVector4 & InPoint,const FMatrix & InGeometryToFrustumA3D,FDisplayClusterWarpProjection & InOutWarpProjection)
```

[Разбор связанной реализации](symbols-0812.md#sym-811874)

<a id="sym-811905"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 17 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection()
```

AST · строки 17–46

```
20 Вызывает ImplCalcViewProjectionMatrices()
23 Вызывает WarpData.GeometryWarpProjection.ResetProjectionAngles()
25 Объявляет — const FMatrix GeometryToFrustumMatrix = GeometryContext.Context.GeometryToOrigin * WarpData.Local2World.Inverse();
27 Выбор ветви — switch (GeometryContext.GeometryProxy.FrustumGeometryType)
29   Ветка EDisplayClusterWarpFrustumGeometryType::WarpMap
30     Возвращает ImplCalcFrustumProjection_WarpMap(GeometryToFrustumMatrix)
32   Ветка EDisplayClusterWarpFrustumGeometryType::WarpMesh
33     Возвращает ImplCalcFrustumProjection_WarpMesh(GeometryToFrustumMatrix)
35   Ветка EDisplayClusterWarpFrustumGeometryType::WarpProceduralMesh
36     Возвращает ImplCalcFrustumProjection_WarpProceduralMesh(GeometryToFrustumMatrix)
38   Ветка EDisplayClusterWarpFrustumGeometryType::MPCDIAttributes
39     Возвращает ImplCalcFrustumProjection_MPCDIAttributes(GeometryToFrustumMatrix)
41   Ветка default
42     Выходит из ближайшего цикла или switch — break;
45 Возвращает false
```

<a id="sym-811906"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_MPCDIAttributes

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 48 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_MPCDIAttributes(const FMatrix & InGeometryToFrustumMatrix)
```

AST · строки 48–88

```
50 Объявляет — const FDisplayClusterWarpMPCDIAttributes& MPCDIAttributes = GeometryContext.GeometryProxy.MPCDIAttributes;
51 Выбор ветви — switch (GetWarpProfileType())
53   Ветка EDisplayClusterWarpProfileType::warp_2D
56     Объявляет — TArray<FVector> ScreenPoints;
57     Вызывает FDisplayClusterWarpBlendExporter_WarpMap::Get2DProfileGeometry(MPCDIAttributes, ScreenPoints)
59     Объявляет — bool bOutOfFrustumPoints = false;
62     Перебор — for (const FVector& Pts : ScreenPoints)
64       Обновляет bOutOfFrustumPoints операцией |= с !GetProjectionClip(Pts, InGeometryToFrustumMatrix, WarpData.GeometryWarpProjection)
67     Возвращает bOutOfFrustumPoints == false
70   Ветка EDisplayClusterWarpProfileType::warp_3D
73     Объявляет — const float ZNear = WarpData.GeometryWarpProjection.ZFar;
76     Записывает в WarpData.GeometryWarpProjection.Left значение (ZNear * FMath::Tan(FMath::DegreesToRadians(MPCDIAttributes.Frustum.Angles.X)))
77     Записывает в WarpData.GeometryWarpProjection.Right значение (ZNear * FMath::Tan(FMath::DegreesToRadians(MPCDIAttributes.Frustum.Angles.Y)))
78     Записывает в WarpData.GeometryWarpProjection.Top значение (ZNear * FMath::Tan(FMath::DegreesToRadians(MPCDIAttributes.Frustum.Angles.Z)))
79     Записывает в WarpData.GeometryWarpProjection.Bottom значение (ZNear * FMath::Tan(FMath::DegreesToRadians(MPCDIAttributes.Frustum.Angles.W)))
81     Возвращает true
83   Ветка default
84     Выходит из ближайшего цикла или switch — break;
87 Возвращает false
```

<a id="sym-811907"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcViewProjectionMatrices

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 90 · function

```
void FDisplayClusterWarpBlendMath_Frustum::ImplCalcViewProjectionMatrices()
```

AST · строки 90–135

```
93 Объявляет — FVector ViewDir = GetViewDirection();
95 Если (!ShouldUseCustomViewDirection())
97   Выбор ветви — switch (WarpData.ProjectionType)
99     Ветка EDisplayClusterWarpBlendProjectionType::StaticSurfacePlane
100       Записывает в ViewDir значение GeometryContext.Context.SurfaceViewPlane
101       Выходит из ближайшего цикла или switch — break;
103     Ветка EDisplayClusterWarpBlendProjectionType::RuntimeStaticSurfacePlaneInverted
105       Записывает в ViewDir значение -GeometryContext.Context.SurfaceViewPlane
106       Выходит из ближайшего цикла или switch — break;
108     Ветка EDisplayClusterWarpBlendProjectionType::StaticSurfaceNormal
110       Записывает в ViewDir значение GeometryContext.Context.SurfaceViewNormal
111       Выходит из ближайшего цикла или switch — break;
113     Ветка EDisplayClusterWarpBlendProjectionType::RuntimeStaticSurfaceNormalInverted
115       Записывает в ViewDir значение -GeometryContext.Context.SurfaceViewNormal
116       Выходит из ближайшего цикла или switch — break;
118     Ветка default
119       Выходит из ближайшего цикла или switch — break;
123 Объявляет — FVector const NewX = ViewDir.GetSafeNormal();
124 Если (FMath::Abs(NewX.Z) < (1.f - KINDA_SMALL_NUMBER))
126   Записывает в WarpData.Local2World значение FRotationMatrix::MakeFromXZ(NewX, FVector(0.f, 0.f, 1.f))
128 Иначе
130   Записывает в WarpData.Local2World значение FRotationMatrix::MakeFromXY(NewX, FVector(0.f, 1.f, 0.f))
134 Вызывает WarpData.Local2World.SetOrigin(WarpData.GeometryWarpProjection.EyeLocation)
```

<a id="sym-811908"></a>

## FDisplayClusterWarpBlendMath_Frustum::InitializeWarpProjectionData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 137 · function

```
void FDisplayClusterWarpBlendMath_Frustum::InitializeWarpProjectionData()
```

AST · строки 137–160

```
139 Вызывает check(WarpData.WarpEye)
142 Записывает в WarpData.GeometryWarpProjection значение FDisplayClusterWarpProjection()
144 Если (IDisplayClusterViewport* Viewport = WarpData.WarpEye->GetViewport())
146   Объявляет — const FVector2D ClippingPLanes = Viewport->GetClippingPlanes();
148   Записывает в WarpData.GeometryWarpProjection.ZNear значение ClippingPLanes.X
149   Записывает в WarpData.GeometryWarpProjection.ZFar значение ClippingPLanes.Y
151 Иначе
153   Записывает в WarpData.GeometryWarpProjection.ZNear значение GNearClippingPlane
154   Записывает в WarpData.GeometryWarpProjection.ZFar значение WarpData.GeometryWarpProjection.ZNear
157 Записывает в WarpData.GeometryWarpProjection.WorldScale значение WarpData.WarpEye->WorldScale
159 Записывает в WarpData.GeometryWarpProjection.EyeLocation значение WarpData.WarpEye->ViewPoint.GetEyeLocation()
```

<a id="sym-811909"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_AABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 162 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_AABB(const FMatrix & InGeometryToFrustumMatrix)
```

AST · строки 162–173

```
164 Объявляет — bool bOutOfFrustumPoints = false;
167 Цикл — for (int32 AABBPointIndex = 0; AABBPointIndex < 8; AABBPointIndex++)
169   Обновляет bOutOfFrustumPoints операцией |= с !GetProjectionClip(GeometryContext.Context.AABBox.GetAABBPts(AABBPointIndex), InGeometryToFrustumMatrix, WarpData.GeometryWarpProjection)
172 Возвращает bOutOfFrustumPoints == false
```

<a id="sym-811910"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 175 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMap(const FMatrix & InGeometryToFrustumMatrix)
```

AST · строки 175–240

```
177 Объявляет — const TSharedPtr<IDisplayClusterRender_Texture, ESPMode::ThreadSafe>& WarpMapTexture = GeometryContext.GeometryProxy.WarpMapTexture;
178 Если (const FVector4f* SourcePts = (FVector4f*)(WarpMapTexture.IsValid() ? WarpMapTexture->GetData() : nullptr))
180   Объявляет — const FIntPoint WarpMapTextureSize(WarpMapTexture->GetWidth(), WarpMapTexture->GetHeight());
181   Если (WarpMapTextureSize.GetMin() < 2)
184     Возвращает false
187   Объявляет — bool bAllPointsInFrustum = true;
189   Объявляет — const int32 PointsAmount = WarpMapTextureSize.X * WarpMapTextureSize.Y;
191   Выбор ветви — switch (WarpData.FrustumType)
193     Ветка EDisplayClusterWarpBlendFrustumType::AABB
195       Возвращает ImplCalcFrustumProjection_AABB(InGeometryToFrustumMatrix)
197     Ветка EDisplayClusterWarpBlendFrustumType::FULL
199       Цикл — for (int32 PointIndex = 0; PointIndex < PointsAmount; ++PointIndex)
201         Объявляет — const FVector4 Pts(SourcePts[PointIndex]);
202         Если (!GetProjectionClip(Pts, InGeometryToFrustumMatrix, WarpData.GeometryWarpProjection))
204           Записывает в bAllPointsInFrustum значение false
207       Возвращает bAllPointsInFrustum
209     Ветка EDisplayClusterWarpBlendFrustumType::LOD
211       Объявляет — const TArray<int32>& IndexLOD = GeometryContext.GeometryProxy.GeometryCache.IndexLOD;
212       Если (IndexLOD.Num() == 0)
214         Вызывает check(WarpMapLODRatio > 0)
216         Вызывает GeometryContext.GeometryProxy.UpdateFrustumGeometryLOD(FIntPoint(WarpMapLODRatio))
220       Перебор — for (const int32& PtsIndex : IndexLOD)
222         Если (PtsIndex >= 0 && PtsIndex < PointsAmount)
224           Объявляет — const FVector4 Pts(SourcePts[PtsIndex]);
225           Если (!GetProjectionClip(Pts, InGeometryToFrustumMatrix, WarpData.GeometryWarpProjection))
227             Записывает в bAllPointsInFrustum значение false
231       Возвращает bAllPointsInFrustum
234     Ветка default
235       Выходит из ближайшего цикла или switch — break;
239 Возвращает false
```

<a id="sym-811911"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 242 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpMesh(const FMatrix & InGeometryToFrustumMatrix)
```

AST · строки 242–273

```
244 Если (!GeometryContext.GeometryProxy.WarpMeshComponent.IsValid())
246   Возвращает false
249 Если (WarpData.FrustumType == EDisplayClusterWarpBlendFrustumType::AABB)
252   Возвращает ImplCalcFrustumProjection_AABB(InGeometryToFrustumMatrix)
255 Объявляет — bool bAllPointsInFrustum = true;
257 Объявляет — const FStaticMeshLODResources* StaticMeshLODResources = GeometryContext.GeometryProxy.GetStaticMeshComponentLODResources();
258 Если (StaticMeshLODResources == nullptr)
260   Возвращает false
263 Объявляет — const FPositionVertexBuffer& VertexPosition = StaticMeshLODResources->VertexBuffers.PositionVertexBuffer;
264 Цикл — for (uint32 i = 0; i < VertexPosition.GetNumVertices(); i++)
266   Если (!GetProjectionClip(FVector4(FVector(VertexPosition.VertexPosition(i)), 1.f), InGeometryToFrustumMatrix, WarpData.GeometryWarpProjection))
268     Записывает в bAllPointsInFrustum значение false
272 Возвращает bAllPointsInFrustum
```

<a id="sym-811912"></a>

## FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_FrustumProjection.cpp, строка 275 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::ImplCalcFrustumProjection_WarpProceduralMesh(const FMatrix & InGeometryToFrustumMatrix)
```

AST · строки 275–305

```
277 Если (!GeometryContext.GeometryProxy.WarpMeshComponent.IsValid())
279   Возвращает false
282 Если (WarpData.FrustumType == EDisplayClusterWarpBlendFrustumType::AABB)
285   Возвращает ImplCalcFrustumProjection_AABB(InGeometryToFrustumMatrix)
288 Объявляет — bool bAllPointsInFrustum = true;
290 Объявляет — const FProcMeshSection* ProcMeshSection = GeometryContext.GeometryProxy.WarpMeshComponent->GetProceduralMeshComponentSection();
291 Если (ProcMeshSection == nullptr)
293   Возвращает false
296 Перебор — for (const FProcMeshVertex& VertexIt : ProcMeshSection->ProcVertexBuffer)
298   Если (!GetProjectionClip(FVector4(VertexIt.Position, 1), InGeometryToFrustumMatrix, WarpData.GeometryWarpProjection))
300     Записывает в bAllPointsInFrustum значение false
304 Возвращает bAllPointsInFrustum
```

<a id="sym-811913"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustum2D

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum_2D.cpp, строка 14 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustum2D()
```

AST · строки 14–20

```
16 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCWarpBlendMath_Frustum::CalcFrustum2D)
19 Возвращает ImplCalcFrustumProjection() && EndCalcFrustum()
```

<a id="sym-811914"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustum3D

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum_3D.cpp, строка 13 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustum3D()
```

AST · строки 13–22

```
15 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCWarpBlendMath_Frustum::CalcFrustum3D)
21 Возвращает false
```

<a id="sym-811915"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustumA3D

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum_A3D.cpp, строка 15 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustumA3D()
```

AST · строки 15–86

```
17 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCWarpBlendMath_Frustum::CalcFrustumA3D)
19 Если (!GeometryContext.GeometryProxy.bIsGeometryValid)
22   Возвращает false
26 Если (ShouldUseCustomViewDirection())
28   Возвращает ImplCalcFrustumProjection() && EndCalcFrustum()
31 Если (WarpData.bFindBestProjectionType == false)
33   Вызывает ImplCalcFrustumProjection()
35 Иначе
39   Объявляет — EDisplayClusterWarpBlendProjectionType BaseProjectionType = WarpData.ProjectionType;
40   Объявляет — EDisplayClusterWarpBlendFrustumType BaseFrustumType = WarpData.FrustumType;
43   Если (WarpData.FrustumType == EDisplayClusterWarpBlendFrustumType::FULL && GeometryContext.GeometryProxy.FrustumGeometryType == EDisplayClusterWarpFrustumGeometryType::WarpMap)
45     Цикл с условием — while (true)
47       Записывает в WarpData.FrustumType значение EDisplayClusterWarpBlendFrustumType::LOD
50       Если (ImplCalcFrustumProjection())
52         Выходит из ближайшего цикла или switch — break;
55       Если (!ImplUpdateProjectionType())
57         Выходит из ближайшего цикла или switch — break;
63   Записывает в WarpData.FrustumType значение BaseFrustumType
66   Если (BaseProjectionType == WarpData.ProjectionType)
69     Цикл с условием — while (true)
72       Если (ImplCalcFrustumProjection())
74         Выходит из ближайшего цикла или switch — break;
77       Если (!ImplUpdateProjectionType())
79         Выходит из ближайшего цикла или switch — break;
85 Возвращает EndCalcFrustum()
```

<a id="sym-811916"></a>

## FDisplayClusterWarpBlendMath_Frustum::CalcFrustumSL

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_Frustum_SL.cpp, строка 12 · function

```
bool FDisplayClusterWarpBlendMath_Frustum::CalcFrustumSL()
```

AST · строки 12–21

```
14 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DCWarpBlendMath_Frustum::CalcFrustumSL)
20 Возвращает false
```

<a id="sym-811917"></a>

## FDisplayClusterWarpBlendMath_WarpMap::FDisplayClusterWarpBlendMath_WarpMap

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 15 · function

```
FDisplayClusterWarpBlendMath_WarpMap::FDisplayClusterWarpBlendMath_WarpMap(const TSharedRef<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> & InWarpMapTexture)
```

AST · строки 15–17

```
16 Инициализирует — : WarpMapTexture(InWarpMapTexture)
17 Пустое тело функции.
```

<a id="sym-811918"></a>

## FDisplayClusterWarpBlendMath_WarpMap::CanBeUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 20 · function

```
bool FDisplayClusterWarpBlendMath_WarpMap::CanBeUsed() const
```

AST · строки 20–25

```
22 Возвращает GetWidth() >= 2 && GetHeight() >= 2 && GetData()
```

<a id="sym-811919"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetAABBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 29 · function

```
FBox FDisplayClusterWarpBlendMath_WarpMap::GetAABBox() const
```

AST · строки 29–47

```
32 Если (!CanBeUsed())
34   Возвращает FDisplayClusterWarpAABB()
37 Объявляет — FDisplayClusterWarpAABB WarpAABB;
38 Цикл — for (int32 Y = 0; Y < GetHeight(); ++Y)
40   Цикл — for (int32 X = 0; X < GetWidth(); ++X)
42     Вызывает WarpAABB.UpdateAABB(GetPoint(X, Y))
46 Возвращает WarpAABB
```

<a id="sym-811920"></a>

## FDisplayClusterWarpBlendMath_WarpMap::BuildIndexLOD

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 50 · function

```
bool FDisplayClusterWarpBlendMath_WarpMap::BuildIndexLOD(const FIntPoint & InSizeLOD,TArray<int32> & OutIndexLOD)
```

AST · строки 50–92

```
52 Вызывает OutIndexLOD.Reset()
55 Если (!CanBeUsed())
57   Возвращает false
61 Объявляет — const int32 DivX = FMath::Clamp(InSizeLOD.X, 2, GetWidth());
62 Объявляет — const int32 DivY = FMath::Clamp(InSizeLOD.Y, 2, GetHeight());
64 Вызывает OutIndexLOD.Reserve(DivX * DivY)
67 Цикл — for (int32 low_y = 0; low_y < DivY; low_y++)
69   Объявляет — int32 y = (GetHeight() - 1) * (float(low_y) / (DivY - 1));
71   Цикл — for (int32 low_x = 0; low_x < DivX; low_x++)
73     Объявляет — int32 x = (GetWidth() - 1) * (float(low_x) / (DivX - 1));
75     Если (IsValidPoint(x, y))
78       Вызывает OutIndexLOD.Add(GetPointIndex(x, y))
80     Иначе
83       Если (FindValidPoint(x, y))
85         Вызывает OutIndexLOD.Add(GetSavedPointIndex())
91 Возвращает true
```

<a id="sym-811921"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetSavedPointIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 95 · function

```
int32 FDisplayClusterWarpBlendMath_WarpMap::GetSavedPointIndex()
```

Возвращает результат GetPointIndex с аргументами ValidPointX, ValidPointY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetPointIndex(ValidPointX, ValidPointY)
```

<a id="sym-811922"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetPointIndex

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 100 · function

```
int32 FDisplayClusterWarpBlendMath_WarpMap::GetPointIndex(int32 InX,int32 InY) const
```

AST · строки 100–103

```
102 Возвращает InX + InY * GetWidth()
```

<a id="sym-811923"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 105 · function

```
const FVector4f & FDisplayClusterWarpBlendMath_WarpMap::GetPoint(int32 InX,int32 InY) const
```

Границы Ctags · строки 105–108

```
107 Возвращает GetData()[GetPointIndex(InX, InY)]
```

<a id="sym-811924"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 110 · function

```
const FVector4f & FDisplayClusterWarpBlendMath_WarpMap::GetPoint(int32 PointIndex) const
```

Границы Ctags · строки 110–113

```
112 Возвращает GetData()[PointIndex]
```

<a id="sym-811925"></a>

## FDisplayClusterWarpBlendMath_WarpMap::IsValidPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 115 · function

```
bool FDisplayClusterWarpBlendMath_WarpMap::IsValidPoint(int32 InX,int32 InY)
```

AST · строки 115–118

```
117 Возвращает GetPoint(InX, InY).W > 0
```

<a id="sym-811926"></a>

## FDisplayClusterWarpBlendMath_WarpMap::FindValidPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 120 · function

```
bool FDisplayClusterWarpBlendMath_WarpMap::FindValidPoint(int32 InX,int32 InY)
```

AST · строки 120–134

```
122 Записывает в X0 значение InX
123 Записывает в Y0 значение InY
125 Цикл — for (int32 Range = 1; Range < GetWidth(); Range++)
127   Если (FindValidPointInRange(Range))
129     Возвращает true
133 Возвращает false
```

<a id="sym-811927"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetSurfaceViewNormal

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 137 · function

```
FVector FDisplayClusterWarpBlendMath_WarpMap::GetSurfaceViewNormal()
```

AST · строки 137–184

```
140 Если (!CanBeUsed())
142   Возвращает FVector::ZeroVector
145 Объявляет — int32 Ncount = 0;
146 Объявляет — double Nxyz[3] = { 0,0,0 };
148 Цикл — for (int32 ItY = 0; ItY < (GetHeight() - 2); ++ItY)
150   Цикл — for (int32 ItX = 0; ItX < (GetWidth() - 2); ++ItX)
152     Объявляет — const FVector4f& Pts0 = GetPoint(ItX, ItY);
153     Объявляет — const FVector4f& Pts1 = GetPoint(ItX + 1, ItY);
154     Объявляет — const FVector4f& Pts2 = GetPoint(ItX, ItY + 1);
156     Если (Pts0.W > 0 && Pts1.W > 0 && Pts2.W > 0)
158       Объявляет — const FVector N1 = FVector4(Pts1 - Pts0);
159       Объявляет — const FVector N2 = FVector4(Pts2 - Pts0);
160       Объявляет — const FVector N = FVector::CrossProduct(N2, N1).GetSafeNormal();
162       Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; AxisIndex++)
164         Обновляет Nxyz[AxisIndex] операцией += с N[AxisIndex]
167       Операция — Ncount++
172 Если (!Ncount)
174   Возвращает FVector::ZeroVector
177 Объявляет — double Scale = double(1) / Ncount;
178 Цикл — for (int32 AxisIndex = 0; AxisIndex < 3; AxisIndex++)
180   Обновляет Nxyz[AxisIndex] операцией *= с Scale
183 Возвращает FVector(Nxyz[0], Nxyz[1], Nxyz[2]).GetSafeNormal()
```

<a id="sym-811928"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetSurfaceViewPlane

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 186 · function

```
FVector FDisplayClusterWarpBlendMath_WarpMap::GetSurfaceViewPlane()
```

AST · строки 186–201

```
189 Если (!CanBeUsed())
191   Возвращает FVector::ZeroVector
194 Объявляет — const FVector4f& Pts0 = GetValidPoint(0, 0);
195 Объявляет — const FVector4f& Pts1 = GetValidPoint(GetWidth() - 1, 0);
196 Объявляет — const FVector4f& Pts2 = GetValidPoint(0, GetHeight() - 1);
198 Объявляет — const FVector N1 = FVector4(Pts1 - Pts0);
199 Объявляет — const FVector N2 = FVector4(Pts2 - Pts0);
200 Возвращает FVector::CrossProduct(N2, N1).GetSafeNormal()
```

<a id="sym-811929"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetValidPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 204 · function

```
const FVector4f & FDisplayClusterWarpBlendMath_WarpMap::GetValidPoint(int32 InX,int32 InY)
```

Границы Ctags · строки 204–215

```
206 Если (!IsValidPoint(InX, InY))
208   Если (FindValidPoint(InX, InY))
210     Возвращает GetPoint(GetSavedPointIndex())
214 Возвращает GetPoint(InX, InY)
```

<a id="sym-811930"></a>

## FDisplayClusterWarpBlendMath_WarpMap::FindValidPointInRange

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 217 · function

```
bool FDisplayClusterWarpBlendMath_WarpMap::FindValidPointInRange(int32 Range)
```

AST · строки 217–235

```
219 Цикл — for (int32 RangeIt = -Range; RangeIt <= Range; RangeIt++)
222   Если (IsValid(X0 + RangeIt, Y0 - Range) || IsValid(X0 + RangeIt, Y0 + Range))
224     Возвращает true
228   Если (IsValid(X0 - Range, Y0 + RangeIt) || IsValid(X0 + Range, Y0 + RangeIt))
230     Возвращает true
234 Возвращает false
```

<a id="sym-811931"></a>

## FDisplayClusterWarpBlendMath_WarpMap::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 237 · function

```
bool FDisplayClusterWarpBlendMath_WarpMap::IsValid(int32 newX,int32 newY)
```

AST · строки 237–255

```
239 Если (newX < 0 || newY < 0 || newX >= GetWidth() || newY >= GetHeight())
242   Возвращает false
245 Если (GetData()[GetPointIndex(newX, newY)].W > 0)
248   Записывает в ValidPointX значение newX
249   Записывает в ValidPointY значение newY
251   Возвращает true
254 Возвращает false
```

<a id="sym-811932"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetWidth

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 260 · function

```
const int32 FDisplayClusterWarpBlendMath_WarpMap::GetWidth() const
```

Возвращает результат WarpMapTexture->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает WarpMapTexture->GetWidth()
```

<a id="sym-811933"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetHeight

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 266 · function

```
const int32 FDisplayClusterWarpBlendMath_WarpMap::GetHeight() const
```

Возвращает результат WarpMapTexture->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает WarpMapTexture->GetHeight()
```

<a id="sym-811934"></a>

## FDisplayClusterWarpBlendMath_WarpMap::GetData

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMap.h, строка 272 · function

```
const FVector4f * FDisplayClusterWarpBlendMath_WarpMap::GetData() const
```

AST · строки 272–275

```
274 Возвращает (FVector4f*)WarpMapTexture->GetData()
```

<a id="sym-811935"></a>

## FDisplayClusterWarpBlendMath_WarpMesh::FDisplayClusterWarpBlendMath_WarpMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMesh.h, строка 15 · function

```
FDisplayClusterWarpBlendMath_WarpMesh::FDisplayClusterWarpBlendMath_WarpMesh(const FStaticMeshLODResources & InMeshLODResources)
```

AST · строки 15–17

```
16 Инициализирует — : MeshLODResources(InMeshLODResources)
17 Пустое тело функции.
```

<a id="sym-811936"></a>

## FDisplayClusterWarpBlendMath_WarpMesh::CalcAABBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMesh.h, строка 20 · function

```
FBox FDisplayClusterWarpBlendMath_WarpMesh::CalcAABBox()
```

AST · строки 20–30

```
22 Объявляет — FDisplayClusterWarpAABB WarpAABB;
23 Объявляет — const FPositionVertexBuffer& PositionBuffer = MeshLODResources.VertexBuffers.PositionVertexBuffer;
24 Цикл — for (uint32 VertIdx = 0; VertIdx < PositionBuffer.GetNumVertices(); ++VertIdx)
26   Вызывает WarpAABB.UpdateAABB((FVector)PositionBuffer.VertexPosition(VertIdx))
29 Возвращает WarpAABB
```

<a id="sym-811937"></a>

## FDisplayClusterWarpBlendMath_WarpMesh::CalcSurfaceVectors

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpMesh.h, строка 32 · function

```
void FDisplayClusterWarpBlendMath_WarpMesh::CalcSurfaceVectors(FVector & OutSurfaceViewNormal,FVector & OutSurfaceViewPlane)
```

AST · строки 32–70

```
35 Объявляет — const int32 IdxNum = MeshLODResources.IndexBuffer.GetNumIndices();
36 Объявляет — const int32 TriNum = IdxNum / 3;
38 Если (TriNum <= 0)
40   Завершает вызов без значения
43 Объявляет — FVector SurfaceNormalViewSum = FVector::ZeroVector;
44 Объявляет — const FPositionVertexBuffer& PositionBuffer = MeshLODResources.VertexBuffers.PositionVertexBuffer;
46 Цикл — for (int32 TriIdx = 0; TriIdx < TriNum; ++TriIdx)
48   Объявляет — const int32 Index0 = MeshLODResources.IndexBuffer.GetIndex(TriIdx * 3 + 0);
49   Объявляет — const int32 Index1 = MeshLODResources.IndexBuffer.GetIndex(TriIdx * 3 + 1);
50   Объявляет — const int32 Index2 = MeshLODResources.IndexBuffer.GetIndex(TriIdx * 3 + 2);
52   Объявляет — const FVector& Pts1 = (FVector)PositionBuffer.VertexPosition(Index0);
53   Объявляет — const FVector& Pts0 = (FVector)PositionBuffer.VertexPosition(Index1);
54   Объявляет — const FVector& Pts2 = (FVector)PositionBuffer.VertexPosition(Index2);
56   Объявляет — const FVector N1 = Pts1 - Pts0;
57   Объявляет — const FVector N2 = Pts2 - Pts0;
59   Объявляет — const FVector Normal = FVector::CrossProduct(N2, N1);
60   Объявляет — const double Magnitude = Normal.Length();
62   Обновляет SurfaceNormalViewSum операцией += с (Normal * Magnitude)
65 Записывает в OutSurfaceViewNormal значение SurfaceNormalViewSum.GetSafeNormal()
69 Записывает в OutSurfaceViewPlane значение OutSurfaceViewNormal
```

<a id="sym-811938"></a>

## FDisplayClusterWarpBlendMath_WarpProceduralMesh::FDisplayClusterWarpBlendMath_WarpProceduralMesh

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpProceduralMesh.h, строка 15 · function

```
FDisplayClusterWarpBlendMath_WarpProceduralMesh::FDisplayClusterWarpBlendMath_WarpProceduralMesh(const FProcMeshSection & InProcMeshSection)
```

AST · строки 15–17

```
16 Инициализирует — : ProcMeshSection(InProcMeshSection)
17 Пустое тело функции.
```

<a id="sym-811939"></a>

## FDisplayClusterWarpBlendMath_WarpProceduralMesh::CalcAABBox

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpProceduralMesh.h, строка 20 · function

```
FBox FDisplayClusterWarpBlendMath_WarpProceduralMesh::CalcAABBox()
```

AST · строки 20–29

```
22 Объявляет — FDisplayClusterWarpAABB WarpAABB;
23 Перебор — for (const FProcMeshVertex& VertexIt : ProcMeshSection.ProcVertexBuffer)
25   Вызывает WarpAABB.UpdateAABB(VertexIt.Position)
28 Возвращает WarpAABB
```

<a id="sym-811940"></a>

## FDisplayClusterWarpBlendMath_WarpProceduralMesh::CalcSurfaceVectors

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Private/WarpBlend/Math/DisplayClusterWarpBlendMath_WarpProceduralMesh.h, строка 31 · function

```
void FDisplayClusterWarpBlendMath_WarpProceduralMesh::CalcSurfaceVectors(FVector & OutSurfaceViewNormal,FVector & OutSurfaceViewPlane)
```

AST · строки 31–70

```
34 Объявляет — const int32 IdxNum = ProcMeshSection.ProcIndexBuffer.Num();
35 Объявляет — const int32 TriNum = IdxNum / 3;
37 Если (TriNum <= 0)
39   Завершает вызов без значения
43 Объявляет — bool bAverageNormalValid = false;
44 Объявляет — FVector AverageNormal = FVector::ZeroVector;
46 Цикл — for (int32 TriIdx = 0; TriIdx < TriNum; ++TriIdx)
48   Объявляет — const uint32& Index0 = ProcMeshSection.ProcIndexBuffer[TriIdx * 3 + 0];
49   Объявляет — const uint32& Index1 = ProcMeshSection.ProcIndexBuffer[TriIdx * 3 + 1];
50   Объявляет — const uint32& Index2 = ProcMeshSection.ProcIndexBuffer[TriIdx * 3 + 2];
52   Объявляет — const FVector& Pts0 = ProcMeshSection.ProcVertexBuffer[Index0].Position;
53   Объявляет — const FVector& Pts1 = ProcMeshSection.ProcVertexBuffer[Index1].Position;
54   Объявляет — const FVector& Pts2 = ProcMeshSection.ProcVertexBuffer[Index2].Position;
56   Объявляет — const FVector N1 = Pts0 - Pts1;
57   Объявляет — const FVector N2 = Pts2 - Pts1;
59   Объявляет — const FVector N = FVector::CrossProduct(N2, N1).GetSafeNormal();
61   Записывает в AverageNormal значение bAverageNormalValid ? (N + AverageNormal).GetSafeNormal() : N
63   Записывает в bAverageNormalValid значение true
66 Записывает в OutSurfaceViewNormal значение AverageNormal
69 Записывает в OutSurfaceViewPlane значение OutSurfaceViewNormal
```

<a id="sym-811941"></a>

## FDisplayClusterWarpGeometryOBJ::PostAddFace

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Blueprints/DisplayClusterWarpGeometry.h, строка 39 · prototype

```
void FDisplayClusterWarpGeometryOBJ::PostAddFace(int32 f0,int32 f1,int32 f2)
```

[Разбор связанной реализации](symbols-0812.md#sym-811610)

<a id="sym-811942"></a>

## UDisplayClusterInFrustumFitCameraComponent::UDisplayClusterInFrustumFitCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 25 · prototype

```
UDisplayClusterInFrustumFitCameraComponent::UDisplayClusterInFrustumFitCameraComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0812.md#sym-811612)

<a id="sym-811943"></a>

## UDisplayClusterInFrustumFitCameraComponent::OnRegister

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 28 · prototype

```
void UDisplayClusterInFrustumFitCameraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0812.md#sym-811623)

Комментарий исходника

```
~Begin UActorComponent
```

<a id="sym-811944"></a>

## UDisplayClusterInFrustumFitCameraComponent::TickComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 29 · prototype

```
void UDisplayClusterInFrustumFitCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0812.md#sym-811620)

<a id="sym-811945"></a>

## UDisplayClusterInFrustumFitCameraComponent::CanEditChange

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 34 · prototype

```
bool UDisplayClusterInFrustumFitCameraComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811624)

<a id="sym-811946"></a>

## UDisplayClusterInFrustumFitCameraComponent::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 35 · prototype

```
void UDisplayClusterInFrustumFitCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0812.md#sym-811625)

<a id="sym-811947"></a>

## UDisplayClusterInFrustumFitCameraComponent::ShouldUseEntireClusterViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 41 · prototype

```
bool UDisplayClusterInFrustumFitCameraComponent::ShouldUseEntireClusterViewports(IDisplayClusterViewportManager * InViewportManager) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811621)

Комментарий исходника

```
~Begin UDisplayClusterCameraComponent
virtual void GetDesiredView(IDisplayClusterViewportConfiguration& InViewportConfiguration, FMinimalViewInfo& InOutViewInfo, float* OutCustomNearClippingPlane = nullptr) override;
```

<a id="sym-811948"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 42 · prototype

```
IDisplayClusterWarpPolicy * UDisplayClusterInFrustumFitCameraComponent::GetWarpPolicy(IDisplayClusterViewportManager * InViewportManager)
```

[Разбор связанной реализации](symbols-0812.md#sym-811622)

<a id="sym-811949"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetDisplayDeviceMaterial

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 44 · prototype

```
TObjectPtr<UMaterial> UDisplayClusterInFrustumFitCameraComponent::GetDisplayDeviceMaterial(const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811613)

<a id="sym-811950"></a>

## UDisplayClusterInFrustumFitCameraComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 45 · prototype

```
void UDisplayClusterInFrustumFitCameraComponent::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811614)

<a id="sym-811951"></a>

## UDisplayClusterInFrustumFitCameraComponent::IsViewPointOverrideCameraPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 47 · prototype

```
bool UDisplayClusterInFrustumFitCameraComponent::IsViewPointOverrideCameraPosition() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811618)

<a id="sym-811952"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetEyePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 48 · prototype

```
void UDisplayClusterInFrustumFitCameraComponent::GetEyePosition(const IDisplayClusterViewportConfiguration & InViewportConfiguration,FVector & OutViewLocation,FRotator & OutViewRotation)
```

[Разбор связанной реализации](symbols-0812.md#sym-811619)

<a id="sym-811953"></a>

## UDisplayClusterInFrustumFitCameraComponent::IsICVFXCameraBeingUsed

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 51 · prototype

```
bool UDisplayClusterInFrustumFitCameraComponent::IsICVFXCameraBeingUsed() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811617)

<a id="sym-811954"></a>

## UDisplayClusterInFrustumFitCameraComponent::GetConfigurationInFrustumFitCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 56 · prototype

```
const UDisplayClusterInFrustumFitCameraComponent & UDisplayClusterInFrustumFitCameraComponent::GetConfigurationInFrustumFitCameraComponent(IDisplayClusterViewportConfiguration & InViewportConfiguration) const
```

[Разбор связанной реализации](symbols-0812.md#sym-811615)

Комментарий исходника

```
Return component that used for configuration.
```

<a id="sym-811955"></a>

## UDisplayClusterInFrustumFitCameraComponent::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Components/DisplayClusterInFrustumFitCameraComponent.h, строка 60 · prototype

```
bool UDisplayClusterInFrustumFitCameraComponent::IsEnabled() const
```

[Разбор связанной реализации](symbols-0812.md#sym-811616)

Комментарий исходника

```
true, if camera projection is used.
```

<a id="sym-811956"></a>

## FDisplayClusterWarpAABB::FDisplayClusterWarpAABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 13 · function

```
FDisplayClusterWarpAABB::FDisplayClusterWarpAABB()
```

AST · строки 13–15

```
14 Инициализирует — : FBox(FVector(FLT_MAX, FLT_MAX, FLT_MAX), FVector(-FLT_MAX, -FLT_MAX, -FLT_MAX))
15 Пустое тело функции.
```

<a id="sym-811957"></a>

## FDisplayClusterWarpAABB::UpdateAABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 19 · function

```
void FDisplayClusterWarpAABB::UpdateAABB(const FArg X,const FArg Y,const FArg Z)
```

AST · строки 19–28

```
21 Записывает в Min.X значение FMath::Min(Min.X, X)
22 Записывает в Min.Y значение FMath::Min(Min.Y, Y)
23 Записывает в Min.Z значение FMath::Min(Min.Z, Z)
25 Записывает в Max.X значение FMath::Max(Max.X, X)
26 Записывает в Max.Y значение FMath::Max(Max.Y, Y)
27 Записывает в Max.Z значение FMath::Max(Max.Z, Z)
```

<a id="sym-811958"></a>

## FDisplayClusterWarpAABB::UpdateAABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 31 · function

```
void FDisplayClusterWarpAABB::UpdateAABB(const FVector4f & InPts)
```

AST · строки 31–37

```
33 Если (InPts.W > 0)
35   Вызывает UpdateAABB(InPts.X, InPts.Y, InPts.Z)
```

<a id="sym-811959"></a>

## FDisplayClusterWarpAABB::UpdateAABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 40 · function

```
void FDisplayClusterWarpAABB::UpdateAABB(const FVector & InPts)
```

Передаёт управление UpdateAABB с аргументами InPts.X, InPts.Y, InPts.Z. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает UpdateAABB(InPts.X, InPts.Y, InPts.Z)
```

<a id="sym-811960"></a>

## FDisplayClusterWarpAABB::UpdateAABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 46 · function

```
void FDisplayClusterWarpAABB::UpdateAABB(const TArray<FVector> & InPoints)
```

AST · строки 46–52

```
48 Перебор — for (const FVector& Pts : InPoints)
50   Вызывает UpdateAABB(Pts)
```

<a id="sym-811961"></a>

## FDisplayClusterWarpAABB::UpdateAABB

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 55 · function

```
void FDisplayClusterWarpAABB::UpdateAABB(const FDisplayClusterWarpAABB & InAABB)
```

AST с фрагментами · строки 55–58

```
57 Фрагмент с неоднозначным синтаксисом — operator+=(InAABB)
57 Операция — ;
```

<a id="sym-811962"></a>

## FDisplayClusterWarpAABB::GetAABBPts

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpAABB.h, строка 63 · function

```
FVector FDisplayClusterWarpAABB::GetAABBPts(const uint32 InPtsIndex) const
```

AST · строки 63–96

```
65 Выбор ветви — switch (InPtsIndex)
67   Ветка 0
68     Возвращает FVector(Max.X, Max.Y, Max.Z)
70   Ветка 1
71     Возвращает FVector(Max.X, Max.Y, Min.Z)
73   Ветка 2
74     Возвращает FVector(Min.X, Max.Y, Min.Z)
76   Ветка 3
77     Возвращает FVector(Min.X, Max.Y, Max.Z)
79   Ветка 4
80     Возвращает FVector(Max.X, Min.Y, Max.Z)
82   Ветка 5
83     Возвращает FVector(Max.X, Min.Y, Min.Z)
85   Ветка 6
86     Возвращает FVector(Min.X, Min.Y, Min.Z)
88   Ветка 7
89     Возвращает FVector(Min.X, Min.Y, Max.Z)
91   Ветка default
92     Выходит из ближайшего цикла или switch — break;
95 Возвращает GetCenter()
```

<a id="sym-811963"></a>

## FDisplayClusterWarpProjection::ResetProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 12 · function

```
void FDisplayClusterWarpProjection::ResetProjectionAngles()
```

AST · строки 12–18

```
14 Записывает в Left значение DBL_MAX
15 Записывает в Right значение -DBL_MAX
16 Записывает в Top значение -DBL_MAX
17 Записывает в Bottom значение DBL_MAX
```

<a id="sym-811964"></a>

## FDisplayClusterWarpProjection::IsValidProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 20 · function

```
bool FDisplayClusterWarpProjection::IsValidProjection() const
```

AST · строки 20–23

```
22 Возвращает Left < Right && Bottom < Top
```

<a id="sym-811965"></a>

## FDisplayClusterWarpProjection::ExpandProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 25 · function

```
void FDisplayClusterWarpProjection::ExpandProjectionAngles(const FDisplayClusterWarpProjection & In)
```

AST · строки 25–34

```
27 Записывает в Left значение FMath::Min(Left, In.Left)
28 Записывает в Right значение FMath::Max(Right, In.Right)
29 Записывает в Top значение FMath::Max(Top, In.Top)
30 Записывает в Bottom значение FMath::Min(Bottom, In.Bottom)
32 Записывает в ZNear значение In.ZNear
33 Записывает в ZFar значение In.ZFar
```

<a id="sym-811966"></a>

## FDisplayClusterWarpProjection::RotateProjectionAngles90Degree

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 36 · function

```
void FDisplayClusterWarpProjection::RotateProjectionAngles90Degree()
```

AST · строки 36–47

```
38 Объявляет — double InLeft = Left;
39 Объявляет — double InRight = Right;
40 Объявляет — double InTop = Top;
41 Объявляет — double InBottom = Bottom;
43 Записывает в Left значение InBottom
44 Записывает в Right значение InTop
45 Записывает в Top значение -InLeft
46 Записывает в Bottom значение -InRight
```

<a id="sym-811967"></a>

## FDisplayClusterWarpProjection::ConvertDegreesToProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 49 · function

```
double FDisplayClusterWarpProjection::ConvertDegreesToProjection(double InAngle) const
```

AST · строки 49–54

```
51 Объявляет — const double ProjectedAngle = ZNear * FMath::Tan(FMath::DegreesToRadians(FMath::Abs(InAngle)));
53 Возвращает (InAngle < 0) ? -ProjectedAngle : ProjectedAngle
```

<a id="sym-811968"></a>

## FDisplayClusterWarpProjection::ConvertProjectionToDegrees

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 56 · function

```
double FDisplayClusterWarpProjection::ConvertProjectionToDegrees(double InProjectedAngle) const
```

AST · строки 56–61

```
58 Объявляет — const double Angle = FMath::RadiansToDegrees(FMath::Atan(FMath::Abs(InProjectedAngle) / ZNear));
60 Возвращает (InProjectedAngle < 0) ? -Angle : Angle
```

<a id="sym-811969"></a>

## FDisplayClusterWarpProjection::ConvertProjectionAngles

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 63 · function

```
void FDisplayClusterWarpProjection::ConvertProjectionAngles(const EDisplayClusterWarpAngleUnit InUnitType)
```

AST · строки 63–91

```
65 Если (InUnitType != DataType)
67   Если (DataType == EDisplayClusterWarpAngleUnit::Degrees && InUnitType == EDisplayClusterWarpAngleUnit::Default)
69     Записывает в Left значение ConvertDegreesToProjection(Left)
70     Записывает в Right значение ConvertDegreesToProjection(Right)
71     Записывает в Bottom значение ConvertDegreesToProjection(Bottom)
72     Записывает в Top значение ConvertDegreesToProjection(Top)
74     Записывает в DataType значение InUnitType
76     Завершает вызов без значения
79   Если (DataType == EDisplayClusterWarpAngleUnit::Default && InUnitType == EDisplayClusterWarpAngleUnit::Degrees)
81     Записывает в Left значение ConvertProjectionToDegrees(Left)
82     Записывает в Right значение ConvertProjectionToDegrees(Right)
83     Записывает в Bottom значение ConvertProjectionToDegrees(Bottom)
84     Записывает в Top значение ConvertProjectionToDegrees(Top)
86     Записывает в DataType значение InUnitType
88     Завершает вызов без значения
```

<a id="sym-811970"></a>

## FDisplayClusterWarpViewPoint::GetEyeLocation

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 122 · function

```
FVector FDisplayClusterWarpViewPoint::GetEyeLocation() const
```

AST · строки 122–125

```
124 Возвращает Location + EyeOffset
```

<a id="sym-811971"></a>

## FDisplayClusterWarpViewPoint::IsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 127 · function

```
bool FDisplayClusterWarpViewPoint::IsEqual(const FDisplayClusterWarpViewPoint & InWarpViewPoint,float Precision) const
```

AST · строки 127–130

```
129 Возвращает (GetEyeLocation() - InWarpViewPoint.GetEyeLocation()).Size() < Precision
```

<a id="sym-811972"></a>

## FDisplayClusterWarpMPCDIAttributes::FBuffer::FBuffer

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 171 · function

```
FDisplayClusterWarpMPCDIAttributes::FBuffer::FBuffer()
```

AST · строки 171–173

```
172 Инициализирует — : Resolution(1024, 1024)
173 Пустое тело функции.
```

<a id="sym-811973"></a>

## FDisplayClusterWarpMPCDIAttributes::FRegion::FRegion

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 182 · function

```
FDisplayClusterWarpMPCDIAttributes::FRegion::FRegion()
```

AST · строки 182–186

```
183 Инициализирует — : Resolution(1024, 1024) , Pos(0.0, 0.0) , Size(1.0, 1.0)
186 Пустое тело функции.
```

<a id="sym-811974"></a>

## FDisplayClusterWarpMPCDIAttributes::FFrustum::FFrustum

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 197 · function

```
FDisplayClusterWarpMPCDIAttributes::FFrustum::FFrustum()
```

AST · строки 197–200

```
198 Инициализирует — : Rotator(FRotator::ZeroRotator) , Angles(FVector4::Zero())
200 Пустое тело функции.
```

<a id="sym-811975"></a>

## FDisplayClusterWarpMPCDIAttributes::FCoordinateFrame::FCoordinateFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 213 · function

```
FDisplayClusterWarpMPCDIAttributes::FCoordinateFrame::FCoordinateFrame()
```

AST · строки 213–218

```
214 Инициализирует — : Pos(FVector::ZeroVector) , Yaw(FVector::ZeroVector) , Pitch(FVector::ZeroVector) , Roll(FVector::ZeroVector)
218 Пустое тело функции.
```

<a id="sym-811976"></a>

## FDisplayClusterWarpMPCDIAttributes::CalcProfile2DScreen

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpContainers.h, строка 231 · function

```
bool FDisplayClusterWarpMPCDIAttributes::CalcProfile2DScreen(FVector & OutScreenPosition,FVector2D & OutScreenSize) const
```

AST · строки 231–267

```
233 Если (ProfileType != EDisplayClusterWarpProfileType::warp_2D)
235   Возвращает false
239 Объявляет — const FVector2D BufferSize(Buffer.Resolution.X* Profile2DSettings.BufferPixelsToWorldUnits, Buffer.Resolution.Y* Profile2DSettings.BufferPixelsToWorldUnits);
241 Записывает в OutScreenSize значение FVector2D(Region.Size.X * BufferSize.X, Region.Size.Y * BufferSize.Y)
244 Объявляет — const FVector2D RegionPos(Region.Pos.X* BufferSize.X, Region.Pos.Y* BufferSize.Y);
246 Объявляет — float FocalLength = 0.f;
248 Если (Profile2DSettings.DesiredFOV > 0.f && Profile2DSettings.DesiredFOV < 180.f)
258   Объявляет — const float TanHalfFOV = FMath::Tan(FMath::DegreesToRadians(Profile2DSettings.DesiredFOV * 0.5f));
259   Записывает в FocalLength значение (BufferSize.X * 0.5f) / TanHalfFOV
262 Объявляет — const FVector2D RegionCenterPos = RegionPos + (OutScreenSize * 0.5) - (BufferSize * 0.5);
264 Записывает в OutScreenPosition значение FVector(FocalLength, RegionCenterPos.X, RegionCenterPos.Y)
266 Возвращает true
```

<a id="sym-811977"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpEnums.h, строка 140 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterWarpMPCDIAttributesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-811978"></a>

## FDisplayClusterWarpEye::FDisplayClusterWarpEye

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpEye.h, строка 17 · function

```
FDisplayClusterWarpEye::FDisplayClusterWarpEye(const TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const uint32 InContextNum)
```

AST · строки 17–20

```
18 Инициализирует — : ViewportWeakPtr(InViewport) , ContextNum(InContextNum)
20 Пустое тело функции.
```

<a id="sym-811979"></a>

## FDisplayClusterWarpEye::IsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpEye.h, строка 22 · function

```
bool FDisplayClusterWarpEye::IsEqual(const FDisplayClusterWarpEye & InEye,float Precision) const
```

AST · строки 22–30

```
24 Если (FMath::IsNearlyEqual(WorldScale, InEye.WorldScale))
26   Возвращает ViewPoint.IsEqual(InEye.ViewPoint, Precision)
29 Возвращает false
```

<a id="sym-811980"></a>

## FDisplayClusterWarpEye::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/Containers/DisplayClusterWarpEye.h, строка 32 · function

```
IDisplayClusterViewport * FDisplayClusterWarpEye::GetViewport() const
```

AST · строки 32–35

```
34 Возвращает ViewportWeakPtr.IsValid() ? ViewportWeakPtr.Pin().Get() : nullptr
```

<a id="sym-811981"></a>

## IDisplayClusterWarp::~IDisplayClusterWarp

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 17 · prototype

```
IDisplayClusterWarp::~IDisplayClusterWarp()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811982"></a>

## IDisplayClusterWarp::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 26 · function

```
IDisplayClusterWarp & IDisplayClusterWarp::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IDisplayClusterWarp>(IDisplayClusterWarp::ModuleName)
```

<a id="sym-811983"></a>

## IDisplayClusterWarp::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 36 · function

```
bool IDisplayClusterWarp::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded(IDisplayClusterWarp::ModuleName)
```

<a id="sym-811984"></a>

## IDisplayClusterWarp::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 45 · prototype

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarp::Create(const FDisplayClusterWarpInitializer_MPCDIFile & InConstructParameters) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811985"></a>

## IDisplayClusterWarp::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 51 · prototype

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarp::Create(const FDisplayClusterWarpInitializer_MPCDIFile_Profile2DScreen & InConstructParameters) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811986"></a>

## IDisplayClusterWarp::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 56 · prototype

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarp::Create(const FDisplayClusterWarpInitializer_PFMFile & InConstructParameters) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811987"></a>

## IDisplayClusterWarp::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 61 · prototype

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarp::Create(const FDisplayClusterWarpInitializer_StaticMesh & InConstructParameters) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811988"></a>

## IDisplayClusterWarp::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 66 · prototype

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarp::Create(const FDisplayClusterWarpInitializer_ProceduralMesh & InConstructParameters) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811989"></a>

## IDisplayClusterWarp::ReadMPCDFileStructure

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarp.h, строка 77 · prototype

```
bool IDisplayClusterWarp::ReadMPCDFileStructure(const FString & InMPCDIFileName,TMap<FString,TMap<FString,FDisplayClusterWarpMPCDIAttributes>> & OutMPCDIFileStructure) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811990"></a>

## IDisplayClusterWarpBlend::~IDisplayClusterWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 17 · prototype

```
IDisplayClusterWarpBlend::~IDisplayClusterWarpBlend()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-811991"></a>

## IDisplayClusterWarpBlend::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 21 · prototype

```
TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarpBlend::ToSharedPtr()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811992"></a>

## IDisplayClusterWarpBlend::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 22 · prototype

```
TSharedPtr<const IDisplayClusterWarpBlend,ESPMode::ThreadSafe> IDisplayClusterWarpBlend::ToSharedPtr() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811993"></a>

## IDisplayClusterWarpBlend::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 29 · prototype

```
bool IDisplayClusterWarpBlend::HandleStartScene(IDisplayClusterViewport * InViewport)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811994"></a>

## IDisplayClusterWarpBlend::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 36 · prototype

```
void IDisplayClusterWarpBlend::HandleEndScene(IDisplayClusterViewport * InViewport)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811995"></a>

## IDisplayClusterWarpBlend::UpdateGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 41 · prototype

```
bool IDisplayClusterWarpBlend::UpdateGeometryContext(const float InWorldScale)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811996"></a>

## IDisplayClusterWarpBlend::GetGeometryContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 44 · prototype

```
const FDisplayClusterWarpGeometryContext & IDisplayClusterWarpBlend::GetGeometryContext() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811997"></a>

## IDisplayClusterWarpBlend::CalcFrustumContext

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 53 · prototype

```
bool IDisplayClusterWarpBlend::CalcFrustumContext(const TSharedPtr<FDisplayClusterWarpEye,ESPMode::ThreadSafe> & InWarpEye)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811998"></a>

## IDisplayClusterWarpBlend::GetTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 58 · prototype

```
class:FRHITexture * IDisplayClusterWarpBlend::GetTexture(EDisplayClusterWarpBlendTextureType InTextureType) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-811999"></a>

## IDisplayClusterWarpBlend::GetTextureInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 63 · prototype

```
TSharedPtr<class IDisplayClusterRender_Texture,ESPMode::ThreadSafe> IDisplayClusterWarpBlend::GetTextureInterface(EDisplayClusterWarpBlendTextureType InTextureType) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-812000"></a>

## IDisplayClusterWarpBlend::GetAlphaMapEmbeddedGamma

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/Public/IDisplayClusterWarpBlend.h, строка 68 · prototype

```
float IDisplayClusterWarpBlend::GetAlphaMapEmbeddedGamma() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

