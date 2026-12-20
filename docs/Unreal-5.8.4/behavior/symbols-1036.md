# Записи 1035001–1036000

[По модулям](README.md) · [Предыдущий том](symbols-1035.md) · [Следующий том](symbols-1037.md)

<a id="sym-1035001"></a>

## UEditorTRSGizmo::ModifyScaleDeltaForScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 727 · prototype

```
void UEditorTRSGizmo::ModifyScaleDeltaForScaleType(const EGizmoTransformScaleType InScaleType,const FVector & InPreviousDelta,FVector & InOutScaleDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033053)

Комментарий исходника

```
Optionally modify the provided scale delta according to current settings, ie. percentage vs. offset.
```

<a id="sym-1035002"></a>

## UEditorTRSGizmo::NudgeSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 731 · prototype

```
void UEditorTRSGizmo::NudgeSelection(const FKey & InCurrentNudgeKey)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033054)

<a id="sym-1035003"></a>

## UEditorTRSGizmo::GetTranslationNudge

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 733 · prototype

```
UE::Editor::InteractiveToolsFramework::TNudgeDelta<FVector> UEditorTRSGizmo::GetTranslationNudge() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033055)

<a id="sym-1035004"></a>

## UEditorTRSGizmo::GetRotationNudge

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 734 · prototype

```
UE::Editor::InteractiveToolsFramework::TNudgeDelta<FQuat> UEditorTRSGizmo::GetRotationNudge() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033056)

<a id="sym-1035005"></a>

## UEditorTRSGizmo::GetScaleNudge

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 735 · prototype

```
UE::Editor::InteractiveToolsFramework::TNudgeDelta<FVector> UEditorTRSGizmo::GetScaleNudge() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033057)

<a id="sym-1035006"></a>

## UEditorTRSGizmo::GetNudgeDirection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 736 · prototype

```
ENudgeDirection UEditorTRSGizmo::GetNudgeDirection(const FKey & InCurrentNudgeKey) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033058)

<a id="sym-1035007"></a>

## UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::FPartSet

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 898 · function

```
UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::FPartSet(const std::initializer_list<ETransformGizmoPartIdentifier> InParts)
```

AST · строки 898–900

```
899 Инициализирует — : Parts(InParts)
900 Пустое тело функции.
```

<a id="sym-1035008"></a>

## UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::FPartSet

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 902 · function

```
UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::FPartSet(const FPartRange & InRange)
```

AST · строки 902–904

```
903 Инициализирует — : PartRange(InRange)
904 Пустое тело функции.
```

<a id="sym-1035009"></a>

## UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::ForEachPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 914 · prototype

```
void UEditorTRSGizmo::FGizmoElementInteraction::FPartSet::ForEachPart(const TFunctionRef<void (const ETransformGizmoPartIdentifier)> & InFunc)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033083)

<a id="sym-1035010"></a>

## UEditorTRSGizmo::FGizmoDebugData::GetHitPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 985 · function

```
FVector UEditorTRSGizmo::FGizmoDebugData::GetHitPosition() const
```

Возвращает результат LastDeviceRay.WorldRay.PointAt с аргументами LastRayHit.HitDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает LastDeviceRay.WorldRay.PointAt(LastRayHit.HitDepth)
```

<a id="sym-1035011"></a>

## UEditorTRSGizmo::FGizmoNudgeData::GetCurrentKey

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 1000 · function

```
FKey UEditorTRSGizmo::FGizmoNudgeData::GetCurrentKey() const
```

AST · строки 1000–1008

```
1002 Если (PressedKeys.IsEmpty())
1004   Возвращает EKeys::AnyKey
1007 Возвращает PressedKeys.Top()
```

<a id="sym-1035012"></a>

## UEditorTRSGizmo::FGizmoNudgeData::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 1010 · function

```
void UEditorTRSGizmo::FGizmoNudgeData::Reset()
```

AST · строки 1010–1014

```
1012 Вызывает PressedKeys.Empty()
1013 Записывает в TimeSinceLastNudge значение 0.0f
```

<a id="sym-1035013"></a>

## UEditorTransformGizmo::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 27 · prototype

```
UE_API void UEditorTransformGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033089)

Комментарий исходника

```
UTransformGizmo override
```

<a id="sym-1035014"></a>

## UEditorTransformGizmo::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 28 · prototype

```
UE_API void UEditorTransformGizmo::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033090)

<a id="sym-1035015"></a>

## UEditorTransformGizmo::ApplyTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 33 · prototype

```
UE_API void UEditorTransformGizmo::ApplyTranslateDelta(const FVector & InTranslateDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033091)

Комментарий исходника

```
Apply translate delta to transform proxy
```

<a id="sym-1035016"></a>

## UEditorTransformGizmo::ApplyRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 36 · prototype

```
UE_API void UEditorTransformGizmo::ApplyRotateDelta(const FQuat & InRotateDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033092)

Комментарий исходника

```
Apply rotate delta to transform proxy
```

<a id="sym-1035017"></a>

## UEditorTransformGizmo::ApplyScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 39 · prototype

```
UE_API void UEditorTransformGizmo::ApplyScaleDelta(const FVector & InScaleDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033093)

Комментарий исходника

```
Apply scale delta to transform proxy
```

<a id="sym-1035018"></a>

## UEditorTransformGizmo::SetActiveTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 42 · prototype

```
UE_API void UEditorTransformGizmo::SetActiveTarget(UTransformProxy * Target,IToolContextTransactionProvider * TransactionProvider=nullptr,IGizmoStateTarget * InStateTarget=nullptr)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033094)

Комментарий исходника

```
UTransformGizmo override
```

<a id="sym-1035019"></a>

## UEditorTransformGizmo::OnGizmoTransformBegin

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 51 · prototype

```
UE_API void UEditorTransformGizmo::OnGizmoTransformBegin(UTransformProxy * TransformProxy) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033095)

Комментарий исходника

```
Functions to listen to gizmo transform begin/end.
They are currently used to set data on the legacy widget as some viewport clients rely on current axis to be set.
```

<a id="sym-1035020"></a>

## UEditorTransformGizmo::OnGizmoTransformEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmo.h, строка 52 · prototype

```
UE_API void UEditorTransformGizmo::OnGizmoTransformEnd(UTransformProxy * TransformProxy) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033096)

<a id="sym-1035021"></a>

## UEditorTransformGizmoBuilder::BuildGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoBuilder.h, строка 29 · prototype

```
UE_API UInteractiveGizmo * UEditorTransformGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033097)

Комментарий исходника

```
UEditorInteractiveGizmoSelectionBuilder interface
```

<a id="sym-1035022"></a>

## UEditorTransformGizmoBuilder::UpdateGizmoForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoBuilder.h, строка 30 · prototype

```
UE_API void UEditorTransformGizmoBuilder::UpdateGizmoForSelection(UInteractiveGizmo * Gizmo,const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033098)

<a id="sym-1035023"></a>

## UEditorTransformGizmoBuilder::GetTransformGizmoContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoBuilder.h, строка 36 · prototype

```
UE_API const UEditorTransformGizmoContextObject * UEditorTransformGizmoBuilder::GetTransformGizmoContext(const FToolBuilderState & InSceneState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033099)

<a id="sym-1035024"></a>

## FEditorTransformGizmoDataBinder::~FEditorTransformGizmoDataBinder

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 26 · prototype

```
UE_API FEditorTransformGizmoDataBinder::~FEditorTransformGizmoDataBinder()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033100)

<a id="sym-1035025"></a>

## FEditorTransformGizmoDataBinder::BindToGizmoContextObject

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 33 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::BindToGizmoContextObject(UEditorTransformGizmoContextObject * InContextObject)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033101)

Комментарий исходника

```
Makes it so that the gizmo binder attaches to any gizmos created by the context object
in the future. The binding is automatically removed if FEditorTransformGizmoDataBinder is
destroyed.
```

<a id="sym-1035026"></a>

## FEditorTransformGizmoDataBinder::BindToUninitializedGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 36 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::BindToUninitializedGizmo(UTransformGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033102)

Комментарий исходника

```
Used for binding to context object, called from the OnGizmoCreated delegate.
```

<a id="sym-1035027"></a>

## FEditorTransformGizmoDataBinder::BindToInitializedGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 39 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::BindToInitializedGizmo(UTransformGizmo * InGizmo,UTransformProxy * InProxy)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033103)

Комментарий исходника

```
Binds to a specific gizmo for tracking. Requires ActiveTarget to be set.
```

<a id="sym-1035028"></a>

## FEditorTransformGizmoDataBinder::UnbindFromGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 42 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::UnbindFromGizmo(UTransformGizmo * InGizmo,UTransformProxy * InProxy)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033104)

Комментарий исходника

```
Unbinds from a given gizmo. Done automatically for gizmos when their ActiveTarget is cleared.
```

<a id="sym-1035029"></a>

## FEditorTransformGizmoDataBinder::GetViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 54 · prototype

```
UE_API FEditorViewportClient * FEditorTransformGizmoDataBinder::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033105)

<a id="sym-1035030"></a>

## FEditorTransformGizmoDataBinder::OnProxyBeginTransformEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 56 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::OnProxyBeginTransformEdit(UTransformProxy * InTransformProxy)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033106)

<a id="sym-1035031"></a>

## FEditorTransformGizmoDataBinder::OnProxyTransformChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 57 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::OnProxyTransformChanged(UTransformProxy * InTransformProxy,FTransform InTransform)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033107)

<a id="sym-1035032"></a>

## FEditorTransformGizmoDataBinder::OnProxyEndTransformEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 58 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::OnProxyEndTransformEdit(UTransformProxy * InTransformProxy)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033108)

<a id="sym-1035033"></a>

## FEditorTransformGizmoDataBinder::OnProxyBeginPivotEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 60 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::OnProxyBeginPivotEdit(UTransformProxy * InTransformProxy)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033109)

<a id="sym-1035034"></a>

## FEditorTransformGizmoDataBinder::OnProxyPivotChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 61 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::OnProxyPivotChanged(UTransformProxy * InTransformProxy,FTransform InTransform)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033110)

<a id="sym-1035035"></a>

## FEditorTransformGizmoDataBinder::OnProxyEndPivotEdit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoDataBinder.h, строка 62 · prototype

```
UE_API void FEditorTransformGizmoDataBinder::OnProxyEndPivotEdit(UTransformProxy * InTransformProxy)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033111)

<a id="sym-1035036"></a>

## FEditorTransformGizmoUtil::GetGizmoMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 28 · prototype

```
EGizmoTransformMode FEditorTransformGizmoUtil::GetGizmoMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033112)

Комментарий исходника

```
Convert UE::Widget::EWidgetMode to ETransformGizmoMode
```

<a id="sym-1035037"></a>

## FEditorTransformGizmoUtil::GetWidgetMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 31 · prototype

```
UE::Widget::EWidgetMode FEditorTransformGizmoUtil::GetWidgetMode(EGizmoTransformMode InGizmoMode)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033113)

Комментарий исходника

```
Convert EEditorGizmoMode to UE::Widget::EWidgetMode
```

<a id="sym-1035038"></a>

## UEditorTransformGizmoSource::GetGizmoMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 47 · prototype

```
UE_API EGizmoTransformMode UEditorTransformGizmoSource::GetGizmoMode() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033114)

Комментарий исходника

```
@return The current display mode for the Editor transform gizmo
```

<a id="sym-1035039"></a>

## UEditorTransformGizmoSource::GetGizmoAxisToDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 52 · prototype

```
UE_API EAxisList::Type UEditorTransformGizmoSource::GetGizmoAxisToDraw(EGizmoTransformMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033115)

Комментарий исходника

```
@return The current axes to draw for the specified mode
```

<a id="sym-1035040"></a>

## UEditorTransformGizmoSource::GetGizmoCoordSystemSpace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 57 · prototype

```
UE_API EToolContextCoordinateSystem UEditorTransformGizmoSource::GetGizmoCoordSystemSpace() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033116)

Комментарий исходника

```
@return The coordinate system space (world or local) to display the widget in
```

<a id="sym-1035041"></a>

## UEditorTransformGizmoSource::GetGizmoScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 62 · prototype

```
UE_API float UEditorTransformGizmoSource::GetGizmoScale() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033117)

Комментарий исходника

```
Returns a scale factor for the gizmo
```

<a id="sym-1035042"></a>

## UEditorTransformGizmoSource::GetVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 67 · prototype

```
UE_API bool UEditorTransformGizmoSource::GetVisible(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033118)

Комментарий исходника

```
Whether the gizmo is visible
```

<a id="sym-1035043"></a>

## UEditorTransformGizmoSource::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 73 · prototype

```
UE_API bool UEditorTransformGizmoSource::CanInteract(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033119)

Комментарий исходника

```
Returns whether the gizmo can interact.
Note that this can be true even if the gizmo is hidden to support indirect manipulation in game mode.
```

<a id="sym-1035044"></a>

## UEditorTransformGizmoSource::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 78 · prototype

```
UE_API EGizmoTransformScaleType UEditorTransformGizmoSource::GetScaleType() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033120)

Комментарий исходника

```
Get current scale type
```

<a id="sym-1035045"></a>

## UEditorTransformGizmoSource::GetRotationContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 81 · prototype

```
UE_API const FRotationContext & UEditorTransformGizmoSource::GetRotationContext() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033121)

Комментарий исходника

```
Get rotation context
```

<a id="sym-1035046"></a>

## UEditorTransformGizmoSource::CreateNew

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 83 · prototype

```
UE_API UEditorTransformGizmoSource * UEditorTransformGizmoSource::CreateNew(UObject * Outer=(UObject *)GetTransientPackage (),const UEditorTransformGizmoContextObject * InContext=nullptr)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033122)

<a id="sym-1035047"></a>

## UEditorTransformGizmoSource::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 89 · prototype

```
UE_API const FEditorModeTools & UEditorTransformGizmoSource::GetModeTools() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033123)

<a id="sym-1035048"></a>

## UEditorTransformGizmoSource::GetViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoSource.h, строка 91 · prototype

```
UE_API const FEditorViewportClient * UEditorTransformGizmoSource::GetViewportClient(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033124)

<a id="sym-1035049"></a>

## UE::EditorTransformGizmoUtil::RegisterTransformGizmoContextObject

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 37 · prototype

```
bool UE::EditorTransformGizmoUtil::RegisterTransformGizmoContextObject(FEditorModeTools * InModeTools)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033125)

Комментарий исходника

```
If one does not already exist, create a new instance of UEditorTransformGizmoContextObject and add it to the
ToolsContext's ContextObjectStore
@return true if the ContextObjectStore now has a UEditorTransformGizmoContextObject (whether it already existed, or was created)
```

<a id="sym-1035050"></a>

## UE::EditorTransformGizmoUtil::UnregisterTransformGizmoContextObject

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 43 · prototype

```
bool UE::EditorTransformGizmoUtil::UnregisterTransformGizmoContextObject(FEditorModeTools * InModeTools)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033126)

Комментарий исходника

```
Remove any existing UEditorTransformGizmoContextObject from the ToolsContext's ContextObjectStore
@return true if the ContextObjectStore no longer has a UEditorTransformGizmoContextObject (whether it was removed, or did not exist)
```

<a id="sym-1035051"></a>

## UE::EditorTransformGizmoUtil::CreateTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 48 · prototype

```
UTransformGizmo * UE::EditorTransformGizmoUtil::CreateTransformGizmo(UInteractiveToolManager * InToolManager,const FString & InInstanceIdentifier=FString (),void * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033127)

Комментарий исходника

```
Spawn an editor like Transform Gizmo. ToolManager's ToolsContext must have a UEditorTransformGizmoContextObject registered
```

<a id="sym-1035052"></a>

## UE::EditorTransformGizmoUtil::GetDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 54 · prototype

```
UTransformGizmo * UE::EditorTransformGizmoUtil::GetDefaultTransformGizmo(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033128)

Комментарий исходника

```
Spawn an editor like Transform Gizmo. ToolManager's ToolsContext must have a UEditorTransformGizmoContextObject registered
```

<a id="sym-1035053"></a>

## UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 59 · prototype

```
UTransformGizmo * UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033129)

Комментарий исходника

```
Returns the existing default Transform Gizmo if any.
```

<a id="sym-1035054"></a>

## UE::EditorTransformGizmoUtil::RemoveDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 64 · prototype

```
void UE::EditorTransformGizmoUtil::RemoveDefaultTransformGizmo(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033130)

Комментарий исходника

```
Removes the existing default Transform Gizmo if any.
```

<a id="sym-1035055"></a>

## UEditorTransformGizmoContextObject::RegisterGizmosWithManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 81 · prototype

```
void UEditorTransformGizmoContextObject::RegisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033131)

<a id="sym-1035056"></a>

## UEditorTransformGizmoContextObject::UnregisterGizmosWithManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 82 · prototype

```
void UEditorTransformGizmoContextObject::UnregisterGizmosWithManager(UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033132)

<a id="sym-1035057"></a>

## UEditorTransformGizmoContextObject::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 84 · prototype

```
void UEditorTransformGizmoContextObject::Initialize(FEditorModeTools * InModeTools)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033133)

<a id="sym-1035058"></a>

## UEditorTransformGizmoContextObject::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 85 · prototype

```
void UEditorTransformGizmoContextObject::Shutdown()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033134)

<a id="sym-1035059"></a>

## UEditorTransformGizmoContextObject::SetGizmosEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 87 · prototype

```
void UEditorTransformGizmoContextObject::SetGizmosEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033141)

<a id="sym-1035060"></a>

## UEditorTransformGizmoContextObject::CreateTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 89 · prototype

```
UTransformGizmo * UEditorTransformGizmoContextObject::CreateTransformGizmo(UEditorInteractiveGizmoManager * InGizmoManager,const FString & InInstanceIdentifier,void * InOwner) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033135)

<a id="sym-1035061"></a>

## UEditorTransformGizmoContextObject::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 92 · prototype

```
FEditorModeTools * UEditorTransformGizmoContextObject::GetModeTools() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033136)

<a id="sym-1035062"></a>

## UEditorTransformGizmoContextObject::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 94 · prototype

```
UEditorTransformGizmoContextObject::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGizmoCreated,UTransformGizmo *)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGizmoCreated,UTransformGizmo *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1035063"></a>

## UEditorTransformGizmoContextObject::OnGizmoCreatedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 95 · prototype

```
FOnGizmoCreated & UEditorTransformGizmoContextObject::OnGizmoCreatedDelegate()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033137)

<a id="sym-1035064"></a>

## UEditorTransformGizmoContextObject::UpdateGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 106 · prototype

```
void UEditorTransformGizmoContextObject::UpdateGizmo(const TArray<FEditorViewportClient * > & InViewportClients) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033138)

<a id="sym-1035065"></a>

## UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 108 · prototype

```
void UEditorTransformGizmoContextObject::InitializeGizmoManagerBinding()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033142)

<a id="sym-1035066"></a>

## UEditorTransformGizmoContextObject::InitializeViewportsBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 109 · prototype

```
void UEditorTransformGizmoContextObject::InitializeViewportsBinding()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033145)

<a id="sym-1035067"></a>

## UEditorTransformGizmoContextObject::RemoveGizmoManagerBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 111 · prototype

```
void UEditorTransformGizmoContextObject::RemoveGizmoManagerBinding()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033150)

<a id="sym-1035068"></a>

## UEditorTransformGizmoContextObject::RemoveViewportsBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformGizmoUtil.h, строка 112 · prototype

```
void UEditorTransformGizmoContextObject::RemoveViewportsBinding()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033151)

<a id="sym-1035069"></a>

## UEditorTransformProxy::UEditorTransformProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 40 · prototype

```
UE_API UEditorTransformProxy::UEditorTransformProxy()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033152)

<a id="sym-1035070"></a>

## UEditorTransformProxy::GetTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 45 · prototype

```
UE_API FTransform UEditorTransformProxy::GetTransform() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033153)

Комментарий исходника

```
@return the stored transform for currently selected objects.
```

<a id="sym-1035071"></a>

## UEditorTransformProxy::SetTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 50 · function

```
void UEditorTransformProxy::SetTransform(const FTransform & Transform)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает check(false)
```

<a id="sym-1035072"></a>

## UEditorTransformProxy::BeginTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 55 · prototype

```
UE_API void UEditorTransformProxy::BeginTransformEditSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033154)

<a id="sym-1035073"></a>

## UEditorTransformProxy::InputTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 58 · prototype

```
UE_API void UEditorTransformProxy::InputTranslateDelta(const FVector & InDeltaTranslate,EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033155)

Комментарий исходника

```
Input translate delta to be applied in world space of the current transform.
```

<a id="sym-1035074"></a>

## UEditorTransformProxy::InputRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 61 · prototype

```
UE_API void UEditorTransformProxy::InputRotateDelta(const FRotator & InDeltaRotate,EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033157)

Комментарий исходника

```
Input rotation delta to be applied in local space of the current transform.
```

<a id="sym-1035075"></a>

## UEditorTransformProxy::InputScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 64 · prototype

```
UE_API void UEditorTransformProxy::InputScaleDelta(const FVector & InDeltaScale,EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033156)

Комментарий исходника

```
Input scale delta to be applied in local space of the current transform.
```

<a id="sym-1035076"></a>

## UEditorTransformProxy::SetCurrentAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 67 · prototype

```
UE_API void UEditorTransformProxy::SetCurrentAxis(const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033163)

Комментарий исходника

```
Set legacy widget axis temporarily because FEditorViewportClient overrides may expect it
```

<a id="sym-1035077"></a>

## UEditorTransformProxy::SetUseLegacyWidgetScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 70 · prototype

```
UE_API void UEditorTransformProxy::SetUseLegacyWidgetScale(const bool bInUseLegacyWidgetScale)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033164)

Комментарий исходника

```
Set whether to use FEditorModeTools::GetWidgetScale as the Transform scale.
```

<a id="sym-1035078"></a>

## UEditorTransformProxy::CreateNew

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 72 · prototype

```
UE_API UEditorTransformProxy * UEditorTransformProxy::CreateNew(const UEditorTransformGizmoContextObject * InContext=nullptr,IAssetEditorContextInterface * InAssetEditorContext=nullptr)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033158)

<a id="sym-1035079"></a>

## UEditorTransformProxy::CreateNew

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 75 · prototype

```
UE_API UEditorTransformProxy * UEditorTransformProxy::CreateNew(const UEditorTransformGizmoContextObject * InContext)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033159)

<a id="sym-1035080"></a>

## UEditorTransformProxy::UpdateSharedTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 80 · prototype

```
UE_API void UEditorTransformProxy::UpdateSharedTransform()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033160)

Комментарий исходника

```
Recalculate main SharedTransform based on the current selection set.
```

<a id="sym-1035081"></a>

## UEditorTransformProxy::GetElementsToManipulate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 82 · prototype

```
UE_API FTypedElementListConstRef UEditorTransformProxy::GetElementsToManipulate() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033161)

<a id="sym-1035082"></a>

## UEditorTransformProxy::GetViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTransformProxy.h, строка 84 · prototype

```
UE_API FEditorViewportClient * UEditorTransformProxy::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033162)

<a id="sym-1035083"></a>

## UGizmoElementGimbal::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementGimbal.h, строка 24 · prototype

```
UE_API void UGizmoElementGimbal::Render(IToolsContextRenderAPI * InRenderAPI,const FRenderTraversalState & InRenderState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033189)

Комментарий исходника

```
~ Begin UGizmoElementBase Interface.
```

<a id="sym-1035084"></a>

## UGizmoElementGimbal::LineTrace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementGimbal.h, строка 25 · prototype

```
UE_API FInputRayHit UGizmoElementGimbal::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033190)

<a id="sym-1035085"></a>

## UGizmoElementGimbal::Add

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementGimbal.h, строка 29 · prototype

```
UE_API void UGizmoElementGimbal::Add(UGizmoElementBase * InElement)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033191)

Комментарий исходника

```
Add object to group.
```

<a id="sym-1035086"></a>

## UGizmoElementGimbal::GetAxisElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementGimbal.h, строка 32 · function

```
ElementType * UGizmoElementGimbal::GetAxisElement(const EAxis::Type InAxis) const
```

AST · строки 32–42

```
35 Объявляет — const int32 AxisIndex = static_cast<int32>(InAxis) - 1;
36 Если (ensure(Elements.IsValidIndex(AxisIndex)))
38   Возвращает Cast<ElementType>(Elements[AxisIndex])
41 Возвращает nullptr
```

<a id="sym-1035087"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EGizmoElementRotateShowFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1035088"></a>

## FGizmoElementRotateAxisStyle::FGizmoElementRotateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 34 · prototype

```
UE_API FGizmoElementRotateAxisStyle::FGizmoElementRotateAxisStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033192)

<a id="sym-1035089"></a>

## operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 117 · function

```
bool operator ==(const FGizmoElementRotateAxisStyle & InLeft,const FGizmoElementRotateAxisStyle & InRight)
```

AST · строки 117–140

```
119 Возвращает static_cast<const FGizmoStyleBase&>(InLeft) == static_cast<const FGizmoStyleBase&>(InRight) && InLeft.ShowFlags == InRight.ShowFlags && InLeft.Radius == InRight.Radius && InLeft.RadiusMultiplier == InRight.RadiusMultiplier && InLeft.LineThickness == InRight.LineThickness && InLeft.OriginRadius == InRight.OriginRadius && InLeft.OriginLineThickness == InRight.OriginLineThickness && InLeft.OriginToCursorLineThickness == InRight.OriginToCursorLineThickness && InLeft.OriginToCursorLineDashSpacing == InRight.OriginToCursorLineDashSpacing && InLeft.OriginToCursorLineDashGapSpacing == InRight.OriginToCursorLineDashGapSpacing && InLeft.OriginToCursorLineColor == InRight.OriginToCursorLineColor && InLeft.DeltaFillOpacity == InRight.DeltaFillOpacity && InLeft.DeltaStrokeThickness == InRight.DeltaStrokeThickness && InLeft.DeltaStrokeOpacity == InRight.DeltaStrokeOpacity && InLeft.DeltaFillHSVModifier == InRight.DeltaFillHSVModifier && InLeft.DeltaTextBackgroundColor == InRight.DeltaTextBackgroundColor && InLeft.CursorColor == InRight.CursorColor && InLeft.NumSegments == InRight.NumSegments && InLeft.NumInnerSlices == InRight.NumInnerSlices && InLeft.DeltaMaterial == InRight.DeltaMaterial && InLeft.VertexColorMaterial == InRight.VertexColorMaterial
```

<a id="sym-1035090"></a>

## operator !=

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 143 · function

```
bool operator !=(const FGizmoElementRotateAxisStyle & InLeft,const FGizmoElementRotateAxisStyle & InRight)
```

AST · строки 143–146

```
145 Возвращает !(InLeft == InRight)
```

<a id="sym-1035091"></a>

## FGizmoElementRotateArcballStyle::FGizmoElementRotateArcballStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 155 · prototype

```
UE_API FGizmoElementRotateArcballStyle::FGizmoElementRotateArcballStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033193)

<a id="sym-1035092"></a>

## FGizmoElementRotateInteraction::GetDefaultRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 200 · function

```
EAxisRotateMode::Type FGizmoElementRotateInteraction::GetDefaultRotateMode()
```

AST · строки 200–200

```
200 Возвращает EAxisRotateMode::ScreenArc
```

<a id="sym-1035093"></a>

## FGizmoElementRotateInteraction::GetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementRotate.h, строка 223 · prototype

```
UE_API EAxisRotateMode::Type FGizmoElementRotateInteraction::GetRotateMode() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033194)

Комментарий исходника

```
Returns the overridden RotateMode if set, otherwise use the Editor Setting.
```

<a id="sym-1035094"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EGizmoElementScaleShowFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1035095"></a>

## FGizmoElementScaleAxisStyle::FGizmoElementScaleAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 34 · prototype

```
UE_API FGizmoElementScaleAxisStyle::FGizmoElementScaleAxisStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033279)

<a id="sym-1035096"></a>

## FGizmoElementScaleAxisStyle::GetDeltaTextPrefixForScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 113 · prototype

```
UE_API const FText & FGizmoElementScaleAxisStyle::GetDeltaTextPrefixForScaleType(const EGizmoTransformScaleType InScaleType) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033280)

Комментарий исходника

```
Gets the overridden prefix, or the default if not overriden.
```

<a id="sym-1035097"></a>

## FGizmoElementScaleAxisStyle::GetDeltaTextSuffixForScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 116 · prototype

```
UE_API const FText & FGizmoElementScaleAxisStyle::GetDeltaTextSuffixForScaleType(const EGizmoTransformScaleType InScaleType) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033281)

Комментарий исходника

```
Gets the overridden suffix, or the default if not overriden.
```

<a id="sym-1035098"></a>

## operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 119 · function

```
bool operator ==(const FGizmoElementScaleAxisStyle & InLeft,const FGizmoElementScaleAxisStyle & InRight)
```

AST · строки 119–141

```
121 Возвращает static_cast<const FGizmoStyleBase&>(InLeft) == static_cast<const FGizmoStyleBase&>(InRight) && InLeft.AxisLength == InRight.AxisLength && InLeft.AxisLengthMultiplier == InRight.AxisLengthMultiplier && InLeft.AxisOffsetFromCenter == InRight.AxisOffsetFromCenter && InLeft.LineThickness == InRight.LineThickness && InLeft.HeadSize == InRight.HeadSize && InLeft.UniformSize == InRight.UniformSize && InLeft.ShowFlags == InRight.ShowFlags && InLeft.DeltaLineThickness == InRight.DeltaLineThickness && InLeft.DeltaLineDashSpacing == InRight.DeltaLineDashSpacing && InLeft.DeltaLineDashGapSpacing == InRight.DeltaLineDashGapSpacing && InLeft.UniformColors == InRight.UniformColors && InLeft.DeltaTextBackgroundColor == InRight.DeltaTextBackgroundColor && InLeft.VertexColorMaterial == InRight.VertexColorMaterial && InLeft.NumSegments == InRight.NumSegments && InLeft.HandleSizeMultiplier == InRight.HandleSizeMultiplier && InLeft.DeltaOffsetTextPrefix.Get(FText::GetEmpty()).EqualTo(InRight.DeltaOffsetTextPrefix.Get(FText::GetEmpty())) && InLeft.DeltaPercentageTextPrefix.Get(FText::GetEmpty()).EqualTo(InRight.DeltaPercentageTextPrefix.Get(FText::GetEmpty())) && InLeft.DeltaOffsetTextSuffix.Get(FText::GetEmpty()).EqualTo(InRight.DeltaOffsetTextSuffix.Get(FText::GetEmpty())) && InLeft.DeltaPercentageTextSuffix.Get(FText::GetEmpty()).EqualTo(InRight.DeltaPercentageTextSuffix.Get(FText::GetEmpty()))
```

<a id="sym-1035099"></a>

## operator !=

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 144 · function

```
bool operator !=(const FGizmoElementScaleAxisStyle & Lhs,const FGizmoElementScaleAxisStyle & RHS)
```

AST · строки 144–147

```
146 Возвращает !(Lhs == RHS)
```

<a id="sym-1035100"></a>

## FGizmoElementScalePlanarStyle::FGizmoElementScalePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 156 · prototype

```
UE_API FGizmoElementScalePlanarStyle::FGizmoElementScalePlanarStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033282)

<a id="sym-1035101"></a>

## FGizmoElementScaleUniformStyle::FGizmoElementScaleUniformStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 185 · prototype

```
UE_API FGizmoElementScaleUniformStyle::FGizmoElementScaleUniformStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033283)

<a id="sym-1035102"></a>

## FGizmoElementScaleInteraction::GetDefaultScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementScale.h, строка 246 · function

```
EGizmoTransformScaleType FGizmoElementScaleInteraction::GetDefaultScaleType()
```

AST · строки 246–246

```
246 Возвращает EGizmoTransformScaleType::PercentageBased
```

<a id="sym-1035103"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementTranslate.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(EGizmoElementTranslateShowFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1035104"></a>

## FGizmoElementTranslateAxisStyle::FGizmoElementTranslateAxisStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementTranslate.h, строка 36 · prototype

```
UE_API FGizmoElementTranslateAxisStyle::FGizmoElementTranslateAxisStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033420)

<a id="sym-1035105"></a>

## operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementTranslate.h, строка 87 · function

```
bool operator ==(const FGizmoElementTranslateAxisStyle & InLeft,const FGizmoElementTranslateAxisStyle & InRight)
```

AST · строки 87–102

```
89 Возвращает static_cast<const FGizmoStyleBase&>(InLeft) == static_cast<const FGizmoStyleBase&>(InRight) && InLeft.AxisLength == InRight.AxisLength && InLeft.AxisLengthMultiplier == InRight.AxisLengthMultiplier && InLeft.AxisOffsetFromCenter == InRight.AxisOffsetFromCenter && InLeft.HandleSizeMultiplier == InRight.HandleSizeMultiplier && InLeft.LineThickness == InRight.LineThickness && InLeft.ArrowSizeMultiplier == InRight.ArrowSizeMultiplier && InLeft.ArrowHeight == InRight.ArrowHeight && InLeft.ArrowRadius == InRight.ArrowRadius && InLeft.ShowFlags == InRight.ShowFlags && InLeft.DeltaTextBackgroundColor == InRight.DeltaTextBackgroundColor && InLeft.VertexColorMaterial == InRight.VertexColorMaterial && InLeft.NumSegments == InRight.NumSegments
```

<a id="sym-1035106"></a>

## operator !=

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementTranslate.h, строка 105 · function

```
bool operator !=(const FGizmoElementTranslateAxisStyle & InLeft,const FGizmoElementTranslateAxisStyle & InRight)
```

AST · строки 105–108

```
107 Возвращает !(InLeft == InRight)
```

<a id="sym-1035107"></a>

## FGizmoElementTranslatePlanarStyle::FGizmoElementTranslatePlanarStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementTranslate.h, строка 117 · prototype

```
UE_API FGizmoElementTranslatePlanarStyle::FGizmoElementTranslatePlanarStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033421)

<a id="sym-1035108"></a>

## FGizmoElementTranslateUniformStyle::FGizmoElementTranslateUniformStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoElementTranslate.h, строка 146 · prototype

```
UE_API FGizmoElementTranslateUniformStyle::FGizmoElementTranslateUniformStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033422)

<a id="sym-1035109"></a>

## UE::GizmoRotationUtil::FRotationDecomposition::FRotationDecomposition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 20 · function

```
UE::GizmoRotationUtil::FRotationDecomposition::FRotationDecomposition()
```

AST · строки 20–23

```
22 Записывает в R[0] значение R[1] = R[2] = FQuat::Identity
```

<a id="sym-1035110"></a>

## UE::GizmoRotationUtil::DecomposeRotations

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 30 · prototype

```
UE_API void UE::GizmoRotationUtil::DecomposeRotations(const FTransform & InTransform,const FRotationContext & InRotationContext,FRotationDecomposition & OutDecomposition)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033599)

Комментарий исходника

```
Decomposes InRotationContext.Rotation in respect to the rotation order to output the explicit per axis rotations.
```

<a id="sym-1035111"></a>

## UE::GizmoRotationUtil::GetRotationAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 35 · prototype

```
UE_API FVector UE::GizmoRotationUtil::GetRotationAxis(const FTransform & InTransform,const FRotationContext & InRotationContext,const int32 InAxis)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033600)

Комментарий исходника

```
Returns the explicit rotation axis in respect to InRotationContext.Rotation & InRotationContext.RotationOrder
```

<a id="sym-1035112"></a>

## UE::GizmoRotationUtil::IRelativeTransformInterface::~IRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 45 · prototype

```
UE::GizmoRotationUtil::IRelativeTransformInterface::~IRelativeTransformInterface()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035113"></a>

## UE::GizmoRotationUtil::IRelativeTransformInterface::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 47 · prototype

```
bool UE::GizmoRotationUtil::IRelativeTransformInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FEulerTransform & OutRelativeTransform)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035114"></a>

## UE::GizmoRotationUtil::IRelativeTransformInterface::SetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 48 · prototype

```
bool UE::GizmoRotationUtil::IRelativeTransformInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FEulerTransform & InRelativeTransform)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035115"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::~FRelativeTransformInterfaceRegistry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 57 · prototype

```
UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::~FRelativeTransformInterfaceRegistry()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035116"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::Get

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 60 · prototype

```
FRelativeTransformInterfaceRegistry & UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::Get()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033601)

Комментарий исходника

```
Get the singleton registry object
```

<a id="sym-1035117"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::RegisterRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 64 · function

```
void UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::RegisterRelativeTransformInterface(TUniquePtr<IRelativeTransformInterface> && InInterface)
```

AST · строки 64–69

```
66 Объявляет — UClass* WorldInterfaceClass = TWorldInterface::StaticClass();
67 Вызывает check(!WorldInterfaceToRelativeTransformInterface.Contains(WorldInterfaceClass))
68 Вызывает WorldInterfaceToRelativeTransformInterface.Add(WorldInterfaceClass, MoveTemp(InInterface))
```

<a id="sym-1035118"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::RegisterDefaultInterfaces

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 71 · prototype

```
void UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::RegisterDefaultInterfaces()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033604)

<a id="sym-1035119"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 74 · prototype

```
IRelativeTransformInterface * UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface(const TTypedElement<ITypedElementWorldInterface> & InElement) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033602)

Комментарий исходника

```
Find the registered interface from the given class. Returns a nullptr if noting registered for that class.
```

<a id="sym-1035120"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 75 · prototype

```
IRelativeTransformInterface * UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FindRelativeTransformInterface(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033603)

<a id="sym-1035121"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FRelativeTransformInterfaceRegistry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 78 · prototype

```
UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::FRelativeTransformInterfaceRegistry()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035122"></a>

## UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::LogOnce

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 83 · prototype

```
void UE::GizmoRotationUtil::FRelativeTransformInterfaceRegistry::LogOnce(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033605)

<a id="sym-1035123"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::~FActorRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 91 · prototype

```
UE::GizmoRotationUtil::FActorRelativeTransformInterface::~FActorRelativeTransformInterface()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035124"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 93 · prototype

```
bool UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FEulerTransform & OutRelativeTransform)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033609)

<a id="sym-1035125"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::SetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 94 · prototype

```
bool UE::GizmoRotationUtil::FActorRelativeTransformInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FEulerTransform & InRelativeTransform)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033610)

<a id="sym-1035126"></a>

## UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetSceneComponent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 97 · prototype

```
USceneComponent * UE::GizmoRotationUtil::FActorRelativeTransformInterface::GetSceneComponent(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033611)

<a id="sym-1035127"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::~FComponentRelativeTransformInterface

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 105 · prototype

```
UE::GizmoRotationUtil::FComponentRelativeTransformInterface::~FComponentRelativeTransformInterface()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035128"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 107 · prototype

```
bool UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FEulerTransform & OutRelativeTransform)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033612)

<a id="sym-1035129"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::SetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 108 · prototype

```
bool UE::GizmoRotationUtil::FComponentRelativeTransformInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FEulerTransform & InRelativeTransform)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033613)

<a id="sym-1035130"></a>

## UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetSceneComponent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 111 · prototype

```
USceneComponent * UE::GizmoRotationUtil::FComponentRelativeTransformInterface::GetSceneComponent(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033614)

<a id="sym-1035131"></a>

## UE::GizmoRotationUtil::GetRelativeTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/GizmoRotationUtil.h, строка 117 · prototype

```
UE_API bool UE::GizmoRotationUtil::GetRelativeTransform(const TTypedElement<ITypedElementWorldInterface> & InElement,FTransform & OutTransform,FRotationContext & InOutRotationContext)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033606)

Комментарий исходника

```
Returns the relative transform of an object by storing its explicit relative rotation in the provided FRotationContext
```

<a id="sym-1035132"></a>

## ENUM_RANGE_BY_COUNT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 107 · prototype

```
ENUM_RANGE_BY_COUNT(ETransformGizmoPartIdentifier,ETransformGizmoPartIdentifier::Max)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1035133"></a>

## ENUM_CLASS_FLAGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 127 · prototype

```
ENUM_CLASS_FLAGS(ETransformGizmoShowFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1035134"></a>

## FTransformGizmoStyle::FTransformGizmoStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 137 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FTransformGizmoStyle::FTransformGizmoStyle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033627)

<a id="sym-1035135"></a>

## FTransformGizmoStyle::FTransformGizmoStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 138 · prototype

```
FTransformGizmoStyle::FTransformGizmoStyle(const FTransformGizmoStyle &)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035136"></a>

## FTransformGizmoStyle::operator =

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 139 · prototype

```
FTransformGizmoStyle & FTransformGizmoStyle::operator =(const FTransformGizmoStyle &)
```

Явное объявление · строки 139–139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1035137"></a>

## FTransformGizmoStyle::MakeValid

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 143 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FTransformGizmoStyle::MakeValid()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033628)

Комментарий исходника

```
Clamps and otherwise corrects values within the style.
```

<a id="sym-1035138"></a>

## FTransformGizmoStyle::GetModifiedAxisSizeMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 261 · prototype

```
UE_API float FTransformGizmoStyle::GetModifiedAxisSizeMultiplier(const TOptional<TUniqueFunction<float (const float)>> & InModifierOverride={ }) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033629)

Комментарий исходника

```
Gets the AxisSizeMultiplier, modified by project/editor level settings, etc., or the given Modifier if specified.
```

<a id="sym-1035139"></a>

## FTransformGizmoInteraction::IsCoordinateSystemEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 288 · prototype

```
UE_API bool FTransformGizmoInteraction::IsCoordinateSystemEnabled(const ECoordSystem InCoordinateSystem) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033630)

Комментарий исходника

```
Returns true if the given coordinate system is enabled for this gizmo.
```

<a id="sym-1035140"></a>

## FTransformGizmoInteraction::SetCoordinateSystemEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 291 · prototype

```
UE_API void FTransformGizmoInteraction::SetCoordinateSystemEnabled(const ECoordSystem InCoordinateSystem,const bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033631)

Комментарий исходника

```
Sets whether the given coordinate system is enabled for this gizmo.
```

<a id="sym-1035141"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 380 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGizmoInteraction,const FGizmoInteractionDescription &)
```

Явное объявление · строки 380–380

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGizmoInteraction,const FGizmoInteractionDescription &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1035142"></a>

## UTransformGizmo::SetDisallowNegativeScaling

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 468 · prototype

```
UE_API void UTransformGizmo::SetDisallowNegativeScaling(bool bDisallow)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033632)

Комментарий исходника

```
By default, the nonuniform scale components can scale negatively. However, they can be made to clamp
to zero instead by passing true here. This is useful for using the gizmo to flatten geometry.

TODO: Should this affect uniform scaling too?
```

<a id="sym-1035143"></a>

## UTransformGizmo::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 471 · prototype

```
UE_API void UTransformGizmo::Setup()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033633)

Комментарий исходника

```
UInteractiveGizmo overrides
```

<a id="sym-1035144"></a>

## UTransformGizmo::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 472 · prototype

```
UE_API void UTransformGizmo::Shutdown()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033652)

<a id="sym-1035145"></a>

## UTransformGizmo::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 473 · prototype

```
UE_API void UTransformGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033656)

<a id="sym-1035146"></a>

## UTransformGizmo::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 474 · prototype

```
UE_API void UTransformGizmo::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033687)

<a id="sym-1035147"></a>

## UTransformGizmo::CanRender

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 477 · prototype

```
UE_API bool UTransformGizmo::CanRender(IToolsContextRenderAPI * InRenderAPI) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033655)

Комментарий исходника

```
Returns true if the gizmo should be rendered.
```

<a id="sym-1035148"></a>

## UTransformGizmo::BeginHoverSequenceHitTest

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 480 · prototype

```
UE_API FInputRayHit UTransformGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033658)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-1035149"></a>

## UTransformGizmo::OnBeginHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 481 · prototype

```
UE_API void UTransformGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033659)

<a id="sym-1035150"></a>

## UTransformGizmo::OnUpdateHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 482 · prototype

```
UE_API bool UTransformGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033660)

<a id="sym-1035151"></a>

## UTransformGizmo::OnEndHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 483 · prototype

```
UE_API void UTransformGizmo::OnEndHover()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033661)

<a id="sym-1035152"></a>

## UTransformGizmo::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 486 · prototype

```
UE_API FInputRayHit UTransformGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033670)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-1035153"></a>

## UTransformGizmo::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 487 · prototype

```
UE_API void UTransformGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033733)

<a id="sym-1035154"></a>

## UTransformGizmo::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 488 · prototype

```
UE_API void UTransformGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033734)

<a id="sym-1035155"></a>

## UTransformGizmo::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 489 · prototype

```
UE_API void UTransformGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033736)

<a id="sym-1035156"></a>

## UTransformGizmo::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 490 · prototype

```
UE_API void UTransformGizmo::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033737)

<a id="sym-1035157"></a>

## UTransformGizmo::SetActiveTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 498 · prototype

```
UE_API void UTransformGizmo::SetActiveTarget(UTransformProxy * Target,IToolContextTransactionProvider * TransactionProvider=nullptr,IGizmoStateTarget * InStateTarget=nullptr)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033688)

Комментарий исходника

```
Set the active target object for the Gizmo
@param Target active target
@param TransactionProvider optional IToolContextTransactionProvider implementation to use - by default uses GizmoManager
@param InStateTarget optional IGizmoStateTarget implementation to use - will create a new UGizmoObjectModifyStateTarget none provided
```

<a id="sym-1035158"></a>

## UTransformGizmo::ClearActiveTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 503 · prototype

```
UE_API void UTransformGizmo::ClearActiveTarget()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033718)

Комментарий исходника

```
Clear the active target object for the Gizmo
```

<a id="sym-1035159"></a>

## UTransformGizmo::SetNewChildScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 509 · prototype

```
UE_API void UTransformGizmo::SetNewChildScale(const FVector & NewChildScale)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033689)

Комментарий исходника

```
Explicitly set the child scale. Mainly useful to "reset" the child scale to (1,1,1) when re-using Gizmo across multiple transform actions.
@warning does not generate change/modify events!!
```

<a id="sym-1035160"></a>

## UTransformGizmo::SetVisibility

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 514 · prototype

```
UE_API void UTransformGizmo::SetVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033690)

Комментарий исходника

```
Set visibility for this Gizmo
```

<a id="sym-1035161"></a>

## UTransformGizmo::SetCustomizationFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 519 · prototype

```
UE_API void UTransformGizmo::SetCustomizationFunction(const TFunction<const FGizmoCustomization ()> & InFunction)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033691)

Комментарий исходника

```
Set customization function for this Gizmo
```

<a id="sym-1035162"></a>

## UTransformGizmo::HandleWidgetModeChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 524 · prototype

```
UE_API void UTransformGizmo::HandleWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033692)

Комментарий исходника

```
Handle widget mode changed.
```

<a id="sym-1035163"></a>

## UTransformGizmo::OnParametersChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 529 · prototype

```
UE_API void UTransformGizmo::OnParametersChanged(const FGizmosParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033695)

Комментарий исходника

```
Handle user parameters changes
```

<a id="sym-1035164"></a>

## UTransformGizmo::IsIndirectManipulation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 534 · function

```
bool UTransformGizmo::IsIndirectManipulation() const
```

AST · строки 534–537

```
536 Возвращает bIndirectManipulation
```

<a id="sym-1035165"></a>

## UTransformGizmo::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 600 · prototype

```
UTransformGizmo::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSetActiveTarget,UTransformGizmo *,UTransformProxy *)
```

Явное объявление · строки 600–600

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetActiveTarget,UTransformGizmo *,UTransformProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1035166"></a>

## UTransformGizmo::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 604 · prototype

```
UTransformGizmo::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnClearActiveTarget,UTransformGizmo *,UTransformProxy *)
```

Явное объявление · строки 604–604

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClearActiveTarget,UTransformGizmo *,UTransformProxy *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1035167"></a>

## UTransformGizmo::UpdateCameraAxisSource

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 710 · prototype

```
UE_API void UTransformGizmo::UpdateCameraAxisSource()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033683)

Комментарий исходника

```
internal function that updates CameraAxisSource by getting current view state from GizmoManager
```

<a id="sym-1035168"></a>

## UTransformGizmo::__anon43c775800102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 720 · function

```
UTransformGizmo::__anon43c775800102()
```

Лямбда AST · строки 720–720

```
720 Захват лямбды — []
720 Возвращает false
```

<a id="sym-1035169"></a>

## UTransformGizmo::__anon43c775800202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 721 · function

```
UTransformGizmo::__anon43c775800202(const FRay&, FVector&)
```

Лямбда AST · строки 721–721

```
721 Захват лямбды — []
721 Возвращает false
```

<a id="sym-1035170"></a>

## UTransformGizmo::RenderDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 728 · prototype

```
void UTransformGizmo::RenderDebug(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033657)

Комментарий исходника

```
Renders various debug visualizations, if enabled.
```

<a id="sym-1035171"></a>

## UTransformGizmo::SetupBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 731 · prototype

```
UE_API void UTransformGizmo::SetupBehaviors()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033634)

Комментарий исходника

```
Setup behaviors
```

<a id="sym-1035172"></a>

## UTransformGizmo::SetupIndirectBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 734 · prototype

```
UE_API void UTransformGizmo::SetupIndirectBehaviors()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033635)

Комментарий исходника

```
Setup indirect behaviors
```

<a id="sym-1035173"></a>

## UTransformGizmo::SetupMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 737 · prototype

```
UE_API void UTransformGizmo::SetupMaterials()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033650)

Комментарий исходника

```
Setup materials
```

<a id="sym-1035174"></a>

## UTransformGizmo::SetupOnClickFunctions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 740 · prototype

```
UE_API void UTransformGizmo::SetupOnClickFunctions()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033724)

Комментарий исходника

```
Setup on click functions
```

<a id="sym-1035175"></a>

## UTransformGizmo::UpdateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 743 · prototype

```
UE_API void UTransformGizmo::UpdateMode()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033671)

Комментарий исходника

```
Update current gizmo mode based on transform source
```

<a id="sym-1035176"></a>

## UTransformGizmo::UpdateRotationMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 746 · prototype

```
UE_API void UTransformGizmo::UpdateRotationMode()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033674)

Комментарий исходника

```
Update current gizmo rotation mode (default or gimbal)
```

<a id="sym-1035177"></a>

## UTransformGizmo::EnableMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 749 · prototype

```
UE_API void UTransformGizmo::EnableMode(EGizmoTransformMode InGizmoMode,EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033675)

Комментарий исходника

```
Enable the given mode with the specified axes, EAxisList::Type::None will hide objects associated with mode
```

<a id="sym-1035178"></a>

## UTransformGizmo::EnableTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 752 · prototype

```
UE_API void UTransformGizmo::EnableTranslate(EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033676)

Комментарий исходника

```
Enable translate using specified axis list
```

<a id="sym-1035179"></a>

## UTransformGizmo::EnableRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 755 · prototype

```
UE_API void UTransformGizmo::EnableRotate(EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033679)

Комментарий исходника

```
Enable rotate using specified axis list
```

<a id="sym-1035180"></a>

## UTransformGizmo::EnableScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 758 · prototype

```
UE_API void UTransformGizmo::EnableScale(EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033682)

Комментарий исходника

```
Enable scale using specified axis list
```

<a id="sym-1035181"></a>

## UTransformGizmo::EnablePlanarObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 761 · prototype

```
UE_API void UTransformGizmo::EnablePlanarObjects(bool bTranslate,bool bEnableX,bool bEnableY,bool bEnableZ)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033677)

Комментарий исходника

```
Enable planar handles used by translate and scale
```

<a id="sym-1035182"></a>

## UTransformGizmo::MakeTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 764 · prototype

```
UE_API UGizmoElementArrow * UTransformGizmo::MakeTranslateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & InAxisDir,const FVector & InSideDir,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033696)

Комментарий исходника

```
Construct translate axis handle
```

<a id="sym-1035183"></a>

## UTransformGizmo::UpdateTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 767 · prototype

```
UE_API void UTransformGizmo::UpdateTranslateAxis(UGizmoElementArrow * InElement)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033697)

Комментарий исходника

```
Updates the given translate axis handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035184"></a>

## UTransformGizmo::UpdateTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 770 · prototype

```
UE_API void UTransformGizmo::UpdateTranslateAxis(UGizmoElementArrow * InElement,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033698)

Комментарий исходника

```
Updates the given translate axis handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035185"></a>

## UTransformGizmo::UpdateTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 773 · prototype

```
UE_API void UTransformGizmo::UpdateTranslateAxis(UGizmoElementArrow * InElement,const FVector & InAxisDir,const FVector & InSideDir)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033699)

Комментарий исходника

```
Updates the given translate axis handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035186"></a>

## UTransformGizmo::MakeScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 776 · prototype

```
UE_API UGizmoElementArrow * UTransformGizmo::MakeScaleAxis(ETransformGizmoPartIdentifier InPartId,const FVector & InAxisDir,const FVector & InSideDir,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033700)

Комментарий исходника

```
Construct scale axis handle
```

<a id="sym-1035187"></a>

## UTransformGizmo::UpdateScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 779 · prototype

```
UE_API void UTransformGizmo::UpdateScaleAxis(UGizmoElementArrow * InElement)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033701)

Комментарий исходника

```
Updates the given scale axis handle with the current parameters (ie. size coefficient).
```

<a id="sym-1035188"></a>

## UTransformGizmo::UpdateScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 782 · prototype

```
UE_API void UTransformGizmo::UpdateScaleAxis(UGizmoElementArrow * InElement,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033702)

Комментарий исходника

```
Updates the given scale axis handle with the current parameters (ie. size coefficient).
```

<a id="sym-1035189"></a>

## UTransformGizmo::UpdateScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 787 · prototype

```
UE_API void UTransformGizmo::UpdateScaleAxis(UGizmoElementArrow * InElement,const FVector & InAxisDir,const FVector & InSideDir)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033703)

Комментарий исходника

```
Updates the given scale axis handle with the current parameters (ie. size coefficient).
```

<a id="sym-1035190"></a>

## UTransformGizmo::UpdateAllScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 790 · prototype

```
UE_API void UTransformGizmo::UpdateAllScaleAxis()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033704)

Комментарий исходника

```
Updates all scale axis handles with the current parameters (ie. size coefficient)
```

<a id="sym-1035191"></a>

## UTransformGizmo::MakeDefaultRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 793 · prototype

```
UE_API UGizmoElementTorus * UTransformGizmo::MakeDefaultRotateAxis(const ETransformGizmoPartIdentifier InPartId)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033711)

Комментарий исходника

```
Construct the default rotate axis handle based on the ETransformGizmoPartIdentifier.
```

<a id="sym-1035192"></a>

## UTransformGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 796 · prototype

```
UE_API UGizmoElementTorus * UTransformGizmo::MakeRotateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & TorusAxis0,const FVector & TorusAxis1,UMaterialInterface * InMaterial,UMaterialInterface * InCurrentMaterial)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033712)

Комментарий исходника

```
Construct rotate axis handle
```

<a id="sym-1035193"></a>

## UTransformGizmo::UpdateRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 800 · prototype

```
UE_API void UTransformGizmo::UpdateRotateAxis(UGizmoElementTorus * InElement)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033713)

Комментарий исходника

```
Updates the given rotate axis handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035194"></a>

## UTransformGizmo::MakeUniformScaleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 803 · prototype

```
UE_API UGizmoElementBox * UTransformGizmo::MakeUniformScaleHandle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033705)

Комментарий исходника

```
Construct uniform scale handle
```

<a id="sym-1035195"></a>

## UTransformGizmo::UpdateUniformScaleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 806 · prototype

```
UE_API void UTransformGizmo::UpdateUniformScaleHandle(UGizmoElementBox * InElement)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033706)

Комментарий исходника

```
Updates the given uniform scale handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035196"></a>

## UTransformGizmo::MakePlanarHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 809 · prototype

```
UE_API UGizmoElementBox * UTransformGizmo::MakePlanarHandle(ETransformGizmoPartIdentifier InPartId,const FVector & InUpDirection,const FVector & InSideDirection,const FVector & InPlaneNormal,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033707)

Комментарий исходника

```
Construct planar axis handle
```

<a id="sym-1035197"></a>

## UTransformGizmo::UpdatePlanarHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 813 · prototype

```
UE_API void UTransformGizmo::UpdatePlanarHandle(UGizmoElementBox * InElement,const FVector & InUpDirection,const FVector & InSideDirection)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033708)

Комментарий исходника

```
Updates the given uniform scale handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035198"></a>

## UTransformGizmo::MakeTranslateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 816 · prototype

```
UE_API UGizmoElementRectangle * UTransformGizmo::MakeTranslateScreenSpaceHandle()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033709)

Комментарий исходника

```
Construct translate screen space handle
```

<a id="sym-1035199"></a>

## UTransformGizmo::UpdateTranslateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 819 · prototype

```
UE_API void UTransformGizmo::UpdateTranslateScreenSpaceHandle(UGizmoElementRectangle * InElement)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033710)

Комментарий исходника

```
Updates the given translate screen space handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035200"></a>

## UTransformGizmo::MakeArcballCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 822 · prototype

```
UE_API UGizmoElementCircle * UTransformGizmo::MakeArcballCircleHandle(ETransformGizmoPartIdentifier InPartId,float InRadius,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033714)

Комментарий исходника

```
Construct arcball screen space handle
```

<a id="sym-1035201"></a>

## UTransformGizmo::MakeRotateCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 825 · prototype

```
UE_API UGizmoElementCircle * UTransformGizmo::MakeRotateCircleHandle(ETransformGizmoPartIdentifier InPartId,float InRadius,const FLinearColor & InColor,const EGizmoElementDrawType InDrawType=EGizmoElementDrawType::Fill,const TOptional<FLinearColor> & InLineColorOverride=TOptional<FLinearColor> ())
```

[Разбор связанной реализации](symbols-1034.md#sym-1033715)

Комментарий исходника

```
Construct rotate screen space handle
```

<a id="sym-1035202"></a>

## UTransformGizmo::UpdateRotateCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 829 · prototype

```
UE_API void UTransformGizmo::UpdateRotateCircleHandle(UGizmoElementCircle * InElement,float InRadius)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033716)

Комментарий исходника

```
Updates the given rotate screen space handle with the current parameters (ie. size coefficient)
```

<a id="sym-1035203"></a>

## UTransformGizmo::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 832 · prototype

```
UE_API void UTransformGizmo::UpdateElements()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033717)

Комментарий исходника

```
Updates all gizmo elements based on current parameters
```

<a id="sym-1035204"></a>

## UTransformGizmo::GetGizmoTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 835 · prototype

```
UE_API FTransform UTransformGizmo::GetGizmoTransform() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033653)

Комментарий исходника

```
Get gizmo transform based on cached current transform.
```

<a id="sym-1035205"></a>

## UTransformGizmo::UpdateHoveredPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 838 · prototype

```
UE_API FInputRayHit UTransformGizmo::UpdateHoveredPart(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033662)

Комментарий исходника

```
Determine hit part and update hover state based on current input ray
```

<a id="sym-1035206"></a>

## UTransformGizmo::GetWorldAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 841 · prototype

```
UE_API FVector UTransformGizmo::GetWorldAxis(const FVector & InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033721)

Комментарий исходника

```
Get current interaction axis
```

<a id="sym-1035207"></a>

## UTransformGizmo::GetGimbalRotationAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 844 · prototype

```
UE_API FVector UTransformGizmo::GetGimbalRotationAxis(const int32 InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033723)

Комментарий исходника

```
Get gimbal rotation axis (InAxis is expected to be in [0,2] range)
```

<a id="sym-1035208"></a>

## UTransformGizmo::GetNearestRayParamToInteractionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 847 · prototype

```
UE_API float UTransformGizmo::GetNearestRayParamToInteractionAxis(const FInputDeviceRay & InRay)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033725)

Комментарий исходника

```
Get nearest param along input ray to the current interaction axis
```

<a id="sym-1035209"></a>

## UTransformGizmo::GetRayParamIntersectionWithInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 850 · prototype

```
UE_API bool UTransformGizmo::GetRayParamIntersectionWithInteractionPlane(const FInputDeviceRay & InRay,FVector::FReal & OutHitParam)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033726)

Комментарий исходника

```
Return true if input ray intersects current interaction plane and return param along ray in OutHitParam
```

<a id="sym-1035210"></a>

## UTransformGizmo::UpdateHoverState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 853 · prototype

```
UE_API void UTransformGizmo::UpdateHoverState(const bool bInHover,const ETransformGizmoPartIdentifier InPartId)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033727)

Комментарий исходника

```
Update hover state for given part id
```

<a id="sym-1035211"></a>

## UTransformGizmo::ResetHoverStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 856 · prototype

```
UE_API void UTransformGizmo::ResetHoverStates(const EGizmoTransformMode InMode)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033728)

Комментарий исходника

```
Reset all hover states related to the transform mode to false
```

<a id="sym-1035212"></a>

## UTransformGizmo::UpdateInteractingState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 859 · prototype

```
UE_API void UTransformGizmo::UpdateInteractingState(const bool bInInteracting,const ETransformGizmoPartIdentifier InPartId,const bool bIdOnly=false)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033729)

Комментарий исходника

```
Update interacting state for given part id
```

<a id="sym-1035213"></a>

## UTransformGizmo::ResetInteractingStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 862 · prototype

```
UE_API void UTransformGizmo::ResetInteractingStates(const EGizmoTransformMode InMode)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033730)

Комментарий исходника

```
Reset all interacting states related to the transform mode to false
```

<a id="sym-1035214"></a>

## UTransformGizmo::BeginTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 865 · prototype

```
UE_API void UTransformGizmo::BeginTransformEditSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033731)

Комментарий исходника

```
Called at the start of a sequence of gizmo transform edits
```

<a id="sym-1035215"></a>

## UTransformGizmo::EndTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 868 · prototype

```
UE_API void UTransformGizmo::EndTransformEditSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033732)

Комментарий исходника

```
Called at the end of a sequence of gizmo transform edits.
```

<a id="sym-1035216"></a>

## UTransformGizmo::OnClickPressTranslateXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 875 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslateXAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033738)

Комментарий исходника

```
Handle click press for translate X axis
```

<a id="sym-1035217"></a>

## UTransformGizmo::OnClickPressTranslateYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 878 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslateYAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033739)

Комментарий исходника

```
Handle click press for translate Y axis
```

<a id="sym-1035218"></a>

## UTransformGizmo::OnClickPressTranslateZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 881 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslateZAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033740)

Комментарий исходника

```
Handle click press for translate Z axis
```

<a id="sym-1035219"></a>

## UTransformGizmo::OnClickPressAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 884 · prototype

```
UE_API void UTransformGizmo::OnClickPressAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033741)

Комментарий исходника

```
Handle click press for translate axes
```

<a id="sym-1035220"></a>

## UTransformGizmo::OnClickDragTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 887 · prototype

```
UE_API void UTransformGizmo::OnClickDragTranslateAxis(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033746)

Комментарий исходника

```
Handle click drag for translate axes
```

<a id="sym-1035221"></a>

## UTransformGizmo::OnClickReleaseTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 890 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseTranslateAxis(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033747)

Комментарий исходника

```
Handle click release for translate axes
```

<a id="sym-1035222"></a>

## UTransformGizmo::OnClickPressTranslateXYPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 897 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslateXYPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033748)

Комментарий исходника

```
Handle click press for translate XY planar
```

<a id="sym-1035223"></a>

## UTransformGizmo::OnClickPressTranslateYZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 900 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslateYZPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033749)

Комментарий исходника

```
Handle click press for translate YZ planar
```

<a id="sym-1035224"></a>

## UTransformGizmo::OnClickPressTranslateXZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 903 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslateXZPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033750)

Комментарий исходника

```
Handle click press for translate XZ planar
```

<a id="sym-1035225"></a>

## UTransformGizmo::OnClickPressPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 906 · prototype

```
UE_API void UTransformGizmo::OnClickPressPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033751)

Комментарий исходника

```
Handle click press for generic planar
```

<a id="sym-1035226"></a>

## UTransformGizmo::OnClickPressTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 909 · prototype

```
UE_API void UTransformGizmo::OnClickPressTranslatePlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033752)

Комментарий исходника

```
Handle click press for translate planar
```

<a id="sym-1035227"></a>

## UTransformGizmo::OnClickDragTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 912 · prototype

```
UE_API void UTransformGizmo::OnClickDragTranslatePlanar(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033753)

Комментарий исходника

```
Handle click drag for translate planar
```

<a id="sym-1035228"></a>

## UTransformGizmo::OnClickReleaseTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 915 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseTranslatePlanar(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033754)

Комментарий исходника

```
Handle click release for translate planar
```

<a id="sym-1035229"></a>

## UTransformGizmo::ComputeAxisTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 918 · prototype

```
UE_API FVector UTransformGizmo::ComputeAxisTranslateDelta(double InStartParam,double InEndParam)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033755)

Комментарий исходника

```
Compute translate axis delta based on start/end params
```

<a id="sym-1035230"></a>

## UTransformGizmo::ComputePlanarTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 921 · prototype

```
UE_API FVector UTransformGizmo::ComputePlanarTranslateDelta(const FVector & InStartPoint,const FVector & InEndPoint)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033756)

Комментарий исходника

```
Compute translate planar delta based on world space start/end points
```

<a id="sym-1035231"></a>

## UTransformGizmo::OnClickPressScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 928 · prototype

```
UE_API void UTransformGizmo::OnClickPressScreenSpaceTranslate(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033757)

Комментарий исходника

```
Handle click press for screen-space translate
```

<a id="sym-1035232"></a>

## UTransformGizmo::OnClickDragScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 931 · prototype

```
UE_API void UTransformGizmo::OnClickDragScreenSpaceTranslate(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033758)

Комментарий исходника

```
Handle click drag for screen-space translate
```

<a id="sym-1035233"></a>

## UTransformGizmo::OnClickReleaseScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 934 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseScreenSpaceTranslate(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033759)

Комментарий исходника

```
Handle click release for screen-space translate
```

<a id="sym-1035234"></a>

## UTransformGizmo::OnClickPressRotateXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 941 · prototype

```
UE_API void UTransformGizmo::OnClickPressRotateXAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033779)

Комментарий исходника

```
Handle click press for rotate X axis
```

<a id="sym-1035235"></a>

## UTransformGizmo::OnClickPressRotateYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 944 · prototype

```
UE_API void UTransformGizmo::OnClickPressRotateYAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033780)

Комментарий исходника

```
Handle click press for rotate Y axis
```

<a id="sym-1035236"></a>

## UTransformGizmo::OnClickPressRotateZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 947 · prototype

```
UE_API void UTransformGizmo::OnClickPressRotateZAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033781)

Комментарий исходника

```
Handle click press for rotate Z axis
```

<a id="sym-1035237"></a>

## UTransformGizmo::OnClickPressRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 950 · prototype

```
UE_API void UTransformGizmo::OnClickPressRotateAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033778)

Комментарий исходника

```
Handle click press for any rotate axis
```

<a id="sym-1035238"></a>

## UTransformGizmo::OnClickDragRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 953 · prototype

```
UE_API void UTransformGizmo::OnClickDragRotateAxis(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033786)

Комментарий исходника

```
Handle click drag for rotate axis
```

<a id="sym-1035239"></a>

## UTransformGizmo::OnClickReleaseRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 956 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseRotateAxis(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033791)

Комментарий исходника

```
Handle click release for rotate axes
```

<a id="sym-1035240"></a>

## UTransformGizmo::GetScreenRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 959 · prototype

```
UE_API FVector2D UTransformGizmo::GetScreenRotateAxisDir(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033784)

Комментарий исходника

```
Get screen-space axis for rotation drag
```

<a id="sym-1035241"></a>

## UTransformGizmo::GetScreenGimbalRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 962 · prototype

```
UE_API FVector2D UTransformGizmo::GetScreenGimbalRotateAxisDir(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033785)

Комментарий исходника

```
Get screen-space axis for gimbal rotation drag
```

<a id="sym-1035242"></a>

## UTransformGizmo::GetWorldToScreenRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 965 · prototype

```
UE_API FVector2D UTransformGizmo::GetWorldToScreenRotateAxisDir(const FInputDeviceRay & InPressPos,const FVector & InWorldAxis)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033782)

Комментарий исходника

```
Get screen-space axis based on a world space axis
```

<a id="sym-1035243"></a>

## UTransformGizmo::ComputeAxisRotateDeltaAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 968 · prototype

```
UE_API double UTransformGizmo::ComputeAxisRotateDeltaAngle(const FVector2D & InStartPos,const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033787)

Комментарий исходника

```
Compute angle (degrees) delta based on screen-space start/end positions. Intended to be used in combination with ComputeAxisRotateDelta
```

<a id="sym-1035244"></a>

## UTransformGizmo::ComputeAxisRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 971 · prototype

```
UE_API FQuat UTransformGizmo::ComputeAxisRotateDelta(const double & InDeltaAngle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033788)

Комментарий исходника

```
Compute rotate delta based on screen-space angle delta (in degrees)
```

<a id="sym-1035245"></a>

## UTransformGizmo::ComputeGimbalRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 974 · prototype

```
UE_API FQuat UTransformGizmo::ComputeGimbalRotateDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,const double InAngleSign=1.0)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033790)

Комментарий исходника

```
Compute gimbal rotate delta based on screen-space start/end positions
```

<a id="sym-1035246"></a>

## UTransformGizmo::OnClickPressRotateArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 977 · prototype

```
UE_API bool UTransformGizmo::OnClickPressRotateArc(const FInputDeviceRay & InPressPos,const FVector & InPlaneNormal,const FVector & InPlaneAxis1,const FVector & InPlaneAxis2,const EAxis::Type InAxis=EAxis::None)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033777)

Комментарий исходника

```
Prepares data for arc rotation. This will return false if this is not possible (the rotate handle is perpendicular to the view)
```

<a id="sym-1035247"></a>

## UTransformGizmo::OnClickPressGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 986 · prototype

```
UE_API void UTransformGizmo::OnClickPressGimbalRotateAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033792)

Комментарий исходника

```
Handle click press for any gimbal rotate axis
```

<a id="sym-1035248"></a>

## UTransformGizmo::OnClickDragGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 989 · prototype

```
UE_API void UTransformGizmo::OnClickDragGimbalRotateAxis(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033793)

Комментарий исходника

```
Handle click drag for gimbal rotate axis
```

<a id="sym-1035249"></a>

## UTransformGizmo::OnClickPressScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 996 · prototype

```
UE_API void UTransformGizmo::OnClickPressScreenSpaceRotate(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033794)

Комментарий исходника

```
Handle click press for screen-space rotate
```

<a id="sym-1035250"></a>

## UTransformGizmo::OnClickDragScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 999 · prototype

```
UE_API void UTransformGizmo::OnClickDragScreenSpaceRotate(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033795)

Комментарий исходника

```
Handle click drag for screen-space rotate
```

<a id="sym-1035251"></a>

## UTransformGizmo::OnClickReleaseScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1002 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseScreenSpaceRotate(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033797)

Комментарий исходника

```
Handle click release for screen-space rotate
```

<a id="sym-1035252"></a>

## UTransformGizmo::ComputeAngularRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1005 · prototype

```
UE_API FQuat UTransformGizmo::ComputeAngularRotateDelta(FQuat::FReal InStartAngle,FQuat::FReal InEndAngle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033796)

Комментарий исходника

```
Compute rotate delta based on start/end angles
```

<a id="sym-1035253"></a>

## UTransformGizmo::OnClickPressArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1012 · prototype

```
UE_API void UTransformGizmo::OnClickPressArcBallRotate(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033799)

Комментарий исходника

```
Handle click press for arc ball rotate
```

<a id="sym-1035254"></a>

## UTransformGizmo::OnClickDragArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1015 · prototype

```
UE_API void UTransformGizmo::OnClickDragArcBallRotate(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033801)

Комментарий исходника

```
Handle click drag for arc ball rotate
```

<a id="sym-1035255"></a>

## UTransformGizmo::OnClickReleaseArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1018 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseArcBallRotate(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033802)

Комментарий исходника

```
Handle click release for arc ball rotate
```

<a id="sym-1035256"></a>

## UTransformGizmo::GetWorldRadius

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1021 · prototype

```
UE_API float UTransformGizmo::GetWorldRadius(const float InRadius) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033803)

Комментарий исходника

```
Get the arc ball sphere world radius
```

<a id="sym-1035257"></a>

## UTransformGizmo::GetSizeCoefficient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1024 · prototype

```
UE_API float UTransformGizmo::GetSizeCoefficient() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033804)

<a id="sym-1035258"></a>

## UTransformGizmo::OnClickPressScaleXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1031 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleXAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033760)

Комментарий исходника

```
Handle click press for scale X axis
```

<a id="sym-1035259"></a>

## UTransformGizmo::OnClickPressScaleYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1034 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleYAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033761)

Комментарий исходника

```
Handle click press for scale Y axis
```

<a id="sym-1035260"></a>

## UTransformGizmo::OnClickPressScaleZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1037 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleZAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033762)

Комментарий исходника

```
Handle click press for scale Z axis
```

<a id="sym-1035261"></a>

## UTransformGizmo::OnClickPressScaleXYPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1040 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleXYPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033763)

Комментарий исходника

```
Handle click press for scale XY planar
```

<a id="sym-1035262"></a>

## UTransformGizmo::OnClickPressScaleYZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1043 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleYZPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033764)

Комментарий исходника

```
Handle click press for scale YZ planar
```

<a id="sym-1035263"></a>

## UTransformGizmo::OnClickPressScaleXZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1046 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleXZPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033765)

Комментарий исходника

```
Handle click press for scale XZ planar
```

<a id="sym-1035264"></a>

## UTransformGizmo::OnClickPressScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1049 · prototype

```
UE_API void UTransformGizmo::OnClickPressScaleXYZ(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033766)

Комментарий исходника

```
Handle click press for uniform scale
```

<a id="sym-1035265"></a>

## UTransformGizmo::OnClickPressScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1052 · prototype

```
UE_API void UTransformGizmo::OnClickPressScale(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033767)

Комментарий исходника

```
Handle click press for all scale methods
```

<a id="sym-1035266"></a>

## UTransformGizmo::OnClickDragScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1055 · prototype

```
UE_API void UTransformGizmo::OnClickDragScaleAxis(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033768)

Комментарий исходника

```
Handle click drag for scale axes
```

<a id="sym-1035267"></a>

## UTransformGizmo::OnClickDragScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1058 · prototype

```
UE_API void UTransformGizmo::OnClickDragScalePlanar(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033769)

Комментарий исходника

```
Handle click drag for scale planar
```

<a id="sym-1035268"></a>

## UTransformGizmo::OnClickDragScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1061 · prototype

```
UE_API void UTransformGizmo::OnClickDragScaleXYZ(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033770)

Комментарий исходника

```
Handle click drag for uniform scale
```

<a id="sym-1035269"></a>

## UTransformGizmo::OnClickDragScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1064 · prototype

```
UE_API void UTransformGizmo::OnClickDragScale(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033771)

Комментарий исходника

```
Handle click drag for all scale
```

<a id="sym-1035270"></a>

## UTransformGizmo::OnClickReleaseScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1067 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseScaleAxis(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033773)

Комментарий исходника

```
Handle click release for scale axes
```

<a id="sym-1035271"></a>

## UTransformGizmo::OnClickReleaseScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1070 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseScalePlanar(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033774)

Комментарий исходника

```
Handle click release for scale planar
```

<a id="sym-1035272"></a>

## UTransformGizmo::OnClickReleaseScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1073 · prototype

```
UE_API void UTransformGizmo::OnClickReleaseScaleXYZ(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033775)

Комментарий исходника

```
Handle click release for uniform scale
```

<a id="sym-1035273"></a>

## UTransformGizmo::ComputeScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1076 · prototype

```
UE_API FVector UTransformGizmo::ComputeScaleDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,FVector2D & OutScreenDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033776)

Комментарий исходника

```
Compute scale delta based on screen space start/end positions
```

<a id="sym-1035274"></a>

## UTransformGizmo::GetScreenProjectedAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1083 · prototype

```
UE_API FVector2D UTransformGizmo::GetScreenProjectedAxis(const UGizmoViewContext * View,const FVector & InLocalAxis,const FTransform & InLocalToWorld=FTransform::Identity)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033805)

Комментарий исходника

```
Returns 2D vector projection of input axis onto input view plane
```

<a id="sym-1035275"></a>

## UTransformGizmo::ApplyTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1090 · prototype

```
UE_API void UTransformGizmo::ApplyTranslateDelta(const FVector & InTranslateDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033806)

Комментарий исходника

```
Apply translate delta to transform proxy
```

<a id="sym-1035276"></a>

## UTransformGizmo::ApplyRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1093 · prototype

```
UE_API void UTransformGizmo::ApplyRotateDelta(const FQuat & InRotateDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033807)

Комментарий исходника

```
Apply rotate delta to transform proxy
```

<a id="sym-1035277"></a>

## UTransformGizmo::ApplyScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1096 · prototype

```
UE_API void UTransformGizmo::ApplyScaleDelta(const FVector & InScaleDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033808)

Комментарий исходника

```
Apply scale delta to transform proxy
```

<a id="sym-1035278"></a>

## UTransformGizmo::PositionSnapFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1099 · prototype

```
UE_API bool UTransformGizmo::PositionSnapFunction(const FVector & WorldPosition,FVector & SnappedPositionOut) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033719)

Комментарий исходника

```
Axis and Plane TransformSources use this function to execute worldgrid snap queries
```

<a id="sym-1035279"></a>

## UTransformGizmo::RotationSnapFunction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1100 · prototype

```
UE_API FQuat UTransformGizmo::RotationSnapFunction(const FQuat & DeltaRotation) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033720)

<a id="sym-1035280"></a>

## UTransformGizmo::SnapTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1102 · prototype

```
UE_API void UTransformGizmo::SnapTranslateDelta(FVector & InOutWorldDelta) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033742)

<a id="sym-1035281"></a>

## UTransformGizmo::SnapRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1103 · prototype

```
UE_API void UTransformGizmo::SnapRotateDelta(FQuat & InOutWorldDelta) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033743)

<a id="sym-1035282"></a>

## UTransformGizmo::SnapRotateAngleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1104 · prototype

```
UE_API void UTransformGizmo::SnapRotateAngleDelta(double & InOutAngleDelta) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033744)

<a id="sym-1035283"></a>

## UTransformGizmo::SnapScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1105 · prototype

```
UE_API void UTransformGizmo::SnapScaleDelta(FVector & InOutLocalScaleDelta) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033745)

<a id="sym-1035284"></a>

## UTransformGizmo::GetMaxPartIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1108 · prototype

```
UE_API uint32 UTransformGizmo::GetMaxPartIdentifier() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033663)

Комментарий исходника

```
Get max part identifier.
```

<a id="sym-1035285"></a>

## UTransformGizmo::VerifyPartIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1111 · prototype

```
UE_API bool UTransformGizmo::VerifyPartIdentifier(uint32 InPartIdentifier) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033664)

Комментарий исходника

```
Verify part identifier is within recognized range of transform gizmo part ids
```

<a id="sym-1035286"></a>

## UTransformGizmo::IsVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1114 · prototype

```
UE_API bool UTransformGizmo::IsVisible(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033684)

Комментарий исходника

```
Returns whether the gizmo is visible in the viewport.
```

<a id="sym-1035287"></a>

## UTransformGizmo::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1117 · prototype

```
UE_API bool UTransformGizmo::CanInteract(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033685)

Комментарий исходника

```
Returns whether the gizmo can interact. Note that this can be true even if the gizmo is not visible to support indirect manipulation.
```

<a id="sym-1035288"></a>

## UTransformGizmo::GetRotationContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1120 · prototype

```
UE_API const FRotationContext & UTransformGizmo::GetRotationContext() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033686)

Комментарий исходника

```
Returns the current rotation context.
```

<a id="sym-1035289"></a>

## UTransformGizmo::GetCurrentModeLastHitPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1179 · prototype

```
UE_API ETransformGizmoPartIdentifier UTransformGizmo::GetCurrentModeLastHitPart() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033668)

<a id="sym-1035290"></a>

## UTransformGizmo::SetModeLastHitPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1180 · prototype

```
UE_API void UTransformGizmo::SetModeLastHitPart(const EGizmoTransformMode InMode,const ETransformGizmoPartIdentifier InIdentifier)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033665)

<a id="sym-1035291"></a>

## UTransformGizmo::GetInteractionAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1182 · prototype

```
UE_API EAxisList::Type UTransformGizmo::GetInteractionAxisList() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033666)

<a id="sym-1035292"></a>

## UTransformGizmo::SetInteractionAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1183 · prototype

```
UE_API void UTransformGizmo::SetInteractionAxisList(const EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033667)

<a id="sym-1035293"></a>

## UTransformGizmo::OnPreCanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1332 · prototype

```
UE_INTERNAL UE_API FOnGizmoInteraction & UTransformGizmo::OnPreCanInteract()
```

Комментарий исходника

```
Delegate to a pre-click called delegate before a click & drag interaction can start.
```

<a id="sym-1035294"></a>

## UTransformGizmo::OnPostInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmo.h, строка 1335 · prototype

```
UE_INTERNAL UE_API FOnGizmoInteraction & UTransformGizmo::OnPostInteraction()
```

Комментарий исходника

```
Delegate to a conditional post-release delegate after a click & drag interaction ends.
```

<a id="sym-1035295"></a>

## ITransformGizmoSource::GetGizmoMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 98 · prototype

```
EGizmoTransformMode ITransformGizmoSource::GetGizmoMode() const
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035296"></a>

## ITransformGizmoSource::GetGizmoAxisToDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 103 · prototype

```
EAxisList::Type ITransformGizmoSource::GetGizmoAxisToDraw(EGizmoTransformMode InGizmoMode) const
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035297"></a>

## ITransformGizmoSource::GetGizmoCoordSystemSpace

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 108 · prototype

```
EToolContextCoordinateSystem ITransformGizmoSource::GetGizmoCoordSystemSpace() const
```

Явное объявление · строки 108–108

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035298"></a>

## ITransformGizmoSource::GetGizmoScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 113 · prototype

```
float ITransformGizmoSource::GetGizmoScale() const
```

Явное объявление · строки 113–113

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035299"></a>

## ITransformGizmoSource::GetVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 118 · prototype

```
bool ITransformGizmoSource::GetVisible(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035300"></a>

## ITransformGizmoSource::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 123 · prototype

```
bool ITransformGizmoSource::CanInteract(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

Явное объявление · строки 123–123

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035301"></a>

## ITransformGizmoSource::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 128 · prototype

```
EGizmoTransformScaleType ITransformGizmoSource::GetScaleType() const
```

Явное объявление · строки 128–128

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035302"></a>

## ITransformGizmoSource::GetRotationContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/TransformGizmoInterfaces.h, строка 133 · prototype

```
const FRotationContext & ITransformGizmoSource::GetRotationContext() const
```

Явное объявление · строки 133–133

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035303"></a>

## FEditorGizmoTypePriority::FEditorGizmoTypePriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 24 · function

```
FEditorGizmoTypePriority::FEditorGizmoTypePriority(int InPriority=DEFAULT_GIZMO_TYPE_PRIORITY)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в Priority значение InPriority
```

<a id="sym-1035304"></a>

## FEditorGizmoTypePriority::MakeLower

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 30 · function

```
FEditorGizmoTypePriority FEditorGizmoTypePriority::MakeLower(int DeltaAmount=1) const
```

Возвращает результат FEditorGizmoTypePriority с аргументами Priority + DeltaAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FEditorGizmoTypePriority(Priority + DeltaAmount)
```

<a id="sym-1035305"></a>

## FEditorGizmoTypePriority::MakeHigher

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 36 · function

```
FEditorGizmoTypePriority FEditorGizmoTypePriority::MakeHigher(int DeltaAmount=1) const
```

Возвращает результат FEditorGizmoTypePriority с аргументами Priority - DeltaAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FEditorGizmoTypePriority(Priority - DeltaAmount)
```

<a id="sym-1035306"></a>

## operator <

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 41 · function

```
bool operator <(const FEditorGizmoTypePriority & l,const FEditorGizmoTypePriority & r)
```

Результат определяет оператор < для левого операнда l.Priority и правого операнда r.Priority.

AST · строки 41–44

```
43 Возвращает l.Priority < r.Priority
```

<a id="sym-1035307"></a>

## operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 45 · function

```
bool operator ==(const FEditorGizmoTypePriority & l,const FEditorGizmoTypePriority & r)
```

Результат определяет оператор == для левого операнда l.Priority и правого операнда r.Priority.

AST · строки 45–48

```
47 Возвращает l.Priority == r.Priority
```

<a id="sym-1035308"></a>

## operator >

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 49 · function

```
bool operator >(const FEditorGizmoTypePriority & l,const FEditorGizmoTypePriority & r)
```

Результат определяет оператор > для левого операнда l.Priority и правого операнда r.Priority.

AST · строки 49–52

```
51 Возвращает l.Priority > r.Priority
```

<a id="sym-1035309"></a>

## IEditorInteractiveGizmoConditionalBuilder::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 75 · prototype

```
FEditorGizmoTypePriority IEditorInteractiveGizmoConditionalBuilder::GetPriority() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035310"></a>

## IEditorInteractiveGizmoConditionalBuilder::SetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 78 · prototype

```
void IEditorInteractiveGizmoConditionalBuilder::SetPriority(const FEditorGizmoTypePriority & InPriority)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035311"></a>

## IEditorInteractiveGizmoConditionalBuilder::SatisfiesCondition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoConditionalBuilder.h, строка 81 · prototype

```
bool IEditorInteractiveGizmoConditionalBuilder::SatisfiesCondition(const FToolBuilderState & SceneState) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035312"></a>

## UEditorInteractiveGizmoManager::UEditorInteractiveGizmoManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 57 · prototype

```
UE_API UEditorInteractiveGizmoManager::UEditorInteractiveGizmoManager()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033846)

<a id="sym-1035313"></a>

## UEditorInteractiveGizmoManager::InitializeWithEditorModeManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 60 · prototype

```
UE_API void UEditorInteractiveGizmoManager::InitializeWithEditorModeManager(IToolsContextQueriesAPI * QueriesAPI,IToolsContextTransactionsAPI * TransactionsAPI,UInputRouter * InputRouter,FEditorModeTools * InEditorModeManager)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033847)

Комментарий исходника

```
Initialize the GizmoManager with the necessary Context-level state. UEdModeInteractiveToolsContext calls this, you should not.
```

<a id="sym-1035314"></a>

## UEditorInteractiveGizmoManager::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 63 · prototype

```
UE_API void UEditorInteractiveGizmoManager::Shutdown()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033848)

Комментарий исходника

```
UInteractiveGizmoManager interface
```

<a id="sym-1035315"></a>

## UEditorInteractiveGizmoManager::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 68 · prototype

```
UE_API void UEditorInteractiveGizmoManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033865)

Комментарий исходника

```
UInteractiveGizmoManager interface
```

<a id="sym-1035316"></a>

## UEditorInteractiveGizmoManager::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 69 · prototype

```
UE_API void UEditorInteractiveGizmoManager::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033866)

<a id="sym-1035317"></a>

## UEditorInteractiveGizmoManager::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 70 · prototype

```
UE_API void UEditorInteractiveGizmoManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033867)

<a id="sym-1035318"></a>

## UEditorInteractiveGizmoManager::RegisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 79 · prototype

```
UE_API void UEditorInteractiveGizmoManager::RegisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033849)

Комментарий исходника

```
Register a new Editor gizmo type.
@param InGizmoCategory category in which to register gizmo builder
@param InGizmonBuilder new Editor gizmo builder
- Accessory and Primary gizmo builders must derive from UInteractiveGizmoBuilder (of from a builder derived from it)
  and must implement the IEditorInteractiveConditionalGizmoBuilder and IEditorInteractiveSelectionGizmoBuilder interfaces.
```

<a id="sym-1035319"></a>

## UEditorInteractiveGizmoManager::DeregisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 86 · prototype

```
UE_API void UEditorInteractiveGizmoManager::DeregisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033850)

Комментарий исходника

```
Remove an Editor gizmo type from the set of known Editor gizmo types
@param InGizmoBuilder same object pointer that was passed to RegisterEditorGizmoType()
@return true if gizmo type was found and deregistered
```

<a id="sym-1035320"></a>

## UEditorInteractiveGizmoManager::GetQualifiedEditorGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 96 · prototype

```
UE_API void UEditorInteractiveGizmoManager::GetQualifiedEditorGizmoBuilders(EEditorGizmoCategory InGizmoCategory,const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033851)

Комментарий исходника

```
Get all qualified Editor gizmo builders for the specified category, based on the current state. Qualification is determined by the gizmo builder
returning true from SatisfiesCondition() and relative priority. All qualified builders at the highest found priority
will be returned.
@param InGizmoCategory category in which to search for qualified builders
@param InToolBuilderState current selection and other state
@return array of qualified Gizmo selection builders based on current state
```

<a id="sym-1035321"></a>

## UEditorInteractiveGizmoManager::SetEditorGizmoBuilderResolution

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 103 · function

```
void UEditorInteractiveGizmoManager::SetEditorGizmoBuilderResolution(bool bLocalOnly)
```

Выполняет присваивание bSearchLocalBuildersOnly из bLocalOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в bSearchLocalBuildersOnly значение bLocalOnly
```

<a id="sym-1035322"></a>

## UEditorInteractiveGizmoManager::GetEditorGizmoBuilderResolution

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 111 · function

```
bool UEditorInteractiveGizmoManager::GetEditorGizmoBuilderResolution() const
```

AST · строки 111–114

```
113 Возвращает bSearchLocalBuildersOnly
```

<a id="sym-1035323"></a>

## UEditorInteractiveGizmoManager::AreEditorGizmosAllowed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 119 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::AreEditorGizmosAllowed() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033861)

Комментарий исходника

```
Gets whether editor gizmos are allowed
```

<a id="sym-1035324"></a>

## UEditorInteractiveGizmoManager::SetAllowEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 124 · prototype

```
UE_API void UEditorInteractiveGizmoManager::SetAllowEditorGizmos(bool bInAllowed)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033862)

Комментарий исходника

```
Sets whether editor gizmos are allowed
```

<a id="sym-1035325"></a>

## UEditorInteractiveGizmoManager::DestroyEditorGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 131 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::DestroyEditorGizmo(UInteractiveGizmo * Gizmo)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033853)

Комментарий исходника

```
Shutdown and remove a selection-based Gizmo
@param Gizmo the Gizmo to shutdown and remove
@return true if the Gizmo was found and removed
```

<a id="sym-1035326"></a>

## UEditorInteractiveGizmoManager::DestroyAllEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 136 · prototype

```
UE_API void UEditorInteractiveGizmoManager::DestroyAllEditorGizmos()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033855)

Комментарий исходника

```
Shutdown and remove all active auto gizmos
```

<a id="sym-1035327"></a>

## UEditorInteractiveGizmoManager::CreateGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 139 · prototype

```
UE_API UInteractiveGizmo * UEditorInteractiveGizmoManager::CreateGizmo(const FString & BuilderIdentifier,const FString & InstanceIdentifier=FString (),void * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033856)

Комментарий исходника

```
Try to activate a new Gizmo instance (UInteractiveGizmoManager override)
```

<a id="sym-1035328"></a>

## UEditorInteractiveGizmoManager::DestroyGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 143 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::DestroyGizmo(UInteractiveGizmo * InGizmo)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033857)

Комментарий исходника

```
Shutdown and remove a Gizmo (UInteractiveGizmoManager override)
```

<a id="sym-1035329"></a>

## UEditorInteractiveGizmoManager::TransformInstanceIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 146 · prototype

```
UE_API const FString & UEditorInteractiveGizmoManager::TransformInstanceIdentifier()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033868)

Комментарий исходника

```
instance/builder identifiers for transform gizmo
```

<a id="sym-1035330"></a>

## UEditorInteractiveGizmoManager::TransformBuilderIdentifier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 147 · prototype

```
UE_API const FString & UEditorInteractiveGizmoManager::TransformBuilderIdentifier()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033869)

<a id="sym-1035331"></a>

## UEditorInteractiveGizmoManager::AreEditorGizmosAllowed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 152 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::AreEditorGizmosAllowed(const FEditorModeTools * ModeTools)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033863)

Комментарий исходника

```
Returns true if editor gizmos are enabled for the provided ModeTools instance.
```

<a id="sym-1035332"></a>

## UEditorInteractiveGizmoManager::UsesNewTRSGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 157 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::UsesNewTRSGizmos()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033837)

Комментарий исходника

```
Returns true if the new TRS gizmos are used.
```

<a id="sym-1035333"></a>

## UEditorInteractiveGizmoManager::SetUsesNewTRSGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 162 · prototype

```
UE_API void UEditorInteractiveGizmoManager::SetUsesNewTRSGizmos(const bool bUseNewTRSGizmos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033838)

Комментарий исходника

```
Updates the current New TRS Gizmo state and notifies that change using OnUsesNewTRSGizmosChangedDelegate
```

<a id="sym-1035334"></a>

## UEditorInteractiveGizmoManager::GetTransformGizmoVersion

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 168 · prototype

```
UE_API int32 UEditorInteractiveGizmoManager::GetTransformGizmoVersion()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033839)

Комментарий исходника

```
Returns the current gizmo version. 0 = legacy, 1 = TransformGizmo, 2 = EditorTRSGizmo.
Reads from existing settings (bUseExperimentalGizmo, bUseEditorTRSGizmo).
```

<a id="sym-1035335"></a>

## UEditorInteractiveGizmoManager::SetTransformGizmoVersion

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 174 · prototype

```
UE_API void UEditorInteractiveGizmoManager::SetTransformGizmoVersion(const int32 InVersion)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033840)

Комментарий исходника

```
Sets the gizmo version by writing to the existing settings.
Writes to existing settings (bUseExperimentalGizmo, bUseEditorTRSGizmo).
```

<a id="sym-1035336"></a>

## UEditorInteractiveGizmoManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 179 · prototype

```
UEditorInteractiveGizmoManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUsesNewTRSGizmosChanged,const bool bUseNewTRSGizmos)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUsesNewTRSGizmosChanged,const bool bUseNewTRSGizmos). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1035337"></a>

## UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 180 · prototype

```
UE_API FOnUsesNewTRSGizmosChanged & UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033841)

<a id="sym-1035338"></a>

## UEditorInteractiveGizmoManager::SetGizmosParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 185 · prototype

```
UE_API void UEditorInteractiveGizmoManager::SetGizmosParameters(const FGizmosParameters & InParameters)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033842)

Комментарий исходника

```
Notifies FGizmosParameters changes across bound transform gizmos
```

<a id="sym-1035339"></a>

## UEditorInteractiveGizmoManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 190 · prototype

```
UEditorInteractiveGizmoManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGizmosParametersChanged,const FGizmosParameters & InParameters)
```

Явное объявление · строки 190–190

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGizmosParametersChanged,const FGizmosParameters & InParameters). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1035340"></a>

## UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 191 · prototype

```
UE_API FOnGizmosParametersChanged & UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033843)

<a id="sym-1035341"></a>

## UEditorInteractiveGizmoManager::GetDefaultGizmosParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 196 · prototype

```
UE_API const TOptional<FGizmosParameters> & UEditorInteractiveGizmoManager::GetDefaultGizmosParameters()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033844)

Комментарий исходника

```
Returns the default gizmos parameters if set
```

<a id="sym-1035342"></a>

## UEditorInteractiveGizmoManager::IsExplicitModeEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 201 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::IsExplicitModeEnabled()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033845)

Комментарий исходника

```
Returns true if the Explicit mode is enabled;
```

<a id="sym-1035343"></a>

## UEditorInteractiveGizmoManager::GetShowEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 209 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::GetShowEditorGizmos()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033859)

Комментарий исходника

```
Returns true if selection gizmos should be visible. 
@todo move this to a gizmo context object
```

<a id="sym-1035344"></a>

## UEditorInteractiveGizmoManager::GetShowEditorGizmosForView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 215 · prototype

```
UE_API bool UEditorInteractiveGizmoManager::GetShowEditorGizmosForView(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033860)

Комментарий исходника

```
Returns true if gizmos should be visible based on the current view's engine show flag.
@todo move this to a gizmo context object
```

<a id="sym-1035345"></a>

## UEditorInteractiveGizmoManager::UpdateActiveEditorGizmos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 220 · prototype

```
UE_API void UEditorInteractiveGizmoManager::UpdateActiveEditorGizmos()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033864)

Комментарий исходника

```
Updates active selection gizmos when show selection state changes
```

<a id="sym-1035346"></a>

## UEditorInteractiveGizmoManager::FindDefaultTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoManager.h, строка 252 · prototype

```
UE_API UTransformGizmo * UEditorInteractiveGizmoManager::FindDefaultTransformGizmo() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033852)

Комментарий исходника

```
Returns the existing default Gizmo instance if any.
```

<a id="sym-1035347"></a>

## UEditorGizmoRegistryCategoryEntry::GetQualifiedGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 48 · prototype

```
void UEditorGizmoRegistryCategoryEntry::GetQualifiedGizmoBuilders(const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035348"></a>

## UEditorGizmoRegistryCategoryEntry::RegisterGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 50 · prototype

```
void UEditorGizmoRegistryCategoryEntry::RegisterGizmoType(UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033871)

<a id="sym-1035349"></a>

## UEditorGizmoRegistryCategoryEntry::DeregisterGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 52 · prototype

```
void UEditorGizmoRegistryCategoryEntry::DeregisterGizmoType(UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033872)

<a id="sym-1035350"></a>

## UEditorGizmoRegistryCategoryEntry::ClearGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 54 · prototype

```
void UEditorGizmoRegistryCategoryEntry::ClearGizmoTypes()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033873)

<a id="sym-1035351"></a>

## UEditorGizmoRegistryCategoryEntry_ConditionalSelection::GetQualifiedGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 71 · prototype

```
void UEditorGizmoRegistryCategoryEntry_ConditionalSelection::GetQualifiedGizmoBuilders(const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1035352"></a>

## UEditorGizmoRegistryCategoryEntry_ConditionalSelection::RegisterGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 73 · prototype

```
void UEditorGizmoRegistryCategoryEntry_ConditionalSelection::RegisterGizmoType(UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033874)

<a id="sym-1035353"></a>

## UEditorGizmoRegistryCategoryEntry_Primary::UEditorGizmoRegistryCategoryEntry_Primary

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 82 · prototype

```
UEditorGizmoRegistryCategoryEntry_Primary::UEditorGizmoRegistryCategoryEntry_Primary()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033876)

<a id="sym-1035354"></a>

## UEditorGizmoRegistryCategoryEntry_Primary::GetQualifiedGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 84 · prototype

```
void UEditorGizmoRegistryCategoryEntry_Primary::GetQualifiedGizmoBuilders(const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & FoundBuilders)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033877)

<a id="sym-1035355"></a>

## UEditorGizmoRegistryCategoryEntry_Accessory::UEditorGizmoRegistryCategoryEntry_Accessory

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 92 · prototype

```
UEditorGizmoRegistryCategoryEntry_Accessory::UEditorGizmoRegistryCategoryEntry_Accessory()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033878)

<a id="sym-1035356"></a>

## UEditorGizmoRegistryCategoryEntry_Accessory::GetQualifiedGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 94 · prototype

```
void UEditorGizmoRegistryCategoryEntry_Accessory::GetQualifiedGizmoBuilders(const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & FoundBuilders)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033879)

<a id="sym-1035357"></a>

## UEditorInteractiveGizmoRegistry::UEditorInteractiveGizmoRegistry

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 111 · prototype

```
UE_API UEditorInteractiveGizmoRegistry::UEditorInteractiveGizmoRegistry()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033880)

<a id="sym-1035358"></a>

## UEditorInteractiveGizmoRegistry::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 114 · prototype

```
UE_API void UEditorInteractiveGizmoRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033881)

Комментарий исходника

```
Shutdown the registry, called by the gizmo subsystem and gizmo manager when they are shutdown/deinitialized.
```

<a id="sym-1035359"></a>

## UEditorInteractiveGizmoRegistry::RegisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 123 · prototype

```
UE_API void UEditorInteractiveGizmoRegistry::RegisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033882)

Комментарий исходника

```
Register a new Editor gizmo type.
@param InGizmoCategory category in which to register gizmo builder
@param InGizmoBuilder new Editor gizmo builder
- Accessory and Primary gizmo builders must derive from UInteractiveGizmoBuilder (of from a builder derived from it)
  and must implement the IEditorInteractiveConditionalGizmoBuilder and IEditorInteractiveSelectionGizmoBuilder interfaces.
```

<a id="sym-1035360"></a>

## UEditorInteractiveGizmoRegistry::DeregisterEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 130 · prototype

```
UE_API void UEditorInteractiveGizmoRegistry::DeregisterEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033884)

Комментарий исходника

```
Remove an Editor gizmo type from the set of known Editor gizmo types
@param InGizmoBuilder same object pointer that was passed to RegisterEditorGizmoType()
@return true if gizmo type was found and deregistered
```

<a id="sym-1035361"></a>

## UEditorInteractiveGizmoRegistry::ClearEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 135 · prototype

```
UE_API void UEditorInteractiveGizmoRegistry::ClearEditorGizmoTypes()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033885)

Комментарий исходника

```
Clear all registered gizmo types
```

<a id="sym-1035362"></a>

## UEditorInteractiveGizmoRegistry::GetQualifiedEditorGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoRegistry.h, строка 147 · prototype

```
UE_API void UEditorInteractiveGizmoRegistry::GetQualifiedEditorGizmoBuilders(EEditorGizmoCategory InGizmoCategory,const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & FoundBuilders)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033883)

Комментарий исходника

```
Get all qualified Editor gizmo builders for the specified category, based on the current state. Qualification is determined by the gizmo builder
returning true from SatisfiesCondition() and relative priority. All qualified builders at the highest found priority
will be returned.
@param InGizmoCategory category in which to search for qualified builders
@param InToolBuilderState current selection and other state
@param FoundBuilders input and output parameter, inputs currently qualified builders, outputs resulting qualified 
                     builders which may add to or replace the input found builders.
@return array of qualified Gizmo selection builders based on current state
```

<a id="sym-1035363"></a>

## FEditorGizmoSelectionBuilderHelper::CreateTransformProxyForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSelectionBuilder.h, строка 27 · prototype

```
UE_API UTransformProxy * FEditorGizmoSelectionBuilderHelper::CreateTransformProxyForSelection(const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033886)

Комментарий исходника

```
Utility method that creates a transform proxy based on the current selection.
```

<a id="sym-1035364"></a>

## IEditorInteractiveGizmoSelectionBuilder::UpdateGizmoForSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSelectionBuilder.h, строка 48 · prototype

```
void IEditorInteractiveGizmoSelectionBuilder::UpdateGizmoForSelection(UInteractiveGizmo * Gizmo,const FToolBuilderState & SceneState)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035365"></a>

## UEditorInteractiveGizmoSubsystem::UEditorInteractiveGizmoSubsystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 50 · prototype

```
UE_API UEditorInteractiveGizmoSubsystem::UEditorInteractiveGizmoSubsystem()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033889)

<a id="sym-1035366"></a>

## UEditorInteractiveGizmoSubsystem::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 53 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033890)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-1035367"></a>

## UEditorInteractiveGizmoSubsystem::Deinitialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 55 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033891)

<a id="sym-1035368"></a>

## UEditorInteractiveGizmoSubsystem::DECLARE_EVENT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 61 · prototype

```
UEditorInteractiveGizmoSubsystem::DECLARE_EVENT(UEditorInteractiveSelectionGizmoSubsystem,FOnEditorGizmoSubsystemRegisterGlobalEditorGizmoTypes)
```

Явное объявление · строки 61–61

```
Объявляет событие. Аргументы объявления — (UEditorInteractiveSelectionGizmoSubsystem,FOnEditorGizmoSubsystemRegisterGlobalEditorGizmoTypes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1035369"></a>

## UEditorInteractiveGizmoSubsystem::OnEditorGizmoSubsystemRegisterGlobalEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 62 · function

```
FOnEditorGizmoSubsystemRegisterGlobalEditorGizmoTypes & UEditorInteractiveGizmoSubsystem::OnEditorGizmoSubsystemRegisterGlobalEditorGizmoTypes()
```

Границы Ctags · строки 62–62

```
62 Возвращает RegisterGlobalEditorGizmoTypesDelegate
```

<a id="sym-1035370"></a>

## UEditorInteractiveGizmoSubsystem::DECLARE_EVENT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 67 · prototype

```
UEditorInteractiveGizmoSubsystem::DECLARE_EVENT(UEditorInteractiveSelectionGizmoSubsystem,FOnEditorGizmoSubsystemDeregisterGlobalEditorGizmoTypes)
```

Явное объявление · строки 67–67

```
Объявляет событие. Аргументы объявления — (UEditorInteractiveSelectionGizmoSubsystem,FOnEditorGizmoSubsystemDeregisterGlobalEditorGizmoTypes). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1035371"></a>

## UEditorInteractiveGizmoSubsystem::OnEditorGizmoSubsystemDeregisterGlobalEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 68 · function

```
FOnEditorGizmoSubsystemDeregisterGlobalEditorGizmoTypes & UEditorInteractiveGizmoSubsystem::OnEditorGizmoSubsystemDeregisterGlobalEditorGizmoTypes()
```

Границы Ctags · строки 68–68

```
68 Возвращает DeregisterGlobalEditorGizmoTypesDelegate
```

<a id="sym-1035372"></a>

## UEditorInteractiveGizmoSubsystem::RegisterBuiltinEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 73 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::RegisterBuiltinEditorGizmoTypes()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033892)

Комментарий исходника

```
Registers all built-in Editor gizmo types and broadcast registration event.
```

<a id="sym-1035373"></a>

## UEditorInteractiveGizmoSubsystem::DeregisterBuiltinEditorGizmoTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 78 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::DeregisterBuiltinEditorGizmoTypes()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033893)

Комментарий исходника

```
Removes all built-in Editor gizmo types and broadcast deregistration event.
```

<a id="sym-1035374"></a>

## UEditorInteractiveGizmoSubsystem::RegisterGlobalEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 87 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::RegisterGlobalEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033894)

Комментарий исходника

```
Register a new Editor gizmo type which will be global to the Editor.
@param InGizmoCategory category in which to register gizmo builder
@param InGizmonBuilder new Editor gizmo builder
- Accessory and Primary gizmo builders must derive from UInteractiveGizmoBuilder (of from a builder derived from it)
  and must implement the IEditorInteractiveConditionalGizmoBuilder and IEditorInteractiveSelectionGizmoBuilder interfaces.
```

<a id="sym-1035375"></a>

## UEditorInteractiveGizmoSubsystem::DeregisterGlobalEditorGizmoType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 94 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::DeregisterGlobalEditorGizmoType(EEditorGizmoCategory InGizmoCategory,UInteractiveGizmoBuilder * InGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033897)

Комментарий исходника

```
Remove an Editor gizmo type from the set of known Editor gizmo types
@param InGizmoBuilder same object pointer that was passed to RegisterEditorGizmoType()
@return true if gizmo type was found and deregistered
```

<a id="sym-1035376"></a>

## UEditorInteractiveGizmoSubsystem::GetQualifiedGlobalEditorGizmoBuilders

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 104 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::GetQualifiedGlobalEditorGizmoBuilders(EEditorGizmoCategory InGizmoCategory,const FToolBuilderState & InToolBuilderState,TArray<UInteractiveGizmoBuilder * > & InFoundBuilders)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033895)

Комментарий исходника

```
Get all qualified Editor gizmo builders for the specified category, based on the current state. Qualification is determined by the gizmo builder
returning true from SatisfiesCondition() and relative priority. All qualified builders at the highest found priority
will be returned.
@param InGizmoCategory category in which to search for qualified builders
@param InToolBuilderState current selection and other state
@return array of qualified Gizmo selection builders based on current state
```

<a id="sym-1035377"></a>

## UEditorInteractiveGizmoSubsystem::RegisterTransformGizmoBuilder

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 109 · prototype

```
UE_API void UEditorInteractiveGizmoSubsystem::RegisterTransformGizmoBuilder(UInteractiveGizmoBuilder * InTransformGizmoBuilder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033896)

Комментарий исходника

```
Register a transform gizmo builder used to build the Level Editor TRS gizmo, allowing the replacement of the default TRS gizmo builder.
```

<a id="sym-1035378"></a>

## UEditorInteractiveGizmoSubsystem::GetTransformGizmoBuilder

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveGizmoSubsystem.h, строка 114 · function

```
UInteractiveGizmoBuilder * UEditorInteractiveGizmoSubsystem::GetTransformGizmoBuilder()
```

AST · строки 114–117

```
116 Возвращает TransformGizmoBuilder
```

<a id="sym-1035379"></a>

## FEditorInteractiveToolsFrameworkModule::StartupModule

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 27 · prototype

```
void FEditorInteractiveToolsFrameworkModule::StartupModule()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033914)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1035380"></a>

## FEditorInteractiveToolsFrameworkModule::ShutdownModule

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 28 · prototype

```
void FEditorInteractiveToolsFrameworkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033915)

<a id="sym-1035381"></a>

## FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 34 · prototype

```
void FEditorInteractiveToolsFrameworkModule::OnUsesNewTRSGizmosChanged(bool bInUsesNewTRSGizmos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033899)

<a id="sym-1035382"></a>

## FEditorInteractiveToolsFrameworkModule::OnPostEngineInit

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 35 · prototype

```
void FEditorInteractiveToolsFrameworkModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033901)

<a id="sym-1035383"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 41 · prototype

```
void FEditorInteractiveToolsFrameworkModule::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033902)

<a id="sym-1035384"></a>

## FEditorInteractiveToolsFrameworkModule::UnregisterConsoleCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 42 · prototype

```
void FEditorInteractiveToolsFrameworkModule::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033905)

<a id="sym-1035385"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterCustomizations

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 43 · prototype

```
void FEditorInteractiveToolsFrameworkModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033906)

<a id="sym-1035386"></a>

## FEditorInteractiveToolsFrameworkModule::UnregisterCustomizations

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 44 · prototype

```
void FEditorInteractiveToolsFrameworkModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033907)

<a id="sym-1035387"></a>

## FEditorInteractiveToolsFrameworkModule::RegisterTabs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 45 · prototype

```
void FEditorInteractiveToolsFrameworkModule::RegisterTabs()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033908)

<a id="sym-1035388"></a>

## FEditorInteractiveToolsFrameworkModule::UnregisterTabs

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 46 · prototype

```
void FEditorInteractiveToolsFrameworkModule::UnregisterTabs()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033911)

<a id="sym-1035389"></a>

## FEditorInteractiveToolsFrameworkModule::ExecuteShowSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 48 · prototype

```
void FEditorInteractiveToolsFrameworkModule::ExecuteShowSettings(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033912)

<a id="sym-1035390"></a>

## FEditorInteractiveToolsFrameworkModule::ExecuteShowGizmoTree

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorInteractiveToolsFrameworkModule.h, строка 49 · prototype

```
void FEditorInteractiveToolsFrameworkModule::ExecuteShowGizmoTree(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033913)

<a id="sym-1035391"></a>

## IGizmoEdModeInterface::BeginTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/GizmoEdModeInterface.h, строка 36 · prototype

```
bool IGizmoEdModeInterface::BeginTransform(const FGizmoState & InState)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035392"></a>

## IGizmoEdModeInterface::EndTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/GizmoEdModeInterface.h, строка 39 · prototype

```
bool IGizmoEdModeInterface::EndTransform(const FGizmoState & InState)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1035393"></a>

## IGizmoEdModeInterface::OnTransformCanceled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/GizmoEdModeInterface.h, строка 44 · function

```
bool IGizmoEdModeInterface::OnTransformCanceled(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1035394"></a>

## FInteractiveToolStack::RegisterToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 56 · prototype

```
UE_API void FInteractiveToolStack::RegisterToolStack(UEdMode * EdMode,UEditorInteractiveToolsContext * UseToolsContext,TSharedPtr<FUICommandInfo> UICommand,FString ToolStackIdentifier)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033984)

Комментарий исходника

```
Helper method to generate tool stacks

@param EdMode				EdMode registering this tool stack
@param UseToolsContext		Tool context for this stack 
@param UICommand				Command to map tool start / stop actions to
@param ToolStackIdentifier	Unique string identifier for the tool stack
```

<a id="sym-1035395"></a>

## FInteractiveToolStack::AddToolToStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 68 · prototype

```
UE_API void FInteractiveToolStack::AddToolToStack(UEdMode * EdMode,UEditorInteractiveToolsContext * UseToolsContext,TSharedPtr<FUICommandInfo> UICommand,FString ToolStackIdentifier,FString ToolIdentifier,UInteractiveToolBuilder * Builder)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033993)

Комментарий исходника

```
Helper method to add tools to stacks

@param EdMode				EdMode registering tool to this tool stack
@param UseToolsContext		Tool context for this stack
@param UICommand				Command to map tool start / stop actions to
@param ToolStackIdentifier	Unique string identifier for the tool stack
@param ToolIdentifier		Unique string identifier for the tool, used to check if tool is active
@param Builder				Builder for tool to be used by actions
```

<a id="sym-1035396"></a>

## FInteractiveToolStack::AddTool

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 73 · prototype

```
UE_API int32 FInteractiveToolStack::AddTool(const FString & InToolName,const TSharedPtr<FUICommandInfo> & InUICommand)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033996)

Комментарий исходника

```
Add the tool to our internal tool array
```

<a id="sym-1035397"></a>

## FInteractiveToolStack::NotifyToolActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 76 · prototype

```
UE_API void FInteractiveToolStack::NotifyToolActivated(const FString & InToolName)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033997)

Комментарий исходника

```
Signal that a tool was activated increasing its priority in the toolstack for future chord inputs
```

<a id="sym-1035398"></a>

## FInteractiveToolStack::GetLastActiveToolByChord

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 79 · prototype

```
UE_API const FString FInteractiveToolStack::GetLastActiveToolByChord(const FInputChord & InInputChord) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033999)

Комментарий исходника

```
Get Tool that should be activated for the given input chord
```

<a id="sym-1035399"></a>

## FInteractiveToolStack::GetLastActiveTool

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 82 · prototype

```
UE_API const FString FInteractiveToolStack::GetLastActiveTool() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1034000)

Комментарий исходника

```
Get most recently activated tool within this stack
```

<a id="sym-1035400"></a>

## FInteractiveToolStack::GetLastActiveToolIcon

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 85 · prototype

```
UE_API const FSlateIcon & FInteractiveToolStack::GetLastActiveToolIcon() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034001)

Комментарий исходника

```
Get most recently activated tool's icon within this stack
```

<a id="sym-1035401"></a>

## FInteractiveToolStack::GetLastActiveToolLabel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 88 · prototype

```
UE_API const FText & FInteractiveToolStack::GetLastActiveToolLabel() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034002)

Комментарий исходника

```
Get most recently activated tool's label within this stack
```

<a id="sym-1035402"></a>

## FInteractiveToolStack::GetLastActiveToolDescription

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 91 · prototype

```
UE_API const FText & FInteractiveToolStack::GetLastActiveToolDescription() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034003)

Комментарий исходника

```
Get most recently activated tool's description within this stack
```

<a id="sym-1035403"></a>

## FInteractiveToolStack::GetStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/InteractiveToolStack.h, строка 94 · prototype

```
UE_API const TArray<TPair<FString,TSharedPtr<FUICommandInfo>>> & FInteractiveToolStack::GetStack() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034004)

Комментарий исходника

```
Get the original tool stack
```

<a id="sym-1035404"></a>

## UE::Editor::Gizmos::RegisterSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 24 · prototype

```
bool UE::Editor::Gizmos::RegisterSceneSnappingManager(UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034005)

<a id="sym-1035405"></a>

## UE::Editor::Gizmos::DeregisterSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 26 · prototype

```
bool UE::Editor::Gizmos::DeregisterSceneSnappingManager(const UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034006)

<a id="sym-1035406"></a>

## UE::Editor::Gizmos::FindSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 28 · prototype

```
UEditorSceneSnappingManager * UE::Editor::Gizmos::FindSceneSnappingManager(const UInteractiveToolManager * InToolManager)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034007)

<a id="sym-1035407"></a>

## UEditorSceneSnappingManager::UEditorSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 42 · prototype

```
UEditorSceneSnappingManager::UEditorSceneSnappingManager()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034013)

<a id="sym-1035408"></a>

## UEditorSceneSnappingManager::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 44 · prototype

```
void UEditorSceneSnappingManager::Initialize(const TObjectPtr<UInteractiveToolsContext> & InToolsContext)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034014)

<a id="sym-1035409"></a>

## UEditorSceneSnappingManager::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 45 · prototype

```
void UEditorSceneSnappingManager::Shutdown()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034015)

<a id="sym-1035410"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQuery

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 47 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & InRequest,FSceneHitQueryResult & OutResult) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034021)

<a id="sym-1035411"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQuery

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 48 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & InRequest,TArray<FSceneHitQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034022)

<a id="sym-1035412"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQuery

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 49 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQuery(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034023)

<a id="sym-1035413"></a>

## UEditorSceneSnappingManager::RegisterSnapQueryTargetHandler

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 52 · prototype

```
void UEditorSceneSnappingManager::RegisterSnapQueryTargetHandler(TUniquePtr<FSceneSnapQueryTargetHandler> && InHandler)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034024)

Комментарий исходника

```
Register a snapping handler for a given snap target.
```

<a id="sym-1035414"></a>

## UEditorSceneSnappingManager::DeregisterSnapQueryTargetHandler

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 53 · prototype

```
void UEditorSceneSnappingManager::DeregisterSnapQueryTargetHandler(const FName InHandlerName)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034025)

<a id="sym-1035415"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 56 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform(const FSceneHitQueryRequest & InRequest,TArray<FSceneHitQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034016)

<a id="sym-1035416"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 58 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034027)

<a id="sym-1035417"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 59 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotation(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034028)

<a id="sym-1035418"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotationAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 60 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotationAngle(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034029)

<a id="sym-1035419"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Snapping/EditorSnappingManager.h, строка 61 · prototype

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryScale(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034030)

<a id="sym-1035420"></a>

## UToolStackContext::~UToolStackContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/ToolStackContext.h, строка 34 · prototype

```
UE_API UToolStackContext::~UToolStackContext()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034095)

<a id="sym-1035421"></a>

## UToolStackContext::RegisterToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/ToolStackContext.h, строка 45 · prototype

```
UE_API void UToolStackContext::RegisterToolStack(TSharedPtr<FUICommandInfo> UICommand,const FString & ToolStackIdentifier,EToolsContextScope ToolScope=EToolsContextScope::Default)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034096)

Комментарий исходника

```
Registers and maps the provided UI command to actions that start / stop multiple tools within a tool stack
Later on this UI command can be referenced to add the tool stack to a toolbar.

@param	UICommand			Command to map tool stack to, should not have any chords due to child tools having hotkeys
@param	ToolStackIdentifier	Unique string identifier for the tool stack
@param	ToolScope			Scope to determine appropriate tool context for stack
```

<a id="sym-1035422"></a>

## UToolStackContext::AddToolToStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/ToolStackContext.h, строка 56 · prototype

```
UE_API void UToolStackContext::AddToolToStack(TSharedPtr<FUICommandInfo> UICommand,const FString & ToolStackIdentifier,const FString & ToolIdentifier,UInteractiveToolBuilder * Builder,EToolsContextScope ToolScope=EToolsContextScope::Default)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034097)

Комментарий исходника

```
Registers and maps the provided UI command to actions that control a tool within a tool stack

@param	UICommand			Command containing info such as icon, text, & chord for the tool
@param	ToolStackIdentifier	Unique string identifier for the tool stack to add this tool to
@param	ToolIdentifier		Unique string identifier for the tool, used to check if tool is active
@param	Builder				Builder for tool to be used by actions
@param	ToolScope			Scope to determine lifetime of tool (Editor, Mode, etc)
```

<a id="sym-1035423"></a>

## UToolStackContext::UnregisterToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/ToolStackContext.h, строка 63 · prototype

```
UE_API void UToolStackContext::UnregisterToolStack(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034098)

Комментарий исходника

```
Unregister a Tool stack, unregistration of individual tools is handled seperately
Note: Currently this is never called since we properly free resources on destruction
@param Identifier string used to identify this stack
```

<a id="sym-1035424"></a>

## UToolStackContext::AccessToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/ToolStackContext.h, строка 70 · prototype

```
UE_API FInteractiveToolStack * UToolStackContext::AccessToolStack(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034099)

Комментарий исходника

```
Access an existing tool stack
@param	Identifier string used to identify this stack
@return	Ptr to stack if it exists, nullptr otherwise
```

<a id="sym-1035425"></a>

## UWidgetToolsContext::OnKeyChar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 40 · prototype

```
UE_API bool UWidgetToolsContext::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034100)

Комментарий исходника

```
~Begin SWidget "Proxy" Interface
```

<a id="sym-1035426"></a>

## UWidgetToolsContext::OnKeyDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 41 · prototype

```
UE_API bool UWidgetToolsContext::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034101)

<a id="sym-1035427"></a>

## UWidgetToolsContext::OnKeyUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 42 · prototype

```
UE_API bool UWidgetToolsContext::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034102)

<a id="sym-1035428"></a>

## UWidgetToolsContext::OnMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 43 · prototype

```
UE_API bool UWidgetToolsContext::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034103)

<a id="sym-1035429"></a>

## UWidgetToolsContext::OnMouseButtonUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 44 · prototype

```
UE_API bool UWidgetToolsContext::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034104)

<a id="sym-1035430"></a>

## UWidgetToolsContext::OnMouseMove

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 45 · prototype

```
UE_API bool UWidgetToolsContext::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034105)

<a id="sym-1035431"></a>

## UWidgetToolsContext::OnMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 46 · prototype

```
UE_API bool UWidgetToolsContext::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034106)

<a id="sym-1035432"></a>

## UWidgetToolsContext::OnMouseButtonDoubleClick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 47 · prototype

```
UE_API bool UWidgetToolsContext::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034107)

<a id="sym-1035433"></a>

## UWidgetToolsContext::OnDragDetected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 48 · prototype

```
UE_API bool UWidgetToolsContext::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034108)

<a id="sym-1035434"></a>

## UWidgetToolsContext::OnMouseCaptureLost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 49 · prototype

```
UE_API void UWidgetToolsContext::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034109)

<a id="sym-1035435"></a>

## UWidgetToolsContext::OnPaint

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ToolContexts/WidgetToolsContext.h, строка 50 · prototype

```
UE_API int32 UWidgetToolsContext::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034110)

<a id="sym-1035436"></a>

## UTransformGizmoEditorSettings::UTransformGizmoEditorSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 19 · prototype

```
UE_API UTransformGizmoEditorSettings::UTransformGizmoEditorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034111)

<a id="sym-1035437"></a>

## UTransformGizmoEditorSettings::PostInitProperties

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 22 · prototype

```
UE_API void UTransformGizmoEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034112)

<a id="sym-1035438"></a>

## UTransformGizmoEditorSettings::PostEditChangeChainProperty

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 23 · prototype

```
UE_API void UTransformGizmoEditorSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034114)

<a id="sym-1035439"></a>

## UTransformGizmoEditorSettings::PostEditChangeProperty

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 24 · prototype

```
UE_API void UTransformGizmoEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034115)

<a id="sym-1035440"></a>

## UTransformGizmoEditorSettings::PostReloadConfig

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 25 · prototype

```
UE_API void UTransformGizmoEditorSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034116)

<a id="sym-1035441"></a>

## UTransformGizmoEditorSettings::SetUseExperimentalGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 72 · prototype

```
UE_API void UTransformGizmoEditorSettings::SetUseExperimentalGizmo(bool bInUseExperimentalGizmo)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034117)

<a id="sym-1035442"></a>

## UTransformGizmoEditorSettings::SetUseNewTRSGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 73 · prototype

```
UE_API void UTransformGizmoEditorSettings::SetUseNewTRSGizmo(bool bInUseNewTRSGizmo)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034118)

<a id="sym-1035443"></a>

## UTransformGizmoEditorSettings::UsesLegacyGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 75 · prototype

```
UE_API bool UTransformGizmoEditorSettings::UsesLegacyGizmo() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034119)

<a id="sym-1035444"></a>

## UTransformGizmoEditorSettings::UsesExperimentalGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 76 · prototype

```
UE_API bool UTransformGizmoEditorSettings::UsesExperimentalGizmo() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034120)

<a id="sym-1035445"></a>

## UTransformGizmoEditorSettings::UsesNewTRSGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 77 · prototype

```
UE_API bool UTransformGizmoEditorSettings::UsesNewTRSGizmo() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034121)

<a id="sym-1035446"></a>

## UTransformGizmoEditorSettings::SetGizmosParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 79 · prototype

```
UE_API void UTransformGizmoEditorSettings::SetGizmosParameters(const FGizmosParameters & InGizmosParameters)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034122)

<a id="sym-1035447"></a>

## UTransformGizmoEditorSettings::SetTransformGizmoAxisMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 86 · prototype

```
UE_API void UTransformGizmoEditorSettings::SetTransformGizmoAxisMultiplier(float InAxisMultiplier,bool bInteractive=false)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034124)

Комментарий исходника

```
Updates gizmo axis size multiplier. 
bInteractive set to true means the new value will not be saved to current configuration.
Useful to get good performance while the value is being interactively changed, e.g. through a UI slider.
```

<a id="sym-1035448"></a>

## UTransformGizmoEditorSettings::GetTransformGizmoAxisMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 87 · prototype

```
UE_API float UTransformGizmoEditorSettings::GetTransformGizmoAxisMultiplier() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034125)

<a id="sym-1035449"></a>

## UTransformGizmoEditorSettings::SetTransformGizmoSize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 90 · prototype

```
UE_API void UTransformGizmoEditorSettings::SetTransformGizmoSize(float InTransformGizmoSize)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034123)

Комментарий исходника

```
Use this for legacy gizmos
```

<a id="sym-1035450"></a>

## UTransformGizmoEditorSettings::BroadcastNewTRSGizmoChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 93 · prototype

```
UE_API void UTransformGizmoEditorSettings::BroadcastNewTRSGizmoChange() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034126)

<a id="sym-1035451"></a>

## UTransformGizmoEditorSettings::BroadcastGizmosParametersChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 94 · prototype

```
UE_API void UTransformGizmoEditorSettings::BroadcastGizmosParametersChange() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034127)

<a id="sym-1035452"></a>

## UTransformGizmoEditorSettings::SyncFromLevelEditorSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 97 · prototype

```
UE_API void UTransformGizmoEditorSettings::SyncFromLevelEditorSettings()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034128)

Комментарий исходника

```
Writes to Gizmos settings from the current LevelEditorSettings.
```

<a id="sym-1035453"></a>

## UTransformGizmoEditorSettings::OnLegacySettingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/TransformGizmoEditorSettings.h, строка 99 · prototype

```
UE_API void UTransformGizmoEditorSettings::OnLegacySettingChanged(FName InPropertyName)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034129)

<a id="sym-1035454"></a>

## UViewportCameraRotateInteraction::UViewportCameraRotateInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 26 · prototype

```
UE_API UViewportCameraRotateInteraction::UViewportCameraRotateInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034130)

<a id="sym-1035455"></a>

## UViewportCameraRotateInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 29 · prototype

```
UE_API void UViewportCameraRotateInteraction::OnKeyPressed(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034132)

Комментарий исходника

```
~ Begin IKeyInputBehaviorTarget
```

<a id="sym-1035456"></a>

## UViewportCameraRotateInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 30 · prototype

```
UE_API void UViewportCameraRotateInteraction::OnKeyReleased(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034133)

<a id="sym-1035457"></a>

## UViewportCameraRotateInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 34 · prototype

```
UE_API void UViewportCameraRotateInteraction::Tick(float InDeltaTime) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034134)

Комментарий исходника

```
~ Begin UViewportInteraction
```

<a id="sym-1035458"></a>

## UViewportCameraRotateInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 39 · prototype

```
UE_API void UViewportCameraRotateInteraction::OnCommandChordChanged()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034137)

Комментарий исходника

```
~ Begin UViewportInteractionBase
```

<a id="sym-1035459"></a>

## UViewportCameraRotateInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 40 · prototype

```
UE_API TArray<TSharedPtr<FUICommandInfo>> UViewportCameraRotateInteraction::GetCommands() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034138)

<a id="sym-1035460"></a>

## UViewportCameraRotateInteraction::UpdateKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 43 · prototype

```
UE_API void UViewportCameraRotateInteraction::UpdateKeyState(const FKey & InKeyID,bool bInIsPressed)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034135)

<a id="sym-1035461"></a>

## UViewportCameraRotateInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraRotateInteraction.h, строка 44 · prototype

```
UE_API TArray<FKey> UViewportCameraRotateInteraction::GetKeys() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034136)

<a id="sym-1035462"></a>

## UViewportCameraSpeedMouseWheelInteraction::UViewportCameraSpeedMouseWheelInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.h, строка 22 · prototype

```
UE_API UViewportCameraSpeedMouseWheelInteraction::UViewportCameraSpeedMouseWheelInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034139)

<a id="sym-1035463"></a>

## UViewportCameraSpeedMouseWheelInteraction::ShouldRespondToMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.h, строка 25 · prototype

```
UE_API FInputRayHit UViewportCameraSpeedMouseWheelInteraction::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034140)

Комментарий исходника

```
~ Begin IMouseWheelBehaviorTarget
```

<a id="sym-1035464"></a>

## UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.h, строка 26 · prototype

```
UE_API void UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034141)

<a id="sym-1035465"></a>

## UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.h, строка 27 · prototype

```
UE_API void UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034142)

<a id="sym-1035466"></a>

## UViewportCameraSpeedMouseWheelInteraction::UpdateCameraSpeed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.h, строка 34 · prototype

```
UE_API void UViewportCameraSpeedMouseWheelInteraction::UpdateCameraSpeed(float InUpdateFactor) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034143)

Комментарий исходника

```
Increments the current camera speed using the specified change factor, e.g. Speed += Speed * UpdateFactor
@param InUpdateFactor positive or negative factor
```

<a id="sym-1035467"></a>

## UViewportCameraTranslateInteraction::UViewportCameraTranslateInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 27 · prototype

```
UE_API UViewportCameraTranslateInteraction::UViewportCameraTranslateInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034145)

<a id="sym-1035468"></a>

## UViewportCameraTranslateInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 30 · function

```
void UViewportCameraTranslateInteraction::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1035469"></a>

## UViewportCameraTranslateInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 31 · function

```
void UViewportCameraTranslateInteraction::OnKeyReleased(const FKey & InKeyID)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1035470"></a>

## UViewportCameraTranslateInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 32 · prototype

```
UE_API void UViewportCameraTranslateInteraction::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034147)

<a id="sym-1035471"></a>

## UViewportCameraTranslateInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 36 · prototype

```
UE_API void UViewportCameraTranslateInteraction::Tick(float InDeltaTime) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034148)

Комментарий исходника

```
~ Begin UViewportInteraction
```

<a id="sym-1035472"></a>

## UViewportCameraTranslateInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 41 · prototype

```
UE_API void UViewportCameraTranslateInteraction::OnCommandChordChanged()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034150)

Комментарий исходника

```
~ Begin UViewportInteractionBase
```

<a id="sym-1035473"></a>

## UViewportCameraTranslateInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 42 · prototype

```
UE_API TArray<TSharedPtr<FUICommandInfo>> UViewportCameraTranslateInteraction::GetCommands() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034151)

<a id="sym-1035474"></a>

## UViewportCameraTranslateInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCameraTranslateInteraction.h, строка 45 · prototype

```
UE_API TArray<FKey> UViewportCameraTranslateInteraction::GetKeys() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034149)

<a id="sym-1035475"></a>

## UViewportClickInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 36 · prototype

```
UE_API void UViewportClickInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034152)

<a id="sym-1035476"></a>

## UViewportClickInteraction::IsHitByClick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 39 · prototype

```
UE_API FInputRayHit UViewportClickInteraction::IsHitByClick(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034154)

Комментарий исходника

```
~Begin IViewportClickBehaviorTarget
```

<a id="sym-1035477"></a>

## UViewportClickInteraction::OnClickDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 40 · prototype

```
UE_API void UViewportClickInteraction::OnClickDown(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034155)

<a id="sym-1035478"></a>

## UViewportClickInteraction::OnClickUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 41 · prototype

```
UE_API void UViewportClickInteraction::OnClickUp(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034159)

<a id="sym-1035479"></a>

## UViewportClickInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 42 · prototype

```
UE_API void UViewportClickInteraction::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034160)

<a id="sym-1035480"></a>

## UViewportClickInteraction::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 44 · prototype

```
UE_API void UViewportClickInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034156)

<a id="sym-1035481"></a>

## UViewportClickInteraction::BuildBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 48 · prototype

```
UE_API void UViewportClickInteraction::BuildBehaviors()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034153)

<a id="sym-1035482"></a>

## UViewportClickInteraction::GetHitProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 50 · prototype

```
UE_API HHitProxy * UViewportClickInteraction::GetHitProxy(const FInputDeviceRay & InClickPos) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034158)

<a id="sym-1035483"></a>

## UViewportClickInteraction::ProcessClick_Internal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportClickInteraction.h, строка 53 · function

```
void UViewportClickInteraction::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1035484"></a>

## UViewportCommandsInteraction::UViewportCommandsInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 24 · prototype

```
UE_API UViewportCommandsInteraction::UViewportCommandsInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034161)

<a id="sym-1035485"></a>

## UViewportCommandsInteraction::SetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 29 · prototype

```
UE_API void UViewportCommandsInteraction::SetCommands(const TSharedPtr<FUICommandList> & InEditorCommandList,const TArray<TSharedPtr<FUICommandInfo>> & InCommands)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034163)

Комментарий исходника

```
Sets which commands will be handled by this Command Interaction
```

<a id="sym-1035486"></a>

## UViewportCommandsInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 32 · prototype

```
UE_API void UViewportCommandsInteraction::OnKeyPressed(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034164)

Комментарий исходника

```
~ Begin IKeyInputBehaviorTarget
```

<a id="sym-1035487"></a>

## UViewportCommandsInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 33 · prototype

```
UE_API void UViewportCommandsInteraction::OnKeyReleased(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034165)

<a id="sym-1035488"></a>

## UViewportCommandsInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 41 · prototype

```
UE_API void UViewportCommandsInteraction::OnCommandChordChanged()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034166)

Комментарий исходника

```
~ Begin UViewportInteractionBase
```

<a id="sym-1035489"></a>

## UViewportCommandsInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 42 · prototype

```
UE_API TArray<TSharedPtr<FUICommandInfo>> UViewportCommandsInteraction::GetCommands() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034167)

<a id="sym-1035490"></a>

## UViewportCommandsInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 46 · prototype

```
UE_API TArray<FKey> UViewportCommandsInteraction::GetKeys()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034168)

<a id="sym-1035491"></a>

## UViewportCommandsInteraction::ExecuteCommand

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 48 · prototype

```
UE_API void UViewportCommandsInteraction::ExecuteCommand(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034169)

<a id="sym-1035492"></a>

## UViewportCommandsInteraction::MatchesCommandKey

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 49 · prototype

```
UE_API bool UViewportCommandsInteraction::MatchesCommandKey(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKey & InKeyID) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034170)

<a id="sym-1035493"></a>

## UViewportCommandsInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportCommandsInteraction.h, строка 51 · prototype

```
UE_API bool UViewportCommandsInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034171)

<a id="sym-1035494"></a>

## UViewportDollyInteraction::UViewportDollyInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDollyInteraction.h, строка 17 · prototype

```
UE_API UViewportDollyInteraction::UViewportDollyInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034172)

<a id="sym-1035495"></a>

## UViewportDollyInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDollyInteraction.h, строка 19 · prototype

```
UE_API void UViewportDollyInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034174)

<a id="sym-1035496"></a>

## UViewportDollyInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDollyInteraction.h, строка 20 · prototype

```
UE_API void UViewportDollyInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034175)

<a id="sym-1035497"></a>

## UViewportDollyInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDollyInteraction.h, строка 21 · prototype

```
UE_API void UViewportDollyInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034176)

<a id="sym-1035498"></a>

## UViewportDollyInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDollyInteraction.h, строка 22 · prototype

```
UE_API bool UViewportDollyInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034173)

<a id="sym-1035499"></a>

## UViewportDollyInteraction::GetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDollyInteraction.h, строка 27 · prototype

```
const UE::Editor::ViewportInteractions::FButtonBindings & UViewportDollyInteraction::GetBindings() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034177)

<a id="sym-1035500"></a>

## UViewportDragInteraction::UViewportDragInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 29 · prototype

```
UE_API UViewportDragInteraction::UViewportDragInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034178)

<a id="sym-1035501"></a>

## UViewportDragInteraction::IsActive

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 31 · function

```
UE_API bool UViewportDragInteraction::IsActive() const
```

AST · строки 31–31

```
31 Возвращает bIsDragging
```

<a id="sym-1035502"></a>

## UViewportDragInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 34 · prototype

```
UE_API FInputRayHit UViewportDragInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034179)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1035503"></a>

## UViewportDragInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 35 · prototype

```
UE_API void UViewportDragInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034180)

<a id="sym-1035504"></a>

## UViewportDragInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 36 · prototype

```
UE_API void UViewportDragInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034181)

<a id="sym-1035505"></a>

## UViewportDragInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 37 · prototype

```
UE_API void UViewportDragInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034182)

<a id="sym-1035506"></a>

## UViewportDragInteraction::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 38 · function

```
void UViewportDragInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1035507"></a>

## UViewportDragInteraction::OnEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 39 · prototype

```
UE_API void UViewportDragInteraction::OnEndCapture(EEndCaptureReason InReason)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034183)

<a id="sym-1035508"></a>

## UViewportDragInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 42 · function

```
void UViewportDragInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1035509"></a>

## UViewportDragInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportDragInteraction.h, строка 46 · function

```
bool UViewportDragInteraction::CanBeActivated() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает IsEnabled()
```

<a id="sym-1035510"></a>

## UViewportFOVInteraction::UViewportFOVInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 25 · prototype

```
UE_API UViewportFOVInteraction::UViewportFOVInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034184)

<a id="sym-1035511"></a>

## UViewportFOVInteraction::BeginDestroy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 26 · prototype

```
UE_API void UViewportFOVInteraction::BeginDestroy()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034186)

<a id="sym-1035512"></a>

## UViewportFOVInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 29 · prototype

```
UE_API void UViewportFOVInteraction::OnKeyPressed(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034187)

Комментарий исходника

```
~ Begin IKeyInputBehaviorTarget
```

<a id="sym-1035513"></a>

## UViewportFOVInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 30 · prototype

```
UE_API void UViewportFOVInteraction::OnKeyReleased(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034188)

<a id="sym-1035514"></a>

## UViewportFOVInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 31 · prototype

```
UE_API void UViewportFOVInteraction::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034189)

<a id="sym-1035515"></a>

## UViewportFOVInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 35 · prototype

```
UE_API void UViewportFOVInteraction::Tick(float InDeltaTime) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034190)

Комментарий исходника

```
~ Begin UViewportInteraction
```

<a id="sym-1035516"></a>

## UViewportFOVInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 36 · prototype

```
UE_API void UViewportFOVInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034191)

<a id="sym-1035517"></a>

## UViewportFOVInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 41 · prototype

```
UE_API void UViewportFOVInteraction::OnCommandChordChanged()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034195)

Комментарий исходника

```
~ Begin UViewportInteractionBase
```

<a id="sym-1035518"></a>

## UViewportFOVInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 42 · prototype

```
UE_API TArray<TSharedPtr<FUICommandInfo>> UViewportFOVInteraction::GetCommands() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034196)

<a id="sym-1035519"></a>

## UViewportFOVInteraction::UpdateKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 45 · prototype

```
UE_API void UViewportFOVInteraction::UpdateKeyState(const FKey & InKeyID,bool bInIsPressed)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034192)

<a id="sym-1035520"></a>

## UViewportFOVInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 46 · prototype

```
UE_API TArray<FKey> UViewportFOVInteraction::GetKeys() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034193)

<a id="sym-1035521"></a>

## UViewportFOVInteraction::GetNumpadKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 47 · prototype

```
UE_API TArray<FKey> UViewportFOVInteraction::GetNumpadKeys() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034194)

<a id="sym-1035522"></a>

## UViewportFOVInteraction::OnMouseLookingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 50 · prototype

```
UE_API void UViewportFOVInteraction::OnMouseLookingChanged(bool bInIsMouseLooking)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034197)

<a id="sym-1035523"></a>

## UViewportFOVInteraction::ResetImpulse

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportFOVInteraction.h, строка 51 · prototype

```
UE_API void UViewportFOVInteraction::ResetImpulse()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034198)

<a id="sym-1035524"></a>

## UViewportInteraction::UViewportInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 107 · prototype

```
UE_API UViewportInteraction::UViewportInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034199)

<a id="sym-1035525"></a>

## UViewportInteraction::IsShiftDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 109 · prototype

```
UE_API bool UViewportInteraction::IsShiftDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034200)

<a id="sym-1035526"></a>

## UViewportInteraction::IsAltDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 110 · prototype

```
UE_API bool UViewportInteraction::IsAltDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034201)

<a id="sym-1035527"></a>

## UViewportInteraction::IsCtrlDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 111 · prototype

```
UE_API bool UViewportInteraction::IsCtrlDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034202)

<a id="sym-1035528"></a>

## UViewportInteraction::IsLeftMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 113 · prototype

```
UE_API bool UViewportInteraction::IsLeftMouseButtonDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034203)

<a id="sym-1035529"></a>

## UViewportInteraction::IsMiddleMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 114 · prototype

```
UE_API bool UViewportInteraction::IsMiddleMouseButtonDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034204)

<a id="sym-1035530"></a>

## UViewportInteraction::IsRightMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 115 · prototype

```
UE_API bool UViewportInteraction::IsRightMouseButtonDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034205)

<a id="sym-1035531"></a>

## UViewportInteraction::IsAnyMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 117 · prototype

```
UE_API bool UViewportInteraction::IsAnyMouseButtonDown() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034206)

<a id="sym-1035532"></a>

## UViewportInteraction::IsMouseLooking

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 119 · prototype

```
UE_API bool UViewportInteraction::IsMouseLooking() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034207)

<a id="sym-1035533"></a>

## UViewportInteraction::SetEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 121 · prototype

```
UE_API void UViewportInteraction::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034208)

<a id="sym-1035534"></a>

## UViewportInteraction::IsEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 122 · prototype

```
UE_API bool UViewportInteraction::IsEnabled() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034209)

<a id="sym-1035535"></a>

## UViewportInteraction::IsActive

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 124 · function

```
bool UViewportInteraction::IsActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1035536"></a>

## UViewportInteraction::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 127 · function

```
void UViewportInteraction::Shutdown()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1035537"></a>

## UViewportInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 130 · function

```
void UViewportInteraction::Tick(float InDeltaTime) const
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1035538"></a>

## UViewportInteraction::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 133 · function

```
void UViewportInteraction::Render(IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1035539"></a>

## UViewportInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 136 · function

```
void UViewportInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1035540"></a>

## UViewportInteraction::GetInputBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 138 · function

```
TArray<TObjectPtr<UInputBehavior>> UViewportInteraction::GetInputBehaviors()
```

AST · строки 138–141

```
140 Возвращает InputBehaviors
```

<a id="sym-1035541"></a>

## UViewportInteraction::GetInteractionName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 143 · prototype

```
UE_API FName UViewportInteraction::GetInteractionName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034210)

<a id="sym-1035542"></a>

## UViewportInteraction::GetInteractionGroups

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 148 · prototype

```
UE_API const TArray<FName> & UViewportInteraction::GetInteractionGroups() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034211)

Комментарий исходника

```
The Groups this interaction belongs to, if any
```

<a id="sym-1035543"></a>

## UViewportInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 153 · prototype

```
UE_API void UViewportInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034212)

Комментарий исходника

```
Initialization code which can be expanded by derived classes
```

<a id="sym-1035544"></a>

## UViewportInteraction::GetViewportInteractionsBehaviorSource

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 155 · prototype

```
UE_API UViewportInteractionsBehaviorSource * UViewportInteraction::GetViewportInteractionsBehaviorSource() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034213)

<a id="sym-1035545"></a>

## UViewportInteraction::BeginDestroy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 158 · prototype

```
UE_API void UViewportInteraction::BeginDestroy()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034214)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-1035546"></a>

## UViewportInteraction::IsCurrentModeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 166 · prototype

```
bool UViewportInteraction::IsCurrentModeSupported(const FEditorModeTools * InModeTools) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034222)

Комментарий исходника

```
Checks if the provided Mode is supported by this interaction.
Used to know whether this interaction should be added or not to the current Mode.
Should be called on the class CDO to avoid instantiating interactions which might not be used.
```

<a id="sym-1035547"></a>

## UViewportInteraction::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 169 · prototype

```
UE_API FEditorModeTools * UViewportInteraction::GetModeTools() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034215)

<a id="sym-1035548"></a>

## UViewportInteraction::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 170 · prototype

```
UE_API FEditorViewportClient * UViewportInteraction::GetEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034216)

<a id="sym-1035549"></a>

## UViewportInteraction::SetMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 172 · prototype

```
UE_API void UViewportInteraction::SetMouseCursorOverride(EMouseCursor::Type InMouseCursor)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034217)

<a id="sym-1035550"></a>

## UViewportInteraction::ClearMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 173 · prototype

```
UE_API void UViewportInteraction::ClearMouseCursorOverride()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034218)

<a id="sym-1035551"></a>

## UViewportInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 178 · function

```
void UViewportInteraction::OnCommandChordChanged()
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-1035552"></a>

## UViewportInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 186 · function

```
TArray<TSharedPtr<FUICommandInfo>> UViewportInteraction::GetCommands() const
```

AST · строки 186–189

```
188 Возвращает {}
```

<a id="sym-1035553"></a>

## UViewportInteraction::RegisterInputBehavior

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 191 · prototype

```
UE_API void UViewportInteraction::RegisterInputBehavior(UInputBehavior * InBehavior)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034220)

<a id="sym-1035554"></a>

## UViewportInteraction::RegisterInputBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 192 · prototype

```
UE_API void UViewportInteraction::RegisterInputBehaviors(TArray<UInputBehavior * > InBehaviors)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034221)

<a id="sym-1035555"></a>

## UViewportInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 194 · function

```
TArray<FEditorModeID> UViewportInteraction::GetUnsupportedModes() const
```

AST · строки 194–194

```
194 Возвращает {}
```

<a id="sym-1035556"></a>

## UViewportInteraction::OnUserDefinedChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteraction.h, строка 213 · prototype

```
UE_API void UViewportInteraction::OnUserDefinedChordChanged(const FUICommandInfo & InCommandInfo)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034219)

<a id="sym-1035557"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::FButtonBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 22 · function

```
UE::Editor::ViewportInteractions::FButtonBinding::FButtonBinding(const FKey & InButton)
```

AST · строки 22–25

```
23 Инициализирует — : Chord(InButton) , Command(nullptr)
25 Пустое тело функции.
```

<a id="sym-1035558"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::FButtonBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 27 · function

```
UE::Editor::ViewportInteractions::FButtonBinding::FButtonBinding(const TSharedPtr<FUICommandInfo> & InCommand)
```

AST · строки 27–30

```
28 Инициализирует — : Chord() , Command(InCommand)
30 Пустое тело функции.
```

<a id="sym-1035559"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::FButtonBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 32 · prototype

```
UE::Editor::ViewportInteractions::FButtonBinding::FButtonBinding(const FButtonBinding & InBinding)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035560"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::TriggersStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 45 · function

```
FButtonBinding & UE::Editor::ViewportInteractions::FButtonBinding::TriggersStart(bool bTriggers=true)
```

Границы Ctags · строки 45–49

```
47 Записывает в bTriggersStart значение bTriggers
48 Возвращает *this
```

<a id="sym-1035561"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::Required

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 51 · function

```
FButtonBinding & UE::Editor::ViewportInteractions::FButtonBinding::Required(bool bRequired=true)
```

Границы Ctags · строки 51–56

```
53 Записывает в bRequiredToContinue значение bRequired
54 Записывает в bRequiredToStart значение bRequired
55 Возвращает *this
```

<a id="sym-1035562"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::RequiredToStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 58 · function

```
FButtonBinding & UE::Editor::ViewportInteractions::FButtonBinding::RequiredToStart(bool bRequired=true)
```

Границы Ctags · строки 58–62

```
60 Записывает в bRequiredToStart значение bRequired
61 Возвращает *this
```

<a id="sym-1035563"></a>

## UE::Editor::ViewportInteractions::FButtonBinding::RequiredToContinue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 64 · function

```
FButtonBinding & UE::Editor::ViewportInteractions::FButtonBinding::RequiredToContinue(bool bRequired=true)
```

Границы Ctags · строки 64–68

```
66 Записывает в bRequiredToContinue значение bRequired
67 Возвращает *this
```

<a id="sym-1035564"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 74 · prototype

```
UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035565"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 75 · prototype

```
UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings(const FButtonBindings & OtherBindings)
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035566"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 76 · prototype

```
UE::Editor::ViewportInteractions::FButtonBindings::FButtonBindings(const TArray<FButtonBinding> & InBindings)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032380)

<a id="sym-1035567"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::GetBindingComplexity

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 81 · prototype

```
int32 UE::Editor::ViewportInteractions::FButtonBindings::GetBindingComplexity(EInputStage Stage,const FInputDeviceState & InputDeviceState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032382)

<a id="sym-1035568"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::DidAnyBindingStateChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 82 · prototype

```
bool UE::Editor::ViewportInteractions::FButtonBindings::DidAnyBindingStateChange(const FInputDeviceState & InputDeviceState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032383)

<a id="sym-1035569"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::ProcessBinding

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 85 · prototype

```
void UE::Editor::ViewportInteractions::FButtonBindings::ProcessBinding(EInputStage Stage,const FInputDeviceState & InputDeviceState,const FButtonBinding & Binding,int32 & OutComplexity,bool & bOutTrigger)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032384)

<a id="sym-1035570"></a>

## UE::Editor::ViewportInteractions::FButtonBindings::ProcessBindingChord

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionBindings.h, строка 86 · prototype

```
void UE::Editor::ViewportInteractions::FButtonBindings::ProcessBindingChord(EInputStage Stage,const FInputDeviceState & InputDeviceState,const FButtonBinding & Binding,const FInputChord & Chord,int32 & OutComplexity,bool & bOutTrigger)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032385)

<a id="sym-1035571"></a>

## UE::Editor::ViewportInteractions::DECLARE_MULTICAST_DELEGATE

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 30 · prototype

```
UE::Editor::ViewportInteractions::DECLARE_MULTICAST_DELEGATE(FOnEditorViewportInteractionsToggleDelegate)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorViewportInteractionsToggleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1035572"></a>

## UE::Editor::ViewportInteractions::IsVerbose

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 40 · prototype

```
UE_API bool UE::Editor::ViewportInteractions::IsVerbose()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034226)

Комментарий исходника

```
Helps hiding unwanted logs. For testing.
```

<a id="sym-1035573"></a>

## UE::Editor::ViewportInteractions::ToggleEditorViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 45 · prototype

```
UE_API void UE::Editor::ViewportInteractions::ToggleEditorViewportInteractions(bool bInEnable)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034227)

Комментарий исходника

```
Toggles ITF Viewport Interactions On/Off
```

<a id="sym-1035574"></a>

## UE::Editor::ViewportInteractions::OnEditorViewportInteractionsActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 47 · prototype

```
UE_API FOnEditorViewportInteractionsToggleDelegate & UE::Editor::ViewportInteractions::OnEditorViewportInteractionsActivated()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034228)

<a id="sym-1035575"></a>

## UE::Editor::ViewportInteractions::OnEditorViewportInteractionsDeactivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 48 · prototype

```
UE_API FOnEditorViewportInteractionsToggleDelegate & UE::Editor::ViewportInteractions::OnEditorViewportInteractionsDeactivated()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034229)

<a id="sym-1035576"></a>

## UE::Editor::ViewportInteractions::CommandMatchesKey

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 53 · prototype

```
bool UE::Editor::ViewportInteractions::CommandMatchesKey(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034230)

Комментарий исходника

```
Checks whether the specified Command should be triggered by the specified Key
```

<a id="sym-1035577"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 57 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogITFViewportInteractions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1035578"></a>

## UViewportInteractionsBehaviorSource::GetInputBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 90 · function

```
const UInputBehaviorSet * UViewportInteractionsBehaviorSource::GetInputBehaviors() const
```

AST · строки 90–93

```
92 Возвращает BehaviorSet
```

<a id="sym-1035579"></a>

## UViewportInteractionsBehaviorSource::OnUpdateModifierState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 97 · prototype

```
void UViewportInteractionsBehaviorSource::OnUpdateModifierState(int InModifierID,bool bInIsOn)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034232)

Комментарий исходника

```
~ Begin IModifierToggleBehaviorTarget
```

<a id="sym-1035580"></a>

## UViewportInteractionsBehaviorSource::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 98 · prototype

```
void UViewportInteractionsBehaviorSource::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034233)

<a id="sym-1035581"></a>

## UViewportInteractionsBehaviorSource::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 104 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::Initialize(UEditorInteractiveToolsContext * InInteractiveToolsContext)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034234)

Комментарий исходника

```
Will initialize the required behaviors and the Behavior Set
```

<a id="sym-1035582"></a>

## UViewportInteractionsBehaviorSource::RegisterBehaviorSources

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 109 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::RegisterBehaviorSources()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034238)

Комментарий исходника

```
Register this Input Behavior Source to the InputRouter
```

<a id="sym-1035583"></a>

## UViewportInteractionsBehaviorSource::DeregisterBehaviorSources

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 114 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::DeregisterBehaviorSources()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034239)

Комментарий исходника

```
Deregister this Input Behavior Source from the InputRouter
```

<a id="sym-1035584"></a>

## UViewportInteractionsBehaviorSource::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 119 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034240)

Комментарий исходника

```
Call Tick on those Viewport Interactions which require it (e.g. Camera Mover)
```

<a id="sym-1035585"></a>

## UViewportInteractionsBehaviorSource::RenderTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 124 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::RenderTools(IToolsContextRenderAPI * InRenderAPI) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034241)

Комментарий исходника

```
Renders the active tool on the specified View/World
```

<a id="sym-1035586"></a>

## UViewportInteractionsBehaviorSource::DrawTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 129 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::DrawTools(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034242)

Комментарий исходника

```
Draws the active tool on the specified View/Canvas
```

<a id="sym-1035587"></a>

## UViewportInteractionsBehaviorSource::AddInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 134 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::AddInteractions(const TArray<const UClass * > & InInteractions,bool bInReregister=false)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034243)

Комментарий исходника

```
Add the specified interactions to this Behavior Source
```

<a id="sym-1035588"></a>

## UViewportInteractionsBehaviorSource::AddInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 139 · prototype

```
UE_API UViewportInteraction * UViewportInteractionsBehaviorSource::AddInteraction(const UClass * InInteractionClass,bool bInReregister=false)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034244)

Комментарий исходника

```
Add the specified interaction to this Behavior Source
```

<a id="sym-1035589"></a>

## UViewportInteractionsBehaviorSource::FindInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 144 · prototype

```
UE_API UViewportInteraction * UViewportInteractionsBehaviorSource::FindInteraction(const UClass * InInteractionClass) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034245)

Комментарий исходника

```
Finds an interaction with a given class if one exists
```

<a id="sym-1035590"></a>

## UViewportInteractionsBehaviorSource::FindInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 149 · prototype

```
UE_API UViewportInteraction * UViewportInteractionsBehaviorSource::FindInteraction(const FName & InName) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034246)

Комментарий исходника

```
Finds an interaction with a given name if one exists
```

<a id="sym-1035591"></a>

## UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 154 · prototype

```
UE_API bool UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupEnabled(const FName & InName) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034247)

Комментарий исходника

```
Returns true if any interaction in the given group is enabled. An enabled interaction can potentially take action.
```

<a id="sym-1035592"></a>

## UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupActive

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 159 · prototype

```
UE_API bool UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupActive(const FName & InName) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034248)

Комментарий исходника

```
Returns true if any interaction in the given group is active. An active interaction is currently taking action.
```

<a id="sym-1035593"></a>

## UViewportInteractionsBehaviorSource::RemoveInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 164 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::RemoveInteraction(const FName InInteractionName,bool bInReregister=false)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034249)

Комментарий исходника

```
Removes the specified interaction from the active ones.
```

<a id="sym-1035594"></a>

## UViewportInteractionsBehaviorSource::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 170 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::Reset()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034250)

Комментарий исходника

```
De-registers behaviors, removes viewport interactions.
Behaviors added by Initialize will be kept around.
```

<a id="sym-1035595"></a>

## UViewportInteractionsBehaviorSource::GetTypedViewportInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 176 · function

```
T * UViewportInteractionsBehaviorSource::GetTypedViewportInteraction() const
```

AST · строки 176–191

```
178 Объявляет — T* Ret = nullptr;
179 Перебор — for (const TPair<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
181   Если (UViewportInteraction* Interaction = Pair.Value)
183     Если (Interaction->IsA<T>())
185       Записывает в Ret значение Cast<T>(Interaction)
190 Возвращает Ret
```

<a id="sym-1035596"></a>

## UViewportInteractionsBehaviorSource::GetTypedViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 197 · function

```
TArray<T * > UViewportInteractionsBehaviorSource::GetTypedViewportInteractions() const
```

AST · строки 197–213

```
199 Объявляет — TArray<T*> Return;
201 Перебор — for (const TPair<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
203   Если (UViewportInteraction* Interaction = Pair.Value)
205     Если (Interaction->IsA<T>())
207       Вызывает Return.AddUnique(Cast<T>(Interaction))
212 Возвращает Return
```

<a id="sym-1035597"></a>

## UViewportInteractionsBehaviorSource::SetMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 218 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::SetMouseCursorOverride(EMouseCursor::Type InMouseCursor)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034251)

Комментарий исходника

```
Sets current mouse cursor override
```

<a id="sym-1035598"></a>

## UViewportInteractionsBehaviorSource::ClearMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 220 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::ClearMouseCursorOverride()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034252)

<a id="sym-1035599"></a>

## UViewportInteractionsBehaviorSource::AddInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 227 · function

```
T * UViewportInteractionsBehaviorSource::AddInteraction(bool bInReregister=false)
```

AST · строки 227–230

```
229 Возвращает static_cast<T*>(AddInteraction(T::StaticClass(), bInReregister))
```

<a id="sym-1035600"></a>

## UViewportInteractionsBehaviorSource::IsShiftDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 232 · function

```
bool UViewportInteractionsBehaviorSource::IsShiftDown() const
```

AST · строки 232–235

```
234 Возвращает bIsShiftDown
```

<a id="sym-1035601"></a>

## UViewportInteractionsBehaviorSource::IsAltDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 237 · function

```
bool UViewportInteractionsBehaviorSource::IsAltDown() const
```

AST · строки 237–240

```
239 Возвращает bIsAltDown
```

<a id="sym-1035602"></a>

## UViewportInteractionsBehaviorSource::IsCtrlDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 242 · function

```
bool UViewportInteractionsBehaviorSource::IsCtrlDown() const
```

AST · строки 242–245

```
244 Возвращает bIsCtrlDown
```

<a id="sym-1035603"></a>

## UViewportInteractionsBehaviorSource::IsLeftMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 247 · function

```
bool UViewportInteractionsBehaviorSource::IsLeftMouseButtonDown() const
```

AST · строки 247–250

```
249 Возвращает bIsLeftMouseButtonDown
```

<a id="sym-1035604"></a>

## UViewportInteractionsBehaviorSource::IsMiddleMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 252 · function

```
bool UViewportInteractionsBehaviorSource::IsMiddleMouseButtonDown() const
```

AST · строки 252–255

```
254 Возвращает bIsMiddleMouseButtonDown
```

<a id="sym-1035605"></a>

## UViewportInteractionsBehaviorSource::IsRightMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 257 · function

```
bool UViewportInteractionsBehaviorSource::IsRightMouseButtonDown() const
```

AST · строки 257–260

```
259 Возвращает bIsRightMouseButtonDown
```

<a id="sym-1035606"></a>

## UViewportInteractionsBehaviorSource::IsMouseLooking

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 262 · prototype

```
UE_API bool UViewportInteractionsBehaviorSource::IsMouseLooking() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034256)

<a id="sym-1035607"></a>

## UViewportInteractionsBehaviorSource::SetIsMouseLooking

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 264 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::SetIsMouseLooking(bool bInIsLooking)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034257)

<a id="sym-1035608"></a>

## UViewportInteractionsBehaviorSource::HasCameraMoved

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 266 · function

```
bool UViewportInteractionsBehaviorSource::HasCameraMoved() const
```

AST · строки 266–269

```
268 Возвращает bCameraHasMoved
```

<a id="sym-1035609"></a>

## UViewportInteractionsBehaviorSource::SetCameraHasMoved

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 271 · prototype

```
void UViewportInteractionsBehaviorSource::SetCameraHasMoved(bool bInHasMoved)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034258)

<a id="sym-1035610"></a>

## UViewportInteractionsBehaviorSource::IsGizmoDragging

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 274 · function

```
bool UViewportInteractionsBehaviorSource::IsGizmoDragging() const
```

AST · строки 274–277

```
276 Возвращает bGizmoDragging
```

<a id="sym-1035611"></a>

## UViewportInteractionsBehaviorSource::GetEditorTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 280 · function

```
UEditorTransformGizmo * UViewportInteractionsBehaviorSource::GetEditorTransformGizmo() const
```

AST · строки 280–283

```
282 Возвращает TransformGizmo
```

<a id="sym-1035612"></a>

## UViewportInteractionsBehaviorSource::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 285 · prototype

```
FEditorModeTools * UViewportInteractionsBehaviorSource::GetModeTools() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034259)

<a id="sym-1035613"></a>

## UViewportInteractionsBehaviorSource::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 287 · prototype

```
UE_API FEditorViewportClient * UViewportInteractionsBehaviorSource::GetEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034260)

<a id="sym-1035614"></a>

## UViewportInteractionsBehaviorSource::GetHoveredEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 289 · prototype

```
UE_API FEditorViewportClient * UViewportInteractionsBehaviorSource::GetHoveredEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034261)

<a id="sym-1035615"></a>

## UViewportInteractionsBehaviorSource::OnMouseLookingStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 291 · function

```
FOnMouseLookingChanged & UViewportInteractionsBehaviorSource::OnMouseLookingStateChanged()
```

Границы Ctags · строки 291–294

```
293 Возвращает OnMouseLookingChangedDelegate
```

<a id="sym-1035616"></a>

## UViewportInteractionsBehaviorSource::OnAltKeyStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 296 · function

```
FOnModifierKeyChanged & UViewportInteractionsBehaviorSource::OnAltKeyStateChanged()
```

Границы Ctags · строки 296–299

```
298 Возвращает OnAltKeyStateChangedDelegate
```

<a id="sym-1035617"></a>

## UViewportInteractionsBehaviorSource::OnCtrlKeyStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 301 · function

```
FOnModifierKeyChanged & UViewportInteractionsBehaviorSource::OnCtrlKeyStateChanged()
```

Границы Ctags · строки 301–304

```
303 Возвращает OnCtrlKeyStateChangedDelegate
```

<a id="sym-1035618"></a>

## UViewportInteractionsBehaviorSource::OnShiftKeyStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 306 · function

```
FOnModifierKeyChanged & UViewportInteractionsBehaviorSource::OnShiftKeyStateChanged()
```

Границы Ctags · строки 306–309

```
308 Возвращает OnShiftKeyStateChangedDelegate
```

<a id="sym-1035619"></a>

## UViewportInteractionsBehaviorSource::SetUnsupportedViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 311 · prototype

```
UE_API void UViewportInteractionsBehaviorSource::SetUnsupportedViewportInteractions(const TArray<FName> & InUnsupportedInteractions)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034262)

<a id="sym-1035620"></a>

## UViewportInteractionsBehaviorSource::GetUnsupportedViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 313 · function

```
const TArray<FName> & UViewportInteractionsBehaviorSource::GetUnsupportedViewportInteractions() const
```

Границы Ctags · строки 313–316

```
315 Возвращает UnsupportedInteractions
```

<a id="sym-1035621"></a>

## UViewportInteractionsBehaviorSource::SetAltKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 342 · prototype

```
void UViewportInteractionsBehaviorSource::SetAltKeyState(bool bInDown)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034263)

<a id="sym-1035622"></a>

## UViewportInteractionsBehaviorSource::SetCtrlKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 343 · prototype

```
void UViewportInteractionsBehaviorSource::SetCtrlKeyState(bool bInDown)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034264)

<a id="sym-1035623"></a>

## UViewportInteractionsBehaviorSource::SetShiftKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 344 · prototype

```
void UViewportInteractionsBehaviorSource::SetShiftKeyState(bool bInDown)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034265)

<a id="sym-1035624"></a>

## UViewportInteractionsBehaviorSource::RegisterProxyDelegates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 346 · prototype

```
void UViewportInteractionsBehaviorSource::RegisterProxyDelegates()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034266)

<a id="sym-1035625"></a>

## UViewportInteractionsBehaviorSource::DeregisterProxyDelegates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 347 · prototype

```
void UViewportInteractionsBehaviorSource::DeregisterProxyDelegates()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034267)

<a id="sym-1035626"></a>

## UViewportInteractionsBehaviorSource::OnGizmoCreatedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 349 · prototype

```
void UViewportInteractionsBehaviorSource::OnGizmoCreatedDelegate(UTransformGizmo * InTransformGizmo)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034268)

<a id="sym-1035627"></a>

## UViewportInteractionsBehaviorSource::OnGizmoMovementBegin

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 350 · prototype

```
void UViewportInteractionsBehaviorSource::OnGizmoMovementBegin(UTransformProxy * InTransformProxy)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034269)

<a id="sym-1035628"></a>

## UViewportInteractionsBehaviorSource::OnGizmoMovementEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 351 · prototype

```
void UViewportInteractionsBehaviorSource::OnGizmoMovementEnd(UTransformProxy * InTransformProxy)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034270)

<a id="sym-1035629"></a>

## UViewportInteractionsBehaviorSource::GetCursorAPI

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 353 · prototype

```
UToolsContextCursorAPI * UViewportInteractionsBehaviorSource::GetCursorAPI()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034253)

<a id="sym-1035630"></a>

## UViewportInteractionsBehaviorSource::CacheCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 355 · prototype

```
void UViewportInteractionsBehaviorSource::CacheCursorPosition()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034254)

<a id="sym-1035631"></a>

## UViewportInteractionsBehaviorSource::RestoreCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsBehaviorSource.h, строка 356 · prototype

```
void UViewportInteractionsBehaviorSource::RestoreCursorPosition()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034255)

<a id="sym-1035632"></a>

## UE::Editor::ViewportInteractions::AddDefaultCameraMovementInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsUtilities.h, строка 16 · prototype

```
void UE::Editor::ViewportInteractions::AddDefaultCameraMovementInteractions(UViewportInteractionsBehaviorSource * InInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034271)

Комментарий исходника

```
Convenience function to add "standard" movement interactions to the specified Viewport Interactions Behavior Source
e.g. Movement, Rotation, View Angle, Orbit, Panning, FOV, etc
```

<a id="sym-1035633"></a>

## UE::Editor::ViewportInteractions::AddDefaultDragToolsInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportInteractionsUtilities.h, строка 18 · prototype

```
void UE::Editor::ViewportInteractions::AddDefaultDragToolsInteractions(UViewportInteractionsBehaviorSource * InInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034272)

<a id="sym-1035634"></a>

## UViewportLegacyClickInteraction::UViewportLegacyClickInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 21 · prototype

```
UViewportLegacyClickInteraction::UViewportLegacyClickInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034273)

<a id="sym-1035635"></a>

## UViewportLegacyClickInteraction::OnClickDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 23 · prototype

```
UE_API void UViewportLegacyClickInteraction::OnClickDown(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034275)

<a id="sym-1035636"></a>

## UViewportLegacyClickInteraction::BeginHoverSequenceHitTest

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 25 · prototype

```
UE_API FInputRayHit UViewportLegacyClickInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034276)

<a id="sym-1035637"></a>

## UViewportLegacyClickInteraction::OnBeginHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 26 · prototype

```
UE_API void UViewportLegacyClickInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034277)

<a id="sym-1035638"></a>

## UViewportLegacyClickInteraction::OnUpdateHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 27 · prototype

```
UE_API bool UViewportLegacyClickInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034278)

<a id="sym-1035639"></a>

## UViewportLegacyClickInteraction::OnEndHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 28 · prototype

```
UE_API void UViewportLegacyClickInteraction::OnEndHover()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034279)

<a id="sym-1035640"></a>

## UViewportLegacyClickInteraction::BuildBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 32 · prototype

```
void UViewportLegacyClickInteraction::BuildBehaviors()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034274)

<a id="sym-1035641"></a>

## UViewportLegacyClickInteraction::ProcessClick_Internal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportLegacyClickInteraction.h, строка 34 · prototype

```
void UViewportLegacyClickInteraction::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034280)

<a id="sym-1035642"></a>

## UViewportMoveYawInteraction::UViewportMoveYawInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportMoveYawInteraction.h, строка 23 · prototype

```
UE_API UViewportMoveYawInteraction::UViewportMoveYawInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034281)

<a id="sym-1035643"></a>

## UViewportMoveYawInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportMoveYawInteraction.h, строка 26 · prototype

```
UE_API void UViewportMoveYawInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034283)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1035644"></a>

## UViewportMoveYawInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportMoveYawInteraction.h, строка 27 · prototype

```
UE_API void UViewportMoveYawInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034284)

<a id="sym-1035645"></a>

## UViewportMoveYawInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportMoveYawInteraction.h, строка 31 · prototype

```
UE_API bool UViewportMoveYawInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034282)

Комментарий исходника

```
~ Begin UViewportDragInteraction
```

<a id="sym-1035646"></a>

## UViewportMoveYawInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportMoveYawInteraction.h, строка 32 · prototype

```
UE_API void UViewportMoveYawInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034285)

<a id="sym-1035647"></a>

## UViewportMoveYawInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportMoveYawInteraction.h, строка 36 · prototype

```
TArray<FEditorModeID> UViewportMoveYawInteraction::GetUnsupportedModes() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034286)

<a id="sym-1035648"></a>

## UViewportOrbitInteraction::UViewportOrbitInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrbitInteraction.h, строка 21 · prototype

```
UE_API UViewportOrbitInteraction::UViewportOrbitInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034287)

<a id="sym-1035649"></a>

## UViewportOrbitInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrbitInteraction.h, строка 24 · prototype

```
UE_API void UViewportOrbitInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034289)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1035650"></a>

## UViewportOrbitInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrbitInteraction.h, строка 25 · prototype

```
UE_API void UViewportOrbitInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034290)

<a id="sym-1035651"></a>

## UViewportOrbitInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrbitInteraction.h, строка 29 · prototype

```
UE_API bool UViewportOrbitInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034288)

Комментарий исходника

```
~ Begin UViewportDragInteraction
```

<a id="sym-1035652"></a>

## UViewportOrbitInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrbitInteraction.h, строка 30 · prototype

```
UE_API void UViewportOrbitInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034291)

<a id="sym-1035653"></a>

## UViewportOrbitInteraction::GetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrbitInteraction.h, строка 36 · prototype

```
const UE::Editor::ViewportInteractions::FButtonBindings & UViewportOrbitInteraction::GetBindings() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034292)

<a id="sym-1035654"></a>

## UViewportOrthoPanInteraction::UViewportOrthoPanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrthoPanInteraction.h, строка 20 · prototype

```
UE_API UViewportOrthoPanInteraction::UViewportOrthoPanInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034293)

<a id="sym-1035655"></a>

## UViewportOrthoPanInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrthoPanInteraction.h, строка 23 · prototype

```
UE_API bool UViewportOrthoPanInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034294)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1035656"></a>

## UViewportOrthoPanInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrthoPanInteraction.h, строка 24 · prototype

```
UE_API void UViewportOrthoPanInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034295)

<a id="sym-1035657"></a>

## UViewportOrthoPanInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrthoPanInteraction.h, строка 25 · prototype

```
UE_API void UViewportOrthoPanInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034296)

<a id="sym-1035658"></a>

## UViewportOrthoPanInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportOrthoPanInteraction.h, строка 29 · prototype

```
UE_API void UViewportOrthoPanInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034297)

Комментарий исходника

```
~ Begin UViewportDragInteraction
```

<a id="sym-1035659"></a>

## UViewportPanInteraction::UViewportPanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 22 · prototype

```
UE_API UViewportPanInteraction::UViewportPanInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034298)

<a id="sym-1035660"></a>

## UViewportPanInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 25 · prototype

```
UE_API void UViewportPanInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034300)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1035661"></a>

## UViewportPanInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 26 · prototype

```
UE_API void UViewportPanInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034301)

<a id="sym-1035662"></a>

## UViewportPanInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 30 · prototype

```
UE_API bool UViewportPanInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034299)

Комментарий исходника

```
~ Begin UViewportDragInteraction
```

<a id="sym-1035663"></a>

## UViewportPanInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 31 · prototype

```
UE_API void UViewportPanInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034302)

<a id="sym-1035664"></a>

## UViewportPanInteraction::PanCamera

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 35 · prototype

```
void UViewportPanInteraction::PanCamera(FEditorViewportClient & Client,float MouseDeltaX,float MouseDeltaY,bool bInvert,bool bUseWorldSpaceUp)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034303)

<a id="sym-1035665"></a>

## UViewportMovePanInteraction::UViewportMovePanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 47 · prototype

```
UE_API UViewportMovePanInteraction::UViewportMovePanInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034304)

<a id="sym-1035666"></a>

## UViewportMovePanInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 50 · prototype

```
void UViewportMovePanInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034305)

<a id="sym-1035667"></a>

## UViewportTrackpadPanInteraction::UViewportTrackpadPanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 62 · prototype

```
UE_API UViewportTrackpadPanInteraction::UViewportTrackpadPanInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034306)

<a id="sym-1035668"></a>

## UViewportTrackpadPanInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportPanInteraction.h, строка 64 · prototype

```
UE_API bool UViewportTrackpadPanInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034307)

<a id="sym-1035669"></a>

## UViewportSnapToggleInteraction::UViewportSnapToggleInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 25 · prototype

```
UE_API UViewportSnapToggleInteraction::UViewportSnapToggleInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034308)

<a id="sym-1035670"></a>

## UViewportSnapToggleInteraction::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 28 · prototype

```
UE_API void UViewportSnapToggleInteraction::Shutdown()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034310)

Комментарий исходника

```
~ Begin UViewportInteraction
```

<a id="sym-1035671"></a>

## UViewportSnapToggleInteraction::OnQuickToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 32 · prototype

```
UE_API void UViewportSnapToggleInteraction::OnQuickToggle(const FKey & InKey)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034311)

Комментарий исходника

```
~ Begin IQuickToggleBehaviorTarget
```

<a id="sym-1035672"></a>

## UViewportSnapToggleInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 36 · prototype

```
UE_API void UViewportSnapToggleInteraction::OnKeyPressed(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034312)

Комментарий исходника

```
~ Begin IKeyInputBehaviorTarget
```

<a id="sym-1035673"></a>

## UViewportSnapToggleInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 37 · prototype

```
UE_API void UViewportSnapToggleInteraction::OnKeyReleased(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034313)

<a id="sym-1035674"></a>

## UViewportSnapToggleInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 38 · prototype

```
UE_API void UViewportSnapToggleInteraction::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034314)

<a id="sym-1035675"></a>

## UViewportSnapToggleInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 43 · prototype

```
UE_API void UViewportSnapToggleInteraction::OnCommandChordChanged()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034315)

Комментарий исходника

```
~ Begin UViewportInteractionBase
```

<a id="sym-1035676"></a>

## UViewportSnapToggleInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 44 · prototype

```
UE_API TArray<TSharedPtr<FUICommandInfo>> UViewportSnapToggleInteraction::GetCommands() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034316)

<a id="sym-1035677"></a>

## UViewportSnapToggleInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 47 · prototype

```
UE_API TArray<FKey> UViewportSnapToggleInteraction::GetKeys() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034317)

<a id="sym-1035678"></a>

## UViewportSnapToggleInteraction::SetSurfaceSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 50 · prototype

```
void UViewportSnapToggleInteraction::SetSurfaceSnapping(bool bEnable)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034319)

<a id="sym-1035679"></a>

## UViewportSnapToggleInteraction::CanTemporaryDisableSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 51 · prototype

```
bool UViewportSnapToggleInteraction::CanTemporaryDisableSnapping()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034320)

<a id="sym-1035680"></a>

## UViewportSnapToggleInteraction::SetTRSSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 53 · prototype

```
void UViewportSnapToggleInteraction::SetTRSSnapping(bool bEnable) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034318)

<a id="sym-1035681"></a>

## UViewportSnapToggleInteraction::GetWidgetMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 54 · prototype

```
UE::Widget::EWidgetMode UViewportSnapToggleInteraction::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034321)

<a id="sym-1035682"></a>

## UViewportSnapToggleInteraction::CacheTRSSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 55 · prototype

```
void UViewportSnapToggleInteraction::CacheTRSSnapping()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034322)

<a id="sym-1035683"></a>

## UViewportSnapToggleInteraction::CacheSurfaceSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportSnapToggleInteraction.h, строка 56 · prototype

```
void UViewportSnapToggleInteraction::CacheSurfaceSnapping()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034323)

<a id="sym-1035684"></a>

## UViewportViewAngleInteraction::UViewportViewAngleInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportViewAngleInteraction.h, строка 21 · prototype

```
UE_API UViewportViewAngleInteraction::UViewportViewAngleInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034324)

<a id="sym-1035685"></a>

## UViewportViewAngleInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportViewAngleInteraction.h, строка 24 · prototype

```
UE_API bool UViewportViewAngleInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034325)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1035686"></a>

## UViewportViewAngleInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportViewAngleInteraction.h, строка 25 · prototype

```
UE_API void UViewportViewAngleInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034326)

<a id="sym-1035687"></a>

## UViewportViewAngleInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportViewAngleInteraction.h, строка 26 · prototype

```
UE_API void UViewportViewAngleInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034327)

<a id="sym-1035688"></a>

## UViewportViewAngleInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportViewAngleInteraction.h, строка 30 · prototype

```
UE_API void UViewportViewAngleInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034328)

Комментарий исходника

```
~ Begin UViewportDragInteraction
```

<a id="sym-1035689"></a>

## UViewportZoomInteraction::UViewportZoomInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 24 · prototype

```
UE_API UViewportZoomInteraction::UViewportZoomInteraction()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034329)

<a id="sym-1035690"></a>

## UViewportZoomInteraction::ShouldRespondToMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 27 · prototype

```
UE_API FInputRayHit UViewportZoomInteraction::ShouldRespondToMouseWheel(const FInputDeviceRay & InCurrentPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034336)

Комментарий исходника

```
~ Begin IMouseWheelBehaviorTarget
```

<a id="sym-1035691"></a>

## UViewportZoomInteraction::OnMouseWheelScrollUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 28 · prototype

```
UE_API void UViewportZoomInteraction::OnMouseWheelScrollUp(const FInputDeviceRay & InCurrentPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034337)

<a id="sym-1035692"></a>

## UViewportZoomInteraction::OnMouseWheelScrollDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 29 · prototype

```
UE_API void UViewportZoomInteraction::OnMouseWheelScrollDown(const FInputDeviceRay & InCurrentPos)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034338)

<a id="sym-1035693"></a>

## UViewportZoomInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 33 · prototype

```
UE_API void UViewportZoomInteraction::OnKeyPressed(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034339)

Комментарий исходника

```
~ Begin IKeyInputBehaviorTarget
```

<a id="sym-1035694"></a>

## UViewportZoomInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 34 · prototype

```
UE_API void UViewportZoomInteraction::OnKeyReleased(const FKey & InKeyID)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034340)

<a id="sym-1035695"></a>

## UViewportZoomInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 35 · prototype

```
UE_API void UViewportZoomInteraction::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034341)

<a id="sym-1035696"></a>

## UViewportZoomInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 39 · prototype

```
UE_API void UViewportZoomInteraction::Tick(float InDeltaTime) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034342)

Комментарий исходника

```
~ Begin UViewportInteractionBase
```

<a id="sym-1035697"></a>

## UViewportZoomInteraction::OrthographicZoom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 43 · prototype

```
UE_API void UViewportZoomInteraction::OrthographicZoom(bool bInZoomIn,float InZoomMultiplier=1.0f,bool bInForceZoomToCenter=false) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034343)

<a id="sym-1035698"></a>

## UViewportZoomInteraction::PerspectiveZoom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 44 · prototype

```
UE_API void UViewportZoomInteraction::PerspectiveZoom(bool bInZoomIn) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034344)

<a id="sym-1035699"></a>

## UViewportZoomInteraction::MouseWheelZoom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 45 · prototype

```
UE_API void UViewportZoomInteraction::MouseWheelZoom(bool bInZoomIn) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034345)

<a id="sym-1035700"></a>

## UViewportZoomInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 47 · prototype

```
UE_API void UViewportZoomInteraction::OnDragStart()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034346)

<a id="sym-1035701"></a>

## UViewportZoomInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 48 · prototype

```
UE_API void UViewportZoomInteraction::OnDragEnd()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034347)

<a id="sym-1035702"></a>

## UViewportZoomInteraction::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/ViewportInteractions/ViewportZoomInteraction.h, строка 49 · prototype

```
UE_API void UViewportZoomInteraction::OnClickDrag(const FVector2D & InDelta)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034348)

<a id="sym-1035703"></a>

## UActorFactoryProceduralFoliage::UActorFactoryProceduralFoliage

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.cpp, строка 36 · function

```
UActorFactoryProceduralFoliage::UActorFactoryProceduralFoliage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–42

```
37 Инициализирует — : Super(ObjectInitializer)
39 Записывает в DisplayName значение LOCTEXT("ProceduralFoliageDisplayName", "Procedural Foliage Volume")
40 Записывает в NewActorClass значение AProceduralFoliageVolume::StaticClass()
41 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-1035704"></a>

## UActorFactoryProceduralFoliage::PreSpawnActor

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.cpp, строка 44 · function

```
bool UActorFactoryProceduralFoliage::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

AST · строки 44–47

```
46 Возвращает GetDefault<UEditorExperimentalSettings>()->bProceduralFoliage
```

<a id="sym-1035705"></a>

## UActorFactoryProceduralFoliage::CanCreateActorFrom

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.cpp, строка 49 · function

```
bool UActorFactoryProceduralFoliage::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 49–58

```
51 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UProceduralFoliageSpawner::StaticClass()))
53   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoProceduralFoliageSpawner", "A valid ProceduralFoliageSpawner must be specified.")
54   Возвращает false
57 Возвращает true
```

<a id="sym-1035706"></a>

## UActorFactoryProceduralFoliage::PostSpawnActor

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.cpp, строка 60 · function

```
void UActorFactoryProceduralFoliage::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 60–78

```
62 Вызывает Super::PostSpawnActor(Asset, NewActor)
63 Объявляет — UProceduralFoliageSpawner* FoliageSpawner = CastChecked<UProceduralFoliageSpawner>(Asset);
65 Вызывает UE_LOGF(LogActorFactory, Log, "Actor Factory created %ls", *FoliageSpawner->GetName())
68 Объявляет — AProceduralFoliageVolume* PFV = CastChecked<AProceduralFoliageVolume>(NewActor);
69 Объявляет — UProceduralFoliageComponent* ProceduralComponent = PFV->ProceduralComponent;
70 Вызывает check(ProceduralComponent)
72 Вызывает ProceduralComponent->UnregisterComponent()
74 Записывает в ProceduralComponent->FoliageSpawner значение FoliageSpawner
77 Вызывает ProceduralComponent->RegisterComponent()
```

<a id="sym-1035707"></a>

## UActorFactoryProceduralFoliage::GetAssetFromActorInstance

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.cpp, строка 80 · function

```
UObject * UActorFactoryProceduralFoliage::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 80–89

```
82 Вызывает check(Instance->IsA(NewActorClass))
84 Объявляет — AProceduralFoliageVolume* PFV = CastChecked<AProceduralFoliageVolume>(Instance);
85 Объявляет — UProceduralFoliageComponent* ProceduralComponent = PFV->ProceduralComponent;
86 Вызывает check(ProceduralComponent)
88 Возвращает ProceduralComponent->FoliageSpawner
```

<a id="sym-1035708"></a>

## UActorFactoryProceduralFoliage::PreSpawnActor

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.h, строка 24 · prototype

```
bool UActorFactoryProceduralFoliage::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035704)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-1035709"></a>

## UActorFactoryProceduralFoliage::CanCreateActorFrom

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.h, строка 25 · prototype

```
bool UActorFactoryProceduralFoliage::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035705)

<a id="sym-1035710"></a>

## UActorFactoryProceduralFoliage::PostSpawnActor

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.h, строка 26 · prototype

```
void UActorFactoryProceduralFoliage::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035706)

<a id="sym-1035711"></a>

## UActorFactoryProceduralFoliage::GetAssetFromActorInstance

Source/Editor/FoliageEdit/Private/ActorFactoryProceduralFoliage.h, строка 27 · prototype

```
UObject * UActorFactoryProceduralFoliage::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035707)

<a id="sym-1035712"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 127 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFoliage,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1035713"></a>

## FEdModeFoliageSelectionUpdate::FEdModeFoliageSelectionUpdate

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 143 · function

```
FEdModeFoliageSelectionUpdate::FEdModeFoliageSelectionUpdate(FEdModeFoliage * InMode)
```

AST · строки 143–147

```
144 Инициализирует — : Mode(InMode)
146 Вызывает Mode->BeginSelectionUpdate()
```

<a id="sym-1035714"></a>

## FEdModeFoliageSelectionUpdate::~FEdModeFoliageSelectionUpdate

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 149 · function

```
FEdModeFoliageSelectionUpdate::~FEdModeFoliageSelectionUpdate()
```

Передаёт управление Mode->EndSelectionUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Mode->EndSelectionUpdate()
```

<a id="sym-1035715"></a>

## FFoliageMeshUIInfo::FFoliageMeshUIInfo

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 161 · function

```
FFoliageMeshUIInfo::FFoliageMeshUIInfo(UFoliageType * InSettings)
```

AST · строки 161–166

```
162 Инициализирует — : Settings(InSettings) , InstanceCountCurrentLevel(0) , InstanceCountTotal(0)
165 Пустое тело функции.
```

<a id="sym-1035716"></a>

## FFoliageMeshUIInfo::GetNameText

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 168 · function

```
FText FFoliageMeshUIInfo::GetNameText() const
```

AST · строки 168–173

```
171 Объявляет — FName DisplayFName = Settings->GetDisplayFName();
172 Возвращает FText::FromName(DisplayFName)
```

<a id="sym-1035717"></a>

## FFoliageInfoIterator::FFoliageInfoIterator

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 187 · function

```
FFoliageInfoIterator::FFoliageInfoIterator(UWorld * InWorld,const UFoliageType * InFoliageType)
```

AST · строки 187–207

```
188 Инициализирует — : FoliageType(InFoliageType) , CurrentInfo(nullptr) , ActorIterator(InWorld) , CurrentIFA(nullptr)
194 Если (!InFoliageType->IsAsset())
196   Объявляет — AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(FoliageType->GetOuter());
197   Если (IFA->GetLevel()->bIsVisible)
199     Записывает в CurrentIFA значение IFA
200     Записывает в CurrentInfo значение CurrentIFA->FindInfo(FoliageType)
203 Иначе
205   Вызывает UpdateCurrent()
```

<a id="sym-1035718"></a>

## FFoliageInfoIterator::operator ++

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 209 · function

```
void FFoliageInfoIterator::operator ++()
```

AST · строки 209–221

```
212 Если (!FoliageType->IsAsset() || !ActorIterator)
214   Записывает в CurrentIFA значение nullptr
215   Записывает в CurrentInfo значение nullptr
216   Завершает вызов без значения
219 Операция — ++ActorIterator
220 Вызывает UpdateCurrent()
```

<a id="sym-1035719"></a>

## FFoliageInfoIterator::operator *

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 223 · function

```
FFoliageInfo * FFoliageInfoIterator::operator *()
```

AST · строки 223–227

```
225 Вызывает check(CurrentInfo)
226 Возвращает CurrentInfo
```

<a id="sym-1035720"></a>

## FFoliageInfoIterator::operator bool

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 229 · function

```
FFoliageInfoIterator::operator bool() const
```

Результат определяет оператор != для левого операнда CurrentInfo и правого операнда nullptr.

Границы Ctags · строки 229–232

```
231 Возвращает CurrentInfo != nullptr
```

<a id="sym-1035721"></a>

## FFoliageInfoIterator::GetActor

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 234 · function

```
AInstancedFoliageActor * FFoliageInfoIterator::GetActor()
```

Границы Ctags · строки 234–237

```
236 Возвращает CurrentIFA
```

<a id="sym-1035722"></a>

## FFoliageInfoIterator::UpdateCurrent

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 240 · function

```
void FFoliageInfoIterator::UpdateCurrent()
```

AST · строки 240–255

```
242 Цикл с условием — while (ActorIterator)
244   Записывает в CurrentIFA значение *ActorIterator
245   Записывает в CurrentInfo значение CurrentIFA->FindInfo(FoliageType)
246   Если (CurrentInfo)
248     Завершает вызов без значения
250   Операция — ++ActorIterator
253 Записывает в CurrentInfo значение nullptr
254 Записывает в CurrentIFA значение nullptr
```

<a id="sym-1035723"></a>

## FFoliagePaintingGeometryFilter::operator () 

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 261 · function

```
bool FFoliagePaintingGeometryFilter::operator () (const UPrimitiveComponent * Component) const
```

AST · строки 261–282

```
263 Если (Component)
265   Объявляет — bool bFoliageOwned = Component->GetOwner() && FFoliageHelper::IsOwnedByFoliage(Component->GetOwner());
268   Объявляет — bool bAllowed = (bAllowLandscape && Component->IsA(ULandscapeHeightfieldCollisionComponent::StaticClass())) || (bAllowStaticMesh && Component->IsA(UStaticMeshComponent::StaticClass()) && !Component->IsA(UFoliageInstancedStaticMeshComponent::StaticClass()) && !bFoliageOwned) || (bAllowBSP && (Component->IsA(UBrushComponent::StaticClass()) || Component->IsA(UModelComponent::StaticClass()))) || (bAllowFoliage && (Component->IsA(UFoliageInstancedStaticMeshComponent::StaticClass()) || bFoliageOwned));
275   Обновляет bAllowed операцией &= с (bAllowTranslucent || !(Component->GetMaterial(0) && IsTranslucentBlendMode(*Component->GetMaterial(0))))
278   Возвращает bAllowed
281 Возвращает false
```

<a id="sym-1035724"></a>

## FEdModeFoliage::FEdModeFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 291 · function

```
FEdModeFoliage::FEdModeFoliage()
```

AST · строки 291–330

```
292 Инициализирует — : FEdMode() , bToolActive(false) , bCanAltDrag(false) , FoliageMeshListSortMode(EColumnSortMode::Ascending) , UpdateSelectionCounter(0) , bHasDeferredSelectionNotification(false) , bMoving(false) , bTracking(false)
302 Объявляет — UStaticMesh* StaticMesh = nullptr;
303 Записывает в BrushDefaultHighlightColor значение FColor::White
304 Если (!IsRunningCommandlet())
306   Объявляет — UMaterial* BrushMaterial = LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorLandscapeResources/FoliageBrushSphereMaterial.FoliageBrushSphereMaterial"), nullptr, LOAD_None, nullptr);
307   Записывает в BrushMID значение UMaterialInstanceDynamic::Create(BrushMaterial, GetTransientPackage())
308   Вызывает check(BrushMID != nullptr)
309   Объявляет — FLinearColor DefaultColor;
310   Вызывает BrushMID->GetVectorParameterDefaultValue(FoliageBrushHighlightColorParamName, DefaultColor)
311   Записывает в BrushDefaultHighlightColor значение DefaultColor.ToFColor(false)
312   Записывает в StaticMesh значение LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/EngineMeshes/Sphere.Sphere"), nullptr, LOAD_None, nullptr)
314 Записывает в BrushCurrentHighlightColor значение BrushDefaultHighlightColor
315 Записывает в SphereBrushComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage(), TEXT("SphereBrushComponent"))
316 Вызывает SphereBrushComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
317 Вызывает SphereBrushComponent->SetCollisionObjectType(ECC_WorldDynamic)
318 Вызывает SphereBrushComponent->SetStaticMesh(StaticMesh)
319 Вызывает SphereBrushComponent->SetMaterial(0, BrushMID)
320 Вызывает SphereBrushComponent->SetAbsolute(true, true, true)
321 Записывает в SphereBrushComponent->CastShadow значение false
323 Записывает в bBrushTraceValid значение false
324 Записывает в BrushLocation значение FVector::ZeroVector
327 Объявляет — FName OpacityParamName("OpacityAmount");
328 Вызывает BrushMID->GetScalarParameterValue(OpacityParamName, DefaultBrushOpacity)
```

<a id="sym-1035725"></a>

## FEdModeFoliage::BindCommands

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 332 · function

```
void FEdModeFoliage::BindCommands()
```

AST · строки 332–414

```
334 Объявляет — const FFoliageEditCommands& Commands = FFoliageEditCommands::Get();
336 Вызывает UICommandList->MapAction( Commands.IncreaseBrushSize, FExecuteAction::CreateRaw(this, &FEdModeFoliage::AdjustBrushRadius, 1.f), FCanExecuteAction::CreateRaw(this, &FEdModeFoliage::CurrentToolUsesBrush))
341 Вызывает UICommandList->MapAction( Commands.DecreaseBrushSize, FExecuteAction::CreateRaw(this, &FEdModeFoliage::AdjustBrushRadius, -1.f), FCanExecuteAction::CreateRaw(this, &FEdModeFoliage::CurrentToolUsesBrush))
346 Вызывает UICommandList->MapAction( Commands.IncreasePaintDensity, FExecuteAction::CreateRaw(this, &FEdModeFoliage::AdjustPaintDensity, 1.f), FCanExecuteAction::CreateRaw(this, &FEdModeFoliage::CurrentToolUsesBrush))
351 Вызывает UICommandList->MapAction( Commands.DecreasePaintDensity, FExecuteAction::CreateRaw(this, &FEdModeFoliage::AdjustPaintDensity, -1.f), FCanExecuteAction::CreateRaw(this, &FEdModeFoliage::CurrentToolUsesBrush))
356 Вызывает UICommandList->MapAction( Commands.IncreaseUnpaintDensity, FExecuteAction::CreateRaw(this, &FEdModeFoliage::AdjustUnpaintDensity, 1.f), FCanExecuteAction::CreateRaw(this, &FEdModeFoliage::CurrentToolUsesBrush))
361 Вызывает UICommandList->MapAction( Commands.DecreaseUnpaintDensity, FExecuteAction::CreateRaw(this, &FEdModeFoliage::AdjustUnpaintDensity, -1.f), FCanExecuteAction::CreateRaw(this, &FEdModeFoliage::CurrentToolUsesBrush))
366 Вызывает UICommandList->MapAction( Commands.SetPaint, FExecuteAction::CreateRaw(this, &FEdModeFoliage::OnSetPaint), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return UISettings.GetPaintToolSelected() && !UISettings.GetIsInSingleInstantiationMode(); }))
375 Вызывает UICommandList->MapAction( Commands.SetReapplySettings, FExecuteAction::CreateRaw(this, &FEdModeFoliage::OnSetReapplySettings), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return UISettings.GetReapplyToolSelected() && !UISettings.GetIsInSingleInstantiationMode(); }))
384 Вызывает UICommandList->MapAction( Commands.SetSelect, FExecuteAction::CreateRaw(this, &FEdModeFoliage::OnSetSelectInstance), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return UISettings.GetSelectToolSelected(); }))
393 Вызывает UICommandList->MapAction( Commands.SetLassoSelect, FExecuteAction::CreateRaw(this, &FEdModeFoliage::OnSetLasso), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return UISettings.GetLassoSelectToolSelected(); }))
402 Вызывает UICommandList->MapAction( Commands.SetPaintBucket, FExecuteAction::CreateRaw(this, &FEdModeFoliage::OnSetPaintFill), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return UISettings.GetPaintBucketToolSelected(); }))
411 Вызывает UICommandList->MapAction( Commands.ReflectSelectionInPalette, FExecuteAction::CreateSP(this, &FEdModeFoliage::OnReflectSelectionInPalette))
```

<a id="sym-1035726"></a>

## FEdModeFoliage::BindCommands::__anon77588ae70102

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 371 · function

```
FEdModeFoliage::BindCommands::__anon77588ae70102
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this]
372 Возвращает UISettings.GetPaintToolSelected() && !UISettings.GetIsInSingleInstantiationMode()
```

<a id="sym-1035727"></a>

## FEdModeFoliage::BindCommands::__anon77588ae70202

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 380 · function

```
FEdModeFoliage::BindCommands::__anon77588ae70202
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [this]
381 Возвращает UISettings.GetReapplyToolSelected() && !UISettings.GetIsInSingleInstantiationMode()
```

<a id="sym-1035728"></a>

## FEdModeFoliage::BindCommands::__anon77588ae70302

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 389 · function

```
FEdModeFoliage::BindCommands::__anon77588ae70302
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [this]
390 Возвращает UISettings.GetSelectToolSelected()
```

<a id="sym-1035729"></a>

## FEdModeFoliage::BindCommands::__anon77588ae70402

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 398 · function

```
FEdModeFoliage::BindCommands::__anon77588ae70402
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [this]
399 Возвращает UISettings.GetLassoSelectToolSelected()
```

<a id="sym-1035730"></a>

## FEdModeFoliage::BindCommands::__anon77588ae70502

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 407 · function

```
FEdModeFoliage::BindCommands::__anon77588ae70502
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [this]
408 Возвращает UISettings.GetPaintBucketToolSelected()
```

<a id="sym-1035731"></a>

## FEdModeFoliage::CurrentToolUsesBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 416 · function

```
bool FEdModeFoliage::CurrentToolUsesBrush() const
```

AST · строки 416–419

```
418 Возвращает UISettings.GetPaintToolSelected() || UISettings.GetReapplyToolSelected() || UISettings.GetLassoSelectToolSelected()
```

<a id="sym-1035732"></a>

## FEdModeFoliage::~FEdModeFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 422 · function

```
FEdModeFoliage::~FEdModeFoliage()
```

AST · строки 422–427

```
425 Вызывает UISettings.Save()
426 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
```

<a id="sym-1035733"></a>

## FEdModeFoliage::AddReferencedObjects

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 431 · function

```
void FEdModeFoliage::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 431–442

```
434 Вызывает FEdMode::AddReferencedObjects(Collector)
436 Вызывает Collector.AddReferencedObject(SphereBrushComponent)
438 Перебор — for (FFoliageMeshUIInfoPtr MeshUIInfo : FoliageMeshList)
440   Вызывает Collector.AddReferencedObject(MeshUIInfo->Settings)
```

<a id="sym-1035734"></a>

## FEdModeFoliage::Enter

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 445 · function

```
void FEdModeFoliage::Enter()
```

AST · строки 445–507

```
447 Вызывает FEdMode::Enter()
450 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FEdModeFoliage::OnObjectsReplaced)
451 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FEdModeFoliage::OnEndPIE)
455 Вызывает GEditor->SelectNone(true, true)
458 Вызывает UISettings.Load()
461 Вызывает FEditorDelegates::NewCurrentLevel.AddSP(this, &FEdModeFoliage::NotifyNewCurrentLevel)
462 Вызывает FWorldDelegates::LevelAddedToWorld.AddSP(this, &FEdModeFoliage::NotifyLevelAddedToWorld)
463 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddSP(this, &FEdModeFoliage::NotifyLevelRemovedFromWorld)
464 Вызывает AInstancedFoliageActor::SelectionChanged.AddSP(this, &FEdModeFoliage::NotifyActorSelectionChanged)
465 Вызывает AInstancedFoliageActor::InstanceCountChanged.AddSP(this, &FEdModeFoliage::OnInstanceCountUpdated)
467 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
468 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &FEdModeFoliage::NotifyAssetRemoved)
472 Объявляет — const bool bWantRealTime = true;
473 Вызывает ForceRealTimeViewports(bWantRealTime)
475 Если (!Toolkit.IsValid())
477   Записывает в Toolkit значение MakeShareable(new FFoliageEdModeToolkit)
478   Вызывает Toolkit->Init(Owner->GetToolkitHost())
480   Записывает в UICommandList значение Toolkit->GetToolkitCommands()
481   Вызывает BindCommands()
484 Если (UISettings.GetSelectToolSelected() || UISettings.GetLassoSelectToolSelected())
486   Вызывает ApplySelection(GetWorld(), true)
489 Объявляет — TArray<AInstancedFoliageActor*> InstanceFoliageActorList;
492 Объявляет — UWorld* World = GetWorld();
493 Записывает в OnActorSpawnedHandle значение World->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateRaw(this, &FEdModeFoliage::HandleOnActorSpawned))
495 Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
497   Объявляет — AInstancedFoliageActor* IFA = *It;
498   Вызывает IFA->OnFoliageTypeMeshChanged().AddSP(this, &FEdModeFoliage::HandleOnFoliageTypeMeshChanged)
499   Вызывает IFA->EnterEditMode()
503 Вызывает NotifyNewCurrentLevel()
506 Вызывает SphereBrushComponent->SetVisibility(true)
```

<a id="sym-1035735"></a>

## FEdModeFoliage::Exit

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 510 · function

```
void FEdModeFoliage::Exit()
```

AST · строки 510–576

```
512 Если (bToolActive)
514   Вызывает EndFoliageBrushTrace()
516 Иначе
516   Если (bTracking)
518     Вызывает EndTracking()
521 Вызывает ensureMsgf(!GEditor->IsTransactionActive(), TEXT("Transaction Active when exiting foliage edit mode: '%s'"), *GEditor->GetTransactionName().ToString())
523 Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
524 Вызывает Toolkit.Reset()
527 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
528 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
529 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
530 Вызывает AInstancedFoliageActor::SelectionChanged.RemoveAll(this)
531 Вызывает AInstancedFoliageActor::InstanceCountChanged.RemoveAll(this)
533 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
535   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
536   Если (AssetRegistry)
538     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
542 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
546 Вызывает SphereBrushComponent->UnregisterComponent()
549 Вызывает ForceRealTimeViewports(false)
552 Вызывает LandscapeLayerCaches.Empty()
555 Вызывает UISettings.Save()
558 Вызывает ApplySelection(GetWorld(), false)
561 Объявляет — UWorld* World = GetWorld();
562 Вызывает World->RemoveOnActorSpawnedHandler(OnActorSpawnedHandle)
563 Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
565   Объявляет — AInstancedFoliageActor* IFA = *It;
566   Вызывает IFA->OnFoliageTypeMeshChanged().RemoveAll(this)
567   Вызывает IFA->ExitEditMode()
570 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
572 Вызывает FoliageMeshList.Empty()
575 Вызывает FEdMode::Exit()
```

<a id="sym-1035736"></a>

## FEdModeFoliage::GetEditingState

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 578 · function

```
EFoliageEditingState FEdModeFoliage::GetEditingState() const
```

AST · строки 578–596

```
580 Объявляет — UWorld* World = GetWorld();
582 Если (GEditor->bIsSimulatingInEditor)
584   Возвращает EFoliageEditingState::SIEWorld
586 Иначе
586   Если (GEditor->PlayWorld != NULL)
588     Возвращает EFoliageEditingState::PIEWorld
590   Иначе
590     Если (World == nullptr)
592       Возвращает EFoliageEditingState::Unknown
595 Возвращает EFoliageEditingState::Enabled
```

<a id="sym-1035737"></a>

## FEdModeFoliage::OnEndPIE

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 598 · function

```
void FEdModeFoliage::OnEndPIE(const bool bIsSimulating)
```

AST · строки 598–604

```
600 Если (bIsSimulating)
602   Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035738"></a>

## FEdModeFoliage::PostUndo

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 606 · function

```
void FEdModeFoliage::PostUndo()
```

AST · строки 606–611

```
608 Вызывает FEdMode::PostUndo()
610 Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035739"></a>

## FEdModeFoliage::NotifyNewCurrentLevel

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 614 · function

```
void FEdModeFoliage::NotifyNewCurrentLevel()
```

Передаёт управление PopulateFoliageMeshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035740"></a>

## FEdModeFoliage::NotifyLevelAddedToWorld

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 619 · function

```
void FEdModeFoliage::NotifyLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление PopulateFoliageMeshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 619–622

```
621 Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035741"></a>

## FEdModeFoliage::NotifyLevelRemovedFromWorld

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 624 · function

```
void FEdModeFoliage::NotifyLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

Передаёт управление PopulateFoliageMeshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035742"></a>

## FEdModeFoliage::NotifyAssetRemoved

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 629 · function

```
void FEdModeFoliage::NotifyAssetRemoved(const FAssetData & AssetInfo)
```

AST · строки 629–641

```
633 Если (UFoliageType* FoliageType = Cast<UFoliageType>(AssetInfo.GetAsset()))
635   Вызывает PopulateFoliageMeshList()
637 Иначе
637   Если (UBlueprint* Blueprint = Cast<UBlueprint>(AssetInfo.GetAsset()))
639     Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035743"></a>

## FEdModeFoliage::NotifyActorSelectionChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 643 · function

```
void FEdModeFoliage::NotifyActorSelectionChanged(bool bSelect,const TArray<AActor * > & Selection)
```

AST · строки 643–665

```
645 Если (Selection.Num() == 0)
647   Завершает вызов без значения
650 Вызывает GEditor->GetSelectedActors()->Modify()
651 Перебор — for (AActor* Actor : Selection)
653   Объявляет — const bool bNotify = false;
654   Объявляет — const bool bSelectEvenIfHidden = true;
655   Вызывает GEditor->SelectActor(Actor, bSelect, bNotify, bSelectEvenIfHidden)
659 Записывает в bHasDeferredSelectionNotification значение UpdateSelectionCounter > 0
661 Если (!bHasDeferredSelectionNotification)
663   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1035744"></a>

## FEdModeFoliage::HandleToolChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 668 · function

```
void FEdModeFoliage::HandleToolChanged()
```

AST · строки 668–680

```
670 Если (UISettings.GetSelectToolSelected() || UISettings.GetLassoSelectToolSelected())
672   Вызывает ApplySelection(GetWorld(), true)
674 Иначе
676   Вызывает ApplySelection(GetWorld(), false)
679 Вызывает OnToolChanged.Broadcast()
```

<a id="sym-1035745"></a>

## FEdModeFoliage::ClearAllToolSelection

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 682 · function

```
void FEdModeFoliage::ClearAllToolSelection()
```

AST · строки 682–693

```
684 Вызывает UISettings.SetEraseToolSelected(false)
685 Вызывает UISettings.SetLassoSelectToolSelected(false)
686 Вызывает UISettings.SetPaintToolSelected(false)
687 Вызывает UISettings.SetReapplyToolSelected(false)
688 Вызывает UISettings.SetSelectToolSelected(false)
689 Вызывает UISettings.SetPaintBucketToolSelected(false)
690 Вызывает UISettings.SetIsInQuickEraseMode(false)
691 Вызывает UISettings.SetIsInQuickSingleInstantiationMode(false)
692 Вызывает UISettings.SetIsInSingleInstantiationMode(false)
```

<a id="sym-1035746"></a>

## FEdModeFoliage::ForEachFoliageInfo

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 695 · function

```
void FEdModeFoliage::ForEachFoliageInfo(UWorld * InWorld,const UFoliageType * FoliageType,const FSphere & BrushSphere,TFunctionRef<bool (AInstancedFoliageActor * IFA,FFoliageInfo * FoliageInfo,const UFoliageType * FoliageType)> InOperation)
```

AST · строки 695–713

```
697 Объявляет — auto IFAOperation = [&FoliageType, &InOperation](APartitionActor* Actor) { AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(Actor); FFoliageInfo* FoliageInfo = IFA ? IFA->FindInfo(FoliageType) : nullptr; if (FoliageInfo) { return InOperation(IFA, FoliageInfo, FoliageType); } return true; };
708 Если (UActorPartitionSubsystem* ActorPartitionSubsystem = InWorld->GetSubsystem<UActorPartitionSubsystem>())
710   Объявляет — const FBox BrushSphereBounds(BrushSphere.Center - BrushSphere.W, BrushSphere.Center + BrushSphere.W);
711   Вызывает ActorPartitionSubsystem->ForEachRelevantActor(AInstancedFoliageActor::StaticClass(), BrushSphereBounds, IFAOperation)
```

<a id="sym-1035747"></a>

## FEdModeFoliage::ForEachFoliageInfo::__anon77588ae70602

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 698 · function

```
FEdModeFoliage::ForEachFoliageInfo::__anon77588ae70602(APartitionActor* Actor)
```

Лямбда AST · строки 698–706

```
697 Захват лямбды — [&FoliageType, &InOperation]
699 Объявляет — AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(Actor);
700 Объявляет — FFoliageInfo* FoliageInfo = IFA ? IFA->FindInfo(FoliageType) : nullptr;
701 Если (FoliageInfo)
703   Возвращает InOperation(IFA, FoliageInfo, FoliageType)
705 Возвращает true
```

<a id="sym-1035748"></a>

## FEdModeFoliage::OnSetPaint

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 715 · function

```
void FEdModeFoliage::OnSetPaint()
```

AST · строки 715–720

```
717 Вызывает ClearAllToolSelection()
718 Вызывает UISettings.SetPaintToolSelected(true)
719 Вызывает HandleToolChanged()
```

<a id="sym-1035749"></a>

## FEdModeFoliage::OnSetReapplySettings

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 722 · function

```
void FEdModeFoliage::OnSetReapplySettings()
```

AST · строки 722–727

```
724 Вызывает ClearAllToolSelection()
725 Вызывает UISettings.SetReapplyToolSelected(true)
726 Вызывает HandleToolChanged()
```

<a id="sym-1035750"></a>

## FEdModeFoliage::OnSetSelectInstance

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 729 · function

```
void FEdModeFoliage::OnSetSelectInstance()
```

AST · строки 729–734

```
731 Вызывает ClearAllToolSelection()
732 Вызывает UISettings.SetSelectToolSelected(true)
733 Вызывает HandleToolChanged()
```

<a id="sym-1035751"></a>

## FEdModeFoliage::OnSetLasso

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 736 · function

```
void FEdModeFoliage::OnSetLasso()
```

AST · строки 736–741

```
738 Вызывает ClearAllToolSelection()
739 Вызывает UISettings.SetLassoSelectToolSelected(true)
740 Вызывает HandleToolChanged()
```

<a id="sym-1035752"></a>

## FEdModeFoliage::OnSetPaintFill

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 743 · function

```
void FEdModeFoliage::OnSetPaintFill()
```

AST · строки 743–748

```
745 Вызывает ClearAllToolSelection()
746 Вызывает UISettings.SetPaintBucketToolSelected(true)
747 Вызывает HandleToolChanged()
```

<a id="sym-1035753"></a>

## FEdModeFoliage::OnSetErase

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 750 · function

```
void FEdModeFoliage::OnSetErase()
```

AST · строки 750–756

```
752 Вызывает ClearAllToolSelection()
753 Вызывает UISettings.SetPaintToolSelected(true)
754 Вызывает UISettings.SetEraseToolSelected(true)
755 Вызывает HandleToolChanged()
```

<a id="sym-1035754"></a>

## FEdModeFoliage::OnSetPlace

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 758 · function

```
void FEdModeFoliage::OnSetPlace()
```

AST · строки 758–764

```
760 Вызывает ClearAllToolSelection()
761 Вызывает UISettings.SetPaintToolSelected(true)
762 Вызывает UISettings.SetIsInSingleInstantiationMode(true)
763 Вызывает HandleToolChanged()
```

<a id="sym-1035755"></a>

## FEdModeFoliage::OnReflectSelectionInPalette

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 766 · function

```
void FEdModeFoliage::OnReflectSelectionInPalette()
```

AST · строки 766–769

```
768 Вызывает StaticCastSharedPtr<FFoliageEdModeToolkit>(Toolkit)->ReflectSelectionInPalette()
```

<a id="sym-1035756"></a>

## FEdModeFoliage::DisallowMouseDeltaTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 771 · function

```
bool FEdModeFoliage::DisallowMouseDeltaTracking() const
```

AST · строки 771–775

```
774 Возвращает bToolActive
```

<a id="sym-1035757"></a>

## FEdModeFoliage::OnObjectsReplaced

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 777 · function

```
void FEdModeFoliage::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 777–807

```
779 Объявляет — bool bAnyFoliageTypeReplaced = false;
781 Объявляет — UWorld* World = GetWorld();
782 Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
784   Объявляет — AInstancedFoliageActor* IFA = *It;
785   Перебор — for (auto& ReplacementPair : ReplacementMap)
787     Если (UFoliageType* ReplacedFoliageType = Cast<UFoliageType>(ReplacementPair.Key))
789       Объявляет — TUniqueObj<FFoliageInfo> FoliageInfo;
790       Если (IFA->RemoveFoliageInfoAndCopyValue(ReplacedFoliageType, FoliageInfo))
793         Объявляет — UFoliageType* ReplacementFoliageType = Cast<UFoliageType>(ReplacementPair.Value);
794         Объявляет — TUniqueObj<FFoliageInfo>& NewFoliageInfo = IFA->AddFoliageInfo(ReplacementFoliageType, MoveTemp(FoliageInfo));
795         Вызывает NewFoliageInfo->ReallocateClusters(ReplacementFoliageType)
797         Записывает в bAnyFoliageTypeReplaced значение true
803 Если (bAnyFoliageTypeReplaced)
805   Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035758"></a>

## FEdModeFoliage::Tick

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 809 · function

```
void FEdModeFoliage::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 809–856

```
811 Если (!IsEditingEnabled())
813   Завершает вызов без значения
816 Если (bToolActive)
818   Вызывает ApplyBrush(ViewportClient)
821 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
823 Если (UISettings.GetSelectToolSelected() || UISettings.GetLassoSelectToolSelected())
826   Вызывает UpdateWidgetLocationToInstanceSelection()
830 Если (bBrushTraceValid && (UISettings.GetPaintToolSelected() || UISettings.GetReapplyToolSelected() || UISettings.GetLassoSelectToolSelected()))
833   Объявляет — FTransform BrushTransform = FTransform(FQuat::Identity, BrushLocation, FVector(GetPaintingBrushRadius() * 0.00625f));
834   Вызывает SphereBrushComponent->SetRelativeTransform(BrushTransform)
836   Объявляет — static FColor BrushSingleInstanceModeHighlightColor = FColor::Green;
837   Объявляет — FColor BrushHighlightColor = UISettings.IsInAnySingleInstantiationMode() ? BrushSingleInstanceModeHighlightColor : BrushDefaultHighlightColor;
838   Если (BrushCurrentHighlightColor != BrushHighlightColor)
840     Записывает в BrushCurrentHighlightColor значение BrushHighlightColor
841     Вызывает BrushMID->SetVectorParameterValue(FoliageBrushHighlightColorParamName, BrushHighlightColor)
844   Если (!SphereBrushComponent->IsRegistered())
846     Вызывает SphereBrushComponent->RegisterComponentWithWorld(ViewportClient->GetWorld())
849 Иначе
851   Если (SphereBrushComponent->IsRegistered())
853     Вызывает SphereBrushComponent->UnregisterComponent()
```

<a id="sym-1035759"></a>

## FEdModeFoliage::StartFoliageBrushTrace

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 860 · function

```
void FEdModeFoliage::StartFoliageBrushTrace(FEditorViewportClient * ViewportClient,class UViewportInteractor * Interactor)
```

AST · строки 860–877

```
862 Если (!bToolActive)
864   Вызывает GEditor->BeginTransaction(NSLOCTEXT("UnrealEd", "FoliageMode_EditTransaction", "Foliage Editing"))
865   Вызывает PreApplyBrush()
866   Вызывает ApplyBrush(ViewportClient)
868   Если (UISettings.IsInAnySingleInstantiationMode())
870     Вызывает EndFoliageBrushTrace()
872   Иначе
874     Записывает в bToolActive значение true
```

<a id="sym-1035760"></a>

## FEdModeFoliage::EndFoliageBrushTrace

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 879 · function

```
void FEdModeFoliage::EndFoliageBrushTrace()
```

AST · строки 879–900

```
881 Вызывает GEditor->EndTransaction()
882 Вызывает InstanceSnapshot.Empty()
883 Вызывает LandscapeLayerCaches.Empty()
884 Записывает в bToolActive значение false
885 Записывает в bBrushTraceValid значение false
887 Перебор — for (auto& FoliageMeshUI : FoliageMeshList)
889   Объявляет — UFoliageType* Settings = FoliageMeshUI->Settings;
891   Если (!Settings->IsSelected)
893     Переходит к следующей итерации — continue;
896   Вызывает RebuildFoliageTree(Settings)
899 Вызывает CurrentFoliageTraceBrushAffectedIFAs.Empty()
```

<a id="sym-1035761"></a>

## FEdModeFoliage::FoliageBrushTrace

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 903 · function

```
void FEdModeFoliage::FoliageBrushTrace(FEditorViewportClient * ViewportClient,const FVector & InRayOrigin,const FVector & InRayDirection)
```

AST · строки 903–933

```
905 Записывает в bBrushTraceValid значение false
906 Если (ViewportClient == nullptr || ( !ViewportClient->IsMovingCamera() && ViewportClient->IsVisible() ) )
908   Если (UISettings.GetPaintToolSelected() || UISettings.GetReapplyToolSelected() || UISettings.GetLassoSelectToolSelected())
910     Объявляет — const FVector TraceStart(InRayOrigin);
911     Объявляет — const FVector TraceEnd(InRayOrigin + InRayDirection * HALF_WORLD_MAX);
913     Объявляет — FHitResult Hit;
914     Объявляет — UWorld* World = GetWorld();
915     Объявляет — static FName NAME_FoliageBrush = FName(TEXT("FoliageBrush"));
916     Объявляет — FFoliagePaintingGeometryFilter FilterFunc = FFoliagePaintingGeometryFilter(UISettings);
918     Если (AInstancedFoliageActor::FoliageTrace(World, Hit, FDesiredFoliageInstance(TraceStart, TraceEnd, /* FoliageType= */ nullptr), NAME_FoliageBrush, /* bReturnFaceIndex */ false, FilterFunc))
920       Объявляет — UPrimitiveComponent* PrimComp = Hit.Component.Get();
921       Если (PrimComp != nullptr && CanPaint(PrimComp->GetComponentLevel()))
924         Записывает в BrushLocation значение Hit.Location
925         Записывает в BrushNormal значение Hit.Normal
928         Записывает в bBrushTraceValid значение true
```

<a id="sym-1035762"></a>

## FEdModeFoliage::MouseMove

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 945 · function

```
bool FEdModeFoliage::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 MouseX,int32 MouseY)
```

AST · строки 945–970

```
948 Если (IsEditingEnabled())
951   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(ViewportClient->IsRealtime()));
957   Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
958   Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, MouseX, MouseY);
959   Записывает в BrushTraceDirection значение MouseViewportRay.GetDirection()
961   Объявляет — FVector BrushTraceStart = MouseViewportRay.GetOrigin();
962   Если (ViewportClient->IsOrtho())
964     Обновляет BrushTraceStart операцией += с -WORLD_MAX * BrushTraceDirection
967   Вызывает FoliageBrushTrace(ViewportClient, BrushTraceStart, BrushTraceDirection)
969 Возвращает false
```

<a id="sym-1035763"></a>

## FEdModeFoliage::CapturedMouseMove

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 982 · function

```
bool FEdModeFoliage::CapturedMouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 MouseX,int32 MouseY)
```

AST · строки 982–1005

```
986 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(ViewportClient->IsRealtime()));
992 Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
993 Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, MouseX, MouseY);
994 Записывает в BrushTraceDirection значение MouseViewportRay.GetDirection()
996 Объявляет — FVector BrushTraceStart = MouseViewportRay.GetOrigin();
997 Если (ViewportClient->IsOrtho())
999   Обновляет BrushTraceStart операцией += с -WORLD_MAX * BrushTraceDirection
1002 Вызывает FoliageBrushTrace(ViewportClient, BrushTraceStart, BrushTraceDirection)
1004 Возвращает false
```

<a id="sym-1035764"></a>

## FEdModeFoliage::GetRandomVectorInBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1007 · function

```
void FEdModeFoliage::GetRandomVectorInBrush(FVector & OutStart,FVector & OutEnd)
```

AST · строки 1007–1023

```
1010 Объявляет — float Ru = (2.f * FMath::FRand() - 1.f);
1011 Объявляет — float Rv = (2.f * FMath::FRand() - 1.f) * FMath::Sqrt(1.f - FMath::Square(Ru));
1014 Объявляет — FVector U, V;
1015 Вызывает BrushNormal.FindBestAxisVectors(U, V)
1016 Объявляет — FVector Point = Ru * U + Rv * V;
1019 Объявляет — FVector Rw = FMath::Sqrt(FMath::Max(1.f - (FMath::Square(Ru) + FMath::Square(Rv)), 0.001f)) * BrushNormal;
1021 Записывает в OutStart значение BrushLocation + UISettings.GetRadius() * (Point + Rw)
1022 Записывает в OutEnd значение BrushLocation + UISettings.GetRadius() * (Point - Rw)
```

<a id="sym-1035765"></a>

## IsWithinSlopeAngle

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1025 · function

```
bool IsWithinSlopeAngle(FVector::FReal NormalZ,float MinAngle,float MaxAngle,float Tolerance=SMALL_NUMBER)
```

AST · строки 1025–1030

```
1027 Объявляет — const float MaxNormalAngle = FMath::Cos(FMath::DegreesToRadians(MaxAngle));
1028 Объявляет — const float MinNormalAngle = FMath::Cos(FMath::DegreesToRadians(MinAngle));
1029 Возвращает !(MaxNormalAngle > (NormalZ + Tolerance) || MinNormalAngle < (NormalZ - Tolerance))
```

<a id="sym-1035766"></a>

## CheckLocationForPotentialInstance_ThreadSafe

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1033 · function

```
bool CheckLocationForPotentialInstance_ThreadSafe(const UFoliageType * Settings,const FVector & Location,const FVector & Normal)
```

AST · строки 1033–1045

```
1036 Объявляет — FDoubleInterval HeightInterval((double)Settings->Height.Min, (double)Settings->Height.Max);
1037 Если (!HeightInterval.Contains(Location.Z))
1039   Возвращает false
1044 Возвращает IsWithinSlopeAngle(Normal.Z, Settings->GroundSlopeAngle.Min, Settings->GroundSlopeAngle.Max, SMALL_NUMBER)
```

<a id="sym-1035767"></a>

## CheckForOverlappingSphere

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1047 · function

```
bool CheckForOverlappingSphere(AInstancedFoliageActor * IFA,const UFoliageType * Settings,const FSphere & Sphere)
```

AST · строки 1047–1059

```
1049 Если (IFA)
1051   Объявляет — FFoliageInfo* Info = IFA->FindInfo(Settings);
1052   Если (Info)
1054     Возвращает Info->CheckForOverlappingSphere(Sphere)
1058 Возвращает false
```

<a id="sym-1035768"></a>

## CheckForOverlappingSphere

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1062 · function

```
bool CheckForOverlappingSphere(UWorld * InWorld,const UFoliageType * Settings,const FSphere & Sphere)
```

AST · строки 1062–1072

```
1064 Объявляет — bool bIsOverlappingSphere = false;
1065 Объявляет — auto CheckForOverlap = [&bIsOverlappingSphere, &Sphere](AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType) { bIsOverlappingSphere = FoliageInfo->CheckForOverlappingSphere(Sphere); return !bIsOverlappingSphere; };
1070 Вызывает FEdModeFoliage::ForEachFoliageInfo(InWorld, Settings, Sphere, CheckForOverlap)
1071 Возвращает bIsOverlappingSphere
```

<a id="sym-1035769"></a>

## CheckForOverlappingSphere::__anon77588ae70702

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1065 · function

```
CheckForOverlappingSphere::__anon77588ae70702(AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType)
```

Лямбда AST · строки 1065–1068

```
1065 Захват лямбды — [&bIsOverlappingSphere, &Sphere]
1066 Записывает в bIsOverlappingSphere значение FoliageInfo->CheckForOverlappingSphere(Sphere)
1067 Возвращает !bIsOverlappingSphere
```

<a id="sym-1035770"></a>

## CheckLocationForPotentialInstance

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1074 · function

```
bool CheckLocationForPotentialInstance(UWorld * InWorld,const UFoliageType * Settings,const bool bSingleInstanceMode,const FVector & Location,const FVector & Normal,TArray<FVector> & PotentialInstanceLocations,FFoliageInstanceHash & PotentialInstanceHash)
```

AST · строки 1074–1106

```
1076 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckLocationForPotentialInstance)
1078 Если (CheckLocationForPotentialInstance_ThreadSafe(Settings, Location, Normal) == false)
1080   Возвращает false
1083 Объявляет — const float SettingsRadius = Settings->GetRadius(bSingleInstanceMode);
1086 Если (SettingsRadius > 0.f)
1089   Если (CheckForOverlappingSphere(InWorld, Settings, FSphere(Location, SettingsRadius)))
1091     Возвращает false
1095   Объявляет — TArrayView<const FVector> InstanceLocationsView = PotentialInstanceLocations;
1096   Если (PotentialInstanceHash.IsAnyInstanceInSphere([InstanceLocationsView](int32 Index) -> FVector { return InstanceLocationsView[Index]; }, Location, SettingsRadius))
1098     Возвращает false
1102 Объявляет — int32 PotentialIdx = PotentialInstanceLocations.Add(Location);
1103 Вызывает PotentialInstanceHash.InsertInstance(Location, PotentialIdx)
1105 Возвращает true
```

<a id="sym-1035771"></a>

## CheckLocationForPotentialInstance::__anon77588ae70802

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1096 · function

```
FVector CheckLocationForPotentialInstance::__anon77588ae70802(int32 Index)
```

Лямбда AST · строки 1096–1096

```
1096 Захват лямбды — [InstanceLocationsView]
1096 Возвращает InstanceLocationsView[Index]
```

<a id="sym-1035772"></a>

## CheckVertexColor

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1108 · function

```
bool CheckVertexColor(const UFoliageType * Settings,const FColor & VertexColor)
```

AST · строки 1108–1154

```
1110 Цикл — for (uint8 ChannelIdx = 0; ChannelIdx < (uint8)EVertexColorMaskChannel::MAX_None; ++ChannelIdx)
1112   Объявляет — const FFoliageVertexColorChannelMask& Mask = Settings->VertexColorMaskByChannel[ChannelIdx];
1114   Если (Mask.UseMask)
1116     Объявляет — uint8 ColorChannel = 0;
1117     Выбор ветви — switch ((EVertexColorMaskChannel)ChannelIdx)
1119       Ветка EVertexColorMaskChannel::Red
1120         Записывает в ColorChannel значение VertexColor.R
1121         Выходит из ближайшего цикла или switch — break;
1122       Ветка EVertexColorMaskChannel::Green
1123         Записывает в ColorChannel значение VertexColor.G
1124         Выходит из ближайшего цикла или switch — break;
1125       Ветка EVertexColorMaskChannel::Blue
1126         Записывает в ColorChannel значение VertexColor.B
1127         Выходит из ближайшего цикла или switch — break;
1128       Ветка EVertexColorMaskChannel::Alpha
1129         Записывает в ColorChannel значение VertexColor.A
1130         Выходит из ближайшего цикла или switch — break;
1131       Ветка default
1133         Переходит к следующей итерации — continue;
1136     Если (Mask.InvertMask)
1138       Если (ColorChannel > FMath::RoundToInt(Mask.MaskThreshold * 255.f))
1140         Возвращает false
1143     Иначе
1145       Если (ColorChannel < FMath::RoundToInt(Mask.MaskThreshold * 255.f))
1147         Возвращает false
1153 Возвращает true
```

<a id="sym-1035773"></a>

## IsLandscapeLayersArrayValid

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1156 · function

```
bool IsLandscapeLayersArrayValid(const TArray<FName> & LandscapeLayersArray)
```

AST · строки 1156–1165

```
1158 Объявляет — bool bValid = false;
1159 Перебор — for (FName LayerName : LandscapeLayersArray)
1161   Обновляет bValid операцией |= с LayerName != NAME_None
1164 Возвращает bValid
```

<a id="sym-1035774"></a>

## GetMaxHitWeight

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1167 · function

```
bool GetMaxHitWeight(const FVector & Location,UActorComponent * Component,const TArray<FName> & LandscapeLayersArray,FEdModeFoliage::LandscapeLayerCacheData * LandscapeLayerCaches,float & OutMaxHitWeight)
```

AST · строки 1167–1190

```
1169 Объявляет — float MaxHitWeight = 0.f;
1170 Если (ULandscapeHeightfieldCollisionComponent* HitLandscapeCollision = Cast<ULandscapeHeightfieldCollisionComponent>(Component))
1172   Если (ULandscapeComponent* HitLandscape = HitLandscapeCollision->GetRenderComponent())
1174     Перебор — for (const FName& LandscapeLayerName : LandscapeLayersArray)
1177       Объявляет — TMap<ULandscapeComponent*, TArray<uint8> >* LandscapeLayerCache = &LandscapeLayerCaches->FindOrAdd(LandscapeLayerName);
1177       Операция — ;
1178       Объявляет — TArray<uint8>* LayerCache = &LandscapeLayerCache->FindOrAdd(HitLandscape);
1180       Объявляет — const float HitWeight = HitLandscape->GetLayerWeightAtLocation(Location, HitLandscape->GetLandscapeInfo()->GetLayerInfoByName(LandscapeLayerName), LayerCache);
1181       Записывает в MaxHitWeight значение FMath::Max(MaxHitWeight, HitWeight)
1184     Записывает в OutMaxHitWeight значение MaxHitWeight
1185     Возвращает true
1189 Возвращает false
```

<a id="sym-1035775"></a>

## IsFilteredByWeight

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1192 · function

```
bool IsFilteredByWeight(float Weight,float TestValue,bool bExclusionTest=false)
```

AST · строки 1192–1205

```
1194 Если (bExclusionTest)
1197   Объявляет — const float WeightNeeded = FMath::Max(SMALL_NUMBER, TestValue);
1198   Возвращает Weight >= WeightNeeded
1200 Иначе
1202   Объявляет — const float WeightNeeded = FMath::Max(SMALL_NUMBER, FMath::Max(TestValue, FMath::FRand()));
1203   Возвращает Weight < WeightNeeded
```

<a id="sym-1035776"></a>

## FEdModeFoliage::IsUsingVertexColorMask

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1207 · function

```
bool FEdModeFoliage::IsUsingVertexColorMask(const UFoliageType * Settings)
```

AST · строки 1207–1219

```
1209 Цикл — for (uint8 ChannelIdx = 0; ChannelIdx < (uint8)EVertexColorMaskChannel::MAX_None; ++ChannelIdx)
1211   Объявляет — const FFoliageVertexColorChannelMask& Mask = Settings->VertexColorMaskByChannel[ChannelIdx];
1212   Если (Mask.UseMask)
1214     Возвращает true
1218 Возвращает false
```

<a id="sym-1035777"></a>

## FEdModeFoliage::VertexMaskCheck

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1221 · function

```
bool FEdModeFoliage::VertexMaskCheck(const FHitResult & Hit,const UFoliageType * Settings)
```

AST · строки 1221–1239

```
1223 Если (Hit.FaceIndex != INDEX_NONE && IsUsingVertexColorMask(Settings))
1225   Если (UStaticMeshComponent* HitStaticMeshComponent = Cast<UStaticMeshComponent>(Hit.Component.Get()))
1227     Объявляет — FColor VertexColor;
1228     Если (FEdModeFoliage::GetStaticMeshVertexColorForHit(HitStaticMeshComponent, Hit.FaceIndex, Hit.ImpactPoint, VertexColor))
1230       Если (!CheckVertexColor(Settings, VertexColor))
1232         Возвращает false
1238 Возвращает true
```

<a id="sym-1035778"></a>

## FEdModeFoliage::SetBrushOpacity

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1241 · function

```
void FEdModeFoliage::SetBrushOpacity(const float InOpacity)
```

AST · строки 1241–1245

```
1243 Объявляет — static FName OpacityParamName("OpacityAmount");
1244 Вызывает BrushMID->SetScalarParameterValue(OpacityParamName, InOpacity)
```

<a id="sym-1035779"></a>

## LandscapeLayerCheck

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1247 · function

```
bool LandscapeLayerCheck(const FHitResult & Hit,const UFoliageType * Settings,FEdModeFoliage::LandscapeLayerCacheData & LandscapeLayersCache,float & OutHitWeight)
```

AST · строки 1247–1271

```
1249 Записывает в OutHitWeight значение 1.f
1250 Если (IsLandscapeLayersArrayValid(Settings->LandscapeLayers) && GetMaxHitWeight(Hit.ImpactPoint, Hit.Component.Get(), Settings->LandscapeLayers, &LandscapeLayersCache, OutHitWeight))
1253   Если (IsFilteredByWeight(OutHitWeight, Settings->MinimumLayerWeight))
1255     Возвращает false
1259 Объявляет — float HitWeightExclusion = 1.f;
1260 Если (IsLandscapeLayersArrayValid(Settings->ExclusionLandscapeLayers) && GetMaxHitWeight(Hit.ImpactPoint, Hit.Component.Get(), Settings->ExclusionLandscapeLayers, &LandscapeLayersCache, HitWeightExclusion))
1263   Объявляет — const bool bExclusionTest = true;
1264   Если (IsFilteredByWeight(HitWeightExclusion, Settings->MinimumExclusionLayerWeight, bExclusionTest))
1266     Возвращает false
1270 Возвращает true
```

<a id="sym-1035780"></a>

## FEdModeFoliage::CalculatePotentialInstances_ThreadSafe

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1273 · function

```
void FEdModeFoliage::CalculatePotentialInstances_ThreadSafe(UWorld * InWorld,const UFoliageType * Settings,const TArray<FDesiredFoliageInstance> * DesiredInstances,TArray<FPotentialInstance> OutPotentialInstances[NUM_INSTANCE_BUCKETS],const FFoliageUISettings * UISettings,const int32 StartIdx,const int32 LastIdx,const FFoliagePaintingGeometryFilter * OverrideGeometryFilter)
```

AST · строки 1273–1316

```
1275 Объявляет — LandscapeLayerCacheData LocalCache;
1278 Цикл — for (int32 BucketIdx = 0; BucketIdx < NUM_INSTANCE_BUCKETS; ++BucketIdx)
1280   Объявляет — auto& Bucket = OutPotentialInstances[BucketIdx];
1281   Вызывает Bucket.Reserve(DesiredInstances->Num())
1284 Цикл — for (int32 InstanceIdx = StartIdx; InstanceIdx <= LastIdx; ++InstanceIdx)
1286   Объявляет — const FDesiredFoliageInstance& DesiredInst = (*DesiredInstances)[InstanceIdx];
1287   Объявляет — FHitResult Hit;
1288   Объявляет — static FName NAME_AddFoliageInstances = FName(TEXT("AddFoliageInstances"));
1290   Объявляет — FFoliageTraceFilterFunc TraceFilterFunc;
1291   Если (DesiredInst.PlacementMode == EFoliagePlacementMode::Manual && UISettings != nullptr)
1294     Записывает в TraceFilterFunc значение FFoliagePaintingGeometryFilter(*UISettings)
1297   Если (OverrideGeometryFilter)
1299     Записывает в TraceFilterFunc значение *OverrideGeometryFilter
1302   Если (AInstancedFoliageActor::FoliageTrace(InWorld, Hit, DesiredInst, NAME_AddFoliageInstances, /* bReturnFaceIndex */ true, TraceFilterFunc, /*bAverageNormal*/ true))
1304     Объявляет — float HitWeight = 1.f;
1305     Объявляет — const bool bValidInstance = CheckLocationForPotentialInstance_ThreadSafe(Settings, Hit.ImpactPoint, Hit.ImpactNormal) && VertexMaskCheck(Hit, Settings) && LandscapeLayerCheck(Hit, Settings, LocalCache, HitWeight);
1309     Если (bValidInstance)
1311       Объявляет — const int32 BucketIndex = FMath::RoundToInt(HitWeight * (float)(NUM_INSTANCE_BUCKETS - 1));
1312       Вызывает OutPotentialInstances[BucketIndex].Add(FPotentialInstance(Hit.ImpactPoint, Hit.ImpactNormal, Hit.Component.Get(), HitWeight, DesiredInst))
```

<a id="sym-1035781"></a>

## FEdModeFoliage::CalculatePotentialInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1318 · function

```
void FEdModeFoliage::CalculatePotentialInstances(UWorld * InWorld,const UFoliageType * Settings,const TArray<FDesiredFoliageInstance> & DesiredInstances,TArray<FPotentialInstance> OutPotentialInstances[NUM_INSTANCE_BUCKETS],LandscapeLayerCacheData * LandscapeLayerCachesPtr,const FFoliageUISettings * UISettings,const FFoliagePaintingGeometryFilter * OverrideGeometryFilter)
```

AST · строки 1318–1382

```
1320 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageCalculatePotentialInstance)
1322 Объявляет — LandscapeLayerCacheData LocalCache;
1323 Записывает в LandscapeLayerCachesPtr значение LandscapeLayerCachesPtr ? LandscapeLayerCachesPtr : &LocalCache
1326 Объявляет — TArray<FVector> PotentialInstanceLocations;
1327 Объявляет — FFoliageInstanceHash PotentialInstanceHash(7);
1328 Вызывает PotentialInstanceLocations.Empty(DesiredInstances.Num())
1331 Цикл — for (int32 BucketIdx = 0; BucketIdx < NUM_INSTANCE_BUCKETS; ++BucketIdx)
1333   Объявляет — auto& Bucket = OutPotentialInstances[BucketIdx];
1334   Вызывает Bucket.Reserve(DesiredInstances.Num())
1337 Объявляет — const bool bSingleIntanceMode = UISettings ? UISettings->IsInAnySingleInstantiationMode() : false;
1338 Перебор — for (const FDesiredFoliageInstance& DesiredInst : DesiredInstances)
1340   Объявляет — FFoliageTraceFilterFunc TraceFilterFunc;
1341   Если (DesiredInst.PlacementMode == EFoliagePlacementMode::Manual && UISettings != nullptr)
1344     Записывает в TraceFilterFunc значение FFoliagePaintingGeometryFilter(*UISettings)
1347   Если (OverrideGeometryFilter)
1349     Записывает в TraceFilterFunc значение *OverrideGeometryFilter
1352   Объявляет — FHitResult Hit;
1353   Объявляет — static FName NAME_AddFoliageInstances = FName(TEXT("AddFoliageInstances"));
1354   Если (AInstancedFoliageActor::FoliageTrace(InWorld, Hit, DesiredInst, NAME_AddFoliageInstances, /* bReturnFaceIndex */ true, TraceFilterFunc, /*bAverageNormal*/ true))
1356     Объявляет — float HitWeight = 1.f;
1358     Объявляет — UPrimitiveComponent* InstanceBase = Hit.GetComponent();
1360     Если (InstanceBase == nullptr)
1362       Переходит к следующей итерации — continue;
1365     Объявляет — ULevel* TargetLevel = InstanceBase->GetComponentLevel();
1367     Если (!CanPaint(Settings, TargetLevel))
1369       Переходит к следующей итерации — continue;
1372     Объявляет — const bool bValidInstance = CheckLocationForPotentialInstance(InWorld, Settings, bSingleIntanceMode, Hit.ImpactPoint, Hit.ImpactNormal, PotentialInstanceLocations, PotentialInstanceHash) && VertexMaskCheck(Hit, Settings) && LandscapeLayerCheck(Hit, Settings, LocalCache, HitWeight);
1375     Если (bValidInstance)
1377       Объявляет — const int32 BucketIndex = FMath::RoundToInt(HitWeight * (float)(NUM_INSTANCE_BUCKETS - 1));
1378       Вызывает OutPotentialInstances[BucketIndex].Add(FPotentialInstance(Hit.ImpactPoint, Hit.ImpactNormal, InstanceBase, HitWeight, DesiredInst))
```

<a id="sym-1035782"></a>

## FEdModeFoliage::AddInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1384 · function

```
void FEdModeFoliage::AddInstances(UWorld * InWorld,const TArray<FDesiredFoliageInstance> & DesiredInstances,const FFoliagePaintingGeometryFilter & OverrideGeometryFilter,bool InRebuildFoliageTree)
```

AST · строки 1384–1400

```
1386 Объявляет — TMap<const UFoliageType*, TArray<FDesiredFoliageInstance>> SettingsInstancesMap;
1387 Перебор — for (const FDesiredFoliageInstance& DesiredInst : DesiredInstances)
1389   Объявляет — TArray<FDesiredFoliageInstance>& Instances = SettingsInstancesMap.FindOrAdd(DesiredInst.FoliageType);
1390   Вызывает Instances.Add(DesiredInst)
1393 Цикл — for (auto It = SettingsInstancesMap.CreateConstIterator(); It; ++It)
1395   Объявляет — const UFoliageType* FoliageType = It.Key();
1397   Объявляет — const TArray<FDesiredFoliageInstance>& Instances = It.Value();
1398   Вызывает AddInstancesImp(InWorld, FoliageType, Instances, TArray<int32>(), 1.f, nullptr, nullptr, &OverrideGeometryFilter, InRebuildFoliageTree)
```

<a id="sym-1035783"></a>

## SpawnFoliageInstance

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1402 · function

```
void SpawnFoliageInstance(UWorld * InWorld,const UFoliageType * Settings,const FFoliageUISettings * UISettings,const TArray<FFoliageInstance> & PlacedInstances,bool InRebuildFoliageTree)
```

AST · строки 1402–1434

```
1404 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageSpawnInstance)
1406 Объявляет — TMap<AInstancedFoliageActor*, TArray<const FFoliageInstance*>> PerIFAPlacedInstances;
1407 Объявляет — const bool bSpawnInCurrentLevel = UISettings && UISettings->GetIsInSpawnInCurrentLevelMode();
1408 Объявляет — ULevel* CurrentLevel = InWorld->GetCurrentLevel();
1409 Объявляет — const bool bCreate = true;
1410 Перебор — for (const FFoliageInstance& PlacedInstance : PlacedInstances)
1412   Объявляет — ULevel* LevelHint = bSpawnInCurrentLevel ? CurrentLevel : PlacedInstance.BaseComponent ? PlacedInstance.BaseComponent->GetComponentLevel() : nullptr;
1413   Если (AInstancedFoliageActor* IFA = AInstancedFoliageActor::Get(InWorld, bCreate, LevelHint, PlacedInstance.Location))
1415     Вызывает PerIFAPlacedInstances.FindOrAdd(IFA).Add(&PlacedInstance)
1419 Перебор — for (const auto& PlacedLevelInstances : PerIFAPlacedInstances)
1421   Объявляет — AInstancedFoliageActor* IFA = PlacedLevelInstances.Key;
1423   Вызывает CurrentFoliageTraceBrushAffectedIFAs.Add(IFA)
1425   Объявляет — FFoliageInfo* Info = nullptr;
1426   Объявляет — UFoliageType* FoliageSettings = IFA->AddFoliageType(Settings, &Info);
1428   Вызывает Info->AddInstances(FoliageSettings, PlacedLevelInstances.Value)
1429   Если (InRebuildFoliageTree)
1431     Вызывает Info->Refresh(true, false)
```

<a id="sym-1035784"></a>

## FEdModeFoliage::RebuildFoliageTree

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1436 · function

```
void FEdModeFoliage::RebuildFoliageTree(const UFoliageType * Settings)
```

AST · строки 1436–1450

```
1438 Перебор — for (AInstancedFoliageActor* IFA : CurrentFoliageTraceBrushAffectedIFAs)
1440   Если (IFA != nullptr)
1442     Объявляет — FFoliageInfo* FoliageInfo = IFA->FindInfo(Settings);
1444     Если (FoliageInfo != nullptr)
1446       Вызывает FoliageInfo->Refresh(true, false)
```

<a id="sym-1035785"></a>

## FEdModeFoliage::BeginSelectionUpdate

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1452 · function

```
void FEdModeFoliage::BeginSelectionUpdate()
```

AST · строки 1452–1455

```
1454 Операция — UpdateSelectionCounter++
```

<a id="sym-1035786"></a>

## FEdModeFoliage::EndSelectionUpdate

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1457 · function

```
void FEdModeFoliage::EndSelectionUpdate()
```

AST · строки 1457–1466

```
1459 Вызывает check(UpdateSelectionCounter > 0)
1460 Операция — UpdateSelectionCounter--
1461 Если (UpdateSelectionCounter == 0 && bHasDeferredSelectionNotification)
1463   Вызывает GEditor->NoteSelectionChange()
1464   Записывает в bHasDeferredSelectionNotification значение false
```

<a id="sym-1035787"></a>

## FEdModeFoliage::AddInstancesImp

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1468 · function

```
bool FEdModeFoliage::AddInstancesImp(UWorld * InWorld,const UFoliageType * Settings,const TArray<FDesiredFoliageInstance> & DesiredInstances,const TArray<int32> & ExistingInstanceBuckets,const float Pressure,LandscapeLayerCacheData * LandscapeLayerCachesPtr,const FFoliageUISettings * UISettings,const FFoliagePaintingGeometryFilter * OverrideGeometryFilter,bool InRebuildFoliageTree)
```

AST · строки 1468–1548

```
1470 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageAddInstanceImp)
1472 Если (DesiredInstances.Num() == 0)
1474   Возвращает false
1477 Объявляет — TArray<FPotentialInstance> PotentialInstanceBuckets[NUM_INSTANCE_BUCKETS];
1478 Если (DesiredInstances[0].PlacementMode == EFoliagePlacementMode::Manual)
1480   Вызывает CalculatePotentialInstances(InWorld, Settings, DesiredInstances, PotentialInstanceBuckets, LandscapeLayerCachesPtr, UISettings, OverrideGeometryFilter)
1482 Иначе
1485   Вызывает CalculatePotentialInstances_ThreadSafe(InWorld, Settings, &DesiredInstances, PotentialInstanceBuckets, nullptr, 0, DesiredInstances.Num() - 1, OverrideGeometryFilter)
1488   Объявляет — TMap<AInstancedFoliageActor*, TArray<const UFoliageType*>> UpdatedTypesByIFA;
1489   Объявляет — ULevel* CurrentLevel = InWorld->GetCurrentLevel();
1490   Перебор — for (TArray<FPotentialInstance>& Bucket : PotentialInstanceBuckets)
1492     Перебор — for (auto& PotentialInst : Bucket)
1494       Объявляет — FFoliageInstance Inst;
1495       Вызывает PotentialInst.PlaceInstance(InWorld, Settings, Inst, true)
1497       Объявляет — ULevel* LevelHint = PotentialInst.HitComponent ? PotentialInst.HitComponent->GetComponentLevel() : CurrentLevel;
1498       Вызывает check(LevelHint)
1499       Объявляет — AInstancedFoliageActor* TargetIFA = AInstancedFoliageActor::Get(InWorld, true, LevelHint, Inst.Location);
1502       Объявляет — TArray<const UFoliageType*>& UpdatedTypes = UpdatedTypesByIFA.FindOrAdd(TargetIFA);
1503       Если (!UpdatedTypes.Contains(PotentialInst.DesiredInstance.FoliageType))
1505         Вызывает UpdatedTypes.Add(PotentialInst.DesiredInstance.FoliageType)
1506         Вызывает TargetIFA->AddFoliageType(PotentialInst.DesiredInstance.FoliageType)
1512 Объявляет — bool bPlacedInstances = false;
1514 Цикл — for (int32 BucketIdx = 0; BucketIdx < NUM_INSTANCE_BUCKETS; BucketIdx++)
1516   Объявляет — TArray<FPotentialInstance>& PotentialInstances = PotentialInstanceBuckets[BucketIdx];
1517   Объявляет — float BucketFraction = (float)(BucketIdx + 1) / (float)NUM_INSTANCE_BUCKETS;
1521   Объявляет — const int32 BucketOffset = (ExistingInstanceBuckets.Num() ? ExistingInstanceBuckets[BucketIdx] : 0);
1522   Объявляет — int32 AdditionalInstances = FMath::Clamp<int32>(FMath::RoundToInt(BucketFraction * (float)(PotentialInstances.Num() - BucketOffset) * Pressure), 0, PotentialInstances.Num());
1525   Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageSpawnInstance)
1527   Объявляет — TArray<FFoliageInstance> PlacedInstances;
1528   Вызывает PlacedInstances.Reserve(AdditionalInstances)
1530   Цикл — for (int32 Idx = 0; Idx < AdditionalInstances; Idx++)
1532     Объявляет — FPotentialInstance& PotentialInstance = PotentialInstances[Idx];
1533     Объявляет — FFoliageInstance Inst;
1534     Если (PotentialInstance.PlaceInstance(InWorld, Settings, Inst))
1536       Записывает в Inst.ProceduralGuid значение PotentialInstance.DesiredInstance.ProceduralGuid
1537       Записывает в Inst.BaseComponent значение PotentialInstance.HitComponent
1538       Вызывает PlacedInstances.Add(MoveTemp(Inst))
1539       Записывает в bPlacedInstances значение true
1543   Вызывает SpawnFoliageInstance(InWorld, Settings, UISettings, PlacedInstances, InRebuildFoliageTree)
1547 Возвращает bPlacedInstances
```

<a id="sym-1035788"></a>

## FEdModeFoliage::AddSingleInstanceForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1550 · function

```
bool FEdModeFoliage::AddSingleInstanceForBrush(UWorld * InWorld,const UFoliageType * Settings,float Pressure)
```

AST · строки 1550–1568

```
1552 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageAddInstanceBrush)
1554 Объявляет — TArray<FDesiredFoliageInstance> DesiredInstances;
1555 Вызывает DesiredInstances.Reserve(1)
1558 Объявляет — FVector Start = BrushLocation + BrushNormal;
1559 Объявляет — FVector End = BrushLocation - BrushNormal;
1561 Объявляет — FDesiredFoliageInstance* DesiredInstance = new (DesiredInstances)FDesiredFoliageInstance(Start, End, Settings);
1564 Объявляет — TArray<int32> ExistingInstanceBuckets;
1565 Вызывает ExistingInstanceBuckets.AddZeroed(NUM_INSTANCE_BUCKETS)
1567 Возвращает AddInstancesImp(InWorld, Settings, DesiredInstances, ExistingInstanceBuckets, Pressure, &LandscapeLayerCaches, &UISettings, nullptr, false)
```

<a id="sym-1035789"></a>

## FEdModeFoliage::AddInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1571 · function

```
void FEdModeFoliage::AddInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,int32 DesiredInstanceCount,float Pressure)
```

AST · строки 1571–1628

```
1573 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageAddInstanceBrush)
1575 Объявляет — UWorld* World = GetWorld();
1576 Объявляет — const bool bHasValidLandscapeLayers = IsLandscapeLayersArrayValid(Settings->LandscapeLayers);
1578 Объявляет — TArray<int32> ExistingInstanceBuckets;
1579 Вызывает ExistingInstanceBuckets.AddZeroed(NUM_INSTANCE_BUCKETS)
1580 Объявляет — int32 NumExistingInstances = 0;
1582 Объявляет — auto AddingInstances = [this, &BrushSphere, &NumExistingInstances, &bHasValidLandscapeLayers, &ExistingInstanceBuckets](AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType) { TArray<int32> ExistingInstances; FoliageInfo->GetInstancesInsideSphere(BrushSphere, ExistingInstances); NumExistingInstances += ExistingInstances.Num(); if (bHasValidLandscapeLayers) { // Find the landscape weights of existing ExistingInstances for (int32 Idx : ExistingInstances) { FFoliageInstance& Instance = FoliageInfo->Instances[Idx]; auto InstanceBasePtr = IFA->InstanceBaseCache.GetInstanceBasePtr(Instance.BaseId); float HitWeight; if (GetMaxHitWeight(Instance.Location, InstanceBasePtr.Get(), FoliageType->LandscapeLayers, &LandscapeLayerCaches, HitWeight)) { // Add count to bucket. ExistingInstanceBuckets[FMath::RoundToInt(HitWeight * (float)(NUM_INSTANCE_BUCKETS - 1))]++; } } } else { // When not tied to a layer, put all the ExistingInstances in the last bucket. ExistingInstanceBuckets[NUM_INSTANCE_BUCKETS - 1] = NumExistingInstances; } return true; };
1612 Вызывает ForEachFoliageInfo(InWorld, Settings, BrushSphere, AddingInstances)
1614 Если (DesiredInstanceCount > NumExistingInstances)
1616   Объявляет — TArray<FDesiredFoliageInstance> DesiredInstances;
1617   Вызывает DesiredInstances.Reserve(DesiredInstanceCount)
1619   Цикл — for (int32 DesiredIdx = 0; DesiredIdx < DesiredInstanceCount; DesiredIdx++)
1621     Объявляет — FVector Start, End;
1622     Вызывает GetRandomVectorInBrush(Start, End)
1623     Объявляет — FDesiredFoliageInstance* DesiredInstance = new (DesiredInstances)FDesiredFoliageInstance(Start, End, Settings);
1626   Вызывает AddInstancesImp(InWorld, Settings, DesiredInstances, ExistingInstanceBuckets, Pressure, &LandscapeLayerCaches, &UISettings, nullptr, false)
```

<a id="sym-1035790"></a>

## FEdModeFoliage::AddInstancesForBrush::__anon77588ae70902

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1582 · function

```
FEdModeFoliage::AddInstancesForBrush::__anon77588ae70902(AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType)
```

Лямбда AST · строки 1582–1610

```
1582 Захват лямбды — [this, &BrushSphere, &NumExistingInstances, &bHasValidLandscapeLayers, &ExistingInstanceBuckets]
1584 Объявляет — TArray<int32> ExistingInstances;
1585 Вызывает FoliageInfo->GetInstancesInsideSphere(BrushSphere, ExistingInstances)
1586 Обновляет NumExistingInstances операцией += с ExistingInstances.Num()
1588 Если (bHasValidLandscapeLayers)
1591   Перебор — for (int32 Idx : ExistingInstances)
1593     Объявляет — FFoliageInstance& Instance = FoliageInfo->Instances[Idx];
1594     Объявляет — auto InstanceBasePtr = IFA->InstanceBaseCache.GetInstanceBasePtr(Instance.BaseId);
1595     Объявляет — float HitWeight;
1596     Если (GetMaxHitWeight(Instance.Location, InstanceBasePtr.Get(), FoliageType->LandscapeLayers, &LandscapeLayerCaches, HitWeight))
1599       Операция — ExistingInstanceBuckets[FMath::RoundToInt(HitWeight * (float)(NUM_INSTANCE_BUCKETS - 1))]++
1603 Иначе
1606   Записывает в ExistingInstanceBuckets[NUM_INSTANCE_BUCKETS - 1] значение NumExistingInstances
1609 Возвращает true
```

<a id="sym-1035791"></a>

## FEdModeFoliage::RemoveInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1631 · function

```
void FEdModeFoliage::RemoveInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,int32 DesiredInstanceCount,float Pressure)
```

AST · строки 1631–1716

```
1633 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageRemoveInstanceBrush)
1635 Операция — struct FInstancesToRemove { FFoliageInfo* FoliageInfo; TArray<int32> InstancesToRemove; }
1640 Объявляет — TArray<FInstancesToRemove> PotentialInstancesToRemove;
1641 Объявляет — int32 PotentialInstancesToRemoveCount = 0;
1644 Вызывает ForEachFoliageInfo(InWorld, Settings, BrushSphere, [&BrushSphere, &PotentialInstancesToRemove, &PotentialInstancesToRemoveCount](AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType) { TArray<int32> InstancesInsideSphere; FoliageInfo->GetInstancesInsideSphere(BrushSphere, InstancesInsideSphere); if (InstancesInsideSphere.Num() > 0) { PotentialInstancesToRemoveCount += InstancesInsideSphere.Num(); PotentialInstancesToRemove.Add({ FoliageInfo, MoveTemp(InstancesInsideSphere) }); } return true; })
1657 Объявляет — const int32 InstancesToRemoveCount = FMath::RoundToInt((float)(PotentialInstancesToRemoveCount - DesiredInstanceCount) * Pressure);
1658 Если (InstancesToRemoveCount <= 0)
1660   Завершает вызов без значения
1664 Объявляет — const int32 InstancesToKeepCount = PotentialInstancesToRemoveCount - InstancesToRemoveCount;
1667 Цикл — for (int32 i = 0; i < InstancesToKeepCount; i++)
1669   Объявляет — const int32 RemoveIndex = FMath::Rand() % PotentialInstancesToRemoveCount;
1670   Объявляет — int32 StartIndex = 0;
1673   Перебор — for (auto& [FoliageInfo, InstancesToRemove] : PotentialInstancesToRemove)
1675     Объявляет — const int32 LocalRemoveIndex = RemoveIndex - StartIndex;
1676     Если (InstancesToRemove.IsValidIndex(LocalRemoveIndex))
1678       Вызывает InstancesToRemove.RemoveAtSwap(LocalRemoveIndex, EAllowShrinking::No)
1679       Выходит из ближайшего цикла или switch — break;
1681     Обновляет StartIndex операцией += с InstancesToRemove.Num()
1683   Операция — PotentialInstancesToRemoveCount--
1686 Объявляет — FFoliagePaintingGeometryFilter GeometryFilterFunc(UISettings);
1689 Перебор — for (auto& [FoliageInfo, InstancesToRemove] : PotentialInstancesToRemove)
1691   Объявляет — AInstancedFoliageActor* IFA = FoliageInfo->IFA;
1693   Цикл — for (int32 Idx = 0; Idx < InstancesToRemove.Num(); Idx++)
1695     Объявляет — auto BaseId = FoliageInfo->Instances[InstancesToRemove[Idx]].BaseId;
1696     Объявляет — auto BasePtr = IFA->InstanceBaseCache.GetInstanceBasePtr(BaseId);
1697     Объявляет — UPrimitiveComponent* Base = Cast<UPrimitiveComponent>(BasePtr.Get());
1700     Если (Base && !GeometryFilterFunc(Base))
1703       Вызывает InstancesToRemove.RemoveAtSwap(Idx, EAllowShrinking::No)
1704       Операция — Idx--
1709   Если (InstancesToRemove.Num() > 0)
1711     Вызывает CurrentFoliageTraceBrushAffectedIFAs.Add(FoliageInfo->IFA)
1713     Вызывает FoliageInfo->RemoveInstances(InstancesToRemove, false)
```

<a id="sym-1035792"></a>

## FEdModeFoliage::RemoveInstancesForBrush::__anon77588ae70a02

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1645 · function

```
FEdModeFoliage::RemoveInstancesForBrush::__anon77588ae70a02(AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType)
```

Лямбда AST · строки 1645–1654

```
1644 Захват лямбды — [&BrushSphere, &PotentialInstancesToRemove, &PotentialInstancesToRemoveCount]
1646 Объявляет — TArray<int32> InstancesInsideSphere;
1647 Вызывает FoliageInfo->GetInstancesInsideSphere(BrushSphere, InstancesInsideSphere)
1648 Если (InstancesInsideSphere.Num() > 0)
1650   Обновляет PotentialInstancesToRemoveCount операцией += с InstancesInsideSphere.Num()
1651   Вызывает PotentialInstancesToRemove.Add({ FoliageInfo, MoveTemp(InstancesInsideSphere) })
1653 Возвращает true
```

<a id="sym-1035793"></a>

## FEdModeFoliage::SelectInstanceAtLocation

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1718 · function

```
void FEdModeFoliage::SelectInstanceAtLocation(UWorld * InWorld,const UFoliageType * Settings,const FVector & Location,bool bSelect)
```

AST · строки 1718–1740

```
1720 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
1721 Объявляет — const float WidthOfSphere = 10.f;
1722 Объявляет — FSphere SphereBounds(Location,WidthOfSphere);
1724 Объявляет — auto SelectInstances = [&Location, &bSelect](AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType) { int32 Instance; bool bResult; FoliageInfo->GetInstanceAtLocation(Location, Instance, bResult); if (bResult) { TArray<int32> Instances; Instances.Add(Instance); FoliageInfo->SelectInstances(bSelect, Instances); } return true; };
1738 Вызывает ForEachFoliageInfo(InWorld, Settings, SphereBounds, SelectInstances)
```

<a id="sym-1035794"></a>

## FEdModeFoliage::SelectInstanceAtLocation::__anon77588ae70b02

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1724 · function

```
FEdModeFoliage::SelectInstanceAtLocation::__anon77588ae70b02(AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType)
```

Лямбда AST · строки 1724–1737

```
1724 Захват лямбды — [&Location, &bSelect]
1726 Объявляет — int32 Instance;
1727 Объявляет — bool bResult;
1728 Вызывает FoliageInfo->GetInstanceAtLocation(Location, Instance, bResult)
1729 Если (bResult)
1731   Объявляет — TArray<int32> Instances;
1732   Вызывает Instances.Add(Instance)
1733   Вызывает FoliageInfo->SelectInstances(bSelect, Instances)
1736 Возвращает true
```

<a id="sym-1035795"></a>

## FEdModeFoliage::SelectInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1742 · function

```
void FEdModeFoliage::SelectInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,bool bSelect)
```

AST · строки 1742–1760

```
1744 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
1746 Объявляет — auto SelectInstances = [&BrushSphere, &bSelect](AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType) { TArray<int32> Instances; FoliageInfo->GetInstancesInsideSphere(BrushSphere, Instances); if (Instances.Num() == 0) { return true; } FoliageInfo->SelectInstances(bSelect, Instances); return true; };
1759 Вызывает ForEachFoliageInfo(InWorld, Settings, BrushSphere, SelectInstances)
```

<a id="sym-1035796"></a>

## FEdModeFoliage::SelectInstancesForBrush::__anon77588ae70c02

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1746 · function

```
FEdModeFoliage::SelectInstancesForBrush::__anon77588ae70c02(AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType)
```

Лямбда AST · строки 1746–1757

```
1746 Захват лямбды — [&BrushSphere, &bSelect]
1748 Объявляет — TArray<int32> Instances;
1749 Вызывает FoliageInfo->GetInstancesInsideSphere(BrushSphere, Instances)
1750 Если (Instances.Num() == 0)
1752   Возвращает true
1754 Вызывает FoliageInfo->SelectInstances(bSelect, Instances)
1756 Возвращает true
```

<a id="sym-1035797"></a>

## RefreshSceneOutliner

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1762 · function

```
void RefreshSceneOutliner()
```

AST · строки 1762–1778

```
1765 Объявляет — TWeakPtr<class ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
1766 Если (LevelEditor.IsValid())
1768   Объявляет — TArray<TWeakPtr<class ISceneOutliner>> SceneOutlinerPtrs = LevelEditor.Pin()->GetAllSceneOutliners();
1770   Перебор — for (TWeakPtr<class ISceneOutliner> SceneOutlinerPtr : SceneOutlinerPtrs)
1772     Если (TSharedPtr<class ISceneOutliner> SceneOutlinerPin = SceneOutlinerPtr.Pin())
1774       Вызывает SceneOutlinerPin->FullRefresh()
```

<a id="sym-1035798"></a>

## FEdModeFoliage::ExcludeFoliageActors

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1780 · function

```
void FEdModeFoliage::ExcludeFoliageActors(const TArray<const UFoliageType * > & FoliageTypes,bool bOnlyCurrentLevel)
```

AST · строки 1780–1813

```
1782 Объявляет — FScopedTransaction Transaction(LOCTEXT("ExcludeFoliageActors", "Exclude Actors from Foliage"));
1783 Объявляет — TMap<TSubclassOf<AActor>, const UFoliageType_Actor*> ActorFoliageTypes;
1784 Перебор — for (const UFoliageType* FoliageType : FoliageTypes)
1786   Если (const UFoliageType_Actor* ActorFoliageType = Cast<UFoliageType_Actor>(FoliageType))
1788     Вызывает ActorFoliageTypes.Add(ActorFoliageType->ActorClass, ActorFoliageType)
1793 Объявляет — UWorld* World = GetWorld();
1794 Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
1796   Объявляет — AInstancedFoliageActor* IFA = *It;
1798   Если (!bOnlyCurrentLevel || IFA->GetLevel() == World->GetCurrentLevel())
1800     Перебор — for (auto& Pair : ActorFoliageTypes)
1802       Если (FFoliageInfo* FoliageInfoPtr = IFA->FindInfo(Pair.Value))
1804         Вызывает IFA->Modify()
1805         Вызывает FoliageInfoPtr->ExcludeActors()
1806         Вызывает OnInstanceCountUpdated(Pair.Value)
1812 Вызывает RefreshSceneOutliner()
```

<a id="sym-1035799"></a>

## FEdModeFoliage::IncludeNonFoliageActors

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1815 · function

```
void FEdModeFoliage::IncludeNonFoliageActors(const TArray<const UFoliageType * > & FoliageTypes,bool bOnlyCurrentLevel)
```

AST · строки 1815–1877

```
1817 Объявляет — FScopedTransaction Transaction(LOCTEXT("IncludeNonFoliageActors", "Include Actors into Foliage"));
1818 Объявляет — TMap<const UClass*, const UFoliageType_Actor*> ActorFoliageTypes;
1819 Перебор — for (const UFoliageType* FoliageType : FoliageTypes)
1821   Если (const UFoliageType_Actor* ActorFoliageType = Cast<UFoliageType_Actor>(FoliageType))
1823     Вызывает ActorFoliageTypes.Add(ActorFoliageType->ActorClass.Get(), ActorFoliageType)
1827 Объявляет — TSet<const UFoliageType*> UpdateFoliageTypes;
1830 Объявляет — UWorld* World = GetWorld();
1831 Объявляет — const int32 NumLevels = World->GetNumLevels();
1832 Цикл — for (int32 LevelIdx = 0; LevelIdx < NumLevels; ++LevelIdx)
1834   Объявляет — ULevel* Level = World->GetLevel(LevelIdx);
1835   Если (!bOnlyCurrentLevel || Level == World->GetCurrentLevel())
1837     Объявляет — AInstancedFoliageActor* IFA = nullptr;
1839     Цикл — for (auto ActorIterator = Level->Actors.CreateIterator(); ActorIterator; ++ActorIterator)
1841       Объявляет — AActor* CurrentActor = *ActorIterator;
1842       Если (CurrentActor)
1844         Если (const UFoliageType_Actor** FoliageTypePtr = ActorFoliageTypes.Find(CurrentActor->GetClass()))
1846           Если (const UFoliageType* FoliageType = *FoliageTypePtr)
1848             Если (IFA == nullptr)
1850               Записывает в IFA значение AInstancedFoliageActor::GetInstancedFoliageActorForLevel(Level, true)
1855             Объявляет — FFoliageInfo* FoliageInfo;
1856             Вызывает IFA->Modify()
1857             Вызывает IFA->AddFoliageType(FoliageType, &FoliageInfo)
1858             Если (FoliageInfo)
1861               Вызывает FoliageInfo->IncludeActor(FoliageType, CurrentActor)
1862               Вызывает UpdateFoliageTypes.Add(FoliageType)
1871 Перебор — for (const UFoliageType* FoliageType : UpdateFoliageTypes)
1873   Вызывает OnInstanceCountUpdated(FoliageType)
1876 Вызывает RefreshSceneOutliner()
```

<a id="sym-1035800"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1879 · function

```
void FEdModeFoliage::SelectInstances(const TArray<const UFoliageType * > & FoliageTypes,bool bSelect)
```

AST · строки 1879–1886

```
1881 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
1882 Перебор — for (const UFoliageType* FoliageType : FoliageTypes)
1884   Вызывает SelectInstances(FoliageType, bSelect)
```

<a id="sym-1035801"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1888 · function

```
void FEdModeFoliage::SelectInstances(const UFoliageType * Settings,bool bSelect)
```

AST · строки 1888–1891

```
1890 Вызывает SelectInstances(GetWorld(), Settings, bSelect)
```

<a id="sym-1035802"></a>

## FEdModeFoliage::FocusSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1893 · function

```
void FEdModeFoliage::FocusSelectedInstances() const
```

AST · строки 1893–1903

```
1895 Объявляет — UWorld* World = GetWorld();
1896 Объявляет — FBox SelectionBoundingBox(EForceInit::ForceInit);
1897 Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
1899   Объявляет — AInstancedFoliageActor* IFA = *It;
1900   Обновляет SelectionBoundingBox операцией += с IFA->GetSelectionBoundingBox()
1902 Вызывает GEditor->MoveViewportCamerasToBox(SelectionBoundingBox, true)
```

<a id="sym-1035803"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1905 · function

```
void FEdModeFoliage::SelectInstances(UWorld * InWorld,bool bSelect)
```

AST · строки 1905–1919

```
1907 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
1908 Перебор — for (auto& FoliageMeshUI : FoliageMeshList)
1910   Объявляет — UFoliageType* Settings = FoliageMeshUI->Settings;
1912   Если (bSelect && !Settings->IsSelected)
1914     Переходит к следующей итерации — continue;
1917   Вызывает SelectInstances(InWorld, Settings, bSelect)
```

<a id="sym-1035804"></a>

## FEdModeFoliage::SelectInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1921 · function

```
void FEdModeFoliage::SelectInstances(UWorld * InWorld,const UFoliageType * Settings,bool bSelect)
```

AST · строки 1921–1931

```
1923 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
1924 Цикл — for (FFoliageInfoIterator It(InWorld, Settings); It; ++It)
1926   Объявляет — FFoliageInfo* FoliageInfo = (*It);
1927   Объявляет — AInstancedFoliageActor* IFA = It.GetActor();
1929   Вызывает FoliageInfo->SelectInstances(bSelect)
```

<a id="sym-1035805"></a>

## FEdModeFoliage::ApplySelection

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1933 · function

```
void FEdModeFoliage::ApplySelection(UWorld * InWorld,bool bApply)
```

AST · строки 1933–1943

```
1935 Вызывает GEditor->SelectNone(true, true)
1937 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
1938 Цикл — for (TActorIterator<AInstancedFoliageActor> It(GetWorld()); It; ++It)
1940   Объявляет — AInstancedFoliageActor* IFA = *It;
1941   Вызывает IFA->ApplySelection(bApply)
```

<a id="sym-1035806"></a>

## FEdModeFoliage::UpdateInstancePartitioning

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1945 · function

```
void FEdModeFoliage::UpdateInstancePartitioning(UWorld * InWorld)
```

AST · строки 1945–1949

```
1947 Вызывает check(!bMoving)
1948 Вызывает AInstancedFoliageActor::UpdateInstancePartitioning(InWorld)
```

<a id="sym-1035807"></a>

## FEdModeFoliage::PostTransformSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1951 · function

```
void FEdModeFoliage::PostTransformSelectedInstances(UWorld * InWorld)
```

AST · строки 1951–1978

```
1953 Если (!bMoving)
1955   Завершает вызов без значения
1958 Записывает в bMoving значение false
1959 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
1961   Объявляет — AInstancedFoliageActor* IFA = *It;
1962   Объявляет — bool bFoundSelection = false;
1964   Вызывает IFA->ForEachFoliageInfo([](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { TArray<int32> SelectedIndices = FoliageInfo.SelectedIndices.Array(); if (SelectedIndices.Num() > 0) { const bool bFinished = true; FoliageInfo.PostMoveInstances(SelectedIndices, bFinished); } return true; // continue iteration })
1977 Вызывает UpdateInstancePartitioning(GetWorld())
```

<a id="sym-1035808"></a>

## FEdModeFoliage::PostTransformSelectedInstances::__anon77588ae70d02

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1965 · function

```
FEdModeFoliage::PostTransformSelectedInstances::__anon77588ae70d02(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 1965–1974

```
1964 Захват лямбды — []
1966 Объявляет — TArray<int32> SelectedIndices = FoliageInfo.SelectedIndices.Array();
1968 Если (SelectedIndices.Num() > 0)
1970   Объявляет — const bool bFinished = true;
1971   Вызывает FoliageInfo.PostMoveInstances(SelectedIndices, bFinished)
1973 Возвращает true
```

<a id="sym-1035809"></a>

## FEdModeFoliage::TransformSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1980 · function

```
void FEdModeFoliage::TransformSelectedInstances(UWorld * InWorld,const FVector & InDrag,const FRotator & InRot,const FVector & InScale,bool bDuplicate)
```

AST · строки 1980–2038

```
1982 Объявляет — bool bDidMoveFoliage = false;
1983 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
1985   Объявляет — AInstancedFoliageActor* IFA = *It;
1986   Объявляет — bool bFoundSelection = false;
1988   Вызывает IFA->ForEachFoliageInfo([this, IFA, &bDidMoveFoliage, &bFoundSelection, InDrag, InRot, InScale, bDuplicate](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { TArray<int32> SelectedIndices = FoliageInfo.SelectedIndices.Array(); if (SelectedIndices.Num() > 0) { // Mark actor once we found selection if (!bFoundSelection) { IFA->Modify(); bFoundSelection = true; } if (bDuplicate) { FoliageInfo.DuplicateInstances(FoliageType, SelectedIndices); OnInstanceCountUpdated(FoliageType); } if (!bMoving) { FoliageInfo.PreMoveInstances(SelectedIndices); } bDidMoveFoliage = true; for (int32 SelectedInstanceIdx : SelectedIndices) { FFoliageInstance& Instance = FoliageInfo.Instances[SelectedInstanceIdx]; Instance.Location += InDrag; Instance.ZOffset = 0.f; Instance.Rotation += InRot; Instance.DrawScale3D += (FVector3f)InScale; } FoliageInfo.PostMoveInstances(SelectedIndices, /*bFinished*/false); FoliageInfo.PreMoveInstances(SelectedIndices); } return true; // continue iteration })
2028   Если (bFoundSelection)
2030     Вызывает IFA->MarkComponentsRenderStateDirty()
2034 Если (bDidMoveFoliage)
2036   Записывает в bMoving значение true
```

<a id="sym-1035810"></a>

## FEdModeFoliage::TransformSelectedInstances::__anon77588ae70e02

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 1989 · function

```
FEdModeFoliage::TransformSelectedInstances::__anon77588ae70e02(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 1989–2026

```
1988 Захват лямбды — [this, IFA, &bDidMoveFoliage, &bFoundSelection, InDrag, InRot, InScale, bDuplicate]
1990 Объявляет — TArray<int32> SelectedIndices = FoliageInfo.SelectedIndices.Array();
1992 Если (SelectedIndices.Num() > 0)
1995   Если (!bFoundSelection)
1997     Вызывает IFA->Modify()
1998     Записывает в bFoundSelection значение true
2001   Если (bDuplicate)
2003     Вызывает FoliageInfo.DuplicateInstances(FoliageType, SelectedIndices)
2004     Вызывает OnInstanceCountUpdated(FoliageType)
2007   Если (!bMoving)
2009     Вызывает FoliageInfo.PreMoveInstances(SelectedIndices)
2011   Записывает в bDidMoveFoliage значение true
2013   Перебор — for (int32 SelectedInstanceIdx : SelectedIndices)
2015     Объявляет — FFoliageInstance& Instance = FoliageInfo.Instances[SelectedInstanceIdx];
2016     Обновляет Instance.Location операцией += с InDrag
2017     Записывает в Instance.ZOffset значение 0.f
2018     Обновляет Instance.Rotation операцией += с InRot
2019     Обновляет Instance.DrawScale3D операцией += с (FVector3f)InScale
2022   Вызывает FoliageInfo.PostMoveInstances(SelectedIndices, /*bFinished*/false)
2023   Вызывает FoliageInfo.PreMoveInstances(SelectedIndices)
2025 Возвращает true
```

<a id="sym-1035811"></a>

## FEdModeFoliage::GetSelectionLocation

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2040 · function

```
bool FEdModeFoliage::GetSelectionLocation(UWorld * InWorld,FVector & OutLocation) const
```

AST · строки 2040–2057

```
2042 Объявляет — FBox OutBox(EForceInit::ForceInit);
2043 Объявляет — bool bHasSelection = false;
2045 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
2047   Объявляет — AInstancedFoliageActor* IFA = *It;
2048   Обновляет bHasSelection операцией |= с (IFA && IFA->GetSelectionLocation(OutBox))
2051 Если (bHasSelection)
2053   Записывает в OutLocation значение OutBox.GetCenter()
2056 Возвращает bHasSelection
```

<a id="sym-1035812"></a>

## FEdModeFoliage::UpdateWidgetLocationToInstanceSelection

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2059 · function

```
void FEdModeFoliage::UpdateWidgetLocationToInstanceSelection()
```

AST · строки 2059–2066

```
2061 Объявляет — FVector SelectionLocation = FVector::ZeroVector;
2062 Если (GetSelectionLocation(GetWorld(), SelectionLocation))
2064   Записывает в Owner->PivotLocation значение Owner->SnappedLocation = SelectionLocation
```

<a id="sym-1035813"></a>

## FEdModeFoliage::RemoveSelectedInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2068 · function

```
void FEdModeFoliage::RemoveSelectedInstances(UWorld * InWorld)
```

AST · строки 2068–2113

```
2070 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_EditTransaction", "Foliage Editing"));
2072 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
2074   Объявляет — AInstancedFoliageActor* IFA = *It;
2075   Объявляет — bool bHasSelection = false;
2076   Перебор — for (auto& MeshPair : IFA->GetFoliageInfos())
2078     Если (MeshPair.Value->SelectedIndices.Num())
2080       Записывает в bHasSelection значение true
2081       Выходит из ближайшего цикла или switch — break;
2085   Если (bHasSelection)
2087     Вызывает IFA->Modify()
2088     Вызывает IFA->ForEachFoliageInfo([this](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { if (FoliageInfo.SelectedIndices.Num() > 0) { TArray<int32> InstancesToDelete = FoliageInfo.SelectedIndices.Array(); // Make sure that any moving instances to be removed are added back to the hash. if (bMoving) { TArray<int32> MovingInstancesToDelete = FoliageInfo.SelectedIndices.Intersect(FoliageInfo.MovingInstances).Array(); if (MovingInstancesToDelete.Num()) { FoliageInfo.PostMoveInstances(MovingInstancesToDelete, /*bFinished*/true); } } FoliageInfo.RemoveInstances(InstancesToDelete, true); OnInstanceCountUpdated(FoliageType); } return true; // continue iteration })
```

<a id="sym-1035814"></a>

## FEdModeFoliage::RemoveSelectedInstances::__anon77588ae70f02

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2089 · function

```
FEdModeFoliage::RemoveSelectedInstances::__anon77588ae70f02(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 2089–2110

```
2088 Захват лямбды — [this]
2090 Если (FoliageInfo.SelectedIndices.Num() > 0)
2092   Объявляет — TArray<int32> InstancesToDelete = FoliageInfo.SelectedIndices.Array();
2095   Если (bMoving)
2097     Объявляет — TArray<int32> MovingInstancesToDelete = FoliageInfo.SelectedIndices.Intersect(FoliageInfo.MovingInstances).Array();
2099     Если (MovingInstancesToDelete.Num())
2101       Вызывает FoliageInfo.PostMoveInstances(MovingInstancesToDelete, /*bFinished*/true)
2105   Вызывает FoliageInfo.RemoveInstances(InstancesToDelete, true)
2107   Вызывает OnInstanceCountUpdated(FoliageType)
2109 Возвращает true
```

<a id="sym-1035815"></a>

## FEdModeFoliage::GetFoliageTypeFilters

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2115 · function

```
void FEdModeFoliage::GetFoliageTypeFilters(TArray<const UClass * > & OutFilters) const
```

AST · строки 2115–2124

```
2117 Вызывает OutFilters.Add(UFoliageType_InstancedStaticMesh::StaticClass())
2118 Если (GetWorld()->IsPartitionedWorld())
2120   Завершает вызов без значения
2123 Вызывает OutFilters.Add(UFoliageType_Actor::StaticClass())
```

<a id="sym-1035816"></a>

## FEdModeFoliage::GetSelectedInstanceFoliageTypes

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2126 · function

```
void FEdModeFoliage::GetSelectedInstanceFoliageTypes(TArray<const UFoliageType * > & OutFoliageTypes) const
```

AST · строки 2126–2140

```
2128 Цикл — for (TActorIterator<AInstancedFoliageActor> It(GetWorld()); It; ++It)
2130   Объявляет — AInstancedFoliageActor* IFA = *It;
2131   Объявляет — bool bHasSelection = false;
2132   Перебор — for (auto& MeshPair : IFA->GetFoliageInfos())
2134     Если (MeshPair.Value->SelectedIndices.Num())
2136       Вызывает OutFoliageTypes.AddUnique(MeshPair.Key)
```

<a id="sym-1035817"></a>

## FEdModeFoliage::SelectInvalidInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2147 · function

```
void FEdModeFoliage::SelectInvalidInstances(const TArray<const UFoliageType * > & FoliageTypes)
```

AST · строки 2147–2154

```
2149 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
2150 Перебор — for (const UFoliageType* FoliageType : FoliageTypes)
2152   Вызывает SelectInvalidInstances(FoliageType)
```

<a id="sym-1035818"></a>

## FEdModeFoliage::SelectInvalidInstances

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2156 · function

```
void FEdModeFoliage::SelectInvalidInstances(const UFoliageType * Settings)
```

AST · строки 2156–2236

```
2158 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
2159 Объявляет — UWorld* InWorld = GetWorld();
2161 Объявляет — FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(FoliageGroundCheck), true);
2162 Записывает в QueryParams.bReturnFaceIndex значение false
2163 Объявляет — FCollisionShape SphereShape;
2164 Вызывает SphereShape.SetSphere(0.f)
2165 Объявляет — float InstanceOffGroundLocalThreshold = CVarOffGroundTreshold.GetValueOnGameThread();
2167 Цикл — for (FFoliageInfoIterator It(InWorld, Settings); It; ++It)
2169   Объявляет — FFoliageInfo* FoliageInfo = (*It);
2170   Объявляет — AInstancedFoliageActor* IFA = It.GetActor();
2171   Объявляет — int32 NumInstances = FoliageInfo->Instances.Num();
2172   Объявляет — TArray<FHitResult> Hits;
2172   Вызывает Hits.Reserve(16)
2174   Объявляет — TArray<int32> InvalidInstances;
2176   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumInstances; ++InstanceIdx)
2178     Объявляет — FFoliageInstance& Instance = FoliageInfo->Instances[InstanceIdx];
2179     Объявляет — UActorComponent* CurrentInstanceBase = IFA->InstanceBaseCache.GetInstanceBasePtr(Instance.BaseId).Get();
2181     Объявляет — bool bInvalidInstance = FoliageInfo->ShouldAttachToBaseComponent() || (!FoliageInfo->ShouldAttachToBaseComponent() && CurrentInstanceBase != nullptr);
2182     Если (FoliageInfo->ShouldAttachToBaseComponent() && CurrentInstanceBase != nullptr)
2184       Объявляет — FVector InstanceTraceRange = Instance.GetInstanceWorldTransform().TransformVector(FVector(0.f, 0.f, 1000.f));
2185       Объявляет — FVector Start = Instance.Location + InstanceTraceRange;
2186       Объявляет — FVector End = Instance.Location - InstanceTraceRange;
2188       Вызывает InWorld->SweepMultiByObjectType(Hits, Start, End, FQuat::Identity, FCollisionObjectQueryParams(ECC_WorldStatic), SphereShape, QueryParams)
2190       Перебор — for (const FHitResult& Hit : Hits)
2192         Объявляет — UPrimitiveComponent* HitComponent = Hit.GetComponent();
2193         Вызывает check(HitComponent)
2195         Если (HitComponent->IsCreatedByConstructionScript())
2197           Переходит к следующей итерации — continue;
2200         Объявляет — UModelComponent* ModelComponent = Cast<UModelComponent>(HitComponent);
2201         Если (ModelComponent)
2203           Объявляет — ABrush* BrushActor = ModelComponent->GetModel()->FindBrush((FVector3f)Hit.Location);
2204           Если (BrushActor)
2206             Записывает в HitComponent значение BrushActor->GetBrushComponent()
2210         Если (HitComponent == CurrentInstanceBase)
2212           Объявляет — FVector InstanceWorldZOffset = Instance.GetInstanceWorldTransform().TransformVector(FVector(0.f, 0.f, Instance.ZOffset));
2213           Объявляет — FVector::FReal DistanceToGround = FVector::Dist(Instance.Location, Hit.Location + InstanceWorldZOffset);
2214           Объявляет — FVector::FReal InstanceWorldTreshold = Instance.GetInstanceWorldTransform().TransformVector(FVector(0.f, 0.f, InstanceOffGroundLocalThreshold)).Size();
2216           Если ((DistanceToGround - InstanceWorldTreshold) <= KINDA_SMALL_NUMBER)
2218             Записывает в bInvalidInstance значение false
2219             Выходит из ближайшего цикла или switch — break;
2225     Если (bInvalidInstance)
2227       Вызывает InvalidInstances.Add(InstanceIdx)
2231   Если (InvalidInstances.Num() > 0)
2233     Вызывает FoliageInfo->SelectInstances(true, InvalidInstances)
```

<a id="sym-1035819"></a>

## FEdModeFoliage::AdjustBrushRadius

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2238 · function

```
void FEdModeFoliage::AdjustBrushRadius(float Multiplier)
```

AST · строки 2238–2250

```
2240 Если (UISettings.IsInAnySingleInstantiationMode())
2242   Завершает вызов без значения
2245 Объявляет — const float PercentageChange = 0.05f;
2246 Объявляет — const float CurrentBrushRadius = UISettings.GetRadius();
2248 Объявляет — float NewValue = CurrentBrushRadius * (1 + PercentageChange * Multiplier);
2249 Вызывает UISettings.SetRadius(FMath::Clamp(NewValue, 0.1f, 8192.0f))
```

<a id="sym-1035820"></a>

## FEdModeFoliage::AdjustPaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2252 · function

```
void FEdModeFoliage::AdjustPaintDensity(float Multiplier)
```

AST · строки 2252–2263

```
2254 Если (UISettings.IsInAnySingleInstantiationMode())
2256   Завершает вызов без значения
2259 Объявляет — const float AdjustmentAmount = 0.02f;
2260 Объявляет — const float CurrentDensity = UISettings.GetPaintDensity();
2262 Вызывает UISettings.SetPaintDensity(FMath::Clamp(CurrentDensity + AdjustmentAmount * Multiplier, 0.0f, 1.0f))
```

<a id="sym-1035821"></a>

## FEdModeFoliage::AdjustUnpaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2265 · function

```
void FEdModeFoliage::AdjustUnpaintDensity(float Multiplier)
```

AST · строки 2265–2276

```
2267 Если (UISettings.IsInAnySingleInstantiationMode())
2269   Завершает вызов без значения
2272 Объявляет — const float AdjustmentAmount = 0.02f;
2273 Объявляет — const float CurrentDensity = UISettings.GetUnpaintDensity();
2275 Вызывает UISettings.SetUnpaintDensity(FMath::Clamp(CurrentDensity + AdjustmentAmount * Multiplier, 0.0f, 1.0f))
```

<a id="sym-1035822"></a>

## FEdModeFoliage::ReapplyInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2278 · function

```
void FEdModeFoliage::ReapplyInstancesForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,float Pressure,bool bSingleInstanceMode)
```

AST · строки 2278–2289

```
2281 Вызывает ReapplyInstancesDensityForBrush(InWorld, Settings, BrushSphere, Pressure)
2283 Объявляет — auto ReapplyInstances = [this, &InWorld, &BrushSphere, &Pressure, &bSingleInstanceMode](AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType) { ReapplyInstancesForBrush(InWorld, IFA, FoliageType, FoliageInfo, BrushSphere, Pressure, bSingleInstanceMode); return true; };
2288 Вызывает ForEachFoliageInfo(InWorld, Settings, BrushSphere, ReapplyInstances)
```

<a id="sym-1035823"></a>

## FEdModeFoliage::ReapplyInstancesForBrush::__anon77588ae71002

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2283 · function

```
FEdModeFoliage::ReapplyInstancesForBrush::__anon77588ae71002(AInstancedFoliageActor* IFA, FFoliageInfo* FoliageInfo, const UFoliageType* FoliageType)
```

Лямбда AST · строки 2283–2287

```
2283 Захват лямбды — [this, &InWorld, &BrushSphere, &Pressure, &bSingleInstanceMode]
2285 Вызывает ReapplyInstancesForBrush(InWorld, IFA, FoliageType, FoliageInfo, BrushSphere, Pressure, bSingleInstanceMode)
2286 Возвращает true
```

<a id="sym-1035824"></a>

## FEdModeFoliage::ReapplyInstancesForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2292 · function

```
void FEdModeFoliage::ReapplyInstancesForBrush(UWorld * InWorld,AInstancedFoliageActor * IFA,const UFoliageType * Settings,FFoliageInfo * FoliageInfo,const FSphere & BrushSphere,float Pressure,bool bSingleInstanceMode)
```

AST · строки 2292–2599

```
2294 Объявляет — TArray<int32> ExistingInstances;
2295 Вызывает FoliageInfo->GetInstancesInsideSphere(BrushSphere, ExistingInstances)
2297 Объявляет — const FDoubleInterval HeightInterval(Settings->Height.Min, Settings->Height.Max);
2298 Объявляет — bool bUpdated = false;
2299 Объявляет — TArray<int32> UpdatedInstances;
2300 Объявляет — TSet<int32> InstancesToDelete;
2302 Вызывает IFA->Modify()
2304 Цикл — for (int32 Idx = 0; Idx < ExistingInstances.Num(); Idx++)
2306   Объявляет — int32 InstanceIndex = ExistingInstances[Idx];
2307   Объявляет — FFoliageInstance& Instance = FoliageInfo->Instances[InstanceIndex];
2309   Если ((Instance.Flags & FOLIAGE_Readjusted) == 0)
2312     Обновляет Instance.Flags операцией |= с FOLIAGE_Readjusted
2315     Объявляет — bool bReapplyLocation = false;
2316     Объявляет — FVector OldInstanceLocation = Instance.Location;
2319     Если (FMath::Abs(Instance.ZOffset) > KINDA_SMALL_NUMBER)
2321       Записывает в Instance.Location значение Instance.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, -Instance.ZOffset))
2322       Записывает в bReapplyLocation значение true
2327     Объявляет — bool bReapplyNormal = false;
2330     Если (Settings->ReapplyAlignToNormal)
2332       Если (Settings->AlignToNormal)
2334         Если ((Instance.Flags & FOLIAGE_AlignToNormal) == 0)
2336           Записывает в bReapplyNormal значение true
2337           Записывает в bUpdated значение true
2340       Иначе
2342         Если (Instance.Flags & FOLIAGE_AlignToNormal)
2344           Записывает в Instance.Rotation значение Instance.PreAlignRotation
2345           Обновляет Instance.Flags операцией &= с (~FOLIAGE_AlignToNormal)
2346           Записывает в bUpdated значение true
2352     Если (Settings->ReapplyRandomYaw)
2354       Если (Settings->RandomYaw)
2356         Если (Instance.Flags & FOLIAGE_NoRandomYaw)
2359           Если (!bReapplyNormal && (Instance.Flags & FOLIAGE_AlignToNormal))
2361             Записывает в Instance.Rotation значение Instance.PreAlignRotation
2362             Записывает в bReapplyNormal значение true
2364           Записывает в Instance.Rotation.Yaw значение FMath::FRand() * 360.f
2365           Обновляет Instance.Flags операцией &= с (~FOLIAGE_NoRandomYaw)
2366           Записывает в bUpdated значение true
2369       Иначе
2371         Если ((Instance.Flags & FOLIAGE_NoRandomYaw) == 0)
2374           Если (!bReapplyNormal && (Instance.Flags & FOLIAGE_AlignToNormal))
2376             Записывает в Instance.Rotation значение Instance.PreAlignRotation
2377             Записывает в bReapplyNormal значение true
2379           Записывает в Instance.Rotation.Yaw значение 0.f
2380           Обновляет Instance.Flags операцией |= с FOLIAGE_NoRandomYaw
2381           Записывает в bUpdated значение true
2387     Если (Settings->ReapplyRandomPitchAngle)
2390       Если (!bReapplyNormal && (Instance.Flags & FOLIAGE_AlignToNormal))
2392         Записывает в Instance.Rotation значение Instance.PreAlignRotation
2393         Записывает в bReapplyNormal значение true
2396       Записывает в Instance.Rotation.Pitch значение FMath::FRand() * Settings->RandomPitchAngle
2397       Обновляет Instance.Flags операцией |= с FOLIAGE_NoRandomYaw
2399       Записывает в bUpdated значение true
2403     Если (Settings->ReapplyScaling)
2405       Объявляет — FVector3f NewScale = Settings->GetRandomScale();
2407       Если (Settings->ReapplyScaleX)
2409         Если (Settings->Scaling == EFoliageScaling::Uniform)
2411           Записывает в Instance.DrawScale3D значение NewScale
2413         Иначе
2415           Записывает в Instance.DrawScale3D.X значение NewScale.X
2417         Записывает в bUpdated значение true
2420       Если (Settings->ReapplyScaleY)
2422         Записывает в Instance.DrawScale3D.Y значение NewScale.Y
2423         Записывает в bUpdated значение true
2426       Если (Settings->ReapplyScaleZ)
2428         Записывает в Instance.DrawScale3D.Z значение NewScale.Z
2429         Записывает в bUpdated значение true
2434     Если (Settings->ReapplyZOffset)
2436       Записывает в Instance.ZOffset значение Settings->ZOffset.Interpolate(FMath::FRand())
2437       Записывает в bUpdated значение true
2441     Если (bReapplyNormal || Settings->ReapplyGroundSlope || Settings->ReapplyVertexColorMask || (Settings->ReapplyLandscapeLayers && IsLandscapeLayersArrayValid(Settings->LandscapeLayers)))
2443       Объявляет — FHitResult Hit;
2444       Объявляет — static const FName NAME_ReapplyInstancesForBrush = TEXT("ReapplyInstancesForBrush");
2447       Объявляет — FVector ZAxis = Instance.Rotation.Quaternion().GetAxisZ();
2448       Объявляет — FVector Start = Instance.Location + 16.f * ZAxis;
2449       Объявляет — FVector End = Instance.Location - 16.f * ZAxis;
2450       Если (AInstancedFoliageActor::FoliageTrace(InWorld, Hit, FDesiredFoliageInstance(Start, End, Settings), NAME_ReapplyInstancesForBrush, /* bReturnFaceIndex */ true, FFoliageTraceFilterFunc(), /*bAverageNormal*/ true))
2453         Если (bReapplyNormal)
2455           Записывает в Instance.PreAlignRotation значение Instance.Rotation
2456           Вызывает Instance.AlignToNormal(Hit.Normal, Settings->AlignMaxAngle)
2460         Если (Settings->ReapplyGroundSlope)
2462           Если (!IsWithinSlopeAngle(Hit.Normal.Z, Settings->GroundSlopeAngle.Min, Settings->GroundSlopeAngle.Max))
2464             Вызывает InstancesToDelete.Add(InstanceIndex)
2465             Если (bReapplyLocation)
2468               Записывает в Instance.Location значение OldInstanceLocation
2470             Переходит к следующей итерации — continue;
2475         Если (Settings->ReapplyLandscapeLayers && IsLandscapeLayersArrayValid(Settings->LandscapeLayers))
2477           Объявляет — float HitWeight = 1.f;
2478           Если (GetMaxHitWeight(Hit.Location, Hit.GetComponent(), Settings->LandscapeLayers, &LandscapeLayerCaches, HitWeight))
2480             Если (IsFilteredByWeight(HitWeight, Settings->MinimumLayerWeight))
2482               Вызывает InstancesToDelete.Add(InstanceIndex)
2483               Если (bReapplyLocation)
2486                 Записывает в Instance.Location значение OldInstanceLocation
2488               Переходит к следующей итерации — continue;
2494         Если (Settings->ReapplyVertexColorMask)
2496           Если (Hit.FaceIndex != INDEX_NONE && IsUsingVertexColorMask(Settings))
2498             Объявляет — UStaticMeshComponent* HitStaticMeshComponent = Cast<UStaticMeshComponent>(Hit.Component.Get());
2499             Если (HitStaticMeshComponent)
2501               Объявляет — FColor VertexColor;
2502               Если (GetStaticMeshVertexColorForHit(HitStaticMeshComponent, Hit.FaceIndex, Hit.Location, VertexColor))
2504                 Если (!CheckVertexColor(Settings, VertexColor))
2506                   Вызывает InstancesToDelete.Add(InstanceIndex)
2507                   Если (bReapplyLocation)
2510                     Записывает в Instance.Location значение OldInstanceLocation
2512                   Переходит к следующей итерации — continue;
2522     Если (Settings->ReapplyHeight)
2524       Если (!HeightInterval.Contains(Instance.Location.Z))
2526         Вызывает InstancesToDelete.Add(InstanceIndex)
2527         Если (bReapplyLocation)
2530           Записывает в Instance.Location значение OldInstanceLocation
2532         Переходит к следующей итерации — continue;
2536     Если (bUpdated && FMath::Abs(Instance.ZOffset) > KINDA_SMALL_NUMBER)
2539       Записывает в Instance.Location значение Instance.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, Instance.ZOffset))
2540       Записывает в bReapplyLocation значение true
2544     Если (bReapplyLocation)
2546       Вызывает FoliageInfo->InstanceHash->RemoveInstance(OldInstanceLocation, InstanceIndex)
2547       Вызывает FoliageInfo->InstanceHash->InsertInstance(Instance.Location, InstanceIndex)
2550     Объявляет — const float SettingsRadius = Settings->GetRadius(bSingleInstanceMode);
2552     Если (Settings->ReapplyRadius && SettingsRadius > 0.f)
2554       Если (FoliageInfo->CheckForOverlappingInstanceExcluding(InstanceIndex, SettingsRadius, InstancesToDelete))
2556         Вызывает InstancesToDelete.Add(InstanceIndex)
2557         Переходит к следующей итерации — continue;
2562     Если (Settings->ReapplyCollisionWithWorld)
2564       Объявляет — FHitResult Hit;
2565       Объявляет — static const FName NAME_ReapplyInstancesForBrush = TEXT("ReapplyCollisionWithWorld");
2566       Объявляет — FVector Start = Instance.Location + FVector(0.f, 0.f, 16.f);
2567       Объявляет — FVector End = Instance.Location - FVector(0.f, 0.f, 16.f);
2568       Если (AInstancedFoliageActor::FoliageTrace(InWorld, Hit, FDesiredFoliageInstance(Start, End, Settings), NAME_ReapplyInstancesForBrush))
2570         Если (!AInstancedFoliageActor::CheckCollisionWithWorld(InWorld, Settings, Instance, Hit.Normal, Hit.Location, Hit.Component.Get()))
2572           Вызывает InstancesToDelete.Add(InstanceIndex)
2573           Переходит к следующей итерации — continue;
2576       Иначе
2578         Вызывает InstancesToDelete.Add(InstanceIndex)
2582     Если (bUpdated)
2584       Вызывает UpdatedInstances.Add(InstanceIndex)
2589 Если (UpdatedInstances.Num() > 0)
2591   Вызывает FoliageInfo->PostUpdateInstances(UpdatedInstances)
2592   Вызывает IFA->RegisterAllComponents()
2595 Если (InstancesToDelete.Num())
2597   Вызывает FoliageInfo->RemoveInstances(InstancesToDelete.Array(), true)
```

<a id="sym-1035825"></a>

## FEdModeFoliage::ReapplyInstancesDensityForBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2601 · function

```
void FEdModeFoliage::ReapplyInstancesDensityForBrush(UWorld * InWorld,const UFoliageType * Settings,const FSphere & BrushSphere,float Pressure)
```

AST · строки 2601–2626

```
2603 Если (Settings->ReapplyDensity && !FMath::IsNearlyEqual(Settings->DensityAdjustmentFactor, 1.f))
2606   Объявляет — int32 SnapshotInstanceCount = 0;
2607   Объявляет — TArray<const FMeshInfoSnapshot*> SnapshotList;
2608   Вызывает InstanceSnapshot.MultiFindPointer(const_cast<UFoliageType*>(Settings), SnapshotList)
2609   Перебор — for (const auto* Snapshot : SnapshotList)
2611     Обновляет SnapshotInstanceCount операцией += с Snapshot->CountInstancesInsideSphere(BrushSphere)
2615   Объявляет — int32 DesiredInstanceCount = FMath::RoundToInt((float)SnapshotInstanceCount * Settings->DensityAdjustmentFactor);
2617   Если (Settings->DensityAdjustmentFactor > 1.f)
2619     Вызывает AddInstancesForBrush(InWorld, Settings, BrushSphere, DesiredInstanceCount, Pressure)
2621   Иначе
2621     Если (Settings->DensityAdjustmentFactor < 1.f)
2623       Вызывает RemoveInstancesForBrush(InWorld, Settings, BrushSphere, DesiredInstanceCount, Pressure)
```

<a id="sym-1035826"></a>

## FEdModeFoliage::PreApplyBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2628 · function

```
void FEdModeFoliage::PreApplyBrush()
```

AST · строки 2628–2661

```
2630 Вызывает InstanceSnapshot.Empty()
2632 Объявляет — UWorld* World = GetWorld();
2635 Если (UISettings.GetReapplyToolSelected())
2637   Перебор — for (auto& FoliageMeshUI : FoliageMeshList)
2639     Объявляет — UFoliageType* Settings = FoliageMeshUI->Settings;
2641     Если (!Settings->IsSelected)
2643       Переходит к следующей итерации — continue;
2646     Цикл — for (FFoliageInfoIterator It(World, Settings); It; ++It)
2648       Объявляет — FFoliageInfo* FoliageInfo = (*It);
2651       Вызывает InstanceSnapshot.Add(Settings, FMeshInfoSnapshot(FoliageInfo))
2654       Перебор — for (auto& Instance : FoliageInfo->Instances)
2656         Обновляет Instance.Flags операцией &= с (~FOLIAGE_Readjusted)
```

<a id="sym-1035827"></a>

## FEdModeFoliage::ApplyBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2663 · function

```
void FEdModeFoliage::ApplyBrush(FEditorViewportClient * ViewportClient)
```

AST с фрагментами · строки 2663–2753

```
2665 Объявляет — FEditorViewportClient* CurrentViewportClient = StaticCast<FEditorViewportClient*>(GEditor->GetActiveViewport()->GetClient());
2666 Если (!bBrushTraceValid || ViewportClient != CurrentViewportClient)
2668   Завершает вызов без значения
2671 Объявляет — float BrushArea = PI * FMath::Square(UISettings.GetRadius());
2674 Объявляет — const float Pressure = ViewportClient->Viewport->IsPenActive() ? ViewportClient->Viewport->GetTabletPressure() : 1.f;
2677 Объявляет — UWorld* World = ViewportClient->GetWorld();
2678 Объявляет — int32 SelectedIndex = -1;
2679 Объявляет — TArray<FFoliageMeshUIInfoPtr> SelectedFoliageMeshList;
2680 Вызывает SelectedFoliageMeshList.Reserve(FoliageMeshList.Num())
2681 Перебор — for (auto& FoliageMeshUI : FoliageMeshList)
2683   Если (FoliageMeshUI->Settings->IsSelected)
2685     Вызывает SelectedFoliageMeshList.Add(FoliageMeshUI)
2689 Цикл — for (int32 Index = 0; Index < SelectedFoliageMeshList.Num(); ++Index)
2691   Объявляет — UFoliageType* Settings = SelectedFoliageMeshList[Index]->Settings;
2692   Операция — ON_SCOPE_EXIT { OnInstanceCountUpdated(Settings); }
2697   Объявляет — FSphere BrushSphere(BrushLocation, UISettings.GetRadius());
2699   Если (UISettings.GetLassoSelectToolSelected())
2701     Вызывает SelectInstancesForBrush(World, Settings, BrushSphere, !IsModifierButtonPressed(ViewportClient))
2703   Иначе
2703     Если (UISettings.GetReapplyToolSelected())
2706       Вызывает ReapplyInstancesForBrush(World, Settings, BrushSphere, Pressure, UISettings.IsInAnySingleInstantiationMode())
2708     Иначе
2708       Если (UISettings.GetPaintToolSelected())
2710         Если (UISettings.GetEraseToolSelected() || IsModifierButtonPressed(ViewportClient))
2712           Объявляет — int32 DesiredInstanceCount = FMath::RoundToInt(BrushArea * Settings->Density * UISettings.GetUnpaintDensity() / (1000.f*1000.f));
2714           Вызывает RemoveInstancesForBrush(World, Settings, BrushSphere, DesiredInstanceCount, Pressure)
2716         Иначе
2718           Если (UISettings.IsInAnySingleInstantiationMode())
2720             Если (UISettings.GetSingleInstantiationPlacementMode() == EFoliageSingleInstantiationPlacementMode::Type::All)
2722               Вызывает AddSingleInstanceForBrush(World, Settings, Pressure)
2724             Иначе
2724               Если (UISettings.GetSingleInstantiationPlacementMode() == EFoliageSingleInstantiationPlacementMode::Type::CycleThrough)
2726                 Если (UISettings.GetSingleInstantiationCycleThroughIndex() % SelectedFoliageMeshList.Num() == Index)
2728                   Если (AddSingleInstanceForBrush(World, Settings, Pressure))
2730                     Вызывает UISettings.IncrementSingleInstantiationCycleThroughIndex()
2732                   Завершает вызов без значения
2736           Иначе
2739             Объявляет — float DesiredInstanceCountFloat = BrushArea * Settings->Density * UISettings.GetPaintDensity() / (1000.f*1000.f);
2741             Объявляет — int32 DesiredInstanceCount = DesiredInstanceCountFloat > 1.f ? FMath::RoundToInt(DesiredInstanceCountFloat) : FMath::FRand() < DesiredInstanceCountFloat ? 1 : 0;
2743             Вызывает AddInstancesForBrush(World, Settings, BrushSphere, DesiredInstanceCount, Pressure)
2749 Если (UISettings.GetLassoSelectToolSelected())
2751   Вызывает UpdateWidgetLocationToInstanceSelection()
```

<a id="sym-1035828"></a>

## FFoliagePaintBucketTriangle::FFoliagePaintBucketTriangle

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2757 · function

```
FFoliagePaintBucketTriangle::FFoliagePaintBucketTriangle(const FTransform & InLocalToWorld,const FVector & InVertex0,const FVector & InVertex1,const FVector & InVertex2,const FColor InColor0,const FColor InColor1,const FColor InColor2)
```

AST · строки 2757–2773

```
2759 Записывает в Vertex значение InLocalToWorld.TransformPosition(InVertex0)
2760 Записывает в Vector1 значение InLocalToWorld.TransformPosition(InVertex1) - Vertex
2761 Записывает в Vector2 значение InLocalToWorld.TransformPosition(InVertex2) - Vertex
2762 Записывает в VertexColor[0] значение InColor0
2763 Записывает в VertexColor[1] значение InColor1
2764 Записывает в VertexColor[2] значение InColor2
2766 Записывает в WorldNormal значение InLocalToWorld.GetDeterminant() >= 0.f ? Vector2 ^ Vector1 : Vector1 ^ Vector2
2767 Объявляет — FVector::FReal WorldNormalSize = WorldNormal.Size();
2768 Записывает в Area значение WorldNormalSize * 0.5f
2769 Если (WorldNormalSize > SMALL_NUMBER)
2771   Обновляет WorldNormal операцией /= с WorldNormalSize
```

<a id="sym-1035829"></a>

## FFoliagePaintBucketTriangle::GetRandomPoint

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2775 · function

```
void FFoliagePaintBucketTriangle::GetRandomPoint(FVector & OutPoint,FColor & OutBaryVertexColor)
```

AST · строки 2775–2790

```
2778 Объявляет — float x = FMath::FRand();
2779 Объявляет — float y = FMath::FRand();
2782 Если (x + y > 1.f)
2784   Записывает в x значение 1.f - x
2785   Записывает в y значение 1.f - y
2788 Записывает в OutBaryVertexColor значение ((1.f - x - y) * VertexColor[0] + x * VertexColor[1] + y * VertexColor[2]).ToFColor(true)
2789 Записывает в OutPoint значение Vertex + x * Vector1 + y * Vector2
```

<a id="sym-1035830"></a>

## FEdModeFoliage::ApplyPaintBucket_Remove

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2801 · function

```
void FEdModeFoliage::ApplyPaintBucket_Remove(AActor * Actor)
```

AST · строки 2801–2830

```
2803 Объявляет — UWorld* World = Actor->GetWorld();
2805 Объявляет — TInlineComponentArray<UActorComponent*> Components;
2806 Вызывает Actor->GetComponents(Components)
2809 Перебор — for (const auto& MeshUIInfo : FoliageMeshList)
2811   Объявляет — UFoliageType* FoliageType = MeshUIInfo->Settings;
2812   Если (!FoliageType->IsSelected)
2814     Переходит к следующей итерации — continue;
2818   Цикл — for (FFoliageInfoIterator It(World, FoliageType); It; ++It)
2820     Объявляет — AInstancedFoliageActor* IFA = It.GetActor();
2822     Перебор — for (auto Component : Components)
2824       Вызывает IFA->DeleteInstancesForComponent(Component, FoliageType)
2828   Вызывает OnInstanceCountUpdated(FoliageType)
```

<a id="sym-1035831"></a>

## FEdModeFoliage::ApplyPaintBucket_Add

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2833 · function

```
void FEdModeFoliage::ApplyPaintBucket_Add(AActor * Actor)
```

AST · строки 2833–2997

```
2835 Объявляет — UWorld* World = Actor->GetWorld();
2836 Объявляет — TMap<UPrimitiveComponent*, TArray<FFoliagePaintBucketTriangle> > ComponentPotentialTriangles;
2839 Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents;
2840 Вызывает Actor->GetComponents(StaticMeshComponents)
2842 Перебор — for (auto StaticMeshComponent : StaticMeshComponents)
2844   Объявляет — UMaterialInterface* Material = StaticMeshComponent->GetMaterial(0);
2846   Если (UISettings.bFilterStaticMesh && StaticMeshComponent->GetStaticMesh() && StaticMeshComponent->GetStaticMesh()->GetRenderData() && (UISettings.bFilterTranslucent || !Material || !IsTranslucentBlendMode(*Material)))
2849     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
2850     Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[0];
2851     Объявляет — TArray<FFoliagePaintBucketTriangle>& PotentialTriangles = ComponentPotentialTriangles.Add(StaticMeshComponent, TArray<FFoliagePaintBucketTriangle>());
2853     Объявляет — bool bHasInstancedColorData = false;
2854     Объявляет — const FStaticMeshComponentLODInfo* InstanceMeshLODInfo = nullptr;
2855     Если (StaticMeshComponent->LODData.Num() > 0)
2857       Записывает в InstanceMeshLODInfo значение StaticMeshComponent->LODData.GetData()
2858       Записывает в bHasInstancedColorData значение InstanceMeshLODInfo->PaintedVertices.Num() == LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices()
2861     Объявляет — const bool bHasColorData = bHasInstancedColorData || LODModel.VertexBuffers.ColorVertexBuffer.GetNumVertices();
2864     Объявляет — FTransform LocalToWorld = StaticMeshComponent->GetComponentTransform();
2865     Объявляет — FIndexArrayView Indices = LODModel.IndexBuffer.GetArrayView();
2866     Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODModel.VertexBuffers.PositionVertexBuffer;
2867     Объявляет — const FColorVertexBuffer& ColorVertexBuffer = LODModel.VertexBuffers.ColorVertexBuffer;
2869     Если (USplineMeshComponent* SplineMesh = Cast<USplineMeshComponent>(StaticMeshComponent))
2872       Объявляет — FVector Mask = FVector(1, 1, 1);
2873       Записывает в USplineMeshComponent::GetAxisValueRef(Mask, SplineMesh->ForwardAxis) значение 0
2875       Цикл — for (int32 Idx = 0; Idx < Indices.Num(); Idx += 3)
2877         Объявляет — const int32 Index0 = Indices[Idx];
2878         Объявляет — const int32 Index1 = Indices[Idx + 1];
2879         Объявляет — const int32 Index2 = Indices[Idx + 2];
2881         Объявляет — const FVector Vert0 = SplineMesh->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(PositionVertexBuffer.VertexPosition(Index0), SplineMesh->ForwardAxis)).TransformPosition((FVector)PositionVertexBuffer.VertexPosition(Index0) * Mask);
2882         Объявляет — const FVector Vert1 = SplineMesh->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(PositionVertexBuffer.VertexPosition(Index1), SplineMesh->ForwardAxis)).TransformPosition((FVector)PositionVertexBuffer.VertexPosition(Index1) * Mask);
2883         Объявляет — const FVector Vert2 = SplineMesh->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(PositionVertexBuffer.VertexPosition(Index2), SplineMesh->ForwardAxis)).TransformPosition((FVector)PositionVertexBuffer.VertexPosition(Index2) * Mask);
2885         Операция — new(PotentialTriangles)FFoliagePaintBucketTriangle(LocalToWorld , Vert0 , Vert1 , Vert2 , bHasInstancedColorData ? InstanceMeshLODInfo->PaintedVertices[Index0].Color : (bHasColorData ? ColorVertexBuffer.VertexColor(Index0) : FColor::White) , bHasInstancedColorData ? InstanceMeshLODInfo->PaintedVertices[Index1].Color : (bHasColorData ? ColorVertexBuffer.VertexColor(Index1) : FColor::White) , bHasInstancedColorData ? InstanceMeshLODInfo->PaintedVertices[Index2].Color : (bHasColorData ? ColorVertexBuffer.VertexColor(Index2) : FColor::White) )
2895     Иначе
2898       Цикл — for (int32 Idx = 0; Idx < Indices.Num(); Idx += 3)
2900         Объявляет — const int32 Index0 = Indices[Idx];
2901         Объявляет — const int32 Index1 = Indices[Idx + 1];
2902         Объявляет — const int32 Index2 = Indices[Idx + 2];
2904         Операция — new(PotentialTriangles)FFoliagePaintBucketTriangle(LocalToWorld , (FVector)PositionVertexBuffer.VertexPosition(Index0) , (FVector)PositionVertexBuffer.VertexPosition(Index1) , (FVector)PositionVertexBuffer.VertexPosition(Index2) , bHasInstancedColorData ? InstanceMeshLODInfo->PaintedVertices[Index0].Color : (bHasColorData ? ColorVertexBuffer.VertexColor(Index0) : FColor::White) , bHasInstancedColorData ? InstanceMeshLODInfo->PaintedVertices[Index1].Color : (bHasColorData ? ColorVertexBuffer.VertexColor(Index1) : FColor::White) , bHasInstancedColorData ? InstanceMeshLODInfo->PaintedVertices[Index2].Color : (bHasColorData ? ColorVertexBuffer.VertexColor(Index2) : FColor::White) )
2917 Объявляет — const bool bSingleIntanceMode = UISettings.IsInAnySingleInstantiationMode();
2918 Перебор — for (const auto& MeshUIInfo : FoliageMeshList)
2920   Объявляет — UFoliageType* Settings = MeshUIInfo->Settings;
2921   Если (!Settings->IsSelected)
2923     Переходит к следующей итерации — continue;
2927   Объявляет — TArray<FVector> PotentialInstanceLocations;
2928   Объявляет — FFoliageInstanceHash PotentialInstanceHash(7);
2929   Объявляет — TArray<FPotentialInstance> InstancesToPlace;
2931   Цикл — for (TMap<UPrimitiveComponent*, TArray<FFoliagePaintBucketTriangle> >::TIterator ComponentIt(ComponentPotentialTriangles); ComponentIt; ++ComponentIt)
2933     Объявляет — UPrimitiveComponent* Component = ComponentIt.Key();
2934     Объявляет — TArray<FFoliagePaintBucketTriangle>& PotentialTriangles = ComponentIt.Value();
2936     Цикл — for (int32 TriIdx = 0; TriIdx<PotentialTriangles.Num(); TriIdx++)
2938       Объявляет — FFoliagePaintBucketTriangle& Triangle = PotentialTriangles[TriIdx];
2941       Если (!IsWithinSlopeAngle(Triangle.WorldNormal.Z, Settings->GroundSlopeAngle.Min, Settings->GroundSlopeAngle.Max))
2943         Переходит к следующей итерации — continue;
2947       Объявляет — FVector::FReal DesiredInstanceCountReal = Triangle.Area * Settings->Density * UISettings.GetPaintDensity() / (1000.f*1000.f);
2950       Объявляет — int64 DesiredInstanceCount = DesiredInstanceCountReal > 1.f ? FMath::RoundToInt(DesiredInstanceCountReal) : FMath::FRand() < DesiredInstanceCountReal ? 1 : 0;
2952       Цикл — for (int64 Idx = 0; Idx < DesiredInstanceCountReal; Idx++)
2954         Объявляет — FVector InstLocation;
2955         Объявляет — FColor VertexColor;
2956         Вызывает Triangle.GetRandomPoint(InstLocation, VertexColor)
2959         Если (!CheckVertexColor(Settings, VertexColor) || !CheckLocationForPotentialInstance(World, Settings, bSingleIntanceMode, InstLocation, Triangle.WorldNormal, PotentialInstanceLocations, PotentialInstanceHash))
2962           Переходит к следующей итерации — continue;
2965         Вызывает InstancesToPlace.Emplace(FPotentialInstance(InstLocation, Triangle.WorldNormal, Component, 1.f))
2971   Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageSpawnInstance)
2974   Объявляет — TArray<FFoliageInstance> PlacedInstances;
2975   Вызывает PlacedInstances.Reserve(InstancesToPlace.Num())
2977   Перебор — for (FPotentialInstance& PotentialInstance : InstancesToPlace)
2979     Объявляет — FFoliageInstance Inst;
2980     Если (PotentialInstance.PlaceInstance(World, Settings, Inst))
2982       Записывает в Inst.BaseComponent значение PotentialInstance.HitComponent
2983       Вызывает PlacedInstances.Add(MoveTemp(Inst))
2987   Вызывает SpawnFoliageInstance(World, Settings, &UISettings, PlacedInstances, false)
2990   Вызывает RebuildFoliageTree(Settings)
2993   Вызывает OnInstanceCountUpdated(Settings)
2996 Вызывает CurrentFoliageTraceBrushAffectedIFAs.Empty()
```

<a id="sym-1035832"></a>

## FEdModeFoliage::GetStaticMeshVertexColorForHit

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 2999 · function

```
bool FEdModeFoliage::GetStaticMeshVertexColorForHit(const UStaticMeshComponent * InStaticMeshComponent,int32 InTriangleIndex,const FVector & InHitLocation,FColor & OutVertexColor)
```

AST · строки 2999–3083

```
3001 Объявляет — const UStaticMesh* StaticMesh = InStaticMeshComponent->GetStaticMesh();
3003 Если (StaticMesh == nullptr || StaticMesh->GetRenderData() == nullptr)
3005   Возвращает false
3008 Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[0];
3009 Объявляет — bool bHasInstancedColorData = false;
3010 Объявляет — const FStaticMeshComponentLODInfo* InstanceMeshLODInfo = nullptr;
3011 Если (InStaticMeshComponent->LODData.Num() > 0)
3013   Записывает в InstanceMeshLODInfo значение InStaticMeshComponent->LODData.GetData()
3014   Записывает в bHasInstancedColorData значение InstanceMeshLODInfo->PaintedVertices.Num() == LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices()
3017 Объявляет — const FColorVertexBuffer& ColorVertexBuffer = LODModel.VertexBuffers.ColorVertexBuffer;
3020 Если (!bHasInstancedColorData && ColorVertexBuffer.GetNumVertices() == 0)
3022   Возвращает false
3026 Объявляет — FIndexArrayView Indices = LODModel.IndexBuffer.GetArrayView();
3027 Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODModel.VertexBuffers.PositionVertexBuffer;
3029 Объявляет — int32 SectionFirstTriIndex = 0;
3030 Перебор — for (const FStaticMeshSection& Section : LODModel.Sections)
3032   Если (Section.bEnableCollision)
3034     Объявляет — int32 NextSectionTriIndex = SectionFirstTriIndex + Section.NumTriangles;
3035     Если (InTriangleIndex >= SectionFirstTriIndex && InTriangleIndex < NextSectionTriIndex)
3038       Объявляет — int32 IndexBufferIdx = (InTriangleIndex - SectionFirstTriIndex) * 3 + Section.FirstIndex;
3041       Объявляет — int32 Index0 = Indices[IndexBufferIdx];
3042       Объявляет — int32 Index1 = Indices[IndexBufferIdx + 1];
3043       Объявляет — int32 Index2 = Indices[IndexBufferIdx + 2];
3046       Объявляет — FVector WorldVert0 = InStaticMeshComponent->GetComponentTransform().TransformPosition((FVector)PositionVertexBuffer.VertexPosition(Index0));
3047       Объявляет — FVector WorldVert1 = InStaticMeshComponent->GetComponentTransform().TransformPosition((FVector)PositionVertexBuffer.VertexPosition(Index1));
3048       Объявляет — FVector WorldVert2 = InStaticMeshComponent->GetComponentTransform().TransformPosition((FVector)PositionVertexBuffer.VertexPosition(Index2));
3050       Объявляет — FLinearColor Color0;
3051       Объявляет — FLinearColor Color1;
3052       Объявляет — FLinearColor Color2;
3054       Если (bHasInstancedColorData)
3056         Записывает в Color0 значение InstanceMeshLODInfo->PaintedVertices[Index0].Color.ReinterpretAsLinear()
3057         Записывает в Color1 значение InstanceMeshLODInfo->PaintedVertices[Index1].Color.ReinterpretAsLinear()
3058         Записывает в Color2 значение InstanceMeshLODInfo->PaintedVertices[Index2].Color.ReinterpretAsLinear()
3060       Иначе
3062         Записывает в Color0 значение ColorVertexBuffer.VertexColor(Index0).ReinterpretAsLinear()
3063         Записывает в Color1 значение ColorVertexBuffer.VertexColor(Index1).ReinterpretAsLinear()
3064         Записывает в Color2 значение ColorVertexBuffer.VertexColor(Index2).ReinterpretAsLinear()
3068       Объявляет — FVector3f BaryCoords = (FVector3f)FMath::GetBaryCentric2D(InHitLocation, WorldVert0, WorldVert1, WorldVert2);
3070       Объявляет — FLinearColor InterpColor = BaryCoords.X * Color0 + BaryCoords.Y * Color1 + BaryCoords.Z * Color2;
3073       Записывает в OutVertexColor значение InterpColor.ToFColor(false)
3075       Возвращает true
3078     Записывает в SectionFirstTriIndex значение NextSectionTriIndex
3082 Возвращает false
```

<a id="sym-1035833"></a>

## FEdModeFoliage::SnapSelectedInstancesToGround

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3085 · function

```
void FEdModeFoliage::SnapSelectedInstancesToGround(UWorld * InWorld)
```

AST · строки 3085–3147

```
3087 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_Transaction_SnapToGround", "Snap Foliage To Ground"));
3089 Объявляет — bool bMovedInstance = false;
3091 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3093   Объявляет — AInstancedFoliageActor* IFA = *It;
3094   Объявляет — bool bFoundSelection = false;
3096   Вызывает IFA->ForEachFoliageInfo([this, IFA, &bFoundSelection, &bMovedInstance](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { TArray<int32> SelectedIndices = FoliageInfo.SelectedIndices.Array(); if (SelectedIndices.Num() > 0) { // Mark actor once we found selection if (!bFoundSelection) { IFA->Modify(); bFoundSelection = true; } TArray<int32> MovingInstances = FoliageInfo.SelectedIndices.Intersect(FoliageInfo.MovingInstances).Array(); TArray<int32> NonMovingInstances = FoliageInfo.SelectedIndices.Difference(FoliageInfo.MovingInstances).Array(); // Call PostMove on already moving instances to add them back to the hash. if (MovingInstances.Num()) { check(bMoving); FoliageInfo.PostMoveInstances(MovingInstances, /*bFinished=*/false); } // Call PreMove on all snapping instances. FoliageInfo.PreMoveInstances(SelectedIndices); for (int32 InstanceIndex : SelectedIndices) { bMovedInstance |= SnapInstanceToGround(IFA, FoliageType, FoliageInfo, InstanceIndex); } if (MovingInstances.Num()) { FoliageInfo.PostMoveInstances(MovingInstances, /*bFinished=*/false); FoliageInfo.PreMoveInstances(MovingInstances); } if (NonMovingInstances.Num()) { FoliageInfo.PostMoveInstances(NonMovingInstances, /*bFinished=*/true); } } return true; // continue iteration })
3142 Если (bMovedInstance)
3144   Вызывает UpdateWidgetLocationToInstanceSelection()
```

<a id="sym-1035834"></a>

## FEdModeFoliage::SnapSelectedInstancesToGround::__anon77588ae71102

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3097 · function

```
FEdModeFoliage::SnapSelectedInstancesToGround::__anon77588ae71102(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 3097–3139

```
3096 Захват лямбды — [this, IFA, &bFoundSelection, &bMovedInstance]
3098 Объявляет — TArray<int32> SelectedIndices = FoliageInfo.SelectedIndices.Array();
3100 Если (SelectedIndices.Num() > 0)
3103   Если (!bFoundSelection)
3105     Вызывает IFA->Modify()
3106     Записывает в bFoundSelection значение true
3109   Объявляет — TArray<int32> MovingInstances = FoliageInfo.SelectedIndices.Intersect(FoliageInfo.MovingInstances).Array();
3110   Объявляет — TArray<int32> NonMovingInstances = FoliageInfo.SelectedIndices.Difference(FoliageInfo.MovingInstances).Array();
3113   Если (MovingInstances.Num())
3115     Вызывает check(bMoving)
3116     Вызывает FoliageInfo.PostMoveInstances(MovingInstances, /*bFinished=*/false)
3120   Вызывает FoliageInfo.PreMoveInstances(SelectedIndices)
3122   Перебор — for (int32 InstanceIndex : SelectedIndices)
3124     Обновляет bMovedInstance операцией |= с SnapInstanceToGround(IFA, FoliageType, FoliageInfo, InstanceIndex)
3127   Если (MovingInstances.Num())
3129     Вызывает FoliageInfo.PostMoveInstances(MovingInstances, /*bFinished=*/false)
3130     Вызывает FoliageInfo.PreMoveInstances(MovingInstances)
3133   Если (NonMovingInstances.Num())
3135     Вызывает FoliageInfo.PostMoveInstances(NonMovingInstances, /*bFinished=*/true)
3138 Возвращает true
```

<a id="sym-1035835"></a>

## FEdModeFoliage::HandleOnActorSpawned

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3149 · function

```
void FEdModeFoliage::HandleOnActorSpawned(AActor * Actor)
```

AST · строки 3149–3156

```
3151 Если (AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(Actor))
3154   Вызывает IFA->OnFoliageTypeMeshChanged().AddSP(this, &FEdModeFoliage::HandleOnFoliageTypeMeshChanged)
```

<a id="sym-1035836"></a>

## FEdModeFoliage::HandleOnFoliageTypeMeshChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3158 · function

```
void FEdModeFoliage::HandleOnFoliageTypeMeshChanged(UFoliageType * FoliageType)
```

AST · строки 3158–3168

```
3160 Если (FoliageType->IsNotAssetOrBlueprint() && FoliageType->GetSource() == nullptr)
3162   Вызывает RemoveFoliageType(&FoliageType, 1)
3164 Иначе
3166   Вызывает StaticCastSharedPtr<FFoliageEdModeToolkit>(Toolkit)->NotifyFoliageTypeMeshChanged(FoliageType)
```

<a id="sym-1035837"></a>

## FEdModeFoliage::SnapInstanceToGround

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3170 · function

```
bool FEdModeFoliage::SnapInstanceToGround(AInstancedFoliageActor * InIFA,const UFoliageType * Settings,FFoliageInfo & Mesh,int32 InstanceIdx)
```

AST · строки 3170–3228

```
3172 Объявляет — FFoliageInstance& Instance = Mesh.Instances[InstanceIdx];
3173 Объявляет — FVector Start = Instance.Location;
3174 Объявляет — FVector End = Instance.Location - FVector(0.f, 0.f, FOLIAGE_SNAP_TRACE);
3176 Объявляет — FHitResult Hit;
3177 Объявляет — static FName NAME_FoliageSnap = FName("FoliageSnap");
3178 Если (AInstancedFoliageActor::FoliageTrace(InIFA->GetWorld(), Hit, FDesiredFoliageInstance(Start, End, Settings), NAME_FoliageSnap, /* bReturnFaceIndex */ false, FFoliageTraceFilterFunc(), (Instance.Flags & FOLIAGE_AlignToNormal)))
3180   Объявляет — UPrimitiveComponent* HitComponent = Hit.Component.Get();
3182   Если (HitComponent->GetComponentLevel() != InIFA->GetLevel())
3185     Возвращает false
3189   Если (HitComponent->IsCreatedByConstructionScript())
3191     Возвращает false
3195   Объявляет — UModelComponent* ModelComponent = Cast<UModelComponent>(HitComponent);
3196   Если (ModelComponent)
3198     Объявляет — ABrush* BrushActor = ModelComponent->GetModel()->FindBrush((FVector3f)Hit.Location);
3199     Если (BrushActor)
3201       Записывает в HitComponent значение BrushActor->GetBrushComponent()
3206   Объявляет — auto NewBaseId = InIFA->InstanceBaseCache.AddInstanceBaseId(Mesh.ShouldAttachToBaseComponent() ? HitComponent : nullptr);
3207   Вызывает Mesh.RemoveFromBaseHash(InstanceIdx)
3208   Записывает в Instance.BaseId значение NewBaseId
3209   Если (Instance.BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3211     Записывает в Instance.BaseComponent значение nullptr
3213   Вызывает Mesh.AddToBaseHash(InstanceIdx)
3214   Записывает в Instance.Location значение Hit.Location
3215   Записывает в Instance.ZOffset значение 0.f
3217   Если (Instance.Flags & FOLIAGE_AlignToNormal)
3220     Записывает в Instance.Rotation значение Instance.PreAlignRotation
3221     Вызывает Instance.AlignToNormal(Hit.Normal, Settings->AlignMaxAngle)
3224   Возвращает true
3227 Возвращает false
```

<a id="sym-1035838"></a>

## FEdModeFoliage::GetFoliageMeshList

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3230 · function

```
TArray<FFoliageMeshUIInfoPtr> & FEdModeFoliage::GetFoliageMeshList()
```

Границы Ctags · строки 3230–3233

```
3232 Возвращает FoliageMeshList
```

<a id="sym-1035839"></a>

## FEdModeFoliage::PopulateFoliageMeshList

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3235 · function

```
void FEdModeFoliage::PopulateFoliageMeshList()
```

AST · строки 3235–3293

```
3237 Вызывает FoliageMeshList.Empty()
3240 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
3241 Объявляет — ULevel* CurrentLevel = World->GetCurrentLevel();
3243 Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
3245   Объявляет — AInstancedFoliageActor* IFA = *It;
3246   Перебор — for (const auto& MeshPair : IFA->GetFoliageInfos())
3249     Если (!CanPaint(MeshPair.Key, CurrentLevel))
3251       Переходит к следующей итерации — continue;
3254     Если (!IAssetTools::Get().IsAssetVisible(FAssetData(MeshPair.Key)))
3256       Переходит к следующей итерации — continue;
3259     Объявляет — int32 ElementIdx = FoliageMeshList.IndexOfByPredicate([&](const FFoliageMeshUIInfoPtr& Item) { return Item->Settings == MeshPair.Key; });
3264     Если (ElementIdx == INDEX_NONE)
3266       Записывает в ElementIdx значение FoliageMeshList.Add(MakeShareable(new FFoliageMeshUIInfo(MeshPair.Key)))
3269     Объявляет — int32 PlacedInstanceCount = MeshPair.Value->GetPlacedInstanceCount();
3270     Обновляет FoliageMeshList[ElementIdx]->InstanceCountTotal операцией += с PlacedInstanceCount
3273     Если (IFA->GetLevel() == World->GetCurrentLevel())
3275       Обновляет FoliageMeshList[ElementIdx]->InstanceCountCurrentLevel операцией += с PlacedInstanceCount
3280 Если (FoliageMeshListSortMode != EColumnSortMode::None)
3282   Объявляет — EColumnSortMode::Type SortMode = FoliageMeshListSortMode;
3283   Объявляет — auto CompareFoliageType = [SortMode](const FFoliageMeshUIInfoPtr& A, const FFoliageMeshUIInfoPtr& B) { bool CompareResult = (A->GetNameText().CompareToCaseIgnored(B->GetNameText()) <= 0); return SortMode == EColumnSortMode::Ascending ? CompareResult : !CompareResult; };
3289   Вызывает FoliageMeshList.Sort(CompareFoliageType)
3292 Вызывает StaticCastSharedPtr<FFoliageEdModeToolkit>(Toolkit)->RefreshFullList()
```

<a id="sym-1035840"></a>

## FEdModeFoliage::PopulateFoliageMeshList::__anon77588ae71202

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3260 · function

```
FEdModeFoliage::PopulateFoliageMeshList::__anon77588ae71202(const FFoliageMeshUIInfoPtr& Item)
```

Лямбда AST · строки 3260–3262

```
3259 Захват лямбды — [&]
3261 Возвращает Item->Settings == MeshPair.Key
```

<a id="sym-1035841"></a>

## FEdModeFoliage::PopulateFoliageMeshList::__anon77588ae71302

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3284 · function

```
FEdModeFoliage::PopulateFoliageMeshList::__anon77588ae71302(const FFoliageMeshUIInfoPtr& A, const FFoliageMeshUIInfoPtr& B)
```

Лямбда AST · строки 3284–3287

```
3283 Захват лямбды — [SortMode]
3285 Объявляет — bool CompareResult = (A->GetNameText().CompareToCaseIgnored(B->GetNameText()) <= 0);
3286 Возвращает SortMode == EColumnSortMode::Ascending ? CompareResult : !CompareResult
```

<a id="sym-1035842"></a>

## FEdModeFoliage::OnFoliageMeshListSortModeChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3295 · function

```
void FEdModeFoliage::OnFoliageMeshListSortModeChanged(EColumnSortMode::Type InSortMode)
```

AST · строки 3295–3299

```
3297 Записывает в FoliageMeshListSortMode значение InSortMode
3298 Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035843"></a>

## FEdModeFoliage::GetFoliageMeshListSortMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3301 · function

```
EColumnSortMode::Type FEdModeFoliage::GetFoliageMeshListSortMode() const
```

AST · строки 3301–3304

```
3303 Возвращает FoliageMeshListSortMode
```

<a id="sym-1035844"></a>

## FEdModeFoliage::OnInstanceCountUpdated

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3306 · function

```
void FEdModeFoliage::OnInstanceCountUpdated(const UFoliageType * FoliageType)
```

AST · строки 3306–3336

```
3308 Объявляет — int32 EntryIndex = FoliageMeshList.IndexOfByPredicate([&](const FFoliageMeshUIInfoPtr& UIInfoPtr) { return UIInfoPtr->Settings == FoliageType; });
3313 Если (EntryIndex == INDEX_NONE)
3315   Завершает вызов без значения
3318 Объявляет — int32 InstanceCountTotal = 0;
3319 Объявляет — int32 InstanceCountCurrentLevel = 0;
3320 Объявляет — UWorld* World = GetWorld();
3321 Объявляет — ULevel* CurrentLevel = World->GetCurrentLevel();
3323 Цикл — for (FFoliageInfoIterator It(World, FoliageType); It; ++It)
3325   Объявляет — FFoliageInfo* FoliageInfo = (*It);
3326   Обновляет InstanceCountTotal операцией += с FoliageInfo->Instances.Num()
3327   Если (It.GetActor()->GetLevel() == CurrentLevel)
3329     Обновляет InstanceCountCurrentLevel операцией += с FoliageInfo->Instances.Num()
3334 Записывает в FoliageMeshList[EntryIndex]->InstanceCountTotal значение InstanceCountTotal
3335 Записывает в FoliageMeshList[EntryIndex]->InstanceCountCurrentLevel значение InstanceCountCurrentLevel
```

<a id="sym-1035845"></a>

## FEdModeFoliage::OnInstanceCountUpdated::__anon77588ae71402

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3309 · function

```
FEdModeFoliage::OnInstanceCountUpdated::__anon77588ae71402(const FFoliageMeshUIInfoPtr& UIInfoPtr)
```

Лямбда AST · строки 3309–3311

```
3308 Захват лямбды — [&]
3310 Возвращает UIInfoPtr->Settings == FoliageType
```

<a id="sym-1035846"></a>

## FEdModeFoliage::CalcTotalInstanceCount

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3338 · function

```
void FEdModeFoliage::CalcTotalInstanceCount(int32 & OutInstanceCountTotal,int32 & OutInstanceCountCurrentLevel)
```

AST · строки 3338–3361

```
3340 Записывает в OutInstanceCountTotal значение 0
3341 Записывает в OutInstanceCountCurrentLevel значение 0
3342 Объявляет — UWorld* InWorld = GetWorld();
3343 Объявляет — ULevel* CurrentLevel = InWorld->GetCurrentLevel();
3344 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3346   Объявляет — AInstancedFoliageActor* IFA = *It;
3347   Объявляет — int32 IFAInstanceCount = 0;
3348   Перебор — for (const auto& MeshPair : IFA->GetFoliageInfos())
3350     Объявляет — const FFoliageInfo& FoliageInfo = *MeshPair.Value;
3351     Обновляет IFAInstanceCount операцией += с FoliageInfo.Instances.Num()
3354   Обновляет OutInstanceCountTotal операцией += с IFAInstanceCount
3356   Если (CurrentLevel == IFA->GetLevel())
3358     Обновляет OutInstanceCountCurrentLevel операцией += с IFAInstanceCount
```

<a id="sym-1035847"></a>

## FEdModeFoliage::CanPaint

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3363 · function

```
bool FEdModeFoliage::CanPaint(const ULevel * InLevel)
```

AST · строки 3363–3374

```
3365 Перебор — for (const auto& MeshUIPtr : FoliageMeshList)
3367   Если (MeshUIPtr->Settings->IsSelected && CanPaint(MeshUIPtr->Settings, InLevel))
3369     Возвращает true
3373 Возвращает false
```

<a id="sym-1035848"></a>

## FEdModeFoliage::CanPaint

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3376 · function

```
bool FEdModeFoliage::CanPaint(const UFoliageType * FoliageType,const ULevel * InLevel)
```

AST · строки 3376–3391

```
3378 Если (FoliageType == nullptr)
3380   Возвращает false
3385 Если (FoliageType->IsAsset() || FoliageType->GetTypedOuter<ULevel>() == InLevel)
3387   Возвращает true
3390 Возвращает false
```

<a id="sym-1035849"></a>

## FEdModeFoliage::IsModifierButtonPressed

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3393 · function

```
bool FEdModeFoliage::IsModifierButtonPressed(const FEditorViewportClient * ViewportClient) const
```

Возвращает результат IsShiftDown с аргументами ViewportClient->Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3393–3396

```
3395 Возвращает IsShiftDown(ViewportClient->Viewport)
```

<a id="sym-1035850"></a>

## FEdModeFoliage::MoveSelectedFoliageToActorEditorContext

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3398 · function

```
void FEdModeFoliage::MoveSelectedFoliageToActorEditorContext()
```

AST · строки 3398–3402

```
3400 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MoveSelectedFoliageToActorEditorContext", "Move Selected Foliage to Actor Editor Context"));
3401 Вызывает AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext(GetWorld())
```

<a id="sym-1035851"></a>

## FEdModeFoliage::CanMoveSelectedFoliageToLevel

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3404 · function

```
bool FEdModeFoliage::CanMoveSelectedFoliageToLevel(ULevel * InTargetLevel) const
```

AST · строки 3404–3424

```
3406 Объявляет — UWorld* World = InTargetLevel->OwningWorld;
3407 Объявляет — const int32 NumLevels = World->GetNumLevels();
3409 Цикл — for (int32 LevelIdx = 0; LevelIdx < NumLevels; ++LevelIdx)
3411   Объявляет — ULevel* Level = World->GetLevel(LevelIdx);
3412   Если (Level != InTargetLevel)
3414     Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetInstancedFoliageActorForLevel(Level, /*bCreateIfNone*/ false);
3416     Если (IFA && IFA->HasSelectedInstances())
3418       Возвращает true
3423 Возвращает false
```

<a id="sym-1035852"></a>

## FEdModeFoliage::MoveSelectedFoliageToLevel

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3426 · function

```
void FEdModeFoliage::MoveSelectedFoliageToLevel(ULevel * InTargetLevel)
```

AST · строки 3426–3505

```
3429 Если (FLevelUtils::IsLevelLocked(InTargetLevel))
3431   Объявляет — FNotificationInfo NotificatioInfo(NSLOCTEXT("UnrealEd", "CannotMoveFoliageIntoLockedLevel", "Cannot move the selected foliage into a locked level"));
3432   Записывает в NotificatioInfo.bUseThrobber значение false
3433   Вызывает FSlateNotificationManager::Get().AddNotification(NotificatioInfo)->SetCompletionState(SNotificationItem::CS_Fail)
3434   Завершает вызов без значения
3438 Объявляет — UWorld* World = InTargetLevel->OwningWorld;
3439 Объявляет — bool PromptToMoveFoliageTypeToAsset = World->GetStreamingLevels().Num() > 0;
3440 Объявляет — bool ShouldPopulateMeshList = false;
3442 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MoveSelectedFoliageToSelectedLevel", "Move Selected Foliage to Level"));
3444 Объявляет — FEdModeFoliageSelectionUpdate Scope(this);
3446 Объявляет — const int32 NumLevels = World->GetNumLevels();
3447 Цикл — for (int32 LevelIdx = 0; LevelIdx < NumLevels; ++LevelIdx)
3449   Объявляет — ULevel* Level = World->GetLevel(LevelIdx);
3450   Если (Level != InTargetLevel)
3452     Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetInstancedFoliageActorForLevel(Level, /*bCreateIfNone*/ false);
3454     Если (IFA && IFA->HasSelectedInstances())
3456       Объявляет — bool CanMoveInstanceType = true;
3459       Объявляет — TMap<UFoliageType*, FFoliageInfo*> SelectedInstanceFoliageTypes = IFA->GetSelectedInstancesFoliageType();
3461       Перебор — for (auto& MeshPair : SelectedInstanceFoliageTypes)
3463         Если (!MeshPair.Key->IsAsset())
3466           Объявляет — TSet<int32> PreviousSelectionSet = MeshPair.Value->SelectedIndices;
3467           Объявляет — TArray<int32> PreviousSelectionArray;
3468           Вызывает PreviousSelectionArray.Reserve(PreviousSelectionSet.Num())
3470           Перебор — for (int32& Value : PreviousSelectionSet)
3472             Вызывает PreviousSelectionArray.Add(Value)
3475           Объявляет — UFoliageType* NewFoliageType = SaveFoliageTypeObject(MeshPair.Key);
3476           Записывает в CanMoveInstanceType значение NewFoliageType != nullptr
3478           Если (NewFoliageType != nullptr)
3481             Объявляет — FFoliageInfo* FoliageInfo = IFA->FindInfo(NewFoliageType);
3482             Вызывает FoliageInfo->SelectInstances(true, PreviousSelectionArray)
3488       Если (CanMoveInstanceType)
3490         Записывает в IFA значение AInstancedFoliageActor::GetInstancedFoliageActorForLevel(Level, /*bCreateIfNone*/ false)
3491         Вызывает ensure(IFA != nullptr && IFA->HasSelectedInstances())
3493         Вызывает IFA->MoveSelectedInstancesToLevel(InTargetLevel)
3494         Записывает в ShouldPopulateMeshList значение true
3501 Если (ShouldPopulateMeshList)
3503   Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035853"></a>

## FEdModeFoliage::AddFoliageAsset

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3507 · function

```
UFoliageType * FEdModeFoliage::AddFoliageAsset(UObject * InAsset,bool bInPlaceholderAsset)
```

AST · строки 3507–3558

```
3509 Объявляет — UFoliageType* FoliageType = nullptr;
3511 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(InAsset);
3512 Если (StaticMesh)
3514   Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetDefault(GetWorld());
3515   Записывает в FoliageType значение IFA->GetLocalFoliageTypeForSource(StaticMesh)
3516   Если (!FoliageType)
3519     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_AddTypeTransaction", "Add Foliage Type"));
3520     Объявляет — UFoliageType_InstancedStaticMesh *InstancedMeshFoliageType = NewObject<UFoliageType_InstancedStaticMesh>(IFA, NAME_None, RF_Transactional);
3521     Вызывает InstancedMeshFoliageType->SetStaticMesh(StaticMesh)
3522     Записывает в FoliageType значение InstancedMeshFoliageType
3525     Если (GetWorld()->GetWorldPartition() || GetWorld()->GetStreamingLevels().Num() > 0)
3531       Записывает в FoliageType значение SaveFoliageTypeObject(FoliageType, bInPlaceholderAsset)
3534     Если (FoliageType != nullptr)
3536       Вызывает IFA->AddMesh(FoliageType)
3540 Иначе
3542   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_AddTypeTransaction", "Add Foliage Type"));
3544   Записывает в FoliageType значение Cast<UFoliageType>(InAsset)
3545   Если (FoliageType)
3547     Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetDefault(GetWorld());
3548     Записывает в FoliageType значение IFA->AddFoliageType(FoliageType)
3552 Если (FoliageType)
3554   Вызывает PopulateFoliageMeshList()
3557 Возвращает FoliageType
```

<a id="sym-1035854"></a>

## FEdModeFoliage::RemoveFoliageType

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3561 · function

```
bool FEdModeFoliage::RemoveFoliageType(UFoliageType ** FoliageTypeList,int32 Num)
```

AST · строки 3561–3589

```
3563 Объявляет — TArray<AInstancedFoliageActor*> IFAList;
3565 Объявляет — UWorld* World = GetWorld();
3566 Цикл — for (int32 FoliageTypeIdx = 0; FoliageTypeIdx < Num; ++FoliageTypeIdx)
3568   Объявляет — UFoliageType* FoliageType = FoliageTypeList[FoliageTypeIdx];
3569   Цикл — for (FFoliageInfoIterator It(World, FoliageType); It; ++It)
3571     Вызывает IFAList.Add(It.GetActor())
3575 Если (IFAList.Num())
3578   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_RemoveMeshTransaction", "Foliage Editing: Remove Mesh"));
3579   Перебор — for (AInstancedFoliageActor* IFA : IFAList)
3581     Вызывает IFA->RemoveFoliageType(FoliageTypeList, Num)
3584   Вызывает PopulateFoliageMeshList()
3585   Возвращает true
3588 Возвращает false
```

<a id="sym-1035855"></a>

## FEdModeFoliage::BakeFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3592 · function

```
void FEdModeFoliage::BakeFoliage(UFoliageType * Settings,bool bSelectedOnly)
```

AST · строки 3592–3632

```
3594 Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel(GetWorld());
3595 Если (IFA == nullptr)
3597   Завершает вызов без значения
3600 Объявляет — FFoliageInfo* FoliageInfo = IFA->FindInfo(Settings);
3601 Если (FoliageInfo != nullptr && FoliageInfo->Type == EFoliageImplType::StaticMesh)
3603   Объявляет — TArray<int32> InstancesToConvert;
3604   Если (bSelectedOnly)
3606     Записывает в InstancesToConvert значение FoliageInfo->SelectedIndices.Array()
3608   Иначе
3610     Цикл — for (int32 InstanceIdx = 0; InstanceIdx < FoliageInfo->Instances.Num(); InstanceIdx++)
3612       Вызывает InstancesToConvert.Add(InstanceIdx)
3617   Цикл — for (int32 Idx = 0; Idx < InstancesToConvert.Num(); Idx++)
3619     Объявляет — FFoliageInstance& Instance = FoliageInfo->Instances[InstancesToConvert[Idx]];
3621     Объявляет — UWorld* World = IFA->GetWorld();
3622     Вызывает check(World != nullptr)
3623     Объявляет — AStaticMeshActor* SMA = World->SpawnActor<AStaticMeshActor>(Instance.Location, Instance.Rotation);
3624     Вызывает SMA->GetStaticMeshComponent()->SetStaticMesh(Cast<UStaticMesh>(Settings->GetSource()))
3625     Вызывает SMA->GetRootComponent()->SetRelativeScale3D((FVector)Instance.DrawScale3D)
3626     Вызывает SMA->MarkComponentsRenderStateDirty()
3630   Вызывает FoliageInfo->RemoveInstances(InstancesToConvert, true)
```

<a id="sym-1035856"></a>

## FEdModeFoliage::CopySettingsObject

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3635 · function

```
UFoliageType * FEdModeFoliage::CopySettingsObject(UFoliageType * Settings)
```

AST · строки 3635–3655

```
3637 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_DuplicateSettingsObject", "Foliage Editing: Copy Settings Object"));
3639 Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel(GetWorld());
3640 Вызывает IFA->Modify()
3642 Объявляет — TUniqueObj<FFoliageInfo> FoliageInfo;
3643 Если (IFA->RemoveFoliageInfoAndCopyValue(Settings, FoliageInfo))
3645   Записывает в Settings значение (UFoliageType*)StaticDuplicateObject(Settings, IFA, NAME_None, RF_AllFlags & ~(RF_Standalone | RF_Public))
3646   Вызывает IFA->AddFoliageInfo(Settings, MoveTemp(FoliageInfo))
3647   Возвращает Settings
3649 Иначе
3651   Вызывает Transaction.Cancel()
3654 Возвращает nullptr
```

<a id="sym-1035857"></a>

## FEdModeFoliage::ReplaceSettingsObject

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3658 · function

```
void FEdModeFoliage::ReplaceSettingsObject(UFoliageType * OldSettings,UFoliageType * NewSettings)
```

AST · строки 3658–3663

```
3660 Вызывает FFoliageEditUtility::ReplaceFoliageTypeObject(GetWorld(), OldSettings, NewSettings)
3662 Вызывает PopulateFoliageMeshList()
```

<a id="sym-1035858"></a>

## FEdModeFoliage::SaveFoliageTypeObject

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3665 · function

```
UFoliageType * FEdModeFoliage::SaveFoliageTypeObject(UFoliageType * InFoliageType,bool bInPlaceholderAsset)
```

AST · строки 3665–3675

```
3667 Объявляет — UFoliageType* TypeToSave = FFoliageEditUtility::SaveFoliageTypeObject(InFoliageType, bInPlaceholderAsset);
3669 Если (TypeToSave != nullptr && TypeToSave != InFoliageType)
3671   Вызывает ReplaceSettingsObject(InFoliageType, TypeToSave)
3674 Возвращает TypeToSave
```

<a id="sym-1035859"></a>

## FEdModeFoliage::ReallocateClusters

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3678 · function

```
void FEdModeFoliage::ReallocateClusters(UFoliageType * Settings)
```

AST · строки 3678–3686

```
3680 Объявляет — UWorld* World = GetWorld();
3681 Цикл — for (FFoliageInfoIterator It(World, Settings); It; ++It)
3683   Объявляет — FFoliageInfo* FoliageInfo = (*It);
3684   Вызывает FoliageInfo->ReallocateClusters(Settings)
```

<a id="sym-1035860"></a>

## FEdModeFoliage::InputKey

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3689 · function

```
bool FEdModeFoliage::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 3689–3806

```
3691 Если (!IsEditingEnabled())
3693   Возвращает false
3696 Если (Event != IE_Released)
3698   Если (UICommandList->ProcessCommandBindings(Key, FSlateApplication::Get().GetModifierKeys(), false/*Event == IE_Repeat*/))
3700     Возвращает true
3704 Объявляет — bool bHandled = false;
3705 Если ((UISettings.GetPaintToolSelected() || UISettings.GetReapplyToolSelected() || UISettings.GetLassoSelectToolSelected()))
3708   Объявляет — ELandscapeFoliageEditorControlType FoliageEditorControlType = GetDefault<ULevelEditorViewportSettings>()->FoliageEditorControlType;
3710   Если (Key == EKeys::LeftMouseButton && Event == IE_Pressed)
3714     Объявляет — bool bMovingCamera = Viewport->KeyState(EKeys::MiddleMouseButton) || Viewport->KeyState(EKeys::RightMouseButton) || IsAltDown(Viewport);
3716     Если ((Viewport->IsPenActive() && Viewport->GetTabletPressure() > 0.f) || (!bMovingCamera && ViewportClient->GetCurrentWidgetAxis() == EAxisList::None && (FoliageEditorControlType == ELandscapeFoliageEditorControlType::IgnoreCtrl || (FoliageEditorControlType == ELandscapeFoliageEditorControlType::RequireCtrl && IsCtrlDown(Viewport)) || (FoliageEditorControlType == ELandscapeFoliageEditorControlType::RequireNoCtrl && !IsCtrlDown(Viewport)))))
3722       Если (!bToolActive)
3724         Вызывает StartFoliageBrushTrace(ViewportClient)
3726         Записывает в bHandled значение true
3730   Иначе
3730     Если (bToolActive && Event == IE_Released && (Key == EKeys::LeftMouseButton || (FoliageEditorControlType == ELandscapeFoliageEditorControlType::RequireCtrl && (Key == EKeys::LeftControl || Key == EKeys::RightControl))))
3734       Вызывает Viewport->SetPreCaptureMousePosFromSlateCursor()
3735       Вызывает EndFoliageBrushTrace()
3737       Записывает в bHandled значение true
3739     Иначе
3739       Если (Key == EKeys::I && Event == IE_Released)
3741         Вызывает UISettings.SetIsInQuickSingleInstantiationMode(false)
3743       Иначе
3743         Если (Key == EKeys::I && Event == IE_Pressed)
3745           Вызывает UISettings.SetIsInQuickSingleInstantiationMode(true)
3747         Иначе
3747           Если ((Key == EKeys::LeftShift || Key == EKeys::RightShift) && Event == IE_Released)
3749             Вызывает UISettings.SetIsInQuickEraseMode(false)
3751           Иначе
3751             Если ((Key == EKeys::LeftShift || Key == EKeys::RightShift) && Event == IE_Pressed)
3753               Вызывает UISettings.SetIsInQuickEraseMode(true)
3756   Если (IsCtrlDown(Viewport))
3759     Если (Key == EKeys::MouseScrollUp)
3761       Вызывает AdjustBrushRadius(1)
3763       Записывает в bHandled значение true
3765     Иначе
3765       Если (Key == EKeys::MouseScrollDown)
3767         Вызывает AdjustBrushRadius(-1)
3769         Записывает в bHandled значение true
3774 Если (!bHandled && (UISettings.GetLassoSelectToolSelected() || UISettings.GetSelectToolSelected()))
3776   Если (Event == IE_Pressed)
3778     Если (Key == EKeys::Platform_Delete)
3780       Вызывает RemoveSelectedInstances(GetWorld())
3782       Записывает в bHandled значение true
3784     Иначе
3784       Если (Key == EKeys::End)
3786         Вызывает SnapSelectedInstancesToGround(GetWorld())
3788         Записывает в bHandled значение true
3793 Если (!bHandled)
3795   Если (Event == IE_Pressed)
3797     Если (Key == EKeys::F)
3799       Вызывает FocusSelectedInstances()
3800       Записывает в bHandled значение true
3805 Возвращает bHandled
```

<a id="sym-1035861"></a>

## FEdModeFoliage::Render

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3809 · function

```
void FEdModeFoliage::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

Передаёт управление FEdMode::Render с аргументами View, Viewport, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 3809–3813

```
3812 Вызывает FEdMode::Render(View, Viewport, PDI)
```

<a id="sym-1035862"></a>

## FEdModeFoliage::DrawHUD

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3817 · function

```
void FEdModeFoliage::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 3817–3819

```
3818 Пустое тело функции.
```

<a id="sym-1035863"></a>

## FEdModeFoliage::IsSelectionAllowed

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3822 · function

```
bool FEdModeFoliage::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

Возвращает результат FFoliageHelper::IsOwnedByFoliage с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3822–3825

```
3824 Возвращает FFoliageHelper::IsOwnedByFoliage(InActor)
```

<a id="sym-1035864"></a>

## FEdModeFoliage::Select

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3828 · function

```
bool FEdModeFoliage::Select(AActor * InActor,bool bInSelected)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3828–3831

```
3830 Возвращает false
```

<a id="sym-1035865"></a>

## FEdModeFoliage::ActorSelectionChangeNotify

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3834 · function

```
void FEdModeFoliage::ActorSelectionChangeNotify()
```

AST · строки 3834–3836

```
3835 Пустое тело функции.
```

<a id="sym-1035866"></a>

## FEdModeFoliage::ForceRealTimeViewports

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3840 · function

```
void FEdModeFoliage::ForceRealTimeViewports(const bool bEnable)
```

AST · строки 3840–3861

```
3842 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
3843 Объявляет — TSharedPtr< IAssetViewport > ViewportWindow = LevelEditorModule.GetFirstActiveViewport();
3844 Если (ViewportWindow.IsValid())
3846   Объявляет — FEditorViewportClient &Viewport = ViewportWindow->GetAssetViewportClient();
3847   Если (Viewport.IsPerspective())
3849     Объявляет — const FText SystemDisplayName = LOCTEXT("RealtimeOverrideMessage_Foliage", "Foliage Mode");
3850     Если (bEnable)
3852       Объявляет — const bool bShouldBeRealtime = true;
3853       Вызывает Viewport.AddRealtimeOverride(bShouldBeRealtime, SystemDisplayName)
3855     Иначе
3857       Вызывает Viewport.RemoveRealtimeOverride(SystemDisplayName, false)
```

<a id="sym-1035867"></a>

## FEdModeFoliage::HandleClick

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3863 · function

```
bool FEdModeFoliage::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 3863–3934

```
3865 Если (!IsEditingEnabled())
3867   Возвращает false
3870 Если (UISettings.GetSelectToolSelected())
3874   Если (bMoving)
3876     Возвращает true
3879   Если (HitProxy && HitProxy->IsA(HInstancedStaticMeshInstance::StaticGetType()))
3881     Объявляет — HInstancedStaticMeshInstance* SMIProxy = ((HInstancedStaticMeshInstance*)HitProxy);
3882     Объявляет — AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(SMIProxy->Component->GetOwner());
3883     Если (IFA)
3885       Вызывает IFA->SelectInstance(SMIProxy->Component, SMIProxy->InstanceIndex, Click.IsControlDown())
3887       Вызывает UpdateWidgetLocationToInstanceSelection()
3890   Иначе
3890     Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()) && FFoliageHelper::IsOwnedByFoliage(((HActor*)HitProxy)->Actor))
3892       Объявляет — HActor* ActorProxy = ((HActor*)HitProxy);
3893       Цикл — for (TActorIterator<AInstancedFoliageActor> It(GetWorld()); It; ++It)
3895         Если ((*It)->SelectInstance(ActorProxy->Actor, Click.IsControlDown()))
3897           Вызывает UpdateWidgetLocationToInstanceSelection()
3898           Выходит из ближайшего цикла или switch — break;
3902     Иначе
3904       Если (!Click.IsControlDown())
3907         Вызывает SelectInstances(GetWorld(), false)
3911   Возвращает true
3913 Иначе
3913   Если (UISettings.GetPaintBucketToolSelected() || UISettings.GetReapplyPaintBucketToolSelected())
3915     Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
3917       Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "FoliageMode_EditTransaction", "Foliage Editing"));
3919       Если (IsModifierButtonPressed(InViewportClient))
3921         Вызывает ApplyPaintBucket_Remove(((HActor*)HitProxy)->Actor)
3923       Иначе
3925         Вызывает ApplyPaintBucket_Add(((HActor*)HitProxy)->Actor)
3929     Возвращает true
3933 Возвращает FEdMode::HandleClick(InViewportClient, HitProxy, Click)
```

<a id="sym-1035868"></a>

## FEdModeFoliage::GetWidgetLocation

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3936 · function

```
FVector FEdModeFoliage::GetWidgetLocation() const
```

Возвращает результат FEdMode::GetWidgetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3936–3939

```
3938 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-1035869"></a>

## FEdModeFoliage::StartTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3943 · function

```
bool FEdModeFoliage::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 3943–3962

```
3945 Записывает в bTracking значение true
3946 Если (UISettings.GetSelectToolSelected() || UISettings.GetLassoSelectToolSelected())
3949   Вызывает UpdateWidgetLocationToInstanceSelection()
3951   Вызывает GEditor->BeginTransaction(NSLOCTEXT("UnrealEd", "FoliageMode_EditTransaction", "Foliage Editing"))
3953   Записывает в bCanAltDrag значение true
3955 Иначе
3957   Записывает в bTracking значение false
3958   Возвращает FEdMode::StartTracking(InViewportClient, InViewport)
3961 Возвращает true
```

<a id="sym-1035870"></a>

## FEdModeFoliage::EndTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3964 · function

```
bool FEdModeFoliage::EndTracking()
```

AST · строки 3964–3976

```
3966 Записывает в bTracking значение false
3968 Если (UISettings.GetSelectToolSelected() || UISettings.GetLassoSelectToolSelected())
3970   Вызывает PostTransformSelectedInstances(GetWorld())
3971   Вызывает GEditor->EndTransaction()
3972   Возвращает true
3975 Возвращает false
```

<a id="sym-1035871"></a>

## FEdModeFoliage::EndTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3979 · function

```
bool FEdModeFoliage::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 3979–3987

```
3981 Если (EndTracking())
3983   Возвращает true
3986 Возвращает FEdMode::EndTracking(InViewportClient, InViewport)
```

<a id="sym-1035872"></a>

## FEdModeFoliage::InputDelta

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 3990 · function

```
bool FEdModeFoliage::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 3990–4010

```
3992 Если (InViewportClient->GetCurrentWidgetAxis() != EAxisList::None && (UISettings.GetSelectToolSelected() || UISettings.GetLassoSelectToolSelected()))
3996   Если (!InDrag.IsNearlyZero() || !InRot.IsNearlyZero() || !InScale.IsNearlyZero())
3998     Объявляет — const bool bDuplicateInstances = (bCanAltDrag && IsAltDown(InViewport) && (InViewportClient->GetCurrentWidgetAxis() & EAxisList::XYZ));
4000     Вызывает TransformSelectedInstances(GetWorld(), InDrag, InRot, InScale, bDuplicateInstances)
4003     Записывает в bCanAltDrag значение false
4005     Возвращает true
4009 Возвращает FEdMode::InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale)
```

<a id="sym-1035873"></a>

## FEdModeFoliage::AllowWidgetMove

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4012 · function

```
bool FEdModeFoliage::AllowWidgetMove()
```

Возвращает результат ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4012–4015

```
4014 Возвращает ShouldDrawWidget()
```

<a id="sym-1035874"></a>

## FEdModeFoliage::UsesTransformWidget

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4017 · function

```
bool FEdModeFoliage::UsesTransformWidget() const
```

Возвращает результат ShouldDrawWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4017–4020

```
4019 Возвращает ShouldDrawWidget()
```

<a id="sym-1035875"></a>

## FEdModeFoliage::ShouldDrawWidget

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4022 · function

```
bool FEdModeFoliage::ShouldDrawWidget() const
```

AST · строки 4022–4030

```
4024 Если (UISettings.GetSelectToolSelected() || (UISettings.GetLassoSelectToolSelected() && !bToolActive))
4026   Объявляет — FVector Location;
4027   Возвращает GetSelectionLocation(GetWorld(), Location)
4029 Возвращает false
```

<a id="sym-1035876"></a>

## FEdModeFoliage::GetWidgetAxisToDraw

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4032 · function

```
EAxisList::Type FEdModeFoliage::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 4032–4043

```
4034 Выбор ветви — switch (InWidgetMode)
4036   Ветка UE::Widget::WM_Translate
4037   Ветка UE::Widget::WM_Rotate
4038   Ветка UE::Widget::WM_Scale
4039     Возвращает EAxisList::XYZ
4040   Ветка default
4041     Возвращает EAxisList::None
```

<a id="sym-1035877"></a>

## FEdModeFoliage::GetPaintingBrushRadius

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4045 · function

```
float FEdModeFoliage::GetPaintingBrushRadius() const
```

AST · строки 4045–4061

```
4047 Объявляет — float Radius = UISettings.GetRadius();
4048 Объявляет — const bool bSingleInstanceMode = UISettings.IsInAnySingleInstantiationMode();
4049 Если (bSingleInstanceMode)
4051   Перебор — for (auto& FoliageMeshUI : FoliageMeshList)
4053     Объявляет — UFoliageType* Settings = FoliageMeshUI->Settings;
4054     Если (Settings->IsSelected)
4056       Записывает в Radius значение FMath::Max(Radius, Settings->GetRadius(bSingleInstanceMode))
4060 Возвращает Radius
```

<a id="sym-1035878"></a>

## FFoliageUISettings::Load

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4064 · function

```
void FFoliageUISettings::Load()
```

AST · строки 4064–4103

```
4066 Объявляет — FString WindowPositionString;
4067 Если (GConfig->GetString(TEXT("FoliageEdit"), TEXT("WindowPosition"), WindowPositionString, GEditorPerProjectIni))
4069   Объявляет — TArray<FString> PositionValues;
4070   Если (WindowPositionString.ParseIntoArray(PositionValues, TEXT(","), true) == 4)
4072     Записывает в WindowX значение FCString::Atoi(*PositionValues[0])
4073     Записывает в WindowY значение FCString::Atoi(*PositionValues[1])
4074     Записывает в WindowWidth значение FCString::Atoi(*PositionValues[2])
4075     Записывает в WindowHeight значение FCString::Atoi(*PositionValues[3])
4079 Вызывает GConfig->GetFloat(TEXT("FoliageEdit"), TEXT("Radius"), Radius, GEditorPerProjectIni)
4080 Вызывает GConfig->GetFloat(TEXT("FoliageEdit"), TEXT("PaintDensity"), PaintDensity, GEditorPerProjectIni)
4081 Вызывает GConfig->GetFloat(TEXT("FoliageEdit"), TEXT("UnpaintDensity"), UnpaintDensity, GEditorPerProjectIni)
4082 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bFilterLandscape"), bFilterLandscape, GEditorPerProjectIni)
4083 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bFilterStaticMesh"), bFilterStaticMesh, GEditorPerProjectIni)
4084 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bFilterBSP"), bFilterBSP, GEditorPerProjectIni)
4085 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bFilterFoliage"), bFilterFoliage, GEditorPerProjectIni)
4086 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bFilterTranslucent"), bFilterTranslucent, GEditorPerProjectIni)
4088 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bShowPaletteItemDetails"), bShowPaletteItemDetails, GEditorPerProjectIni)
4089 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("bShowPaletteItemTooltips"), bShowPaletteItemTooltips, GEditorPerProjectIni)
4091 Объявляет — int32 ActivePaletteViewModeAsInt = 0;
4092 Вызывает GConfig->GetInt(TEXT("FoliageEdit"), TEXT("ActivePaletteViewMode"), ActivePaletteViewModeAsInt, GEditorPerProjectIni)
4093 Записывает в ActivePaletteViewMode значение EFoliagePaletteViewMode::Type(ActivePaletteViewModeAsInt)
4095 Вызывает GConfig->GetFloat(TEXT("FoliageEdit"), TEXT("PaletteThumbnailScale"), PaletteThumbnailScale, GEditorPerProjectIni)
4097 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("IsInSingleInstantiationMode"), IsInSingleInstantiationMode, GEditorPerProjectIni)
4098 Вызывает GConfig->GetBool(TEXT("FoliageEdit"), TEXT("IsInSpawnInCurrentLevelMode"), IsInSpawnInCurrentLevelMode, GEditorPerProjectIni)
4100 Объявляет — int32 SingleInstantiationPlacementModeAsInt = 0;
4101 Вызывает GConfig->GetInt(TEXT("FoliageEdit"), TEXT("SingleInstantiationPlacementMode"), SingleInstantiationPlacementModeAsInt, GEditorPerProjectIni)
4102 Записывает в SingleInstantiationPlacementMode значение EFoliageSingleInstantiationPlacementMode::Type(SingleInstantiationPlacementModeAsInt)
```

<a id="sym-1035879"></a>

## FFoliageUISettings::Save

Source/Editor/FoliageEdit/Private/FoliageEdMode.cpp, строка 4106 · function

```
void FFoliageUISettings::Save()
```

AST · строки 4106–4128

```
4108 Объявляет — FString WindowPositionString = FString::Printf(TEXT("%d,%d,%d,%d"), WindowX, WindowY, WindowWidth, WindowHeight);
4109 Вызывает GConfig->SetString(TEXT("FoliageEdit"), TEXT("WindowPosition"), *WindowPositionString, GEditorPerProjectIni)
4111 Вызывает GConfig->SetFloat(TEXT("FoliageEdit"), TEXT("Radius"), Radius, GEditorPerProjectIni)
4112 Вызывает GConfig->SetFloat(TEXT("FoliageEdit"), TEXT("PaintDensity"), PaintDensity, GEditorPerProjectIni)
4113 Вызывает GConfig->SetFloat(TEXT("FoliageEdit"), TEXT("UnpaintDensity"), UnpaintDensity, GEditorPerProjectIni)
4114 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bFilterLandscape"), bFilterLandscape, GEditorPerProjectIni)
4115 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bFilterStaticMesh"), bFilterStaticMesh, GEditorPerProjectIni)
4116 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bFilterBSP"), bFilterBSP, GEditorPerProjectIni)
4117 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bFilterFoliage"), bFilterFoliage, GEditorPerProjectIni)
4118 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bFilterTranslucent"), bFilterTranslucent, GEditorPerProjectIni)
4120 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bShowPaletteItemDetails"), bShowPaletteItemDetails, GEditorPerProjectIni)
4121 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("bShowPaletteItemTooltips"), bShowPaletteItemTooltips, GEditorPerProjectIni)
4122 Вызывает GConfig->SetInt(TEXT("FoliageEdit"), TEXT("ActivePaletteViewMode"), ActivePaletteViewMode, GEditorPerProjectIni)
4123 Вызывает GConfig->SetFloat(TEXT("FoliageEdit"), TEXT("PaletteThumbnailScale"), PaletteThumbnailScale, GEditorPerProjectIni)
4125 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("IsInSingleInstantiationMode"), IsInSingleInstantiationMode, GEditorPerProjectIni)
4126 Вызывает GConfig->SetBool(TEXT("FoliageEdit"), TEXT("IsInSpawnInCurrentLevelMode"), IsInSpawnInCurrentLevelMode, GEditorPerProjectIni)
4127 Вызывает GConfig->SetInt(TEXT("FoliageEdit"), TEXT("SingleInstantiationPlacementMode"), (int32)SingleInstantiationPlacementMode, GEditorPerProjectIni)
```

<a id="sym-1035880"></a>

## FFoliageUISettings::Load

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 76 · prototype

```
void FFoliageUISettings::Load()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035878)

<a id="sym-1035881"></a>

## FFoliageUISettings::Save

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 77 · prototype

```
void FFoliageUISettings::Save()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035879)

<a id="sym-1035882"></a>

## FFoliageUISettings::SetWindowSizePos

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 80 · function

```
void FFoliageUISettings::SetWindowSizePos(int32 NewX,int32 NewY,int32 NewWidth,int32 NewHeight)
```

AST · строки 80–80

```
80 Записывает в WindowX значение NewX
80 Записывает в WindowY значение NewY
80 Записывает в WindowWidth значение NewWidth
80 Записывает в WindowHeight значение NewHeight
```

<a id="sym-1035883"></a>

## FFoliageUISettings::GetWindowSizePos

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 81 · function

```
void FFoliageUISettings::GetWindowSizePos(int32 & OutX,int32 & OutY,int32 & OutWidth,int32 & OutHeight)
```

AST · строки 81–81

```
81 Записывает в OutX значение WindowX
81 Записывает в OutY значение WindowY
81 Записывает в OutWidth значение WindowWidth
81 Записывает в OutHeight значение WindowHeight
```

<a id="sym-1035884"></a>

## FFoliageUISettings::GetPaintToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 84 · function

```
bool FFoliageUISettings::GetPaintToolSelected() const
```

Выбирает возвращаемое выражение по условию bPaintToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 84–84

```
84 Возвращает bPaintToolSelected ? true : false
```

<a id="sym-1035885"></a>

## FFoliageUISettings::SetPaintToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 85 · function

```
void FFoliageUISettings::SetPaintToolSelected(bool InbPaintToolSelected)
```

Выполняет присваивание bPaintToolSelected из InbPaintToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в bPaintToolSelected значение InbPaintToolSelected
```

<a id="sym-1035886"></a>

## FFoliageUISettings::GetReapplyToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 86 · function

```
bool FFoliageUISettings::GetReapplyToolSelected() const
```

Выбирает возвращаемое выражение по условию bReapplyToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 86–86

```
86 Возвращает bReapplyToolSelected ? true : false
```

<a id="sym-1035887"></a>

## FFoliageUISettings::SetReapplyToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 87 · function

```
void FFoliageUISettings::SetReapplyToolSelected(bool InbReapplyToolSelected)
```

Выполняет присваивание bReapplyToolSelected из InbReapplyToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в bReapplyToolSelected значение InbReapplyToolSelected
```

<a id="sym-1035888"></a>

## FFoliageUISettings::GetSelectToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 88 · function

```
bool FFoliageUISettings::GetSelectToolSelected() const
```

Выбирает возвращаемое выражение по условию bSelectToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 88–88

```
88 Возвращает bSelectToolSelected ? true : false
```

<a id="sym-1035889"></a>

## FFoliageUISettings::SetSelectToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 89 · function

```
void FFoliageUISettings::SetSelectToolSelected(bool InbSelectToolSelected)
```

Выполняет присваивание bSelectToolSelected из InbSelectToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в bSelectToolSelected значение InbSelectToolSelected
```

<a id="sym-1035890"></a>

## FFoliageUISettings::GetLassoSelectToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 90 · function

```
bool FFoliageUISettings::GetLassoSelectToolSelected() const
```

Выбирает возвращаемое выражение по условию bLassoSelectToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 90–90

```
90 Возвращает bLassoSelectToolSelected ? true : false
```

<a id="sym-1035891"></a>

## FFoliageUISettings::SetLassoSelectToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 91 · function

```
void FFoliageUISettings::SetLassoSelectToolSelected(bool InbLassoSelectToolSelected)
```

Выполняет присваивание bLassoSelectToolSelected из InbLassoSelectToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в bLassoSelectToolSelected значение InbLassoSelectToolSelected
```

<a id="sym-1035892"></a>

## FFoliageUISettings::GetPaintBucketToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 92 · function

```
bool FFoliageUISettings::GetPaintBucketToolSelected() const
```

Выбирает возвращаемое выражение по условию bPaintBucketToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 92–92

```
92 Возвращает bPaintBucketToolSelected ? true : false
```

<a id="sym-1035893"></a>

## FFoliageUISettings::SetPaintBucketToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 93 · function

```
void FFoliageUISettings::SetPaintBucketToolSelected(bool InbPaintBucketToolSelected)
```

Выполняет присваивание bPaintBucketToolSelected из InbPaintBucketToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в bPaintBucketToolSelected значение InbPaintBucketToolSelected
```

<a id="sym-1035894"></a>

## FFoliageUISettings::GetReapplyPaintBucketToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 94 · function

```
bool FFoliageUISettings::GetReapplyPaintBucketToolSelected() const
```

Выбирает возвращаемое выражение по условию bReapplyPaintBucketToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 94–94

```
94 Возвращает bReapplyPaintBucketToolSelected ? true : false
```

<a id="sym-1035895"></a>

## FFoliageUISettings::SetReapplyPaintBucketToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 95 · function

```
void FFoliageUISettings::SetReapplyPaintBucketToolSelected(bool InbReapplyPaintBucketToolSelected)
```

Выполняет присваивание bReapplyPaintBucketToolSelected из InbReapplyPaintBucketToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в bReapplyPaintBucketToolSelected значение InbReapplyPaintBucketToolSelected
```

<a id="sym-1035896"></a>

## FFoliageUISettings::GetEraseToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 96 · function

```
bool FFoliageUISettings::GetEraseToolSelected() const
```

Выбирает возвращаемое выражение по условию bEraseToolSelected. При истинном условии вычисляется true, при ложном — false.

AST · строки 96–96

```
96 Возвращает bEraseToolSelected ? true : false
```

<a id="sym-1035897"></a>

## FFoliageUISettings::SetEraseToolSelected

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 97 · function

```
void FFoliageUISettings::SetEraseToolSelected(bool InbEraseToolSelected)
```

Выполняет присваивание bEraseToolSelected из InbEraseToolSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в bEraseToolSelected значение InbEraseToolSelected
```

<a id="sym-1035898"></a>

## FFoliageUISettings::GetRadius

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 99 · function

```
float FFoliageUISettings::GetRadius() const
```

AST · строки 99–99

```
99 Возвращает (IsInAnySingleInstantiationMode()) ? SingleInstanceModeBrushSize : Radius
```

<a id="sym-1035899"></a>

## FFoliageUISettings::SetRadius

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 100 · function

```
void FFoliageUISettings::SetRadius(float InRadius)
```

AST · строки 100–100

```
100 Если (!IsInAnySingleInstantiationMode())
100   Записывает в Radius значение InRadius
```

<a id="sym-1035900"></a>

## FFoliageUISettings::GetPaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 101 · function

```
float FFoliageUISettings::GetPaintDensity() const
```

AST · строки 101–101

```
101 Возвращает PaintDensity
```

<a id="sym-1035901"></a>

## FFoliageUISettings::SetPaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 102 · function

```
void FFoliageUISettings::SetPaintDensity(float InPaintDensity)
```

Выполняет присваивание PaintDensity из InPaintDensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в PaintDensity значение InPaintDensity
```

<a id="sym-1035902"></a>

## FFoliageUISettings::GetUnpaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 103 · function

```
float FFoliageUISettings::GetUnpaintDensity() const
```

AST · строки 103–103

```
103 Возвращает UnpaintDensity
```

<a id="sym-1035903"></a>

## FFoliageUISettings::SetUnpaintDensity

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 104 · function

```
void FFoliageUISettings::SetUnpaintDensity(float InUnpaintDensity)
```

Выполняет присваивание UnpaintDensity из InUnpaintDensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в UnpaintDensity значение InUnpaintDensity
```

<a id="sym-1035904"></a>

## FFoliageUISettings::GetFilterLandscape

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 105 · function

```
bool FFoliageUISettings::GetFilterLandscape() const
```

Выбирает возвращаемое выражение по условию bFilterLandscape. При истинном условии вычисляется true, при ложном — false.

AST · строки 105–105

```
105 Возвращает bFilterLandscape ? true : false
```

<a id="sym-1035905"></a>

## FFoliageUISettings::SetFilterLandscape

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 106 · function

```
void FFoliageUISettings::SetFilterLandscape(bool InbFilterLandscape)
```

Выполняет присваивание bFilterLandscape из InbFilterLandscape. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в bFilterLandscape значение InbFilterLandscape
```

<a id="sym-1035906"></a>

## FFoliageUISettings::GetFilterStaticMesh

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 107 · function

```
bool FFoliageUISettings::GetFilterStaticMesh() const
```

Выбирает возвращаемое выражение по условию bFilterStaticMesh. При истинном условии вычисляется true, при ложном — false.

AST · строки 107–107

```
107 Возвращает bFilterStaticMesh ? true : false
```

<a id="sym-1035907"></a>

## FFoliageUISettings::SetFilterStaticMesh

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 108 · function

```
void FFoliageUISettings::SetFilterStaticMesh(bool InbFilterStaticMesh)
```

Выполняет присваивание bFilterStaticMesh из InbFilterStaticMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в bFilterStaticMesh значение InbFilterStaticMesh
```

<a id="sym-1035908"></a>

## FFoliageUISettings::GetFilterBSP

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 109 · function

```
bool FFoliageUISettings::GetFilterBSP() const
```

Выбирает возвращаемое выражение по условию bFilterBSP. При истинном условии вычисляется true, при ложном — false.

AST · строки 109–109

```
109 Возвращает bFilterBSP ? true : false
```

<a id="sym-1035909"></a>

## FFoliageUISettings::SetFilterBSP

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 110 · function

```
void FFoliageUISettings::SetFilterBSP(bool InbFilterBSP)
```

Выполняет присваивание bFilterBSP из InbFilterBSP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в bFilterBSP значение InbFilterBSP
```

<a id="sym-1035910"></a>

## FFoliageUISettings::GetFilterFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 111 · function

```
bool FFoliageUISettings::GetFilterFoliage() const
```

AST · строки 111–111

```
111 Возвращает bFilterFoliage
```

<a id="sym-1035911"></a>

## FFoliageUISettings::SetFilterFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 112 · function

```
void FFoliageUISettings::SetFilterFoliage(bool InbFilterFoliage)
```

Выполняет присваивание bFilterFoliage из InbFilterFoliage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в bFilterFoliage значение InbFilterFoliage
```

<a id="sym-1035912"></a>

## FFoliageUISettings::GetFilterTranslucent

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 113 · function

```
bool FFoliageUISettings::GetFilterTranslucent() const
```

AST · строки 113–113

```
113 Возвращает bFilterTranslucent
```

<a id="sym-1035913"></a>

## FFoliageUISettings::SetFilterTranslucent

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 114 · function

```
void FFoliageUISettings::SetFilterTranslucent(bool InbFilterTranslucent)
```

Выполняет присваивание bFilterTranslucent из InbFilterTranslucent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в bFilterTranslucent значение InbFilterTranslucent
```

<a id="sym-1035914"></a>

## FFoliageUISettings::IsInAnySingleInstantiationMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 116 · function

```
bool FFoliageUISettings::IsInAnySingleInstantiationMode() const
```

AST · строки 116–116

```
116 Возвращает GetIsInSingleInstantiationMode() || GetIsInQuickSingleInstantiationMode()
```

<a id="sym-1035915"></a>

## FFoliageUISettings::GetIsInSingleInstantiationMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 118 · function

```
bool FFoliageUISettings::GetIsInSingleInstantiationMode() const
```

AST · строки 118–118

```
118 Возвращает IsInSingleInstantiationMode
```

<a id="sym-1035916"></a>

## FFoliageUISettings::SetIsInSingleInstantiationMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 119 · function

```
void FFoliageUISettings::SetIsInSingleInstantiationMode(bool InIsInSingleInstantiationMode)
```

Выполняет присваивание IsInSingleInstantiationMode из InIsInSingleInstantiationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в IsInSingleInstantiationMode значение InIsInSingleInstantiationMode
```

<a id="sym-1035917"></a>

## FFoliageUISettings::GetIsInQuickSingleInstantiationMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 121 · function

```
bool FFoliageUISettings::GetIsInQuickSingleInstantiationMode() const
```

AST · строки 121–121

```
121 Возвращает IsInQuickSingleInstantiationMode
```

<a id="sym-1035918"></a>

## FFoliageUISettings::SetIsInQuickSingleInstantiationMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 122 · function

```
void FFoliageUISettings::SetIsInQuickSingleInstantiationMode(bool InIsInQuickSingleInstantiationMode)
```

Выполняет присваивание IsInQuickSingleInstantiationMode из InIsInQuickSingleInstantiationMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в IsInQuickSingleInstantiationMode значение InIsInQuickSingleInstantiationMode
```

<a id="sym-1035919"></a>

## FFoliageUISettings::IsInAnyEraseMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 124 · function

```
bool FFoliageUISettings::IsInAnyEraseMode() const
```

AST · строки 124–124

```
124 Возвращает GetEraseToolSelected() || GetIsInQuickEraseMode()
```

<a id="sym-1035920"></a>

## FFoliageUISettings::GetIsInQuickEraseMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 125 · function

```
bool FFoliageUISettings::GetIsInQuickEraseMode() const
```

AST · строки 125–125

```
125 Возвращает IsInQuickEraseMode
```

<a id="sym-1035921"></a>

## FFoliageUISettings::SetIsInQuickEraseMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 126 · function

```
void FFoliageUISettings::SetIsInQuickEraseMode(bool InIsInQuickEraseMode)
```

Выполняет присваивание IsInQuickEraseMode из InIsInQuickEraseMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в IsInQuickEraseMode значение InIsInQuickEraseMode
```

<a id="sym-1035922"></a>

## FFoliageUISettings::GetSingleInstantiationPlacementMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 128 · function

```
EFoliageSingleInstantiationPlacementMode::Type FFoliageUISettings::GetSingleInstantiationPlacementMode() const
```

AST · строки 128–128

```
128 Возвращает SingleInstantiationPlacementMode
```

<a id="sym-1035923"></a>

## FFoliageUISettings::SetSingleInstantiationPlacementMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 129 · function

```
void FFoliageUISettings::SetSingleInstantiationPlacementMode(EFoliageSingleInstantiationPlacementMode::Type InSingleInstantiationPlacementMode)
```

Выполняет присваивание SingleInstantiationPlacementMode из InSingleInstantiationPlacementMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в SingleInstantiationPlacementMode значение InSingleInstantiationPlacementMode
```

<a id="sym-1035924"></a>

## FFoliageUISettings::GetSingleInstantiationCycleThroughIndex

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 131 · function

```
int32 FFoliageUISettings::GetSingleInstantiationCycleThroughIndex() const
```

AST · строки 131–131

```
131 Возвращает SingleInstantiationCycleThroughIndex
```

<a id="sym-1035925"></a>

## FFoliageUISettings::IncrementSingleInstantiationCycleThroughIndex

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 132 · function

```
void FFoliageUISettings::IncrementSingleInstantiationCycleThroughIndex()
```

AST · строки 132–132

```
132 Операция — SingleInstantiationCycleThroughIndex++
```

<a id="sym-1035926"></a>

## FFoliageUISettings::GetIsInSpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 134 · function

```
bool FFoliageUISettings::GetIsInSpawnInCurrentLevelMode() const
```

AST · строки 134–134

```
134 Возвращает IsInSpawnInCurrentLevelMode
```

<a id="sym-1035927"></a>

## FFoliageUISettings::SetSpawnInCurrentLevelMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 135 · function

```
void FFoliageUISettings::SetSpawnInCurrentLevelMode(bool InSpawnInCurrentLevelMode)
```

Выполняет присваивание IsInSpawnInCurrentLevelMode из InSpawnInCurrentLevelMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в IsInSpawnInCurrentLevelMode значение InSpawnInCurrentLevelMode
```

<a id="sym-1035928"></a>

## FFoliageUISettings::GetShowPaletteItemDetails

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 137 · function

```
bool FFoliageUISettings::GetShowPaletteItemDetails() const
```

AST · строки 137–137

```
137 Возвращает bShowPaletteItemDetails
```

<a id="sym-1035929"></a>

## FFoliageUISettings::SetShowPaletteItemDetails

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 138 · function

```
void FFoliageUISettings::SetShowPaletteItemDetails(bool InbShowPaletteItemDetails)
```

Выполняет присваивание bShowPaletteItemDetails из InbShowPaletteItemDetails. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bShowPaletteItemDetails значение InbShowPaletteItemDetails
```

<a id="sym-1035930"></a>

## FFoliageUISettings::GetShowPaletteItemTooltips

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 139 · function

```
bool FFoliageUISettings::GetShowPaletteItemTooltips() const
```

AST · строки 139–139

```
139 Возвращает bShowPaletteItemTooltips
```

<a id="sym-1035931"></a>

## FFoliageUISettings::SetShowPaletteItemTooltips

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 140 · function

```
void FFoliageUISettings::SetShowPaletteItemTooltips(bool InbShowPaletteItemTooltips)
```

Выполняет присваивание bShowPaletteItemTooltips из InbShowPaletteItemTooltips. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в bShowPaletteItemTooltips значение InbShowPaletteItemTooltips
```

<a id="sym-1035932"></a>

## FFoliageUISettings::GetActivePaletteViewMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 141 · function

```
EFoliagePaletteViewMode::Type FFoliageUISettings::GetActivePaletteViewMode() const
```

AST · строки 141–141

```
141 Возвращает ActivePaletteViewMode
```

<a id="sym-1035933"></a>

## FFoliageUISettings::SetActivePaletteViewMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 142 · function

```
void FFoliageUISettings::SetActivePaletteViewMode(EFoliagePaletteViewMode::Type InActivePaletteViewMode)
```

Выполняет присваивание ActivePaletteViewMode из InActivePaletteViewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в ActivePaletteViewMode значение InActivePaletteViewMode
```

<a id="sym-1035934"></a>

## FFoliageUISettings::GetPaletteThumbnailScale

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 143 · function

```
float FFoliageUISettings::GetPaletteThumbnailScale() const
```

AST · строки 143–143

```
143 Возвращает PaletteThumbnailScale
```

<a id="sym-1035935"></a>

## FFoliageUISettings::SetPaletteThumbnailScale

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 144 · function

```
void FFoliageUISettings::SetPaletteThumbnailScale(float InThumbnailScale)
```

Выполняет присваивание PaletteThumbnailScale из InThumbnailScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в PaletteThumbnailScale значение InThumbnailScale
```

<a id="sym-1035936"></a>

## FFoliageUISettings::FFoliageUISettings

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 146 · function

```
FFoliageUISettings::FFoliageUISettings()
```

AST · строки 146–177

```
147 Инициализирует — : WindowX(-1) , WindowY(-1) , WindowWidth(284) , WindowHeight(400) , bPaintToolSelected(true) , bReapplyToolSelected(false) , bSelectToolSelected(false) , bLassoSelectToolSelected(false) , bPaintBucketToolSelected(false) , bReapplyPaintBucketToolSelected(false) , bEraseToolSelected(false) , bShowPaletteItemDetails(true) , bShowPaletteItemTooltips(true) , ActivePaletteViewMode(EFoliagePaletteViewMode::Thumbnail) , PaletteThumbnailScale(0.3f) , Radius(250.f) , PaintDensity(0.5f) , UnpaintDensity(0.f) , IsInSingleInstantiationMode(false) , IsInQuickSingleInstantiationMode(false) , IsInQuickEraseMode(false) , SingleInstantiationPlacementMode(EFoliageSingleInstantiationPlacementMode::Type::All) , SingleInstantiationCycleThroughIndex(0) , IsInSpawnInCurrentLevelMode(false) , bFilterLandscape(true) , bFilterStaticMesh(true) , bFilterBSP(true) , bFilterFoliage(false) , bFilterTranslucent(false)
176 Пустое тело функции.
```

<a id="sym-1035937"></a>

## FFoliageUISettings::~FFoliageUISettings

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 179 · prototype

```
FFoliageUISettings::~FFoliageUISettings()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1035938"></a>

## FFoliageMeshUIInfo::FFoliageMeshUIInfo

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 226 · prototype

```
FFoliageMeshUIInfo::FFoliageMeshUIInfo(UFoliageType * InSettings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035715)

<a id="sym-1035939"></a>

## FFoliageMeshUIInfo::operator ==

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 228 · function

```
bool FFoliageMeshUIInfo::operator ==(const FFoliageMeshUIInfo & Other) const
```

Результат определяет оператор == для левого операнда Settings и правого операнда Other.Settings.

AST · строки 228–231

```
230 Возвращает Settings == Other.Settings
```

<a id="sym-1035940"></a>

## FFoliageMeshUIInfo::GetNameText

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 233 · prototype

```
FText FFoliageMeshUIInfo::GetNameText() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035716)

<a id="sym-1035941"></a>

## FMeshInfoSnapshot::FMeshInfoSnapshot

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 244 · function

```
FMeshInfoSnapshot::FMeshInfoSnapshot(FFoliageInfo * MeshInfo)
```

AST · строки 244–254

```
245 Инициализирует — : Hash(*MeshInfo->InstanceHash)
247 Объявляет — int32 NumInstances = MeshInfo->Instances.Num();
248 Вызывает Locations.Reserve(NumInstances)
249 Вызывает Locations.AddUninitialized(NumInstances)
250 Цикл — for (int32 Idx = 0; Idx < NumInstances; Idx++)
252   Записывает в Locations[Idx] значение MeshInfo->Instances[Idx].Location
```

<a id="sym-1035942"></a>

## FMeshInfoSnapshot::CountInstancesInsideSphere

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 256 · function

```
int32 FMeshInfoSnapshot::CountInstancesInsideSphere(const FSphere & Sphere) const
```

AST · строки 256–270

```
258 Объявляет — int32 Count = 0;
260 Объявляет — auto TempInstances = Hash.GetInstancesOverlappingBox(FBox::BuildAABB(Sphere.Center, FVector(Sphere.W)));
261 Перебор — for (int32 Idx : TempInstances)
263   Если (FSphere(Locations[Idx], 0.f).IsInside(Sphere))
265     Операция — Count++
269 Возвращает Count
```

<a id="sym-1035943"></a>

## FFoliagePaintingGeometryFilter::FFoliagePaintingGeometryFilter

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 284 · function

```
FFoliagePaintingGeometryFilter::FFoliagePaintingGeometryFilter(const FFoliageUISettings & InUISettings)
```

AST · строки 284–291

```
285 Инициализирует — : bAllowLandscape(InUISettings.bFilterLandscape) , bAllowStaticMesh(InUISettings.bFilterStaticMesh) , bAllowBSP(InUISettings.bFilterBSP) , bAllowFoliage(InUISettings.bFilterFoliage) , bAllowTranslucent(InUISettings.bFilterTranslucent)
290 Пустое тело функции.
```

<a id="sym-1035944"></a>

## FFoliagePaintingGeometryFilter::FFoliagePaintingGeometryFilter

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 293 · function

```
FFoliagePaintingGeometryFilter::FFoliagePaintingGeometryFilter()
```

AST · строки 293–300

```
294 Инициализирует — : bAllowLandscape(false) , bAllowStaticMesh(false) , bAllowBSP(false) , bAllowFoliage(false) , bAllowTranslucent(false)
299 Пустое тело функции.
```

<a id="sym-1035945"></a>

## FFoliagePaintingGeometryFilter::operator () 

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 302 · prototype

```
bool FFoliagePaintingGeometryFilter::operator () (const UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035723)

<a id="sym-1035946"></a>

## FEdModeFoliage::FEdModeFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 328 · prototype

```
FEdModeFoliage::FEdModeFoliage()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035724)

Комментарий исходника

```
Constructor
```

<a id="sym-1035947"></a>

## FEdModeFoliage::~FEdModeFoliage

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 331 · prototype

```
FEdModeFoliage::~FEdModeFoliage()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035732)

Комментарий исходника

```
Destructor
```

<a id="sym-1035948"></a>

## FEdModeFoliage::AddReferencedObjects

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 334 · prototype

```
void FEdModeFoliage::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035733)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1035949"></a>

## FEdModeFoliage::Enter

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 337 · prototype

```
void FEdModeFoliage::Enter()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035734)

Комментарий исходника

```
FEdMode: Called when the mode is entered
```

<a id="sym-1035950"></a>

## FEdModeFoliage::Exit

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 340 · prototype

```
void FEdModeFoliage::Exit()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035735)

Комментарий исходника

```
FEdMode: Called when the mode is exited
```

<a id="sym-1035951"></a>

## FEdModeFoliage::PostUndo

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 343 · prototype

```
void FEdModeFoliage::PostUndo()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035738)

Комментарий исходника

```
FEdMode: Called after an Undo operation
```

<a id="sym-1035952"></a>

## FEdModeFoliage::UsesToolkits

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 345 · function

```
bool FEdModeFoliage::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 345–345

```
345 Возвращает true
```

<a id="sym-1035953"></a>

## FEdModeFoliage::NotifyNewCurrentLevel

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 348 · prototype

```
void FEdModeFoliage::NotifyNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035739)

Комментарий исходника

```
Called when the current level changes
```

<a id="sym-1035954"></a>

## FEdModeFoliage::NotifyLevelAddedToWorld

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 349 · prototype

```
void FEdModeFoliage::NotifyLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035740)

<a id="sym-1035955"></a>

## FEdModeFoliage::NotifyLevelRemovedFromWorld

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 350 · prototype

```
void FEdModeFoliage::NotifyLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035741)

<a id="sym-1035956"></a>

## FEdModeFoliage::NotifyAssetRemoved

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 353 · prototype

```
void FEdModeFoliage::NotifyAssetRemoved(const FAssetData & AssetInfo)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035742)

Комментарий исходника

```
Called when asset is removed
```

<a id="sym-1035957"></a>

## FEdModeFoliage::NotifyActorSelectionChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 356 · prototype

```
void FEdModeFoliage::NotifyActorSelectionChanged(bool bSelect,const TArray<AActor * > & Selection)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035743)

Комментарий исходника

```
Called when actor foliage selection changes
```

<a id="sym-1035958"></a>

## FEdModeFoliage::MouseMove

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 368 · prototype

```
bool FEdModeFoliage::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035762)

Комментарий исходника

```
Called when the mouse is moved over the viewport

@param	InViewportClient	Level editor viewport client that captured the mouse input
@param	InViewport			Viewport that captured the mouse input
@param	InMouseX			New mouse cursor X coordinate
@param	InMouseY			New mouse cursor Y coordinate

@return	true if input was handled
```

<a id="sym-1035959"></a>

## FEdModeFoliage::CapturedMouseMove

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 380 · prototype

```
bool FEdModeFoliage::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035763)

Комментарий исходника

```
FEdMode: Called when the mouse is moved while a window input capture is in effect

@param	InViewportClient	Level editor viewport client that captured the mouse input
@param	InViewport			Viewport that captured the mouse input
@param	InMouseX			New mouse cursor X coordinate
@param	InMouseY			New mouse cursor Y coordinate

@return	true if input was handled
```

<a id="sym-1035960"></a>

## FEdModeFoliage::StartTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 383 · prototype

```
bool FEdModeFoliage::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035869)

Комментарий исходника

```
FEdMode: Called when a mouse button is pressed
```

<a id="sym-1035961"></a>

## FEdModeFoliage::EndTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 386 · prototype

```
bool FEdModeFoliage::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035871)

Комментарий исходника

```
FEdMode: Called when a mouse button is released
```

<a id="sym-1035962"></a>

## FEdModeFoliage::Tick

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 389 · prototype

```
void FEdModeFoliage::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035758)

Комментарий исходника

```
FEdMode: Called once per frame
```

<a id="sym-1035963"></a>

## FEdModeFoliage::InputKey

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 392 · prototype

```
bool FEdModeFoliage::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035860)

Комментарий исходника

```
FEdMode: Called when a key is pressed
```

<a id="sym-1035964"></a>

## FEdModeFoliage::InputDelta

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 395 · prototype

```
bool FEdModeFoliage::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035872)

Комментарий исходника

```
FEdMode: Called when mouse drag input it applied
```

<a id="sym-1035965"></a>

## FEdModeFoliage::Render

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 398 · prototype

```
void FEdModeFoliage::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035861)

Комментарий исходника

```
FEdMode: Render elements for the Foliage tool
```

<a id="sym-1035966"></a>

## FEdModeFoliage::DrawHUD

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 401 · prototype

```
void FEdModeFoliage::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035862)

Комментарий исходника

```
FEdMode: Render HUD elements for this tool
```

<a id="sym-1035967"></a>

## FEdModeFoliage::Select

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 404 · prototype

```
bool FEdModeFoliage::Select(AActor * InActor,bool bInSelected)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035864)

Комментарий исходника

```
FEdMode: Handling SelectActor
```

<a id="sym-1035968"></a>

## FEdModeFoliage::IsSelectionAllowed

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 407 · prototype

```
bool FEdModeFoliage::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035863)

Комментарий исходника

```
FEdMode: Check to see if an actor can be selected in this mode - no side effects
```

<a id="sym-1035969"></a>

## FEdModeFoliage::ActorSelectionChangeNotify

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 410 · prototype

```
void FEdModeFoliage::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035865)

Комментарий исходника

```
FEdMode: Called when the currently selected actor has changed
```

<a id="sym-1035970"></a>

## FEdModeFoliage::HandleClick

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 413 · prototype

```
bool FEdModeFoliage::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035867)

Комментарий исходника

```
Notifies all active modes of mouse click messages.
```

<a id="sym-1035971"></a>

## FEdModeFoliage::MoveSelectedFoliageToLevel

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 416 · prototype

```
void FEdModeFoliage::MoveSelectedFoliageToLevel(ULevel * InTargetLevel)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035852)

Комментарий исходника

```
Moves selected foliage instances to the target level.
```

<a id="sym-1035972"></a>

## FEdModeFoliage::CanMoveSelectedFoliageToLevel

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 419 · prototype

```
bool FEdModeFoliage::CanMoveSelectedFoliageToLevel(ULevel * InTargetLevel) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035851)

Комментарий исходника

```
Tell us if we can moves selected foliage instances to the target level.
```

<a id="sym-1035973"></a>

## FEdModeFoliage::MoveSelectedFoliageToActorEditorContext

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 422 · prototype

```
void FEdModeFoliage::MoveSelectedFoliageToActorEditorContext()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035850)

Комментарий исходника

```
Moves selected foliage instances to the current actor editor context
```

<a id="sym-1035974"></a>

## FEdModeFoliage::EndTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 425 · prototype

```
bool FEdModeFoliage::EndTracking()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035870)

Комментарий исходника

```
Ends tracking and end potential transaction
```

<a id="sym-1035975"></a>

## FEdModeFoliage::GetWidgetLocation

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 428 · prototype

```
FVector FEdModeFoliage::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035868)

Комментарий исходника

```
FEdMode: widget handling
```

<a id="sym-1035976"></a>

## FEdModeFoliage::AllowWidgetMove

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 429 · prototype

```
bool FEdModeFoliage::AllowWidgetMove()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035873)

<a id="sym-1035977"></a>

## FEdModeFoliage::ShouldDrawWidget

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 430 · prototype

```
bool FEdModeFoliage::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035875)

<a id="sym-1035978"></a>

## FEdModeFoliage::UsesTransformWidget

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 431 · prototype

```
bool FEdModeFoliage::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035874)

<a id="sym-1035979"></a>

## FEdModeFoliage::GetWidgetAxisToDraw

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 432 · prototype

```
EAxisList::Type FEdModeFoliage::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035876)

<a id="sym-1035980"></a>

## FEdModeFoliage::DisallowMouseDeltaTracking

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 434 · prototype

```
bool FEdModeFoliage::DisallowMouseDeltaTracking() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035756)

<a id="sym-1035981"></a>

## FEdModeFoliage::OnObjectsReplaced

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 437 · prototype

```
void FEdModeFoliage::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035757)

Комментарий исходника

```
Called when objects are replaced (after a BP compile for instance)
```

<a id="sym-1035982"></a>

## FEdModeFoliage::ForceRealTimeViewports

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 440 · prototype

```
void FEdModeFoliage::ForceRealTimeViewports(const bool bEnable)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035866)

Комментарий исходника

```
Forces real-time perspective viewports
```

<a id="sym-1035983"></a>

## FEdModeFoliage::StartFoliageBrushTrace

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 443 · prototype

```
void FEdModeFoliage::StartFoliageBrushTrace(FEditorViewportClient * ViewportClient,class UViewportInteractor * Interactor=nullptr)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035759)

Комментарий исходника

```
Start foliage tracing
```

<a id="sym-1035984"></a>

## FEdModeFoliage::EndFoliageBrushTrace

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 446 · prototype

```
void FEdModeFoliage::EndFoliageBrushTrace()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035760)

Комментарий исходника

```
End foliage tracing
```

<a id="sym-1035985"></a>

## FEdModeFoliage::FoliageBrushTrace

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 449 · prototype

```
void FEdModeFoliage::FoliageBrushTrace(FEditorViewportClient * ViewportClient,const FVector & InRayOrigin,const FVector & InRayDirection)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035761)

Комментарий исходника

```
Trace under the mouse cursor and update brush position
```

<a id="sym-1035986"></a>

## FEdModeFoliage::GetRandomVectorInBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 453 · prototype

```
void FEdModeFoliage::GetRandomVectorInBrush(FVector & OutStart,FVector & OutEnd)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035764)

Комментарий исходника

```
Generate start/end points for a random trace inside the sphere brush.
returns a line segment inside the sphere parallel to the view direction
```

<a id="sym-1035987"></a>

## FEdModeFoliage::PreApplyBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 456 · prototype

```
void FEdModeFoliage::PreApplyBrush()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035826)

Комментарий исходника

```
Setup before call to ApplyBrush
```

<a id="sym-1035988"></a>

## FEdModeFoliage::ApplyBrush

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 459 · prototype

```
void FEdModeFoliage::ApplyBrush(FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035827)

Комментарий исходника

```
Apply brush
```

<a id="sym-1035989"></a>

## FEdModeFoliage::GetFoliageMeshList

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 462 · prototype

```
TArray<FFoliageMeshUIInfoPtr> & FEdModeFoliage::GetFoliageMeshList()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035838)

Комментарий исходника

```
Get list of meshes for current level
```

<a id="sym-1035990"></a>

## FEdModeFoliage::PopulateFoliageMeshList

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 465 · prototype

```
void FEdModeFoliage::PopulateFoliageMeshList()
```

[Разбор связанной реализации](symbols-1036.md#sym-1035839)

Комментарий исходника

```
Populate mesh with foliage mesh settings found across world
```

<a id="sym-1035991"></a>

## FEdModeFoliage::OnFoliageMeshListSortModeChanged

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 468 · prototype

```
void FEdModeFoliage::OnFoliageMeshListSortModeChanged(EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035842)

Комментарий исходника

```
Handler for mesh list sort mode changes
```

<a id="sym-1035992"></a>

## FEdModeFoliage::GetFoliageMeshListSortMode

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 471 · prototype

```
EColumnSortMode::Type FEdModeFoliage::GetFoliageMeshListSortMode() const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035843)

Комментарий исходника

```
Returns foliage mesh list sort mode
```

<a id="sym-1035993"></a>

## FEdModeFoliage::OnInstanceCountUpdated

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 474 · prototype

```
void FEdModeFoliage::OnInstanceCountUpdated(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035844)

Комментарий исходника

```
Handler for foliage mesh instance count changes
```

<a id="sym-1035994"></a>

## FEdModeFoliage::CalcTotalInstanceCount

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 477 · prototype

```
void FEdModeFoliage::CalcTotalInstanceCount(int32 & OutInstanceCountTotal,int32 & OutInstanceCountCurrentLevel)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035846)

Комментарий исходника

```
Counts total number of instances in current level and across whole world
```

<a id="sym-1035995"></a>

## FEdModeFoliage::CanPaint

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 480 · prototype

```
bool FEdModeFoliage::CanPaint(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035847)

Комментарий исходника

```
Whether any of the selected foliage types can be painted into level
```

<a id="sym-1035996"></a>

## FEdModeFoliage::CanPaint

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 483 · prototype

```
bool FEdModeFoliage::CanPaint(const UFoliageType * FoliageType,const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035848)

Комментарий исходника

```
Whether specified FoliageType can be painted into level
```

<a id="sym-1035997"></a>

## FEdModeFoliage::IsModifierButtonPressed

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 486 · prototype

```
bool FEdModeFoliage::IsModifierButtonPressed(const FEditorViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1036.md#sym-1035849)

Комментарий исходника

```
Shift or modifier button pressed
```

<a id="sym-1035998"></a>

## FEdModeFoliage::AddFoliageAsset

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 489 · prototype

```
UFoliageType * FEdModeFoliage::AddFoliageAsset(UObject * InAsset,bool bInPlaceholderAsset=false)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035853)

Комментарий исходника

```
Add a new asset (FoliageType or StaticMesh)
```

<a id="sym-1035999"></a>

## FEdModeFoliage::RemoveFoliageType

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 492 · prototype

```
bool FEdModeFoliage::RemoveFoliageType(UFoliageType ** FoliageTypes,int32 Num)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035854)

Комментарий исходника

```
Remove a list of Foliage types
```

<a id="sym-1036000"></a>

## FEdModeFoliage::ReallocateClusters

Source/Editor/FoliageEdit/Private/FoliageEdMode.h, строка 495 · prototype

```
void FEdModeFoliage::ReallocateClusters(UFoliageType * Settings)
```

[Разбор связанной реализации](symbols-1036.md#sym-1035859)

Комментарий исходника

```
Reapply cluster settings to all the instances
```

