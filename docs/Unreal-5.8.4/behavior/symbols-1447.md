# Записи 1446001–1447000

[По модулям](README.md) · [Предыдущий том](symbols-1446.md) · [Следующий том](symbols-1448.md)

<a id="sym-1446001"></a>

## UGizmoTransformProxyTransformSource::Construct

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSources.h, строка 203 · function

```
UGizmoTransformProxyTransformSource * UGizmoTransformProxyTransformSource::Construct(UTransformProxy * Proxy,UObject * Outer=(UObject *)GetTransientPackage ())
```

AST · строки 203–210

```
207 Объявляет — UGizmoTransformProxyTransformSource* NewSource = NewObject<UGizmoTransformProxyTransformSource>(Outer);
208 Записывает в NewSource->Proxy значение Proxy
209 Возвращает NewSource
```

<a id="sym-1446002"></a>

## UGizmoScaledAndUnscaledTransformSources::GetTransform

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSources.h, строка 228 · prototype

```
FTransform UGizmoScaledAndUnscaledTransformSources::GetTransform() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444225)

Комментарий исходника

```
Gets the transform from ScaledTransformSource.
```

<a id="sym-1446003"></a>

## UGizmoScaledAndUnscaledTransformSources::SetTransform

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSources.h, строка 231 · prototype

```
void UGizmoScaledAndUnscaledTransformSources::SetTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444226)

Комментарий исходника

```
Calls SetTransform on ScaledTransformSource and passes the unscaled version to UnscaledTransformSource.
```

<a id="sym-1446004"></a>

## UGizmoScaledAndUnscaledTransformSources::Construct

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSources.h, строка 245 · function

```
UGizmoScaledAndUnscaledTransformSources * UGizmoScaledAndUnscaledTransformSources::Construct(IGizmoTransformSource * ScaledSource,USceneComponent * GizmoComponentIn,UObject * Outer=(UObject *)GetTransientPackage ())
```

AST · строки 245–258

```
250 Объявляет — UGizmoScaledAndUnscaledTransformSources* NewSource = NewObject<UGizmoScaledAndUnscaledTransformSources>(Outer);
251 Записывает в NewSource->ScaledTransformSource значение Cast<UObject>(ScaledSource)
253 Объявляет — UGizmoComponentWorldTransformSource* WrappedGizmo = UGizmoComponentWorldTransformSource::Construct(GizmoComponentIn, Outer);
254 Записывает в WrappedGizmo->bModifyComponentOnTransform значение false
256 Записывает в NewSource->UnscaledTransformSource значение WrappedGizmo
257 Возвращает NewSource
```

<a id="sym-1446005"></a>

## UGizmoScaledAndUnscaledTransformSources::Construct

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSources.h, строка 263 · function

```
UGizmoScaledAndUnscaledTransformSources * UGizmoScaledAndUnscaledTransformSources::Construct(IGizmoTransformSource * ScaledSource,IGizmoTransformSource * UnscaledSource,UObject * Outer=(UObject *)GetTransientPackage ())
```

AST · строки 263–272

```
268 Объявляет — UGizmoScaledAndUnscaledTransformSources* NewSource = NewObject<UGizmoScaledAndUnscaledTransformSources>(Outer);
269 Записывает в NewSource->ScaledTransformSource значение Cast<UObject>(ScaledSource)
270 Записывает в NewSource->UnscaledTransformSource значение Cast<UObject>(UnscaledSource)
271 Возвращает NewSource
```

<a id="sym-1446006"></a>

## UE::GizmoUtil::FTransformSubGizmoCommonParams::GetClampedAxisIndex

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSubGizmoUtil.h, строка 71 · function

```
int UE::GizmoUtil::FTransformSubGizmoCommonParams::GetClampedAxisIndex() const
```

AST · строки 71–76

```
73 Возвращает (Axis == EAxis::Y) ? 1 : (Axis == EAxis::Z) ? 2 : 0
```

<a id="sym-1446007"></a>

## UE::GizmoUtil::GetRotatedBasisTransform

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSubGizmoUtil.h, строка 114 · prototype

```
FTransform UE::GizmoUtil::GetRotatedBasisTransform(const FTransform & TransformIn,EAxis::Type AxisToBeX)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444227)

Комментарий исходника

```
Rotates a transform such that its basis still lies along the cardinal axes but rotated in such a 
 way that the given axis is in the X direction. For example, if you have a transform that makes a
 component work well as an X axis in a TRS gizmo, using this function with AxisToBeX set to Y will
 rotate the transform to work well as the Y axis, because the basis will have been rotated to be
 YZX.
```

<a id="sym-1446008"></a>

## UE::GizmoUtil::InitializeSubGizmoElementsWithMesh

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/TransformSubGizmoUtil.h, строка 155 · prototype

```
void UE::GizmoUtil::InitializeSubGizmoElementsWithMesh(const FInitMeshSubGizmoParams & Params,TArray<TPair<ETransformGizmoSubElements,UViewAdjustedStaticMeshGizmoComponent * >> * ElementComponentsOut=nullptr)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444228)

Комментарий исходника

```
Given a UCombinedTransformGizmo, swaps selected elements with custom meshes.

@param ComponentsOut Optional output array of newly created gizmo components, as pairs with the
 single element that they were created for.
```

<a id="sym-1446009"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetGizmoViewContext

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 33 · function

```
void UViewAdjustedStaticMeshGizmoComponent::SetGizmoViewContext(UGizmoViewContext * GizmoViewContextIn)
```

Выполняет присваивание GizmoViewContext из GizmoViewContextIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в GizmoViewContext значение GizmoViewContextIn
```

<a id="sym-1446010"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 35 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::SetTransformAdjuster(TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> Adjuster)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444244)

<a id="sym-1446011"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 36 · function

```
TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> UViewAdjustedStaticMeshGizmoComponent::GetTransformAdjuster() const
```

AST · строки 36–36

```
36 Возвращает TransformAdjuster
```

<a id="sym-1446012"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetRenderVisibilityFunction

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 43 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::SetRenderVisibilityFunction(TFunction<bool (const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & ComponentToWorld)> RenderVisibilityFunc)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444245)

Комментарий исходника

```
The render visibility function is an optional function that can hide the component based on view
 information (for instance to hide an arrow gizmo when looking directly down the arrow). It must 
 be callable from both the game and the render threads (for line traces and rendering).
```

<a id="sym-1446013"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetRenderVisibilityFunction

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 46 · function

```
TFunction<bool (const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & ComponentToWorld)> UViewAdjustedStaticMeshGizmoComponent::GetRenderVisibilityFunction() const
```

Границы Ctags · строки 46–46

```
46 Возвращает RenderVisibilityFunc
```

<a id="sym-1446014"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetAllMaterials

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 49 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::SetAllMaterials(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444246)

Комментарий исходника

```
Helper method that just sets the same material in all slots. Does not include hover override material.
```

<a id="sym-1446015"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetHoverOverrideMaterial

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 55 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::SetHoverOverrideMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444247)

Комментарий исходника

```
Sets a material that will override all material slots whenever the component is told that is being
 hovered (via UpdateHoverState).
```

<a id="sym-1446016"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetHoverOverrideMaterial

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 57 · function

```
UMaterialInterface * UViewAdjustedStaticMeshGizmoComponent::GetHoverOverrideMaterial()
```

AST · строки 57–57

```
57 Возвращает HoverOverrideMaterial
```

<a id="sym-1446017"></a>

## UViewAdjustedStaticMeshGizmoComponent::IsBeingHovered

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 58 · function

```
bool UViewAdjustedStaticMeshGizmoComponent::IsBeingHovered()
```

AST · строки 58–58

```
58 Возвращает bHovered
```

<a id="sym-1446018"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetSubstituteInteractionComponent

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 64 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::SetSubstituteInteractionComponent(UPrimitiveComponent * Component,const FTransform & RelativeTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444248)

Комментарий исходника

```
Sets a mesh that is swapped in while the component is being interacted with. This is done by not rendering this 
 component and making the substitute component visible.
```

<a id="sym-1446019"></a>

## UViewAdjustedStaticMeshGizmoComponent::IsHiddenByInteraction

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 66 · function

```
bool UViewAdjustedStaticMeshGizmoComponent::IsHiddenByInteraction()
```

AST · строки 66–66

```
66 Возвращает bInteracted && SubstituteInteractionComponent
```

<a id="sym-1446020"></a>

## UViewAdjustedStaticMeshGizmoComponent::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 69 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::UpdateHoverState(bool bHoveringIn)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444250)

Комментарий исходника

```
IGizmoBaseComponentInterface
```

<a id="sym-1446021"></a>

## UViewAdjustedStaticMeshGizmoComponent::UpdateWorldLocalState

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 70 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::UpdateWorldLocalState(bool bWorldIn)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444251)

<a id="sym-1446022"></a>

## UViewAdjustedStaticMeshGizmoComponent::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 71 · prototype

```
UE_API void UViewAdjustedStaticMeshGizmoComponent::UpdateInteractingState(bool bInteracting)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444249)

<a id="sym-1446023"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 75 · prototype

```
UE_API FMaterialRelevance UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444242)

Комментарий исходника

```
UMeshComponent
```

<a id="sym-1446024"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 76 · prototype

```
UE_API FMaterialRelevance UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444243)

<a id="sym-1446025"></a>

## UViewAdjustedStaticMeshGizmoComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 79 · prototype

```
UE_API bool UViewAdjustedStaticMeshGizmoComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444239)

Комментарий исходника

```
UPrimitiveComponent
```

<a id="sym-1446026"></a>

## UViewAdjustedStaticMeshGizmoComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 82 · prototype

```
UE_API FBoxSphereBounds UViewAdjustedStaticMeshGizmoComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444240)

Комментарий исходника

```
USceneComponent
```

<a id="sym-1446027"></a>

## UViewAdjustedStaticMeshGizmoComponent::IsHLODRelevant

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 85 · function

```
bool UViewAdjustedStaticMeshGizmoComponent::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-1446028"></a>

## UViewAdjustedStaticMeshGizmoComponent::NeedsLoadForServer

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 88 · function

```
bool UViewAdjustedStaticMeshGizmoComponent::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1446029"></a>

## UViewAdjustedStaticMeshGizmoComponent::CreateStaticMeshSceneProxy

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.h, строка 92 · prototype

```
UE_API FPrimitiveSceneProxy * UViewAdjustedStaticMeshGizmoComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444241)

Комментарий исходника

```
UStaticMeshComponent
```

<a id="sym-1446030"></a>

## UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::~IViewBasedTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 25 · prototype

```
UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::~IViewBasedTransformAdjuster()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446031"></a>

## UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 30 · prototype

```
FTransform UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::GetAdjustedComponentToWorld(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446032"></a>

## UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::GetAdjustedComponentToWorld_RenderThread

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 39 · function

```
FTransform UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::GetAdjustedComponentToWorld_RenderThread(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Возвращает результат GetAdjustedComponentToWorld с аргументами View, CurrentComponentToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–45

```
44 Возвращает GetAdjustedComponentToWorld(View, CurrentComponentToWorld)
```

<a id="sym-1446033"></a>

## UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::UpdateWorldLocalState

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 52 · function

```
void UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::UpdateWorldLocalState(bool bWorldIn)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1446034"></a>

## UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 62 · function

```
FBoxSphereBounds UE::GizmoRenderingUtil::IViewBasedTransformAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

AST · строки 62–66

```
65 Возвращает OriginalBounds
```

<a id="sym-1446035"></a>

## UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 78 · prototype

```
FTransform UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetAdjustedComponentToWorld(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444255)

Комментарий исходника

```
IGizmoViewTransformAdjuster
```

<a id="sym-1446036"></a>

## UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 82 · prototype

```
FBoxSphereBounds UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444256)

<a id="sym-1446037"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::FSettings::FSettings

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 100 · function

```
UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::FSettings::FSettings()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1446038"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::FSubGizmoTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 115 · function

```
UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::FSubGizmoTransformAdjuster(const FTransform & GizmoOriginToComponent=FTransform::Identity,const FSettings & SettingsIn=FSettings ())
```

AST · строки 115–120

```
117 Инициализирует — : GizmoOriginToComponent_GameThread(GizmoOriginToComponent) , GizmoOriginToComponent_RenderThread(GizmoOriginToComponent) , Settings(SettingsIn)
120 Пустое тело функции.
```

<a id="sym-1446039"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetGizmoOriginTransform

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 126 · prototype

```
void UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetGizmoOriginTransform(const FTransform & GizmoOriginToComponent)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444257)

Комментарий исходника

```
Update the transform of the gizmo origin relative to this component. This is safe to do even if the
 adjuster is used by the render thread (the render-side update gets queued properly).
```

<a id="sym-1446040"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetMirrorBasedOnOctant

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 128 · function

```
void UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetMirrorBasedOnOctant(bool bOn)
```

Выполняет присваивание Settings.bMirrorBasedOnOctant из bOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в Settings.bMirrorBasedOnOctant значение bOn
```

<a id="sym-1446041"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetSettings

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 132 · function

```
void UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetSettings(const FSettings & SettingsIn)
```

Выполняет присваивание Settings из SettingsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в Settings значение SettingsIn
```

<a id="sym-1446042"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 146 · prototype

```
TSharedPtr<FSubGizmoTransformAdjuster> UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster(UViewAdjustedStaticMeshGizmoComponent * ComponentIn,USceneComponent * GizmoRootComponent,bool bMirrorBasedOnOctant)
```

Употребления имени в той же области · [строка 506](symbols-1444.md#sym-1443222) · [строка 72](symbols-1445.md#sym-1444228)

Комментарий исходника

```
Static helper method to create and add this adjuster to a gizmo component for the common case of keeping a 
 constant size gizmo.

@param GizmoRootComponent The distance relative to this component is kept constant, and this is the component whose rotation
 is considered to be 0 when using global mode.
@param bMirrorBasedOnOctant If true, mirrors the component around the ComponentToKeepDistanceConstantTo
 depending on which octant of that component the view is located in.
```

<a id="sym-1446043"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 150 · prototype

```
TSharedPtr<FSubGizmoTransformAdjuster> UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster(UViewAdjustedStaticMeshGizmoComponent * ComponentIn,USceneComponent * GizmoRootComponent,TFunction<bool ()> ShouldMirrorBasedOnOctant)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 506](symbols-1444.md#sym-1443222) · [строка 72](symbols-1445.md#sym-1444228)

<a id="sym-1446044"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 156 · prototype

```
FTransform UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld(const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Комментарий исходника

```
IGizmoViewTransformAdjuster
```

<a id="sym-1446045"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld_RenderThread

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 160 · prototype

```
FTransform UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld_RenderThread(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444261)

<a id="sym-1446046"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::UpdateWorldLocalState

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 163 · function

```
void UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::UpdateWorldLocalState(bool bWorldIn)
```

Выполняет присваивание Settings.bUseWorldAxesForGizmo из bWorldIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в Settings.bUseWorldAxesForGizmo значение bWorldIn
```

<a id="sym-1446047"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 168 · prototype

```
FBoxSphereBounds UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444262)

<a id="sym-1446048"></a>

## UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::FConstantViewRelativeTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 191 · function

```
UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::FConstantViewRelativeTransformAdjuster(const FTransform & ViewRelativeTransformIn,bool bConstantSize=true)
```

AST · строки 191–195

```
192 Инициализирует — : ViewRelativeTransform(ViewRelativeTransformIn) , bKeepConstantViewSize(bConstantSize)
194 Пустое тело функции.
```

<a id="sym-1446049"></a>

## UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 198 · prototype

```
FTransform UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetAdjustedComponentToWorld(const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Комментарий исходника

```
IGizmoViewTransformAdjuster
```

<a id="sym-1446050"></a>

## UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/ViewBasedTransformAdjusters.h, строка 202 · prototype

```
FBoxSphereBounds UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444264)

<a id="sym-1446051"></a>

## UBrushBaseProperties::UBrushBaseProperties

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 23 · prototype

```
UBrushBaseProperties::UBrushBaseProperties()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444265)

<a id="sym-1446052"></a>

## UBrushAdjusterInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 119 · prototype

```
void UBrushAdjusterInputBehavior::Initialize(UBaseBrushTool * InBrushTool)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444266)

<a id="sym-1446053"></a>

## UBrushAdjusterInputBehavior::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 121 · prototype

```
void UBrushAdjusterInputBehavior::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444267)

<a id="sym-1446054"></a>

## UBrushAdjusterInputBehavior::SetStrengthAdjustSpeed

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 123 · function

```
void UBrushAdjusterInputBehavior::SetStrengthAdjustSpeed(float InStrengthSpeed)
```

Выполняет присваивание StrengthAdjustSpeed из InStrengthSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в StrengthAdjustSpeed значение InStrengthSpeed
```

<a id="sym-1446055"></a>

## UBrushAdjusterInputBehavior::SetSizeAdjustSpeed

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 124 · function

```
void UBrushAdjusterInputBehavior::SetSizeAdjustSpeed(float InSizeSpeed)
```

Выполняет присваивание SizeAdjustSpeed из InSizeSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в SizeAdjustSpeed значение InSizeSpeed
```

<a id="sym-1446056"></a>

## UBrushAdjusterInputBehavior::OnDragStart

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 126 · prototype

```
void UBrushAdjusterInputBehavior::OnDragStart(FVector2D InScreenPosition)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444268)

<a id="sym-1446057"></a>

## UBrushAdjusterInputBehavior::OnDragUpdate

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 127 · prototype

```
void UBrushAdjusterInputBehavior::OnDragUpdate(FVector2D InScreenPosition)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444270)

<a id="sym-1446058"></a>

## UBrushAdjusterInputBehavior::IsBrushBeingAdjusted

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 129 · function

```
bool UBrushAdjusterInputBehavior::IsBrushBeingAdjusted() const
```

AST · строки 129–129

```
129 Возвращает bAdjustingBrush
```

<a id="sym-1446059"></a>

## UBrushAdjusterInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 132 · prototype

```
EInputDevices UBrushAdjusterInputBehavior::GetSupportedDevices()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444271)

Комментарий исходника

```
UAnyButtonInputBehavior
```

<a id="sym-1446060"></a>

## UBrushAdjusterInputBehavior::IsPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 133 · prototype

```
bool UBrushAdjusterInputBehavior::IsPressed(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444272)

<a id="sym-1446061"></a>

## UBrushAdjusterInputBehavior::IsReleased

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 134 · prototype

```
bool UBrushAdjusterInputBehavior::IsReleased(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444273)

<a id="sym-1446062"></a>

## UBrushAdjusterInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 135 · prototype

```
FInputCaptureRequest UBrushAdjusterInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444274)

<a id="sym-1446063"></a>

## UBrushAdjusterInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 136 · prototype

```
FInputCaptureUpdate UBrushAdjusterInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444275)

<a id="sym-1446064"></a>

## UBrushAdjusterInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 137 · prototype

```
FInputCaptureUpdate UBrushAdjusterInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & data)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444276)

<a id="sym-1446065"></a>

## UBrushAdjusterInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 138 · prototype

```
void UBrushAdjusterInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444277)

<a id="sym-1446066"></a>

## UBrushAdjusterInputBehavior::ResetAdjustmentOrigin

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 143 · prototype

```
void UBrushAdjusterInputBehavior::ResetAdjustmentOrigin(FVector2D InScreenPosition,bool bHorizontalAdjust)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444269)

<a id="sym-1446067"></a>

## UBaseBrushTool::UBaseBrushTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 182 · prototype

```
UBaseBrushTool::UBaseBrushTool()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444278)

<a id="sym-1446068"></a>

## UBaseBrushTool::RegisterActions

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 184 · prototype

```
void UBaseBrushTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444298)

<a id="sym-1446069"></a>

## UBaseBrushTool::Setup

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 187 · prototype

```
void UBaseBrushTool::Setup()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444279)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-1446070"></a>

## UBaseBrushTool::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 188 · prototype

```
void UBaseBrushTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444286)

<a id="sym-1446071"></a>

## UBaseBrushTool::OnTick

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 189 · prototype

```
void UBaseBrushTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444287)

<a id="sym-1446072"></a>

## UBaseBrushTool::Render

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 190 · prototype

```
void UBaseBrushTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444311)

<a id="sym-1446073"></a>

## UBaseBrushTool::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 191 · prototype

```
void UBaseBrushTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444312)

<a id="sym-1446074"></a>

## UBaseBrushTool::OnPropertyModified

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 193 · prototype

```
void UBaseBrushTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444288)

<a id="sym-1446075"></a>

## UBaseBrushTool::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 196 · prototype

```
FInputRayHit UBaseBrushTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444289)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-1446076"></a>

## UBaseBrushTool::OnBeginDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 199 · prototype

```
void UBaseBrushTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444306)

Комментарий исходника

```
UMeshSurfacePointTool implementation
```

<a id="sym-1446077"></a>

## UBaseBrushTool::OnUpdateDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 200 · prototype

```
void UBaseBrushTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444307)

<a id="sym-1446078"></a>

## UBaseBrushTool::OnEndDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 201 · prototype

```
void UBaseBrushTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444308)

<a id="sym-1446079"></a>

## UBaseBrushTool::OnCancelDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 202 · prototype

```
void UBaseBrushTool::OnCancelDrag()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444309)

<a id="sym-1446080"></a>

## UBaseBrushTool::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 203 · prototype

```
bool UBaseBrushTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444310)

<a id="sym-1446081"></a>

## UBaseBrushTool::IncreaseBrushSizeAction

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 226 · prototype

```
void UBaseBrushTool::IncreaseBrushSizeAction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444290)

<a id="sym-1446082"></a>

## UBaseBrushTool::DecreaseBrushSizeAction

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 227 · prototype

```
void UBaseBrushTool::DecreaseBrushSizeAction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444291)

<a id="sym-1446083"></a>

## UBaseBrushTool::IncreaseBrushStrengthAction

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 228 · prototype

```
void UBaseBrushTool::IncreaseBrushStrengthAction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444292)

<a id="sym-1446084"></a>

## UBaseBrushTool::DecreaseBrushStrengthAction

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 229 · prototype

```
void UBaseBrushTool::DecreaseBrushStrengthAction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444293)

<a id="sym-1446085"></a>

## UBaseBrushTool::IncreaseBrushFalloffAction

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 230 · prototype

```
void UBaseBrushTool::IncreaseBrushFalloffAction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444294)

<a id="sym-1446086"></a>

## UBaseBrushTool::DecreaseBrushFalloffAction

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 231 · prototype

```
void UBaseBrushTool::DecreaseBrushFalloffAction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444295)

<a id="sym-1446087"></a>

## UBaseBrushTool::IsInBrushStroke

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 235 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UBaseBrushTool::IsInBrushStroke() const
```

AST · строки 235–235

```
235 Возвращает bInBrushStroke
```

<a id="sym-1446088"></a>

## UBaseBrushTool::GetCurrentBrushRadius

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 238 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS double UBaseBrushTool::GetCurrentBrushRadius() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444296)

<a id="sym-1446089"></a>

## UBaseBrushTool::GetCurrentBrushRadiusLocal

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 239 · function

```
double UBaseBrushTool::GetCurrentBrushRadiusLocal() const
```

AST · строки 239–239

```
239 Возвращает GetCurrentBrushRadius() * WorldToLocalScale
```

<a id="sym-1446090"></a>

## UBaseBrushTool::SetBrushEnabled

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 241 · prototype

```
void UBaseBrushTool::SetBrushEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444297)

<a id="sym-1446091"></a>

## UBaseBrushTool::SupportsBrushAdjustmentInput

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 244 · function

```
bool UBaseBrushTool::SupportsBrushAdjustmentInput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 244–244

```
244 Возвращает true
```

<a id="sym-1446092"></a>

## UBaseBrushTool::EstimateMaximumTargetDimension

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 251 · function

```
double UBaseBrushTool::EstimateMaximumTargetDimension()
```

AST · строки 251–251

```
251 Возвращает 100.0
```

<a id="sym-1446093"></a>

## UBaseBrushTool::GetActivePressure

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 253 · function

```
double UBaseBrushTool::GetActivePressure() const
```

AST · строки 253–253

```
253 Возвращает ActivePressure
```

<a id="sym-1446094"></a>

## UBaseBrushTool::RecalculateBrushRadius

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 257 · prototype

```
void UBaseBrushTool::RecalculateBrushRadius()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444305)

<a id="sym-1446095"></a>

## UBaseBrushTool::SetupBrushStampIndicator

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 270 · prototype

```
void UBaseBrushTool::SetupBrushStampIndicator()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444313)

<a id="sym-1446096"></a>

## UBaseBrushTool::UpdateBrushStampIndicator

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 271 · prototype

```
void UBaseBrushTool::UpdateBrushStampIndicator()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444314)

<a id="sym-1446097"></a>

## UBaseBrushTool::ShutdownBrushStampIndicator

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/BaseBrushTool.h, строка 272 · prototype

```
void UBaseBrushTool::ShutdownBrushStampIndicator()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444315)

<a id="sym-1446098"></a>

## UClickDragToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 29 · prototype

```
bool UClickDragToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444316)

<a id="sym-1446099"></a>

## UClickDragToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 30 · prototype

```
UInteractiveTool * UClickDragToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444317)

<a id="sym-1446100"></a>

## UClickDragTool::Setup

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 50 · prototype

```
void UClickDragTool::Setup()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444318)

Комментарий исходника

```
Register default primary-button-click InputBehaviors
```

<a id="sym-1446101"></a>

## UClickDragTool::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 62 · prototype

```
FInputRayHit UClickDragTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444319)

Комментарий исходника

```
Test if target can begin click-drag interaction at this point
@param ClickPos device position/ray at click point
@return true if target wants to begin sequence
```

<a id="sym-1446102"></a>

## UClickDragTool::OnClickPress

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 68 · prototype

```
void UClickDragTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444320)

Комментарий исходника

```
Notify Target that click press ocurred
@param ClickPos device position/ray at click point
```

<a id="sym-1446103"></a>

## UClickDragTool::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 74 · prototype

```
void UClickDragTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444321)

Комментарий исходника

```
Notify Target that input position has changed
@param ClickPos device position/ray at click point
```

<a id="sym-1446104"></a>

## UClickDragTool::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 80 · prototype

```
void UClickDragTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444322)

Комментарий исходника

```
Notify Target that click release occurred
@param ClickPos device position/ray at click point
```

<a id="sym-1446105"></a>

## UClickDragTool::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/ClickDragTool.h, строка 85 · prototype

```
void UClickDragTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444323)

Комментарий исходника

```
Notify Target that click-drag sequence has been explicitly terminated (eg by escape key)
```

<a id="sym-1446106"></a>

## IToolStylusStateProviderAPI::GetCurrentPressure

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 22 · prototype

```
float IToolStylusStateProviderAPI::GetCurrentPressure() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446107"></a>

## UMeshSurfacePointToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 37 · prototype

```
bool UMeshSurfacePointToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444325)

Комментарий исходника

```
@return true if a single mesh source can be found in the active selection
```

<a id="sym-1446108"></a>

## UMeshSurfacePointToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 40 · prototype

```
UInteractiveTool * UMeshSurfacePointToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444326)

Комментарий исходника

```
@return new Tool instance initialized with selected mesh source
```

<a id="sym-1446109"></a>

## UMeshSurfacePointToolBuilder::CreateNewTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 43 · prototype

```
UMeshSurfacePointTool * UMeshSurfacePointToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444327)

Комментарий исходника

```
@return new Tool instance. Override this in subclasses to build a different Tool class type
```

<a id="sym-1446110"></a>

## UMeshSurfacePointToolBuilder::InitializeNewTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 46 · prototype

```
void UMeshSurfacePointToolBuilder::InitializeNewTool(UMeshSurfacePointTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444328)

Комментарий исходника

```
Called by BuildTool to configure the Tool with the input MeshSource based on the SceneState
```

<a id="sym-1446111"></a>

## UMeshSurfacePointToolBuilder::GetTargetRequirements

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 49 · prototype

```
const FToolTargetTypeRequirements & UMeshSurfacePointToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444324)

<a id="sym-1446112"></a>

## UMeshSurfacePointTool::Setup

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 71 · prototype

```
void UMeshSurfacePointTool::Setup()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444329)

Комментарий исходника

```
Register InputBehaviors, etc
```

<a id="sym-1446113"></a>

## UMeshSurfacePointTool::SetStylusAPI

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 74 · prototype

```
void UMeshSurfacePointTool::SetStylusAPI(IToolStylusStateProviderAPI * StylusAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444330)

Комментарий исходника

```
Set current stlyus API source
```

<a id="sym-1446114"></a>

## UMeshSurfacePointTool::HitTest

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 81 · prototype

```
bool UMeshSurfacePointTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444331)

Комментарий исходника

```
@return true if the target MeshSource is hit by the Ray
```

<a id="sym-1446115"></a>

## UMeshSurfacePointTool::OnBeginDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 86 · prototype

```
void UMeshSurfacePointTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444333)

Комментарий исходника

```
This function is called when the user begins a click-drag-release interaction
```

<a id="sym-1446116"></a>

## UMeshSurfacePointTool::OnUpdateDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 91 · prototype

```
void UMeshSurfacePointTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444334)

Комментарий исходника

```
This function is called each frame that the user is in a click-drag-release interaction
```

<a id="sym-1446117"></a>

## UMeshSurfacePointTool::OnEndDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 96 · prototype

```
void UMeshSurfacePointTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444335)

Комментарий исходника

```
This function is called when the user releases the button driving a click-drag-release interaction
```

<a id="sym-1446118"></a>

## UMeshSurfacePointTool::OnCancelDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 101 · function

```
void UMeshSurfacePointTool::OnCancelDrag()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1446119"></a>

## UMeshSurfacePointTool::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 105 · prototype

```
FInputRayHit UMeshSurfacePointTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444339)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-1446120"></a>

## UMeshSurfacePointTool::OnClickPress

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 106 · prototype

```
void UMeshSurfacePointTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444340)

<a id="sym-1446121"></a>

## UMeshSurfacePointTool::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 107 · prototype

```
void UMeshSurfacePointTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444341)

<a id="sym-1446122"></a>

## UMeshSurfacePointTool::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 108 · prototype

```
void UMeshSurfacePointTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444342)

<a id="sym-1446123"></a>

## UMeshSurfacePointTool::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 109 · prototype

```
void UMeshSurfacePointTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444343)

<a id="sym-1446124"></a>

## UMeshSurfacePointTool::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 110 · prototype

```
void UMeshSurfacePointTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444338)

<a id="sym-1446125"></a>

## UMeshSurfacePointTool::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 115 · prototype

```
FInputRayHit UMeshSurfacePointTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444344)

<a id="sym-1446126"></a>

## UMeshSurfacePointTool::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 116 · function

```
void UMeshSurfacePointTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1446127"></a>

## UMeshSurfacePointTool::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 117 · function

```
bool UMeshSurfacePointTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-1446128"></a>

## UMeshSurfacePointTool::OnEndHover

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 118 · function

```
void UMeshSurfacePointTool::OnEndHover()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1446129"></a>

## UMeshSurfacePointTool::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 122 · prototype

```
bool UMeshSurfacePointTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444332)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-1446130"></a>

## UMeshSurfacePointTool::SetShiftToggle

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 126 · prototype

```
void UMeshSurfacePointTool::SetShiftToggle(bool bShiftDown)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444336)

Комментарий исходника

```
Called by registered InputBehaviors to set the state of the "shift" button (or device equivalent)
```

<a id="sym-1446131"></a>

## UMeshSurfacePointTool::GetShiftToggle

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 129 · function

```
bool UMeshSurfacePointTool::GetShiftToggle() const
```

AST · строки 129–129

```
129 Возвращает bShiftToggle
```

<a id="sym-1446132"></a>

## UMeshSurfacePointTool::SetCtrlToggle

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 132 · prototype

```
void UMeshSurfacePointTool::SetCtrlToggle(bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444337)

Комментарий исходника

```
Called by registered InputBehaviors to set the state of the "ctrl" button (or device equivalent)
```

<a id="sym-1446133"></a>

## UMeshSurfacePointTool::GetCtrlToggle

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 135 · function

```
bool UMeshSurfacePointTool::GetCtrlToggle() const
```

AST · строки 135–135

```
135 Возвращает bCtrlToggle
```

<a id="sym-1446134"></a>

## UMeshSurfacePointTool::GetCurrentDevicePressure

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 138 · prototype

```
float UMeshSurfacePointTool::GetCurrentDevicePressure() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444345)

Комментарий исходника

```
@return current input device pressure in range 0-1
```

<a id="sym-1446135"></a>

## UMeshSurfacePointTool::SetWorld

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 140 · prototype

```
void UMeshSurfacePointTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444346)

<a id="sym-1446136"></a>

## UMeshSurfacePointTool::GetTargetWorld

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/MeshSurfacePointTool.h, строка 141 · prototype

```
UWorld * UMeshSurfacePointTool::GetTargetWorld()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444347)

<a id="sym-1446137"></a>

## USingleClickToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/SingleClickTool.h, строка 30 · prototype

```
bool USingleClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444348)

<a id="sym-1446138"></a>

## USingleClickToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/SingleClickTool.h, строка 31 · prototype

```
UInteractiveTool * USingleClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444349)

<a id="sym-1446139"></a>

## USingleClickTool::Setup

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/SingleClickTool.h, строка 57 · prototype

```
void USingleClickTool::Setup()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444350)

Комментарий исходника

```
Register default primary-button-click InputBehaviors
```

<a id="sym-1446140"></a>

## USingleClickTool::IsHitByClick

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/SingleClickTool.h, строка 62 · prototype

```
FInputRayHit USingleClickTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444351)

Комментарий исходника

```
Test if the Target is hit at this 2D position / 3D ray
```

<a id="sym-1446141"></a>

## USingleClickTool::OnClicked

Source/Runtime/InteractiveToolsFramework/Public/BaseTools/SingleClickTool.h, строка 67 · prototype

```
void USingleClickTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444352)

Комментарий исходника

```
Click the Target at this 2D position / 3D ray. Default behavior is to print debug string.
```

<a id="sym-1446142"></a>

## FToolCommandChangeSequence::FToolCommandChangeSequence

Source/Runtime/InteractiveToolsFramework/Public/Changes/ToolCommandChangeSequence.h, строка 28 · function

```
FToolCommandChangeSequence::FToolCommandChangeSequence()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1446143"></a>

## FToolCommandChangeSequence::AppendChange

Source/Runtime/InteractiveToolsFramework/Public/Changes/ToolCommandChangeSequence.h, строка 33 · function

```
void FToolCommandChangeSequence::AppendChange(UObject * Target,TUniquePtr<FToolCommandChange> Change)
```

AST · строки 33–39

```
35 Объявляет — TSharedPtr<FChangeElem> Elem = MakeShared<FChangeElem>();
36 Записывает в Elem->TargetObject значение Target
37 Записывает в Elem->Change значение MoveTemp(Change)
38 Вызывает Sequence.Add(Elem)
```

<a id="sym-1446144"></a>

## FToolCommandChangeSequence::Apply

Source/Runtime/InteractiveToolsFramework/Public/Changes/ToolCommandChangeSequence.h, строка 42 · function

```
void FToolCommandChangeSequence::Apply(UObject * Object)
```

AST · строки 42–53

```
44 Цикл — for (int k = 0; k < Sequence.Num(); ++k)
46   Объявляет — TSharedPtr<FChangeElem> Elem = Sequence[k];
47   Вызывает check(Elem->TargetObject.IsValid())
48   Если (Elem->TargetObject.IsValid())
50     Вызывает Elem->Change->Apply(Elem->TargetObject.Get())
```

<a id="sym-1446145"></a>

## FToolCommandChangeSequence::Revert

Source/Runtime/InteractiveToolsFramework/Public/Changes/ToolCommandChangeSequence.h, строка 56 · function

```
void FToolCommandChangeSequence::Revert(UObject * Object)
```

AST · строки 56–67

```
58 Цикл — for (int k = Sequence.Num() - 1; k >= 0; --k)
60   Объявляет — TSharedPtr<FChangeElem> Elem = Sequence[k];
61   Вызывает check(Elem->TargetObject.IsValid())
62   Если (Elem->TargetObject.IsValid())
64     Вызывает Elem->Change->Revert(Elem->TargetObject.Get())
```

<a id="sym-1446146"></a>

## FToolCommandChangeSequence::ToString

Source/Runtime/InteractiveToolsFramework/Public/Changes/ToolCommandChangeSequence.h, строка 70 · function

```
FString FToolCommandChangeSequence::ToString() const
```

AST · строки 70–78

```
72 Объявляет — FString Result = "FCommandChangeSequence: ";
73 Цикл — for (int k = 0; k < Sequence.Num(); ++k)
75   Записывает в Result значение Result + Sequence[k]->Change->ToString() + TEXT(" ")
77 Возвращает Result
```

<a id="sym-1446147"></a>

## FComponentWorldTransformChange::FComponentWorldTransformChange

Source/Runtime/InteractiveToolsFramework/Public/Changes/TransformChange.h, строка 20 · prototype

```
FComponentWorldTransformChange::FComponentWorldTransformChange()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444357)

<a id="sym-1446148"></a>

## FComponentWorldTransformChange::FComponentWorldTransformChange

Source/Runtime/InteractiveToolsFramework/Public/Changes/TransformChange.h, строка 21 · prototype

```
FComponentWorldTransformChange::FComponentWorldTransformChange(const FTransform & From,const FTransform & To)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444358)

<a id="sym-1446149"></a>

## FComponentWorldTransformChange::Apply

Source/Runtime/InteractiveToolsFramework/Public/Changes/TransformChange.h, строка 30 · prototype

```
void FComponentWorldTransformChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444359)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-1446150"></a>

## FComponentWorldTransformChange::Revert

Source/Runtime/InteractiveToolsFramework/Public/Changes/TransformChange.h, строка 33 · prototype

```
void FComponentWorldTransformChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444360)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-1446151"></a>

## FComponentWorldTransformChange::ToString

Source/Runtime/InteractiveToolsFramework/Public/Changes/TransformChange.h, строка 36 · prototype

```
FString FComponentWorldTransformChange::ToString() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444361)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-1446152"></a>

## FPrimitiveComponentTarget::~FPrimitiveComponentTarget

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 32 · prototype

```
FPrimitiveComponentTarget::~FPrimitiveComponentTarget()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446153"></a>

## FPrimitiveComponentTarget::FPrimitiveComponentTarget

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 37 · function

```
FPrimitiveComponentTarget::FPrimitiveComponentTarget(UPrimitiveComponent * Component)
```

AST · строки 37–37

```
37 Инициализирует — : Component( Component )
37 Пустое тело функции.
```

<a id="sym-1446154"></a>

## FPrimitiveComponentTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 40 · prototype

```
bool FPrimitiveComponentTarget::IsValid() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444368)

Комментарий исходника

```
@return true if component target is still valid. May become invalid for various reasons (eg Component was deleted out from under us)
```

<a id="sym-1446155"></a>

## FPrimitiveComponentTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 43 · prototype

```
AActor * FPrimitiveComponentTarget::GetOwnerActor() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444369)

Комментарий исходника

```
@return the Actor that owns this Component
```

<a id="sym-1446156"></a>

## FPrimitiveComponentTarget::GetOwnerComponent

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 46 · prototype

```
UPrimitiveComponent * FPrimitiveComponentTarget::GetOwnerComponent() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444370)

Комментарий исходника

```
@return the Component this is a Source for
```

<a id="sym-1446157"></a>

## FPrimitiveComponentTarget::GetNumMaterials

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 49 · prototype

```
int32 FPrimitiveComponentTarget::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444372)

Комментарий исходника

```
@return number of material indices in use by this Component
```

<a id="sym-1446158"></a>

## FPrimitiveComponentTarget::GetMaterial

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 56 · prototype

```
UMaterialInterface * FPrimitiveComponentTarget::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444373)

Комментарий исходника

```
Get pointer to a Material provided by this Source
@param MaterialIndex index of the material
@return MaterialInterface pointer, or null if MaterialIndex is invalid
```

<a id="sym-1446159"></a>

## FPrimitiveComponentTarget::GetMaterialSet

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 63 · prototype

```
void FPrimitiveComponentTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bAssetMaterials=false) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444374)

Комментарий исходника

```
Get material set provided by this source
@param MaterialSetOut returned material set
@param bAssetMaterials if an underlying asset exists, return the Asset-level material assignment instead of the component materials
```

<a id="sym-1446160"></a>

## FPrimitiveComponentTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 69 · prototype

```
FTransform FPrimitiveComponentTarget::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444376)

Комментарий исходника

```
@return the transform on this component
@todo Do we need to return a list of transforms here?
```

<a id="sym-1446161"></a>

## FPrimitiveComponentTarget::HitTest

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 77 · prototype

```
bool FPrimitiveComponentTarget::HitTest(const FRay & WorldRay,FHitResult & OutHit) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444377)

Комментарий исходника

```
Compute ray intersection with the MeshDescription this Source is providing
@param WorldRay ray in world space
@param OutHit hit test data
@return true if ray intersected Component
```

<a id="sym-1446162"></a>

## FPrimitiveComponentTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 83 · prototype

```
void FPrimitiveComponentTarget::SetOwnerVisibility(bool bVisible) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444371)

Комментарий исходника

```
Set the visibility of the Component associated with this Source (ie to hide during Tool usage)
@param bVisible desired visibility
```

<a id="sym-1446163"></a>

## FPrimitiveComponentTarget::HasSameSourceData

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 91 · prototype

```
bool FPrimitiveComponentTarget::HasSameSourceData(const FPrimitiveComponentTarget & OtherTarget) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446164"></a>

## FPrimitiveComponentTarget::CommitMaterialSetUpdate

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 98 · prototype

```
void FPrimitiveComponentTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444375)

Комментарий исходника

```
Commit an update to the material set. This may generate a transaction.
@param MaterialSet new list of materials
@param bApplyToAsset if true, materials of Asset are updated (if Asset exists), rather than Component
```

<a id="sym-1446165"></a>

## FPrimitiveComponentTarget::GetMesh

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 106 · prototype

```
FMeshDescription * FPrimitiveComponentTarget::GetMesh()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446166"></a>

## FPrimitiveComponentTarget::CommitMesh

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 107 · prototype

```
void FPrimitiveComponentTarget::CommitMesh(const FCommitter &)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446167"></a>

## FComponentTargetFactory::~FComponentTargetFactory

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 116 · prototype

```
FComponentTargetFactory::~FComponentTargetFactory()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446168"></a>

## FComponentTargetFactory::CanBuild

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 117 · prototype

```
bool FComponentTargetFactory::CanBuild(UActorComponent * Candidate)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446169"></a>

## FComponentTargetFactory::Build

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 118 · prototype

```
TUniquePtr<FPrimitiveComponentTarget> FComponentTargetFactory::Build(UPrimitiveComponent * PrimitiveComponent)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446170"></a>

## AddComponentTargetFactory

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 128 · prototype

```
int32 AddComponentTargetFactory(TUniquePtr<FComponentTargetFactory> Factory)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444362)

Комментарий исходника

```
@deprecated Add tool target factories to the tool target manager instead.

Add a factory method to make ComponentTarget from UPrimitiveComponent*
@param Factory The ComponentTargetFactory
@return integer indentifier that identifies this Factory
```

<a id="sym-1446171"></a>

## FindComponentTargetFactoryByKey

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 134 · prototype

```
FComponentTargetFactory * FindComponentTargetFactoryByKey(int32 Key)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444363)

Комментарий исходника

```
@return ComponentTargetFactory associated with the given Key, or nullptr if not found
```

<a id="sym-1446172"></a>

## RemoveComponentTargetFactoryByKey

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 140 · prototype

```
bool RemoveComponentTargetFactoryByKey(int32 Key)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444364)

Комментарий исходника

```
@return true if ComponentTargetFactory associated with the given Key was found and removed
```

<a id="sym-1446173"></a>

## RemoveAllComponentTargetFactoryies

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 146 · prototype

```
void RemoveAllComponentTargetFactoryies()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444365)

Комментарий исходника

```
remove all registered ComponentTargetFactory objects
```

<a id="sym-1446174"></a>

## MakeComponentTarget

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 158 · prototype

```
TUniquePtr<FPrimitiveComponentTarget> MakeComponentTarget(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444367)

Комментарий исходника

```
@deprecated Ask your tool target manager to build a target for you instead.

Create a TargetComponent for the given Component
@param Component A UObject that we would like to use as tool target. This must presently descend from
UPrimitiveComponent
@return An FComponentTarget instance. Must not return null, though the MeshSource and MeshSink in it's MeshBridge may
be
```

<a id="sym-1446175"></a>

## CanMakeComponentTarget

Source/Runtime/InteractiveToolsFramework/Public/ComponentSourceInterfaces.h, строка 168 · prototype

```
bool CanMakeComponentTarget(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444366)

Комментарий исходника

```
@deprecated Ask your tool target manager instead.

Determine whether a TargetComponent can be created for the given Component
@param Component A UObject that we would like to use as tool target.
@return bool signifying whether or not a ComponentTarget can be built
```

<a id="sym-1446176"></a>

## UContextObjectStore::FindContext

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 34 · function

```
TObjectType * UContextObjectStore::FindContext() const
```

AST · строки 34–50

```
36 Перебор — for (UObject* ContextObject : ContextObjects)
38   Если (TObjectType* CastedObject = Cast<TObjectType>(ContextObject))
40     Возвращает CastedObject
44 Если (UContextObjectStore* ParentStore = Cast<UContextObjectStore>(GetOuter()))
46   Возвращает ParentStore->FindContext<TObjectType>()
49 Возвращает nullptr
```

<a id="sym-1446177"></a>

## UContextObjectStore::FindContextByClass

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 56 · prototype

```
UObject * UContextObjectStore::FindContextByClass(UClass * InClass) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444378)

Комментарий исходника

```
Finds the first context object that derives from the given class.
@returns the found context object, or nullptr if none matches.
```

<a id="sym-1446178"></a>

## UContextObjectStore::AddContextObject

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 62 · prototype

```
bool UContextObjectStore::AddContextObject(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444379)

Комментарий исходника

```
Adds a data object to the tool manager's set of shared data objects.
@returns true if the addition is successful.
```

<a id="sym-1446179"></a>

## UContextObjectStore::RemoveContextObject

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 68 · prototype

```
bool UContextObjectStore::RemoveContextObject(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444380)

Комментарий исходника

```
Removes a data object from the tool manager's set of shared data objects.
@returns true if the removal is successful.
```

<a id="sym-1446180"></a>

## UContextObjectStore::RemoveContextObjectsOfType

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 74 · prototype

```
bool UContextObjectStore::RemoveContextObjectsOfType(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444381)

Комментарий исходника

```
Removes any data objects from the tool manager's set of shared data objects that are of type @param InClass
@returns true if any objects are removed.
```

<a id="sym-1446181"></a>

## UContextObjectStore::RemoveContextObjectsOfType

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 77 · function

```
bool UContextObjectStore::RemoveContextObjectsOfType()
```

AST · строки 77–80

```
79 Возвращает RemoveContextObjectsOfType(TObjectType::StaticClass())
```

<a id="sym-1446182"></a>

## UContextObjectStore::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/ContextObjectStore.h, строка 85 · prototype

```
void UContextObjectStore::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444383)

Комментарий исходника

```
Shuts down the context object store, releasing hold on any stored content objects.
```

<a id="sym-1446183"></a>

## FInputCaptureData::FInputCaptureData

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 41 · function

```
FInputCaptureData::FInputCaptureData()
```

AST · строки 41–45

```
43 Записывает в WhichSide значение EInputCaptureSide::None
44 Записывает в CustomData значение nullptr
```

<a id="sym-1446184"></a>

## FInputCaptureRequest::FInputCaptureRequest

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 81 · function

```
FInputCaptureRequest::FInputCaptureRequest(EInputCaptureRequestType type,UInputBehavior * behavior,EInputCaptureSide whichSide,double hitDepth=TNumericLimits<double>::Max ())
```

AST · строки 81–93

```
88 Записывает в this->Type значение type
89 Записывает в this->Source значение behavior
90 Записывает в this->Side значение whichSide
91 Записывает в this->Owner значение nullptr
92 Записывает в this->HitDepth значение hitDepth
```

<a id="sym-1446185"></a>

## FInputCaptureRequest::Begin

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 96 · function

```
FInputCaptureRequest FInputCaptureRequest::Begin(UInputBehavior * behavior,EInputCaptureSide whichSide,double hitDepth=TNumericLimits<double>::Max ())
```

Возвращает результат FInputCaptureRequest с аргументами EInputCaptureRequestType::Begin, behavior, whichSide, hitDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–101

```
100 Возвращает FInputCaptureRequest(EInputCaptureRequestType::Begin, behavior, whichSide, hitDepth)
```

<a id="sym-1446186"></a>

## FInputCaptureRequest::Ignore

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 104 · function

```
FInputCaptureRequest FInputCaptureRequest::Ignore()
```

AST · строки 104–109

```
106 Возвращает FInputCaptureRequest( EInputCaptureRequestType::Ignore, nullptr, EInputCaptureSide::Any, TNumericLimits<double>::Max() )
```

<a id="sym-1446187"></a>

## FInputCaptureUpdate::Begin

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 146 · function

```
FInputCaptureUpdate FInputCaptureUpdate::Begin(UInputBehavior * SourceBehavior,EInputCaptureSide WhichSide,void * CustomData=nullptr)
```

Возвращает результат FInputCaptureUpdate с аргументами EInputCaptureState::Begin, SourceBehavior, WhichSide, CustomData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FInputCaptureUpdate(EInputCaptureState::Begin, SourceBehavior, WhichSide, CustomData)
```

<a id="sym-1446188"></a>

## FInputCaptureUpdate::Continue

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 152 · function

```
FInputCaptureUpdate FInputCaptureUpdate::Continue()
```

Возвращает результат FInputCaptureUpdate с аргументами EInputCaptureState::Continue, nullptr, EInputCaptureSide::Any. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FInputCaptureUpdate(EInputCaptureState::Continue, nullptr, EInputCaptureSide::Any)
```

<a id="sym-1446189"></a>

## FInputCaptureUpdate::End

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 157 · function

```
FInputCaptureUpdate FInputCaptureUpdate::End()
```

Возвращает результат FInputCaptureUpdate с аргументами EInputCaptureState::End, nullptr, EInputCaptureSide::Any. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FInputCaptureUpdate(EInputCaptureState::End, nullptr, EInputCaptureSide::Any)
```

<a id="sym-1446190"></a>

## FInputCaptureUpdate::Ignore

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 162 · function

```
FInputCaptureUpdate FInputCaptureUpdate::Ignore()
```

Возвращает результат FInputCaptureUpdate с аргументами EInputCaptureState::Ignore, nullptr, EInputCaptureSide::Any. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FInputCaptureUpdate(EInputCaptureState::Ignore, nullptr, EInputCaptureSide::Any)
```

<a id="sym-1446191"></a>

## FInputCaptureUpdate::FInputCaptureUpdate

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 173 · function

```
FInputCaptureUpdate::FInputCaptureUpdate(EInputCaptureState StateIn,UInputBehavior * SourceBehaviorIn,EInputCaptureSide WhichSideIn,void * CustomData=nullptr)
```

AST · строки 173–181

```
177 Записывает в State значение StateIn
178 Записывает в Source значение SourceBehaviorIn
179 Записывает в Data.WhichSide значение WhichSideIn
180 Записывает в Data.CustomData значение CustomData
```

<a id="sym-1446192"></a>

## FInputCapturePriority::FInputCapturePriority

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 217 · function

```
FInputCapturePriority::FInputCapturePriority(int priority=DEFAULT_TOOL_PRIORITY)
```

Выполняет присваивание Priority из priority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в Priority значение priority
```

<a id="sym-1446193"></a>

## FInputCapturePriority::MakeLower

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 223 · function

```
FInputCapturePriority FInputCapturePriority::MakeLower(int DeltaAmount=1) const
```

Возвращает результат FInputCapturePriority с аргументами Priority + DeltaAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FInputCapturePriority(Priority + DeltaAmount)
```

<a id="sym-1446194"></a>

## FInputCapturePriority::MakeHigher

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 229 · function

```
FInputCapturePriority FInputCapturePriority::MakeHigher(int DeltaAmount=1) const
```

Возвращает результат FInputCapturePriority с аргументами Priority - DeltaAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FInputCapturePriority(Priority - DeltaAmount)
```

<a id="sym-1446195"></a>

## FInputCapturePriority::ApplyBindingComplexity

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 234 · function

```
FInputCapturePriority FInputCapturePriority::ApplyBindingComplexity(int InComplexity) const
```

Возвращает результат MakeHigher с аргументами InComplexity * BINDING_COMPLEXITY_PRIORITY_STEP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает MakeHigher(InComplexity * BINDING_COMPLEXITY_PRIORITY_STEP)
```

<a id="sym-1446196"></a>

## operator <

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 239 · function

```
bool operator <(const FInputCapturePriority & l,const FInputCapturePriority & r)
```

Результат определяет оператор < для левого операнда l.Priority и правого операнда r.Priority.

AST · строки 239–242

```
241 Возвращает l.Priority < r.Priority
```

<a id="sym-1446197"></a>

## operator ==

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 243 · function

```
bool operator ==(const FInputCapturePriority & l,const FInputCapturePriority & r)
```

Результат определяет оператор == для левого операнда l.Priority и правого операнда r.Priority.

AST · строки 243–246

```
245 Возвращает l.Priority == r.Priority
```

<a id="sym-1446198"></a>

## UInputBehavior::UInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 279 · prototype

```
UInputBehavior::UInputBehavior()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444385)

<a id="sym-1446199"></a>

## UInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 282 · prototype

```
FInputCapturePriority UInputBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444386)

Комментарий исходника

```
The priority is used to resolve situations where multiple behaviors want the same capture
```

<a id="sym-1446200"></a>

## UInputBehavior::SetDefaultPriority

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 285 · prototype

```
void UInputBehavior::SetDefaultPriority(const FInputCapturePriority & Priority)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444387)

Комментарий исходника

```
Configure the default priority of an instance of this behavior
```

<a id="sym-1446201"></a>

## UInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 288 · prototype

```
EInputDevices UInputBehavior::GetSupportedDevices()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444388)

Комментарий исходника

```
Which device types does this Behavior support
```

<a id="sym-1446202"></a>

## UInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 291 · prototype

```
FInputCaptureRequest UInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444389)

Комментарий исходника

```
Given the input state, does this Behavior want to begin capturing some input devices?
```

<a id="sym-1446203"></a>

## UInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 294 · prototype

```
FInputCaptureUpdate UInputBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444390)

Комментарий исходника

```
Called after WantsCapture() returns a capture request that was accepted
```

<a id="sym-1446204"></a>

## UInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 302 · prototype

```
FInputCaptureUpdate UInputBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444391)

Комментарий исходника

```
Called for each new input event during a capture sequence. Return Continue to keep
capturing, or End to finish capturing.
```

<a id="sym-1446205"></a>

## UInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 307 · prototype

```
void UInputBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444392)

Комментарий исходника

```
If this is called, the Behavior has forcibly lost capture (eg due to app losing focus for example) and needs to clean up accordingly
```

<a id="sym-1446206"></a>

## UInputBehavior::WantsHoverEvents

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 314 · prototype

```
bool UInputBehavior::WantsHoverEvents()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444393)

Комментарий исходника

```
return true if this Behavior supports hover (ie passive input events)
```

<a id="sym-1446207"></a>

## UInputBehavior::WantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 317 · prototype

```
FInputCaptureRequest UInputBehavior::WantsHoverCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444394)

Комментарий исходника

```
Given the input state, does this Behavior want to begin capturing some input devices for hover
```

<a id="sym-1446208"></a>

## UInputBehavior::BeginHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 320 · prototype

```
FInputCaptureUpdate UInputBehavior::BeginHoverCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444395)

Комментарий исходника

```
Called after WantsHoverCapture() returns a capture request that was accepted
```

<a id="sym-1446209"></a>

## UInputBehavior::UpdateHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 325 · prototype

```
FInputCaptureUpdate UInputBehavior::UpdateHoverCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444396)

Комментарий исходника

```
Called on each new hover input event, ie if no other behavior is actively capturing input
```

<a id="sym-1446210"></a>

## UInputBehavior::EndHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 328 · prototype

```
void UInputBehavior::EndHoverCapture()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444397)

Комментарий исходника

```
If a different hover capture begins, focus is lost, a tool starts, etc, any active hover visualization needs to terminate
```

<a id="sym-1446211"></a>

## UInputBehavior::WantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 334 · prototype

```
bool UInputBehavior::WantsForceEndCapture()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444398)

Комментарий исходника

```
When this function returns true, this behavior will always receive ForceEndCapture calls even when it is not actively
capturing. This is useful for behaviors that do not capture, but hold state (ex. Key Modifiers) and want to be notified when to clear that state.
```

<a id="sym-1446212"></a>

## UInputBehavior::AllowsCaptureStealing

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 340 · prototype

```
UE_EXPERIMENTAL (5.7,"Capture stealing is experimental behavior. Its implementation may change in the future.")bool UInputBehavior::AllowsCaptureStealing()
```

Реализация для этой записи пока не установлена.

<a id="sym-1446213"></a>

## UInputBehavior::SetAllowsCaptureStealing

Source/Runtime/InteractiveToolsFramework/Public/InputBehavior.h, строка 346 · prototype

```
UE_EXPERIMENTAL (5.7,"Capture stealing is experimental behavior. Its implementation may change in the future.")void UInputBehavior::SetAllowsCaptureStealing(TAttribute<bool> InAllowsCaptureStealing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1446214"></a>

## operator <

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 39 · function

```
bool operator <(const FBehaviorInfo & l,const FBehaviorInfo & r)
```

AST · строки 39–42

```
41 Возвращает l.Behavior->GetPriority() < r.Behavior->GetPriority()
```

<a id="sym-1446215"></a>

## UInputBehaviorSet::UInputBehaviorSet

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 63 · prototype

```
UInputBehaviorSet::UInputBehaviorSet()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444402)

<a id="sym-1446216"></a>

## UInputBehaviorSet::~UInputBehaviorSet

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 64 · prototype

```
UInputBehaviorSet::~UInputBehaviorSet()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444403)

<a id="sym-1446217"></a>

## UInputBehaviorSet::IsEmpty

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 72 · prototype

```
bool UInputBehaviorSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444404)

Комментарий исходника

```
@return true if there are no Behaviors in set
```

<a id="sym-1446218"></a>

## UInputBehaviorSet::Add

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 80 · prototype

```
void UInputBehaviorSet::Add(UInputBehavior * Behavior,void * Source=nullptr,const FString & GroupName="")
```

[Разбор связанной реализации](symbols-1445.md#sym-1444405)

Комментарий исходника

```
Add a Behavior to the set
@param Behavior Behavior to add to set
@param Source pointer to owning object, used only to identify Behavior later
@param GroupName string identifier for this Behavior or group of Behaviors
```

<a id="sym-1446219"></a>

## UInputBehaviorSet::Add

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 88 · prototype

```
void UInputBehaviorSet::Add(const UInputBehaviorSet * OtherSet,void * NewSource=nullptr,const FString & NewGroupName="")
```

[Разбор связанной реализации](symbols-1445.md#sym-1444406)

Комментарий исходника

```
Merge another BehaviorSet into this Set
@param OtherSet Set of Behaviors to add to this Set
@param Source pointer to owning object, used only to identify Behavior later. If nullptr, source is copied from other Set.
@param NewGroupName string identifier for this Behavior or group of Behaviors. If empty string, group is copied from other Set.
```

<a id="sym-1446220"></a>

## UInputBehaviorSet::Remove

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 95 · prototype

```
bool UInputBehaviorSet::Remove(UInputBehavior * Behavior)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444407)

Комментарий исходника

```
Remove a Behavior from the Set
@param Behavior Behavior to remove
@return true if Behavior was found and removed
```

<a id="sym-1446221"></a>

## UInputBehaviorSet::RemoveByGroup

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 101 · prototype

```
bool UInputBehaviorSet::RemoveByGroup(const FString & GroupName)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444409)

Комментарий исходника

```
Remove a group of Behaviors from the Set
@param GroupName name of group, all Behaviors that were added with this GroupName are removed
@return true if any Behaviors were found and removed
```

<a id="sym-1446222"></a>

## UInputBehaviorSet::RemoveBySource

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 107 · prototype

```
bool UInputBehaviorSet::RemoveBySource(void * Source)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444411)

Комментарий исходника

```
Remove a group of Behaviors from the Set
@param Source source object pointer, all Behaviors that were added with this Source pointer are removed.
@return true if any Behaviors were found and removed
```

<a id="sym-1446223"></a>

## UInputBehaviorSet::RemoveAll

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 111 · prototype

```
void UInputBehaviorSet::RemoveAll()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444413)

Комментарий исходника

```
Remove all Behaviors from the set
```

<a id="sym-1446224"></a>

## UInputBehaviorSet::CollectWantsCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 124 · prototype

```
void UInputBehaviorSet::CollectWantsCapture(const FInputDeviceState & InputState,TArray<FInputCaptureRequest> & ResultOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444414)

Комментарий исходника

```
Call UInputBehavior::WantsCapture() on each valid Behavior and collect up the requests that indicated a Capture was desired.
@param InputState current input device state information
@param ResultOut returned set of non-Ignoring FInputCaptureRequests returned by Behaviors
```

<a id="sym-1446225"></a>

## UInputBehaviorSet::CollectWantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 131 · prototype

```
void UInputBehaviorSet::CollectWantsHoverCapture(const FInputDeviceState & InputState,TArray<FInputCaptureRequest> & ResultOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444415)

Комментарий исходника

```
Call UInputBehavior::WantsCapture() on each valid Behavior and collect up the requests that indicated a Capture was desired.
@param InputState current input device state information
@param ResultOut returned set of non-Ignoring FInputCaptureRequests returned by Behaviors
```

<a id="sym-1446226"></a>

## UInputBehaviorSet::CollectWantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 136 · prototype

```
void UInputBehaviorSet::CollectWantsForceEndCapture(TArray<UInputBehavior * > & ResultOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444416)

Комментарий исходника

```
Call UInputBehavior::WantsForceEndCapture on each valid Behavior and collect up the requests that indicated that a ForceEndCapture was desired.
```

<a id="sym-1446227"></a>

## UInputBehaviorSet::BehaviorsModified

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 148 · prototype

```
void UInputBehaviorSet::BehaviorsModified()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444417)

Комментарий исходника

```
called internally when Behaviors list is updated, to re-sort by Priority, etc (@todo: and emit change event)
```

<a id="sym-1446228"></a>

## UInputBehaviorSet::SupportsInputType

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 152 · function

```
bool UInputBehaviorSet::SupportsInputType(UInputBehavior * Behavior,const FInputDeviceState & InputState)
```

AST · строки 152–155

```
154 Возвращает (Behavior->GetSupportedDevices() & InputState.InputDevice) != EInputDevices::None
```

<a id="sym-1446229"></a>

## IInputBehaviorSource::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 184 · prototype

```
const UInputBehaviorSet * IInputBehaviorSource::GetInputBehaviors() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446230"></a>

## ULocalInputBehaviorSource::__anon499670540102

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 200 · function

```
ULocalInputBehaviorSource::__anon499670540102()
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает nullptr
```

<a id="sym-1446231"></a>

## ULocalInputBehaviorSource::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Public/InputBehaviorSet.h, строка 203 · function

```
const UInputBehaviorSet * ULocalInputBehaviorSource::GetInputBehaviors() const
```

Возвращает результат GetInputBehaviorsFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает GetInputBehaviorsFunc()
```

<a id="sym-1446232"></a>

## UInputRouter::UInputRouter

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 45 · prototype

```
UInputRouter::UInputRouter()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444419)

<a id="sym-1446233"></a>

## UInputRouter::Initialize

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 48 · prototype

```
void UInputRouter::Initialize(IToolsContextTransactionsAPI * TransactionsAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444420)

Комментарий исходника

```
Initialize the InputRouter with the necessary Context-level state. UInteractiveToolsContext calls this, you should not.
```

<a id="sym-1446234"></a>

## UInputRouter::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 51 · prototype

```
void UInputRouter::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444421)

Комментарий исходника

```
Shutdown the InputRouter. Called by UInteractiveToolsContext.
```

<a id="sym-1446235"></a>

## UInputRouter::RegisterSource

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 55 · prototype

```
void UInputRouter::RegisterSource(IInputBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444422)

Комментарий исходника

```
Add a new behavior Source. Behaviors from this source will be added to the active behavior set.
```

<a id="sym-1446236"></a>

## UInputRouter::DeregisterSource

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 58 · prototype

```
void UInputRouter::DeregisterSource(IInputBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444423)

Комментарий исходника

```
Remove Behaviors from this Source from the active set
```

<a id="sym-1446237"></a>

## UInputRouter::PostInputEvent

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 61 · prototype

```
bool UInputRouter::PostInputEvent(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444424)

Комментарий исходника

```
Insert a new input event which is used to check for new captures, or forwarded to active capture
```

<a id="sym-1446238"></a>

## UInputRouter::HasActiveMouseCapture

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 64 · prototype

```
bool UInputRouter::HasActiveMouseCapture() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444430)

Комментарий исходника

```
Returns true if there is an active mouse capture
```

<a id="sym-1446239"></a>

## UInputRouter::PostHoverInputEvent

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 69 · prototype

```
void UInputRouter::PostHoverInputEvent(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444429)

Комментарий исходника

```
Insert a new hover input event which is forwarded to all hover-enabled Behaviors
```

<a id="sym-1446240"></a>

## UInputRouter::ForceTerminateSource

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 72 · prototype

```
void UInputRouter::ForceTerminateSource(IInputBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444438)

Комментарий исходника

```
If this Behavior is capturing, call ForceEndCapture() to notify that we are taking capture away
```

<a id="sym-1446241"></a>

## UInputRouter::ForceTerminateAll

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 75 · prototype

```
void UInputRouter::ForceTerminateAll()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444437)

Комментарий исходника

```
Terminate any active captures and end all hovers
```

<a id="sym-1446242"></a>

## UInputRouter::PostInputEvent_Keyboard

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 106 · prototype

```
void UInputRouter::PostInputEvent_Keyboard(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444425)

<a id="sym-1446243"></a>

## UInputRouter::CheckForKeyboardCaptures

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 107 · prototype

```
void UInputRouter::CheckForKeyboardCaptures(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444426)

<a id="sym-1446244"></a>

## UInputRouter::HandleCapturedKeyboardInput

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 108 · prototype

```
void UInputRouter::HandleCapturedKeyboardInput(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444427)

<a id="sym-1446245"></a>

## UInputRouter::PostInputEvent_Mouse

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 110 · prototype

```
void UInputRouter::PostInputEvent_Mouse(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444428)

<a id="sym-1446246"></a>

## UInputRouter::CheckForMouseCaptures

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 111 · prototype

```
void UInputRouter::CheckForMouseCaptures(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444431)

<a id="sym-1446247"></a>

## UInputRouter::HandleCapturedMouseInput

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 112 · prototype

```
void UInputRouter::HandleCapturedMouseInput(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444432)

<a id="sym-1446248"></a>

## UInputRouter::TerminateHover

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 123 · prototype

```
void UInputRouter::TerminateHover(EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444433)

<a id="sym-1446249"></a>

## UInputRouter::ProcessMouseHover

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 124 · prototype

```
bool UInputRouter::ProcessMouseHover(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444436)

<a id="sym-1446250"></a>

## UInputRouter::UpdateExistingHoverCaptureIfPresent

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 125 · prototype

```
bool UInputRouter::UpdateExistingHoverCaptureIfPresent(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444434)

<a id="sym-1446251"></a>

## UInputRouter::OnApplicationFocusChanged

Source/Runtime/InteractiveToolsFramework/Public/InputRouter.h, строка 126 · prototype

```
void UInputRouter::OnApplicationFocusChanged(bool bInIsFocused)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444435)

<a id="sym-1446252"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 42 · prototype

```
ENUM_CLASS_FLAGS(EInputDevices)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1446253"></a>

## FInputRayHit::SetHitObject

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 89 · function

```
void FInputRayHit::SetHitObject(UObject * InHitObject)
```

AST · строки 89–93

```
91 Записывает в HitObject значение InHitObject
92 Записывает в HitOwner значение InHitObject
```

<a id="sym-1446254"></a>

## FInputRayHit::FInputRayHit

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 95 · function

```
FInputRayHit::FInputRayHit()
```

AST · строки 95–104

```
97 Записывает в bHit значение false
98 Записывает в HitDepth значение (double)TNumericLimits<float>::Max()
99 Записывает в HitNormal значение FVector(0, 0, 1)
100 Записывает в bHasHitNormal значение false
101 Записывает в HitIdentifier значение 0
102 Записывает в HitOwner значение nullptr
103 Записывает в HitObject значение nullptr
```

<a id="sym-1446255"></a>

## FInputRayHit::FInputRayHit

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 106 · function

```
FInputRayHit::FInputRayHit(double HitDepthIn)
```

AST · строки 106–115

```
108 Записывает в bHit значение true
109 Записывает в HitDepth значение HitDepthIn
110 Записывает в HitNormal значение FVector(0, 0, 1)
111 Записывает в bHasHitNormal значение false
112 Записывает в HitIdentifier значение 0
113 Записывает в HitOwner значение nullptr
114 Записывает в HitObject значение nullptr
```

<a id="sym-1446256"></a>

## FInputRayHit::FInputRayHit

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 117 · function

```
FInputRayHit::FInputRayHit(double HitDepthIn,const FVector & HitNormalIn)
```

AST · строки 117–126

```
119 Записывает в bHit значение true
120 Записывает в HitDepth значение HitDepthIn
121 Записывает в HitNormal значение HitNormalIn
122 Записывает в bHasHitNormal значение true
123 Записывает в HitIdentifier значение 0
124 Записывает в HitOwner значение nullptr
125 Записывает в HitObject значение nullptr
```

<a id="sym-1446257"></a>

## FDeviceButtonState::FDeviceButtonState

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 167 · function

```
FDeviceButtonState::FDeviceButtonState()
```

AST · строки 167–171

```
169 Записывает в Button значение FKey()
170 Записывает в bPressed значение bDown = bReleased = bDoubleClicked = false
```

<a id="sym-1446258"></a>

## FDeviceButtonState::FDeviceButtonState

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 173 · function

```
FDeviceButtonState::FDeviceButtonState(const FKey & ButtonIn)
```

AST · строки 173–177

```
175 Записывает в Button значение ButtonIn
176 Записывает в bPressed значение bDown = bReleased = bDoubleClicked = false
```

<a id="sym-1446259"></a>

## FDeviceButtonState::SetStates

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 180 · function

```
void FDeviceButtonState::SetStates(bool bPressedIn,bool bDownIn,bool bReleasedIn,bool bDoubleClickedIn=false)
```

AST · строки 180–186

```
182 Записывает в bPressed значение bPressedIn
183 Записывает в bDown значение bDownIn
184 Записывает в bReleased значение bReleasedIn
185 Записывает в bDoubleClicked значение bDoubleClickedIn
```

<a id="sym-1446260"></a>

## FDeviceButtonState::IsValid

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 188 · function

```
bool FDeviceButtonState::IsValid() const
```

Возвращает результат Button.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Button.IsValid()
```

<a id="sym-1446261"></a>

## FMouseInputDeviceState::FMouseInputDeviceState

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 260 · function

```
FMouseInputDeviceState::FMouseInputDeviceState()
```

AST · строки 260–272

```
262 Записывает в Left значение FDeviceButtonState(EKeys::LeftMouseButton)
263 Записывает в Middle значение FDeviceButtonState(EKeys::MiddleMouseButton)
264 Записывает в Right значение FDeviceButtonState(EKeys::RightMouseButton)
265 Записывает в WheelDelta значение false
266 Записывает в Position2D значение FVector2D::ZeroVector
267 Записывает в Delta2D значение FVector2D::ZeroVector
268 Записывает в WorldRay значение FRay()
269 Записывает в UnboundedPosition2D значение FVector2D::ZeroVector
270 Записывает в UnboundedMouseDelta2D значение FVector2D::ZeroVector
271 Записывает в UnboundedWorldRay значение FRay()
```

<a id="sym-1446262"></a>

## FInputDeviceState::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 288 · prototype

```
FInputDeviceState::DECLARE_DELEGATE_RetVal_OneParam(FDeviceButtonState,FGetDeviceButtonState,const FKey &)
```

Явное объявление · строки 288–288

```
Объявляет одноадресный делегат. Аргументы объявления — (FDeviceButtonState,FGetDeviceButtonState,const FKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1446263"></a>

## FInputDeviceState::FInputDeviceState

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 322 · function

```
FInputDeviceState::FInputDeviceState()
```

AST · строки 322–328

```
324 Записывает в InputDevice значение EInputDevices::None
325 Записывает в bShiftKeyDown значение bAltKeyDown = bCtrlKeyDown = bCmdKeyDown = false
326 Записывает в Keyboard значение FKeyboardInputDeviceState()
327 Записывает в Mouse значение FMouseInputDeviceState()
```

<a id="sym-1446264"></a>

## FInputDeviceState::SetModifierKeyStates

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 331 · function

```
void FInputDeviceState::SetModifierKeyStates(bool bShiftDown,bool bAltDown,bool bCtrlDown,bool bCmdDown)
```

AST · строки 331–337

```
333 Записывает в bShiftKeyDown значение bShiftDown
334 Записывает в bAltKeyDown значение bAltDown
335 Записывает в bCtrlKeyDown значение bCtrlDown
336 Записывает в bCmdKeyDown значение bCmdDown
```

<a id="sym-1446265"></a>

## FInputDeviceState::IsFromDevice

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 343 · function

```
bool FInputDeviceState::IsFromDevice(EInputDevices DeviceType) const
```

AST · строки 343–346

```
345 Возвращает ((InputDevice & DeviceType) != EInputDevices::None)
```

<a id="sym-1446266"></a>

## FInputDeviceState::GetButtonState

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 350 · prototype

```
FInputDeviceState::GetButtonState(const FKey & Key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1446267"></a>

## FInputDeviceState::IsShiftKeyDown

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 362 · function

```
PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS bool FInputDeviceState::IsShiftKeyDown(const FInputDeviceState & InputState)
```

AST · строки 362–365

```
364 Возвращает InputState.bShiftKeyDown
```

<a id="sym-1446268"></a>

## FInputDeviceState::IsCtrlKeyDown

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 368 · function

```
bool FInputDeviceState::IsCtrlKeyDown(const FInputDeviceState & InputState)
```

AST · строки 368–371

```
370 Возвращает InputState.bCtrlKeyDown
```

<a id="sym-1446269"></a>

## FInputDeviceState::IsAltKeyDown

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 374 · function

```
bool FInputDeviceState::IsAltKeyDown(const FInputDeviceState & InputState)
```

AST · строки 374–377

```
376 Возвращает InputState.bAltKeyDown
```

<a id="sym-1446270"></a>

## FInputDeviceState::IsCmdKeyDown

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 380 · function

```
bool FInputDeviceState::IsCmdKeyDown(const FInputDeviceState & InputState)
```

AST · строки 380–383

```
382 Возвращает InputState.bCmdKeyDown
```

<a id="sym-1446271"></a>

## FInputDeviceRay::FInputDeviceRay

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 412 · function

```
FInputDeviceRay::FInputDeviceRay()
```

AST · строки 412–417

```
414 Записывает в WorldRay значение FRay()
415 Записывает в bHas2D значение false
416 Записывает в ScreenPosition значение FVector2D(0, 0)
```

<a id="sym-1446272"></a>

## FInputDeviceRay::FInputDeviceRay

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 419 · function

```
FInputDeviceRay::FInputDeviceRay(const FRay & WorldRayIn)
```

AST · строки 419–424

```
421 Записывает в WorldRay значение WorldRayIn
422 Записывает в bHas2D значение false
423 Записывает в ScreenPosition значение FVector2D(0, 0)
```

<a id="sym-1446273"></a>

## FInputDeviceRay::FInputDeviceRay

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 426 · function

```
FInputDeviceRay::FInputDeviceRay(const FRay & WorldRayIn,const FVector2D & ScreenPositionIn)
```

AST · строки 426–431

```
428 Записывает в WorldRay значение WorldRayIn
429 Записывает в bHas2D значение true
430 Записывает в ScreenPosition значение ScreenPositionIn
```

<a id="sym-1446274"></a>

## FInputDeviceRay::FInputDeviceRay

Source/Runtime/InteractiveToolsFramework/Public/InputState.h, строка 433 · function

```
FInputDeviceRay::FInputDeviceRay(const FInputDeviceState & Input)
```

AST · строки 433–448

```
435 Если (Input.IsFromDevice(EInputDevices::Mouse))
437   Записывает в WorldRay значение Input.Mouse.WorldRay
438   Записывает в bHas2D значение true
439   Записывает в ScreenPosition значение Input.Mouse.Position2D
441 Иначе
443   Вызывает ensure(false)
444   Записывает в WorldRay значение FRay(FVector::ZeroVector, FVector(0, 0, 1), true)
445   Записывает в ScreenPosition значение FVector2D(0, 0)
446   Записывает в bHas2D значение false
```

<a id="sym-1446275"></a>

## UInteractionMechanic::UInteractionMechanic

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 34 · prototype

```
UInteractionMechanic::UInteractionMechanic()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444441)

<a id="sym-1446276"></a>

## UInteractionMechanic::Setup

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 39 · prototype

```
void UInteractionMechanic::Setup(UInteractiveTool * ParentTool)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444442)

Комментарий исходника

```
Called to initialize the InteractionMechanic
```

<a id="sym-1446277"></a>

## UInteractionMechanic::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 44 · prototype

```
void UInteractionMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444443)

Комментарий исходника

```
Called to clean up the InteractionMechanic
```

<a id="sym-1446278"></a>

## UInteractionMechanic::Render

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 50 · prototype

```
void UInteractionMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444444)

Комментарий исходника

```
Allow the Mechanic to do any custom drawing (ie via PDI/RHI)
@param RenderAPI Abstraction that provides access to Rendering in the current ToolsContext
```

<a id="sym-1446279"></a>

## UInteractionMechanic::Tick

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 55 · prototype

```
void UInteractionMechanic::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444445)

Комментарий исходника

```
ALlow the Mechanic to Tick
```

<a id="sym-1446280"></a>

## UInteractionMechanic::GetParentTool

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 60 · prototype

```
UInteractiveTool * UInteractionMechanic::GetParentTool() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444446)

<a id="sym-1446281"></a>

## UInteractionMechanic::AddToolPropertySource

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 66 · prototype

```
void UInteractionMechanic::AddToolPropertySource(UInteractiveToolPropertySet * PropertySet)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444447)

Комментарий исходника

```
Add a PropertySet object for this Mechanic to parent Tool
@param PropertySet Property Set object to add
```

<a id="sym-1446282"></a>

## UInteractionMechanic::SetToolPropertySourceEnabled

Source/Runtime/InteractiveToolsFramework/Public/InteractionMechanic.h, строка 69 · prototype

```
bool UInteractionMechanic::SetToolPropertySourceEnabled(UInteractiveToolPropertySet * PropertySet,bool bEnabled)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444448)

Комментарий исходника

```
Enable/Disable a PropertySet object for the parent tool.
```

<a id="sym-1446283"></a>

## UInteractiveCommandArguments::SetTransactionsAPI

Source/Runtime/InteractiveToolsFramework/Public/InteractiveCommand.h, строка 23 · function

```
void UInteractiveCommandArguments::SetTransactionsAPI(IToolsContextTransactionsAPI * TransactionsAPIIn)
```

Выполняет присваивание TransactionsAPI из TransactionsAPIIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в TransactionsAPI значение TransactionsAPIIn
```

<a id="sym-1446284"></a>

## UInteractiveCommandArguments::HasTransactionsAPI

Source/Runtime/InteractiveToolsFramework/Public/InteractiveCommand.h, строка 24 · function

```
bool UInteractiveCommandArguments::HasTransactionsAPI() const
```

Результат определяет оператор != для левого операнда TransactionsAPI и правого операнда nullptr.

AST · строки 24–24

```
24 Возвращает TransactionsAPI != nullptr
```

<a id="sym-1446285"></a>

## UInteractiveCommandArguments::GetTransactionsAPI

Source/Runtime/InteractiveToolsFramework/Public/InteractiveCommand.h, строка 25 · function

```
IToolsContextTransactionsAPI * UInteractiveCommandArguments::GetTransactionsAPI() const
```

AST · строки 25–25

```
25 Возвращает TransactionsAPI
```

<a id="sym-1446286"></a>

## UInteractiveCommand::GetCommandShortString

Source/Runtime/InteractiveToolsFramework/Public/InteractiveCommand.h, строка 61 · function

```
FText UInteractiveCommand::GetCommandShortString() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FText()
```

<a id="sym-1446287"></a>

## UInteractiveCommand::CanExecuteCommand

Source/Runtime/InteractiveToolsFramework/Public/InteractiveCommand.h, строка 69 · function

```
bool UInteractiveCommand::CanExecuteCommand(UInteractiveCommandArguments * Arguments)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-1446288"></a>

## UInteractiveCommand::ExecuteCommand

Source/Runtime/InteractiveToolsFramework/Public/InteractiveCommand.h, строка 78 · function

```
void UInteractiveCommand::ExecuteCommand(UInteractiveCommandArguments * Arguments,UInteractiveCommandResult ** Result=nullptr)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1446289"></a>

## UInteractiveGizmo::UInteractiveGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 33 · prototype

```
UInteractiveGizmo::UInteractiveGizmo()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444449)

<a id="sym-1446290"></a>

## UInteractiveGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 38 · prototype

```
void UInteractiveGizmo::Setup()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444450)

Комментарий исходника

```
Called by GizmoManager to initialize the Gizmo *after* GizmoBuilder::BuildGizmo() has been called
```

<a id="sym-1446291"></a>

## UInteractiveGizmo::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 43 · prototype

```
void UInteractiveGizmo::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444451)

Комментарий исходника

```
Called by GizmoManager to shut down the Gizmo
```

<a id="sym-1446292"></a>

## UInteractiveGizmo::Render

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 49 · prototype

```
void UInteractiveGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444452)

Комментарий исходника

```
Allow the Gizmo to do any custom drawing (ie via PDI/RHI)
@param RenderAPI Abstraction that provides access to Rendering in the current ToolsContext
```

<a id="sym-1446293"></a>

## UInteractiveGizmo::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 56 · prototype

```
void UInteractiveGizmo::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444453)

Комментарий исходника

```
Allow the Gizmo to do any custom screen space drawing
@param Canvas the FCanvas to use to do the drawing
@param RenderAPI Abstraction that provides access to Rendering in the current ToolsContext
```

<a id="sym-1446294"></a>

## UInteractiveGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 62 · prototype

```
void UInteractiveGizmo::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444457)

Комментарий исходника

```
Allow the Gizmo to do any necessary processing on Tick
@param DeltaTime the time delta since last tick
```

<a id="sym-1446295"></a>

## UInteractiveGizmo::GetGizmoManager

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 69 · prototype

```
UInteractiveGizmoManager * UInteractiveGizmo::GetGizmoManager() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444458)

Комментарий исходника

```
@return GizmoManager that owns this Gizmo
```

<a id="sym-1446296"></a>

## UInteractiveGizmo::AddInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 81 · prototype

```
void UInteractiveGizmo::AddInputBehavior(UInputBehavior * Behavior)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444454)

Комментарий исходника

```
Add an input behavior for this Gizmo
@param Behavior behavior to add
```

<a id="sym-1446297"></a>

## UInteractiveGizmo::RemoveInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 87 · prototype

```
void UInteractiveGizmo::RemoveInputBehavior(UInputBehavior * Behavior)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444455)

Комментарий исходника

```
Remove an input behavior from this Gizmo
@param Behavior behavior to add
```

<a id="sym-1446298"></a>

## UInteractiveGizmo::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 92 · prototype

```
const UInputBehaviorSet * UInteractiveGizmo::GetInputBehaviors() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444456)

Комментарий исходника

```
@return Current input behavior set.
```

<a id="sym-1446299"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmo.h, строка 151 · prototype

```
ENUM_CLASS_FLAGS(ETransformGizmoSubElements)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1446300"></a>

## UInteractiveGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoBuilder.h, строка 29 · function

```
UInteractiveGizmo * UInteractiveGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 29–33

```
31 Вызывает unimplemented()
32 Возвращает nullptr
```

<a id="sym-1446301"></a>

## UInteractiveGizmoManager::UInteractiveGizmoManager

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 46 · prototype

```
UInteractiveGizmoManager::UInteractiveGizmoManager()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444459)

<a id="sym-1446302"></a>

## UInteractiveGizmoManager::Initialize

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 49 · prototype

```
void UInteractiveGizmoManager::Initialize(IToolsContextQueriesAPI * QueriesAPI,IToolsContextTransactionsAPI * TransactionsAPI,UInputRouter * InputRouter)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444460)

Комментарий исходника

```
Initialize the GizmoManager with the necessary Context-level state. UInteractiveToolsContext calls this, you should not.
```

<a id="sym-1446303"></a>

## UInteractiveGizmoManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 52 · prototype

```
void UInteractiveGizmoManager::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444461)

Комментарий исходника

```
Shutdown the GizmoManager. Called by UInteractiveToolsContext.
```

<a id="sym-1446304"></a>

## UInteractiveGizmoManager::RegisterGizmoType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 65 · prototype

```
void UInteractiveGizmoManager::RegisterGizmoType(const FString & BuilderIdentifier,UInteractiveGizmoBuilder * Builder)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444462)

Комментарий исходника

```
Register a new GizmoBuilder
@param BuilderIdentifier string used to identify this Builder
@param Builder new GizmoBuilder instance
```

<a id="sym-1446305"></a>

## UInteractiveGizmoManager::DeregisterGizmoType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 72 · prototype

```
bool UInteractiveGizmoManager::DeregisterGizmoType(const FString & BuilderIdentifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444463)

Комментарий исходника

```
Remove a GizmoBuilder from the set of known GizmoBuilders
@param BuilderIdentifier identification string that was passed to RegisterGizmoType()
@return true if Builder was found and deregistered
```

<a id="sym-1446306"></a>

## UInteractiveGizmoManager::CreateGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 83 · prototype

```
UInteractiveGizmo * UInteractiveGizmoManager::CreateGizmo(const FString & BuilderIdentifier,const FString & InstanceIdentifier=FString (),void * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444464)

Комментарий исходника

```
Try to activate a new Gizmo instance
@param BuilderIdentifier string used to identify Builder that should be called
@param InstanceIdentifier optional client-defined string that can be used to locate this instance (must be unique across all Gizmos)
@param Owner void pointer to whatever "owns" this Gizmo. Allows Gizmo to later be deleted using DestroyAllGizmosByOwner()
@return new Gizmo instance that has been created and initialized
```

<a id="sym-1446307"></a>

## UInteractiveGizmoManager::CreateGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 94 · function

```
GizmoType * UInteractiveGizmoManager::CreateGizmo(const FString & BuilderIdentifier,const FString & InstanceIdentifier=FString (),void * Owner=nullptr)
```

AST · строки 94–98

```
96 Объявляет — UInteractiveGizmo* NewGizmo = CreateGizmo(BuilderIdentifier, InstanceIdentifier, Owner);
97 Возвращает CastChecked<GizmoType>(NewGizmo)
```

<a id="sym-1446308"></a>

## UInteractiveGizmoManager::DestroyGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 106 · prototype

```
bool UInteractiveGizmoManager::DestroyGizmo(UInteractiveGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444465)

Комментарий исходника

```
Shutdown and remove a Gizmo
@param Gizmo the Gizmo to shutdown and remove
@return true if the Gizmo was found and removed
```

<a id="sym-1446309"></a>

## UInteractiveGizmoManager::DestroyAllGizmosOfType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 112 · prototype

```
void UInteractiveGizmoManager::DestroyAllGizmosOfType(const FString & BuilderIdentifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444468)

Комментарий исходника

```
Destroy all Gizmos that were created by the identified GizmoBuilder
@param BuilderIdentifier the Builder string registered with RegisterGizmoType
```

<a id="sym-1446310"></a>

## UInteractiveGizmoManager::DestroyAllGizmosByOwner

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 118 · prototype

```
void UInteractiveGizmoManager::DestroyAllGizmosByOwner(void * Owner)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444469)

Комментарий исходника

```
Destroy all Gizmos that are owned by the given pointer
@param Owner pointer that was passed to CreateGizmo
```

<a id="sym-1446311"></a>

## UInteractiveGizmoManager::FindAllGizmosOfType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 126 · prototype

```
TArray<UInteractiveGizmo * > UInteractiveGizmoManager::FindAllGizmosOfType(const FString & BuilderIdentifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444467)

Комментарий исходника

```
Find all the existing Gizmo instances that were created by the identified GizmoBuilder
@param BuilderIdentifier the Builder string registered with RegisterGizmoType
@return list of found Gizmos
```

<a id="sym-1446312"></a>

## UInteractiveGizmoManager::FindGizmoByInstanceIdentifier

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 133 · prototype

```
UInteractiveGizmo * UInteractiveGizmoManager::FindGizmoByInstanceIdentifier(const FString & Identifier) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444470)

Комментарий исходника

```
Find the Gizmo that was created with the given instance identifier
@param Identifier the InstanceIdentifier that was passed to CreateGizmo()
@return the found Gizmo, or null
```

<a id="sym-1446313"></a>

## UInteractiveGizmoManager::DisplayMessage

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 143 · prototype

```
void UInteractiveGizmoManager::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444474)

Комментарий исходника

```
Post a message via the Transactions API
```

<a id="sym-1446314"></a>

## UInteractiveGizmoManager::PostInvalidation

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 146 · prototype

```
void UInteractiveGizmoManager::PostInvalidation()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444475)

Комментарий исходника

```
Request an Invalidation via the Transactions API (ie to cause a repaint, etc)
```

<a id="sym-1446315"></a>

## UInteractiveGizmoManager::BeginUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 152 · prototype

```
void UInteractiveGizmoManager::BeginUndoTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444476)

Комментарий исходника

```
Request that the Context open a Transaction, whatever that means to the current Context
@param Description text description of this transaction (this is the string that appears on undo/redo in the UE Editor)
```

<a id="sym-1446316"></a>

## UInteractiveGizmoManager::EndUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 155 · prototype

```
void UInteractiveGizmoManager::EndUndoTransaction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444477)

Комментарий исходника

```
Request that the Context close and commit the open Transaction
```

<a id="sym-1446317"></a>

## UInteractiveGizmoManager::CancelUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 158 · prototype

```
void UInteractiveGizmoManager::CancelUndoTransaction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444478)

Комментарий исходника

```
Request that the Context cancel and revert the open Transaction
```

<a id="sym-1446318"></a>

## UInteractiveGizmoManager::EmitObjectChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 166 · prototype

```
void UInteractiveGizmoManager::EmitObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444479)

Комментарий исходника

```
Forward an FChange object to the Context
@param TargetObject the object that the FChange applies to
@param Change the change object that the Context should insert into the transaction history
@param Description text description of this change (this is the string that appears on undo/redo in the UE Editor)
```

<a id="sym-1446319"></a>

## UInteractiveGizmoManager::Tick

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 174 · prototype

```
void UInteractiveGizmoManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444471)

Комментарий исходника

```
Tick any active Gizmos. Called by UInteractiveToolsContext
```

<a id="sym-1446320"></a>

## UInteractiveGizmoManager::Render

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 177 · prototype

```
void UInteractiveGizmoManager::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444472)

Комментарий исходника

```
Render any active Gizmos. Called by UInteractiveToolsContext.
```

<a id="sym-1446321"></a>

## UInteractiveGizmoManager::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 180 · prototype

```
void UInteractiveGizmoManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444473)

Комментарий исходника

```
Let active Gizmos do screen space drawing.  Called by UInteractiveToolsContext
```

<a id="sym-1446322"></a>

## UInteractiveGizmoManager::GetContextQueriesAPI

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 187 · function

```
IToolsContextQueriesAPI * UInteractiveGizmoManager::GetContextQueriesAPI()
```

AST · строки 187–187

```
187 Возвращает QueriesAPI
```

<a id="sym-1446323"></a>

## UInteractiveGizmoManager::GetContextObjectStore

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 192 · prototype

```
UContextObjectStore * UInteractiveGizmoManager::GetContextObjectStore() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444480)

Комментарий исходника

```
@return the context object store from the owning tools context.
```

<a id="sym-1446324"></a>

## UInteractiveGizmoManager::RegisterDefaultGizmos

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 204 · prototype

```
void UInteractiveGizmoManager::RegisterDefaultGizmos()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444481)

Комментарий исходника

```
Register default gizmo types
```

<a id="sym-1446325"></a>

## UInteractiveGizmoManager::Create3AxisTransformGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 212 · prototype

```
UCombinedTransformGizmo * UInteractiveGizmoManager::Create3AxisTransformGizmo(void * Owner=nullptr,const FString & InstanceIdentifier=FString ())
```

[Разбор связанной реализации](symbols-1445.md#sym-1444482)

Комментарий исходника

```
Activate a new instance of the default 3-axis transformation Gizmo. RegisterDefaultGizmos() must have been called first.
@param Owner optional void pointer to whatever "owns" this Gizmo. Allows Gizmo to later be deleted using DestroyAllGizmosByOwner()
@param InstanceIdentifier optional client-defined *unique* string that can be used to locate this instance
@return new Gizmo instance that has been created and initialized
```

<a id="sym-1446326"></a>

## UInteractiveGizmoManager::CreateCustomTransformGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 221 · prototype

```
UCombinedTransformGizmo * UInteractiveGizmoManager::CreateCustomTransformGizmo(ETransformGizmoSubElements Elements,void * Owner=nullptr,const FString & InstanceIdentifier=FString ())
```

[Разбор связанной реализации](symbols-1445.md#sym-1444483)

Комментарий исходника

```
Activate a new customized instance of the default 3-axis transformation Gizmo, with only certain elements included. RegisterDefaultGizmos() must have been called first.
@param Elements flags that indicate which standard gizmo sub-elements should be included
@param Owner optional void pointer to whatever "owns" this Gizmo. Allows Gizmo to later be deleted using DestroyAllGizmosByOwner()
@param InstanceIdentifier optional client-defined *unique* string that can be used to locate this instance
@return new Gizmo instance that has been created and initialized
```

<a id="sym-1446327"></a>

## UInteractiveGizmoManager::CreateCustomRepositionableTransformGizmo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveGizmoManager.h, строка 223 · prototype

```
UCombinedTransformGizmo * UInteractiveGizmoManager::CreateCustomRepositionableTransformGizmo(ETransformGizmoSubElements Elements,void * Owner=nullptr,const FString & InstanceIdentifier=FString ())
```

[Разбор связанной реализации](symbols-1445.md#sym-1444484)

<a id="sym-1446328"></a>

## FWatchablePropertySet::FPropertyWatcher::~FPropertyWatcher

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 86 · prototype

```
FWatchablePropertySet::FPropertyWatcher::~FPropertyWatcher()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446329"></a>

## FWatchablePropertySet::FPropertyWatcher::CheckAndUpdate

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 87 · prototype

```
void FWatchablePropertySet::FPropertyWatcher::CheckAndUpdate()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446330"></a>

## FWatchablePropertySet::FPropertyWatcher::SilentUpdate

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 88 · prototype

```
void FWatchablePropertySet::FPropertyWatcher::SilentUpdate()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446331"></a>

## FWatchablePropertySet::TPropertyWatcher::CInequalityComparable::Requires

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 106 · prototype

```
decltype(Result=A!=B) FWatchablePropertySet::TPropertyWatcher::CInequalityComparable::Requires(bool & Result,const T & A,const T & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1446332"></a>

## FWatchablePropertySet::TPropertyWatcher::__anonddc450440102

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 121 · function

```
FWatchablePropertySet::TPropertyWatcher::__anonddc450440102()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [&Property]
121 Возвращает Property
```

<a id="sym-1446333"></a>

## FWatchablePropertySet::TPropertyWatcher::__anonddc450440202

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 123 · function

```
FWatchablePropertySet::TPropertyWatcher::__anonddc450440202(const PropType& A, const PropType& B)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Возвращает A != B
```

<a id="sym-1446334"></a>

## FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 118 · function

```
FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher(const PropType & Property,FChangedCallback OnChangedIn)
```

AST · строки 118–124

```
120 Инициализирует — : Cached(), GetValue([&Property]() {return Property; }), OnChanged(MoveTemp(OnChangedIn)), NotEqual([](const PropType& A, const PropType& B) { return A != B; })
124 Пустое тело функции.
```

<a id="sym-1446335"></a>

## FWatchablePropertySet::TPropertyWatcher::__anonddc450440302

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 133 · function

```
FWatchablePropertySet::TPropertyWatcher::__anonddc450440302(const PropType& A, const PropType& B)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — []
133 Возвращает A != B
```

<a id="sym-1446336"></a>

## FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 128 · function

```
FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher(FValueGetter GetValueIn,FChangedCallback OnChangedIn)
```

AST · строки 128–134

```
130 Инициализирует — : Cached(), GetValue(MoveTemp(GetValueIn)), OnChanged(MoveTemp(OnChangedIn)), NotEqual([](const PropType& A, const PropType& B) { return A != B; })
134 Пустое тело функции.
```

<a id="sym-1446337"></a>

## FWatchablePropertySet::TPropertyWatcher::__anonddc450440402

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 140 · function

```
FWatchablePropertySet::TPropertyWatcher::__anonddc450440402()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [&Property]
140 Возвращает Property
```

<a id="sym-1446338"></a>

## FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 136 · function

```
FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher(const PropType & Property,FChangedCallback OnChangedIn,FNotEqualTestFunction NotEqualIn)
```

AST · строки 136–143

```
139 Инициализирует — : Cached(), GetValue([&Property]() {return Property; }), OnChanged(MoveTemp(OnChangedIn)), NotEqual(MoveTemp(NotEqualIn))
143 Пустое тело функции.
```

<a id="sym-1446339"></a>

## FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 145 · function

```
FWatchablePropertySet::TPropertyWatcher::TPropertyWatcher(FValueGetter GetValueIn,FChangedCallback OnChangedIn,FNotEqualTestFunction NotEqualIn)
```

AST · строки 145–152

```
148 Инициализирует — : Cached(), GetValue(MoveTemp(GetValueIn)), OnChanged(MoveTemp(OnChangedIn)), NotEqual(MoveTemp(NotEqualIn))
152 Пустое тело функции.
```

<a id="sym-1446340"></a>

## FWatchablePropertySet::TPropertyWatcher::CheckAndUpdate

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 154 · function

```
void FWatchablePropertySet::TPropertyWatcher::CheckAndUpdate()
```

AST · строки 154–162

```
156 Объявляет — PropType Value = GetValue();
157 Если ((!Cached.IsSet()) || NotEqual(Cached.GetValue(), Value))
159   Записывает в Cached значение Value
160   Вызывает OnChanged(Cached.GetValue())
```

<a id="sym-1446341"></a>

## FWatchablePropertySet::TPropertyWatcher::SilentUpdate

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 164 · function

```
void FWatchablePropertySet::TPropertyWatcher::SilentUpdate()
```

AST · строки 164–167

```
166 Записывает в Cached значение GetValue()
```

<a id="sym-1446342"></a>

## FWatchablePropertySet::FWatchablePropertySet

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 176 · prototype

```
FWatchablePropertySet::FWatchablePropertySet()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446343"></a>

## FWatchablePropertySet::FWatchablePropertySet

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 177 · prototype

```
FWatchablePropertySet::FWatchablePropertySet(const FWatchablePropertySet &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1446344"></a>

## FWatchablePropertySet::operator =

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 178 · prototype

```
FWatchablePropertySet & FWatchablePropertySet::operator =(const FWatchablePropertySet &)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1446345"></a>

## FWatchablePropertySet::CheckAndUpdateWatched

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 180 · function

```
void FWatchablePropertySet::CheckAndUpdateWatched()
```

AST · строки 180–186

```
182 Перебор — for ( auto& PropWatcher : PropertyWatchers )
184   Вызывает PropWatcher->CheckAndUpdate()
```

<a id="sym-1446346"></a>

## FWatchablePropertySet::SilentUpdateWatched

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 187 · function

```
void FWatchablePropertySet::SilentUpdateWatched()
```

AST · строки 187–193

```
189 Перебор — for ( auto& PropWatcher : PropertyWatchers )
191   Вызывает PropWatcher->SilentUpdate()
```

<a id="sym-1446347"></a>

## FWatchablePropertySet::SilentUpdateWatcherAtIndex

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 199 · function

```
void FWatchablePropertySet::SilentUpdateWatcherAtIndex(int32 i)
```

AST · строки 199–203

```
201 Вызывает check(i >= 0 && i < PropertyWatchers.Num())
202 Вызывает PropertyWatchers[i]->SilentUpdate()
```

<a id="sym-1446348"></a>

## FWatchablePropertySet::WatchProperty

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 207 · function

```
int32 FWatchablePropertySet::WatchProperty(const PropType & ValueIn,typename TPropertyWatcher<PropType>::FChangedCallback OnChangedIn)
```

AST · строки 207–211

```
210 Возвращает PropertyWatchers.Emplace(MakeUnique<TPropertyWatcher<PropType>>(ValueIn, OnChangedIn))
```

<a id="sym-1446349"></a>

## FWatchablePropertySet::WatchProperty

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 214 · function

```
int32 FWatchablePropertySet::WatchProperty(typename TPropertyWatcher<PropType>::FValueGetter GetValueIn,typename TPropertyWatcher<PropType>::FChangedCallback OnChangedIn)
```

AST · строки 214–218

```
217 Возвращает PropertyWatchers.Emplace(MakeUnique<TPropertyWatcher<PropType>>(GetValueIn, OnChangedIn))
```

<a id="sym-1446350"></a>

## FWatchablePropertySet::WatchProperty

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 222 · function

```
int32 FWatchablePropertySet::WatchProperty(const PropType & ValueIn,typename TPropertyWatcher<PropType>::FChangedCallback OnChangedIn,typename TPropertyWatcher<PropType>::FNotEqualTestFunction NotEqualsIn)
```

AST · строки 222–227

```
226 Возвращает PropertyWatchers.Emplace(MakeUnique<TPropertyWatcher<PropType>>(ValueIn, OnChangedIn, NotEqualsIn))
```

<a id="sym-1446351"></a>

## FWatchablePropertySet::WatchProperty

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 230 · function

```
int32 FWatchablePropertySet::WatchProperty(typename TPropertyWatcher<PropType>::FValueGetter GetValueIn,typename TPropertyWatcher<PropType>::FChangedCallback OnChangedIn,typename TPropertyWatcher<PropType>::FNotEqualTestFunction NotEqualsIn)
```

AST · строки 230–235

```
234 Возвращает PropertyWatchers.Emplace(MakeUnique<TPropertyWatcher<PropType>>(GetValueIn, OnChangedIn, NotEqualsIn))
```

<a id="sym-1446352"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 242 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FInteractiveToolPropertySetModifiedSignature,UObject *,FProperty *)
```

Явное объявление · строки 242–242

```
Объявляет многоадресный делегат. Аргументы объявления — (FInteractiveToolPropertySetModifiedSignature,UObject *,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1446353"></a>

## UInteractiveToolPropertySet::GetOnModified

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 262 · function

```
FInteractiveToolPropertySetModifiedSignature & UInteractiveToolPropertySet::GetOnModified()
```

Границы Ctags · строки 262–265

```
264 Возвращает OnModified
```

<a id="sym-1446354"></a>

## UInteractiveToolPropertySet::IsPropertySetEnabled

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 268 · function

```
bool UInteractiveToolPropertySet::IsPropertySetEnabled() const
```

AST · строки 268–271

```
270 Возвращает bIsPropertySetEnabled
```

<a id="sym-1446355"></a>

## UInteractiveToolPropertySet::SaveProperties

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 299 · prototype

```
void UInteractiveToolPropertySet::SaveProperties(UInteractiveTool * SaveFromTool,const FString & CacheIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-1445.md#sym-1444503)

Комментарий исходника

```
Save the values of this PropertySet with the given CacheIdentifier.
The Tool parameter is currently ignored.
```

<a id="sym-1446356"></a>

## UInteractiveToolPropertySet::RestoreProperties

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 305 · prototype

```
void UInteractiveToolPropertySet::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-1445.md#sym-1444504)

Комментарий исходника

```
Restore the values of the Property Set with the given CacheIdentifier.
The Tool parameter is currently ignored.
```

<a id="sym-1446357"></a>

## UInteractiveToolPropertySet::SaveRestoreProperties

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 309 · prototype

```
void UInteractiveToolPropertySet::SaveRestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier,bool bSaving)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444505)

Комментарий исходника

```
Utility func used to implement the default Save/RestoreProperties funcs
```

<a id="sym-1446358"></a>

## UInteractiveToolPropertySet::GetDynamicPropertyCache

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 318 · prototype

```
TObjectPtr<UInteractiveToolPropertySet> UInteractiveToolPropertySet::GetDynamicPropertyCache(const FString & CacheIdentifier,bool & bWasCreatedOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444506)

Комментарий исходника

```
GetDynamicPropertyCache return class-internal objects that subclasses can use to save/restore properties.
@param CacheIdentifier multiple versions of the UInteractiveToolPropertySet can be stored, CacheIdentifier indicates which one to use
@param bWasCreatedOut true is returned here if this is the first time the object was seen
@return instance of the current subclass that can be used to save/restore values
```

<a id="sym-1446359"></a>

## UInteractiveToolPropertySet::FindDynamicPropertyCache

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 326 · prototype

```
TObjectPtr<UInteractiveToolPropertySet> UInteractiveToolPropertySet::FindDynamicPropertyCache(const FString & CacheIdentifier) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444507)

Комментарий исходника

```
FindDynamicPropertyCache returns class-internal objects that subclasses can use to save/restore properties, or nullptr if
the cache entry does not exist.
@param CacheIdentifier multiple versions of the UInteractiveToolPropertySet can be stored, CacheIdentifier indicates which one to use
@return instance of the current subclass that can be used to save/restore values, or nullptr if the entry does not exist.
```

<a id="sym-1446360"></a>

## UInteractiveToolPropertySet::FindOrAddDynamicPropertyCache

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 334 · prototype

```
TObjectPtr<UInteractiveToolPropertySet> UInteractiveToolPropertySet::FindOrAddDynamicPropertyCache(const FString & CacheIdentifier) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444508)

Комментарий исходника

```
FindOrAddDynamicPropertyCache returns class-internal objects that subclasses can use to save/restore properties. Creates
a cache entry if one does not yet exist.
@param CacheIdentifier multiple versions of the UInteractiveToolPropertySet can be stored, CacheIdentifier indicates which one to use
@return instance of the current subclass that can be used to save/restore values
```

<a id="sym-1446361"></a>

## UInteractiveToolPropertySet::PostEditChangeProperty

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 343 · prototype

```
void UInteractiveToolPropertySet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444485)

Комментарий исходника

```
Posts a message to the OnModified delegate with the modified FProperty
@warning Please consider listening to OnModified instead of overriding this function
@warning this function is currently only called in Editor (not at runtime)
```

<a id="sym-1446362"></a>

## UInteractiveTool::UInteractiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 385 · prototype

```
UInteractiveTool::UInteractiveTool()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444486)

<a id="sym-1446363"></a>

## UInteractiveTool::Setup

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 390 · prototype

```
void UInteractiveTool::Setup()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444487)

Комментарий исходника

```
Called by ToolManager to initialize the Tool *after* ToolBuilder::BuildTool() has been called
```

<a id="sym-1446364"></a>

## UInteractiveTool::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 396 · prototype

```
void UInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444488)

Комментарий исходника

```
Called by ToolManager to shut down the Tool
@param ShutdownType indicates how the tool should shutdown (ie Accept or Cancel current preview, etc)
```

<a id="sym-1446365"></a>

## UInteractiveTool::Render

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 402 · prototype

```
void UInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444489)

Комментарий исходника

```
Allow the Tool to do any custom drawing (ie via PDI/RHI)
@param RenderAPI Abstraction that provides access to Rendering in the current ToolsContext
```

<a id="sym-1446366"></a>

## UInteractiveTool::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 409 · prototype

```
void UInteractiveTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444490)

Комментарий исходника

```
Allow the Tool to do any custom screen space drawing
@param Canvas the FCanvas to use to do the drawing
@param RenderAPI Abstraction that provides access to Rendering in the current ToolsContext
```

<a id="sym-1446367"></a>

## UInteractiveTool::Tick

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 415 · prototype

```
void UInteractiveTool::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444516)

Комментарий исходника

```
Non overrideable func which does processing and calls the tool's OnTick
@param DeltaTime the time delta since last tick
```

<a id="sym-1446368"></a>

## UInteractiveTool::GetToolManager

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 420 · prototype

```
UInteractiveToolManager * UInteractiveTool::GetToolManager() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444517)

Комментарий исходника

```
@return ToolManager that owns this Tool
```

<a id="sym-1446369"></a>

## UInteractiveTool::HasCancel

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 426 · prototype

```
bool UInteractiveTool::HasCancel() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444512)

Комментарий исходника

```
@return true if this Tool support being Cancelled, ie calling Shutdown(EToolShutdownType::Cancel)
```

<a id="sym-1446370"></a>

## UInteractiveTool::HasAccept

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 431 · prototype

```
bool UInteractiveTool::HasAccept() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444513)

Комментарий исходника

```
@return true if this Tool support being Accepted, ie calling Shutdown(EToolShutdownType::Accept)
```

<a id="sym-1446371"></a>

## UInteractiveTool::CanAccept

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 436 · prototype

```
bool UInteractiveTool::CanAccept() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444514)

Комментарий исходника

```
@return true if this Tool is currently in a state where it can be Accepted. This may be false if for example there was an error in the Tool.
```

<a id="sym-1446372"></a>

## UInteractiveTool::AddInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 450 · prototype

```
void UInteractiveTool::AddInputBehavior(UInputBehavior * Behavior,void * Source=nullptr)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444491)

Комментарий исходника

```
Add an input behavior for this Tool. Typically only effective when called during tool Setup(), as
the behavior set gets submitted to the input router after that call.
@param Behavior behavior to add
@param Source Optional pointer that could be used to identify the behavior for removal later.
```

<a id="sym-1446373"></a>

## UInteractiveTool::RemoveInputBehaviorsBySource

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 458 · prototype

```
void UInteractiveTool::RemoveInputBehaviorsBySource(void * Source)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444492)

Комментарий исходника

```
Remove all input behaviors that had the given source pointer set during their addition.
Typically only effective when called during tool Setup(), as the behavior set gets submitted
to the input router after that call.
@param Source Identifying pointer
```

<a id="sym-1446374"></a>

## UInteractiveTool::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 463 · prototype

```
const UInputBehaviorSet * UInteractiveTool::GetInputBehaviors() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444493)

Комментарий исходника

```
@return Current input behavior set.
```

<a id="sym-1446375"></a>

## UInteractiveTool::GetToolProperties

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 473 · prototype

```
TArray<UObject * > UInteractiveTool::GetToolProperties(bool bEnabledOnly=true) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444502)

Комментарий исходника

```
@return list of property UObjects for this tool (ie to add to a DetailsViewPanel, for example)
```

<a id="sym-1446376"></a>

## UInteractiveTool::DECLARE_MULTICAST_DELEGATE

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 478 · prototype

```
UInteractiveTool::DECLARE_MULTICAST_DELEGATE(OnInteractiveToolPropertySetsModified)
```

Явное объявление · строки 478–478

```
Объявляет многоадресный делегат. Аргументы объявления — (OnInteractiveToolPropertySetsModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1446377"></a>

## UInteractiveTool::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 490 · prototype

```
UInteractiveTool::DECLARE_MULTICAST_DELEGATE_OneParam(OnInteractiveToolPropertyInternallyModified,UObject *)
```

Явное объявление · строки 490–490

```
Объявляет многоадресный делегат. Аргументы объявления — (OnInteractiveToolPropertyInternallyModified,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1446378"></a>

## UInteractiveTool::OnPropertyModified

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 498 · function

```
void UInteractiveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 498–500

```
499 Пустое тело функции.
```

<a id="sym-1446379"></a>

## UInteractiveTool::AddToolPropertySource

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 517 · prototype

```
void UInteractiveTool::AddToolPropertySource(UObject * PropertyObject)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444494)

Комментарий исходника

```
Add a Property object for this Tool
@param Property object to add
```

<a id="sym-1446380"></a>

## UInteractiveTool::AddToolPropertySource

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 523 · prototype

```
void UInteractiveTool::AddToolPropertySource(UInteractiveToolPropertySet * PropertySet)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444495)

Комментарий исходника

```
Add a PropertySet object for this Tool
@param PropertySet Property Set object to add
```

<a id="sym-1446381"></a>

## UInteractiveTool::RemoveToolPropertySource

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 530 · prototype

```
bool UInteractiveTool::RemoveToolPropertySource(UInteractiveToolPropertySet * PropertySet)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444497)

Комментарий исходника

```
Remove a PropertySet object from this Tool. If found, will broadcast OnPropertySetsModified
@param PropertySet property set to remove.
@return true if PropertySet is found and removed
```

<a id="sym-1446382"></a>

## UInteractiveTool::ReplaceToolPropertySource

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 539 · prototype

```
bool UInteractiveTool::ReplaceToolPropertySource(UInteractiveToolPropertySet * CurPropertySet,UInteractiveToolPropertySet * ReplaceWith,bool bSetToEnabled=true)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444498)

Комментарий исходника

```
Replace a PropertySet object on this Tool with another property set. If replaced, will broadcast OnPropertySetsModified
@param CurPropertySet property set to remove
@param ReplaceWith property set to add
@param bSetToEnabled if true, ReplaceWith property set is explicitly enabled (otherwise enable/disable state is unmodified)
@return true if CurPropertySet is found and replaced
```

<a id="sym-1446383"></a>

## UInteractiveTool::SetToolPropertySourceEnabled

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 547 · prototype

```
bool UInteractiveTool::SetToolPropertySourceEnabled(UInteractiveToolPropertySet * PropertySet,bool bEnabled)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444500)

Комментарий исходника

```
Enable/Disable a PropertySet object for this Tool. If found and state was modified, will broadcast OnPropertySetsModified
@param PropertySet Property Set object to modify
@param bEnabled whether to enable or disable
@return true if PropertySet was found
```

<a id="sym-1446384"></a>

## UInteractiveTool::NotifyOfPropertyChangeByTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 555 · prototype

```
void UInteractiveTool::NotifyOfPropertyChangeByTool(UInteractiveToolPropertySet * PropertySet) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444501)

Комментарий исходника

```
Call after changing a propertyset internally in the tool to allow external views of the property
set to update properly. This is meant as an outward notification mechanism, not a way to to
pass along notifications, so don't call this if the property is changed externally (i.e., this
should not usually be called from OnPropertyModified unless the tool adds changes of its own).
```

<a id="sym-1446385"></a>

## UInteractiveTool::UpdateAcceptWarnings

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 570 · prototype

```
void UInteractiveTool::UpdateAcceptWarnings(EAcceptWarning Warning)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444515)

Комментарий исходника

```
Helper function to update a standard warning when we need to explain why "Accept" is disabled
Note that calling this base implementation will clear any unrelated warnings.
Note that this function is not automatically called by the base class.

@param Warning Reason that tool cannot be accepted (or EAcceptWarning::NoWarning if no warning need be displayed)
```

<a id="sym-1446386"></a>

## UInteractiveTool::OnTick

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 584 · function

```
void UInteractiveTool::OnTick(float DeltaTime)
```

Границы Ctags · строки 584–584

```
584 Пустое тело функции.
```

<a id="sym-1446387"></a>

## UInteractiveTool::GetActionSet

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 600 · prototype

```
FInteractiveToolActionSet * UInteractiveTool::GetActionSet()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444510)

Комментарий исходника

```
Get the internal Action Set for this Tool. The action set is created and registered on-demand.
@return pointer to initialized Action set
```

<a id="sym-1446388"></a>

## UInteractiveTool::ExecuteAction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 606 · prototype

```
void UInteractiveTool::ExecuteAction(int32 ActionID)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444511)

Комментарий исходника

```
Request that the Action identified by ActionID be executed.
Default implementation forwards these requests to internal ToolActionSet.
```

<a id="sym-1446389"></a>

## UInteractiveTool::RegisterActions

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 615 · prototype

```
void UInteractiveTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444509)

Комментарий исходника

```
Override this function to register the set of Actions this Tool supports, using FInteractiveToolActionSet::RegisterAction.
Note that for the actions to be triggered, you will also need to add corresponding registration per tool
 -- see Engine\Plugins\Editor\ModelingToolsEditorMode\Source\ModelingToolsEditorMode\Public\ModelingToolsActions.h for examples
```

<a id="sym-1446390"></a>

## UInteractiveTool::GetToolInfo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 636 · function

```
FInteractiveToolInfo UInteractiveTool::GetToolInfo() const
```

AST · строки 636–639

```
638 Возвращает DefaultToolInfo
```

<a id="sym-1446391"></a>

## UInteractiveTool::SetToolInfo

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 644 · function

```
void UInteractiveTool::SetToolInfo(const FInteractiveToolInfo & NewInfo)
```

Выполняет присваивание DefaultToolInfo из NewInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 644–647

```
646 Записывает в DefaultToolInfo значение NewInfo
```

<a id="sym-1446392"></a>

## UInteractiveTool::SetToolDisplayName

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 652 · function

```
void UInteractiveTool::SetToolDisplayName(const FText & NewName)
```

Выполняет присваивание DefaultToolInfo.ToolDisplayName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 652–655

```
654 Записывает в DefaultToolInfo.ToolDisplayName значение NewName
```

<a id="sym-1446393"></a>

## UInteractiveTool::SetToolDisplayMessage

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 660 · function

```
void UInteractiveTool::SetToolDisplayMessage(const FText & NewDisplayMessage)
```

Выполняет присваивание DefaultToolInfo.ToolDisplayMessage из NewDisplayMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 660–663

```
662 Записывает в DefaultToolInfo.ToolDisplayMessage значение NewDisplayMessage
```

<a id="sym-1446394"></a>

## UInteractiveTool::SetToolIcon

Source/Runtime/InteractiveToolsFramework/Public/InteractiveTool.h, строка 668 · function

```
void UInteractiveTool::SetToolIcon(const FSlateBrush * NewIcon)
```

Выполняет присваивание DefaultToolInfo.ToolIcon из NewIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 668–671

```
670 Записывает в DefaultToolInfo.ToolIcon значение NewIcon
```

<a id="sym-1446395"></a>

## FInteractiveToolAction::FInteractiveToolAction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolActionSet.h, строка 76 · function

```
FInteractiveToolAction::FInteractiveToolAction()
```

AST · строки 76–80

```
78 Записывает в ClassType значение nullptr
79 Записывает в ActionID значение 0
```

<a id="sym-1446396"></a>

## FInteractiveToolAction::FInteractiveToolAction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolActionSet.h, строка 82 · function

```
FInteractiveToolAction::FInteractiveToolAction(const UClass * ClassTypeIn,int32 ActionIDIn,const FString & ActionNameIn,const FText & ShortNameIn,const FText & DescriptionIn,EModifierKey::Type DefaultModifiersIn,const FKey & DefaultKeyIn)
```

AST · строки 82–93

```
86 Записывает в ClassType значение ClassTypeIn
87 Записывает в ActionID значение ActionIDIn
88 Записывает в ActionName значение ActionNameIn
89 Записывает в ShortName значение ShortNameIn
90 Записывает в Description значение DescriptionIn
91 Записывает в DefaultModifiers значение DefaultModifiersIn
92 Записывает в DefaultKey значение DefaultKeyIn
```

<a id="sym-1446397"></a>

## FInteractiveToolActionSet::RegisterAction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolActionSet.h, строка 111 · prototype

```
void FInteractiveToolActionSet::RegisterAction(UInteractiveTool * Tool,int32 ActionID,const FString & ActionName,const FText & ShortUIName,const FText & DescriptionText,EModifierKey::Type Modifiers,const FKey & ShortcutKey,TFunction<void ()> ActionFunction,EToolActionKeyRepeatMode KeyRepeatMode=EToolActionKeyRepeatMode::Disabled)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444518)

Комментарий исходника

```
Register an Action with the ActionSet. This function is intended to be called by
UInteractiveTool::RegisterActions() implementations
```

<a id="sym-1446398"></a>

## FInteractiveToolActionSet::FindActionByID

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolActionSet.h, строка 121 · prototype

```
const FInteractiveToolAction * FInteractiveToolActionSet::FindActionByID(int32 ActionID) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444519)

Комментарий исходника

```
Find an existing Action by ID
@return located Action, or nullptr if not found
```

<a id="sym-1446399"></a>

## FInteractiveToolActionSet::CollectActions

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolActionSet.h, строка 126 · prototype

```
void FInteractiveToolActionSet::CollectActions(TArray<FInteractiveToolAction> & OutActions) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444520)

Комментарий исходника

```
Return the internal list of registered Actions by adding to the OutActions array
```

<a id="sym-1446400"></a>

## FInteractiveToolActionSet::ExecuteAction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolActionSet.h, строка 131 · prototype

```
void FInteractiveToolActionSet::ExecuteAction(int32 ActionID) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444521)

Комментарий исходника

```
Execute the action identified by ActionID
```

<a id="sym-1446401"></a>

## UInteractiveToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolBuilder.h, строка 38 · function

```
bool UInteractiveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–42

```
40 Вызывает check(false)
41 Возвращает false
```

<a id="sym-1446402"></a>

## UInteractiveToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolBuilder.h, строка 49 · function

```
UInteractiveTool * UInteractiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 49–53

```
51 Вызывает check(false)
52 Возвращает nullptr
```

<a id="sym-1446403"></a>

## UInteractiveToolBuilder::PostBuildTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolBuilder.h, строка 62 · function

```
void UInteractiveToolBuilder::PostBuildTool(UInteractiveTool * Tool,const FToolBuilderState & SceneState) const
```

AST · строки 62–65

```
64 Завершает вызов без значения
```

<a id="sym-1446404"></a>

## UInteractiveToolBuilder::PostSetupTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolBuilder.h, строка 73 · function

```
void UInteractiveToolBuilder::PostSetupTool(UInteractiveTool * Tool,const FToolBuilderState & SceneState) const
```

AST · строки 73–76

```
75 Завершает вызов без значения
```

<a id="sym-1446405"></a>

## UInteractiveToolWithToolTargetsBuilder::GetTargetRequirements

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolBuilder.h, строка 95 · function

```
const FToolTargetTypeRequirements & UInteractiveToolWithToolTargetsBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 95–99

```
97 Объявляет — static FToolTargetTypeRequirements TypeRequirements;
98 Возвращает TypeRequirements
```

<a id="sym-1446406"></a>

## FToolCommandChange::ToString

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 21 · function

```
FString FToolCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "ToolCommandChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("ToolCommandChange")
```

<a id="sym-1446407"></a>

## IToolContextTransactionProvider::BeginUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 46 · prototype

```
void IToolContextTransactionProvider::BeginUndoTransaction(const FText & Description)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446408"></a>

## IToolContextTransactionProvider::EndUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 49 · prototype

```
void IToolContextTransactionProvider::EndUndoTransaction()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446409"></a>

## IToolContextTransactionProvider::CancelUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 52 · prototype

```
void IToolContextTransactionProvider::CancelUndoTransaction()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446410"></a>

## IToolContextTransactionProvider::EmitObjectChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 60 · prototype

```
void IToolContextTransactionProvider::EmitObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446411"></a>

## IToolCommandChangeSource::~IToolCommandChangeSource

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 73 · prototype

```
IToolCommandChangeSource::~IToolCommandChangeSource()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446412"></a>

## IToolCommandChangeSource::BeginChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 75 · prototype

```
void IToolCommandChangeSource::BeginChange()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446413"></a>

## IToolCommandChangeSource::EndChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 79 · prototype

```
TUniquePtr<FToolCommandChange> IToolCommandChangeSource::EndChange()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446414"></a>

## IToolCommandChangeSource::GetChangeTarget

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 80 · prototype

```
UObject * IToolCommandChangeSource::GetChangeTarget()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446415"></a>

## IToolCommandChangeSource::GetChangeDescription

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 81 · prototype

```
FText IToolCommandChangeSource::GetChangeDescription()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446416"></a>

## IToolCommandChangeSource::CancelChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 83 · prototype

```
void IToolCommandChangeSource::CancelChange()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446417"></a>

## TWrappedToolCommandChange::Apply

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 106 · function

```
void TWrappedToolCommandChange::Apply(UObject * Object)
```

AST · строки 106–117

```
108 Если (BeforeModify)
110   Вызывает BeforeModify(false)
112 Вызывает WrappedChange->Apply(Object)
113 Если (AfterModify)
115   Вызывает AfterModify(false)
```

<a id="sym-1446418"></a>

## TWrappedToolCommandChange::Revert

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 119 · function

```
void TWrappedToolCommandChange::Revert(UObject * Object)
```

AST · строки 119–130

```
121 Если (BeforeModify)
123   Вызывает BeforeModify(true)
125 Вызывает WrappedChange->Revert(Object)
126 Если (AfterModify)
128   Вызывает AfterModify(true)
```

<a id="sym-1446419"></a>

## TWrappedToolCommandChange::ToString

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolChange.h, строка 132 · function

```
FString TWrappedToolCommandChange::ToString() const
```

Возвращает результат WrappedChange->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает WrappedChange->ToString()
```

<a id="sym-1446420"></a>

## UInteractiveToolManager::UInteractiveToolManager

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 85 · prototype

```
UInteractiveToolManager::UInteractiveToolManager()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444522)

<a id="sym-1446421"></a>

## UInteractiveToolManager::Initialize

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 88 · prototype

```
void UInteractiveToolManager::Initialize(IToolsContextQueriesAPI * QueriesAPI,IToolsContextTransactionsAPI * TransactionsAPI,UInputRouter * InputRouter)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444523)

Комментарий исходника

```
Initialize the ToolManager with the necessary Context-level state. UInteractiveToolsContext calls this, you should not.
```

<a id="sym-1446422"></a>

## UInteractiveToolManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 91 · prototype

```
void UInteractiveToolManager::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444524)

Комментарий исходника

```
Shutdown the ToolManager. Called by UInteractiveToolsContext.
```

<a id="sym-1446423"></a>

## UInteractiveToolManager::DoPostBuild

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 94 · prototype

```
void UInteractiveToolManager::DoPostBuild(EToolSide Side,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & InBuilderState)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444525)

Комментарий исходника

```
Called immediately after a tool is built. Broadcasts OnToolPostBuild.
```

<a id="sym-1446424"></a>

## UInteractiveToolManager::DoPostSetup

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 97 · prototype

```
void UInteractiveToolManager::DoPostSetup(EToolSide Side,UInteractiveTool * InInteractiveTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & InBuilderState)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444526)

Комментарий исходника

```
Called immediately after a tool's Setup is called. Broadcasts OnToolPostSetup.
```

<a id="sym-1446425"></a>

## UInteractiveToolManager::IsActive

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 105 · function

```
bool UInteractiveToolManager::IsActive() const
```

AST · строки 105–105

```
105 Возвращает bIsActive
```

<a id="sym-1446426"></a>

## UInteractiveToolManager::RegisterToolType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 117 · prototype

```
void UInteractiveToolManager::RegisterToolType(const FString & Identifier,UInteractiveToolBuilder * Builder)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444527)

Комментарий исходника

```
Register a new ToolBuilder
@param Identifier string used to identify this Builder
@param Builder new ToolBuilder instance
```

<a id="sym-1446427"></a>

## UInteractiveToolManager::UnregisterToolType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 124 · prototype

```
void UInteractiveToolManager::UnregisterToolType(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444528)

Комментарий исходника

```
Unregisters a ToolBuilder
@param Identifier string used to identify this Builder
@param Builder new ToolBuilder instance
```

<a id="sym-1446428"></a>

## UInteractiveToolManager::SelectActiveToolType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 131 · prototype

```
bool UInteractiveToolManager::SelectActiveToolType(EToolSide Side,const FString & Identifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444529)

Комментарий исходника

```
Set active ToolBuilder for a ToolSide via string identifier
@param Side which "side" should we set this Builder on
@param Identifier name of ToolBuilder that was passed to RegisterToolType()
```

<a id="sym-1446429"></a>

## UInteractiveToolManager::GetActiveToolType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 137 · prototype

```
const FString & UInteractiveToolManager::GetActiveToolType(EToolSide Side) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444530)

Комментарий исходника

```
Get active ToolBuilder string identifier for a ToolSide
@param Side which "side" should we get this Builder from
```

<a id="sym-1446430"></a>

## UInteractiveToolManager::CanActivateTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 145 · prototype

```
bool UInteractiveToolManager::CanActivateTool(EToolSide eSide,FString Identifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444531)

Комментарий исходника

```
Check if a named Tool type can currently be activated on the given ToolSide
@param Side which "side" you would like to active the tool on
@param Identifier string name of the Tool type
@return true if the Tool type could be activated
```

<a id="sym-1446431"></a>

## UInteractiveToolManager::ActivateTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 153 · prototype

```
bool UInteractiveToolManager::ActivateTool(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444532)

Комментарий исходника

```
Try to activate a new Tool instance on the given Side. If another tool is already active, it
 will be shut down according to ToolSwitchMode.
@param Side which "side" you would like to active the tool on
@return true if a new Tool instance was created and initialized
```

<a id="sym-1446432"></a>

## UInteractiveToolManager::HasActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 160 · prototype

```
bool UInteractiveToolManager::HasActiveTool(EToolSide Side) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444537)

Комментарий исходника

```
Check if there is an active Tool on the given Side
@param Side which Side to check
@return true if there is an active Tool on that side
```

<a id="sym-1446433"></a>

## UInteractiveToolManager::GetToolSwitchMode

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 166 · function

```
EToolManagerToolSwitchMode UInteractiveToolManager::GetToolSwitchMode() const
```

AST · строки 166–166

```
166 Возвращает ToolSwitchMode
```

<a id="sym-1446434"></a>

## UInteractiveToolManager::SetToolSwitchMode

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 176 · function

```
void UInteractiveToolManager::SetToolSwitchMode(EToolManagerToolSwitchMode ToolSwitchModeIn)
```

Выполняет присваивание ToolSwitchMode из ToolSwitchModeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в ToolSwitchMode значение ToolSwitchModeIn
```

<a id="sym-1446435"></a>

## UInteractiveToolManager::HasAnyActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 181 · prototype

```
bool UInteractiveToolManager::HasAnyActiveTool() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444538)

Комментарий исходника

```
@return true if there are any active tools
```

<a id="sym-1446436"></a>

## UInteractiveToolManager::GetActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 189 · prototype

```
UInteractiveTool * UInteractiveToolManager::GetActiveTool(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444539)

Комментарий исходника

```
Get pointer to active Tool on a given side
@param Side which Side is being requested
@return pointer to Tool instance active on that Side, or nullptr if no such Tool exists
```

<a id="sym-1446437"></a>

## UInteractiveToolManager::GetActiveToolBuilder

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 196 · prototype

```
UInteractiveToolBuilder * UInteractiveToolManager::GetActiveToolBuilder(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444540)

Комментарий исходника

```
Get pointer to active Tool Builder on a given side
@param Side which Side is being requested
@return pointer to Tool Builder instance active on that Side, or nullptr if no such ToolBuilder exists
```

<a id="sym-1446438"></a>

## UInteractiveToolManager::GetActiveToolName

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 203 · prototype

```
FString UInteractiveToolManager::GetActiveToolName(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444541)

Комментарий исходника

```
Get name of registered ToolBuilder that created active tool for given side, or empty string if no tool is active
@param Side which Side is being requested
@return name of tool, or empty string if no tool is active
```

<a id="sym-1446439"></a>

## UInteractiveToolManager::CanAcceptActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 210 · prototype

```
bool UInteractiveToolManager::CanAcceptActiveTool(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444542)

Комментарий исходника

```
Check if an active Tool on the given Side can be Accepted in its current state
@param Side which Side to check
@return true if there is an active Tool and it returns true from HasAccept() and CanAccept()
```

<a id="sym-1446440"></a>

## UInteractiveToolManager::CanCancelActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 217 · prototype

```
bool UInteractiveToolManager::CanCancelActiveTool(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444543)

Комментарий исходника

```
Check if an active Tool on the given Side can be Canceled
@param Side which Side to check
@return true if there is an active Tool and it returns true from HasCancel()
```

<a id="sym-1446441"></a>

## UInteractiveToolManager::DeactivateTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 224 · prototype

```
void UInteractiveToolManager::DeactivateTool(EToolSide Side,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444534)

Комментарий исходника

```
Shut down an active Tool on the given side
@param Side which "side" you would like to shut down
@param ShutdownType how should the tool be terminated (eg Accept/Cancel)
```

<a id="sym-1446442"></a>

## UInteractiveToolManager::GetPreferredShutdownType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 229 · prototype

```
EToolShutdownType UInteractiveToolManager::GetPreferredShutdownType(EToolSide Side,EToolShutdownReason ShutdownReason=EToolShutdownReason::Unspecified)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444535)

Комментарий исходника

```
Determines the preferred shutdown type for the active tool based on the tool's type and the tool manager's configuration.
```

<a id="sym-1446443"></a>

## UInteractiveToolManager::ConfigureChangeTrackingMode

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 235 · prototype

```
void UInteractiveToolManager::ConfigureChangeTrackingMode(EToolChangeTrackingMode ChangeMode)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444544)

Комментарий исходника

```
Configure how tool changes emit change events. See EToolChangeTrackingMode for details.
```

<a id="sym-1446444"></a>

## UInteractiveToolManager::GetChangeTrackingMode

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 240 · prototype

```
EToolChangeTrackingMode UInteractiveToolManager::GetChangeTrackingMode() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444545)

Комментарий исходника

```
Returns how tool changes emit change events. See EToolChangeTrackingMode for details.
```

<a id="sym-1446445"></a>

## UInteractiveToolManager::DisplayMessage

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 247 · prototype

```
void UInteractiveToolManager::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444551)

Комментарий исходника

```
Post a message via the Transactions API
```

<a id="sym-1446446"></a>

## UInteractiveToolManager::PostInvalidation

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 250 · prototype

```
void UInteractiveToolManager::PostInvalidation()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444552)

Комментарий исходника

```
Request an Invalidation via the Transactions API (ie to cause a repaint, etc)
```

<a id="sym-1446447"></a>

## UInteractiveToolManager::BeginUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 256 · prototype

```
void UInteractiveToolManager::BeginUndoTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444553)

Комментарий исходника

```
Request that the Context open a Transaction, whatever that means to the current Context
@param Description text description of this transaction (this is the string that appears on undo/redo in the UE Editor)
```

<a id="sym-1446448"></a>

## UInteractiveToolManager::EndUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 259 · prototype

```
void UInteractiveToolManager::EndUndoTransaction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444554)

Комментарий исходника

```
Request that the Context close and commit the open Transaction
```

<a id="sym-1446449"></a>

## UInteractiveToolManager::CancelUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 262 · prototype

```
void UInteractiveToolManager::CancelUndoTransaction()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444555)

Комментарий исходника

```
Request that the Context cancel and revert the open Transaction
```

<a id="sym-1446450"></a>

## UInteractiveToolManager::EmitObjectChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 270 · prototype

```
void UInteractiveToolManager::EmitObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444556)

Комментарий исходника

```
Forward an FChange object to the Context
@param TargetObject the object that the FChange applies to
@param Change the change object that the Context should insert into the transaction history
@param Description text description of this change (this is the string that appears on undo/redo in the UE Editor)
```

<a id="sym-1446451"></a>

## UInteractiveToolManager::RequestSelectionChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 276 · prototype

```
bool UInteractiveToolManager::RequestSelectionChange(const FSelectedObjectsChangeList & SelectionChange)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444557)

Комментарий исходника

```
Forward an FChange object to the Context
```

<a id="sym-1446452"></a>

## UInteractiveToolManager::Tick

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 283 · prototype

```
void UInteractiveToolManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444546)

Комментарий исходника

```
Tick any active Tools. Called by UInteractiveToolsContext
```

<a id="sym-1446453"></a>

## UInteractiveToolManager::Render

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 286 · prototype

```
void UInteractiveToolManager::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444547)

Комментарий исходника

```
Render any active Tools. Called by UInteractiveToolsContext.
```

<a id="sym-1446454"></a>

## UInteractiveToolManager::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 289 · prototype

```
void UInteractiveToolManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444548)

Комментарий исходника

```
Let active Tools do their screen space drawing. Called by UInteractiveToolsContext.
```

<a id="sym-1446455"></a>

## UInteractiveToolManager::PostActiveToolShutdownRequest

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 304 · prototype

```
bool UInteractiveToolManager::PostActiveToolShutdownRequest(UInteractiveTool * Tool,EToolShutdownType ShutdownType,bool bShowUnexpectedShutdownMessage=false,const FText & UnexpectedShutdownMessage=FText ())
```

[Разбор связанной реализации](symbols-1445.md#sym-1444558)

Комментарий исходника

```
A Tool (or other code) can call this function to request that the Tool be deactivated.
The Tool must be active. By default, ::DeactivateTool() wil be called. However if some
external code has bound to the OnToolShutdownRequest delegate, the request will be
forwarded to that function first (::DeactivateTool() will still be called if it returns false)

If this function is called during InteractiveTool::Setup(), the Tool invocation will be aborted,
ie the Tool will be immediately shutdown with EToolShutdownType::Cancel, and never become "Active"/etc. 
Note also that in this case the shutdown request *will not* be forwarded to the OnToolShutdownRequest delegate.

@param bShowUnexpectedShutdownMessage if this was an unexpected shutdown, passing true here, along with a non-empty UnexpectedShutdownMessage, will result in OnToolUnexpectedShutdownMessage being called
@param UnexpectedShutdownMessage message provided by the caller meant to explain why the Tool has unexpectedly been shut down
```

<a id="sym-1446456"></a>

## UInteractiveToolManager::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 310 · prototype

```
UInteractiveToolManager::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnToolShutdownRequest,UInteractiveToolManager *,UInteractiveTool *,EToolShutdownType)
```

Явное объявление · строки 310–310

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnToolShutdownRequest,UInteractiveToolManager *,UInteractiveTool *,EToolShutdownType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1446457"></a>

## UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 318 · prototype

```
UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_FourParams(FOnToolUnexpectedShutdownMessage,UInteractiveToolManager *,UInteractiveTool *,const FText & Message,bool bWasDuringToolSetup)
```

Явное объявление · строки 318–318

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToolUnexpectedShutdownMessage,UInteractiveToolManager *,UInteractiveTool *,const FText & Message,bool bWasDuringToolSetup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1446458"></a>

## UInteractiveToolManager::GetContextQueriesAPI

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 332 · function

```
IToolsContextQueriesAPI * UInteractiveToolManager::GetContextQueriesAPI()
```

AST · строки 332–332

```
332 Возвращает QueriesAPI
```

<a id="sym-1446459"></a>

## UInteractiveToolManager::GetContextTransactionsAPI

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 335 · function

```
IToolsContextTransactionsAPI * UInteractiveToolManager::GetContextTransactionsAPI()
```

AST · строки 335–335

```
335 Возвращает TransactionsAPI
```

<a id="sym-1446460"></a>

## UInteractiveToolManager::GetPairedGizmoManager

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 337 · prototype

```
UInteractiveGizmoManager * UInteractiveToolManager::GetPairedGizmoManager()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444549)

<a id="sym-1446461"></a>

## UInteractiveToolManager::GetContextObjectStore

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 342 · prototype

```
UContextObjectStore * UInteractiveToolManager::GetContextObjectStore() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444550)

Комментарий исходника

```
@return the context object store from the owning tools context.
```

<a id="sym-1446462"></a>

## UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 357 · prototype

```
UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FToolManagerToolStartedSignature,UInteractiveToolManager *,UInteractiveTool *)
```

Явное объявление · строки 357–357

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolManagerToolStartedSignature,UInteractiveToolManager *,UInteractiveTool *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1446463"></a>

## UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 360 · prototype

```
UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_FiveParams(FToolManagerToolPostBuildSignature,UInteractiveToolManager *,EToolSide,UInteractiveTool *,UInteractiveToolBuilder *,const FToolBuilderState &)
```

Явное объявление · строки 360–360

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolManagerToolPostBuildSignature,UInteractiveToolManager *,EToolSide,UInteractiveTool *,UInteractiveToolBuilder *,const FToolBuilderState &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1446464"></a>

## UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 363 · prototype

```
UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_ThreeParams(FToolManagerToolPostSetupSignature,UInteractiveToolManager *,EToolSide,UInteractiveTool *)
```

Явное объявление · строки 363–363

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolManagerToolPostSetupSignature,UInteractiveToolManager *,EToolSide,UInteractiveTool *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1446465"></a>

## UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 366 · prototype

```
UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FToolManagerToolEndedSignature,UInteractiveToolManager *,UInteractiveTool *)
```

Явное объявление · строки 366–366

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolManagerToolEndedSignature,UInteractiveToolManager *,UInteractiveTool *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1446466"></a>

## UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 370 · prototype

```
UInteractiveToolManager::DECLARE_MULTICAST_DELEGATE_ThreeParams(FToolManagerToolCancelledSignature,UInteractiveToolManager *,UInteractiveTool *,EToolShutdownType)
```

Явное объявление · строки 370–370

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolManagerToolCancelledSignature,UInteractiveToolManager *,UInteractiveTool *,EToolShutdownType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1446467"></a>

## UInteractiveToolManager::ActivateToolInternal

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 413 · prototype

```
bool UInteractiveToolManager::ActivateToolInternal(EToolSide Side)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444533)

<a id="sym-1446468"></a>

## UInteractiveToolManager::DeactivateToolInternal

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 414 · prototype

```
void UInteractiveToolManager::DeactivateToolInternal(EToolSide Side,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444536)

<a id="sym-1446469"></a>

## FBeginToolChange::Apply

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 430 · prototype

```
void FBeginToolChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444559)

<a id="sym-1446470"></a>

## FBeginToolChange::Revert

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 432 · prototype

```
void FBeginToolChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444560)

<a id="sym-1446471"></a>

## FBeginToolChange::HasExpired

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 434 · prototype

```
bool FBeginToolChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444561)

<a id="sym-1446472"></a>

## FBeginToolChange::ToString

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 436 · prototype

```
FString FBeginToolChange::ToString() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444562)

<a id="sym-1446473"></a>

## FActivateToolChange::FActivateToolChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 451 · function

```
FActivateToolChange::FActivateToolChange(EToolSide SideIn,FString ToolTypeIn)
```

AST · строки 451–452

```
452 Инициализирует — : Side(SideIn), ToolType(ToolTypeIn), bIsDeactivate(false)
452 Пустое тело функции.
```

<a id="sym-1446474"></a>

## FActivateToolChange::FActivateToolChange

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 453 · function

```
FActivateToolChange::FActivateToolChange(EToolSide SideIn,FString ToolTypeIn,EToolShutdownType ShutdownTypeIn)
```

AST · строки 453–454

```
454 Инициализирует — : Side(SideIn), ToolType(ToolTypeIn), bIsDeactivate(true), ShutdownType(ShutdownTypeIn)
454 Пустое тело функции.
```

<a id="sym-1446475"></a>

## FActivateToolChange::Apply

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 456 · prototype

```
void FActivateToolChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444563)

<a id="sym-1446476"></a>

## FActivateToolChange::Revert

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 457 · prototype

```
void FActivateToolChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444564)

<a id="sym-1446477"></a>

## FActivateToolChange::HasExpired

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 458 · prototype

```
bool FActivateToolChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444565)

<a id="sym-1446478"></a>

## FActivateToolChange::ToString

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 459 · prototype

```
FString FActivateToolChange::ToString() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444566)

<a id="sym-1446479"></a>

## FToolChangeWrapperChange::Apply

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 477 · prototype

```
void FToolChangeWrapperChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444567)

<a id="sym-1446480"></a>

## FToolChangeWrapperChange::Revert

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 479 · prototype

```
void FToolChangeWrapperChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444568)

<a id="sym-1446481"></a>

## FToolChangeWrapperChange::HasExpired

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 481 · prototype

```
bool FToolChangeWrapperChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444569)

<a id="sym-1446482"></a>

## FToolChangeWrapperChange::ToString

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolManager.h, строка 483 · prototype

```
FString FToolChangeWrapperChange::ToString() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444570)

<a id="sym-1446483"></a>

## AInternalToolFrameworkActor::IsSelectable

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolObjects.h, строка 30 · function

```
bool AInternalToolFrameworkActor::IsSelectable() const
```

AST · строки 30–33

```
32 Возвращает bIsSelectableInEditor
```

<a id="sym-1446484"></a>

## IInteractiveToolCameraFocusAPI::SupportsWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 48 · function

```
bool IInteractiveToolCameraFocusAPI::SupportsWorldSpaceFocusBox()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1446485"></a>

## IInteractiveToolCameraFocusAPI::GetWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 53 · function

```
FBox IInteractiveToolCameraFocusAPI::GetWorldSpaceFocusBox()
```

Возвращает результат FBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FBox()
```

<a id="sym-1446486"></a>

## IInteractiveToolCameraFocusAPI::SupportsWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 58 · function

```
bool IInteractiveToolCameraFocusAPI::SupportsWorldSpaceFocusPoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-1446487"></a>

## IInteractiveToolCameraFocusAPI::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 65 · function

```
bool IInteractiveToolCameraFocusAPI::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1446488"></a>

## IInteractiveToolNestedAcceptCancelAPI::SupportsNestedCancelCommand

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 99 · function

```
bool IInteractiveToolNestedAcceptCancelAPI::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-1446489"></a>

## IInteractiveToolNestedAcceptCancelAPI::CanCurrentlyNestedCancel

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 104 · function

```
bool IInteractiveToolNestedAcceptCancelAPI::CanCurrentlyNestedCancel()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1446490"></a>

## IInteractiveToolNestedAcceptCancelAPI::ExecuteNestedCancelCommand

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 110 · function

```
bool IInteractiveToolNestedAcceptCancelAPI::ExecuteNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1446491"></a>

## IInteractiveToolNestedAcceptCancelAPI::SupportsNestedAcceptCommand

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 117 · function

```
bool IInteractiveToolNestedAcceptCancelAPI::SupportsNestedAcceptCommand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-1446492"></a>

## IInteractiveToolNestedAcceptCancelAPI::CanCurrentlyNestedAccept

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 122 · function

```
bool IInteractiveToolNestedAcceptCancelAPI::CanCurrentlyNestedAccept()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-1446493"></a>

## IInteractiveToolNestedAcceptCancelAPI::ExecuteNestedAcceptCommand

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 128 · function

```
bool IInteractiveToolNestedAcceptCancelAPI::ExecuteNestedAcceptCommand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-1446494"></a>

## IInteractiveToolShutdownQueryAPI::GetPreferredShutdownType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 172 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EToolShutdownType IInteractiveToolShutdownQueryAPI::GetPreferredShutdownType(EShutdownReason ShutdownReason,EToolShutdownType StandardShutdownType) const
```

AST · строки 172–176

```
175 Возвращает StandardShutdownType
```

<a id="sym-1446495"></a>

## IInteractiveToolShutdownQueryAPI::GetPreferredShutdownType

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 185 · function

```
EToolShutdownType IInteractiveToolShutdownQueryAPI::GetPreferredShutdownType(EToolShutdownReason ShutdownReason,EToolShutdownType StandardShutdownType) const
```

AST с фрагментами · строки 185–196

```
187 Если (ShutdownReason == EToolShutdownReason::SwitchTool)
190   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetPreferredShutdownType(EShutdownReason::SwitchTool, StandardShutdownType);
192   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
195 Возвращает StandardShutdownType
```

<a id="sym-1446496"></a>

## IInteractiveToolEditorGizmoAPI::GetAllowStandardEditorGizmos

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 251 · function

```
bool IInteractiveToolEditorGizmoAPI::GetAllowStandardEditorGizmos()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–251

```
251 Возвращает false
```

<a id="sym-1446497"></a>

## IInteractiveToolManageGeometrySelectionAPI::IsInputSelectionValidOnOutput

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolQueryInterfaces.h, строка 274 · function

```
bool IInteractiveToolManageGeometrySelectionAPI::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–274

```
274 Возвращает false
```

<a id="sym-1446498"></a>

## UInteractiveToolsContext::UInteractiveToolsContext

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 44 · prototype

```
UInteractiveToolsContext::UInteractiveToolsContext()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444571)

<a id="sym-1446499"></a>

## UInteractiveToolsContext::SetCreateInputRouterFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 62 · prototype

```
void UInteractiveToolsContext::SetCreateInputRouterFunc(TUniqueFunction<UInputRouter * (const FContextInitInfo &)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444584)

Комментарий исходника

```

Replace the internal functions that are called to create/destroy the sub-objects owned by the ITC.
By doing this, clients of the ITF can provide their own subclass implementations, or do other
custom setup/teardown as necessary. See comments above CreateInputRouterFunc below
```

<a id="sym-1446500"></a>

## UInteractiveToolsContext::SetCreateToolManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 63 · prototype

```
void UInteractiveToolsContext::SetCreateToolManagerFunc(TUniqueFunction<UInteractiveToolManager * (const FContextInitInfo &)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444585)

<a id="sym-1446501"></a>

## UInteractiveToolsContext::SetCreateToolTargetManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 64 · prototype

```
void UInteractiveToolsContext::SetCreateToolTargetManagerFunc(TUniqueFunction<UToolTargetManager * (const FContextInitInfo &)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444586)

<a id="sym-1446502"></a>

## UInteractiveToolsContext::SetCreateGizmoManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 65 · prototype

```
void UInteractiveToolsContext::SetCreateGizmoManagerFunc(TUniqueFunction<UInteractiveGizmoManager * (const FContextInitInfo &)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444587)

<a id="sym-1446503"></a>

## UInteractiveToolsContext::SetCreateContextStoreFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 66 · prototype

```
void UInteractiveToolsContext::SetCreateContextStoreFunc(TUniqueFunction<UContextObjectStore * (const FContextInitInfo &)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444588)

<a id="sym-1446504"></a>

## UInteractiveToolsContext::SetCreateToolGroupManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 67 · prototype

```
void UInteractiveToolsContext::SetCreateToolGroupManagerFunc(TUniqueFunction<UToolGroupManager * (const FContextInitInfo &)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444589)

<a id="sym-1446505"></a>

## UInteractiveToolsContext::SetShutdownInputRouterFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 69 · prototype

```
void UInteractiveToolsContext::SetShutdownInputRouterFunc(TUniqueFunction<void (UInputRouter *)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444590)

<a id="sym-1446506"></a>

## UInteractiveToolsContext::SetShutdownToolManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 70 · prototype

```
void UInteractiveToolsContext::SetShutdownToolManagerFunc(TUniqueFunction<void (UInteractiveToolManager *)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444591)

<a id="sym-1446507"></a>

## UInteractiveToolsContext::SetShutdownToolTargetManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 71 · prototype

```
void UInteractiveToolsContext::SetShutdownToolTargetManagerFunc(TUniqueFunction<void (UToolTargetManager *)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444592)

<a id="sym-1446508"></a>

## UInteractiveToolsContext::SetShutdownGizmoManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 72 · prototype

```
void UInteractiveToolsContext::SetShutdownGizmoManagerFunc(TUniqueFunction<void (UInteractiveGizmoManager *)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444593)

<a id="sym-1446509"></a>

## UInteractiveToolsContext::SetShutdownContextStoreFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 73 · prototype

```
void UInteractiveToolsContext::SetShutdownContextStoreFunc(TUniqueFunction<void (UContextObjectStore *)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444594)

<a id="sym-1446510"></a>

## UInteractiveToolsContext::SetShutdownToolGroupManagerFunc

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 74 · prototype

```
void UInteractiveToolsContext::SetShutdownToolGroupManagerFunc(TUniqueFunction<void (UToolGroupManager *)> Func)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444595)

<a id="sym-1446511"></a>

## UInteractiveToolsContext::Initialize

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 81 · prototype

```
void UInteractiveToolsContext::Initialize(IToolsContextQueriesAPI * QueriesAPI,IToolsContextTransactionsAPI * TransactionsAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444596)

Комментарий исходника

```
Initialize the Context. This creates the InputRouter, ToolManager, GizmoManager, TargetManager, and ContextStore
@param QueriesAPI client-provided implementation of the API for querying the higher-evel scene state
@param TransactionsAPI client-provided implementation of the API for publishing events and transactions
```

<a id="sym-1446512"></a>

## UInteractiveToolsContext::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 84 · prototype

```
void UInteractiveToolsContext::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444597)

Комментарий исходника

```
Shutdown Context by destroying InputRouter and ToolManager
```

<a id="sym-1446513"></a>

## UInteractiveToolsContext::DeactivateActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 86 · prototype

```
void UInteractiveToolsContext::DeactivateActiveTool(EToolSide WhichSide,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444598)

<a id="sym-1446514"></a>

## UInteractiveToolsContext::DeactivateAllActiveTools

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 87 · prototype

```
void UInteractiveToolsContext::DeactivateAllActiveTools(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444599)

<a id="sym-1446515"></a>

## UInteractiveToolsContext::CanStartTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 89 · prototype

```
bool UInteractiveToolsContext::CanStartTool(EToolSide WhichSide,const FString & ToolTypeIdentifier) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444601)

<a id="sym-1446516"></a>

## UInteractiveToolsContext::HasActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 90 · prototype

```
bool UInteractiveToolsContext::HasActiveTool(EToolSide WhichSide) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444602)

<a id="sym-1446517"></a>

## UInteractiveToolsContext::GetActiveToolName

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 91 · prototype

```
FString UInteractiveToolsContext::GetActiveToolName(EToolSide WhichSide) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444603)

<a id="sym-1446518"></a>

## UInteractiveToolsContext::ActiveToolHasAccept

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 92 · prototype

```
bool UInteractiveToolsContext::ActiveToolHasAccept(EToolSide WhichSide) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444604)

<a id="sym-1446519"></a>

## UInteractiveToolsContext::CanAcceptActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 93 · prototype

```
bool UInteractiveToolsContext::CanAcceptActiveTool(EToolSide WhichSide) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444605)

<a id="sym-1446520"></a>

## UInteractiveToolsContext::CanCancelActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 94 · prototype

```
bool UInteractiveToolsContext::CanCancelActiveTool(EToolSide WhichSide) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444606)

<a id="sym-1446521"></a>

## UInteractiveToolsContext::CanCompleteActiveTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 95 · prototype

```
bool UInteractiveToolsContext::CanCompleteActiveTool(EToolSide WhichSide) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444607)

<a id="sym-1446522"></a>

## UInteractiveToolsContext::StartTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 96 · prototype

```
bool UInteractiveToolsContext::StartTool(EToolSide WhichSide,const FString & ToolTypeIdentifier)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444608)

<a id="sym-1446523"></a>

## UInteractiveToolsContext::EndTool

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 97 · prototype

```
void UInteractiveToolsContext::EndTool(EToolSide WhichSide,EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444609)

<a id="sym-1446524"></a>

## UInteractiveToolsContext::IsToolActive

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 98 · prototype

```
bool UInteractiveToolsContext::IsToolActive(EToolSide WhichSide,const FString ToolIdentifier) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444610)

<a id="sym-1446525"></a>

## UInteractiveToolsContext::PostToolNotificationMessage

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 102 · prototype

```
void UInteractiveToolsContext::PostToolNotificationMessage(const FText & Message)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444611)

Комментарий исходника

```
forwards message to OnToolNotificationMessage delegate
```

<a id="sym-1446526"></a>

## UInteractiveToolsContext::PostToolWarningMessage

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 103 · prototype

```
void UInteractiveToolsContext::PostToolWarningMessage(const FText & Message)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444612)

<a id="sym-1446527"></a>

## UInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsContext.h, строка 105 · prototype

```
UInteractiveToolsContext::DECLARE_MULTICAST_DELEGATE_OneParam(FToolsContextToolNotification,const FText &)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolsContextToolNotification,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1446528"></a>

## FInteractiveToolsFrameworkModule::StartupModule

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsFramework.h, строка 14 · prototype

```
void FInteractiveToolsFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444613)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1446529"></a>

## FInteractiveToolsFrameworkModule::ShutdownModule

Source/Runtime/InteractiveToolsFramework/Public/InteractiveToolsFramework.h, строка 15 · prototype

```
void FInteractiveToolsFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444614)

<a id="sym-1446530"></a>

## UMultiSelectionTool::SetTargets

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 17 · function

```
void UMultiSelectionTool::SetTargets(TArray<TObjectPtr<UToolTarget>> TargetsIn)
```

AST · строки 17–20

```
19 Записывает в Targets значение MoveTemp(TargetsIn)
```

<a id="sym-1446531"></a>

## UMultiSelectionTool::AreAllTargetsValid

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 25 · function

```
bool UMultiSelectionTool::AreAllTargetsValid() const
```

AST · строки 25–35

```
27 Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
29   Если (Target->IsValid() == false)
31     Возвращает false
34 Возвращает true
```

<a id="sym-1446532"></a>

## UMultiSelectionTool::CanAccept

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 39 · function

```
bool UMultiSelectionTool::CanAccept() const
```

Возвращает результат AreAllTargetsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает AreAllTargetsValid()
```

<a id="sym-1446533"></a>

## UMultiSelectionTool::SupportsWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 50 · prototype

```
bool UMultiSelectionTool::SupportsWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444615)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-1446534"></a>

## UMultiSelectionTool::GetWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 51 · prototype

```
FBox UMultiSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444616)

<a id="sym-1446535"></a>

## UMultiSelectionTool::SupportsWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 52 · prototype

```
bool UMultiSelectionTool::SupportsWorldSpaceFocusPoint()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444617)

<a id="sym-1446536"></a>

## UMultiSelectionTool::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/MultiSelectionTool.h, строка 53 · prototype

```
bool UMultiSelectionTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444618)

<a id="sym-1446537"></a>

## FSceneQueryVisibilityFilter::IsVisible

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 32 · prototype

```
bool FSceneQueryVisibilityFilter::IsVisible(const UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444622)

Комментарий исходника

```
@return true if the Component is currently configured as visible (does not consider ComponentsToIgnore or InvisibleComponentsToInclude lists)
```

<a id="sym-1446538"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 53 · prototype

```
ENUM_CLASS_FLAGS(ESceneHitQueryTargetType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1446539"></a>

## FSceneHitQueryResult::InitializeHitResult

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 98 · prototype

```
void FSceneHitQueryResult::InitializeHitResult(const FSceneHitQueryRequest & FromRequest)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444623)

<a id="sym-1446540"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 139 · prototype

```
ENUM_CLASS_FLAGS(ESceneSnapQueryTargetType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1446541"></a>

## FSceneSnapQueryTargetHandler::~FSceneSnapQueryTargetHandler

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 165 · prototype

```
FSceneSnapQueryTargetHandler::~FSceneSnapQueryTargetHandler()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446542"></a>

## FSceneSnapQueryTargetHandler::SnapPosition

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 167 · prototype

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444624)

<a id="sym-1446543"></a>

## FSceneSnapQueryTargetHandler::SnapPosition

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 168 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 168–168

```
168 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446544"></a>

## FSceneSnapQueryTargetHandler::SnapPositionAxis

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 169 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapPositionAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 169–169

```
169 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446545"></a>

## FSceneSnapQueryTargetHandler::SnapRotation

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 171 · prototype

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapRotation(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444625)

<a id="sym-1446546"></a>

## FSceneSnapQueryTargetHandler::SnapRotation

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 172 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapRotation(const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 172–172

```
172 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446547"></a>

## FSceneSnapQueryTargetHandler::SnapRotationAxisAngle

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 173 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapRotationAxisAngle(const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

AST · строки 173–173

```
173 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446548"></a>

## FSceneSnapQueryTargetHandler::SnapScale

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 175 · prototype

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapScale(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444626)

<a id="sym-1446549"></a>

## FSceneSnapQueryTargetHandler::SnapScale

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 176 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapScale(const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 176–176

```
176 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446550"></a>

## FSceneSnapQueryTargetHandler::SnapScaleAxis

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 177 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapScaleAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 177–177

```
177 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446551"></a>

## FSceneSnapQueryTargetHandler::GetTargetTypes

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 179 · function

```
ESceneSnapQueryTargetType FSceneSnapQueryTargetHandler::GetTargetTypes() const
```

AST · строки 179–179

```
179 Возвращает ESceneSnapQueryTargetType::Custom
```

<a id="sym-1446552"></a>

## FSceneSnapQueryTargetHandler::IsQueryTypeSupported

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 182 · function

```
bool FSceneSnapQueryTargetHandler::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–182

```
182 Возвращает false
```

<a id="sym-1446553"></a>

## FSceneSnapQueryTargetHandler::operator ==

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 184 · function

```
bool FSceneSnapQueryTargetHandler::operator ==(const FSceneSnapQueryTargetHandler & InOther) const
```

Результат определяет оператор == для левого операнда TargetName и правого операнда InOther.TargetName.

AST · строки 184–187

```
186 Возвращает TargetName == InOther.TargetName
```

<a id="sym-1446554"></a>

## FSceneSnapQueryTargetHandler::operator !=

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 189 · function

```
bool FSceneSnapQueryTargetHandler::operator !=(const FSceneSnapQueryTargetHandler & InOther) const
```

Результат определяет оператор != для левого операнда TargetName и правого операнда InOther.TargetName.

AST · строки 189–192

```
191 Возвращает TargetName != InOther.TargetName
```

<a id="sym-1446555"></a>

## GetTypeHash

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 199 · function

```
uint32 GetTypeHash(const FSceneSnapQueryTargetHandler & InSnapQueryTargetHandler)
```

Возвращает результат GetTypeHash с аргументами InSnapQueryTargetHandler.TargetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает GetTypeHash(InSnapQueryTargetHandler.TargetName)
```

<a id="sym-1446556"></a>

## TSceneSnapQueryTargetHandler::SnapPosition

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 210 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

Возвращает результат FSceneSnapQueryTargetHandler::SnapPosition с аргументами InRequest, OutResults. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает FSceneSnapQueryTargetHandler::SnapPosition(InRequest, OutResults)
```

<a id="sym-1446557"></a>

## TSceneSnapQueryTargetHandler::SnapPosition

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 211 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 211–211

```
211 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446558"></a>

## TSceneSnapQueryTargetHandler::SnapPosition

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 212 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapPosition(const TargetRequestParametersType & InTargetRequest,const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 212–212

```
212 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446559"></a>

## TSceneSnapQueryTargetHandler::SnapPositionAxis

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 214 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapPositionAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 214–214

```
214 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446560"></a>

## TSceneSnapQueryTargetHandler::SnapPositionAxis

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 215 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapPositionAxis(const TargetRequestParametersType & InTargetRequest,const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 215–215

```
215 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446561"></a>

## TSceneSnapQueryTargetHandler::SnapRotation

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 217 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapRotation(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

Возвращает результат FSceneSnapQueryTargetHandler::SnapRotation с аргументами InRequest, OutResults. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает FSceneSnapQueryTargetHandler::SnapRotation(InRequest, OutResults)
```

<a id="sym-1446562"></a>

## TSceneSnapQueryTargetHandler::SnapRotation

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 218 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapRotation(const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 218–218

```
218 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446563"></a>

## TSceneSnapQueryTargetHandler::SnapRotation

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 219 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapRotation(const TargetRequestParametersType & InTargetRequest,const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 219–219

```
219 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446564"></a>

## TSceneSnapQueryTargetHandler::SnapRotationAxisAngle

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 221 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapRotationAxisAngle(const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

AST · строки 221–221

```
221 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446565"></a>

## TSceneSnapQueryTargetHandler::SnapRotationAxisAngle

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 222 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapRotationAxisAngle(const TargetRequestParametersType & InTargetRequest,const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

AST · строки 222–222

```
222 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446566"></a>

## TSceneSnapQueryTargetHandler::SnapScale

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 224 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapScale(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

Возвращает результат FSceneSnapQueryTargetHandler::SnapScale с аргументами InRequest, OutResults. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает FSceneSnapQueryTargetHandler::SnapScale(InRequest, OutResults)
```

<a id="sym-1446567"></a>

## TSceneSnapQueryTargetHandler::SnapScale

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 225 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapScale(const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 225–225

```
225 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446568"></a>

## TSceneSnapQueryTargetHandler::SnapScale

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 226 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapScale(const TargetRequestParametersType & InTargetRequest,const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList=EAxisList::All) const
```

AST · строки 226–226

```
226 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446569"></a>

## TSceneSnapQueryTargetHandler::SnapScaleAxis

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 228 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapScaleAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 228–228

```
228 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446570"></a>

## TSceneSnapQueryTargetHandler::SnapScaleAxis

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 229 · function

```
ESceneSnapQueryTargetResult TSceneSnapQueryTargetHandler::SnapScaleAxis(const TargetRequestParametersType & InTargetRequest,const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 229–229

```
229 Возвращает ESceneSnapQueryTargetResult::Unsupported
```

<a id="sym-1446571"></a>

## FSceneSnapQueryRequest::GetResultCoordinateSpace

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 298 · prototype

```
EToolContextCoordinateSystem FSceneSnapQueryRequest::GetResultCoordinateSpace() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444627)

Комментарий исходника

```
@return The ResultCoordinateSpace if set, otherwise the RequestCoordinateSpace
```

<a id="sym-1446572"></a>

## FSceneSnapQueryResult::GetCoordinateSpace

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 334 · prototype

```
EToolContextCoordinateSystem FSceneSnapQueryResult::GetCoordinateSpace(const FSceneSnapQueryRequest & InFromRequest) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444628)

Комментарий исходника

```
@return The CoordinateSpace if set, otherwise the ResultCoordinateSpace from the provided request
```

<a id="sym-1446573"></a>

## USceneSnappingManager::ExecuteSceneHitQuery

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 360 · function

```
bool USceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & Request,FSceneHitQueryResult & ResultOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 360–363

```
362 Возвращает false
```

<a id="sym-1446574"></a>

## USceneSnappingManager::ExecuteSceneHitQuery

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 372 · function

```
bool USceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & Request,TArray<FSceneHitQueryResult> & ResultsOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 372–375

```
374 Возвращает false
```

<a id="sym-1446575"></a>

## USceneSnappingManager::ExecuteSceneSnapQuery

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 384 · function

```
bool USceneSnappingManager::ExecuteSceneSnapQuery(const FSceneSnapQueryRequest & Request,TArray<FSceneSnapQueryResult> & ResultsOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 384–387

```
386 Возвращает false
```

<a id="sym-1446576"></a>

## USceneSnappingManager::Find

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 394 · prototype

```
USceneSnappingManager * USceneSnappingManager::Find(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444629)

Комментарий исходника

```
@return existing USceneSnappingManager registered in context store via the ToolManager, or nullptr if not found
```

<a id="sym-1446577"></a>

## USceneSnappingManager::Find

Source/Runtime/InteractiveToolsFramework/Public/SceneQueries/SceneSnappingManager.h, строка 399 · prototype

```
USceneSnappingManager * USceneSnappingManager::Find(UInteractiveGizmoManager * GizmoManager)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444630)

Комментарий исходника

```
@return existing USceneSnappingManager registered in context store via the ToolManager, or nullptr if not found
```

<a id="sym-1446578"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FSelectionSetModifiedSignature,USelectionSet *)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FSelectionSetModifiedSignature,USelectionSet *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1446579"></a>

## USelectionSet::GetOnModified

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 39 · function

```
FSelectionSetModifiedSignature & USelectionSet::GetOnModified()
```

Границы Ctags · строки 39–42

```
41 Возвращает OnModified
```

<a id="sym-1446580"></a>

## USelectionSet::NotifySelectionSetModified

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 45 · function

```
void USelectionSet::NotifySelectionSetModified()
```

Передаёт управление OnModified.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает OnModified.Broadcast(this)
```

<a id="sym-1446581"></a>

## UMeshSelectionSet::UMeshSelectionSet

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 75 · prototype

```
UMeshSelectionSet::UMeshSelectionSet()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444631)

<a id="sym-1446582"></a>

## UMeshSelectionSet::GetElements

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 92 · prototype

```
TArray<int> & UMeshSelectionSet::GetElements(EMeshSelectionElementType ElementType)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444632)

Комментарий исходника

```
@return current selected elements of the given ElementType
```

<a id="sym-1446583"></a>

## UMeshSelectionSet::GetElements

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 95 · prototype

```
const TArray<int> & UMeshSelectionSet::GetElements(EMeshSelectionElementType ElementType) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444633)

Комментарий исходника

```
@return current selected elements of the given ElementType
```

<a id="sym-1446584"></a>

## UMeshSelectionSet::AddIndices

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 101 · prototype

```
void UMeshSelectionSet::AddIndices(EMeshSelectionElementType ElementType,const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444634)

Комментарий исходника

```
Add list of Indices to the current selection for the given ElementType
@warning no duplicate detection is currently done
```

<a id="sym-1446585"></a>

## UMeshSelectionSet::AddIndices

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 107 · prototype

```
void UMeshSelectionSet::AddIndices(EMeshSelectionElementType ElementType,const TSet<int32> & Indices)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444635)

Комментарий исходника

```
Add list of Indices to the current selection for the given ElementType
@warning no duplicate detection is currently done
```

<a id="sym-1446586"></a>

## UMeshSelectionSet::RemoveIndices

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 113 · prototype

```
void UMeshSelectionSet::RemoveIndices(EMeshSelectionElementType ElementType,const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444636)

Комментарий исходника

```
Remove list of Indices from the current selection for the given ElementType
```

<a id="sym-1446587"></a>

## UMeshSelectionSet::RemoveIndices

Source/Runtime/InteractiveToolsFramework/Public/SelectionSet.h, строка 118 · prototype

```
void UMeshSelectionSet::RemoveIndices(EMeshSelectionElementType ElementType,const TSet<int32> & Indices)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444637)

Комментарий исходника

```
Remove list of Indices from the current selection for the given ElementType
```

<a id="sym-1446588"></a>

## USingleSelectionTool::SetTarget

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 20 · function

```
void USingleSelectionTool::SetTarget(UToolTarget * TargetIn)
```

Выполняет присваивание Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Target значение TargetIn
```

<a id="sym-1446589"></a>

## USingleSelectionTool::GetTarget

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 28 · function

```
UToolTarget * USingleSelectionTool::GetTarget()
```

AST · строки 28–31

```
30 Возвращает Target
```

<a id="sym-1446590"></a>

## USingleSelectionTool::AreAllTargetsValid

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 36 · function

```
bool USingleSelectionTool::AreAllTargetsValid() const
```

AST · строки 36–39

```
38 Возвращает Target ? Target->IsValid() : false
```

<a id="sym-1446591"></a>

## USingleSelectionTool::CanAccept

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 43 · function

```
bool USingleSelectionTool::CanAccept() const
```

Возвращает результат AreAllTargetsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает AreAllTargetsValid()
```

<a id="sym-1446592"></a>

## USingleSelectionTool::SupportsWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 56 · prototype

```
bool USingleSelectionTool::SupportsWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444353)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-1446593"></a>

## USingleSelectionTool::GetWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 57 · prototype

```
FBox USingleSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444354)

<a id="sym-1446594"></a>

## USingleSelectionTool::SupportsWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 58 · prototype

```
bool USingleSelectionTool::SupportsWorldSpaceFocusPoint()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444355)

<a id="sym-1446595"></a>

## USingleSelectionTool::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Public/SingleSelectionTool.h, строка 59 · prototype

```
bool USingleSelectionTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444356)

<a id="sym-1446596"></a>

## IAssetBackedTarget::GetSourceData

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/AssetBackedTarget.h, строка 26 · prototype

```
UObject * IAssetBackedTarget::GetSourceData() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446597"></a>

## IAssetBackedTarget::HasSameSourceData

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/AssetBackedTarget.h, строка 28 · function

```
bool IAssetBackedTarget::HasSameSourceData(UToolTarget * OtherTarget) const
```

AST · строки 28–32

```
30 Объявляет — IAssetBackedTarget* OtherAsset = Cast<IAssetBackedTarget>(OtherTarget);
31 Возвращает OtherAsset && GetSourceData() == OtherAsset->GetSourceData()
```

<a id="sym-1446598"></a>

## FComponentMaterialSet::operator !=

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MaterialProvider.h, строка 19 · function

```
bool FComponentMaterialSet::operator !=(const FComponentMaterialSet & Other) const
```

Результат определяет оператор != для левого операнда Materials и правого операнда Other.Materials.

AST · строки 19–22

```
21 Возвращает Materials != Other.Materials
```

<a id="sym-1446599"></a>

## IMaterialProvider::GetNumMaterials

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MaterialProvider.h, строка 38 · prototype

```
int32 IMaterialProvider::GetNumMaterials() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446600"></a>

## IMaterialProvider::GetMaterial

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MaterialProvider.h, строка 45 · prototype

```
UMaterialInterface * IMaterialProvider::GetMaterial(int32 MaterialIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446601"></a>

## IMaterialProvider::GetMaterialSet

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MaterialProvider.h, строка 53 · prototype

```
void IMaterialProvider::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bPreferAssetMaterials=false) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446602"></a>

## IMaterialProvider::CommitMaterialSetUpdate

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MaterialProvider.h, строка 70 · prototype

```
bool IMaterialProvider::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446603"></a>

## IMeshDescriptionCommitter::CommitMeshDescription

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionCommitter.h, строка 28 · function

```
bool IMeshDescriptionCommitter::CommitMeshDescription(const FMeshDescription & Mesh,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

AST · строки 28–42

```
32 Объявляет — bool bSuccess = false;
33 Вызывает CommitMeshDescription([&](const FCommitterParams& CommitParams) { if (CommitParams.MeshDescriptionOut) { *CommitParams.MeshDescriptionOut = Mesh; bSuccess = true; } }, CommitParams)
41 Возвращает bSuccess
```

<a id="sym-1446604"></a>

## IMeshDescriptionCommitter::CommitMeshDescription::__anon5d0589e70102

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionCommitter.h, строка 34 · function

```
IMeshDescriptionCommitter::CommitMeshDescription::__anon5d0589e70102(const FCommitterParams& CommitParams)
```

Лямбда AST · строки 34–40

```
33 Захват лямбды — [&]
35 Если (CommitParams.MeshDescriptionOut)
37   Записывает в *CommitParams.MeshDescriptionOut значение Mesh
38   Записывает в bSuccess значение true
```

<a id="sym-1446605"></a>

## IMeshDescriptionCommitter::CommitMeshDescription

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionCommitter.h, строка 48 · function

```
bool IMeshDescriptionCommitter::CommitMeshDescription(FMeshDescription && Mesh,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

AST · строки 48–62

```
52 Объявляет — bool bSuccess = false;
53 Вызывает CommitMeshDescription([&](const FCommitterParams& CommitParams) { if (CommitParams.MeshDescriptionOut) { *CommitParams.MeshDescriptionOut = MoveTemp(Mesh); bSuccess = true; } }, CommitParams)
61 Возвращает bSuccess
```

<a id="sym-1446606"></a>

## IMeshDescriptionCommitter::CommitMeshDescription::__anon5d0589e70202

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionCommitter.h, строка 54 · function

```
IMeshDescriptionCommitter::CommitMeshDescription::__anon5d0589e70202(const FCommitterParams& CommitParams)
```

Лямбда AST · строки 54–60

```
53 Захват лямбды — [&]
55 Если (CommitParams.MeshDescriptionOut)
57   Записывает в *CommitParams.MeshDescriptionOut значение MoveTemp(Mesh)
58   Записывает в bSuccess значение true
```

<a id="sym-1446607"></a>

## IMeshDescriptionCommitter::GetPolygonGroupToMaterialIndexMap

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionCommitter.h, строка 67 · function

```
TArray<int32> IMeshDescriptionCommitter::GetPolygonGroupToMaterialIndexMap() const
```

AST · строки 67–70

```
69 Возвращает TArray<int32>()
```

<a id="sym-1446608"></a>

## IMeshDescriptionCommitter::CommitMeshDescription

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionCommitter.h, строка 91 · prototype

```
void IMeshDescriptionCommitter::CommitMeshDescription(const FCommitter & Committer,const FCommitMeshParameters & CommitParams=FCommitMeshParameters ())
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446609"></a>

## IMeshDescriptionProvider::GetMeshDescription

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 28 · prototype

```
const FMeshDescription * IMeshDescriptionProvider::GetMeshDescription(const FGetMeshParameters & GetMeshParams=FGetMeshParameters ())
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446610"></a>

## IMeshDescriptionProvider::GetEmptyMeshDescription

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 39 · prototype

```
FMeshDescription IMeshDescriptionProvider::GetEmptyMeshDescription()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446611"></a>

## IMeshDescriptionProvider::GetMeshDescriptionCopy

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 44 · function

```
FMeshDescription IMeshDescriptionProvider::GetMeshDescriptionCopy(const FGetMeshParameters & GetMeshParams)
```

AST · строки 44–47

```
46 Возвращает *GetMeshDescription(GetMeshParams)
```

<a id="sym-1446612"></a>

## IMeshDescriptionProvider::GetAvailableLODs

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 53 · function

```
TArray<EMeshLODIdentifier> IMeshDescriptionProvider::GetAvailableLODs(bool bSkipAutoGenerated=true) const
```

AST · строки 53–58

```
55 Объявляет — TArray<EMeshLODIdentifier> DefaultLODArray;
56 Вызывает DefaultLODArray.Add(EMeshLODIdentifier::Default)
57 Возвращает DefaultLODArray
```

<a id="sym-1446613"></a>

## IMeshDescriptionProvider::GetMeshDescriptionLOD

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 63 · function

```
EMeshLODIdentifier IMeshDescriptionProvider::GetMeshDescriptionLOD() const
```

AST · строки 63–66

```
65 Возвращает EMeshLODIdentifier::Default
```

<a id="sym-1446614"></a>

## IMeshDescriptionProvider::SupportsLODs

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 71 · function

```
bool IMeshDescriptionProvider::SupportsLODs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-1446615"></a>

## IMeshDescriptionProvider::GetPolygonGroupToMaterialIndexMap

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshDescriptionProvider.h, строка 79 · function

```
TArray<int32> IMeshDescriptionProvider::GetPolygonGroupToMaterialIndexMap() const
```

AST · строки 79–82

```
81 Возвращает TArray<int32>()
```

<a id="sym-1446616"></a>

## FGetMeshParameters::FGetMeshParameters

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshTargetInterfaceTypes.h, строка 34 · prototype

```
FGetMeshParameters::FGetMeshParameters()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446617"></a>

## FGetMeshParameters::FGetMeshParameters

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshTargetInterfaceTypes.h, строка 35 · function

```
FGetMeshParameters::FGetMeshParameters(bool bHaveRequestLOD,EMeshLODIdentifier RequestLOD)
```

AST · строки 35–37

```
36 Инициализирует — : bHaveRequestLOD(bHaveRequestLOD), RequestLOD(RequestLOD)
37 Пустое тело функции.
```

<a id="sym-1446618"></a>

## FCommitMeshParameters::FCommitMeshParameters

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshTargetInterfaceTypes.h, строка 58 · prototype

```
FCommitMeshParameters::FCommitMeshParameters()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446619"></a>

## FCommitMeshParameters::FCommitMeshParameters

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/MeshTargetInterfaceTypes.h, строка 59 · function

```
FCommitMeshParameters::FCommitMeshParameters(bool bHaveTargetLOD,EMeshLODIdentifier TargetLOD)
```

AST · строки 59–61

```
59 Инициализирует — : bHaveTargetLOD(bHaveTargetLOD), TargetLOD(TargetLOD)
61 Пустое тело функции.
```

<a id="sym-1446620"></a>

## IPhysicsDataSource::GetBodySetup

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/PhysicsDataSource.h, строка 31 · prototype

```
UBodySetup * IPhysicsDataSource::GetBodySetup() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446621"></a>

## IPhysicsDataSource::GetComplexCollisionProvider

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/PhysicsDataSource.h, строка 37 · prototype

```
IInterface_CollisionDataProvider * IPhysicsDataSource::GetComplexCollisionProvider() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446622"></a>

## IPrimitiveComponentBackedTarget::GetOwnerComponent

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/PrimitiveComponentBackedTarget.h, строка 31 · prototype

```
UPrimitiveComponent * IPrimitiveComponentBackedTarget::GetOwnerComponent() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446623"></a>

## IPrimitiveComponentBackedTarget::HitTestComponent

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/PrimitiveComponentBackedTarget.h, строка 39 · prototype

```
bool IPrimitiveComponentBackedTarget::HitTestComponent(const FRay & WorldRay,FHitResult & OutHit) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446624"></a>

## ISceneComponentBackedTarget::GetOwnerSceneComponent

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/SceneComponentBackedTarget.h, строка 28 · prototype

```
USceneComponent * ISceneComponentBackedTarget::GetOwnerSceneComponent() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446625"></a>

## ISceneComponentBackedTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/SceneComponentBackedTarget.h, строка 31 · prototype

```
AActor * ISceneComponentBackedTarget::GetOwnerActor() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446626"></a>

## ISceneComponentBackedTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/SceneComponentBackedTarget.h, строка 37 · prototype

```
void ISceneComponentBackedTarget::SetOwnerVisibility(bool bVisible) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446627"></a>

## ISceneComponentBackedTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/SceneComponentBackedTarget.h, строка 43 · prototype

```
FTransform ISceneComponentBackedTarget::GetWorldTransform() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446628"></a>

## ISkeletalMeshBackedTarget::GetSourceData

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/SkeletalMeshBackedTarget.h, строка 26 · function

```
UObject * ISkeletalMeshBackedTarget::GetSourceData() const
```

Возвращает результат GetSkeletalMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает GetSkeletalMesh()
```

<a id="sym-1446629"></a>

## ISkeletalMeshBackedTarget::GetSkeletalMesh

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/SkeletalMeshBackedTarget.h, строка 34 · prototype

```
USkeletalMesh * ISkeletalMeshBackedTarget::GetSkeletalMesh() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446630"></a>

## IStaticMeshBackedTarget::GetSourceData

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/StaticMeshBackedTarget.h, строка 27 · function

```
UObject * IStaticMeshBackedTarget::GetSourceData() const
```

Возвращает результат GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetStaticMesh()
```

<a id="sym-1446631"></a>

## IStaticMeshBackedTarget::GetStaticMesh

Source/Runtime/InteractiveToolsFramework/Public/TargetInterfaces/StaticMeshBackedTarget.h, строка 35 · prototype

```
UStaticMesh * IStaticMeshBackedTarget::GetStaticMesh() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446632"></a>

## ToolBuilderUtil::CountComponents

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 19 · prototype

```
int ToolBuilderUtil::CountComponents(const FToolBuilderState & InputState,const TFunction<bool (UActorComponent *)> & Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444638)

<a id="sym-1446633"></a>

## ToolBuilderUtil::FindFirstComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 23 · prototype

```
UActorComponent * ToolBuilderUtil::FindFirstComponent(const FToolBuilderState & InputState,const TFunction<bool (UActorComponent *)> & Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444640)

<a id="sym-1446634"></a>

## ToolBuilderUtil::FindAllComponents

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 27 · prototype

```
TArray<UActorComponent * > ToolBuilderUtil::FindAllComponents(const FToolBuilderState & InputState,const TFunction<bool (UActorComponent *)> & Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444641)

<a id="sym-1446635"></a>

## ToolBuilderUtil::CountSelectedComponentsOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 32 · prototype

```
int ToolBuilderUtil::CountSelectedComponentsOfType(const FToolBuilderState & InputState)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446645)

Комментарий исходника

```
Count number of components of given type. If Component selection is not empty, returns that count, otherwise counts in all selected Actors
```

<a id="sym-1446636"></a>

## ToolBuilderUtil::FindFirstComponentOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 36 · prototype

```
ComponentType * ToolBuilderUtil::FindFirstComponentOfType(const FToolBuilderState & InputState)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446647)

Комментарий исходника

```
First first available component of given type. Searches Components selection list first, then all Actors
```

<a id="sym-1446637"></a>

## ToolBuilderUtil::EnumerateComponents

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 39 · prototype

```
void ToolBuilderUtil::EnumerateComponents(const FToolBuilderState & InputState,TFunctionRef<void (UActorComponent *)> ComponentFunc)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444645)

<a id="sym-1446638"></a>

## ToolBuilderUtil::CountActors

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 43 · prototype

```
int32 ToolBuilderUtil::CountActors(const FToolBuilderState & InputState,const TFunction<bool (AActor *)> & Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444647)

<a id="sym-1446639"></a>

## ToolBuilderUtil::FindFirstActor

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 47 · prototype

```
AActor * ToolBuilderUtil::FindFirstActor(const FToolBuilderState & InputState,const TFunction<bool (AActor *)> & Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444648)

<a id="sym-1446640"></a>

## ToolBuilderUtil::FindAllActors

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 51 · prototype

```
TArray<AActor * > ToolBuilderUtil::FindAllActors(const FToolBuilderState & InputState,const TFunction<bool (AActor *)> & Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444649)

<a id="sym-1446641"></a>

## ToolBuilderUtil::CountSelectedActorsOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 55 · prototype

```
int ToolBuilderUtil::CountSelectedActorsOfType(const FToolBuilderState & InputState)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446649)

Комментарий исходника

```
Count number of selected Actors of given type.
```

<a id="sym-1446642"></a>

## ToolBuilderUtil::FindFirstActorOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 59 · prototype

```
ActorType * ToolBuilderUtil::FindFirstActorOfType(const FToolBuilderState & InputState)
```

[Разбор связанной реализации](symbols-1447.md#sym-1446651)

Комментарий исходника

```
Find first first available Actor of given type, or return nullptr if not found
```

<a id="sym-1446643"></a>

## ToolBuilderUtil::ComponentTypeCouldHaveUVs

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 63 · prototype

```
bool ToolBuilderUtil::ComponentTypeCouldHaveUVs(const UActorComponent & Component)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444650)

<a id="sym-1446644"></a>

## ToolBuilderUtil::IsVolume

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 67 · prototype

```
bool ToolBuilderUtil::IsVolume(const UActorComponent & Component)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444651)

<a id="sym-1446645"></a>

## ToolBuilderUtil::CountSelectedComponentsOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 74 · function

```
int ToolBuilderUtil::CountSelectedComponentsOfType(const FToolBuilderState & InputState)
```

AST · строки 74–77

```
76 Возвращает CountComponents(InputState, [](UActorComponent* Component) { return Cast<ComponentType>(Component) != nullptr; })
```

<a id="sym-1446646"></a>

## ToolBuilderUtil::CountSelectedComponentsOfType::__anon8d4feb6b0102

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 76 · function

```
ToolBuilderUtil::CountSelectedComponentsOfType::__anon8d4feb6b0102(UActorComponent* Component)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает Cast<ComponentType>(Component) != nullptr
```

<a id="sym-1446647"></a>

## ToolBuilderUtil::FindFirstComponentOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 80 · function

```
ComponentType * ToolBuilderUtil::FindFirstComponentOfType(const FToolBuilderState & InputState)
```

AST · строки 80–83

```
82 Возвращает static_cast<ComponentType*>(FindFirstComponent(InputState, [](UActorComponent* Component) { return Cast<ComponentType>(Component) != nullptr; }))
```

<a id="sym-1446648"></a>

## ToolBuilderUtil::FindFirstComponentOfType::__anon8d4feb6b0202

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 82 · function

```
ToolBuilderUtil::FindFirstComponentOfType::__anon8d4feb6b0202(UActorComponent* Component)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает Cast<ComponentType>(Component) != nullptr
```

<a id="sym-1446649"></a>

## ToolBuilderUtil::CountSelectedActorsOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 86 · function

```
int ToolBuilderUtil::CountSelectedActorsOfType(const FToolBuilderState & InputState)
```

AST · строки 86–89

```
88 Возвращает CountActors(InputState, [](AActor* Actor) { return Cast<ActorType>(Actor) != nullptr; })
```

<a id="sym-1446650"></a>

## ToolBuilderUtil::CountSelectedActorsOfType::__anon8d4feb6b0302

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 88 · function

```
ToolBuilderUtil::CountSelectedActorsOfType::__anon8d4feb6b0302(AActor* Actor)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает Cast<ActorType>(Actor) != nullptr
```

<a id="sym-1446651"></a>

## ToolBuilderUtil::FindFirstActorOfType

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 92 · function

```
ActorType * ToolBuilderUtil::FindFirstActorOfType(const FToolBuilderState & InputState)
```

AST · строки 92–96

```
94 Объявляет — AActor* Found = FindFirstActor(InputState, [](AActor* Actor) { return Cast<ActorType>(Actor) != nullptr; });
95 Возвращает (Found != nullptr) ? Cast<ActorType>(Found) : nullptr
```

<a id="sym-1446652"></a>

## ToolBuilderUtil::FindFirstActorOfType::__anon8d4feb6b0402

Source/Runtime/InteractiveToolsFramework/Public/ToolBuilderUtil.h, строка 94 · function

```
ToolBuilderUtil::FindFirstActorOfType::__anon8d4feb6b0402(AActor* Actor)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает Cast<ActorType>(Actor) != nullptr
```

<a id="sym-1446653"></a>

## FToolBuilderState::FToolBuilderState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 69 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FToolBuilderState::FToolBuilderState()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446654"></a>

## FToolBuilderState::FToolBuilderState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 70 · prototype

```
FToolBuilderState::FToolBuilderState(FToolBuilderState &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446655"></a>

## FToolBuilderState::FToolBuilderState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 71 · prototype

```
FToolBuilderState::FToolBuilderState(const FToolBuilderState &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446656"></a>

## FToolBuilderState::operator =

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 72 · prototype

```
FToolBuilderState & FToolBuilderState::operator =(FToolBuilderState &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1446657"></a>

## FToolBuilderState::operator =

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 73 · prototype

```
FToolBuilderState & FToolBuilderState::operator =(const FToolBuilderState &)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1446658"></a>

## FViewCameraState::Right

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 102 · function

```
FVector FViewCameraState::Right() const
```

Возвращает результат Orientation.GetAxisY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Orientation.GetAxisY()
```

<a id="sym-1446659"></a>

## FViewCameraState::Up

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 104 · function

```
FVector FViewCameraState::Up() const
```

Возвращает результат Orientation.GetAxisZ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает Orientation.GetAxisZ()
```

<a id="sym-1446660"></a>

## FViewCameraState::Forward

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 106 · function

```
FVector FViewCameraState::Forward() const
```

Возвращает результат Orientation.GetAxisX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает Orientation.GetAxisX()
```

<a id="sym-1446661"></a>

## FViewCameraState::GetPDIScalingFactor

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 109 · function

```
float FViewCameraState::GetPDIScalingFactor() const
```

AST · строки 109–109

```
109 Возвращает HorizontalFOVDegrees / 90.0f
```

<a id="sym-1446662"></a>

## FViewCameraState::GetFOVAngleNormalizationFactor

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 112 · function

```
float FViewCameraState::GetFOVAngleNormalizationFactor() const
```

AST · строки 112–112

```
112 Возвращает HorizontalFOVDegrees / 90.0f
```

<a id="sym-1446663"></a>

## FToolContextSnappingConfiguration::IsPositionGridSnappingActive

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 178 · function

```
bool FToolContextSnappingConfiguration::IsPositionGridSnappingActive() const
```

AST · строки 178–178

```
178 Возвращает bIsSnappingActive && bEnablePositionGridSnapping
```

<a id="sym-1446664"></a>

## FToolContextSnappingConfiguration::IsRotationGridSnappingActive

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 188 · function

```
bool FToolContextSnappingConfiguration::IsRotationGridSnappingActive() const
```

AST · строки 188–188

```
188 Возвращает bIsSnappingActive && bEnableRotationGridSnapping
```

<a id="sym-1446665"></a>

## FToolContextSnappingConfiguration::IsScaleGridSnappingActive

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 198 · function

```
bool FToolContextSnappingConfiguration::IsScaleGridSnappingActive() const
```

AST · строки 198–198

```
198 Возвращает bIsSnappingActive && bEnableScaleGridSnapping
```

<a id="sym-1446666"></a>

## FToolContextSnappingConfiguration::IsObjectTransformSnappingActive

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 216 · function

```
bool FToolContextSnappingConfiguration::IsObjectTransformSnappingActive() const
```

AST · строки 216–216

```
216 Возвращает bIsSnappingActive && ObjectTransform.bEnable
```

<a id="sym-1446667"></a>

## UToolsContextCursorAPI::UToolsContextCursorAPI

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 238 · function

```
UToolsContextCursorAPI::UToolsContextCursorAPI()
```

AST · строки 238–243

```
240 Записывает в CursorOverrideShape значение EMouseCursor::Default
241 Записывает в CursorOverrideWidget значение nullptr
242 Записывает в bIsCursorOverridden значение false
```

<a id="sym-1446668"></a>

## UToolsContextCursorAPI::~UToolsContextCursorAPI

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 245 · prototype

```
UToolsContextCursorAPI::~UToolsContextCursorAPI()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446669"></a>

## UToolsContextCursorAPI::GetCurrentCursorOverride

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 247 · function

```
EMouseCursor::Type UToolsContextCursorAPI::GetCurrentCursorOverride() const
```

AST · строки 247–250

```
249 Возвращает CursorOverrideShape
```

<a id="sym-1446670"></a>

## UToolsContextCursorAPI::GetCurrentCursorOverrideWidget

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 252 · function

```
TSharedPtr<SWidget> UToolsContextCursorAPI::GetCurrentCursorOverrideWidget() const
```

AST · строки 252–255

```
254 Возвращает CursorOverrideWidget
```

<a id="sym-1446671"></a>

## UToolsContextCursorAPI::IsCursorOverridden

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 257 · function

```
bool UToolsContextCursorAPI::IsCursorOverridden() const
```

AST · строки 257–260

```
259 Возвращает bIsCursorOverridden
```

<a id="sym-1446672"></a>

## UToolsContextCursorAPI::SetCursorOverride

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 262 · function

```
void UToolsContextCursorAPI::SetCursorOverride(EMouseCursor::Type CursorOverride)
```

AST · строки 262–266

```
264 Записывает в bIsCursorOverridden значение true
265 Записывает в CursorOverrideShape значение CursorOverride
```

<a id="sym-1446673"></a>

## UToolsContextCursorAPI::SetCursorOverrideWidget

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 268 · function

```
void UToolsContextCursorAPI::SetCursorOverrideWidget(const TSharedRef<SWidget> & InCursorOverrideWidget)
```

AST · строки 268–273

```
270 Записывает в bIsCursorOverridden значение true
271 Записывает в CursorOverrideShape значение EMouseCursor::Custom
272 Записывает в CursorOverrideWidget значение InCursorOverrideWidget
```

<a id="sym-1446674"></a>

## UToolsContextCursorAPI::SetUseSoftwareCursor

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 275 · function

```
void UToolsContextCursorAPI::SetUseSoftwareCursor(const TOptional<bool> & InUseSoftwareCursorOverride)
```

Выполняет присваивание UseSoftwareCursorOverride из InUseSoftwareCursorOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–278

```
277 Записывает в UseSoftwareCursorOverride значение InUseSoftwareCursorOverride
```

<a id="sym-1446675"></a>

## UToolsContextCursorAPI::GetUseSoftwareCursorOverride

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 280 · function

```
TOptional<bool> UToolsContextCursorAPI::GetUseSoftwareCursorOverride() const
```

AST · строки 280–283

```
282 Возвращает UseSoftwareCursorOverride
```

<a id="sym-1446676"></a>

## UToolsContextCursorAPI::ClearCursorOverride

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 286 · function

```
void UToolsContextCursorAPI::ClearCursorOverride()
```

AST · строки 286–292

```
288 Записывает в bIsCursorOverridden значение false
289 Записывает в CursorOverrideShape значение EMouseCursor::Default
290 Записывает в CursorOverrideWidget значение nullptr
291 Вызывает UseSoftwareCursorOverride.Reset()
```

<a id="sym-1446677"></a>

## IToolsContextQueriesAPI::~IToolsContextQueriesAPI

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 302 · prototype

```
IToolsContextQueriesAPI::~IToolsContextQueriesAPI()
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446678"></a>

## IToolsContextQueriesAPI::GetCurrentEditingWorld

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 307 · prototype

```
UWorld * IToolsContextQueriesAPI::GetCurrentEditingWorld() const
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446679"></a>

## IToolsContextQueriesAPI::GetCurrentSelectionState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 313 · prototype

```
void IToolsContextQueriesAPI::GetCurrentSelectionState(FToolBuilderState & StateOut) const
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446680"></a>

## IToolsContextQueriesAPI::GetCurrentViewState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 319 · prototype

```
void IToolsContextQueriesAPI::GetCurrentViewState(FViewCameraState & StateOut) const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446681"></a>

## IToolsContextQueriesAPI::GetCurrentCoordinateSystem

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 324 · function

```
EToolContextCoordinateSystem IToolsContextQueriesAPI::GetCurrentCoordinateSystem() const
```

AST · строки 324–324

```
324 Возвращает EToolContextCoordinateSystem::World
```

<a id="sym-1446682"></a>

## IToolsContextQueriesAPI::GetCurrentTransformGizmoMode

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 329 · function

```
EToolContextTransformGizmoMode IToolsContextQueriesAPI::GetCurrentTransformGizmoMode() const
```

AST · строки 329–329

```
329 Возвращает EToolContextTransformGizmoMode::Combined
```

<a id="sym-1446683"></a>

## IToolsContextQueriesAPI::GetCurrentSnappingSettings

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 334 · function

```
FToolContextSnappingConfiguration IToolsContextQueriesAPI::GetCurrentSnappingSettings() const
```

Возвращает результат FToolContextSnappingConfiguration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает FToolContextSnappingConfiguration()
```

<a id="sym-1446684"></a>

## IToolsContextQueriesAPI::GetStandardMaterial

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 341 · prototype

```
UMaterialInterface * IToolsContextQueriesAPI::GetStandardMaterial(EStandardToolContextMaterials MaterialType) const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446685"></a>

## IToolsContextQueriesAPI::GetHoveredViewport

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 346 · prototype

```
FViewport * IToolsContextQueriesAPI::GetHoveredViewport() const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446686"></a>

## IToolsContextQueriesAPI::GetFocusedViewport

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 351 · prototype

```
FViewport * IToolsContextQueriesAPI::GetFocusedViewport() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446687"></a>

## IToolsContextTransactionsAPI::~IToolsContextTransactionsAPI

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 408 · prototype

```
IToolsContextTransactionsAPI::~IToolsContextTransactionsAPI()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446688"></a>

## IToolsContextTransactionsAPI::DisplayMessage

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 415 · prototype

```
void IToolsContextTransactionsAPI::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446689"></a>

## IToolsContextTransactionsAPI::PostInvalidation

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 423 · prototype

```
void IToolsContextTransactionsAPI::PostInvalidation()
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446690"></a>

## IToolsContextTransactionsAPI::BeginUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 430 · prototype

```
void IToolsContextTransactionsAPI::BeginUndoTransaction(const FText & Description)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446691"></a>

## IToolsContextTransactionsAPI::EndUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 435 · prototype

```
void IToolsContextTransactionsAPI::EndUndoTransaction()
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446692"></a>

## IToolsContextTransactionsAPI::CancelUndoTransaction

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 440 · prototype

```
void IToolsContextTransactionsAPI::CancelUndoTransaction()
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446693"></a>

## IToolsContextTransactionsAPI::AppendChange

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 450 · prototype

```
void IToolsContextTransactionsAPI::AppendChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446694"></a>

## IToolsContextTransactionsAPI::RequestSelectionChange

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 459 · prototype

```
bool IToolsContextTransactionsAPI::RequestSelectionChange(const FSelectedObjectsChangeList & SelectionChange)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446695"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 471 · prototype

```
ENUM_CLASS_FLAGS(EViewInteractionState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1446696"></a>

## IToolsContextRenderAPI::~IToolsContextRenderAPI

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 482 · prototype

```
IToolsContextRenderAPI::~IToolsContextRenderAPI()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446697"></a>

## IToolsContextRenderAPI::GetPrimitiveDrawInterface

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 485 · prototype

```
FPrimitiveDrawInterface * IToolsContextRenderAPI::GetPrimitiveDrawInterface()
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446698"></a>

## IToolsContextRenderAPI::GetSceneView

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 488 · prototype

```
const FSceneView * IToolsContextRenderAPI::GetSceneView()
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446699"></a>

## IToolsContextRenderAPI::GetCameraState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 491 · prototype

```
FViewCameraState IToolsContextRenderAPI::GetCameraState()
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446700"></a>

## IToolsContextRenderAPI::GetViewInteractionState

Source/Runtime/InteractiveToolsFramework/Public/ToolContextInterfaces.h, строка 494 · prototype

```
EViewInteractionState IToolsContextRenderAPI::GetViewInteractionState()
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1446701"></a>

## FToolDataVisualizer::FToolDataVisualizer

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 39 · prototype

```
FToolDataVisualizer::FToolDataVisualizer()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444652)

<a id="sym-1446702"></a>

## FToolDataVisualizer::FToolDataVisualizer

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 40 · prototype

```
FToolDataVisualizer::FToolDataVisualizer(const FToolDataVisualizer &)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444653)

<a id="sym-1446703"></a>

## FToolDataVisualizer::~FToolDataVisualizer

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 41 · prototype

```
FToolDataVisualizer::~FToolDataVisualizer()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444654)

<a id="sym-1446704"></a>

## FToolDataVisualizer::BeginFrame

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 50 · prototype

```
void FToolDataVisualizer::BeginFrame(IToolsContextRenderAPI * RenderAPI,const FViewCameraState & CameraState)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444655)

Комментарий исходника

```
This must be called every frame to allow Visualizer to extract necessary rendering data/objects
```

<a id="sym-1446705"></a>

## FToolDataVisualizer::BeginFrame

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 53 · prototype

```
void FToolDataVisualizer::BeginFrame(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444656)

Комментарий исходника

```
This must be called every frame to allow Visualizer to extract necessary rendering data/objects
```

<a id="sym-1446706"></a>

## FToolDataVisualizer::EndFrame

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 56 · prototype

```
void FToolDataVisualizer::EndFrame()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444657)

Комментарий исходника

```
this should be called at the end of every frame to allow for necessary cleanup
```

<a id="sym-1446707"></a>

## FToolDataVisualizer::SetTransform

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 64 · prototype

```
void FToolDataVisualizer::SetTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444658)

Комментарий исходника

```
Clear transform stack and push the given Transform
```

<a id="sym-1446708"></a>

## FToolDataVisualizer::PushTransform

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 66 · prototype

```
void FToolDataVisualizer::PushTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444659)

Комментарий исходника

```
Push a Transform onto the transform stack
```

<a id="sym-1446709"></a>

## FToolDataVisualizer::PopTransform

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 68 · prototype

```
void FToolDataVisualizer::PopTransform()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444660)

Комментарий исходника

```
Pop a transform from the transform stack
```

<a id="sym-1446710"></a>

## FToolDataVisualizer::PopAllTransforms

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 70 · prototype

```
void FToolDataVisualizer::PopAllTransforms()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444661)

Комментарий исходника

```
Clear the transform stack to identity
```

<a id="sym-1446711"></a>

## FToolDataVisualizer::TransformP

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 73 · function

```
FVector FToolDataVisualizer::TransformP(const FVector & Point)
```

Возвращает результат TotalTransform.TransformPosition с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает TotalTransform.TransformPosition(Point)
```

<a id="sym-1446712"></a>

## FToolDataVisualizer::TransformV

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 79 · function

```
FVector FToolDataVisualizer::TransformV(const FVector & Vector)
```

Возвращает результат TotalTransform.TransformVector с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TotalTransform.TransformVector(Vector)
```

<a id="sym-1446713"></a>

## FToolDataVisualizer::TransformN

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 85 · function

```
FVector FToolDataVisualizer::TransformN(const FVector & Normal)
```

AST · строки 85–92

```
88 Объявляет — const FVector& S = TotalTransform.GetScale3D();
89 Объявляет — double DetSign = FMath::Sign(S.X*S.Y*S.Z);
90 Объявляет — FVector SafeInvS(S.Y*S.Z*DetSign, S.X*S.Z*DetSign, S.X*S.Y*DetSign);
91 Возвращает TotalTransform.TransformVectorNoScale((SafeInvS*Normal).GetSafeNormal())
```

<a id="sym-1446714"></a>

## FToolDataVisualizer::SetLineParameters

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 101 · function

```
void FToolDataVisualizer::SetLineParameters(const FLinearColor & Color,float Thickness,float InArrowHeadSize=4.0f)
```

AST · строки 101–106

```
103 Записывает в LineColor значение Color
104 Записывает в LineThickness значение Thickness
105 Записывает в ArrowHeadSize значение InArrowHeadSize
```

<a id="sym-1446715"></a>

## FToolDataVisualizer::SetPointParameters

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 109 · function

```
void FToolDataVisualizer::SetPointParameters(const FLinearColor & Color,float Size)
```

AST · строки 109–113

```
111 Записывает в PointColor значение Color
112 Записывает в PointSize значение Size
```

<a id="sym-1446716"></a>

## FToolDataVisualizer::DrawLine

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 123 · function

```
void FToolDataVisualizer::DrawLine(const PointType & A,const PointType & B)
```

AST · строки 123–126

```
125 Вызывает InternalDrawTransformedLine(TransformP((FVector)A), TransformP((FVector)B), LineColor, LineThickness, bDepthTested)
```

<a id="sym-1446717"></a>

## FToolDataVisualizer::DrawLine

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 130 · function

```
void FToolDataVisualizer::DrawLine(const PointType & A,const PointType & B,const FLinearColor & Color)
```

AST · строки 130–133

```
132 Вызывает InternalDrawTransformedLine(TransformP((FVector)A), TransformP((FVector)B), Color, LineThickness, bDepthTested)
```

<a id="sym-1446718"></a>

## FToolDataVisualizer::DrawLine

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 137 · function

```
void FToolDataVisualizer::DrawLine(const PointType & A,const PointType & B,const FLinearColor & Color,float LineThicknessIn)
```

AST · строки 137–140

```
139 Вызывает InternalDrawTransformedLine(TransformP((FVector)A), TransformP((FVector)B), Color, LineThicknessIn, bDepthTested)
```

<a id="sym-1446719"></a>

## FToolDataVisualizer::DrawLine

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 144 · function

```
void FToolDataVisualizer::DrawLine(const PointType & A,const PointType & B,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 144–147

```
146 Вызывает InternalDrawTransformedLine(TransformP((FVector)A), TransformP((FVector)B), Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446720"></a>

## FToolDataVisualizer::DrawDirectionalArrow

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 151 · function

```
void FToolDataVisualizer::DrawDirectionalArrow(const PointType & A,const PointType & B,const FVector & InNormal)
```

AST · строки 151–154

```
153 Вызывает InternalDrawDirectionalArrow(TransformP((FVector)A), TransformP((FVector)B), TransformN(InNormal), LineColor, ArrowHeadSize, LineThickness, bDepthTested)
```

<a id="sym-1446721"></a>

## FToolDataVisualizer::DrawDirectionalArrow

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 158 · function

```
void FToolDataVisualizer::DrawDirectionalArrow(const PointType & A,const PointType & B,const FVector & InNormal,const FLinearColor & Color)
```

AST · строки 158–161

```
160 Вызывает InternalDrawDirectionalArrow(TransformP((FVector)A), TransformP((FVector)B), TransformN(InNormal), Color, ArrowHeadSize, LineThickness, bDepthTested)
```

<a id="sym-1446722"></a>

## FToolDataVisualizer::DrawDirectionalArrow

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 165 · function

```
void FToolDataVisualizer::DrawDirectionalArrow(const PointType & A,const PointType & B,const FVector & InNormal,const FLinearColor & Color,float InArrowHeadSize,float LineThicknessIn)
```

AST · строки 165–168

```
167 Вызывает InternalDrawDirectionalArrow(TransformP((FVector)A), TransformP((FVector)B), TransformN(InNormal), Color, InArrowHeadSize, LineThicknessIn, bDepthTested)
```

<a id="sym-1446723"></a>

## FToolDataVisualizer::DrawDirectionalArrow

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 172 · function

```
void FToolDataVisualizer::DrawDirectionalArrow(const PointType & A,const PointType & B,const FVector & InNormal,const FLinearColor & Color,float InArrowHeadSize,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 172–175

```
174 Вызывает InternalDrawDirectionalArrow(TransformP((FVector)A), TransformP((FVector)B), TransformN(InNormal), Color, InArrowHeadSize, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446724"></a>

## FToolDataVisualizer::DrawPoint

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 180 · function

```
void FToolDataVisualizer::DrawPoint(const PointType & Position)
```

AST · строки 180–183

```
182 Вызывает InternalDrawTransformedPoint(TransformP((FVector)Position), PointColor, PointSize, bDepthTested)
```

<a id="sym-1446725"></a>

## FToolDataVisualizer::DrawPoint

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 187 · function

```
void FToolDataVisualizer::DrawPoint(const PointType & Position,const FLinearColor & Color)
```

AST · строки 187–190

```
189 Вызывает InternalDrawTransformedPoint(TransformP((FVector)Position), Color, PointSize, bDepthTested)
```

<a id="sym-1446726"></a>

## FToolDataVisualizer::DrawPoint

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 194 · function

```
void FToolDataVisualizer::DrawPoint(const PointType & Position,const FLinearColor & Color,float PointSizeIn,bool bDepthTestedIn)
```

AST · строки 194–197

```
196 Вызывает InternalDrawTransformedPoint(TransformP((FVector)Position), Color, PointSizeIn, bDepthTestedIn)
```

<a id="sym-1446727"></a>

## FToolDataVisualizer::DrawCircle

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 202 · function

```
void FToolDataVisualizer::DrawCircle(const PointType & Position,const PointType & Normal,float Radius,int Steps,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 202–205

```
204 Вызывает InternalDrawCircle((FVector)Position, (FVector)Normal, Radius, Steps, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446728"></a>

## FToolDataVisualizer::DrawViewFacingCircle

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 209 · function

```
void FToolDataVisualizer::DrawViewFacingCircle(const PointType & Position,float Radius,int Steps,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 209–212

```
211 Вызывает InternalDrawViewFacingCircle((FVector)Position, Radius, Steps, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446729"></a>

## FToolDataVisualizer::DrawArc

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 216 · function

```
void FToolDataVisualizer::DrawArc(const PointType & Position,const PointType & Normal,float Radius,int Steps,float MinAngle,float MaxAngle,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 216–219

```
218 Вызывает InternalDrawArc((FVector)Position, (FVector)Normal, Radius, Steps, MinAngle, MaxAngle, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446730"></a>

## FToolDataVisualizer::DrawViewFacingArc

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 223 · function

```
void FToolDataVisualizer::DrawViewFacingArc(const PointType & Position,float Radius,int Steps,float MinAngle,float MaxAngle,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 223–226

```
225 Вызывает InternalDrawViewFacingArc((FVector)Position, Radius, Steps, MinAngle, MaxAngle, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446731"></a>

## FToolDataVisualizer::DrawViewFacingX

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 230 · function

```
void FToolDataVisualizer::DrawViewFacingX(const PointType & Position,float Width)
```

AST · строки 230–233

```
232 Вызывает InternalDrawViewFacingX((FVector)Position, Width, LineColor, LineThickness, bDepthTested)
```

<a id="sym-1446732"></a>

## FToolDataVisualizer::DrawViewFacingX

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 237 · function

```
void FToolDataVisualizer::DrawViewFacingX(const PointType & Position,float Width,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 237–240

```
239 Вызывает InternalDrawViewFacingX((FVector)Position, Width, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446733"></a>

## FToolDataVisualizer::DrawWireCylinder

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 244 · function

```
void FToolDataVisualizer::DrawWireCylinder(const PointType & Position,const PointType & Normal,float Radius,float Height,int Steps,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 244–247

```
246 Вызывает InternalDrawWireCylinder((FVector)Position, (FVector)Normal, Radius, Height, Steps, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446734"></a>

## FToolDataVisualizer::DrawWireCylinder

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 251 · function

```
void FToolDataVisualizer::DrawWireCylinder(const PointType & Position,const PointType & Normal,float Radius,float Height,int Steps)
```

AST · строки 251–254

```
253 Вызывает InternalDrawWireCylinder((FVector)Position, (FVector)Normal, Radius, Height, Steps, LineColor, LineThickness, bDepthTested)
```

<a id="sym-1446735"></a>

## FToolDataVisualizer::DrawWireBox

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 257 · function

```
void FToolDataVisualizer::DrawWireBox(const FBox & Box)
```

Передаёт управление InternalDrawWireBox с аргументами Box, LineColor, LineThickness, bDepthTested. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает InternalDrawWireBox(Box, LineColor, LineThickness, bDepthTested)
```

<a id="sym-1446736"></a>

## FToolDataVisualizer::DrawWireBox

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 262 · function

```
void FToolDataVisualizer::DrawWireBox(const FBox & Box,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

Передаёт управление InternalDrawWireBox с аргументами Box, Color, LineThicknessIn, bDepthTestedIn. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает InternalDrawWireBox(Box, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446737"></a>

## FToolDataVisualizer::DrawSquare

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 268 · function

```
void FToolDataVisualizer::DrawSquare(const PointType & Center,const PointType & SideA,const PointType & SideB,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

Передаёт управление InternalDrawSquare с аргументами Center, SideA, SideB, Color, LineThicknessIn, bDepthTestedIn. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает InternalDrawSquare(Center, SideA, SideB, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446738"></a>

## FToolDataVisualizer::DrawSquare

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 274 · function

```
void FToolDataVisualizer::DrawSquare(const PointType & Center,const PointType & SideA,const PointType & SideB)
```

Передаёт управление InternalDrawSquare с аргументами Center, SideA, SideB, LineColor, LineThickness, bDepthTested. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает InternalDrawSquare(Center, SideA, SideB, LineColor, LineThickness, bDepthTested)
```

<a id="sym-1446739"></a>

## FToolDataVisualizer::DrawGrid

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 280 · function

```
void FToolDataVisualizer::DrawGrid(const PointType & Center,const PointType & Normal,const PointType & Size,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

Передаёт управление InternalDrawGrid с аргументами Center, Normal, Size, Color, LineThicknessIn, bDepthTestedIn. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает InternalDrawGrid(Center, Normal, Size, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446740"></a>

## FToolDataVisualizer::DrawGrid

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 286 · function

```
void FToolDataVisualizer::DrawGrid(const PointType & Center,const PointType & Normal,const PointType & Up,const PointType & Side,const PointType & Size,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

Передаёт управление InternalDrawGrid с аргументами Center, Normal, Up, Side, Size, Color, LineThicknessIn, bDepthTestedIn. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает InternalDrawGrid(Center, Normal, Up, Side, Size, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1446741"></a>

## FToolDataVisualizer::DrawDisc

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 293 · function

```
void FToolDataVisualizer::DrawDisc(const PointType & Position,const PointType & Normal,float Radius,int Steps,const FColor & Color,FMaterialRenderProxy * RenderProxy,bool bDepthTestedIn)
```

Передаёт управление InternalDrawDisc с аргументами Position, Normal, Radius, Steps, Color, RenderProxy, bDepthTestedIn. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает InternalDrawDisc(Position, Normal, Radius, Steps, Color, RenderProxy, bDepthTestedIn)
```

<a id="sym-1446742"></a>

## FToolDataVisualizer::InternalDrawTransformedLine

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 314 · prototype

```
void FToolDataVisualizer::InternalDrawTransformedLine(const FVector & A,const FVector & B,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444662)

Комментарий исходника

```
actually does the line drawing; assumes A and B are already transformed
```

<a id="sym-1446743"></a>

## FToolDataVisualizer::InternalDrawDirectionalArrow

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 316 · prototype

```
void FToolDataVisualizer::InternalDrawDirectionalArrow(const FVector & A,const FVector & B,const FVector & InNormal,const FLinearColor & Color,const float InHeadSize,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444663)

Комментарий исходника

```
actually does the arrow drawing; assumes A and B are already transformed
```

<a id="sym-1446744"></a>

## FToolDataVisualizer::InternalDrawTransformedPoint

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 318 · prototype

```
void FToolDataVisualizer::InternalDrawTransformedPoint(const FVector & Position,const FLinearColor & Color,float PointSize,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444665)

Комментарий исходника

```
actually does the point drawing; assumes Position is already transformed
```

<a id="sym-1446745"></a>

## FToolDataVisualizer::InternalDrawCircle

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 322 · prototype

```
void FToolDataVisualizer::InternalDrawCircle(const FVector & Position,const FVector & Normal,float Radius,int Steps,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444666)

Комментарий исходника

```
actually does the circle drawing
```

<a id="sym-1446746"></a>

## FToolDataVisualizer::InternalDrawViewFacingCircle

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 324 · prototype

```
void FToolDataVisualizer::InternalDrawViewFacingCircle(const FVector & Position,float Radius,int Steps,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444673)

Комментарий исходника

```
actually does the circle drawing
```

<a id="sym-1446747"></a>

## FToolDataVisualizer::InternalDrawArc

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 326 · prototype

```
void FToolDataVisualizer::InternalDrawArc(const FVector & InPosition,const FVector & InNormal,const float InRadius,int32 InSteps,const float InMinAngle,const float InMaxAngle,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

Комментарий исходника

```
actually does the arc drawing
```

<a id="sym-1446748"></a>

## FToolDataVisualizer::InternalDrawViewFacingArc

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 328 · prototype

```
void FToolDataVisualizer::InternalDrawViewFacingArc(const FVector & InPosition,float InRadius,int32 InSteps,const float InMinAngle,const float InMaxAngle,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

Комментарий исходника

```
actually does the arc drawing
```

<a id="sym-1446749"></a>

## FToolDataVisualizer::InternalDrawWireCylinder

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 330 · prototype

```
void FToolDataVisualizer::InternalDrawWireCylinder(const FVector & Position,const FVector & Normal,float Radius,float Height,int Steps,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444672)

Комментарий исходника

```
actually does the cylinder drawing
```

<a id="sym-1446750"></a>

## FToolDataVisualizer::InternalDrawWireBox

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 332 · prototype

```
void FToolDataVisualizer::InternalDrawWireBox(const FBox & Box,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444668)

Комментарий исходника

```
actually does the box drawing
```

<a id="sym-1446751"></a>

## FToolDataVisualizer::InternalDrawSquare

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 334 · prototype

```
void FToolDataVisualizer::InternalDrawSquare(const FVector & Center,const FVector & SideA,const FVector & SideB,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444669)

Комментарий исходника

```
actually does the square drawing
```

<a id="sym-1446752"></a>

## FToolDataVisualizer::InternalDrawGrid

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 336 · prototype

```
void FToolDataVisualizer::InternalDrawGrid(const FVector & Center,const FVector & Normal,const FVector & Size,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444670)

Комментарий исходника

```
actually does the grid drawing
```

<a id="sym-1446753"></a>

## FToolDataVisualizer::InternalDrawGrid

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 338 · prototype

```
void FToolDataVisualizer::InternalDrawGrid(const FVector & Center,const FVector & Normal,const FVector & Up,const FVector & Side,const FVector & Size,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444671)

Комментарий исходника

```
actually does the grid drawing
```

<a id="sym-1446754"></a>

## FToolDataVisualizer::InternalDrawViewFacingX

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 340 · prototype

```
void FToolDataVisualizer::InternalDrawViewFacingX(const FVector & Position,float Width,const FLinearColor & Color,float LineThickness,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444675)

Комментарий исходника

```
actually does the X drawing
```

<a id="sym-1446755"></a>

## FToolDataVisualizer::InternalDrawDisc

Source/Runtime/InteractiveToolsFramework/Public/ToolDataVisualizer.h, строка 342 · prototype

```
void FToolDataVisualizer::InternalDrawDisc(const FVector & Position,const FVector & Normal,float Radius,int Steps,const FColor & Color,FMaterialRenderProxy * RenderProxy,bool bDepthTested)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444676)

Комментарий исходника

```
actually does the disc drawing
```

<a id="sym-1446756"></a>

## FToolGroup::~FToolGroup

Source/Runtime/InteractiveToolsFramework/Public/ToolGroup.h, строка 55 · prototype

```
FToolGroup::~FToolGroup()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1446757"></a>

## FToolGroup::EnumerateTools

Source/Runtime/InteractiveToolsFramework/Public/ToolGroup.h, строка 58 · function

```
void FToolGroup::EnumerateTools(TFunction<bool (const FTool &)> ToolFunc) const
```

AST · строки 58–71

```
60 Если (!ToolFunc)
62   Завершает вызов без значения
64 Перебор — for (const FTool& Tool : Tools)
66   Если (!ToolFunc(Tool))
68     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1446758"></a>

## FToolGroup::EnumerateFeatures

Source/Runtime/InteractiveToolsFramework/Public/ToolGroup.h, строка 74 · function

```
void FToolGroup::EnumerateFeatures(TFunction<bool (const FFeature &)> FeatureFunc) const
```

AST · строки 74–87

```
76 Если (!FeatureFunc)
78   Завершает вызов без значения
80 Перебор — for (const FFeature& Feature : Features)
82   Если (!FeatureFunc(Feature))
84     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1446759"></a>

## FToolGroup::BuildInputBehaviors

Source/Runtime/InteractiveToolsFramework/Public/ToolGroup.h, строка 96 · function

```
void FToolGroup::BuildInputBehaviors(UInteractiveToolsContext & ToolsContext,UInputBehaviorSet & BehaviorSet) const
```

AST · строки 96–102

```
98 Если (BuildBehaviorsFunc)
100   Вызывает BuildBehaviorsFunc(ToolsContext, BehaviorSet)
```

<a id="sym-1446760"></a>

## FToolGroupFeatureRegistry::Acquire

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 64 · prototype

```
void FToolGroupFeatureRegistry::Acquire(FToolGroupFeatureKey Key,UInteractiveToolsContext & Context,TFunction<void (UInteractiveToolsContext &)> Install,TFunction<void (UInteractiveToolsContext &)> Uninstall)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444699)

Комментарий исходника

```
Acquire the feature. If this is the first acquire for Key (0 -> 1), Install will be executed and the
provided Install/Uninstall callbacks will be stored as the feature definition for this context.

If the feature is already acquired (RefCount > 0), the stored Install/Uninstall callbacks are retained.
Callers may pass callbacks again (eg from immutable ToolGroup descriptors); these callbacks are ignored
and only the ref-count is incremented.

Note: Feature keys are expected to uniquely identify feature behavior within a context. If multiple
callers provide different implementations for the same key, behavior is defined by the first acquire.
```

<a id="sym-1446761"></a>

## FToolGroupFeatureRegistry::Release

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 71 · prototype

```
void FToolGroupFeatureRegistry::Release(FToolGroupFeatureKey Key,UInteractiveToolsContext & Context)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444700)

Комментарий исходника

```
Release a previously acquired feature. Final release triggers Uninstall.
```

<a id="sym-1446762"></a>

## FToolGroupFeatureRegistry::IsAcquired

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 74 · function

```
bool FToolGroupFeatureRegistry::IsAcquired(FToolGroupFeatureKey Key) const
```

Возвращает результат Features.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Features.Contains(Key)
```

<a id="sym-1446763"></a>

## UToolGroupManager::Initialize

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 135 · prototype

```
UE_API void UToolGroupManager::Initialize()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444679)

Комментарий исходника

```
Initialize internal state. Must be called before registering/enabling groups.
```

<a id="sym-1446764"></a>

## UToolGroupManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 138 · prototype

```
UE_API void UToolGroupManager::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444680)

Комментарий исходника

```
Shutdown and disable all enabled tool groups, unregistering their tool types.
```

<a id="sym-1446765"></a>

## UToolGroupManager::RegisterToolGroup

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 141 · prototype

```
UE_API bool UToolGroupManager::RegisterToolGroup(FName GroupName,TSharedPtr<const FToolGroup> ToolGroup)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444681)

Комментарий исходника

```
Register an immutable ToolGroup descriptor that can later be enabled in this context.
```

<a id="sym-1446766"></a>

## UToolGroupManager::HasToolGroup

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 144 · prototype

```
UE_API bool UToolGroupManager::HasToolGroup(FName GroupName) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444682)

Комментарий исходника

```
Returns true if a tool group descriptor with this name is registered.
```

<a id="sym-1446767"></a>

## UToolGroupManager::EnableToolGroup

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 147 · prototype

```
UE_API bool UToolGroupManager::EnableToolGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444687)

Комментарий исходника

```
Enable (materialize + register) the named tool group in this context.
```

<a id="sym-1446768"></a>

## UToolGroupManager::DisableToolGroup

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 150 · prototype

```
UE_API bool UToolGroupManager::DisableToolGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444688)

Комментарий исходника

```
Disable (unregister + cleanup) the named tool group in this context.
```

<a id="sym-1446769"></a>

## UToolGroupManager::DisableAllToolGroups

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 153 · prototype

```
UE_API void UToolGroupManager::DisableAllToolGroups()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444689)

Комментарий исходника

```
Disable all enabled tool groups in this context.
```

<a id="sym-1446770"></a>

## UToolGroupManager::IsToolGroupEnabled

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 157 · prototype

```
UE_API bool UToolGroupManager::IsToolGroupEnabled(FName GroupName) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444683)

Комментарий исходника

```
Returns true if the named group is currently enabled in this context.
```

<a id="sym-1446771"></a>

## UToolGroupManager::GetEnabledToolGroupNames

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 160 · prototype

```
UE_API TArray<FName> UToolGroupManager::GetEnabledToolGroupNames() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444684)

Комментарий исходника

```
Returns the names of currently enabled groups.
```

<a id="sym-1446772"></a>

## UToolGroupManager::FindEnabledGroupOwningActiveTool

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 165 · prototype

```
UE_API TOptional<FName> UToolGroupManager::FindEnabledGroupOwningActiveTool(EToolSide Side) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444685)

Комментарий исходника

```
If a tool is currently active, returns the name of the enabled group that registered it.
```

<a id="sym-1446773"></a>

## UToolGroupManager::HasAnyEnabledToolGroups

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 168 · prototype

```
UE_API bool UToolGroupManager::HasAnyEnabledToolGroups()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444686)

Комментарий исходника

```
Returns true if any tool groups are enabled in this context.
```

<a id="sym-1446774"></a>

## UToolGroupManager::AcquireGroupFeatures

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 171 · prototype

```
void UToolGroupManager::AcquireGroupFeatures(const FToolGroup & ToolGroup,FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444690)

<a id="sym-1446775"></a>

## UToolGroupManager::ReleaseAllFeaturesForGroup

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 172 · prototype

```
void UToolGroupManager::ReleaseAllFeaturesForGroup(FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444692)

<a id="sym-1446776"></a>

## UToolGroupManager::RegisterGroupTools

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 174 · prototype

```
void UToolGroupManager::RegisterGroupTools(const FToolGroup & ToolGroup,FEnabledToolGroupState & State,UInteractiveToolManager & ToolManager)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444693)

<a id="sym-1446777"></a>

## UToolGroupManager::UnregisterGroupTools

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 175 · prototype

```
void UToolGroupManager::UnregisterGroupTools(FEnabledToolGroupState & State,UInteractiveToolManager & ToolManager)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444695)

<a id="sym-1446778"></a>

## UToolGroupManager::RegisterGroupBehaviors

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 177 · prototype

```
void UToolGroupManager::RegisterGroupBehaviors(const FToolGroup & ToolGroup,FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444696)

<a id="sym-1446779"></a>

## UToolGroupManager::UnregisterGroupBehaviors

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 178 · prototype

```
void UToolGroupManager::UnregisterGroupBehaviors(FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444697)

<a id="sym-1446780"></a>

## UToolGroupManager::GetOwningContext

Source/Runtime/InteractiveToolsFramework/Public/ToolGroupManager.h, строка 180 · prototype

```
UInteractiveToolsContext * UToolGroupManager::GetOwningContext() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444698)

<a id="sym-1446781"></a>

## UToolTargetManager::IsActive

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 44 · function

```
bool UToolTargetManager::IsActive() const
```

AST · строки 44–44

```
44 Возвращает bIsActive
```

<a id="sym-1446782"></a>

## UToolTargetManager::AddTargetFactory

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 49 · prototype

```
void UToolTargetManager::AddTargetFactory(UToolTargetFactory * Factory)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444704)

Комментарий исходника

```
Add a new ToolTargetFactory
```

<a id="sym-1446783"></a>

## UToolTargetManager::RemoveTargetFactoriesByPredicate

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 54 · prototype

```
void UToolTargetManager::RemoveTargetFactoriesByPredicate(TFunctionRef<bool (UToolTargetFactory *)> Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444706)

Комментарий исходника

```
Remove existing ToolTargetFactories by predicate
```

<a id="sym-1446784"></a>

## UToolTargetManager::FindFirstFactoryByPredicate

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 59 · prototype

```
UToolTargetFactory * UToolTargetManager::FindFirstFactoryByPredicate(TFunctionRef<bool (UToolTargetFactory *)> Predicate)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444707)

Комментарий исходника

```
Find the first ToolTargetFactory that passes the Predicate function
```

<a id="sym-1446785"></a>

## UToolTargetManager::FindFirstFactoryByType

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 65 · function

```
CastToType * UToolTargetManager::FindFirstFactoryByType()
```

AST · строки 65–69

```
67 Объявляет — UToolTargetFactory* Found = FindFirstFactoryByPredicate([](UToolTargetFactory* Factory) { return Cast<CastToType>(Factory) != nullptr; });
68 Возвращает (Found != nullptr) ? Cast<CastToType>(Found) : nullptr
```

<a id="sym-1446786"></a>

## UToolTargetManager::FindFirstFactoryByType::__anoneee235080102

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 67 · function

```
UToolTargetManager::FindFirstFactoryByType::__anoneee235080102(UToolTargetFactory* Factory)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Cast<CastToType>(Factory) != nullptr
```

<a id="sym-1446787"></a>

## UToolTargetManager::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 74 · prototype

```
bool UToolTargetManager::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetRequirements) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444708)

Комментарий исходника

```
Examines stored target factories to see if one can build the requested type of target.
```

<a id="sym-1446788"></a>

## UToolTargetManager::BuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 84 · prototype

```
UToolTarget * UToolTargetManager::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetRequirements)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444709)

Комментарий исходника

```
Uses one of the stored factories to build a tool target out of the given input object
that satisfies the given requirements. If multiple factories are capable of building a 
qualifying target, the first encountered one will be used. If none are capable, a nullptr 
is returned.

@return Tool target that staisfies given requirements, or nullptr if none could be created.
```

<a id="sym-1446789"></a>

## UToolTargetManager::BuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 88 · function

```
CastToType * UToolTargetManager::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetType)
```

AST · строки 88–92

```
90 Объявляет — UToolTarget* Result = BuildTarget(SourceObject, TargetType);
91 Возвращает (Result != nullptr) ? Cast<CastToType>(Result) : nullptr
```

<a id="sym-1446790"></a>

## UToolTargetManager::CountSelectedAndTargetable

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 98 · prototype

```
int32 UToolTargetManager::CountSelectedAndTargetable(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444710)

Комментарий исходника

```
Looks through the currently selected components and actors and counts the number of
inputs that could be used to create qualifying tool targets.
```

<a id="sym-1446791"></a>

## UToolTargetManager::EnumerateSelectedAndTargetableComponents

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 105 · prototype

```
void UToolTargetManager::EnumerateSelectedAndTargetableComponents(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements,TFunctionRef<void (UActorComponent *)> ComponentFunc) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444712)

Комментарий исходника

```
Looks through the currently selected components and actors and counts the number of
inputs that could be used to create qualifying tool targets.
```

<a id="sym-1446792"></a>

## UToolTargetManager::CountSelectedAndTargetableWithPredicate

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 113 · prototype

```
int32 UToolTargetManager::CountSelectedAndTargetableWithPredicate(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements,TFunctionRef<bool (UActorComponent &)> ComponentPred) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444714)

Комментарий исходника

```
Looks through the currently selected components and actors and counts the number of
inputs that could be used to create qualifying tool targets with an additional test predicate.
```

<a id="sym-1446793"></a>

## UToolTargetManager::BuildFirstSelectedTargetable

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 122 · prototype

```
UToolTarget * UToolTargetManager::BuildFirstSelectedTargetable(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444716)

Комментарий исходника

```
Looks through the currently selected components and actors and builds a target out of
the first encountered element that satisfies the requirements.
```

<a id="sym-1446794"></a>

## UToolTargetManager::BuildAllSelectedTargetable

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 129 · prototype

```
TArray<TObjectPtr<UToolTarget>> UToolTargetManager::BuildAllSelectedTargetable(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444718)

Комментарий исходника

```
Looks through the current selected components and actors and builds all targets that
satisfy the requirements.
```

<a id="sym-1446795"></a>

## UToolTargetManager::Initialize

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 133 · prototype

```
void UToolTargetManager::Initialize()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444702)

Комментарий исходника

```
Initialize the ToolTargetManager. UInteractiveToolsContext calls this, you should not.
```

<a id="sym-1446796"></a>

## UToolTargetManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 136 · prototype

```
void UToolTargetManager::Shutdown()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444703)

Комментарий исходника

```
Shutdown the ToolTargetManager. Called by UInteractiveToolsContext.
```

<a id="sym-1446797"></a>

## UToolTargetManager::SetInputFilterFunction

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 139 · function

```
void UToolTargetManager::SetInputFilterFunction(TFunction<bool (const UObject *)> ShouldAllowBuildingFromInputObject)
```

Выполняет присваивание InputFilterFunction из ShouldAllowBuildingFromInputObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в InputFilterFunction значение ShouldAllowBuildingFromInputObject
```

<a id="sym-1446798"></a>

## UToolTargetManager::UToolTargetManager

Source/Runtime/InteractiveToolsFramework/Public/ToolTargetManager.h, строка 151 · function

```
UToolTargetManager::UToolTargetManager()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1446799"></a>

## UPrimitiveComponentToolTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 23 · prototype

```
bool UPrimitiveComponentToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444720)

Комментарий исходника

```
UToolTarget
```

<a id="sym-1446800"></a>

## UPrimitiveComponentToolTarget::GetOwnerComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 26 · prototype

```
UPrimitiveComponent * UPrimitiveComponentToolTarget::GetOwnerComponent() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444721)

Комментарий исходника

```
IPrimitiveComponentBackedTarget implementation
```

<a id="sym-1446801"></a>

## UPrimitiveComponentToolTarget::GetOwnerSceneComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 27 · prototype

```
USceneComponent * UPrimitiveComponentToolTarget::GetOwnerSceneComponent() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444722)

<a id="sym-1446802"></a>

## UPrimitiveComponentToolTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 28 · prototype

```
AActor * UPrimitiveComponentToolTarget::GetOwnerActor() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444723)

<a id="sym-1446803"></a>

## UPrimitiveComponentToolTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 29 · prototype

```
void UPrimitiveComponentToolTarget::SetOwnerVisibility(bool bVisible) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444724)

<a id="sym-1446804"></a>

## UPrimitiveComponentToolTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 30 · prototype

```
FTransform UPrimitiveComponentToolTarget::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444725)

<a id="sym-1446805"></a>

## UPrimitiveComponentToolTarget::HitTestComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 31 · prototype

```
bool UPrimitiveComponentToolTarget::HitTestComponent(const FRay & WorldRay,FHitResult & OutHit) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444726)

<a id="sym-1446806"></a>

## UPrimitiveComponentToolTarget::BeginDestroy

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 34 · prototype

```
void UPrimitiveComponentToolTarget::BeginDestroy()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444728)

Комментарий исходника

```
UObject
```

<a id="sym-1446807"></a>

## UPrimitiveComponentToolTarget::InitializeComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 39 · prototype

```
void UPrimitiveComponentToolTarget::InitializeComponent(UPrimitiveComponent * ComponentIn)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444727)

<a id="sym-1446808"></a>

## UPrimitiveComponentToolTarget::OnObjectsReplaced

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 45 · prototype

```
void UPrimitiveComponentToolTarget::OnObjectsReplaced(const FCoreUObjectDelegates::FReplacementObjectMap & Map)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444729)

<a id="sym-1446809"></a>

## UPrimitiveComponentToolTargetFactory::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 57 · prototype

```
bool UPrimitiveComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444730)

<a id="sym-1446810"></a>

## UPrimitiveComponentToolTargetFactory::BuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/PrimitiveComponentToolTarget.h, строка 58 · prototype

```
UToolTarget * UPrimitiveComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444731)

<a id="sym-1446811"></a>

## USceneComponentToolTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 23 · prototype

```
bool USceneComponentToolTarget::IsValid() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444732)

Комментарий исходника

```
UToolTarget
```

<a id="sym-1446812"></a>

## USceneComponentToolTarget::GetOwnerSceneComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 26 · prototype

```
USceneComponent * USceneComponentToolTarget::GetOwnerSceneComponent() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444733)

Комментарий исходника

```
ISceneComponentBackedTarget implementation
```

<a id="sym-1446813"></a>

## USceneComponentToolTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 27 · prototype

```
AActor * USceneComponentToolTarget::GetOwnerActor() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444734)

<a id="sym-1446814"></a>

## USceneComponentToolTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 28 · prototype

```
void USceneComponentToolTarget::SetOwnerVisibility(bool bVisible) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444735)

<a id="sym-1446815"></a>

## USceneComponentToolTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 29 · prototype

```
FTransform USceneComponentToolTarget::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444736)

<a id="sym-1446816"></a>

## USceneComponentToolTarget::BeginDestroy

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 32 · prototype

```
void USceneComponentToolTarget::BeginDestroy()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444738)

Комментарий исходника

```
UObject
```

<a id="sym-1446817"></a>

## USceneComponentToolTarget::InitializeComponent

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 37 · prototype

```
void USceneComponentToolTarget::InitializeComponent(USceneComponent * ComponentIn)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444737)

<a id="sym-1446818"></a>

## USceneComponentToolTarget::OnObjectsReplaced

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 43 · prototype

```
void USceneComponentToolTarget::OnObjectsReplaced(const FCoreUObjectDelegates::FReplacementObjectMap & Map)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444739)

<a id="sym-1446819"></a>

## USceneComponentToolTargetFactory::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 55 · prototype

```
bool USceneComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444740)

<a id="sym-1446820"></a>

## USceneComponentToolTargetFactory::BuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/SceneComponentToolTarget.h, строка 56 · prototype

```
UToolTarget * USceneComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444741)

<a id="sym-1446821"></a>

## UToolTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 45 · prototype

```
bool UToolTarget::IsValid() const
```

Явное объявление · строки 45–45

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1446822"></a>

## FToolTargetTypeRequirements::FToolTargetTypeRequirements

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 59 · function

```
FToolTargetTypeRequirements::FToolTargetTypeRequirements()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1446823"></a>

## FToolTargetTypeRequirements::FToolTargetTypeRequirements

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 63 · function

```
FToolTargetTypeRequirements::FToolTargetTypeRequirements(const UClass * Interface0)
```

Передаёт управление Interfaces.Add с аргументами Interface0. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Interfaces.Add(Interface0)
```

<a id="sym-1446824"></a>

## FToolTargetTypeRequirements::FToolTargetTypeRequirements

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 68 · function

```
FToolTargetTypeRequirements::FToolTargetTypeRequirements(const TArray<const UClass * > & InterfacesIn)
```

Выполняет присваивание Interfaces из InterfacesIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в Interfaces значение InterfacesIn
```

<a id="sym-1446825"></a>

## FToolTargetTypeRequirements::Add

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 73 · function

```
FToolTargetTypeRequirements & FToolTargetTypeRequirements::Add(UClass * Interface)
```

Границы Ctags · строки 73–77

```
75 Вызывает Interfaces.Add(Interface)
76 Возвращает *this
```

<a id="sym-1446826"></a>

## FToolTargetTypeRequirements::AreSatisfiedBy

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 79 · prototype

```
bool FToolTargetTypeRequirements::AreSatisfiedBy(UClass * Class) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444742)

<a id="sym-1446827"></a>

## FToolTargetTypeRequirements::AreSatisfiedBy

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 81 · prototype

```
bool FToolTargetTypeRequirements::AreSatisfiedBy(UToolTarget * ToolTarget) const
```

[Разбор связанной реализации](symbols-1445.md#sym-1444743)

<a id="sym-1446828"></a>

## UToolTargetFactory::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 96 · prototype

```
bool UToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

Явное объявление · строки 96–96

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1446829"></a>

## UToolTargetFactory::BuildTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 97 · prototype

```
UToolTarget * UToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1446830"></a>

## UToolTargetFactory::CanBuildTargets

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 112 · prototype

```
int32 UToolTargetFactory::CanBuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WouldBeUsedOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444744)

Комментарий исходника

```
Called to see if a factory could make one or more targets out of the given array of input objects, 
 if multiple are provided.

@param WouldBeUsedOut Set to be 1:1 with InputObjects, with each entry set to true if that input object
  would be used in the creation of a tool target
@return Number of targets that would be returned by the equivalent BuildTargets call.
```

<a id="sym-1446831"></a>

## UToolTargetFactory::BuildTargets

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 120 · prototype

```
TArray<UToolTarget * > UToolTargetFactory::BuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444745)

Комментарий исходника

```
Called to build one or more targets out of the given array of input objects, if multiple are provided.

@param WouldBeUsedOut Set to be 1:1 with InputObjects, with each entry set to true if that input object
  was used in the creation of a tool target
```

<a id="sym-1446832"></a>

## UToolTargetFactory::BuildFirstTarget

Source/Runtime/InteractiveToolsFramework/Public/ToolTargets/ToolTarget.h, строка 128 · prototype

```
UToolTarget * UToolTargetFactory::BuildFirstTarget(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

[Разбор связанной реализации](symbols-1445.md#sym-1444746)

Комментарий исходника

```
Called by BuildFirstSelectedTargetable, intended to create just one target out of the given input.

@param WouldBeUsedOut Set to be 1:1 with InputObjects, with each entry set to true if that input object
  was used in the creation of a tool target
```

<a id="sym-1446833"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Interchange/Core/Private/InterchangeCoreModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogInterchangeCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1446834"></a>

## FInterchangeCoreModule::StartupModule

Source/Runtime/Interchange/Core/Private/InterchangeCoreModule.cpp, строка 20 · function

```
void FInterchangeCoreModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1446835"></a>

## FInterchangeCoreModule::ShutdownModule

Source/Runtime/Interchange/Core/Private/InterchangeCoreModule.cpp, строка 21 · function

```
void FInterchangeCoreModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1446836"></a>

## FInterchangeCoreModule::SupportsDynamicReloading

Source/Runtime/Interchange/Core/Private/InterchangeCoreModule.cpp, строка 23 · function

```
bool FInterchangeCoreModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1446837"></a>

## IMPLEMENT_MODULE

Source/Runtime/Interchange/Core/Private/InterchangeCoreModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FInterchangeCoreModule,InterchangeCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1446838"></a>

## UE::Interchange::Private::GetUsableMaxAssetPathLength

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 27 · function

```
int32 UE::Interchange::Private::GetUsableMaxAssetPathLength()
```

AST · строки 27–55

```
29 Объявляет — const int32 MinWorkable = 60;
30 Объявляет — static int32 ProjectConstraint;
31 Объявляет — static bool RunOnce = [&]() { const FString ProjectContentDir = FPaths::ProjectContentDir(); const FString FullPathProjectContentDir = FPaths::ConvertRelativePathToFull(ProjectContentDir); ProjectConstraint = FPlatformMisc::GetMaxPathLength() - FullPathProjectContentDir.Len(); if (ProjectConstraint < MinWorkable) { UE_LOGF(LogInterchangeCore, Error, "Interchange can encounter import issues due to a Content path too long, and an OS limitation on path length.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength()); } if (GInterchangeMaxAssetPathLength > ProjectConstraint) { UE_LOGF(LogInterchangeCore, Warning, "The Interchange.MaxAssetPathLength value (%d) is too high for the current setup.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , GInterchangeMaxAssetPathLength, *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength()); } return true; }();
54 Возвращает FMath::Max(FMath::Min(GInterchangeMaxAssetPathLength, ProjectConstraint), MinWorkable)
```

<a id="sym-1446839"></a>

## UE::Interchange::Private::GetUsableMaxAssetPathLength::__anon0dd99f6a0102

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 32 · function

```
UE::Interchange::Private::GetUsableMaxAssetPathLength::__anon0dd99f6a0102()
```

Лямбда AST · строки 32–52

```
31 Захват лямбды — [&]
33 Объявляет — const FString ProjectContentDir = FPaths::ProjectContentDir();
34 Объявляет — const FString FullPathProjectContentDir = FPaths::ConvertRelativePathToFull(ProjectContentDir);
35 Записывает в ProjectConstraint значение FPlatformMisc::GetMaxPathLength() - FullPathProjectContentDir.Len()
37 Если (ProjectConstraint < MinWorkable)
39   Вызывает UE_LOGF(LogInterchangeCore, Error, "Interchange can encounter import issues due to a Content path too long, and an OS limitation on path length.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength())
44 Если (GInterchangeMaxAssetPathLength > ProjectConstraint)
46   Вызывает UE_LOGF(LogInterchangeCore, Warning, "The Interchange.MaxAssetPathLength value (%d) is too high for the current setup.\n" "Content path: '%ls'\n" "System max path length: %d.\n" , GInterchangeMaxAssetPathLength, *FullPathProjectContentDir, FPlatformMisc::GetMaxPathLength())
51 Возвращает true
```

<a id="sym-1446840"></a>

## UE::Interchange::SanitizeName

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 58 · function

```
void UE::Interchange::SanitizeName(FString & InOutName,bool bIsJoint)
```

AST · строки 58–107

```
60 Если (bIsJoint)
64   Вызывает InOutName.ReplaceInline(TEXT(" "), TEXT("-"), ESearchCase::CaseSensitive)
65   Вызывает InOutName.ReplaceInline(TEXT("+"), TEXT("_"), ESearchCase::CaseSensitive)
68 Объявляет — const TCHAR* InvalidChar = INVALID_OBJECTNAME_CHARACTERS;
69 Цикл с условием — while (*InvalidChar)
71   Вызывает InOutName.ReplaceCharInline(*InvalidChar, TCHAR('_'), ESearchCase::CaseSensitive)
72   Операция — ++InvalidChar
75 Объявляет — static const FString SafeString = FString("Null");
77 Если (InOutName.IsEmpty())
79   Записывает в InOutName значение SafeString
81 Иначе
85   Перебор — for (const FString& InvalidName : Private::InvalidFilenames)
87     Если (InOutName.Equals(InvalidName, ESearchCase::IgnoreCase))
89       Записывает в InOutName значение SafeString
90       Выходит из ближайшего цикла или switch — break;
96   Если (InOutName[0] == '_')
98     Объявляет — int32 InOutLen = InOutName.Len();
99     Вызывает UE::Core::Private::ParseNumberFromName(*InOutName, InOutLen)
101     Если (InOutLen == 0)
103       Записывает в InOutName значение SafeString + InOutName
```

<a id="sym-1446841"></a>

## UE::Interchange::MakeSanitizedName

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 109 · function

```
FString UE::Interchange::MakeSanitizedName(const FString & InName,bool bIsJoint)
```

AST · строки 109–114

```
111 Объявляет — FString TmpName = InName;
112 Вызывает SanitizeName(TmpName, bIsJoint)
113 Возвращает TmpName
```

<a id="sym-1446842"></a>

## UE::Interchange::MakeName

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 116 · function

```
FString UE::Interchange::MakeName(const FString & InName,bool bIsJoint)
```

Возвращает результат MakeSanitizedName с аргументами InName, bIsJoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает MakeSanitizedName(InName, bIsJoint)
```

<a id="sym-1446843"></a>

## UE::Interchange::GetAssetNameMaxCharCount

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 121 · function

```
int32 UE::Interchange::GetAssetNameMaxCharCount(const FString & ParentPackage)
```

AST · строки 121–134

```
125 Объявляет — int32 MaxAssetPathLength = Private::GetUsableMaxAssetPathLength();
128 Объявляет — int32 InternalNameConstraint = (NAME_SIZE - 100);
130 Объявляет — int32 PackageLength = 1 + (!ParentPackage.IsEmpty() ? ParentPackage.Len() : 20);
131 Объявляет — int32 Budget = FMath::Min((InternalNameConstraint - PackageLength) / 2, MaxAssetPathLength - PackageLength);
132 Записывает в Budget значение FMath::Min(Budget, 255 - 10)
133 Возвращает FMath::Max(0, Budget)
```

<a id="sym-1446844"></a>

## UE::Interchange::GetAssetNameWBudget

Source/Runtime/Interchange/Core/Private/InterchangeHelper.cpp, строка 136 · function

```
FString UE::Interchange::GetAssetNameWBudget(const FString & DesiredAssetName,int32 CharBudget,TCHAR CharReplacement)
```

AST · строки 136–162

```
138 Если (DesiredAssetName.Len() <= CharBudget)
140   Возвращает DesiredAssetName
144 Если (CharBudget <= 5)
146   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Char budget is too small for generating a new asset name, please adapt the name of the asset manually or try modifying the value of Interchange.MaxAssetPathLength" )
150   Возвращает DesiredAssetName
154 Объявляет — int32 Remaining = CharBudget - 2;
155 Объявляет — int32 LeftCount = Remaining / 2;
156 Объявляет — int32 RightCount = Remaining - LeftCount;
158 Объявляет — FString Left = DesiredAssetName.Mid(0, LeftCount + 1);
159 Объявляет — FString Right = DesiredAssetName.Mid(DesiredAssetName.Len() - (RightCount + 1));
161 Возвращает Left + CharReplacement + Right
```

<a id="sym-1446845"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Interchange/Core/Private/InterchangeLogPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInterchangeCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1446846"></a>

## UE::Interchange::PipelinePrivate::CreateConfigSectionName

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 16 · function

```
FString UE::Interchange::PipelinePrivate::CreateConfigSectionName(const FName PipelineStackName,UClass * PipelineClass)
```

AST · строки 16–20

```
18 Объявляет — const FString Section = TEXT("Interchange_StackName__") + PipelineStackName.ToString() + TEXT("__PipelineClassName_") + PipelineClass->GetName();
19 Возвращает Section
```

<a id="sym-1446847"></a>

## UE::Interchange::PipelinePrivate::GetConfigSectionPipelinePathHash

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 22 · function

```
uint32 UE::Interchange::PipelinePrivate::GetConfigSectionPipelinePathHash(UInterchangePipelineBase * PipelineAsset)
```

AST · строки 22–43

```
24 Объявляет — uint32 PipelineHash = 0;
25 Объявляет — FSoftObjectPath PipelinePath;
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Если (PipelineAsset->IsStandAlonePipeline())
29     Записывает в PipelinePath значение PipelineAsset->OriginalPipelinePath
31   Иначе
31     Если (UInterchangePipelineBase* OuterMostPipeline = PipelineAsset->GetMostPipelineOuter())
33       Записывает в PipelinePath значение OuterMostPipeline->OriginalPipelinePath
37 Если (PipelinePath.IsValid())
39   Записывает в PipelineHash значение GetTypeHash(PipelinePath.ToString())
42 Возвращает PipelineHash
```

<a id="sym-1446848"></a>

## UE::Interchange::PipelinePrivate::CreateConfigSectionName

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 45 · function

```
FString UE::Interchange::PipelinePrivate::CreateConfigSectionName(const FName PipelineStackName,UInterchangePipelineBase * PipelineAsset)
```

AST · строки 45–67

```
47 Объявляет — FString PathString;
48 Объявляет — uint32 PipelineHash = GetConfigSectionPipelinePathHash(PipelineAsset);
49 Если (PipelineHash != 0)
51   Записывает в PathString значение FString::Printf(TEXT("__PipelinePathHash_%u"), PipelineHash)
52   Если (!PipelineAsset->IsStandAlonePipeline())
54     Записывает в PathString значение FString::Printf(TEXT("__PipelinePathHash_%u__SubPipelineClassName__%s"), PipelineHash, *PipelineAsset->GetClass()->GetName())
58 Если (PathString.IsEmpty())
60   Вызывает UE_LOGF(LogInterchangeCore, Warning, "Failed to resolve pipeline's original pipeline path. Using class name based config section name.")
62   Записывает в PathString значение TEXT("__PipelineClassName_") + PipelineAsset->GetClass()->GetName()
65 Объявляет — const FString Section = TEXT("Interchange_StackName__") + PipelineStackName.ToString() + PathString;
66 Возвращает Section
```

<a id="sym-1446849"></a>

## UInterchangePipelineBase::GetDefaultConfigFileName

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 70 · function

```
FString UInterchangePipelineBase::GetDefaultConfigFileName()
```

AST · строки 70–74

```
72 Объявляет — const static FString PipelineConfigFilename = GEditorPerProjectIni;
73 Возвращает PipelineConfigFilename
```

<a id="sym-1446850"></a>

## operator <<

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 76 · function

```
FArchive & operator <<(FArchive & Ar,FInterchangePipelineContextParams & Params)
```

Границы Ctags · строки 76–83

```
78 Операция — Ar << Params.ContextType
79 Операция — Ar << Params.ImportObjectType
80 Операция — Ar << Params.ReimportAsset
81 Операция — Ar << Params.BaseNodeContainer
82 Возвращает Ar
```

<a id="sym-1446851"></a>

## operator <<

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 85 · function

```
FArchive & operator <<(FArchive & Ar,FInterchangePipelinePropertyStatePerContext & States)
```

Границы Ctags · строки 85–89

```
87 Операция — Ar << States.bVisible
88 Возвращает Ar
```

<a id="sym-1446852"></a>

## operator <<

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,FInterchangePipelinePropertyStates & States)
```

Границы Ctags · строки 91–99

```
93 Операция — Ar << States.bLocked
94 Операция — Ar << States.bPreDialogReset
95 Операция — Ar << States.BasicLayoutStates
96 Операция — Ar << States.ImportStates
97 Операция — Ar << States.ReimportStates
98 Возвращает Ar
```

<a id="sym-1446853"></a>

## UInterchangePipelineBase::LoadSettings

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 101 · function

```
void UInterchangePipelineBase::LoadSettings(const FName PipelineStackName,bool bResetPreDialog)
```

AST · строки 101–109

```
103 Объявляет — bool bOutRequiresSaving = false;
104 Вызывает LoadSettingsInternal(PipelineStackName, GetDefaultConfigFileName(), PropertiesStates, bResetPreDialog, bOutRequiresSaving)
105 Если (bOutRequiresSaving)
107   Вызывает SaveSettings(PipelineStackName)
```

<a id="sym-1446854"></a>

## UInterchangePipelineBase::SaveSettings

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 111 · function

```
void UInterchangePipelineBase::SaveSettings(const FName PipelineStackName)
```

AST · строки 111–117

```
113 Вызывает SaveSettingsInternal(PipelineStackName, GetDefaultConfigFileName())
115 Объявляет — constexpr bool bRemoveFromCache = false;
116 Вызывает GConfig->Flush(bRemoveFromCache, GetDefaultConfigFileName())
```

<a id="sym-1446855"></a>

## UInterchangePipelineBase::AdjustSettingsForContext

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 119 · function

```
void UInterchangePipelineBase::AdjustSettingsForContext(const FInterchangePipelineContextParams & ContextParams)
```

AST · строки 119–137

```
121 Записывает в CacheContextParam значение ContextParams
122 Записывает в CachePropertiesStates значение PropertiesStates
124 Записывает в bAllowPropertyStatesEdition значение (ContextParams.ContextType == EInterchangePipelineContext::None)
125 Записывает в bIsReimportContext значение false
126 Выбор ветви — switch (ContextParams.ContextType)
128   Ветка EInterchangePipelineContext::AssetReimport
129   Ветка EInterchangePipelineContext::AssetAlternateSkinningReimport
130   Ветка EInterchangePipelineContext::AssetCustomLODReimport
131   Ветка EInterchangePipelineContext::SceneReimport
133     Записывает в bIsReimportContext значение true
135     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1446856"></a>

## UInterchangePipelineBase::AdjustSettingsFromCache

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 139 · function

```
void UInterchangePipelineBase::AdjustSettingsFromCache()
```

AST · строки 139–143

```
141 Записывает в PropertiesStates значение CachePropertiesStates
142 Вызывает AdjustSettingsForContext(CacheContextParam)
```

<a id="sym-1446857"></a>

## UInterchangePipelineBase::TransferAdjustSettings

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 145 · function

```
void UInterchangePipelineBase::TransferAdjustSettings(const UInterchangePipelineBase * SourcePipeline)
```

AST · строки 145–152

```
147 Записывает в CacheContextParam значение SourcePipeline->CacheContextParam
148 Записывает в CachePropertiesStates значение SourcePipeline->CachePropertiesStates
149 Записывает в bAllowPropertyStatesEdition значение SourcePipeline->bAllowPropertyStatesEdition
150 Записывает в bIsReimportContext значение SourcePipeline->bIsReimportContext
151 Записывает в bIsShowEssentials значение SourcePipeline->bIsShowEssentials
```

<a id="sym-1446858"></a>

## UInterchangePipelineBase::GetPropertyStates

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 154 · function

```
const FInterchangePipelinePropertyStates * UInterchangePipelineBase::GetPropertyStates(const FName PropertyPath) const
```

Возвращает результат PropertiesStates.Find с аргументами PropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает PropertiesStates.Find(PropertyPath)
```

<a id="sym-1446859"></a>

## UInterchangePipelineBase::GetMutablePropertyStates

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 159 · function

```
FInterchangePipelinePropertyStates * UInterchangePipelineBase::GetMutablePropertyStates(const FName PropertyPath)
```

Возвращает результат PropertiesStates.Find с аргументами PropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает PropertiesStates.Find(PropertyPath)
```

<a id="sym-1446860"></a>

## UInterchangePipelineBase::DoesPropertyStatesExist

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 164 · function

```
bool UInterchangePipelineBase::DoesPropertyStatesExist(const FName PropertyPath) const
```

Возвращает результат PropertiesStates.Contains с аргументами PropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает PropertiesStates.Contains(PropertyPath)
```

<a id="sym-1446861"></a>

## UInterchangePipelineBase::FindOrAddPropertyStates

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 169 · function

```
FInterchangePipelinePropertyStates & UInterchangePipelineBase::FindOrAddPropertyStates(const FName PropertyPath)
```

Возвращает результат PropertiesStates.FindOrAdd с аргументами PropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 169–172

```
171 Возвращает PropertiesStates.FindOrAdd(PropertyPath)
```

<a id="sym-1446862"></a>

## UInterchangePipelineBase::GetPropertiesStatesPropertyName

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 174 · function

```
FName UInterchangePipelineBase::GetPropertiesStatesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UInterchangePipelineBase, PropertiesStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает GET_MEMBER_NAME_CHECKED(UInterchangePipelineBase, PropertiesStates)
```

<a id="sym-1446863"></a>

## UInterchangePipelineBase::GetResultsPropertyName

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 179 · function

```
FName UInterchangePipelineBase::GetResultsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UInterchangePipelineBase, Results. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает GET_MEMBER_NAME_CHECKED(UInterchangePipelineBase, Results)
```

<a id="sym-1446864"></a>

## UInterchangePipelineBase::CanAddPropertyToAnalytics

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 184 · function

```
bool UInterchangePipelineBase::CanAddPropertyToAnalytics(TPropertyValueIterator<FProperty> & PropertyValueIterator) const
```

AST · строки 184–221

```
186 Объявляет — const FProperty* Property = PropertyValueIterator.Key();
187 Если (!ensure(Property))
189   Возвращает false
191 Объявляет — const void* PropertyValue = PropertyValueIterator.Value();
193 Если (Property->HasAnyPropertyFlags(CPF_Transient))
195   Возвращает false
198 Если (Property->GetFName() == UInterchangePipelineBase::GetPropertiesStatesPropertyName())
200   Возвращает false
203 Если (Property->GetFName() == UInterchangePipelineBase::GetResultsPropertyName())
205   Возвращает false
208 Ветка препроцессора — #if WITH_EDITORONLY_DATA
209   Объявляет — const FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
210   Объявляет — UInterchangePipelineBase* SubPipeline = SubObject ? Cast<UInterchangePipelineBase>(SubObject->GetObjectPropertyValue(PropertyValue)) : nullptr;
213   Если (!SubPipeline && Property->GetMetaData("Category").IsEmpty())
216     Возвращает false
220 Возвращает true
```

<a id="sym-1446865"></a>

## UInterchangePipelineBase::AddPropertyAnalytics

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 223 · function

```
void UInterchangePipelineBase::AddPropertyAnalytics(TPropertyValueIterator<FProperty> & PropertyValueIterator,TArray<FAnalyticsEventAttribute> & PipelineAttributes)
```

AST · строки 223–285

```
225 Объявляет — const FProperty* Property = PropertyValueIterator.Key();
226 Объявляет — const void* Value = PropertyValueIterator.Value();
228 Объявляет — TArray<const FProperty*> PropertyChain;
229 Вызывает PropertyValueIterator.GetPropertyChain(PropertyChain)
231 Объявляет — const FString PropertyName = [&PropertyChain]() -> FString { if (PropertyChain.Num() == 1) { return PropertyChain[0]->GetName(); } TStringBuilder<256> StringBuilder; for (int32 PropertyIndex = PropertyChain.Num() - 1; PropertyIndex >= 0; --PropertyIndex) { StringBuilder << PropertyChain[PropertyIndex]->GetName(); if (PropertyIndex > 0) { StringBuilder << TEXT("."); } } return StringBuilder.ToString(); }();
250 Объявляет — bool bUseDefaultHandler = false;
251 Объявляет — constexpr int32 PortFlags = 0;
252 Если (const FArrayProperty* Array = CastField<FArrayProperty>(Property))
254   Объявляет — FScriptArrayHelper ArrayHelper(Array, Value);
255   Цикл — for (int32 i = 0; i < ArrayHelper.Num(); i++)
257     Объявляет — FString ValueString;
258     Вызывает Array->Inner->ExportTextItem_Direct(ValueString, ArrayHelper.GetRawPtr(i), ArrayHelper.GetRawPtr(i), this, PortFlags)
260     Вызывает PipelineAttributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Property%s.%s"), *GetCategoryNameForAnalytics(PropertyChain), *PropertyName), ValueString))
263 Иначе
263   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
265     Если (StructProperty->Struct == TBaseStructure<FVector>::Get() || StructProperty->Struct == TBaseStructure<FRotator>::Get() || StructProperty->Struct == TBaseStructure<FColor>::Get() || StructProperty->Struct == TBaseStructure<FInt32Interval>::Get())
270       Записывает в bUseDefaultHandler значение true
271       Вызывает PropertyValueIterator.SkipRecursiveProperty()
274   Иначе
276     Записывает в bUseDefaultHandler значение true
279 Если (bUseDefaultHandler)
281   Объявляет — FString ValueString;
282   Вызывает Property->ExportText_Direct(ValueString, Value, Value, this, PortFlags)
283   Вызывает PipelineAttributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Property%s.%s"), *GetCategoryNameForAnalytics(PropertyChain), *PropertyName), ValueString))
```

<a id="sym-1446866"></a>

## UInterchangePipelineBase::AddPropertyAnalytics::__anonb9a8cc7b0102

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 231 · function

```
FString UInterchangePipelineBase::AddPropertyAnalytics::__anonb9a8cc7b0102()
```

Лямбда AST · строки 231–248

```
231 Захват лямбды — [&PropertyChain]
232 Если (PropertyChain.Num() == 1)
234   Возвращает PropertyChain[0]->GetName()
237 Объявляет — TStringBuilder<256> StringBuilder;
238 Цикл — for (int32 PropertyIndex = PropertyChain.Num() - 1; PropertyIndex >= 0; --PropertyIndex)
240   Операция — StringBuilder << PropertyChain[PropertyIndex]->GetName()
241   Если (PropertyIndex > 0)
243     Операция — StringBuilder << TEXT(".")
247 Возвращает StringBuilder.ToString()
```

<a id="sym-1446867"></a>

## UInterchangePipelineBase::GetCategoryNameForAnalytics

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 287 · function

```
FString UInterchangePipelineBase::GetCategoryNameForAnalytics(const TArray<const FProperty * > & PropertyChain) const
```

AST · строки 287–307

```
289 Объявляет — FString CategoryName = FString();
290 Если (PropertyChain.IsEmpty())
292   Возвращает CategoryName
296 Ветка препроцессора — #if WITH_EDITORONLY_DATA
297   Если (const FProperty* Property = PropertyChain.Last())
299     Записывает в CategoryName значение Property->GetMetaData("Category")
300     Вызывает CategoryName.ReplaceCharInline(TEXT('.'), TEXT('_'))
301     Вызывает CategoryName.RemoveSpacesInline()
302     Записывает в CategoryName значение TEXT(".") + CategoryName
306 Возвращает CategoryName
```

<a id="sym-1446868"></a>

## UInterchangePipelineBase::LoadSettingsInternal

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 311 · function

```
void UInterchangePipelineBase::LoadSettingsInternal(const FName PipelineStackName,const FString & ConfigFilename,TMap<FName,FInterchangePipelinePropertyStates> & ParentPropertiesStates,bool bResetPreDialog,bool & bOutRequiresSaving)
```

AST · строки 311–453

```
313 Объявляет — int32 PortFlags = 0;
314 Объявляет — UClass* Class = this->GetClass();
315 Цикл — for (FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
319   Если (Property->HasAnyPropertyFlags(CPF_Transient) || !Property->HasAnyPropertyFlags(CPF_Edit))
321     Переходит к следующей итерации — continue;
324   Объявляет — FString SectionName = UE::Interchange::PipelinePrivate::CreateConfigSectionName(PipelineStackName, this);
326   Объявляет — constexpr bool bForce = false;
327   Объявляет — const FConfigSection* Section = GConfig->GetSection(*SectionName, bForce, ConfigFilename);
328   Если (!Section)
330     Записывает в SectionName значение UE::Interchange::PipelinePrivate::CreateConfigSectionName(PipelineStackName, Class)
331     Обновляет bOutRequiresSaving операцией |= с true
335   Объявляет — const FName PropertyName = Property->GetFName();
336   Объявляет — const FName PropertyPath = FName(Property->GetPathName());
337   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UInterchangePipelineBase, PropertiesStates))
339     Переходит к следующей итерации — continue;
341   Ветка препроцессора — #if WITH_EDITOR
342     Если (Property->GetBoolMetaData(FName("AlwaysResetToDefault")))
345       Переходит к следующей итерации — continue;
351   Если (const FInterchangePipelinePropertyStates* PropertyStates = ParentPropertiesStates.Find(PropertyPath))
353     Если (PropertyStates->IsPropertyLocked())
356       Переходит к следующей итерации — continue;
360     Если (bResetPreDialog && PropertyStates->IsPropertyPreDialogReset())
362       Переходит к следующей итерации — continue;
366   Объявляет — FString Key = Property->GetName();
367   Объявляет — const bool bIsPropertyInherited = Property->GetOwnerClass() != Class;
368   Объявляет — UObject* SuperClassDefaultObject = Class->GetSuperClass()->GetDefaultObject();
370   Объявляет — FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
371   Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(Property);
372   Если (Array)
374     Объявляет — constexpr bool bForce = false;
375     Объявляет — const FConfigSection* Section = GConfig->GetSection(*SectionName, bForce, ConfigFilename);
376     Если (Section != nullptr)
378       Объявляет — TArray<FConfigValue> List;
379       Объявляет — const FName KeyName(*Key, FNAME_Find);
380       Вызывает Section->MultiFind(KeyName, List)
382       Объявляет — FScriptArrayHelper_InContainer ArrayHelper(Array, this);
384       Если (List.Num() > 0)
386         Вызывает ArrayHelper.EmptyAndAddValues(List.Num())
387         Цикл — for (int32 i = List.Num() - 1, c = 0; i >= 0; i--, c++)
389           Вызывает Array->Inner->ImportText_Direct(*List[i].GetValue(), ArrayHelper.GetRawPtr(c), this, PortFlags)
392       Иначе
394         Объявляет — int32 Index = 0;
395         Объявляет — const FConfigValue* ElementValue = nullptr;
396         Тело цикла — do
399           Объявляет — FString IndexedKey = FString::Printf(TEXT("%s[%i]"), *Key, Index);
402           Объявляет — const FName IndexedName(*IndexedKey, FNAME_Find);
403           Если (IndexedName == NAME_None)
405             Выходит из ближайшего цикла или switch — break;
407           Записывает в ElementValue значение Section->Find(IndexedName)
410           Если (ElementValue != nullptr)
413             Вызывает ArrayHelper.ExpandForIndex(Index)
414             Вызывает Array->Inner->ImportText_Direct(*ElementValue->GetValue(), ArrayHelper.GetRawPtr(Index), this, PortFlags)
417           Операция — Index++
396         Условие продолжения — (ElementValue || Index < ArrayHelper.Num())
422   Иначе
422     Если (UInterchangePipelineBase* SubPipeline = SubObject ? Cast<UInterchangePipelineBase>(SubObject->GetObjectPropertyValue_InContainer(this)) : nullptr)
425       Если (SubPipeline->IsInOuter(this))
427         Вызывает SubPipeline->LoadSettingsInternal(PipelineStackName, ConfigFilename, ParentPropertiesStates, bResetPreDialog, bOutRequiresSaving)
430     Иначе
432       Цикл — for (int32 i = 0; i < Property->ArrayDim; i++)
434         Если (Property->ArrayDim != 1)
436           Записывает в Key значение FString::Printf(TEXT("%s[%i]"), *Property->GetName(), i)
439         Объявляет — FString Value;
440         Объявляет — bool bFoundValue = GConfig->GetString(*SectionName, *Key, Value, ConfigFilename);
442         Если (bFoundValue)
444           Если (Property->ImportText_Direct(*Value, Property->ContainerPtrToValuePtr<uint8>(this, i), this, PortFlags) == NULL)
447             Вызывает UE_LOGF(LogInterchangeCore, Error, "UInterchangePipeline (class:%ls) failed to load settings. Property: %ls Value: %ls", *this->GetClass()->GetName(), *Property->GetName(), *Value)
```

<a id="sym-1446869"></a>

## UInterchangePipelineBase::SaveSettingsInternal

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 455 · function

```
void UInterchangePipelineBase::SaveSettingsInternal(const FName PipelineStackName,const FString & ConfigFilename)
```

AST · строки 455–518

```
457 Объявляет — int32 PortFlags = 0;
458 Объявляет — UClass* Class = this->GetClass();
459 Цикл — for (FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
463   Если (Property->HasAnyPropertyFlags(CPF_Transient) || !Property->HasAnyPropertyFlags(CPF_Edit))
465     Переходит к следующей итерации — continue;
468   Объявляет — const FName PropertyName = Property->GetFName();
469   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UInterchangePipelineBase, PropertiesStates))
471     Переходит к следующей итерации — continue;
474   Объявляет — const FString SectionName = UE::Interchange::PipelinePrivate::CreateConfigSectionName(PipelineStackName, this);
475   Объявляет — FString Key = Property->GetName();
477   Объявляет — const bool bIsPropertyInherited = Property->GetOwnerClass() != Class;
478   Объявляет — UObject* SuperClassDefaultObject = Class->GetSuperClass()->GetDefaultObject();
479   Объявляет — FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
480   Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(Property);
481   Если (Array)
483     Вызывает GConfig->RemoveKeyFromSection(*SectionName, *Key, ConfigFilename)
485     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(Array, this);
486     Цикл — for (int32 i = 0; i < ArrayHelper.Num(); i++)
488       Объявляет — FString Buffer;
489       Вызывает Array->Inner->ExportTextItem_Direct(Buffer, ArrayHelper.GetRawPtr(i), ArrayHelper.GetRawPtr(i), this, PortFlags)
490       Вызывает GConfig->AddToSection(*SectionName, *Key, Buffer, ConfigFilename)
493   Иначе
493     Если (UInterchangePipelineBase* SubPipeline = SubObject ? Cast<UInterchangePipelineBase>(SubObject->GetObjectPropertyValue_InContainer(this)) : nullptr)
496       Если (SubPipeline->IsInOuter(this))
498         Вызывает SubPipeline->SaveSettingsInternal(PipelineStackName, ConfigFilename)
501     Иначе
503       Объявляет — TCHAR TempKey[MAX_SPRINTF] = TEXT("");
504       Цикл — for (int32 Index = 0; Index < Property->ArrayDim; Index++)
506         Если (Property->ArrayDim != 1)
508           Вызывает FCString::Sprintf(TempKey, TEXT("%s[%i]"), *Property->GetName(), Index)
509           Записывает в Key значение TempKey
512         Объявляет — FString Value;
513         Вызывает Property->ExportText_InContainer(Index, Value, this, this, this, PortFlags)
514         Вызывает GConfig->SetString(*SectionName, *Key, *Value, ConfigFilename)
```

<a id="sym-1446870"></a>

## UInterchangePipelineBase::GetMostPipelineOuter

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 520 · function

```
UInterchangePipelineBase * UInterchangePipelineBase::GetMostPipelineOuter() const
```

AST · строки 520–533

```
522 Объявляет — UInterchangePipelineBase* Top = (UInterchangePipelineBase*)this;
523 Цикл — for (;;)
525   Если (UInterchangePipelineBase* CurrentOuter = Cast<UInterchangePipelineBase>(Top->GetOuter()))
527     Записывает в Top значение CurrentOuter
528     Переходит к следующей итерации — continue;
530   Выходит из ближайшего цикла или switch — break;
532 Возвращает Top
```

<a id="sym-1446871"></a>

## UInterchangePipelineBase::GetPipelineDisplayName

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 535 · function

```
FString UInterchangePipelineBase::GetPipelineDisplayName() const
```

AST · строки 535–562

```
537 Объявляет — int32 PortFlags = 0;
538 Объявляет — UClass* Class = this->GetClass();
539 Цикл — for (FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
541   Объявляет — FStrProperty* StringProperty = CastField<FStrProperty>(Property);
542   Если (!StringProperty)
544     Переходит к следующей итерации — continue;
546   Объявляет — const FName PropertyName = Property->GetFName();
547   Если (PropertyName != FName("PipelineDisplayName"))
549     Переходит к следующей итерации — continue;
552   Объявляет — FString Value = StringProperty->GetPropertyValue_InContainer(this, 0);
553   Если (!Value.IsEmpty())
555     Возвращает Value
558   Выходит из ближайшего цикла или switch — break;
561 Возвращает GetName()
```

<a id="sym-1446872"></a>

## UInterchangePipelineBase::InternalToggleVisibilityPropertiesOfMetaDataValue

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 566 · function

```
void UInterchangePipelineBase::InternalToggleVisibilityPropertiesOfMetaDataValue(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,bool bDoTransientSubPipeline,const FString & MetaDataKey,const FString & MetaDataValue,const bool VisibilityState)
```

AST · строки 566–602

```
568 Если (!OuterMostPipeline)
570   Завершает вызов без значения
573 Объявляет — UClass* PipelineClass = Pipeline->GetClass();
574 Цикл — for (FProperty* Property = PipelineClass->PropertyLink; Property; Property = Property->PropertyLinkNext)
576   Объявляет — FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
577   Объявляет — UInterchangePipelineBase* SubPipeline = SubObject ? Cast<UInterchangePipelineBase>(SubObject->GetObjectPropertyValue_InContainer(Pipeline)) : nullptr;
578   Объявляет — const bool bSkipTransient = !bDoTransientSubPipeline || !SubPipeline;
580   Если (bSkipTransient && Property->HasAnyPropertyFlags(CPF_Transient))
582     Переходит к следующей итерации — continue;
585   Объявляет — const FName PropertyName = Property->GetFName();
586   Объявляет — const FName PropertyPath = FName(Property->GetPathName());
588   Если (SubPipeline)
590     Вызывает InternalToggleVisibilityPropertiesOfMetaDataValue(OuterMostPipeline, SubPipeline, bDoTransientSubPipeline, MetaDataKey, MetaDataValue, VisibilityState)
592   Иначе
594     Объявляет — FString CategoryName = Property->GetMetaData(*MetaDataKey);
595     Если (CategoryName.Equals(MetaDataValue))
597       Записывает в OuterMostPipeline->FindOrAddPropertyStates(PropertyPath).ReimportStates.bVisible значение VisibilityState
598       Записывает в OuterMostPipeline->FindOrAddPropertyStates(PropertyPath).ImportStates.bVisible значение VisibilityState
```

<a id="sym-1446873"></a>

## UInterchangePipelineBase::HidePropertiesOfCategory

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 604 · function

```
void UInterchangePipelineBase::HidePropertiesOfCategory(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,const FString & HideCategoryName,bool bDoTransientSubPipeline)
```

AST · строки 604–608

```
606 Объявляет — constexpr bool bVisibilityState = false;
607 Вызывает InternalToggleVisibilityPropertiesOfMetaDataValue(OuterMostPipeline, Pipeline, bDoTransientSubPipeline, TEXT("Category"), HideCategoryName, bVisibilityState)
```

<a id="sym-1446874"></a>

## UInterchangePipelineBase::HidePropertiesOfSubCategory

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 610 · function

```
void UInterchangePipelineBase::HidePropertiesOfSubCategory(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,const FString & HideSubCategoryName,bool bDoTransientSubPipeline)
```

AST · строки 610–614

```
612 Объявляет — constexpr bool bVisibilityState = false;
613 Вызывает InternalToggleVisibilityPropertiesOfMetaDataValue(OuterMostPipeline, Pipeline, bDoTransientSubPipeline, TEXT("SubCategory"), HideSubCategoryName, bVisibilityState)
```

<a id="sym-1446875"></a>

## UInterchangePipelineBase::HideProperty

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 616 · function

```
void UInterchangePipelineBase::HideProperty(UInterchangePipelineBase * OuterMostPipeline,UInterchangePipelineBase * Pipeline,const FName & HidePropertyName)
```

AST · строки 616–643

```
618 Если (!OuterMostPipeline)
620   Завершает вызов без значения
623 Объявляет — constexpr bool bVisibilityState = false;
624 Объявляет — UClass* PipelineClass = Pipeline->GetClass();
625 Цикл — for (FProperty* Property = PipelineClass->PropertyLink; Property; Property = Property->PropertyLinkNext)
627   Объявляет — FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
629   Если (SubObject || Property->HasAnyPropertyFlags(CPF_Transient))
631     Переходит к следующей итерации — continue;
634   Объявляет — const FName PropertyName = Property->GetFName();
635   Объявляет — const FName PropertyPath = FName(Property->GetPathName());
636   Если (HidePropertyName != PropertyName)
638     Переходит к следующей итерации — continue;
640   Записывает в OuterMostPipeline->FindOrAddPropertyStates(PropertyPath).ImportStates.bVisible значение bVisibilityState
641   Записывает в OuterMostPipeline->FindOrAddPropertyStates(PropertyPath).ReimportStates.bVisible значение bVisibilityState
```

<a id="sym-1446876"></a>

## GatherObjectAndWeakObjectPtrs

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 654 · function

```
void GatherObjectAndWeakObjectPtrs(UClass * Class,UObject * Object,TMap<FString,UObject * > & ObjectPtrs,TArray<FWeakObjectPtrData> & WeakObjectPtrs)
```

AST · строки 654–689

```
656 Цикл — for (TFieldIterator<FProperty> It(Class); It; ++It)
658   Объявляет — FProperty* Property = *It;
660   Объявляет — FString VariableName = Property->GetName();
662   Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
664     Объявляет — FWeakObjectPtrData& Data = WeakObjectPtrs.AddDefaulted_GetRef();
665     Записывает в Data.PropertyName значение Property->GetName()
666     Записывает в Data.WeakObjectProperty значение WeakObjectProperty
667     Записывает в Data.ValuePtr значение Property->ContainerPtrToValuePtr<uint8>(Object)
669   Иначе
669     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
671       Объявляет — const void* SubValue = Property->ContainerPtrToValuePtr<uint8>(Object);
672       Объявляет — UObject* SubObject = ObjectProperty->GetObjectPropertyValue(SubValue);
673       Если (SubObject)
675         Объявляет — FString PropertyName = Property->GetName();
676         Если (ObjectPtrs.Contains(PropertyName))
679           Переходит к следующей итерации — continue;
681         Вызывает ObjectPtrs.Add(PropertyName, SubObject)
683         Объявляет — UClass* SubObjectPropertyClass = SubObject->GetClass();
685         Вызывает GatherObjectAndWeakObjectPtrs(SubObjectPropertyClass, SubObject, ObjectPtrs, WeakObjectPtrs)
```

<a id="sym-1446877"></a>

## UInterchangePipelineBase::UpdateWeakObjectPtrs

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 691 · function

```
void UInterchangePipelineBase::UpdateWeakObjectPtrs()
```

AST · строки 691–705

```
694 Объявляет — TMap<FString, UObject*> ObjectPtrs;
695 Объявляет — TArray<FWeakObjectPtrData> WeakObjectPtrs;
696 Вызывает GatherObjectAndWeakObjectPtrs(GetClass(), this, ObjectPtrs, WeakObjectPtrs)
698 Перебор — for (FWeakObjectPtrData& WeakObjectPtrData : WeakObjectPtrs)
700   Если (ObjectPtrs.Contains(WeakObjectPtrData.PropertyName))
702     Вызывает WeakObjectPtrData.WeakObjectProperty->SetPropertyValue(WeakObjectPtrData.ValuePtr, ObjectPtrs[WeakObjectPtrData.PropertyName])
```

<a id="sym-1446878"></a>

## UInterchangePipelineBase::PostDuplicate

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 707 · function

```
void UInterchangePipelineBase::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 707–712

```
709 Вызывает Super::PostDuplicate(bDuplicateForPIE)
711 Вызывает UpdateWeakObjectPtrs()
```

<a id="sym-1446879"></a>

## UInterchangePipelineBase::Serialize

Source/Runtime/Interchange/Core/Private/InterchangePipelineBase.cpp, строка 714 · function

```
void UInterchangePipelineBase::Serialize(FArchive & Ar)
```

AST · строки 714–729

```
716 Вызывает Super::Serialize(Ar)
718 Если (Ar.GetPortFlags() & PPF_Duplicate)
720   Операция — Ar << bAllowPropertyStatesEdition
721   Операция — Ar << bIsReimportContext
722   Операция — Ar << bIsShowEssentials
723   Операция — Ar << bFromReimportOrOverride
724   Операция — Ar << Results
725   Операция — Ar << PropertiesStates
726   Операция — Ar << CachePropertiesStates
727   Операция — Ar << CacheContextParam
```

<a id="sym-1446880"></a>

## UInterchangeResult::ToJson

Source/Runtime/Interchange/Core/Private/InterchangeResult.cpp, строка 17 · function

```
FString UInterchangeResult::ToJson()
```

AST · строки 17–48

```
19 Объявляет — TSharedPtr<FJsonObject> MsgObject = MakeShared<FJsonObject>();
20 Объявляет — TSharedPtr<FJsonObject> PropertiesObject = MakeShared<FJsonObject>();
22 Вызывает MsgObject->SetStringField(TEXT("Type"), GetClass()->GetPathName())
24 Объявляет — TArray<TSharedPtr<FJsonValue>> Properties;
25 Цикл — for (TFieldIterator<FProperty> FieldIterator(GetClass()); FieldIterator; ++FieldIterator)
27   Объявляет — FProperty* Field = *FieldIterator;
28   Объявляет — FString PropertyName = Field->GetNameCPP();
29   Объявляет — FString PropertyValue;
30   Вызывает Field->ExportTextItem_InContainer(PropertyValue, this, nullptr, this, 0)
32   Объявляет — TSharedPtr<FJsonObject> Property = MakeShared<FJsonObject>();
33   Вызывает Property->SetStringField(TEXT("Name"), PropertyName)
34   Вызывает Property->SetStringField(TEXT("Value"), PropertyValue)
35   Вызывает Properties.Add(MakeShared<FJsonValueObject>(Property))
38 Вызывает MsgObject->SetArrayField(TEXT("Properties"), Properties)
40 Объявляет — FString JsonString;
41 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonString);
42 Если (!FJsonSerializer::Serialize(MsgObject.ToSharedRef(), JsonWriter))
45   Возвращает FString()
47 Возвращает JsonString
```

<a id="sym-1446881"></a>

## UInterchangeResult::FromJson

Source/Runtime/Interchange/Core/Private/InterchangeResult.cpp, строка 51 · function

```
UInterchangeResult * UInterchangeResult::FromJson(const FString & JsonString)
```

AST · строки 51–101

```
53 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = FJsonStringReader::Create(JsonString);
55 Объявляет — TSharedPtr<FJsonObject> MsgObject;
56 Если (!FJsonSerializer::Deserialize(Reader, MsgObject) || !MsgObject.IsValid())
59   Возвращает nullptr
62 Объявляет — FString ClassType;
63 Если (!MsgObject->TryGetStringField(TEXT("Type"), ClassType))
66   Возвращает nullptr
69 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Properties = nullptr;
70 Если (!MsgObject->TryGetArrayField(TEXT("Properties"), Properties))
73   Возвращает nullptr
76 Объявляет — UClass* ClassToImport = UClass::TryFindTypeSlow<UClass>(ClassType);
77 Объявляет — UInterchangeResult* Result = NewObject<UInterchangeResult>(GetTransientPackage(), ClassToImport);
79 Перебор — for (const TSharedPtr<FJsonValue>& Property : *Properties)
81   Объявляет — const TSharedPtr<FJsonObject>& PropertyObject = Property->AsObject();
83   Объявляет — FString PropertyName;
84   Объявляет — FString PropertyValue;
86   Если (!PropertyObject->TryGetStringField(TEXT("Name"), PropertyName))
88     Возвращает nullptr
91   Если (!PropertyObject->TryGetStringField(TEXT("Value"), PropertyValue))
93     Возвращает nullptr
96   Объявляет — FProperty* Field = ClassToImport->FindPropertyByName(FName(*PropertyName));
97   Вызывает Field->ImportText_InContainer(*PropertyValue, Result, Result, 0)
100 Возвращает Result
```

<a id="sym-1446882"></a>

## UInterchangeResult::GetMessageLogText

Source/Runtime/Interchange/Core/Private/InterchangeResult.cpp, строка 103 · function

```
FText UInterchangeResult::GetMessageLogText() const
```

AST · строки 103–129

```
105 Объявляет — FString SourceText = SourceAssetName;
108 Объявляет — const int32 MaximumSourceNameLength = 512;
109 Если (SourceText.Len() > MaximumSourceNameLength)
111   Объявляет — const int32 CountingFromLeftRightChopIndex = SourceText.Len() - (MaximumSourceNameLength-3);
112   Записывает в SourceText значение TEXT("...") + SourceText.RightChop(CountingFromLeftRightChopIndex)
115 Объявляет — const FText AssetTypeName = FText::FromString(AssetType ? AssetType->GetName() : TEXT("Unknown"));
116 Объявляет — FString AssetName = AssetFriendlyName;
118 Если (AssetName.IsEmpty())
120   Объявляет — FSoftObjectPath AssetSoftPath(DestinationAssetName);
121   Записывает в AssetName значение AssetSoftPath.GetAssetName()
122   Если (AssetSoftPath.IsSubobject())
124     Записывает в AssetName значение FPaths::GetExtension(AssetSoftPath.GetSubPathString())
128 Возвращает FText::Format(NSLOCTEXT("InterchangeManager", "MessageLog", "[{0} : '{1}', {2}] {3}"), FText::FromString(SourceText), FText::FromString(AssetName), AssetTypeName, GetText())
```

<a id="sym-1446883"></a>

## UInterchangeResultsContainer::Empty

Source/Runtime/Interchange/Core/Private/InterchangeResultsContainer.cpp, строка 8 · function

```
void UInterchangeResultsContainer::Empty()
```

AST · строки 8–12

```
10 Объявляет — FScopeLock ScopeLock(&Lock);
11 Вызывает Results.Empty()
```

<a id="sym-1446884"></a>

## UInterchangeResultsContainer::Append

Source/Runtime/Interchange/Core/Private/InterchangeResultsContainer.cpp, строка 15 · function

```
void UInterchangeResultsContainer::Append(UInterchangeResultsContainer * Other)
```

AST · строки 15–19

```
17 Объявляет — FScopeLock ScopeLock(&Lock);
18 Вызывает Results.Append(Other->GetResults())
```

<a id="sym-1446885"></a>

## UInterchangeResultsContainer::Finalize

Source/Runtime/Interchange/Core/Private/InterchangeResultsContainer.cpp, строка 22 · function

```
void UInterchangeResultsContainer::Finalize()
```

AST · строки 22–29

```
24 Вызывает check(IsInGameThread())
25 Перебор — for (UInterchangeResult* Result : Results)
27   Вызывает Result->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-1446886"></a>

## UInterchangeSourceData::UInterchangeSourceData

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 7 · function

```
UInterchangeSourceData::UInterchangeSourceData()
```

AST · строки 7–11

```
9 Записывает в Filename значение TEXT("")
10 Вызывает FileContentHashCache.Reset()
```

<a id="sym-1446887"></a>

## UInterchangeSourceData::UInterchangeSourceData

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 13 · function

```
UInterchangeSourceData::UInterchangeSourceData(FString InFilename)
```

Передаёт управление SetFilename с аргументами InFilename. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetFilename(InFilename)
```

<a id="sym-1446888"></a>

## UInterchangeSourceData::GetContextObjectByTag

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 18 · function

```
UObject * UInterchangeSourceData::GetContextObjectByTag(const FString & Tag) const
```

Возвращает результат ContextObjectsByTag.FindRef с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает ContextObjectsByTag.FindRef(Tag)
```

<a id="sym-1446889"></a>

## UInterchangeSourceData::SetContextObjectByTag

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 23 · function

```
void UInterchangeSourceData::SetContextObjectByTag(const FString & Tag,UObject * Object) const
```

Передаёт управление ContextObjectsByTag.Add с аргументами Tag, Object. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает ContextObjectsByTag.Add(Tag, Object)
```

<a id="sym-1446890"></a>

## UInterchangeSourceData::GetAllContextObjectTags

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 28 · function

```
TArray<FString> UInterchangeSourceData::GetAllContextObjectTags() const
```

AST · строки 28–33

```
30 Объявляет — TArray<FString> Result;
31 Вызывает ContextObjectsByTag.GetKeys(Result)
32 Возвращает Result
```

<a id="sym-1446891"></a>

## UInterchangeSourceData::RemoveAllContextObjects

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 35 · function

```
void UInterchangeSourceData::RemoveAllContextObjects() const
```

Передаёт управление ContextObjectsByTag.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ContextObjectsByTag.Reset()
```

<a id="sym-1446892"></a>

## UInterchangeSourceData::ComputeFileContentHashCache

Source/Runtime/Interchange/Core/Private/InterchangeSourceData.cpp, строка 40 · function

```
void UInterchangeSourceData::ComputeFileContentHashCache() const
```

AST · строки 40–49

```
42 Вызывает FileContentHashCache.Reset()
43 Если (!Filename.IsEmpty())
47   Записывает в FileContentHashCache значение FMD5Hash::HashFile(*Filename)
```

<a id="sym-1446893"></a>

## UE::Interchange::FInterchangeTaskBase::SetTaskStatus

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 21 · function

```
bool UE::Interchange::FInterchangeTaskBase::SetTaskStatus(EInterchangeTaskStatus NewTaskStatus)
```

Границы Ctags · строки 21–35

```
23 Объявляет — FScopeLock TaskStatusLock(&TaskStatusCriticalSection);
24 Если (TaskStatus == NewTaskStatus)
26   Возвращает true
29 Если (!ensure(TaskStatus != EInterchangeTaskStatus::Done))
31   Возвращает false
33 Записывает в TaskStatus значение NewTaskStatus
34 Возвращает true
```

<a id="sym-1446894"></a>

## UE::Interchange::FInterchangeTaskBase::SetPrerequisites

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 37 · function

```
void UE::Interchange::FInterchangeTaskBase::SetPrerequisites(const TArray<uint64> & InPrerequisiteTasks)
```

Границы Ctags · строки 37–41

```
39 Вызывает check(GetTaskStatus() == EInterchangeTaskStatus::Waiting)
40 Записывает в PrerequisiteTasks значение InPrerequisiteTasks
```

<a id="sym-1446895"></a>

## UE::Interchange::FInterchangeTaskBase::Wait

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 43 · function

```
void UE::Interchange::FInterchangeTaskBase::Wait() const
```

Границы Ctags · строки 43–46

```
45 Вызывает FInterchangeTaskSystem::Get().WaitUntilTasksComplete({ TaskId })
```

<a id="sym-1446896"></a>

## UE::Interchange::FInterchangeTaskSystem::FInterchangeTaskSystem

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 48 · function

```
UE::Interchange::FInterchangeTaskSystem::FInterchangeTaskSystem()
```

Границы Ctags · строки 48–54

```
50 Если (!bIsCreatingSingleton)
52   Вызывает ensureMsgf(bIsCreatingSingleton, TEXT("Interchange task system is a singleton you must call UE::Interchange::FInterchangeTaskSystem::Get() to access it."))
```

<a id="sym-1446897"></a>

## UE::Interchange::FInterchangeTaskSystem::Get

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 56 · function

```
UE::Interchange::FInterchangeTaskSystem & UE::Interchange::FInterchangeTaskSystem::Get()
```

Границы Ctags · строки 56–113

```
58 Объявляет — static TSharedPtr<FInterchangeTaskSystem, ESPMode::ThreadSafe> TaskSystemPtr;
59 Объявляет — static bool bEndOfSingletonLife = false;
61 Если (!TaskSystemPtr.IsValid())
64   Вызывает check(IsInGameThread())
67   Если (bEndOfSingletonLife)
69     Вызывает ensure(!bEndOfSingletonLife)
72   Записывает в bIsCreatingSingleton значение true
73   Записывает в TaskSystemPtr значение MakeShared<FInterchangeTaskSystem, ESPMode::ThreadSafe>().ToSharedPtr()
74   Записывает в bIsCreatingSingleton значение false
78   Записывает в TaskSystemPtr->TickTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("InterchangeTaskSystemTickHandle"), 0.0f, [](float DeltaTime) { TaskSystemPtr->Tick(); return true; //Return true will keep the tick active })
84   Вызывает FCoreDelegates::OnPreExit.AddLambda([]() { if (!ensure(TaskSystemPtr.IsValid())) { return; } //We cancel any running task when we pre exit the engine for (TPair<uint64, TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe>> TaskInfo : TaskSystemPtr->TaskPerIdMap) { //Cancel any task TaskSystemPtr->CancelTask(TaskInfo.Key, false); } if (TaskSystemPtr->TickTickerHandle.IsValid()) { FTSTicker::RemoveTicker(TaskSystemPtr->TickTickerHandle); TaskSystemPtr->TickTickerHandle.Reset(); } //Free the singleton bEndOfSingletonLife = true; TaskSystemPtr = nullptr; })
111 Вызывает check(TaskSystemPtr.IsValid())
112 Возвращает *TaskSystemPtr.Get()
```

<a id="sym-1446898"></a>

## UE::Interchange::FInterchangeTaskSystem::Get::__anon73af06820102

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 79 · function

```
UE::Interchange::FInterchangeTaskSystem::Get::__anon73af06820102(float DeltaTime)
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — []
80 Вызывает TaskSystemPtr->Tick()
81 Возвращает true
```

<a id="sym-1446899"></a>

## UE::Interchange::FInterchangeTaskSystem::Get::__anon73af06820202

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 85 · function

```
UE::Interchange::FInterchangeTaskSystem::Get::__anon73af06820202()
```

Лямбда AST · строки 85–107

```
84 Захват лямбды — []
86 Если (!ensure(TaskSystemPtr.IsValid()))
88   Завершает вызов без значения
92 Перебор — for (TPair<uint64, TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe>> TaskInfo : TaskSystemPtr->TaskPerIdMap)
95   Вызывает TaskSystemPtr->CancelTask(TaskInfo.Key, false)
98 Если (TaskSystemPtr->TickTickerHandle.IsValid())
100   Вызывает FTSTicker::RemoveTicker(TaskSystemPtr->TickTickerHandle)
101   Вызывает TaskSystemPtr->TickTickerHandle.Reset()
105 Записывает в bEndOfSingletonLife значение true
106 Записывает в TaskSystemPtr значение nullptr
```

<a id="sym-1446900"></a>

## UE::Interchange::FInterchangeTaskSystem::AddTask

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 115 · function

```
uint64 UE::Interchange::FInterchangeTaskSystem::AddTask(TSharedPtr<FInterchangeTaskBase,ESPMode::ThreadSafe> Task,TArray<uint64> & TaskPrerequisites)
```

Границы Ctags · строки 115–126

```
117 Объявляет — FScopeLock TaskPerIdMapLock(&TaskPerIdMapCriticalSection);
118 Объявляет — FScopeLock PriorityValueLock(&PriorityValueCriticalSection);
120 Вызывает Task->SetTaskStatus(EInterchangeTaskStatus::Waiting)
121 Записывает в Task->TaskId значение PriorityValue++
122 Вызывает Task->SetPrerequisites(TaskPrerequisites)
123 Вызывает TaskPerIdMap.Add(Task->TaskId, Task)
125 Возвращает Task->TaskId
```

<a id="sym-1446901"></a>

## UE::Interchange::FInterchangeTaskSystem::AddTask

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 128 · function

```
uint64 UE::Interchange::FInterchangeTaskSystem::AddTask(TSharedPtr<FInterchangeTaskBase,ESPMode::ThreadSafe> Task)
```

Границы Ctags · строки 128–132

```
130 Объявляет — TArray<uint64> EmptyArray;
131 Возвращает AddTask(Task, EmptyArray)
```

<a id="sym-1446902"></a>

## UE::Interchange::FInterchangeTaskSystem::GetTaskStatus

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 134 · function

```
UE::Interchange::EInterchangeTaskStatus UE::Interchange::FInterchangeTaskSystem::GetTaskStatus(const uint64 TaskId) const
```

Границы Ctags · строки 134–145

```
136 Объявляет — FScopeLock TaskPerIdMapLock(&TaskPerIdMapCriticalSection);
137 Если (TaskPerIdMap.Contains(TaskId))
139   Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(TaskId);
140   Возвращает Task->GetTaskStatus()
144 Возвращает EInterchangeTaskStatus::Done
```

<a id="sym-1446903"></a>

## UE::Interchange::FInterchangeTaskSystem::InternalAddCancelRequestNoLock

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 147 · function

```
void UE::Interchange::FInterchangeTaskSystem::InternalAddCancelRequestNoLock(const uint64 TaskId,bool bCancelPrerequisites)
```

Границы Ctags · строки 147–165

```
149 Если (!TaskPerIdMap.Contains(TaskId))
152   Завершает вызов без значения
155 Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(TaskId);
156 Объявляет — uint64& CanceltaskIdRequest = CancelTaskRequests.AddDefaulted_GetRef();
157 Записывает в CanceltaskIdRequest значение Task->GetTaskId()
158 Если (bCancelPrerequisites)
160   Перебор — for (uint64 PrerequisiteTaskId : Task->GetPrerequisiteTasks())
162     Вызывает InternalAddCancelRequestNoLock(PrerequisiteTaskId, bCancelPrerequisites)
```

<a id="sym-1446904"></a>

## UE::Interchange::FInterchangeTaskSystem::CancelTask

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 167 · function

```
void UE::Interchange::FInterchangeTaskSystem::CancelTask(const uint64 TaskId,bool bCancelPrerequisites)
```

Границы Ctags · строки 167–172

```
169 Объявляет — FScopeLock TaskPerIdMapLock(&TaskPerIdMapCriticalSection);
170 Объявляет — FScopeLock CancelTaskRequestsLock(&CancelTaskRequestsCriticalSection);
171 Вызывает InternalAddCancelRequestNoLock(TaskId, bCancelPrerequisites)
```

<a id="sym-1446905"></a>

## UE::Interchange::FInterchangeTaskSystem::WaitUntilTasksComplete

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 174 · function

```
void UE::Interchange::FInterchangeTaskSystem::WaitUntilTasksComplete(const TArray<uint64> & TasksToComplete)
```

Границы Ctags · строки 174–214

```
176 Вызывает check(IsInGameThread())
177 Объявляет — const FTimespan MicroSecondTimespan = FTimespan::FromMicroseconds(1);
178 Объявляет — const float DeltaSecond = static_cast<float>(MicroSecondTimespan.GetTotalSeconds());
180 Вызывает FPlatformProcess::ConditionalSleep([this, &TasksToComplete, &MicroSecondTimespan]() { LLM_SCOPE_BYNAME(TEXT("Interchange")); bool bTasksCompleted = true; //Look if all tasks are completed { FScopeLock TaskPerIdMapLock(&TaskPerIdMapCriticalSection); for (uint64 TaskId : TasksToComplete) { if (TaskPerIdMap.Contains(TaskId)) { TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(TaskId); if (Task->GetTaskStatus() != EInterchangeTaskStatus::Done) { bTasksCompleted = false; break; } } } } if (!bTasksCompleted) { //Tick all systems our tasks can depends to avoid stalling the game thread //We cannot tick the "core ticker" since we are already inside a tick and it will assert. //We cannot tick "runnable thread" it create some issue with the garbage collector tasks //Tick Interchange task system Tick(); OnTaskSystemTick.Broadcast(); } return bTasksCompleted; }, DeltaSecond)
```

<a id="sym-1446906"></a>

## UE::Interchange::FInterchangeTaskSystem::WaitUntilTasksComplete::__anon73af06820302

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 181 · function

```
UE::Interchange::FInterchangeTaskSystem::WaitUntilTasksComplete::__anon73af06820302()
```

Лямбда AST · строки 181–213

```
180 Захват лямбды — [this, &TasksToComplete, &MicroSecondTimespan]
182 Вызывает LLM_SCOPE_BYNAME(TEXT("Interchange"))
183 Объявляет — bool bTasksCompleted = true;
186 Объявляет — FScopeLock TaskPerIdMapLock(&TaskPerIdMapCriticalSection);
187 Перебор — for (uint64 TaskId : TasksToComplete)
189   Если (TaskPerIdMap.Contains(TaskId))
191     Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(TaskId);
192     Если (Task->GetTaskStatus() != EInterchangeTaskStatus::Done)
194       Записывает в bTasksCompleted значение false
195       Выходит из ближайшего цикла или switch — break;
200 Если (!bTasksCompleted)
208   Вызывает Tick()
210   Вызывает OnTaskSystemTick.Broadcast()
212 Возвращает bTasksCompleted
```

<a id="sym-1446907"></a>

## UE::Interchange::FInterchangeTaskSystem::Tick

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 216 · function

```
void UE::Interchange::FInterchangeTaskSystem::Tick()
```

Границы Ctags с фрагментами · строки 216–369

```
218 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::Interchange::FInterchangeTaskSystem::Tick)
220 Вызывает check(IsInGameThread())
223 Вызывает ensure(!IsGarbageCollecting())
224 Ветка препроцессора — #if WITH_EDITOR
225   Вызывает ensure(!UE::GetIsEditorLoadingPackage())
228 Объявляет — FScopeLock TaskPerIdMapLock(&TaskPerIdMapCriticalSection);
232 Объявляет — FScopeLock CancelTaskRequestsLock(&CancelTaskRequestsCriticalSection);
233 Перебор — for (uint64 CancelTaskId : CancelTaskRequests)
235   Если (!TaskPerIdMap.Contains(CancelTaskId))
237     Переходит к следующей итерации — continue;
239   Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(CancelTaskId);
240   Если (Task->GetTaskStatus() == EInterchangeTaskStatus::Executing)
243     Вызывает Task->Wait()
245   Вызывает Task->SetTaskStatus(EInterchangeTaskStatus::Done)
248 Если (TaskPerIdMap.Num() == 0)
251   Вызывает ReleaseAndDoneTasks.Reset()
252   Завершает вызов без значения
255 Объявляет — TArray<uint64> WaitingGameThreadTick;
256 Объявляет — TArray<uint64> WaitingTaskGraph;
257 Объявляет — TSet<uint64> DoneTasks;
258 Перебор — for (TPair<uint64, TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe>>& TaskInfo : TaskPerIdMap)
260   Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskInfo.Value;
261   Если (Task->GetTaskStatus() == EInterchangeTaskStatus::Waiting)
263     Если (Task->GetTaskThread() == EInterchangeTaskThread::GameThread)
265       Вызывает WaitingGameThreadTick.Add(TaskInfo.Key)
267     Иначе
267       Если (Task->GetTaskThread() == EInterchangeTaskThread::AsyncThread)
269         Вызывает WaitingTaskGraph.Add(TaskInfo.Key)
272   Иначе
272     Если (Task->GetTaskStatus() == EInterchangeTaskStatus::Done)
274       Вызывает DoneTasks.Add(TaskInfo.Key)
280 Объявляет — auto SortLambda = [](const uint64& A, const uint64& B) { return A < B; };
285 Вызывает WaitingGameThreadTick.Sort(SortLambda)
286 Вызывает WaitingTaskGraph.Sort(SortLambda)
288 Объявляет — auto UpdateWaitingTask = [this, &DoneTasks](const TArray<uint64>& TaskIds, bool bTimeLimit) { double StartTime = bTimeLimit ? FPlatformTime::Seconds() : 0.0; for (uint64 TaskId : TaskIds) { bool bAllPrerequisitesCompleted = true; TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(TaskId); const TArray<uint64>& TaskPrerequisites = Task->GetPrerequisiteTasks(); for (uint64 PrerequisiteTaskId : TaskPrerequisites) { if (ReleaseAndDoneTasks.Contains(PrerequisiteTaskId) || DoneTasks.Contains(PrerequisiteTaskId)) { continue; } //if we have one waiting or executing task, prerequisites are not completed if (TaskPerIdMap.Contains(PrerequisiteTaskId)) { TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> PrerequisiteTask = TaskPerIdMap.FindChecked(PrerequisiteTaskId); if (PrerequisiteTask->GetTaskStatus() != EInterchangeTaskStatus::Done) { bAllPrerequisitesCompleted = false; break; } } } //Skip this task if not all prerequisite are completed if (!bAllPrerequisitesCompleted) { continue; } auto TaskCompletionHandler = [Task]() { //Only set the task to done if the status is executing if (Task->GetTaskStatus() == EInterchangeTaskStatus::Executing) { Task->SetTaskStatus(EInterchangeTaskStatus::Done); } }; if (Task->GetTaskThread() == EInterchangeTaskThread::GameThread) { //Prerequisites completed, we can execute the task Task->SetTaskStatus(EInterchangeTaskStatus::Executing); Task->Execute(); TaskCompletionHandler(); } else if (Task->GetTaskThread() == EInterchangeTaskThread::AsyncThread) { Task->SetTaskStatus(EInterchangeTaskStatus::Executing); Task->Future = Async(EAsyncExecution::TaskGraph , [Task]()->uint64 //Task callback { Task->Execute(); return Task->GetTaskId(); } , TaskCompletionHandler); //Completion callback } if (bTimeLimit && (FPlatformTime::Seconds() - StartTime > 0.03333)) { break; } } };
356 Объявляет — constexpr bool bTimeLimitTrue = true;
357 Вызывает UpdateWaitingTask(WaitingGameThreadTick, bTimeLimitTrue)
360 Объявляет — constexpr bool bTimeLimitFalse = false;
361 Вызывает UpdateWaitingTask(WaitingTaskGraph, bTimeLimitFalse)
364 Вызывает ReleaseAndDoneTasks.Append(DoneTasks)
365 Перебор — for (uint64 TaskId : DoneTasks)
367   Вызывает TaskPerIdMap.Remove(TaskId)
```

<a id="sym-1446908"></a>

## UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820402

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 281 · function

```
UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820402(const uint64& A, const uint64& B)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — []
282 Возвращает A < B
```

<a id="sym-1446909"></a>

## UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820502

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 289 · function

```
UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820502(const TArray<uint64>& TaskIds, bool bTimeLimit)
```

Лямбда AST · строки 289–353

```
288 Захват лямбды — [this, &DoneTasks]
290 Объявляет — double StartTime = bTimeLimit ? FPlatformTime::Seconds() : 0.0;
291 Перебор — for (uint64 TaskId : TaskIds)
293   Объявляет — bool bAllPrerequisitesCompleted = true;
294   Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> Task = TaskPerIdMap.FindChecked(TaskId);
295   Объявляет — const TArray<uint64>& TaskPrerequisites = Task->GetPrerequisiteTasks();
296   Перебор — for (uint64 PrerequisiteTaskId : TaskPrerequisites)
298     Если (ReleaseAndDoneTasks.Contains(PrerequisiteTaskId) || DoneTasks.Contains(PrerequisiteTaskId))
301       Переходит к следующей итерации — continue;
304     Если (TaskPerIdMap.Contains(PrerequisiteTaskId))
306       Объявляет — TSharedPtr<FInterchangeTaskBase, ESPMode::ThreadSafe> PrerequisiteTask = TaskPerIdMap.FindChecked(PrerequisiteTaskId);
307       Если (PrerequisiteTask->GetTaskStatus() != EInterchangeTaskStatus::Done)
309         Записывает в bAllPrerequisitesCompleted значение false
310         Выходит из ближайшего цикла или switch — break;
315   Если (!bAllPrerequisitesCompleted)
317     Переходит к следующей итерации — continue;
320   Объявляет — auto TaskCompletionHandler = [Task]() { //Only set the task to done if the status is executing if (Task->GetTaskStatus() == EInterchangeTaskStatus::Executing) { Task->SetTaskStatus(EInterchangeTaskStatus::Done); } };
329   Если (Task->GetTaskThread() == EInterchangeTaskThread::GameThread)
332     Вызывает Task->SetTaskStatus(EInterchangeTaskStatus::Executing)
333     Вызывает Task->Execute()
334     Вызывает TaskCompletionHandler()
336   Иначе
336     Если (Task->GetTaskThread() == EInterchangeTaskThread::AsyncThread)
338       Вызывает Task->SetTaskStatus(EInterchangeTaskStatus::Executing)
339       Записывает в Task->Future значение Async(EAsyncExecution::TaskGraph , [Task]()->uint64 //Task callback { Task->Execute(); return Task->GetTaskId(); } , TaskCompletionHandler)
348   Если (bTimeLimit && (FPlatformTime::Seconds() - StartTime > 0.03333))
350     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1446910"></a>

## UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820502::__anon73af06820602

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 321 · function

```
UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820502::__anon73af06820602()
```

Лямбда AST · строки 321–327

```
320 Захват лямбды — [Task]
323 Если (Task->GetTaskStatus() == EInterchangeTaskStatus::Executing)
325   Вызывает Task->SetTaskStatus(EInterchangeTaskStatus::Done)
```

<a id="sym-1446911"></a>

## UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820502::__anon73af06820702

Source/Runtime/Interchange/Core/Private/InterchangeTaskSystem.cpp, строка 341 · function

```
uint64 UE::Interchange::FInterchangeTaskSystem::Tick::__anon73af06820502::__anon73af06820702()
```

Лямбда AST · строки 341–344

```
340 Захват лямбды — [Task]
342 Вызывает Task->Execute()
343 Возвращает Task->GetTaskId()
```

<a id="sym-1446912"></a>

## UE::Interchange::TranslatorPrivate::CreateConfigSectionName

Source/Runtime/Interchange/Core/Private/InterchangeTranslatorBase.cpp, строка 13 · function

```
FString UE::Interchange::TranslatorPrivate::CreateConfigSectionName(UClass * TranslatorClass)
```

AST · строки 13–17

```
15 Объявляет — FString Section = TEXT("Interchange_Translator_ClassName_") + TranslatorClass->GetName();
16 Возвращает Section
```

<a id="sym-1446913"></a>

## UInterchangeTranslatorSettings::LoadSettings

Source/Runtime/Interchange/Core/Private/InterchangeTranslatorBase.cpp, строка 20 · function

```
void UInterchangeTranslatorSettings::LoadSettings()
```

AST · строки 20–107

```
22 Объявляет — const FString& ConfigFilename = GEditorPerProjectIni;
23 Объявляет — int32 PortFlags = 0;
24 Объявляет — UClass* Class = this->GetClass();
25 Объявляет — FString SectionName = UE::Interchange::TranslatorPrivate::CreateConfigSectionName(Class);
26 Цикл — for (FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
29   Если (Property->HasAnyPropertyFlags(CPF_Transient))
31     Переходит к следующей итерации — continue;
33   Объявляет — FString Key = Property->GetName();
34   Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(Property);
35   Если (Array)
37     Объявляет — const FConfigSection* Section = GConfig->GetSection(*SectionName, false/*bForce*/, ConfigFilename);
38     Если (Section != nullptr)
40       Объявляет — TArray<FConfigValue> List;
41       Объявляет — const FName KeyName(*Key, FNAME_Find);
42       Вызывает Section->MultiFind(KeyName, List)
44       Объявляет — FScriptArrayHelper_InContainer ArrayHelper(Array, this);
46       Если (List.Num() > 0)
48         Вызывает ArrayHelper.EmptyAndAddValues(List.Num())
49         Цикл — for (int32 i = List.Num() - 1, c = 0; i >= 0; i--, c++)
51           Вызывает Array->Inner->ImportText_Direct(*List[i].GetValue(), ArrayHelper.GetRawPtr(c), this, PortFlags)
54       Иначе
56         Объявляет — int32 Index = 0;
57         Объявляет — const FConfigValue* ElementValue = nullptr;
58         Тело цикла — do
61           Объявляет — FString IndexedKey = FString::Printf(TEXT("%s[%i]"), *Key, Index);
64           Объявляет — const FName IndexedName(*IndexedKey, FNAME_Find);
65           Если (IndexedName == NAME_None)
67             Выходит из ближайшего цикла или switch — break;
69           Записывает в ElementValue значение Section->Find(IndexedName)
72           Если (ElementValue != nullptr)
75             Вызывает ArrayHelper.ExpandForIndex(Index)
76             Вызывает Array->Inner->ImportText_Direct(*ElementValue->GetValue(), ArrayHelper.GetRawPtr(Index), this, PortFlags)
79           Операция — Index++
58         Условие продолжения — (ElementValue || Index < ArrayHelper.Num())
84   Иначе
86     Цикл — for (int32 i = 0; i < Property->ArrayDim; i++)
88       Если (Property->ArrayDim != 1)
90         Записывает в Key значение FString::Printf(TEXT("%s[%i]"), *Property->GetName(), i)
93       Объявляет — FString Value;
94       Объявляет — bool bFoundValue = GConfig->GetString(*SectionName, *Key, Value, ConfigFilename);
96       Если (bFoundValue)
98         Если (Property->ImportText_Direct(*Value, Property->ContainerPtrToValuePtr<uint8>(this, i), this, PortFlags) == NULL)
101           Вызывает UE_LOGF(LogInterchangeCore, Error, "UInterchangeTranslatorSettings (class:%ls) failed to load settings. Property: %ls Value: %ls", *this->GetClass()->GetName(), *Property->GetName(), *Value)
```

<a id="sym-1446914"></a>

## UInterchangeTranslatorSettings::SaveSettings

Source/Runtime/Interchange/Core/Private/InterchangeTranslatorBase.cpp, строка 109 · function

```
void UInterchangeTranslatorSettings::SaveSettings()
```

AST · строки 109–157

```
111 Объявляет — const FString& ConfigFilename = GEditorPerProjectIni;
112 Объявляет — int32 PortFlags = 0;
113 Объявляет — UClass* Class = this->GetClass();
114 Объявляет — FString SectionName = UE::Interchange::TranslatorPrivate::CreateConfigSectionName(Class);
116 Цикл — for (FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
119   Если (Property->HasAnyPropertyFlags(CPF_Transient))
121     Переходит к следующей итерации — continue;
124   Объявляет — FString Key = Property->GetName();
125   Объявляет — FObjectProperty* SubObject = CastField<FObjectProperty>(Property);
126   Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(Property);
127   Если (Array)
129     Вызывает GConfig->RemoveKeyFromSection(*SectionName, *Key, ConfigFilename)
131     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(Array, this);
132     Цикл — for (int32 i = 0; i < ArrayHelper.Num(); i++)
134       Объявляет — FString Buffer;
135       Вызывает Array->Inner->ExportTextItem_Direct(Buffer, ArrayHelper.GetRawPtr(i), ArrayHelper.GetRawPtr(i), this, PortFlags)
136       Вызывает GConfig->AddToSection(*SectionName, *Key, Buffer, ConfigFilename)
139   Иначе
141     Объявляет — TCHAR TempKey[MAX_SPRINTF] = TEXT("");
142     Цикл — for (int32 Index = 0; Index < Property->ArrayDim; Index++)
144       Если (Property->ArrayDim != 1)
146         Вызывает FCString::Sprintf(TempKey, TEXT("%s[%i]"), *Property->GetName(), Index)
147         Записывает в Key значение TempKey
150       Объявляет — FString Value;
151       Вызывает Property->ExportText_InContainer(Index, Value, this, this, this, PortFlags)
152       Вызывает GConfig->SetString(*SectionName, *Key, *Value, ConfigFilename)
156 Вызывает GConfig->Flush(0)
```

<a id="sym-1446915"></a>

## UInterchangeTranslatorBase::CanImportSourceData

Source/Runtime/Interchange/Core/Private/InterchangeTranslatorBase.cpp, строка 159 · function

```
bool UInterchangeTranslatorBase::CanImportSourceData(const UInterchangeSourceData * InSourceData) const
```

AST · строки 159–172

```
161 Объявляет — const bool bIncludeDot = false;
162 Объявляет — const FString Extension = FPaths::GetExtension(InSourceData->GetFilename(), bIncludeDot);
164 Объявляет — const bool bExtensionMatches = Algo::FindByPredicate( GetSupportedFormats(), [ &Extension ]( const FString& Format ) { return Format.StartsWith( Extension ); }) != nullptr;
171 Возвращает bExtensionMatches
```

<a id="sym-1446916"></a>

## UInterchangeTranslatorBase::CanImportSourceData::__anon36f6a2ef0102

Source/Runtime/Interchange/Core/Private/InterchangeTranslatorBase.cpp, строка 167 · function

```
UInterchangeTranslatorBase::CanImportSourceData::__anon36f6a2ef0102( const FString& Format )
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [ &Extension ]
168 Возвращает Format.StartsWith( Extension )
```

<a id="sym-1446917"></a>

## UE::Interchange::FBaseNodeStaticData::UniqueIDKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 30 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::UniqueIDKey()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FAttributeKey AttributeKey(TEXT("__UNQ_ID_"));
33 Возвращает AttributeKey
```

<a id="sym-1446918"></a>

## UE::Interchange::FBaseNodeStaticData::DisplayLabelKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 36 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::DisplayLabelKey()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FAttributeKey AttributeKey(TEXT("__DSPL_LBL_"));
39 Возвращает AttributeKey
```

<a id="sym-1446919"></a>

## UE::Interchange::FBaseNodeStaticData::NamespaceKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 42 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::NamespaceKey()
```

Границы Ctags · строки 42–46

```
44 Объявляет — static FAttributeKey AttributeKey(TEXT("__Namespace_"));
45 Возвращает AttributeKey
```

<a id="sym-1446920"></a>

## UE::Interchange::FBaseNodeStaticData::ParentIDKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 48 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::ParentIDKey()
```

Границы Ctags · строки 48–52

```
50 Объявляет — static FAttributeKey AttributeKey(TEXT("__PARENT_UID_"));
51 Возвращает AttributeKey
```

<a id="sym-1446921"></a>

## UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 54 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FAttributeKey AttributeKey(TEXT("__DESIRED_CHILD_INDEX_"));
57 Возвращает AttributeKey
```

<a id="sym-1446922"></a>

## UE::Interchange::FBaseNodeStaticData::IsEnabledKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 60 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::IsEnabledKey()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FAttributeKey AttributeKey(TEXT("__IS_NBLD_"));
63 Возвращает AttributeKey
```

<a id="sym-1446923"></a>

## UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 66 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FAttributeKey AttributeKey(TEXT("__TARGET_ASSET_IDS_"));
69 Возвращает AttributeKey
```

<a id="sym-1446924"></a>

## UE::Interchange::FBaseNodeStaticData::ClassTypeAttributeKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 72 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::ClassTypeAttributeKey()
```

Границы Ctags · строки 72–76

```
74 Объявляет — static FAttributeKey AttributeKey(TEXT("__ClassTypeAttribute__"));
75 Возвращает AttributeKey
```

<a id="sym-1446925"></a>

## UE::Interchange::FBaseNodeStaticData::AssetNameKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 78 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::AssetNameKey()
```

Границы Ctags · строки 78–82

```
80 Объявляет — static FAttributeKey AttributeKey(TEXT("__Asset_Name_Key__"));
81 Возвращает AttributeKey
```

<a id="sym-1446926"></a>

## UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 84 · function

```
const FAttributeKey & UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey()
```

Границы Ctags · строки 84–88

```
86 Объявляет — static FAttributeKey AttributeKey(TEXT("__Node_Container_Type_Key__"));
87 Возвращает AttributeKey
```

<a id="sym-1446927"></a>

## UInterchangeBaseNode::UInterchangeBaseNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 93 · function

```
UInterchangeBaseNode::UInterchangeBaseNode()
```

AST · строки 93–99

```
95 Записывает в Attributes значение MakeShared<UE::Interchange::FAttributeStorage, ESPMode::ThreadSafe>()
96 Вызывает TargetNodes.Initialize(Attributes, UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey().ToString())
97 Вызывает RegisterAttribute<bool>(UE::Interchange::FBaseNodeStaticData::IsEnabledKey(), true)
98 Вызывает RegisterAttribute<uint8>(UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey(), static_cast<uint8>(EInterchangeNodeContainerType::None))
```

<a id="sym-1446928"></a>

## UpdateNameForDebugging

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 102 · function

```
void UpdateNameForDebugging(UInterchangeBaseNode * Node)
```

AST · строки 102–116

```
104 Если (!GUseNodeUidAsName)
106   Завершает вызов без значения
110 Объявляет — const FString Name = Node->GetDisplayLabel() + TEXT(" | ") + Node->GetUniqueID();
112 Если (Name.Len() < NAME_SIZE && Node->Rename(*Name, nullptr, REN_Test))
114   Вызывает Node->Rename(*Name, nullptr, REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-1446929"></a>

## UInterchangeBaseNode::InitializeNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 119 · function

```
void UInterchangeBaseNode::InitializeNode(const FString & UniqueID,const FString & DisplayLabel,const EInterchangeNodeContainerType NodeContainerType)
```

AST · строки 119–143

```
121 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::UniqueIDKey(), UniqueID, UE::Interchange::EAttributeProperty::NoHash);
122 Если (!IsAttributeStorageResultSuccess(Result))
124   Вызывает LogAttributeStorageErrors(Result, TEXT("RegisterAttribute"), UE::Interchange::FBaseNodeStaticData::UniqueIDKey())
127 Если (!SetDisplayLabel(DisplayLabel))
129   Вызывает LogAttributeStorageErrors(Result, TEXT("RegisterAttribute"), UE::Interchange::FBaseNodeStaticData::DisplayLabelKey())
132 Записывает в Result значение Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey(), static_cast<uint8>(NodeContainerType))
133 Если (!IsAttributeStorageResultSuccess(Result))
135   Вызывает LogAttributeStorageErrors(Result, TEXT("RegisterAttribute"), UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey())
138 Записывает в bIsInitialized значение true
140 Ветка препроцессора — #if INTERCHANGE_USE_NODE_UID_AS_NAME
141   Вызывает UpdateNameForDebugging(this)
```

<a id="sym-1446930"></a>

## UInterchangeBaseNode::GetTypeName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 145 · function

```
FString UInterchangeBaseNode::GetTypeName() const
```

AST · строки 145–149

```
147 Объявляет — const FString TypeName = "BaseNode";
148 Возвращает TypeName
```

<a id="sym-1446931"></a>

## UInterchangeBaseNode::GetIconName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 151 · function

```
FName UInterchangeBaseNode::GetIconName() const
```

AST · строки 151–154

```
153 Возвращает NAME_None
```

<a id="sym-1446932"></a>

## UInterchangeBaseNode::GetKeyDisplayName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 158 · function

```
FString UInterchangeBaseNode::GetKeyDisplayName(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 158–200

```
160 Объявляет — FString KeyDisplayName = NodeAttributeKey.ToString();
161 Объявляет — FString NodeAttributeKeyString = NodeAttributeKey.ToString();
162 Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::ParentIDKey())
164   Записывает в KeyDisplayName значение TEXT("Parent Unique ID")
166 Иначе
166   Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::DisplayLabelKey())
168     Записывает в KeyDisplayName значение TEXT("Name")
170   Иначе
170     Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::IsEnabledKey())
172       Записывает в KeyDisplayName значение TEXT("Enabled")
174     Иначе
174       Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::UniqueIDKey())
176         Записывает в KeyDisplayName значение TEXT("Unique ID")
178       Иначе
178         Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::ClassTypeAttributeKey())
180           Записывает в KeyDisplayName значение TEXT("Node Class Type")
182         Иначе
182           Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::AssetNameKey())
184             Записывает в KeyDisplayName значение TEXT("Imported Asset Name")
186           Иначе
186             Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey())
188               Записывает в KeyDisplayName значение TEXT("Node Container Type")
190             Иначе
190               Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey())
192                 Записывает в KeyDisplayName значение TEXT("Target Asset Count")
194               Иначе
194                 Если (NodeAttributeKeyString.StartsWith(UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey().ToString()))
196                   Записывает в KeyDisplayName значение UE::Interchange::BuildDisplayNameForArrayKey(TEXT("Target Asset Index "), NodeAttributeKeyString)
199 Возвращает KeyDisplayName
```

<a id="sym-1446933"></a>

## UInterchangeBaseNode::ShouldHideAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 202 · function

```
bool UInterchangeBaseNode::ShouldHideAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 202–235

```
205 Если (UserInterfaceContext == EInterchangeNodeUserInterfaceContext::Preview)
207   Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::ParentIDKey())
209     Возвращает true
211   Иначе
211     Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::IsEnabledKey())
213       Возвращает true
215     Иначе
215       Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::UniqueIDKey())
217         Возвращает true
219       Иначе
219         Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey())
221           Возвращает true
223         Иначе
223           Если (NodeAttributeKey == UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey())
225             Возвращает true
227           Иначе
227             Если (NodeAttributeKey.ToString().StartsWith(UE::Interchange::FBaseNodeStaticData::TargetAssetIDsKey().ToString()))
229               Возвращает true
234 Возвращает false
```

<a id="sym-1446934"></a>

## UInterchangeBaseNode::GetAttributeCategory

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 237 · function

```
FString UInterchangeBaseNode::GetAttributeCategory(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

AST · строки 237–246

```
239 Объявляет — FString CategoryName = "Attributes";
240 Объявляет — const FString NodeAttributeString = NodeAttributeKey.ToString();
241 Если (NodeAttributeString.StartsWith(TEXT("UserDefined_")) && NodeAttributeString.EndsWith(TEXT("_Value")))
243   Записывает в CategoryName значение TEXT("Custom Attributes")
245 Возвращает CategoryName
```

<a id="sym-1446935"></a>

## UInterchangeBaseNode::HasAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 250 · function

```
bool UInterchangeBaseNode::HasAttribute(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

Возвращает результат Attributes->ContainAttribute с аргументами NodeAttributeKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Attributes->ContainAttribute(NodeAttributeKey)
```

<a id="sym-1446936"></a>

## UInterchangeBaseNode::GetAttributeType

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 255 · function

```
UE::Interchange::EAttributeTypes UInterchangeBaseNode::GetAttributeType(const UE::Interchange::FAttributeKey & NodeAttributeKey) const
```

Возвращает результат Attributes->GetAttributeType с аргументами NodeAttributeKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает Attributes->GetAttributeType(NodeAttributeKey)
```

<a id="sym-1446937"></a>

## UInterchangeBaseNode::GetAttributeKeys

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 260 · function

```
void UInterchangeBaseNode::GetAttributeKeys(TArray<UE::Interchange::FAttributeKey> & AttributeKeys) const
```

Передаёт управление Attributes->GetAttributeKeys с аргументами AttributeKeys. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает Attributes->GetAttributeKeys(AttributeKeys)
```

<a id="sym-1446938"></a>

## UInterchangeBaseNode::RemoveAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 265 · function

```
bool UInterchangeBaseNode::RemoveAttribute(const FString & NodeAttributeKey)
```

AST · строки 265–269

```
267 Вызывает Attributes->UnregisterAttribute(UE::Interchange::FAttributeKey(NodeAttributeKey))
268 Возвращает !HasAttribute(UE::Interchange::FAttributeKey(NodeAttributeKey))
```

<a id="sym-1446939"></a>

## UInterchangeBaseNode::AddBooleanAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 271 · function

```
bool UInterchangeBaseNode::AddBooleanAttribute(const FString & NodeAttributeKey,const bool & Value)
```

AST · строки 271–274

```
273 Объявляет — INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(bool);
```

<a id="sym-1446940"></a>

## UInterchangeBaseNode::GetBooleanAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 276 · function

```
bool UInterchangeBaseNode::GetBooleanAttribute(const FString & NodeAttributeKey,bool & OutValue) const
```

AST · строки 276–279

```
278 Объявляет — INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(bool);
```

<a id="sym-1446941"></a>

## UInterchangeBaseNode::AddInt32Attribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 281 · function

```
bool UInterchangeBaseNode::AddInt32Attribute(const FString & NodeAttributeKey,const int32 & Value)
```

Передаёт управление INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE с аргументами int32. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(int32)
```

<a id="sym-1446942"></a>

## UInterchangeBaseNode::GetInt32Attribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 286 · function

```
bool UInterchangeBaseNode::GetInt32Attribute(const FString & NodeAttributeKey,int32 & OutValue) const
```

Передаёт управление INTERCHANGE_BASE_NODE_GET_ATTRIBUTE с аргументами int32. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(int32)
```

<a id="sym-1446943"></a>

## UInterchangeBaseNode::AddFloatAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 291 · function

```
bool UInterchangeBaseNode::AddFloatAttribute(const FString & NodeAttributeKey,const float & Value)
```

AST · строки 291–294

```
293 Объявляет — INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(float);
```

<a id="sym-1446944"></a>

## UInterchangeBaseNode::GetFloatAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 296 · function

```
bool UInterchangeBaseNode::GetFloatAttribute(const FString & NodeAttributeKey,float & OutValue) const
```

AST · строки 296–299

```
298 Объявляет — INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(float);
```

<a id="sym-1446945"></a>

## UInterchangeBaseNode::AddDoubleAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 301 · function

```
bool UInterchangeBaseNode::AddDoubleAttribute(const FString & NodeAttributeKey,const double & Value)
```

AST · строки 301–304

```
303 Объявляет — INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(double);
```

<a id="sym-1446946"></a>

## UInterchangeBaseNode::GetDoubleAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 306 · function

```
bool UInterchangeBaseNode::GetDoubleAttribute(const FString & NodeAttributeKey,double & OutValue) const
```

AST · строки 306–309

```
308 Объявляет — INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(double);
```

<a id="sym-1446947"></a>

## UInterchangeBaseNode::AddStringAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 311 · function

```
bool UInterchangeBaseNode::AddStringAttribute(const FString & NodeAttributeKey,const FString & Value)
```

Передаёт управление INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE с аргументами FString. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(FString)
```

<a id="sym-1446948"></a>

## UInterchangeBaseNode::GetStringAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 316 · function

```
bool UInterchangeBaseNode::GetStringAttribute(const FString & NodeAttributeKey,FString & OutValue) const
```

Передаёт управление INTERCHANGE_BASE_NODE_GET_ATTRIBUTE с аргументами FString. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(FString)
```

<a id="sym-1446949"></a>

## UInterchangeBaseNode::AddGuidAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 321 · function

```
bool UInterchangeBaseNode::AddGuidAttribute(const FString & NodeAttributeKey,const FGuid & Value)
```

Передаёт управление INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE с аргументами FGuid. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(FGuid)
```

<a id="sym-1446950"></a>

## UInterchangeBaseNode::GetGuidAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 326 · function

```
bool UInterchangeBaseNode::GetGuidAttribute(const FString & NodeAttributeKey,FGuid & OutValue) const
```

Передаёт управление INTERCHANGE_BASE_NODE_GET_ATTRIBUTE с аргументами FGuid. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(FGuid)
```

<a id="sym-1446951"></a>

## UInterchangeBaseNode::AddLinearColorAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 331 · function

```
bool UInterchangeBaseNode::AddLinearColorAttribute(const FString & NodeAttributeKey,const FLinearColor & Value)
```

Передаёт управление INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE с аргументами FLinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(FLinearColor)
```

<a id="sym-1446952"></a>

## UInterchangeBaseNode::GetLinearColorAttribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 336 · function

```
bool UInterchangeBaseNode::GetLinearColorAttribute(const FString & NodeAttributeKey,FLinearColor & OutValue) const
```

Передаёт управление INTERCHANGE_BASE_NODE_GET_ATTRIBUTE с аргументами FLinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(FLinearColor)
```

<a id="sym-1446953"></a>

## UInterchangeBaseNode::AddVector2Attribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 341 · function

```
bool UInterchangeBaseNode::AddVector2Attribute(const FString & NodeAttributeKey,const FVector2f & Value)
```

Передаёт управление INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE с аргументами FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает INTERCHANGE_BASE_NODE_ADD_ATTRIBUTE(FVector2f)
```

<a id="sym-1446954"></a>

## UInterchangeBaseNode::GetVector2Attribute

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 346 · function

```
bool UInterchangeBaseNode::GetVector2Attribute(const FString & NodeAttributeKey,FVector2f & OutValue) const
```

Передаёт управление INTERCHANGE_BASE_NODE_GET_ATTRIBUTE с аргументами FVector2f. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает INTERCHANGE_BASE_NODE_GET_ATTRIBUTE(FVector2f)
```

<a id="sym-1446955"></a>

## UInterchangeBaseNode::GetUniqueID

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 351 · function

```
FString UInterchangeBaseNode::GetUniqueID() const
```

AST · строки 351–362

```
353 Вызывает ensure(bIsInitialized)
354 Объявляет — FString UniqueID;
355 Вызывает Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::UniqueIDKey()).Get(UniqueID)
356 Объявляет — FString Namespace;
357 Если (GetNamespace(Namespace))
359   Записывает в UniqueID значение Namespace + UniqueID
361 Возвращает UniqueID
```

<a id="sym-1446956"></a>

## UInterchangeBaseNode::GetDisplayLabel

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 364 · function

```
FString UInterchangeBaseNode::GetDisplayLabel() const
```

AST · строки 364–371

```
366 Вызывает ensure(bIsInitialized)
367 Вызывает checkSlow(Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::DisplayLabelKey()))
368 Объявляет — FString DisplayLabel;
369 Вызывает Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::DisplayLabelKey()).Get(DisplayLabel)
370 Возвращает DisplayLabel
```

<a id="sym-1446957"></a>

## UInterchangeBaseNode::SetDisplayLabel

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 373 · function

```
bool UInterchangeBaseNode::SetDisplayLabel(const FString & InDisplayLabel)
```

AST · строки 373–397

```
378 Объявляет — FString Sanitized = UE::Interchange::MakeSanitizedName(InDisplayLabel);
380 Объявляет — bool bSuccess = false;
382 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::DisplayLabelKey(), Sanitized);
383 Если (IsAttributeStorageResultSuccess(Result))
385   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::DisplayLabelKey());
386   Записывает в bSuccess значение Handle.IsValid()
389 Ветка препроцессора — #if INTERCHANGE_USE_NODE_UID_AS_NAME
390   Если (bIsInitialized && bSuccess)
392     Вызывает UpdateNameForDebugging(this)
396 Возвращает bSuccess
```

<a id="sym-1446958"></a>

## UInterchangeBaseNode::GetNamespace

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 399 · function

```
bool UInterchangeBaseNode::GetNamespace(FString & OutNamespace) const
```

AST · строки 399–412

```
401 Если (!Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::NamespaceKey()))
403   Возвращает false
405 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::NamespaceKey());
406 Если (Handle.IsValid())
408   Объявляет — UE::Interchange::EAttributeStorageResult Result = Handle.Get(OutNamespace);
409   Возвращает IsAttributeStorageResultSuccess(Result)
411 Возвращает false
```

<a id="sym-1446959"></a>

## UInterchangeBaseNode::SetNamespace

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 414 · function

```
bool UInterchangeBaseNode::SetNamespace(const FString & InNamespace)
```

AST · строки 414–431

```
416 Если (InNamespace.IsEmpty())
418   Если (Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::NamespaceKey()))
420     Вызывает Attributes->UnregisterAttribute(UE::Interchange::FBaseNodeStaticData::NamespaceKey())
422   Возвращает !Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::NamespaceKey())
424 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::NamespaceKey(), InNamespace);
425 Если (IsAttributeStorageResultSuccess(Result))
427   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::NamespaceKey());
428   Возвращает Handle.IsValid()
430 Возвращает false
```

<a id="sym-1446960"></a>

## UInterchangeBaseNode::GetParentUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 433 · function

```
FString UInterchangeBaseNode::GetParentUid() const
```

AST · строки 433–448

```
435 Если (!Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::ParentIDKey()))
437   Возвращает InvalidNodeUid()
440 Объявляет — FString ParentUniqueID;
441 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::ParentIDKey());
442 Если (Handle.IsValid())
444   Вызывает Handle.Get(ParentUniqueID)
445   Возвращает ParentUniqueID
447 Возвращает InvalidNodeUid()
```

<a id="sym-1446961"></a>

## UInterchangeBaseNode::SetParentUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 450 · function

```
bool UInterchangeBaseNode::SetParentUid(const FString & ParentUid)
```

AST · строки 450–459

```
452 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::ParentIDKey(), ParentUid);
453 Если (IsAttributeStorageResultSuccess(Result))
455   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::ParentIDKey());
456   Возвращает Handle.IsValid()
458 Возвращает false
```

<a id="sym-1446962"></a>

## UInterchangeBaseNode::GetDesiredChildIndex

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 461 · function

```
int32 UInterchangeBaseNode::GetDesiredChildIndex() const
```

AST · строки 461–476

```
463 Если (!Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey()))
465   Возвращает INDEX_NONE
468 Объявляет — int32 ChildIndex;
469 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<int32> Handle = Attributes->GetAttributeHandle<int32>(UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey());
470 Если (Handle.IsValid())
472   Вызывает Handle.Get(ChildIndex)
473   Возвращает ChildIndex
475 Возвращает INDEX_NONE
```

<a id="sym-1446963"></a>

## UInterchangeBaseNode::SetDesiredChildIndex

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 478 · function

```
bool UInterchangeBaseNode::SetDesiredChildIndex(const int32 & ChildIndex)
```

AST · строки 478–487

```
480 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey(), ChildIndex);
481 Если (IsAttributeStorageResultSuccess(Result))
483   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<int32> Handle = Attributes->GetAttributeHandle<int32>(UE::Interchange::FBaseNodeStaticData::DesiredChildIndexKey());
484   Возвращает Handle.IsValid()
486 Возвращает false
```

<a id="sym-1446964"></a>

## UInterchangeBaseNode::IsEnabled

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 489 · function

```
bool UInterchangeBaseNode::IsEnabled() const
```

AST · строки 489–504

```
491 Если (!Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::IsEnabledKey()))
493   Возвращает false
496 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FBaseNodeStaticData::IsEnabledKey());
497 Если (Handle.IsValid())
499   Объявляет — bool bIsEnabled = false;
500   Вызывает Handle.Get(bIsEnabled)
501   Возвращает bIsEnabled
503 Возвращает false
```

<a id="sym-1446965"></a>

## UInterchangeBaseNode::SetEnabled

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 506 · function

```
bool UInterchangeBaseNode::SetEnabled(const bool bIsEnabled)
```

AST · строки 506–515

```
508 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::IsEnabledKey(), bIsEnabled);
509 Если (IsAttributeStorageResultSuccess(Result))
511   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<bool> Handle = Attributes->GetAttributeHandle<bool>(UE::Interchange::FBaseNodeStaticData::IsEnabledKey());
512   Возвращает Handle.IsValid()
514 Возвращает false
```

<a id="sym-1446966"></a>

## UInterchangeBaseNode::GetNodeContainerType

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 517 · function

```
EInterchangeNodeContainerType UInterchangeBaseNode::GetNodeContainerType() const
```

AST · строки 517–531

```
519 Если (!Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey()))
521   Возвращает EInterchangeNodeContainerType::None
523 Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<uint8> Handle = Attributes->GetAttributeHandle<uint8>(UE::Interchange::FBaseNodeStaticData::NodeContainerTypeKey());
524 Если (Handle.IsValid())
526   Объявляет — uint8 Value = static_cast<uint8>(EInterchangeNodeContainerType::None);
527   Вызывает Handle.Get(Value)
528   Возвращает static_cast<EInterchangeNodeContainerType>(Value)
530 Возвращает EInterchangeNodeContainerType::None
```

<a id="sym-1446967"></a>

## UInterchangeBaseNode::GetHash

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 533 · function

```
FGuid UInterchangeBaseNode::GetHash() const
```

Возвращает результат Attributes->GetStorageHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает Attributes->GetStorageHash()
```

<a id="sym-1446968"></a>

## UInterchangeBaseNode::GetAssetName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 538 · function

```
FString UInterchangeBaseNode::GetAssetName() const
```

AST · строки 538–565

```
540 Объявляет — FString OutName = GetDisplayLabel();
541 Если (Attributes->ContainAttribute(UE::Interchange::FBaseNodeStaticData::AssetNameKey()))
543   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::AssetNameKey());
544   Если (Handle.IsValid())
546     Объявляет — FString Value;
547     Вызывает Handle.Get(Value)
548     Записывает в OutName значение Value
551 Если (OutName.Len() > 256)
554   Объявляет — FTCHARToUTF8 Converted(*OutName);
555   Объявляет — FMD5 MD5Gen;
556   Вызывает MD5Gen.Update((const uint8*)Converted.Get(), Converted.Length())
557   Объявляет — uint32 Digest[4];
558   Вызывает MD5Gen.Final((uint8*)Digest)
559   Объявляет — FString GuidStr = FGuid(Digest[0], Digest[1], Digest[2], Digest[3]).ToString(EGuidFormats::Base36Encoded);
562   Записывает в OutName значение OutName.Left(115) + GuidStr + OutName.Right(115)
564 Возвращает OutName
```

<a id="sym-1446969"></a>

## UInterchangeBaseNode::SetAssetName

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 567 · function

```
bool UInterchangeBaseNode::SetAssetName(const FString & AssetName)
```

AST · строки 567–576

```
569 Объявляет — UE::Interchange::EAttributeStorageResult Result = Attributes->RegisterAttribute(UE::Interchange::FBaseNodeStaticData::AssetNameKey(), AssetName);
570 Если (IsAttributeStorageResultSuccess(Result))
572   Объявляет — UE::Interchange::FAttributeStorage::TAttributeHandle<FString> Handle = Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::AssetNameKey());
573   Возвращает Handle.IsValid()
575 Возвращает false
```

<a id="sym-1446970"></a>

## UInterchangeBaseNode::GetTargetNodeCount

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 578 · function

```
int32 UInterchangeBaseNode::GetTargetNodeCount() const
```

Возвращает результат TargetNodes.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает TargetNodes.GetCount()
```

<a id="sym-1446971"></a>

## UInterchangeBaseNode::GetTargetNodeUids

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 583 · function

```
void UInterchangeBaseNode::GetTargetNodeUids(TArray<FString> & OutTargetAssets) const
```

Передаёт управление TargetNodes.GetItems с аргументами OutTargetAssets. Сам вызов записан как отдельная инструкция.

AST · строки 583–586

```
585 Вызывает TargetNodes.GetItems(OutTargetAssets)
```

<a id="sym-1446972"></a>

## UInterchangeBaseNode::AddTargetNodeUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 588 · function

```
bool UInterchangeBaseNode::AddTargetNodeUid(const FString & AssetUid) const
```

Возвращает результат TargetNodes.AddItem с аргументами AssetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает TargetNodes.AddItem(AssetUid)
```

<a id="sym-1446973"></a>

## UInterchangeBaseNode::RemoveTargetNodeUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 593 · function

```
bool UInterchangeBaseNode::RemoveTargetNodeUid(const FString & AssetUid) const
```

Возвращает результат TargetNodes.RemoveItem с аргументами AssetUid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает TargetNodes.RemoveItem(AssetUid)
```

<a id="sym-1446974"></a>

## UInterchangeBaseNode::InvalidNodeUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 598 · function

```
FString UInterchangeBaseNode::InvalidNodeUid()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает FString()
```

<a id="sym-1446975"></a>

## UInterchangeBaseNode::Serialize

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 603 · function

```
void UInterchangeBaseNode::Serialize(FArchive & Ar)
```

AST · строки 603–614

```
605 Объявляет — UE::Interchange::FAttributeStorage& RefAttributes = *(Attributes.Get());
606 Операция — Ar << RefAttributes
607 Если (Ar.IsLoading())
610   Записывает в bIsInitialized значение (Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::UniqueIDKey()).IsValid() && Attributes->GetAttributeHandle<FString>(UE::Interchange::FBaseNodeStaticData::DisplayLabelKey()).IsValid())
```

<a id="sym-1446976"></a>

## UInterchangeBaseNode::CompareNodeStorage

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 616 · function

```
void UInterchangeBaseNode::CompareNodeStorage(const UInterchangeBaseNode * NodeA,const UInterchangeBaseNode * NodeB,TArray<UE::Interchange::FAttributeKey> & RemovedAttributes,TArray<UE::Interchange::FAttributeKey> & AddedAttributes,TArray<UE::Interchange::FAttributeKey> & ModifiedAttributes)
```

AST · строки 616–619

```
618 Вызывает UE::Interchange::FAttributeStorage::CompareStorage(*(NodeA->Attributes), *(NodeB->Attributes), RemovedAttributes, AddedAttributes, ModifiedAttributes)
```

<a id="sym-1446977"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 621 · function

```
void UInterchangeBaseNode::CopyStorageAttributes(const UInterchangeBaseNode * SourceNode,UInterchangeBaseNode * DestinationNode,const TArray<UE::Interchange::FAttributeKey> & AttributeKeys)
```

AST · строки 621–624

```
623 Вызывает UE::Interchange::FAttributeStorage::CopyStorageAttributes(*(SourceNode->Attributes), *(DestinationNode->Attributes), AttributeKeys)
```

<a id="sym-1446978"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 626 · function

```
void UInterchangeBaseNode::CopyStorageAttributes(const UInterchangeBaseNode * SourceNode,UE::Interchange::FAttributeStorage & DestinationStorage,const TArray<UE::Interchange::FAttributeKey> & AttributeKeys)
```

AST · строки 626–629

```
628 Вызывает UE::Interchange::FAttributeStorage::CopyStorageAttributes(*(SourceNode->Attributes), DestinationStorage, AttributeKeys)
```

<a id="sym-1446979"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 631 · function

```
void UInterchangeBaseNode::CopyStorageAttributes(const UE::Interchange::FAttributeStorage & SourceStorage,UInterchangeBaseNode * DestinationNode,const TArray<UE::Interchange::FAttributeKey> & AttributeKeys)
```

AST · строки 631–634

```
633 Вызывает UE::Interchange::FAttributeStorage::CopyStorageAttributes(SourceStorage, *(DestinationNode->Attributes), AttributeKeys)
```

<a id="sym-1446980"></a>

## UInterchangeBaseNode::CopyStorageAttributes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 636 · function

```
void UInterchangeBaseNode::CopyStorageAttributes(const UInterchangeBaseNode * SourceNode,UE::Interchange::FAttributeStorage & DestinationStorage,const TArray<TPair<UE::Interchange::FAttributeKey,UE::Interchange::FAttributeKey>> & SrcDestAttributeKeys)
```

AST · строки 636–639

```
638 Вызывает UE::Interchange::FAttributeStorage::CopyStorageAttributes(*(SourceNode->Attributes), DestinationStorage, SrcDestAttributeKeys)
```

<a id="sym-1446981"></a>

## UInterchangeBaseNode::CopyStorage

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 641 · function

```
void UInterchangeBaseNode::CopyStorage(const UInterchangeBaseNode * SourceNode,UInterchangeBaseNode * DestinationNode)
```

AST · строки 641–644

```
643 Записывает в *(DestinationNode->Attributes) значение *(SourceNode->Attributes)
```

<a id="sym-1446982"></a>

## InterchangePrivateNodeBase::FindPropertyByPathChecked

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNode.cpp, строка 646 · function

```
FProperty * InterchangePrivateNodeBase::FindPropertyByPathChecked(TVariant<UObject *,uint8 * > & Container,UStruct * Outer,FStringView PropertyPath)
```

AST · строки 646–707

```
648 Объявляет — int32 SeparatorIndex;
649 Объявляет — FStringView PropertyName;
650 Объявляет — FStringView RestOfPropertyPath(PropertyPath);
651 Объявляет — FProperty* Property = nullptr;
653 Тело цикла — do
655   Если (!RestOfPropertyPath.FindChar(TEXT('.'), SeparatorIndex))
657     Записывает в SeparatorIndex значение RestOfPropertyPath.Len()
660   Записывает в PropertyName значение FStringView(RestOfPropertyPath.GetData(), SeparatorIndex)
662   Если (SeparatorIndex < RestOfPropertyPath.Len())
664     Записывает в RestOfPropertyPath значение FStringView(RestOfPropertyPath.GetData() + SeparatorIndex + 1, RestOfPropertyPath.Len() - SeparatorIndex - 1)
666   Иначе
668     Записывает в RestOfPropertyPath значение FStringView()
671   Записывает в Property значение FindFieldChecked<FProperty>(Outer, FName(PropertyName.Len(), PropertyName.GetData()))
673   Если (RestOfPropertyPath.Len() > 0)
675     Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
677       Записывает в Outer значение StructProperty->Struct
679       Если (Container.IsType<UObject*>())
681         Вызывает Container.Set<uint8*>(Property->ContainerPtrToValuePtr<uint8>(Container.Get<UObject*>()))
683       Иначе
685         Вызывает Container.Set<uint8*>(Property->ContainerPtrToValuePtr<uint8>(Container.Get<uint8*>()))
688     Иначе
688       Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
690         Объявляет — UObject* DestObject;
691         Если (Container.IsType<UObject*>())
693           Записывает в DestObject значение *Property->ContainerPtrToValuePtr<UObject*>(Container.Get<UObject*>())
695         Иначе
697           Записывает в DestObject значение *Property->ContainerPtrToValuePtr<UObject*>(Container.Get<uint8*>())
699         Записывает в Outer значение DestObject->GetClass()
700         Вызывает Container.Set<UObject*>(DestObject)
653 Условие продолжения — (RestOfPropertyPath.Len() > 0)
705 Вызывает check(Property)
706 Возвращает Property
```

<a id="sym-1446983"></a>

## UInterchangeBaseNodeContainer::UInterchangeBaseNodeContainer

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 18 · function

```
UInterchangeBaseNodeContainer::UInterchangeBaseNodeContainer()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-1446984"></a>

## UInterchangeBaseNodeContainer::AddNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 23 · function

```
FString UInterchangeBaseNodeContainer::AddNode(UInterchangeBaseNode * Node)
```

AST с фрагментами · строки 23–45

```
25 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::AddNode)
26 Если (!Node)
28   Возвращает UInterchangeBaseNode::InvalidNodeUid()
30 Объявляет — FString NodeUniqueID = Node->GetUniqueID();
31 Если (NodeUniqueID == UInterchangeBaseNode::InvalidNodeUid())
33   Возвращает UInterchangeBaseNode::InvalidNodeUid()
37 Если (Nodes.Contains(NodeUniqueID))
39   Возвращает NodeUniqueID
43 Вызывает Nodes.Add(NodeUniqueID, Node)
44 Возвращает NodeUniqueID
```

<a id="sym-1446985"></a>

## UInterchangeBaseNodeContainer::RemoveFactoryNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 47 · function

```
bool UInterchangeBaseNodeContainer::RemoveFactoryNode(const FString & NodeUniqueID)
```

AST с фрагментами · строки 47–57

```
49 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::RemoveFactoryNode)
50 Если (UInterchangeFactoryBaseNode* OldNode = GetFactoryNode(NodeUniqueID))
52   Вызывает Nodes.Remove(NodeUniqueID)
53   Возвращает true
56 Возвращает false
```

<a id="sym-1446986"></a>

## UInterchangeBaseNodeContainer::ReplaceFactoryNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 59 · function

```
bool UInterchangeBaseNodeContainer::ReplaceFactoryNode(const FString & NodeUniqueID,UInterchangeFactoryBaseNode * NewNode)
```

AST с фрагментами · строки 59–69

```
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::ReplaceNode)
62 Если (RemoveFactoryNode(NodeUniqueID))
64   Вызывает AddNode(NewNode)
65   Возвращает true
68 Возвращает false
```

<a id="sym-1446987"></a>

## UInterchangeBaseNodeContainer::IsNodeUidValid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 71 · function

```
bool UInterchangeBaseNodeContainer::IsNodeUidValid(const FString & NodeUniqueID) const
```

AST · строки 71–78

```
73 Если (NodeUniqueID == UInterchangeBaseNode::InvalidNodeUid())
75   Возвращает false
77 Возвращает Nodes.Contains(NodeUniqueID)
```

<a id="sym-1446988"></a>

## UInterchangeBaseNodeContainer::SetNamespace

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 80 · function

```
void UInterchangeBaseNodeContainer::SetNamespace(const FString & Namespace,UClass * TargetClass)
```

AST с фрагментами · строки 80–148

```
82 Операция — TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::SetNamespace) TMap<FString, FString> UniqueIdSwap
84 Вызывает UniqueIdSwap.Reserve(Nodes.Num())
86 Перебор — for (auto& NodeKeyValue : Nodes)
88   Объявляет — UInterchangeBaseNode* Node = NodeKeyValue.Value;
89   Если (TargetClass && !Node->GetClass()->IsChildOf(TargetClass))
91     Переходит к следующей итерации — continue;
93   Объявляет — const FString NodeUniqueId = Node->GetUniqueID();
94   Вызывает Node->SetNamespace(Namespace)
95   Вызывает UniqueIdSwap.Add(NodeUniqueId, Node->GetUniqueID())
99 Перебор — for (auto& NodeKeyValue : Nodes)
101   Объявляет — UInterchangeBaseNode* Node = NodeKeyValue.Value;
102   Объявляет — const FString NodeUniqueId = Node->GetUniqueID();
103   Объявляет — TArray<UE::Interchange::FAttributeKey> AttributeKeys;
104   Вызывает Node->GetAttributeKeys(AttributeKeys)
105   Перебор — for (const UE::Interchange::FAttributeKey& AttributeKey : AttributeKeys)
107     Если (Node->GetAttributeType(AttributeKey) != UE::Interchange::EAttributeTypes::String)
109       Переходит к следующей итерации — continue;
111     Если (AttributeKey == UE::Interchange::FBaseNodeStaticData::UniqueIDKey())
113       Переходит к следующей итерации — continue;
115     Объявляет — FString AttributeValue;
116     Если (!Node->GetStringAttribute(AttributeKey.Key, AttributeValue))
118       Переходит к следующей итерации — continue;
120     Перебор — for(const TPair<FString, FString>& OldAndNewUid : UniqueIdSwap)
123       Если (AttributeValue.Equals(OldAndNewUid.Key))
125         Вызывает Node->AddStringAttribute(AttributeKey.Key, OldAndNewUid.Value)
126         Выходит из ближайшего цикла или switch — break;
133 Перебор — for (const TPair<FString, FString>& OldUidToNewUid : UniqueIdSwap)
135   Если (OldUidToNewUid.Key == UInterchangeBaseNode::InvalidNodeUid())
137     Переходит к следующей итерации — continue;
139   Объявляет — UInterchangeBaseNode* ToReplaceNode = Nodes.FindRef(OldUidToNewUid.Key);
140   Если (!ToReplaceNode)
142     Переходит к следующей итерации — continue;
145   Вызывает Nodes.Remove(OldUidToNewUid.Key)
146   Вызывает AddNode(ToReplaceNode)
```

<a id="sym-1446989"></a>

## UInterchangeBaseNodeContainer::IterateNodes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 150 · function

```
void UInterchangeBaseNodeContainer::IterateNodes(TFunctionRef<void (const FString &,UInterchangeBaseNode *)> IterationLambda) const
```

AST · строки 150–156

```
152 Перебор — for (auto& NodeKeyValue : Nodes)
154   Вызывает IterationLambda(NodeKeyValue.Key, NodeKeyValue.Value)
```

<a id="sym-1446990"></a>

## UInterchangeBaseNodeContainer::BreakableIterateNodes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 158 · function

```
void UInterchangeBaseNodeContainer::BreakableIterateNodes(TFunctionRef<bool (const FString &,UInterchangeBaseNode *)> IterationLambda) const
```

AST · строки 158–167

```
160 Перебор — for (auto& NodeKeyValue : Nodes)
162   Если (IterationLambda(NodeKeyValue.Key, NodeKeyValue.Value))
164     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1446991"></a>

## UInterchangeBaseNodeContainer::GetRoots

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 169 · function

```
void UInterchangeBaseNodeContainer::GetRoots(TArray<FString> & RootNodes) const
```

AST · строки 169–178

```
171 Перебор — for (auto& NodeKeyValue : Nodes)
173   Если (NodeKeyValue.Value->GetParentUid() == UInterchangeBaseNode::InvalidNodeUid())
175     Вызывает RootNodes.Add(NodeKeyValue.Key)
```

<a id="sym-1446992"></a>

## UInterchangeBaseNodeContainer::GetNodes

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 180 · function

```
void UInterchangeBaseNodeContainer::GetNodes(const UClass * ClassNode,TArray<FString> & OutNodes) const
```

AST с фрагментами · строки 180–191

```
182 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::GetNodes) OutNodes.Empty()
184 Вызывает IterateNodes([&ClassNode, &OutNodes](const FString& NodeUid, UInterchangeBaseNode* Node) { if(Node->GetClass()->IsChildOf(ClassNode)) { OutNodes.Add(Node->GetUniqueID()); } })
```

<a id="sym-1446993"></a>

## UInterchangeBaseNodeContainer::GetNodes::__anon2602ba560102

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 185 · function

```
UInterchangeBaseNodeContainer::GetNodes::__anon2602ba560102(const FString& NodeUid, UInterchangeBaseNode* Node)
```

Лямбда AST · строки 185–190

```
184 Захват лямбды — [&ClassNode, &OutNodes]
186 Если (Node->GetClass()->IsChildOf(ClassNode))
188   Вызывает OutNodes.Add(Node->GetUniqueID())
```

<a id="sym-1446994"></a>

## UInterchangeBaseNodeContainer::GetNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 193 · function

```
const UInterchangeBaseNode * UInterchangeBaseNodeContainer::GetNode(const FString & NodeUniqueID) const
```

AST с фрагментами · строки 193–202

```
195 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::GetNode)
196 Если (NodeUniqueID == UInterchangeBaseNode::InvalidNodeUid())
198   Возвращает nullptr
200 Объявляет — UInterchangeBaseNode* Node = Nodes.FindRef(NodeUniqueID);
201 Возвращает Node
```

<a id="sym-1446995"></a>

## UInterchangeBaseNodeContainer::GetFactoryNode

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 204 · function

```
UInterchangeFactoryBaseNode * UInterchangeBaseNodeContainer::GetFactoryNode(const FString & NodeUniqueID) const
```

AST с фрагментами · строки 204–213

```
206 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::GetFactoryNode)
207 Если (NodeUniqueID == UInterchangeBaseNode::InvalidNodeUid())
209   Возвращает nullptr
211 Объявляет — UInterchangeFactoryBaseNode* FactoryNode = Cast< UInterchangeFactoryBaseNode>(Nodes.FindRef(NodeUniqueID));
212 Возвращает FactoryNode
```

<a id="sym-1446996"></a>

## UInterchangeBaseNodeContainer::SetNodeParentUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 215 · function

```
bool UInterchangeBaseNodeContainer::SetNodeParentUid(const FString & NodeUniqueID,const FString & NewParentNodeUid)
```

AST с фрагментами · строки 215–256

```
217 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::SetNodeParentUid) const
218 Объявляет — bool bClearParent = NewParentNodeUid == UInterchangeBaseNode::InvalidNodeUid();
220 Объявляет — UInterchangeBaseNode* Node = Nodes.FindRef(NodeUniqueID);
221 Если (!Node)
223   Возвращает false
226 Если (!bClearParent && !Nodes.Contains(NewParentNodeUid))
228   Возвращает false
232 Объявляет — const FString PreviousParent = Node->GetParentUid();
233 Если (PreviousParent != UInterchangeBaseNode::InvalidNodeUid())
235   Если (TArray<FString>* FoundPreviousChildren = ChildrenCache.Find(PreviousParent))
237     Вызывает FoundPreviousChildren->Remove(NodeUniqueID)
242 Если (bClearParent)
244   Вызывает Node->RemoveAttribute(UE::Interchange::FBaseNodeStaticData::ParentIDKey().Key)
246 Иначе
248   Вызывает Node->SetParentUid(NewParentNodeUid)
251   Объявляет — TArray<FString>& Children = ChildrenCache.FindOrAdd(NewParentNodeUid);
252   Вызывает Children.Add(NodeUniqueID)
255 Возвращает true
```

<a id="sym-1446997"></a>

## UInterchangeBaseNodeContainer::ClearNodeParentUid

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 258 · function

```
bool UInterchangeBaseNodeContainer::ClearNodeParentUid(const FString & NodeUniqueID)
```

AST · строки 258–261

```
260 Возвращает SetNodeParentUid(NodeUniqueID, UInterchangeBaseNode::InvalidNodeUid())
```

<a id="sym-1446998"></a>

## UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 263 · function

```
bool UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex(const FString & NodeUniqueID,const int32 & NewNodeChildIndex)
```

AST с фрагментами · строки 263–285

```
265 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::SetNodeDesiredChildIndex)
266 Объявляет — UInterchangeBaseNode* Node = Nodes.FindRef(NodeUniqueID);
267 Если (!Node)
269   Возвращает false
271 Объявляет — int32 OldNodeChildIndex = Node->GetDesiredChildIndex();
272 Если (OldNodeChildIndex != NewNodeChildIndex)
274   Вызывает Node->SetDesiredChildIndex(NewNodeChildIndex)
275   Объявляет — FString ParentNodeUid = Node->GetParentUid();
276   Если (ParentNodeUid != UInterchangeBaseNode::InvalidNodeUid())
278     Если (TArray<FString>* ParentChildrenCache = ChildrenCache.Find(ParentNodeUid))
280       Вызывает InternalReorderChildren(*ParentChildrenCache)
284 Возвращает true
```

<a id="sym-1446999"></a>

## UInterchangeBaseNodeContainer::GetNodeChildrenCount

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 287 · function

```
int32 UInterchangeBaseNodeContainer::GetNodeChildrenCount(const FString & NodeUniqueID) const
```

AST · строки 287–296

```
289 Если (TArray<FString>* CacheChildrenPtr = GetCachedNodeChildrenUids(NodeUniqueID))
291   Возвращает CacheChildrenPtr->Num()
294 Объявляет — TArray<FString> ChildrenUids = GetNodeChildrenUids(NodeUniqueID);
295 Возвращает ChildrenUids.Num()
```

<a id="sym-1447000"></a>

## UInterchangeBaseNodeContainer::GetNodeChildrenUids

Source/Runtime/Interchange/Core/Private/Nodes/InterchangeBaseNodeContainer.cpp, строка 298 · function

```
TArray<FString> UInterchangeBaseNodeContainer::GetNodeChildrenUids(const FString & NodeUniqueID) const
```

AST с фрагментами · строки 298–307

```
300 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UInterchangeBaseNodeContainer::GetNodeChildrenUids)
301 Если (TArray<FString>* CacheChildrenPtr = GetCachedNodeChildrenUids(NodeUniqueID))
303   Возвращает *CacheChildrenPtr
306 Возвращает {}
```

