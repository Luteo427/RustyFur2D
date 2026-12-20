# Записи 1444001–1445000

[По модулям](README.md) · [Предыдущий том](symbols-1444.md) · [Следующий том](symbols-1446.md)

<a id="sym-1444001"></a>

## UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 104 · function

```
UViewAdjustedStaticMeshGizmoComponent * UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent(UStaticMesh * Mesh,UInteractiveGizmoManager * GizmoManager,UObject * OwnerComponentOrActor,const FLinearColor & Color,bool bAddHoverMaterial)
```

Границы Ctags · строки 104–110

```
108 Возвращает CreateDefaultMaterialGizmoMeshComponent(Mesh, UE::GizmoUtil::GetGizmoViewContext(GizmoManager), OwnerComponentOrActor, Color, bAddHoverMaterial)
```

<a id="sym-1444002"></a>

## UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 113 · function

```
float UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(const FSceneView * View,const FVector & Location,const double InDPIScale)
```

Границы Ctags · строки 113–127

```
118 Объявляет — using namespace GizmoRenderingUtilLocals;
120 Если (!ensure(View))
122   Возвращает 1.0f
125 Объявляет — UE::GizmoRenderingUtil::FSceneViewWrapper Wrapper(*View);
126 Возвращает CalculateLocalPixelToWorldScale(&Wrapper, Location, true, InDPIScale)
```

<a id="sym-1444003"></a>

## UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 130 · function

```
RealType UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(const UE::GizmoRenderingUtil::ISceneViewInterface * View,const FVector & Location,const bool bInWithDPIScale,const TOptional<double> & InDPIScale)
```

Границы Ctags · строки 130–186

```
136 Объявляет — using namespace GizmoRenderingUtilLocals;
150 Объявляет — constexpr double Offset = 0.01;
152 Объявляет — double OffsetDelta;
153 Если (View->IsPerspectiveProjection())
156   Объявляет — FVector4 LocationScreenPoint = View->WorldToScreen(Location);
157   Записывает в OffsetDelta значение LocationScreenPoint.W * Offset
159 Иначе
163   Объявляет — const FMatrix& ProjMatrix = View->GetProjectionMatrix();
164   Записывает в OffsetDelta значение FMath::Abs(1.0 / ProjMatrix.M[0][0]) * Offset
168 Объявляет — FVector2D PixelA = WorldToPixelDouble(View, Location);
169 Объявляет — FVector OffsetPointWorld = Location + OffsetDelta * View->GetViewRight() + OffsetDelta * View->GetViewUp();
170 Объявляет — FVector2D PixelB = WorldToPixelDouble(View, OffsetPointWorld);
172 Объявляет — constexpr double MinPixelToWorldScale = (1.e-32);
173 Объявляет — constexpr double MaxPixelToWorldScale = UE_DOUBLE_BIG_NUMBER;
175 Объявляет — double PixelDeltaSqr = FMath::Max(MinPixelToWorldScale, VectorDifferenceSqr(PixelA, PixelB));
176 Объявляет — double WorldDeltaSqr = VectorDifferenceSqr(Location, OffsetPointWorld);
178 Объявляет — double Result = FMath::Sqrt(WorldDeltaSqr / PixelDeltaSqr);
179 Записывает в Result значение FMath::Clamp(Result, MinPixelToWorldScale, MaxPixelToWorldScale)
180 Если (bInWithDPIScale)
182   Обновляет Result операцией *= с InDPIScale.Get(View->GetDPIScale())
185 Возвращает static_cast<RealType>(Result)
```

<a id="sym-1444004"></a>

## UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 188 · prototype

```
float UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(const UE::GizmoRenderingUtil::ISceneViewInterface *,const FVector &,bool,const TOptional<double> &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 301](symbols-1445.md#sym-1444013) · [строка 307](symbols-1445.md#sym-1444014)

<a id="sym-1444005"></a>

## UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 191 · prototype

```
double UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(const UE::GizmoRenderingUtil::ISceneViewInterface *,const FVector &,bool,const TOptional<double> &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 301](symbols-1445.md#sym-1444013) · [строка 307](symbols-1445.md#sym-1444014)

<a id="sym-1444006"></a>

## UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 194 · function

```
float UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(const FSceneView * View,const FVector & Location,const float InScale,FVector & OutFlattenScale)
```

Границы Ctags · строки 194–206

```
200 Если (!ensure(View))
202   Возвращает 1.0f
204 Объявляет — UE::GizmoRenderingUtil::FSceneViewWrapper Wrapper(*View);
205 Возвращает CalculateViewDependentScaleAndFlatten(&Wrapper, Location, InScale, OutFlattenScale)
```

<a id="sym-1444007"></a>

## UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 209 · function

```
RealType UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(const UE::GizmoRenderingUtil::ISceneViewInterface * View,const FVector & Location,const RealType InScale,FVector & OutFlattenScale)
```

Границы Ctags · строки 209–252

```
215 Объявляет — const FMatrix& ViewMatrix = View->GetViewMatrix();
216 Объявляет — bool bIsPerspective = View->GetProjectionMatrix().M[3][3] < 1.0;
217 Объявляет — bool bIsOrthoXY = !bIsPerspective && FMath::Abs(ViewMatrix.M[2][2]) > 0.0;
218 Объявляет — bool bIsOrthoXZ = !bIsPerspective && FMath::Abs(ViewMatrix.M[1][2]) > 0.0;
219 Объявляет — bool bIsOrthoYZ = !bIsPerspective && FMath::Abs(ViewMatrix.M[0][2]) > 0.0;
220 Объявляет — RealType UniformScale = static_cast<RealType> (InScale * View->WorldToScreen(Location).W * (4.0 / View->GetUnscaledViewRect().Width() / View->GetProjectionMatrix().M[0][0]));
224 Объявляет — RealType MinimumScale = static_cast<RealType>(UE_DOUBLE_SMALL_NUMBER);
225 Если (FMath::Abs(UniformScale) < MinimumScale)
227   Записывает в UniformScale значение MinimumScale * (UniformScale < 0.0 ? -1.0 : 1.0)
230 Если (bIsPerspective)
232   Записывает в OutFlattenScale значение FVector::OneVector
234 Иначе
238   Если (bIsOrthoXY)
240     Записывает в OutFlattenScale значение FVector(1.0, 1.0, 1.0 / UniformScale)
242   Иначе
242     Если (bIsOrthoXZ)
244       Записывает в OutFlattenScale значение FVector(1.0, 1.0 / UniformScale, 1.0)
246     Иначе
246       Если (bIsOrthoYZ)
248         Записывает в OutFlattenScale значение FVector(1.0 / UniformScale, 1.0, 1.0)
251 Возвращает UniformScale
```

<a id="sym-1444008"></a>

## UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 254 · prototype

```
float UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(const UE::GizmoRenderingUtil::ISceneViewInterface *,const FVector &,float,FVector &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 315](symbols-1445.md#sym-1444015) · [строка 43](symbols-1445.md#sym-1444253)

<a id="sym-1444009"></a>

## UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 257 · prototype

```
double UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(const UE::GizmoRenderingUtil::ISceneViewInterface *,const FVector &,double,FVector &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 315](symbols-1445.md#sym-1444015) · [строка 43](symbols-1445.md#sym-1444253)

<a id="sym-1444010"></a>

## UE::GizmoRenderingUtil::GetDefaultGizmoComponentMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 260 · function

```
UMaterialInterface * UE::GizmoRenderingUtil::GetDefaultGizmoComponentMaterial(const FLinearColor & Color,UObject * Outer)
```

Границы Ctags · строки 260–263

```
262 Возвращает GetDefaultGizmoComponentMaterial(Color, FDefaultGizmoMaterialExtraParams(), Outer)
```

<a id="sym-1444011"></a>

## UE::GizmoRenderingUtil::GetDefaultGizmoComponentMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 265 · function

```
UMaterialInterface * UE::GizmoRenderingUtil::GetDefaultGizmoComponentMaterial(const FLinearColor & Color,const FDefaultGizmoMaterialExtraParams & Params,UObject * Outer)
```

Границы Ctags · строки 265–278

```
267 Объявляет — UMaterialInterface* Material = Params.bDimOccluded ? LoadObject<UMaterial>(nullptr, TEXT("/Engine/InteractiveToolsFramework/Materials/GizmoComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/Engine/InteractiveToolsFramework/Materials/GizmoComponentMaterial_NotDimmed"));
269 Если (Material == nullptr)
271   Возвращает nullptr
274 Объявляет — UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, Outer);
276 Вызывает MatInstance->SetVectorParameterValue(TEXT("GizmoColor"), Color)
277 Возвращает MatInstance
```

<a id="sym-1444012"></a>

## UE::GizmoRenderingUtil::GetDefaultAxisColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 280 · function

```
FLinearColor UE::GizmoRenderingUtil::GetDefaultAxisColor(EAxis::Type Axis)
```

Границы Ctags · строки 280–294

```
283 Выбор ветви — switch (Axis)
285   Ветка EAxis::X
286     Возвращает AxisDisplayInfo::GetAxisColor(EAxisList::X)
287   Ветка EAxis::Y
288     Возвращает AxisDisplayInfo::GetAxisColor(EAxisList::Y)
289   Ветка EAxis::Z
290     Возвращает AxisDisplayInfo::GetAxisColor(EAxisList::Z)
291   Ветка default
292     Возвращает FLinearColor::White
```

<a id="sym-1444013"></a>

## GizmoRenderingUtil::CalculateLocalPixelToWorldScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 297 · function

```
float GizmoRenderingUtil::CalculateLocalPixelToWorldScale(const FSceneView * View,const FVector & Location)
```

Возвращает результат UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale с аргументами View, Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–302

```
301 Возвращает UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, Location)
```

<a id="sym-1444014"></a>

## GizmoRenderingUtil::CalculateLocalPixelToWorldScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 303 · function

```
float GizmoRenderingUtil::CalculateLocalPixelToWorldScale(const UGizmoViewContext * ViewContext,const FVector & Location)
```

Возвращает результат UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale с аргументами ViewContext, Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–308

```
307 Возвращает UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(ViewContext, Location)
```

<a id="sym-1444015"></a>

## GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 309 · function

```
float GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(const FSceneView * View,const FVector & Location,const float InScale,FVector & OutFlattenScale)
```

Возвращает результат UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten с аргументами View, Location, InScale, OutFlattenScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–316

```
315 Возвращает UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(View, Location, InScale, OutFlattenScale)
```

<a id="sym-1444016"></a>

## UE::GizmoUtil::CreateGizmoViaSimpleBuilder

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 12 · function

```
UInteractiveGizmo * UE::GizmoUtil::CreateGizmoViaSimpleBuilder(UInteractiveGizmoManager * GizmoManager,TSubclassOf<UInteractiveGizmo> GizmoClass,const FString & InstanceIdentifier,void * Owner)
```

Границы Ctags · строки 12–30

```
15 Если (!ensure(GizmoManager))
17   Возвращает nullptr
20 Объявляет — const FString BuilderIdentifier = "__CreateGizmoViaSimpleBuilder_TemporaryBuilder";
22 Объявляет — USimpleLambdaInteractiveGizmoBuilder* Builder = NewObject<USimpleLambdaInteractiveGizmoBuilder>();
23 Записывает в Builder->BuilderFunc значение [GizmoManager, GizmoClass](const FToolBuilderState& SceneState) { return NewObject<UInteractiveGizmo>(GizmoManager, GizmoClass.Get()); }
25 Вызывает GizmoManager->RegisterGizmoType(BuilderIdentifier, Builder)
26 Объявляет — UInteractiveGizmo* Gizmo = GizmoManager->CreateGizmo(BuilderIdentifier, InstanceIdentifier, Owner);
27 Вызывает GizmoManager->DeregisterGizmoType(BuilderIdentifier)
29 Возвращает Gizmo
```

<a id="sym-1444017"></a>

## UE::GizmoUtil::CreateGizmoViaSimpleBuilder::__anon567380c60102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 23 · function

```
UE::GizmoUtil::CreateGizmoViaSimpleBuilder::__anon567380c60102(const FToolBuilderState& SceneState)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [GizmoManager, GizmoClass]
23 Возвращает NewObject<UInteractiveGizmo>(GizmoManager, GizmoClass.Get())
```

<a id="sym-1444018"></a>

## FGizmoElementAccessor::GetSubElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 32 · function

```
TConstArrayView<TObjectPtr<UGizmoElementBase>> FGizmoElementAccessor::GetSubElements(const UGizmoElementBase & InGizmoElement)
```

Возвращает результат InGizmoElement.GetSubElements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает InGizmoElement.GetSubElements()
```

<a id="sym-1444019"></a>

## FGizmoElementAccessor::GetSubElementsRecursive

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 37 · function

```
void FGizmoElementAccessor::GetSubElementsRecursive(const UGizmoElementBase & InGizmoElement,TArray<TObjectPtr<UGizmoElementBase>> & OutElements)
```

Передаёт управление InGizmoElement.GetSubElementsRecursive с аргументами OutElements. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает InGizmoElement.GetSubElementsRecursive(OutElements)
```

<a id="sym-1444020"></a>

## FGizmoElementAccessor::GetSubElementsRecursive

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 42 · function

```
bool FGizmoElementAccessor::GetSubElementsRecursive(const UGizmoElementBase & InGizmoElement,TArray<TObjectPtr<UGizmoElementBase>> & OutElements,const uint32 InPartId)
```

Возвращает результат InGizmoElement.GetSubElementsRecursive с аргументами OutElements, InPartId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает InGizmoElement.GetSubElementsRecursive(OutElements, InPartId)
```

<a id="sym-1444021"></a>

## FGizmoElementAccessor::UpdateRenderState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 47 · function

```
bool FGizmoElementAccessor::UpdateRenderState(UGizmoElementBase & InGizmoElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState) const
```

AST · строки 47–52

```
49 Объявляет — FQuat AlignRot;
50 Объявляет — bool bHasAlignRot;
51 Возвращает UpdateRenderState(InGizmoElement, InRenderAPI, InLocalCenter, InOutRenderState, bHasAlignRot, AlignRot)
```

<a id="sym-1444022"></a>

## FGizmoElementAccessor::UpdateRenderState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 54 · function

```
bool FGizmoElementAccessor::UpdateRenderState(UGizmoElementBase & InGizmoElement,IToolsContextRenderAPI * InRenderAPI,const FVector & InLocalCenter,UGizmoElementBase::FRenderTraversalState & InOutRenderState,bool & bOutHasAlignRot,FQuat & OutAlignRot) const
```

AST · строки 54–62

```
56 Если (!ensure(InRenderAPI))
58   Возвращает false
61 Возвращает InGizmoElement.UpdateRenderState(InRenderAPI, InLocalCenter, InOutRenderState, bOutHasAlignRot, OutAlignRot)
```

<a id="sym-1444023"></a>

## FGizmoElementAccessor::IsEnabledForInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 64 · function

```
bool FGizmoElementAccessor::IsEnabledForInteractionState(const UGizmoElementBase & InGizmoElement,const TOptional<EGizmoElementInteractionState> & InInteractionState)
```

AST · строки 64–67

```
66 Возвращает InGizmoElement.GetEnabledForInteractionState(InInteractionState.Get(InGizmoElement.GetElementInteractionState()))
```

<a id="sym-1444024"></a>

## FGizmoElementAccessor::IsPartial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoUtil.cpp, строка 69 · function

```
bool FGizmoElementAccessor::IsPartial(UGizmoElementCircleBase & InGizmoElement,const FVector & InWorldCenter,const FVector & InWorldNormal,const FVector & InViewLocation,const FVector & InViewDirection,const bool bIsPerspectiveProjection)
```

Возвращает результат InGizmoElement.IsPartial с аргументами InWorldCenter, InWorldNormal, InViewLocation, InViewDirection, bIsPerspectiveProjection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–78

```
77 Возвращает InGizmoElement.IsPartial(InWorldCenter, InWorldNormal, InViewLocation, InViewDirection, bIsPerspectiveProjection)
```

<a id="sym-1444025"></a>

## UGizmoLambdaHitTarget::IsHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 9 · function

```
FInputRayHit UGizmoLambdaHitTarget::IsHit(const FInputDeviceRay & ClickPos) const
```

AST · строки 9–16

```
11 Если (IsHitFunction)
13   Возвращает IsHitFunction(ClickPos)
15 Возвращает FInputRayHit()
```

<a id="sym-1444026"></a>

## UGizmoLambdaHitTarget::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 18 · function

```
void UGizmoLambdaHitTarget::UpdateHoverState(bool bHovering)
```

AST · строки 18–24

```
20 Если (UpdateHoverFunction)
22   Вызывает UpdateHoverFunction(bHovering)
```

<a id="sym-1444027"></a>

## UGizmoLambdaHitTarget::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 26 · function

```
void UGizmoLambdaHitTarget::UpdateInteractingState(bool bInteracting)
```

AST · строки 26–32

```
28 Если (UpdateInteractingFunction)
30   Вызывает UpdateInteractingFunction(bInteracting)
```

<a id="sym-1444028"></a>

## UGizmoLambdaHitTarget::UpdateSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 34 · function

```
void UGizmoLambdaHitTarget::UpdateSelectedState(bool bSelected)
```

AST · строки 34–40

```
36 Если (UpdateSelectedFunction)
38   Вызывает UpdateSelectedFunction(bSelected)
```

<a id="sym-1444029"></a>

## UGizmoLambdaHitTarget::UpdateSubdueState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 42 · function

```
void UGizmoLambdaHitTarget::UpdateSubdueState(bool bSubdued)
```

AST · строки 42–48

```
44 Если (UpdateSubdueFunction)
46   Вызывает UpdateSubdueFunction(bSubdued)
```

<a id="sym-1444030"></a>

## UGizmoComponentHitTarget::IsHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 50 · function

```
FInputRayHit UGizmoComponentHitTarget::IsHit(const FInputDeviceRay & ClickPos) const
```

AST · строки 50–72

```
52 Объявляет — FInputRayHit Hit;
53 Если (Component && (!Condition || Condition(ClickPos)))
56   Объявляет — bool bVisible = Component->IsVisible() && ( Component->GetOwner() && Component->GetOwner()->IsHidden() == false );
57   Ветка препроцессора — #if WITH_EDITOR
58     Записывает в bVisible значение bVisible && Component->IsVisibleInEditor() && (Component->GetOwner() && Component->GetOwner()->IsHiddenEd() == false)
61   Если (bVisible)
63     Объявляет — FVector End = ClickPos.WorldRay.PointAt(HALF_WORLD_MAX);
64     Объявляет — FHitResult OutHit;
65     Если (Component->LineTraceComponent(OutHit, ClickPos.WorldRay.Origin, End, FCollisionQueryParams(SCENE_QUERY_STAT(HitTest), true)))
67       Возвращает FInputRayHit(OutHit.Distance)
71 Возвращает Hit
```

<a id="sym-1444031"></a>

## UGizmoComponentHitTarget::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 74 · function

```
void UGizmoComponentHitTarget::UpdateHoverState(bool bHovering)
```

AST · строки 74–80

```
76 Если (UpdateHoverFunction)
78   Вызывает UpdateHoverFunction(bHovering)
```

<a id="sym-1444032"></a>

## UGizmoComponentHitTarget::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 82 · function

```
void UGizmoComponentHitTarget::UpdateInteractingState(bool bHovering)
```

AST · строки 82–88

```
84 Если (UpdateInteractingFunction)
86   Вызывает UpdateInteractingFunction(bHovering)
```

<a id="sym-1444033"></a>

## UGizmoComponentHitTarget::UpdateSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 90 · function

```
void UGizmoComponentHitTarget::UpdateSelectedState(bool bSelected)
```

AST · строки 90–96

```
92 Если (UpdateSelectedFunction)
94   Вызывает UpdateSelectedFunction(bSelected)
```

<a id="sym-1444034"></a>

## UGizmoComponentHitTarget::UpdateSubdueState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 98 · function

```
void UGizmoComponentHitTarget::UpdateSubdueState(bool bSubdued)
```

AST · строки 98–104

```
100 Если (UpdateSubduedFunction)
102   Вызывает UpdateSubduedFunction(bSubdued)
```

<a id="sym-1444035"></a>

## UGizmoComponentHitTarget::Construct

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/HitTargets.cpp, строка 106 · function

```
UGizmoComponentHitTarget * UGizmoComponentHitTarget::Construct(UPrimitiveComponent * Component,UObject * Outer)
```

AST · строки 106–111

```
108 Объявляет — UGizmoComponentHitTarget* NewHitTarget = NewObject<UGizmoComponentHitTarget>(Outer);
109 Записывает в NewHitTarget->Component значение Component
110 Возвращает NewHitTarget
```

<a id="sym-1444036"></a>

## FFloatParameterProxyChange::Apply

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 35 · function

```
void FFloatParameterProxyChange::Apply(UObject * Object)
```

AST · строки 35–39

```
37 Объявляет — UGizmoLocalFloatParameterSource* ParameterSource = CastChecked<UGizmoLocalFloatParameterSource>(Object);
38 Вызывает ParameterSource->SetParameter(To.CurrentValue)
```

<a id="sym-1444037"></a>

## FFloatParameterProxyChange::Revert

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 40 · function

```
void FFloatParameterProxyChange::Revert(UObject * Object)
```

AST · строки 40–44

```
42 Объявляет — UGizmoLocalFloatParameterSource* ParameterSource = CastChecked<UGizmoLocalFloatParameterSource>(Object);
43 Вызывает ParameterSource->SetParameter(From.CurrentValue)
```

<a id="sym-1444038"></a>

## FFloatParameterProxyChange::ToString

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 46 · function

```
FString FFloatParameterProxyChange::ToString() const
```

Возвращает результат TEXT с аргументами "FFloatParameterProxyChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("FFloatParameterProxyChange")
```

<a id="sym-1444039"></a>

## FGizmoFloatParameterChangeSource::FGizmoFloatParameterChangeSource

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 56 · function

```
FGizmoFloatParameterChangeSource::FGizmoFloatParameterChangeSource(UGizmoLocalFloatParameterSource * ProxyIn)
```

Выполняет присваивание Proxy из ProxyIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в Proxy значение ProxyIn
```

<a id="sym-1444040"></a>

## FGizmoFloatParameterChangeSource::~FGizmoFloatParameterChangeSource

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 61 · function

```
FGizmoFloatParameterChangeSource::~FGizmoFloatParameterChangeSource()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1444041"></a>

## FGizmoFloatParameterChangeSource::BeginChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 66 · function

```
void FGizmoFloatParameterChangeSource::BeginChange()
```

AST · строки 66–73

```
68 Если (Proxy.IsValid())
70   Записывает в ActiveChange значение MakeUnique<FFloatParameterProxyChange>()
71   Записывает в ActiveChange->From значение Proxy->LastChange
```

<a id="sym-1444042"></a>

## FGizmoFloatParameterChangeSource::EndChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 74 · function

```
TUniquePtr<FToolCommandChange> FGizmoFloatParameterChangeSource::EndChange()
```

AST · строки 74–82

```
76 Если (Proxy.IsValid())
78   Записывает в ActiveChange->To значение Proxy->LastChange
79   Возвращает MoveTemp(ActiveChange)
81 Возвращает TUniquePtr<FToolCommandChange>()
```

<a id="sym-1444043"></a>

## FGizmoFloatParameterChangeSource::CancelChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 83 · function

```
void FGizmoFloatParameterChangeSource::CancelChange()
```

AST · строки 83–86

```
84 Пустое тело функции.
```

<a id="sym-1444044"></a>

## FGizmoFloatParameterChangeSource::GetChangeTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 87 · function

```
UObject * FGizmoFloatParameterChangeSource::GetChangeTarget()
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Proxy.Get()
```

<a id="sym-1444045"></a>

## FGizmoFloatParameterChangeSource::GetChangeDescription

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 91 · function

```
FText FGizmoFloatParameterChangeSource::GetChangeDescription()
```

Возвращает результат LOCTEXT с аргументами "FFGizmoFloatParameterChangeDescription", "GizmoFloatParameterChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает LOCTEXT("FFGizmoFloatParameterChangeDescription", "GizmoFloatParameterChange")
```

<a id="sym-1444046"></a>

## FIntervalGizmoChangeBroadcaster::FIntervalGizmoChangeBroadcaster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 105 · function

```
FIntervalGizmoChangeBroadcaster::FIntervalGizmoChangeBroadcaster(UIntervalGizmo * IntervalGizmoIn)
```

AST · строки 105–105

```
105 Инициализирует — : IntervalGizmo(IntervalGizmoIn)
105 Пустое тело функции.
```

<a id="sym-1444047"></a>

## FIntervalGizmoChangeBroadcaster::~FIntervalGizmoChangeBroadcaster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 107 · function

```
FIntervalGizmoChangeBroadcaster::~FIntervalGizmoChangeBroadcaster()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1444048"></a>

## FIntervalGizmoChangeBroadcaster::BeginChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 111 · function

```
void FIntervalGizmoChangeBroadcaster::BeginChange()
```

AST · строки 111–117

```
113 Если (IntervalGizmo.IsValid())
115   Вызывает IntervalGizmo->BeginEditSequence()
```

<a id="sym-1444049"></a>

## FIntervalGizmoChangeBroadcaster::EndChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 118 · function

```
TUniquePtr<FToolCommandChange> FIntervalGizmoChangeBroadcaster::EndChange()
```

AST · строки 118–125

```
120 Если (IntervalGizmo.IsValid())
122   Вызывает IntervalGizmo->EndEditSequence()
124 Возвращает TUniquePtr<FToolCommandChange>()
```

<a id="sym-1444050"></a>

## FIntervalGizmoChangeBroadcaster::CancelChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 126 · function

```
void FIntervalGizmoChangeBroadcaster::CancelChange()
```

AST · строки 126–132

```
128 Если (IntervalGizmo.IsValid())
130   Вызывает IntervalGizmo->EndEditSequence()
```

<a id="sym-1444051"></a>

## FIntervalGizmoChangeBroadcaster::GetChangeTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 133 · function

```
UObject * FIntervalGizmoChangeBroadcaster::GetChangeTarget()
```

Возвращает результат IntervalGizmo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает IntervalGizmo.Get()
```

<a id="sym-1444052"></a>

## FIntervalGizmoChangeBroadcaster::GetChangeDescription

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 137 · function

```
FText FIntervalGizmoChangeBroadcaster::GetChangeDescription()
```

Возвращает результат LOCTEXT с аргументами "FIntervalGizmoChangeBroadcaster", "IntervalGizmoEdit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает LOCTEXT("FIntervalGizmoChangeBroadcaster", "IntervalGizmoEdit")
```

<a id="sym-1444053"></a>

## AIntervalGizmoActor::AIntervalGizmoActor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 144 · function

```
AIntervalGizmoActor::AIntervalGizmoActor()
```

AST · строки 144–152

```
147 Объявляет — USphereComponent* SphereComponent = CreateDefaultSubobject<USphereComponent>(TEXT("GizmoCenter"));
148 Записывает в RootComponent значение SphereComponent
149 Вызывает SphereComponent->InitSphereRadius(1.0f)
150 Вызывает SphereComponent->SetVisibility(false)
151 Вызывает SphereComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-1444054"></a>

## AIntervalGizmoActor::ConstructDefaultIntervalGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 154 · function

```
AIntervalGizmoActor * AIntervalGizmoActor::ConstructDefaultIntervalGizmo(UWorld * World,UGizmoViewContext * GizmoViewContext)
```

AST · строки 154–170

```
156 Объявляет — FActorSpawnParameters SpawnInfo;
157 Объявляет — AIntervalGizmoActor* NewActor = World->SpawnActor<AIntervalGizmoActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo);
159 Объявляет — const FLinearColor MintGreen(152 / 255.f, 1.f, 152 / 255.f);
162 Записывает в NewActor->UpIntervalComponent значение AddDefaultLineHandleComponent(World, NewActor, GizmoViewContext, MintGreen, FVector(0, 1, 0), FVector(0, 0, 1))
163 Записывает в NewActor->DownIntervalComponent значение AddDefaultLineHandleComponent(World, NewActor, GizmoViewContext, MintGreen, FVector(0, 1, 0), FVector(0, 0, 1))
164 Записывает в NewActor->ForwardIntervalComponent значение AddDefaultLineHandleComponent(World, NewActor, GizmoViewContext, MintGreen, FVector(1, 0, 0), FVector(0, 1, 0))
165 Записывает в NewActor->BackwardIntervalComponent значение AddDefaultLineHandleComponent(World, NewActor, GizmoViewContext, MintGreen, FVector(1, 0, 0), FVector(0, 1, 0))
166 Записывает в NewActor->RightIntervalComponent значение AddDefaultLineHandleComponent(World, NewActor, GizmoViewContext, MintGreen, FVector(0, 0, 1), FVector(1, 0, 0))
167 Записывает в NewActor->LeftIntervalComponent значение AddDefaultLineHandleComponent(World, NewActor, GizmoViewContext, MintGreen, FVector(0, 0, 1), FVector(1, 0, 0))
169 Возвращает NewActor
```

<a id="sym-1444055"></a>

## UIntervalGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 174 · function

```
UInteractiveGizmo * UIntervalGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 174–197

```
176 Объявляет — UIntervalGizmo* NewGizmo = NewObject<UIntervalGizmo>(SceneState.GizmoManager);
177 Вызывает NewGizmo->SetWorld(SceneState.World)
179 Объявляет — UGizmoViewContext* GizmoViewContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
180 Вызывает check(GizmoViewContext && GizmoViewContext->IsValidLowLevel())
183 Вызывает NewGizmo->SetGizmoActorBuilder(GizmoActorBuilder ? GizmoActorBuilder : MakeShared<FIntervalGizmoActorFactory>(GizmoViewContext))
186 Если (UpdateHoverFunction)
188   Вызывает NewGizmo->SetUpdateHoverFunction(UpdateHoverFunction)
191 Если (UpdateCoordSystemFunction)
193   Вызывает NewGizmo->SetUpdateCoordSystemFunction(UpdateCoordSystemFunction)
196 Возвращает NewGizmo
```

<a id="sym-1444056"></a>

## UIntervalGizmo::SetWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 202 · function

```
void UIntervalGizmo::SetWorld(UWorld * WorldIn)
```

Выполняет присваивание this->World из WorldIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в this->World значение WorldIn
```

<a id="sym-1444057"></a>

## UIntervalGizmo::SetGizmoActorBuilder

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 207 · function

```
void UIntervalGizmo::SetGizmoActorBuilder(TSharedPtr<FIntervalGizmoActorFactory> Builder)
```

Выполняет присваивание GizmoActorBuilder из Builder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–210

```
209 Записывает в GizmoActorBuilder значение Builder
```

<a id="sym-1444058"></a>

## UIntervalGizmo::SetUpdateHoverFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 212 · function

```
void UIntervalGizmo::SetUpdateHoverFunction(TFunction<void (UPrimitiveComponent *,bool)> HoverFunction)
```

Выполняет присваивание UpdateHoverFunction из HoverFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в UpdateHoverFunction значение HoverFunction
```

<a id="sym-1444059"></a>

## UIntervalGizmo::SetUpdateCoordSystemFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 217 · function

```
void UIntervalGizmo::SetUpdateCoordSystemFunction(TFunction<void (UPrimitiveComponent *,EToolContextCoordinateSystem)> CoordSysFunction)
```

Выполняет присваивание UpdateCoordSystemFunction из CoordSysFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в UpdateCoordSystemFunction значение CoordSysFunction
```

<a id="sym-1444060"></a>

## UIntervalGizmo::SetWorldAlignmentFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 222 · function

```
void UIntervalGizmo::SetWorldAlignmentFunctions(TUniqueFunction<bool ()> && ShouldAlignDestinationIn,TUniqueFunction<bool (const FRay &,FVector &)> && DestinationAlignmentRayCasterIn)
```

AST · строки 222–240

```
225 Записывает в ShouldAlignDestination значение MoveTemp(ShouldAlignDestinationIn)
226 Записывает в DestinationAlignmentRayCaster значение MoveTemp(DestinationAlignmentRayCasterIn)
228 Перебор — for (UInteractiveGizmo* SubGizmo : this->ActiveGizmos)
230   Если (UAxisPositionGizmo* CastGizmo = Cast<UAxisPositionGizmo>(SubGizmo))
232     Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
233     Записывает в CastGizmo->CustomDestinationFunc значение [this](const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
237     Записывает в CastGizmo->bCustomDestinationAlignsAxisOrigin значение false
```

<a id="sym-1444061"></a>

## UIntervalGizmo::SetWorldAlignmentFunctions::__anon0bb0864d0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 232 · function

```
UIntervalGizmo::SetWorldAlignmentFunctions::__anon0bb0864d0102()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — [this]
232 Возвращает ShouldAlignDestination()
```

<a id="sym-1444062"></a>

## UIntervalGizmo::SetWorldAlignmentFunctions::__anon0bb0864d0202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 234 · function

```
UIntervalGizmo::SetWorldAlignmentFunctions::__anon0bb0864d0202(const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 234–236

```
234 Захват лямбды — [this]
235 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444063"></a>

## UIntervalGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 242 · function

```
void UIntervalGizmo::Setup()
```

AST · строки 242–263

```
244 Вызывает UInteractiveGizmo::Setup()
246 Записывает в UpdateHoverFunction значение [](UPrimitiveComponent* Component, bool bHovering) { if (Cast<UGizmoBaseComponent>(Component) != nullptr) { Cast<UGizmoBaseComponent>(Component)->UpdateHoverState(bHovering); } }
254 Записывает в UpdateCoordSystemFunction значение [](UPrimitiveComponent* Component, EToolContextCoordinateSystem CoordSystem) { if (Cast<UGizmoBaseComponent>(Component) != nullptr) { Cast<UGizmoBaseComponent>(Component)->UpdateWorldLocalState(CoordSystem == EToolContextCoordinateSystem::World); } }
262 Записывает в GizmoActor значение GizmoActorBuilder->CreateNewGizmoActor(World)
```

<a id="sym-1444064"></a>

## UIntervalGizmo::Setup::__anon0bb0864d0302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 247 · function

```
UIntervalGizmo::Setup::__anon0bb0864d0302(UPrimitiveComponent* Component, bool bHovering)
```

Лямбда AST · строки 247–252

```
246 Захват лямбды — []
248 Если (Cast<UGizmoBaseComponent>(Component) != nullptr)
250   Вызывает Cast<UGizmoBaseComponent>(Component)->UpdateHoverState(bHovering)
```

<a id="sym-1444065"></a>

## UIntervalGizmo::Setup::__anon0bb0864d0402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 255 · function

```
UIntervalGizmo::Setup::__anon0bb0864d0402(UPrimitiveComponent* Component, EToolContextCoordinateSystem CoordSystem)
```

Лямбда AST · строки 255–260

```
254 Захват лямбды — []
256 Если (Cast<UGizmoBaseComponent>(Component) != nullptr)
258   Вызывает Cast<UGizmoBaseComponent>(Component)->UpdateWorldLocalState(CoordSystem == EToolContextCoordinateSystem::World)
```

<a id="sym-1444066"></a>

## UIntervalGizmo::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 265 · function

```
void UIntervalGizmo::Shutdown()
```

AST · строки 265–277

```
267 Вызывает ClearActiveTarget()
269 Если (GizmoActor)
271   Вызывает GizmoActor->Destroy()
272   Записывает в GizmoActor значение nullptr
275 Вызывает ClearSources()
```

<a id="sym-1444067"></a>

## UIntervalGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 279 · function

```
void UIntervalGizmo::Tick(float DeltaTime)
```

AST · строки 279–314

```
281 Объявляет — EToolContextCoordinateSystem CoordSystem = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem();
282 Если (!ensureMsgf(CoordSystem == EToolContextCoordinateSystem::World || CoordSystem == EToolContextCoordinateSystem::Local, TEXT("UIntervalGizmo only supports World and Local coordinate systems, falling back to Local")))
285   Записывает в CoordSystem значение EToolContextCoordinateSystem::Local
287 Объявляет — bool bUseLocalAxes = (CoordSystem == EToolContextCoordinateSystem::Local);
291 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
293 Объявляет — FTransform TargetTransform = TransformProxy->GetTransform();
294 Объявляет — FVector SaveScale = TargetTransform.GetScale3D();
295 Вызывает TargetTransform.SetScale3D(FVector(1, 1, 1))
296 Вызывает GizmoComponent->SetWorldTransform(TargetTransform)
299 Вызывает EnumerateValidIntervals([this](UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign) { if (Component) { Component->Length = Source->GetParameter(); } })
307 Если (UpdateCoordSystemFunction)
309   Перебор — for (UPrimitiveComponent* Component : ActiveComponents)
311     Вызывает UpdateCoordSystemFunction(Component, CoordSystem)
```

<a id="sym-1444068"></a>

## UIntervalGizmo::Tick::__anon0bb0864d0502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 300 · function

```
UIntervalGizmo::Tick::__anon0bb0864d0502(UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign)
```

Лямбда AST · строки 300–305

```
299 Захват лямбды — [this]
301 Если (Component)
303   Записывает в Component->Length значение Source->GetParameter()
```

<a id="sym-1444069"></a>

## UIntervalGizmo::SetActiveTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 315 · function

```
void UIntervalGizmo::SetActiveTarget(UTransformProxy * TransformTargetIn,UGizmoLocalFloatParameterSource * UpInterval,UGizmoLocalFloatParameterSource * DownInterval,UGizmoLocalFloatParameterSource * ForwardInterval,IToolContextTransactionProvider * TransactionProvider)
```

AST · строки 315–322

```
317 Объявляет — FParameterSources Sources;
318 Записывает в Sources.UpInterval значение UpInterval
319 Записывает в Sources.DownInterval значение DownInterval
320 Записывает в Sources.ForwardInterval значение ForwardInterval
321 Вызывает SetActiveTarget(TransformTargetIn, Sources, TransactionProvider)
```

<a id="sym-1444070"></a>

## UIntervalGizmo::SetActiveTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 324 · function

```
void UIntervalGizmo::SetActiveTarget(UTransformProxy * TransformTargetIn,const FParameterSources & ParameterSources,IToolContextTransactionProvider * TransactionProvider)
```

AST · строки 324–441

```
326 Если (TransformProxy != nullptr)
328   Вызывает ClearActiveTarget()
329   Вызывает ClearSources()
334 Если (TransactionProvider == nullptr)
336   Записывает в TransactionProvider значение GetGizmoManager()
339 Записывает в TransformProxy значение TransformTargetIn
342 Записывает в UpIntervalSource значение ParameterSources.UpInterval
343 Записывает в DownIntervalSource значение ParameterSources.DownInterval
344 Записывает в ForwardIntervalSource значение ParameterSources.ForwardInterval
345 Записывает в BackwardIntervalSource значение ParameterSources.BackwardInterval
346 Записывает в RightIntervalSource значение ParameterSources.RightInterval
347 Записывает в LeftIntervalSource значение ParameterSources.LeftInterval
349 Если (ParameterSources.InitParameterRanges == EDefaultParameterRanges::HalfRange)
351   Вызывает EnumerateAllIntervals([](UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign) { IntervalRange = DirectionAxisSign < 0 ? UE::Geometry::FInterval1f(-FLT_MAX, 0.f) : UE::Geometry::FInterval1f(0.f, FLT_MAX); } )
357 Иначе
357   Если (ParameterSources.InitParameterRanges == EDefaultParameterRanges::FullRange)
359     Вызывает EnumerateAllIntervals([](UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign) { IntervalRange = UE::Geometry::FInterval1f(-FLT_MAX, FLT_MAX); } )
365   Иначе
367     Вызывает EnumerateAllIntervals([](UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign) { IntervalRange = UE::Geometry::FInterval1f(-FLT_MAX, FLT_MAX); if (OppositeSource) // if opposite interval exists, cut range in half { if (DirectionAxisSign < 0) { IntervalRange.Max = 0; } else { IntervalRange.Min = 0; } } } )
386 Вызывает EnumerateValidIntervals([this](UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign) { Source->OnParameterChanged.AddWeakLambda(this, [this, Direction, DirectionAxisSign](IGizmoFloatParameterSource*, FGizmoFloatParameterChange Change) { OnIntervalChanged.Broadcast(this, Direction, DirectionAxisSign * Change.CurrentValue); }); })
393 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
396 Объявляет — FTransform TargetTransform = TransformTargetIn->GetTransform();
397 Объявляет — FVector SaveScale = TargetTransform.GetScale3D();
398 Вызывает TargetTransform.SetScale3D(FVector(1, 1, 1))
399 Вызывает GizmoComponent->SetWorldTransform(TargetTransform)
404 Вызывает GizmoComponent->TransformUpdated.AddLambda( [this, SaveScale](USceneComponent* Component, EUpdateTransformFlags /*UpdateTransformFlags*/, ETeleportType /*Teleport*/) { //this->GetGizmoManager()->DisplayMessage(TEXT("TRANSFORM UPDATED"), EToolMessageLevel::Internal); FTransform NewXForm = Component->GetComponentToWorld(); NewXForm.SetScale3D(SaveScale); this->TransformProxy->SetTransform(NewXForm); })
415 Записывает в StateTarget значение UGizmoTransformChangeStateTarget::Construct(GizmoComponent, LOCTEXT("UIntervalGizmoTransaction", "Interval"), TransactionProvider, this)
417 Вызывает StateTarget->DependentChangeSources.Add(MakeUnique<FTransformProxyChangeSource>(TransformProxy))
418 Вызывает EnumerateValidIntervals([this](UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign) { StateTarget->DependentChangeSources.Add(MakeUnique<FGizmoFloatParameterChangeSource>(Source)); })
424 Вызывает StateTarget->DependentChangeSources.Add(MakeUnique<FIntervalGizmoChangeBroadcaster>(this))
427 Записывает в AxisXSource значение UGizmoComponentAxisSource::Construct(GizmoComponent, 0, true, this)
428 Записывает в AxisYSource значение UGizmoComponentAxisSource::Construct(GizmoComponent, 1, true, this)
429 Записывает в AxisZSource значение UGizmoComponentAxisSource::Construct(GizmoComponent, 2, true, this)
431 Вызывает EnumerateAllIntervals([](UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign) { Component->SetVisibility(false); })
435 Вызывает EnumerateValidIntervals([this, GizmoComponent](UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign) { AddIntervalHandleGizmo(GizmoComponent, Component, Axis, Source, IntervalRange.Min, IntervalRange.Max, StateTarget); ActiveComponents.Add(Component); Component->SetVisibility(true); })
```

<a id="sym-1444071"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0602

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 352 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0602(UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — []
353 Записывает в IntervalRange значение DirectionAxisSign < 0 ? UE::Geometry::FInterval1f(-FLT_MAX, 0.f) : UE::Geometry::FInterval1f(0.f, FLT_MAX)
```

<a id="sym-1444072"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0702

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 360 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0702(UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Записывает в IntervalRange значение UE::Geometry::FInterval1f(-FLT_MAX, FLT_MAX)
```

<a id="sym-1444073"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0802

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 368 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0802(UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign)
```

Лямбда AST · строки 368–381

```
367 Захват лямбды — []
369 Записывает в IntervalRange значение UE::Geometry::FInterval1f(-FLT_MAX, FLT_MAX)
370 Если (OppositeSource)
372   Если (DirectionAxisSign < 0)
374     Записывает в IntervalRange.Max значение 0
376   Иначе
378     Записывает в IntervalRange.Min значение 0
```

<a id="sym-1444074"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0902

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 387 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0902(UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign)
```

Лямбда AST · строки 387–391

```
386 Захват лямбды — [this]
388 Вызывает Source->OnParameterChanged.AddWeakLambda(this, [this, Direction, DirectionAxisSign](IGizmoFloatParameterSource*, FGizmoFloatParameterChange Change) { OnIntervalChanged.Broadcast(this, Direction, DirectionAxisSign * Change.CurrentValue); })
```

<a id="sym-1444075"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0902::__anon0bb0864d0a02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 388 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0902::__anon0bb0864d0a02(IGizmoFloatParameterSource*, FGizmoFloatParameterChange Change)
```

Лямбда AST · строки 388–390

```
388 Захват лямбды — [this, Direction, DirectionAxisSign]
389 Вызывает OnIntervalChanged.Broadcast(this, Direction, DirectionAxisSign * Change.CurrentValue)
```

<a id="sym-1444076"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0b02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 405 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0b02(USceneComponent* Component, EUpdateTransformFlags , ETeleportType )
```

Лямбда AST · строки 405–410

```
405 Захват лямбды — [this, SaveScale]
407 Объявляет — FTransform NewXForm = Component->GetComponentToWorld();
408 Вызывает NewXForm.SetScale3D(SaveScale)
409 Вызывает this->TransformProxy->SetTransform(NewXForm)
```

<a id="sym-1444077"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0c02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 419 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0c02(UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [this]
420 Вызывает StateTarget->DependentChangeSources.Add(MakeUnique<FGizmoFloatParameterChangeSource>(Source))
```

<a id="sym-1444078"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0d02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 432 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0d02(UGizmoLocalFloatParameterSource* Source, UGizmoLocalFloatParameterSource* OppositeSource, UGizmoLineHandleComponent* Component, UE::Geometry::FInterval1f& IntervalRange, float DirectionAxisSign)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — []
433 Вызывает Component->SetVisibility(false)
```

<a id="sym-1444079"></a>

## UIntervalGizmo::SetActiveTarget::__anon0bb0864d0e02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 436 · function

```
UIntervalGizmo::SetActiveTarget::__anon0bb0864d0e02(UGizmoLocalFloatParameterSource* Source, UGizmoLineHandleComponent* Component, UGizmoComponentAxisSource* Axis, UE::Geometry::FInterval1f& IntervalRange, FVector3d Direction, float DirectionAxisSign)
```

Лямбда AST · строки 436–440

```
435 Захват лямбды — [this, GizmoComponent]
437 Вызывает AddIntervalHandleGizmo(GizmoComponent, Component, Axis, Source, IntervalRange.Min, IntervalRange.Max, StateTarget)
438 Вызывает ActiveComponents.Add(Component)
439 Вызывает Component->SetVisibility(true)
```

<a id="sym-1444080"></a>

## UIntervalGizmo::SetVisibility

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 443 · function

```
void UIntervalGizmo::SetVisibility(bool bVisible)
```

AST · строки 443–449

```
445 Вызывает GizmoActor->SetActorHiddenInGame(bVisible == false)
446 Ветка препроцессора — #if WITH_EDITOR
447   Вызывает GizmoActor->SetIsTemporarilyHiddenInEditor(bVisible == false)
```

<a id="sym-1444081"></a>

## UIntervalGizmo::ClearSources

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 451 · function

```
void UIntervalGizmo::ClearSources()
```

AST · строки 451–459

```
453 Записывает в UpIntervalSource значение nullptr
454 Записывает в DownIntervalSource значение nullptr
455 Записывает в ForwardIntervalSource значение nullptr
456 Записывает в BackwardIntervalSource значение nullptr
457 Записывает в RightIntervalSource значение nullptr
458 Записывает в LeftIntervalSource значение nullptr
```

<a id="sym-1444082"></a>

## UIntervalGizmo::ClearActiveTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 461 · function

```
void UIntervalGizmo::ClearActiveTarget()
```

AST · строки 461–473

```
463 Перебор — for (UInteractiveGizmo* Gizmo : ActiveGizmos)
465   Вызывает GetGizmoManager()->DestroyGizmo(Gizmo)
467 Вызывает ActiveGizmos.Empty()
468 Вызывает ActiveComponents.Empty()
470 Вызывает ClearSources()
472 Записывает в TransformProxy значение nullptr
```

<a id="sym-1444083"></a>

## UIntervalGizmo::GetGizmoTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 475 · function

```
FTransform UIntervalGizmo::GetGizmoTransform() const
```

Возвращает результат TransformProxy->GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает TransformProxy->GetTransform()
```

<a id="sym-1444084"></a>

## UIntervalGizmo::AddIntervalHandleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 480 · function

```
UInteractiveGizmo * UIntervalGizmo::AddIntervalHandleGizmo(USceneComponent * RootComponent,UPrimitiveComponent * HandleComponent,IGizmoAxisSource * AxisSource,IGizmoFloatParameterSource * FloatParameterSource,float MinParameter,float MaxParameter,IGizmoStateTarget * StateTargetIn)
```

AST · строки 480–520

```
490 Объявляет — UAxisPositionGizmo* IntervalGizmo = Cast<UAxisPositionGizmo>(GetGizmoManager()->CreateGizmo( UInteractiveGizmoManager::DefaultAxisPositionBuilderIdentifier));
492 Вызывает check(IntervalGizmo)
495 Записывает в IntervalGizmo->AxisSource значение Cast<UObject>(AxisSource)
499 Записывает в IntervalGizmo->ParameterSource значение UGizmoAxisIntervalParameterSource::Construct(FloatParameterSource, MinParameter, MaxParameter, this)
502 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(HandleComponent, this);
503 Если (this->UpdateHoverFunction)
505   Записывает в HitTarget->UpdateHoverFunction значение [HandleComponent, this](bool bHovering) { this->UpdateHoverFunction(HandleComponent, bHovering); }
507 Записывает в IntervalGizmo->HitTarget значение HitTarget
509 Записывает в IntervalGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
511 Записывает в IntervalGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
512 Записывает в IntervalGizmo->CustomDestinationFunc значение [this](const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
517 Вызывает ActiveGizmos.Add(IntervalGizmo)
519 Возвращает IntervalGizmo
```

<a id="sym-1444085"></a>

## UIntervalGizmo::AddIntervalHandleGizmo::__anon0bb0864d0f02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 505 · function

```
UIntervalGizmo::AddIntervalHandleGizmo::__anon0bb0864d0f02(bool bHovering)
```

Лямбда AST · строки 505–505

```
505 Захват лямбды — [HandleComponent, this]
505 Вызывает this->UpdateHoverFunction(HandleComponent, bHovering)
```

<a id="sym-1444086"></a>

## UIntervalGizmo::AddIntervalHandleGizmo::__anon0bb0864d1002

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 511 · function

```
UIntervalGizmo::AddIntervalHandleGizmo::__anon0bb0864d1002()
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [this]
511 Возвращает ShouldAlignDestination()
```

<a id="sym-1444087"></a>

## UIntervalGizmo::AddIntervalHandleGizmo::__anon0bb0864d1102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 513 · function

```
UIntervalGizmo::AddIntervalHandleGizmo::__anon0bb0864d1102(const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 513–515

```
513 Захват лямбды — [this]
514 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444088"></a>

## UIntervalGizmo::EnumerateValidIntervals

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 523 · function

```
void UIntervalGizmo::EnumerateValidIntervals(TFunctionRef<void (UGizmoLocalFloatParameterSource * Source,UGizmoLineHandleComponent * Component,UGizmoComponentAxisSource * Axis,UE::Geometry::FInterval1f & IntervalRange,FVector3d Direction,float DirectionAxisSign)> IterFn)
```

AST · строки 523–554

```
527 Объявляет — constexpr float IntervalMax = FLT_MAX;
528 Если (RightIntervalSource)
530   Вызывает IterFn(RightIntervalSource, GizmoActor ? GizmoActor->RightIntervalComponent : nullptr, AxisXSource, RightIntervalRange, FVector3d(1, 0, 0), 1.f)
532 Если (LeftIntervalSource)
534   Вызывает IterFn(LeftIntervalSource, GizmoActor ? GizmoActor->LeftIntervalComponent : nullptr, AxisXSource, LeftIntervalRange, FVector3d(-1, 0, 0), -1.f)
537 Если (ForwardIntervalSource)
539   Вызывает IterFn(ForwardIntervalSource, GizmoActor ? GizmoActor->ForwardIntervalComponent : nullptr, AxisYSource, ForwardIntervalRange, FVector3d(0, 1, 0), 1.f)
541 Если (BackwardIntervalSource)
543   Вызывает IterFn(BackwardIntervalSource, GizmoActor ? GizmoActor->BackwardIntervalComponent : nullptr, AxisYSource, BackwardIntervalRange, FVector3d(0, -1, 0), -1.f)
546 Если (UpIntervalSource)
548   Вызывает IterFn(UpIntervalSource, GizmoActor ? GizmoActor->UpIntervalComponent : nullptr, AxisZSource, UpIntervalRange, FVector3d(0, 0, 1), 1.f)
550 Если (DownIntervalSource)
552   Вызывает IterFn(DownIntervalSource, GizmoActor ? GizmoActor->DownIntervalComponent : nullptr, AxisZSource, DownIntervalRange, FVector3d(0, 0, -1), -1.f)
```

<a id="sym-1444089"></a>

## UIntervalGizmo::EnumerateAllIntervals

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 557 · function

```
void UIntervalGizmo::EnumerateAllIntervals(TFunctionRef<void (UGizmoLocalFloatParameterSource * Source,UGizmoLocalFloatParameterSource * OppositeSource,UGizmoLineHandleComponent * Component,UE::Geometry::FInterval1f & IntervalRange,float DirectionAxisSign)> IterFn)
```

AST · строки 557–568

```
559 Если (GizmoActor)
561   Вызывает IterFn(RightIntervalSource, LeftIntervalSource, GizmoActor->RightIntervalComponent, RightIntervalRange, 1.f)
562   Вызывает IterFn(LeftIntervalSource, RightIntervalSource, GizmoActor->LeftIntervalComponent, LeftIntervalRange, -1.f)
563   Вызывает IterFn(ForwardIntervalSource, BackwardIntervalSource, GizmoActor->ForwardIntervalComponent, ForwardIntervalRange, 1.f)
564   Вызывает IterFn(BackwardIntervalSource, ForwardIntervalSource, GizmoActor->BackwardIntervalComponent, BackwardIntervalRange, -1.f)
565   Вызывает IterFn(UpIntervalSource, DownIntervalSource, GizmoActor->UpIntervalComponent, UpIntervalRange, 1.f)
566   Вызывает IterFn(DownIntervalSource, UpIntervalSource, GizmoActor->DownIntervalComponent, DownIntervalRange, -1.f)
```

<a id="sym-1444090"></a>

## UGizmoAxisIntervalParameterSource::GetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 570 · function

```
float UGizmoAxisIntervalParameterSource::GetParameter() const
```

Возвращает результат FloatParameterSource->GetParameter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает FloatParameterSource->GetParameter()
```

<a id="sym-1444091"></a>

## UGizmoAxisIntervalParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 575 · function

```
void UGizmoAxisIntervalParameterSource::SetParameter(float NewValue)
```

AST · строки 575–582

```
578 Записывает в NewValue значение FMath::Clamp(NewValue, MinParameter, MaxParameter)
580 Вызывает FloatParameterSource->SetParameter(NewValue)
```

<a id="sym-1444092"></a>

## UGizmoAxisIntervalParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 584 · function

```
void UGizmoAxisIntervalParameterSource::BeginModify()
```

Передаёт управление FloatParameterSource->BeginModify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает FloatParameterSource->BeginModify()
```

<a id="sym-1444093"></a>

## UGizmoAxisIntervalParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 589 · function

```
void UGizmoAxisIntervalParameterSource::EndModify()
```

Передаёт управление FloatParameterSource->EndModify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает FloatParameterSource->EndModify()
```

<a id="sym-1444094"></a>

## UGizmoAxisIntervalParameterSource::Construct

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/IntervalGizmo.cpp, строка 594 · function

```
UGizmoAxisIntervalParameterSource * UGizmoAxisIntervalParameterSource::Construct(IGizmoFloatParameterSource * FloatSourceIn,float ParameterMin,float ParameterMax,UObject * Outer)
```

AST · строки 594–614

```
600 Объявляет — UGizmoAxisIntervalParameterSource* NewSource = NewObject<UGizmoAxisIntervalParameterSource>(Outer);
602 Записывает в NewSource->FloatParameterSource значение Cast<UObject>(FloatSourceIn)
605 Объявляет — float DefaultValue = NewSource->FloatParameterSource->GetParameter();
606 Записывает в DefaultValue значение FMath::Clamp(DefaultValue, ParameterMin, ParameterMax)
607 Вызывает NewSource->FloatParameterSource->SetParameter(DefaultValue)
610 Записывает в NewSource->MinParameter значение ParameterMin
611 Записывает в NewSource->MaxParameter значение ParameterMax
613 Возвращает NewSource
```

<a id="sym-1444095"></a>

## UGizmoAxisTranslationParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 9 · function

```
void UGizmoAxisTranslationParameterSource::SetParameter(float NewValue)
```

AST · строки 9–41

```
11 Записывает в Parameter значение NewValue
12 Записывает в LastChange.CurrentValue значение NewValue
14 Объявляет — double UseDelta = LastChange.GetChangeDelta();
17 Объявляет — double SnappedDelta = 0;
18 Если (AxisDeltaConstraintFunction(UseDelta, SnappedDelta))
20   Записывает в UseDelta значение SnappedDelta
24 Объявляет — FVector Translation = UseDelta * CurTranslationAxis;
27 Объявляет — FTransform NewTransform = InitialTransform;
28 Вызывает NewTransform.AddToTranslation(Translation)
31 Объявляет — FVector SnappedPos;
32 Если (PositionConstraintFunction(NewTransform.GetTranslation(), SnappedPos))
34   Объявляет — FVector SnappedLinePos = GizmoMath::ProjectPointOntoLine(SnappedPos, CurTranslationOrigin, CurTranslationAxis);
35   Вызывает NewTransform.SetTranslation(SnappedLinePos)
38 Вызывает TransformSource->SetTransform(NewTransform)
40 Вызывает OnParameterChanged.Broadcast(this, LastChange)
```

<a id="sym-1444096"></a>

## UGizmoAxisTranslationParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 43 · function

```
void UGizmoAxisTranslationParameterSource::BeginModify()
```

AST · строки 43–52

```
45 Вызывает check(AxisSource)
47 Записывает в LastChange значение FGizmoFloatParameterChange(Parameter)
49 Записывает в InitialTransform значение TransformSource->GetTransform()
50 Записывает в CurTranslationAxis значение AxisSource->GetDirection()
51 Записывает в CurTranslationOrigin значение AxisSource->GetOrigin()
```

<a id="sym-1444097"></a>

## UGizmoAxisTranslationParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 54 · function

```
void UGizmoAxisTranslationParameterSource::EndModify()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1444098"></a>

## UGizmoPlaneTranslationParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 64 · function

```
void UGizmoPlaneTranslationParameterSource::SetParameter(const FVector2D & NewValue)
```

AST · строки 64–105

```
66 Записывает в Parameter значение NewValue
67 Записывает в LastChange.CurrentValue значение NewValue
70 Объявляет — FVector2D Delta = LastChange.GetChangeDelta();
71 Объявляет — double UseDeltaX = Delta.X;
72 Объявляет — double UseDeltaY = Delta.Y;
75 Объявляет — double SnappedDeltaX = 0, SnappedDeltaY = 0;
76 Если (AxisXDeltaConstraintFunction(UseDeltaX, SnappedDeltaX))
78   Записывает в UseDeltaX значение SnappedDeltaX
80 Если (AxisYDeltaConstraintFunction(UseDeltaY, SnappedDeltaY))
82   Записывает в UseDeltaY значение SnappedDeltaY
85 Объявляет — FVector Translation = UseDeltaX*CurTranslationAxisX + UseDeltaY*CurTranslationAxisY;
88 Объявляет — FTransform NewTransform = InitialTransform;
89 Вызывает NewTransform.AddToTranslation(Translation)
92 Объявляет — FVector SnappedPos;
93 Если (PositionConstraintFunction(NewTransform.GetTranslation(), SnappedPos))
95   Если (bProjectConstrainedPosition)
97     Записывает в SnappedPos значение GizmoMath::ProjectPointOntoPlane(SnappedPos, CurTranslationOrigin, CurTranslationNormal)
99   Вызывает NewTransform.SetTranslation(SnappedPos)
102 Вызывает TransformSource->SetTransform(NewTransform)
104 Вызывает OnParameterChanged.Broadcast(this, LastChange)
```

<a id="sym-1444099"></a>

## UGizmoPlaneTranslationParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 107 · function

```
void UGizmoPlaneTranslationParameterSource::BeginModify()
```

AST · строки 107–117

```
109 Вызывает check(AxisSource)
111 Записывает в LastChange значение FGizmoVec2ParameterChange(Parameter)
114 Записывает в InitialTransform значение TransformSource->GetTransform()
115 Записывает в CurTranslationOrigin значение AxisSource->GetOrigin()
116 Вызывает AxisSource->GetAxisFrame(CurTranslationNormal, CurTranslationAxisX, CurTranslationAxisY)
```

<a id="sym-1444100"></a>

## UGizmoPlaneTranslationParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 119 · function

```
void UGizmoPlaneTranslationParameterSource::EndModify()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-1444101"></a>

## UGizmoAxisRotationParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 125 · function

```
void UGizmoAxisRotationParameterSource::SetParameter(float NewValue)
```

AST · строки 125–157

```
127 Записывает в Angle значение NewValue
128 Записывает в LastChange.CurrentValue значение NewValue
130 Объявляет — double AngleDelta = LastChange.GetChangeDelta();
131 Объявляет — double SnappedDelta;
132 Если (AngleDeltaConstraintFunction(AngleDelta, SnappedDelta))
134   Записывает в AngleDelta значение SnappedDelta
138 Объявляет — FQuat DeltaRotation(CurRotationAxis, AngleDelta);
139 Записывает в DeltaRotation значение RotationConstraintFunction(DeltaRotation)
143 Объявляет — FVector DeltaPosition = InitialTransform.GetLocation() - CurRotationOrigin;
144 Записывает в DeltaPosition значение DeltaRotation * DeltaPosition
145 Объявляет — FVector NewLocation = CurRotationOrigin + DeltaPosition;
148 Объявляет — FQuat NewRotation = DeltaRotation * InitialTransform.GetRotation();
151 Объявляет — FTransform NewTransform = InitialTransform;
152 Вызывает NewTransform.SetLocation(NewLocation)
153 Вызывает NewTransform.SetRotation(NewRotation)
154 Вызывает TransformSource->SetTransform(NewTransform)
156 Вызывает OnParameterChanged.Broadcast(this, LastChange)
```

<a id="sym-1444102"></a>

## UGizmoAxisRotationParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 160 · function

```
void UGizmoAxisRotationParameterSource::BeginModify()
```

AST · строки 160–170

```
162 Вызывает check(AxisSource != nullptr)
164 Записывает в LastChange значение FGizmoFloatParameterChange(Angle)
167 Записывает в InitialTransform значение TransformSource->GetTransform()
168 Записывает в CurRotationAxis значение AxisSource->GetDirection()
169 Записывает в CurRotationOrigin значение AxisSource->GetOrigin()
```

<a id="sym-1444103"></a>

## UGizmoAxisRotationParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 172 · function

```
void UGizmoAxisRotationParameterSource::EndModify()
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-1444104"></a>

## UGizmoUniformScaleParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 179 · function

```
void UGizmoUniformScaleParameterSource::SetParameter(const FVector2D & NewValue)
```

AST · строки 179–228

```
181 Записывает в Parameter значение NewValue
182 Записывает в LastChange.CurrentValue значение NewValue
186 Объявляет — double SignedDelta = LastChange.GetChangeDelta().X + LastChange.GetChangeDelta().Y;
187 Обновляет SignedDelta операцией *= с ScaleMultiplier
189 Объявляет — FTransform NewTransform = InitialTransform;
190 Объявляет — const FVector StartScale = InitialTransform.GetScale3D();
192 Объявляет — double SnappedDelta;
193 Объявляет — bool bIsSnapped = false;
196 Если (ScaleAxisDeltaConstraintFunction(SignedDelta, SnappedDelta))
198   Записывает в SignedDelta значение SnappedDelta
199   Записывает в bIsSnapped значение true
202 Объявляет — FVector NewScale;
204 Если (StartScale.IsUniform() && bIsSnapped)
206   Записывает в NewScale значение FVector(SignedDelta) + StartScale
213 Иначе
215   Записывает в NewScale значение SignedDelta * StartScale + StartScale
221 Записывает в SignedDelta значение ScaleConstraintFunction(SignedDelta)
223 Вызывает NewTransform.SetScale3D(NewScale)
225 Вызывает TransformSource->SetTransform(NewTransform)
227 Вызывает OnParameterChanged.Broadcast(this, LastChange)
```

<a id="sym-1444105"></a>

## UGizmoUniformScaleParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 230 · function

```
void UGizmoUniformScaleParameterSource::BeginModify()
```

AST · строки 230–241

```
232 Вызывает check(AxisSource)
234 Записывает в LastChange значение FGizmoVec2ParameterChange(Parameter)
237 Записывает в InitialTransform значение TransformSource->GetTransform()
238 Записывает в CurScaleOrigin значение AxisSource->GetOrigin()
240 Вызывает AxisSource->GetAxisFrame(CurScaleNormal, CurScaleAxisX, CurScaleAxisY)
```

<a id="sym-1444106"></a>

## UGizmoUniformScaleParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 243 · function

```
void UGizmoUniformScaleParameterSource::EndModify()
```

AST · строки 243–245

```
244 Пустое тело функции.
```

<a id="sym-1444107"></a>

## UGizmoAxisScaleParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 251 · function

```
void UGizmoAxisScaleParameterSource::SetParameter(float NewValue)
```

AST · строки 251–293

```
253 Записывает в Parameter значение NewValue
254 Записывает в LastChange.CurrentValue значение NewValue
256 Объявляет — double ScaleDelta = LastChange.GetChangeDelta();
257 Обновляет ScaleDelta операцией *= с ScaleMultiplier
259 Объявляет — FTransform NewTransform = InitialTransform;
260 Объявляет — const FVector StartScale = InitialTransform.GetScale3D();
262 Объявляет — FVector NewScale;
263 Объявляет — double SnappedDelta;
266 Если (ScaleAxisDeltaConstraintFunction(ScaleDelta, SnappedDelta))
268   Записывает в ScaleDelta значение SnappedDelta
270   Записывает в NewScale значение StartScale + ScaleDelta * CurScaleAxis
272 Иначе
275   Записывает в NewScale значение StartScale * (FVector3d{1} + (ScaleDelta * CurScaleAxis))
281 Записывает в ScaleDelta значение ScaleConstraintFunction(ScaleDelta)
283 Если (bClampToZero)
285   Записывает в NewScale значение FVector::Max(FVector::ZeroVector, NewScale)
288 Вызывает NewTransform.SetScale3D(NewScale)
290 Вызывает TransformSource->SetTransform(NewTransform)
292 Вызывает OnParameterChanged.Broadcast(this, LastChange)
```

<a id="sym-1444108"></a>

## UGizmoAxisScaleParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 295 · function

```
void UGizmoAxisScaleParameterSource::BeginModify()
```

AST · строки 295–305

```
297 Вызывает check(AxisSource)
299 Записывает в LastChange значение FGizmoFloatParameterChange(Parameter)
301 Записывает в InitialTransform значение TransformSource->GetTransform()
303 Записывает в CurScaleAxis значение AxisSource->GetDirection()
304 Записывает в CurScaleOrigin значение AxisSource->GetOrigin()
```

<a id="sym-1444109"></a>

## UGizmoAxisScaleParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 307 · function

```
void UGizmoAxisScaleParameterSource::EndModify()
```

AST · строки 307–309

```
308 Пустое тело функции.
```

<a id="sym-1444110"></a>

## UGizmoPlaneScaleParameterSource::SetParameter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 315 · function

```
void UGizmoPlaneScaleParameterSource::SetParameter(const FVector2D & NewValue)
```

AST · строки 315–395

```
317 Записывает в Parameter значение NewValue
318 Записывает в LastChange.CurrentValue значение NewValue
321 Объявляет — FVector2D ScaleDelta = LastChange.GetChangeDelta() * ScaleMultiplier;
323 Если (bUseEqualScaling)
325   Записывает в ScaleDelta значение FVector2D(ScaleDelta.X + ScaleDelta.Y)
328 Объявляет — FTransform NewTransform = InitialTransform;
329 Объявляет — const FVector StartScale = InitialTransform.GetScale3D();
331 Объявляет — double UseScaleDeltaX = ScaleDelta.X;
332 Объявляет — double UseScaleDeltaY = ScaleDelta.Y;
334 Объявляет — FVector NewScale;
336 Если (bUseEqualScaling)
338   Объявляет — double SnappedDeltaX = 0.0, SnappedDeltaY = 0.0;
339   Объявляет — bool bIsSnapped = true;
342   Если (ScaleAxisXDeltaConstraintFunction(UseScaleDeltaX, SnappedDeltaX))
344     Записывает в UseScaleDeltaX значение SnappedDeltaX
346   Иначе
348     Записывает в bIsSnapped значение false
350   Если (ScaleAxisYDeltaConstraintFunction(UseScaleDeltaY, SnappedDeltaY))
352     Записывает в UseScaleDeltaY значение SnappedDeltaY
354   Иначе
356     Записывает в bIsSnapped значение false
360   Объявляет — const FVector AffectedValuesVector = StartScale*CurScaleAxisX + StartScale*CurScaleAxisY;
361   Объявляет — const bool bIsUniformAcrossScaleAxes = (AffectedValuesVector.X == AffectedValuesVector.Y) || (AffectedValuesVector.X == AffectedValuesVector.Z) || (AffectedValuesVector.Y == AffectedValuesVector.Z);
364   Если (bIsUniformAcrossScaleAxes && bIsSnapped)
368     Записывает в NewScale значение StartScale + UseScaleDeltaX*CurScaleAxisX + UseScaleDeltaY*CurScaleAxisY
370   Иначе
372     Записывает в NewScale значение StartScale + (UseScaleDeltaX * StartScale * CurScaleAxisX) + (UseScaleDeltaY * StartScale * CurScaleAxisY)
375 Иначе
377   Записывает в NewScale значение StartScale + (UseScaleDeltaX * StartScale * CurScaleAxisX) + (UseScaleDeltaY * StartScale * CurScaleAxisY)
383 Записывает в ScaleDelta значение ScaleConstraintFunction(ScaleDelta)
385 Если (bClampToZero)
387   Записывает в NewScale значение FVector::Max(NewScale, FVector::ZeroVector)
390 Вызывает NewTransform.SetScale3D(NewScale)
392 Вызывает TransformSource->SetTransform(NewTransform)
394 Вызывает OnParameterChanged.Broadcast(this, LastChange)
```

<a id="sym-1444111"></a>

## UGizmoPlaneScaleParameterSource::BeginModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 397 · function

```
void UGizmoPlaneScaleParameterSource::BeginModify()
```

AST · строки 397–407

```
399 Вызывает check(AxisSource)
401 Записывает в LastChange значение FGizmoVec2ParameterChange(Parameter)
404 Записывает в InitialTransform значение TransformSource->GetTransform()
405 Записывает в CurScaleOrigin значение AxisSource->GetOrigin()
406 Вызывает AxisSource->GetAxisFrame(CurScaleNormal, CurScaleAxisX, CurScaleAxisY)
```

<a id="sym-1444112"></a>

## UGizmoPlaneScaleParameterSource::EndModify

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ParameterToTransformAdapters.cpp, строка 409 · function

```
void UGizmoPlaneScaleParameterSource::EndModify()
```

AST · строки 409–411

```
410 Пустое тело функции.
```

<a id="sym-1444113"></a>

## UPlanePositionGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 20 · function

```
UInteractiveGizmo * UPlanePositionGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 20–24

```
22 Объявляет — UPlanePositionGizmo* NewGizmo = NewObject<UPlanePositionGizmo>(SceneState.GizmoManager);
23 Возвращает NewGizmo
```

<a id="sym-1444114"></a>

## UPlanePositionGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 29 · function

```
void UPlanePositionGizmo::Setup()
```

AST · строки 29–49

```
31 Вызывает UInteractiveGizmo::Setup()
34 Записывает в MouseBehavior значение NewObject<UClickDragInputBehavior>()
35 Вызывает MouseBehavior->Initialize(this)
36 Вызывает MouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
37 Вызывает AddInputBehavior(MouseBehavior)
38 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
39 Вызывает HoverBehavior->Initialize(this)
40 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
41 Вызывает AddInputBehavior(HoverBehavior)
43 Записывает в AxisSource значение NewObject<UGizmoConstantAxisSource>(this)
44 Записывает в ParameterSource значение NewObject<UGizmoLocalVec2ParameterSource>(this)
45 Записывает в HitTarget значение NewObject<UGizmoComponentHitTarget>(this)
46 Записывает в StateTarget значение NewObject<UGizmoNilStateTarget>(this)
48 Записывает в bInInteraction значение false
```

<a id="sym-1444115"></a>

## UPlanePositionGizmo::InitializeAsTranslateGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 51 · function

```
bool UPlanePositionGizmo::InitializeAsTranslateGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 51–75

```
55 Если (!Params.Component || !Params.TransformProxy || Params.Axis == EAxis::None)
59   Возвращает false
62 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource;
63 Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSource))
65   Возвращает false
68 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
71 Записывает в ParameterSource значение UGizmoPlaneTranslationParameterSource::Construct( AxisSource.GetInterface(), TransformSource, Owner)
74 Возвращает true
```

<a id="sym-1444116"></a>

## UPlanePositionGizmo::InitializeAsScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 77 · function

```
bool UPlanePositionGizmo::InitializeAsScaleGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,bool bDisallowNegativeScaling,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 77–132

```
81 Если (!Params.Component || !Params.TransformProxy || Params.Axis == EAxis::None)
85   Возвращает false
88 Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
90 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource;
91 Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSource))
93   Возвращает false
96 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
97 Записывает в bEnableSignedAxis значение true
103 Объявляет — UGizmoComponentAxisSource* UnitCardinalAxisSource = nullptr;
105 Если (SharedState && SharedState->UnitCardinalAxisSources[AxisIndex])
107   Записывает в UnitCardinalAxisSource значение SharedState->UnitCardinalAxisSources[AxisIndex]
109 Иначе
112   Объявляет — USceneComponent* RootComponent = Params.Component->GetOwner()->GetRootComponent();
113   Объявляет — UGizmoComponentAxisSource* CastAxisSource = UGizmoComponentAxisSource::Construct(RootComponent, AxisIndex, // bUseLocalAxes, not important because we're going to be updating this value every tick true, Owner);
117   Записывает в UnitCardinalAxisSource значение CastAxisSource
118   Если (SharedState)
120     Записывает в SharedState->UnitCardinalAxisSources[AxisIndex] значение UnitCardinalAxisSource
125 Объявляет — UGizmoPlaneScaleParameterSource* CastParameterSource = UGizmoPlaneScaleParameterSource::Construct( UnitCardinalAxisSource, TransformSource, Owner);
127 Записывает в ParameterSource значение CastParameterSource
128 Записывает в CastParameterSource->bClampToZero значение bDisallowNegativeScaling
129 Записывает в CastParameterSource->bUseEqualScaling значение true
131 Возвращает true
```

<a id="sym-1444117"></a>

## UPlanePositionGizmo::InitializeAsUniformScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 134 · function

```
bool UPlanePositionGizmo::InitializeAsUniformScaleGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,bool bDisallowNegativeScaling,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 134–203

```
139 Объявляет — using namespace PlanePositionGizmoLocals;
141 Если (!Params.Component || !Params.TransformProxy)
144   Возвращает false
147 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource;
151 Если (!ensureMsgf(Params.Axis == EAxis::None, TEXT("InitializeAsUniformScaleGizmo uses a camera axis source.")))
153   Объявляет — UE::GizmoUtil::FTransformSubGizmoCommonParams ParamsCopy = Params;
154   Записывает в ParamsCopy.Axis значение EAxis::None
155   Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, ParamsCopy, SharedState, TransformSource))
157     Возвращает false
160 Иначе
160   Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSource))
162     Возвращает false
165 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
167 Объявляет — UGizmoConstantFrameAxisSource* CameraAxisSource = nullptr;
170 Если (SharedState && SharedState->CameraAxisSource)
172   Записывает в CameraAxisSource значение SharedState->CameraAxisSource
174 Иначе
177   Записывает в CameraAxisSource значение NewObject<UGizmoConstantFrameAxisSource>(Owner)
178   Объявляет — TWeakObjectPtr<AActor> OwnerActor = Params.Component->GetOwner();
179   Записывает в CustomTickFunction значение [this, OwnerActor](float DeltaTime) { if (UGizmoConstantFrameAxisSource* FrameAxisSource = Cast<UGizmoConstantFrameAxisSource>(AxisSource.GetObject())) { UE::GizmoUtil::UpdateCameraAxisSource( *FrameAxisSource, GetGizmoManager(), OwnerActor.IsValid() ? OwnerActor->GetTransform().GetLocation() : FVector3d::ZeroVector); } }
190   Если (SharedState)
192     Записывает в SharedState->CameraAxisSource значение CameraAxisSource
195 Записывает в AxisSource значение CameraAxisSource
198 Объявляет — UGizmoUniformScaleParameterSource* CastParameterSource = UGizmoUniformScaleParameterSource::Construct( CameraAxisSource, TransformSource, Owner);
200 Записывает в ParameterSource значение CastParameterSource
202 Возвращает true
```

<a id="sym-1444118"></a>

## UPlanePositionGizmo::InitializeAsUniformScaleGizmo::__anoneae6b4ed0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 180 · function

```
UPlanePositionGizmo::InitializeAsUniformScaleGizmo::__anoneae6b4ed0102(float DeltaTime)
```

Лямбда AST · строки 180–188

```
179 Захват лямбды — [this, OwnerActor]
181 Если (UGizmoConstantFrameAxisSource* FrameAxisSource = Cast<UGizmoConstantFrameAxisSource>(AxisSource.GetObject()))
183   Вызывает UE::GizmoUtil::UpdateCameraAxisSource( *FrameAxisSource, GetGizmoManager(), OwnerActor.IsValid() ? OwnerActor->GetTransform().GetLocation() : FVector3d::ZeroVector)
```

<a id="sym-1444119"></a>

## UPlanePositionGizmo::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 205 · function

```
FInputRayHit UPlanePositionGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 205–217

```
207 Объявляет — FInputRayHit GizmoHit;
208 Если (HitTarget && AxisSource && ParameterSource)
210   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
211   Если (GizmoHit.bHit)
213     Записывает в LastHitPosition значение PressPos.WorldRay.PointAt(GizmoHit.HitDepth)
216 Возвращает GizmoHit
```

<a id="sym-1444120"></a>

## UPlanePositionGizmo::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 219 · function

```
void UPlanePositionGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 219–281

```
221 Записывает в InteractionOrigin значение LastHitPosition
222 Записывает в InteractionNormal значение AxisSource->GetDirection()
223 Если (AxisSource->HasTangentVectors())
225   Вызывает AxisSource->GetTangentVectors(InteractionAxisX, InteractionAxisY)
227 Иначе
229   Вызывает GizmoMath::MakeNormalPlaneBasis(InteractionNormal, InteractionAxisX, InteractionAxisY)
232 Объявляет — bool bIntersects;
232 Объявляет — FVector IntersectionPoint;
233 Вызывает GizmoMath::RayPlaneIntersectionPoint( InteractionOrigin, InteractionNormal, PressPos.WorldRay.Origin, PressPos.WorldRay.Direction, bIntersects, IntersectionPoint)
237 Если (!bIntersects)
240   Записывает в bInInteraction значение false
241   Завершает вызов без значения
244 Записывает в InteractionStartPoint значение InteractionCurPoint = IntersectionPoint
246 Объявляет — FVector AxisOrigin = AxisSource->GetOrigin();
248 Объявляет — double DirectionSignX = FVector::DotProduct(InteractionStartPoint - AxisOrigin, InteractionAxisX);
249 Записывает в ParameterSigns.X значение (bEnableSignedAxis && DirectionSignX < 0) ? -1.0 : 1.0
250 Обновляет ParameterSigns.X операцией *= с (bFlipX) ? -1.0 : 1.0
251 Объявляет — double DirectionSignY = FVector::DotProduct(InteractionStartPoint - AxisOrigin, InteractionAxisY);
252 Записывает в ParameterSigns.Y значение (bEnableSignedAxis && DirectionSignY < 0) ? -1.0 : 1.0
253 Обновляет ParameterSigns.Y операцией *= с (bFlipY) ? -1.0 : 1.0
255 Записывает в InteractionStartParameter значение GizmoMath::ComputeCoordinatesInPlane(IntersectionPoint, InteractionOrigin, InteractionNormal, InteractionAxisX, InteractionAxisY)
260 Объявляет — FVector2D OriginParamValue = GizmoMath::ComputeCoordinatesInPlane(AxisOrigin, InteractionOrigin, InteractionNormal, InteractionAxisX, InteractionAxisY);
262 Записывает в InteractionStartOriginParameterOffset значение InteractionStartParameter - OriginParamValue
264 Обновляет InteractionStartParameter.X операцией *= с ParameterSigns.X
265 Обновляет InteractionStartParameter.Y операцией *= с ParameterSigns.Y
266 Записывает в InteractionCurParameter значение InteractionStartParameter
268 Записывает в InitialTargetParameter значение ParameterSource->GetParameter()
269 Вызывает ParameterSource->BeginModify()
271 Записывает в bInInteraction значение true
273 Если (StateTarget)
275   Вызывает StateTarget->BeginUpdate()
277 Если (ensure(HitTarget))
279   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1444121"></a>

## UPlanePositionGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 283 · function

```
void UPlanePositionGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 283–328

```
285 Если (!bInInteraction)
287   Завершает вызов без значения
290 Объявляет — FVector HitPoint;
291 Объявляет — FVector2D NewParamValue;
294 Объявляет — FCustomDestinationParams Params;
295 Записывает в Params.WorldRay значение &DragPos.WorldRay
296 Если (ShouldUseCustomDestinationFunc() && CustomDestinationFunc(Params, HitPoint))
298   Записывает в InteractionCurPoint значение GizmoMath::ProjectPointOntoPlane(HitPoint, InteractionOrigin, InteractionNormal)
299   Записывает в InteractionCurParameter значение GizmoMath::ComputeCoordinatesInPlane(InteractionCurPoint, InteractionOrigin, InteractionNormal, InteractionAxisX, InteractionAxisY)
302   Обновляет InteractionCurParameter операцией += с InteractionStartOriginParameterOffset
304 Иначе
306   Объявляет — bool bIntersects;
307   Вызывает GizmoMath::RayPlaneIntersectionPoint( InteractionOrigin, InteractionNormal, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, HitPoint)
312   Если (bIntersects == false)
314     Завершает вызов без значения
316   Записывает в InteractionCurPoint значение HitPoint
318   Записывает в InteractionCurParameter значение GizmoMath::ComputeCoordinatesInPlane(InteractionCurPoint, InteractionOrigin, InteractionNormal, InteractionAxisX, InteractionAxisY)
320   Обновляет InteractionCurParameter.X операцией *= с ParameterSigns.X
321   Обновляет InteractionCurParameter.Y операцией *= с ParameterSigns.Y
324 Объявляет — FVector2D DeltaParam = InteractionCurParameter - InteractionStartParameter;
325 Записывает в NewParamValue значение InitialTargetParameter + DeltaParam
327 Вызывает ParameterSource->SetParameter(NewParamValue)
```

<a id="sym-1444122"></a>

## UPlanePositionGizmo::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 330 · function

```
void UPlanePositionGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 330–347

```
332 Если (!bInInteraction)
334   Завершает вызов без значения
337 Вызывает ParameterSource->EndModify()
338 Если (StateTarget)
340   Вызывает StateTarget->EndUpdate()
342 Записывает в bInInteraction значение false
343 Если (ensure(HitTarget))
345   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1444123"></a>

## UPlanePositionGizmo::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 350 · function

```
void UPlanePositionGizmo::OnTerminateDragSequence()
```

AST · строки 350–367

```
352 Если (!bInInteraction)
354   Завершает вызов без значения
357 Вызывает ParameterSource->EndModify()
358 Если (StateTarget)
360   Вызывает StateTarget->EndUpdate()
362 Записывает в bInInteraction значение false
363 Если (ensure(HitTarget))
365   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1444124"></a>

## UPlanePositionGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 373 · function

```
FInputRayHit UPlanePositionGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 373–381

```
375 Объявляет — FInputRayHit GizmoHit;
376 Если (HitTarget)
378   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
380 Возвращает GizmoHit
```

<a id="sym-1444125"></a>

## UPlanePositionGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 383 · function

```
void UPlanePositionGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление HitTarget->UpdateHoverState с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает HitTarget->UpdateHoverState(true)
```

<a id="sym-1444126"></a>

## UPlanePositionGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 388 · function

```
bool UPlanePositionGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 388–393

```
391 Вызывает HitTarget->UpdateHoverState(true)
392 Возвращает true
```

<a id="sym-1444127"></a>

## UPlanePositionGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 395 · function

```
void UPlanePositionGizmo::OnEndHover()
```

Передаёт управление HitTarget->UpdateHoverState с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает HitTarget->UpdateHoverState(false)
```

<a id="sym-1444128"></a>

## UPlanePositionGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/PlanePositionGizmo.cpp, строка 401 · function

```
void UPlanePositionGizmo::Tick(float DeltaTime)
```

AST · строки 401–407

```
403 Если (CustomTickFunction)
405   Вызывает CustomTickFunction(DeltaTime)
```

<a id="sym-1444129"></a>

## URepositionableTransformGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 25 · function

```
UInteractiveGizmo * URepositionableTransformGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 25–51

```
27 Объявляет — UCombinedTransformGizmo* NewGizmo = NewObject<URepositionableTransformGizmo>(SceneState.GizmoManager);
28 Вызывает NewGizmo->SetWorld(SceneState.World)
30 Объявляет — UGizmoViewContext* GizmoViewContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
31 Вызывает check(GizmoViewContext && GizmoViewContext->IsValidLowLevel())
34 Вызывает NewGizmo->SetGizmoActorBuilder(GizmoActorBuilder ? GizmoActorBuilder : MakeShared<FCombinedTransformGizmoActorFactory>(GizmoViewContext))
36 Вызывает NewGizmo->SetSubGizmoBuilderIdentifiers(AxisPositionBuilderIdentifier, PlanePositionBuilderIdentifier, AxisAngleBuilderIdentifier)
40 Если (UpdateHoverFunction)
42   Вызывает NewGizmo->SetUpdateHoverFunction(UpdateHoverFunction)
45 Если (UpdateCoordSystemFunction)
47   Вызывает NewGizmo->SetUpdateCoordSystemFunction(UpdateCoordSystemFunction)
50 Возвращает NewGizmo
```

<a id="sym-1444130"></a>

## URepositionableTransformGizmo::SetActiveTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 54 · function

```
void URepositionableTransformGizmo::SetActiveTarget(UTransformProxy * Target,IToolContextTransactionProvider * TransactionProvider)
```

AST · строки 54–159

```
56 Если (!ensure(IsValid(GizmoActor)))
58   Завершает вызов без значения
64 Вызывает UCombinedTransformGizmo::SetActiveTarget(Target, TransactionProvider)
67 Объявляет — UGizmoTransformProxyTransformSource* ProxyTransformSource = UGizmoTransformProxyTransformSource::Construct(ActiveTarget, this);
68 Записывает в ProxyTransformSource->bOverrideSetPivotMode значение true
69 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
70 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource = UGizmoScaledAndUnscaledTransformSources::Construct( ProxyTransformSource, GizmoComponent, this);
74 Записывает в RepositionStateTarget значение UGizmoTransformChangeStateTarget::Construct(GizmoComponent, LOCTEXT("TransformGizmoTransaction", "Reposition Pivot"), Cast<IToolContextTransactionProvider>(StateTarget->TransactionManager.GetObject()), this)
78 Объявляет — TUniquePtr<FTransformProxyChangeSource> ProxyChangeSource = MakeUnique<FTransformProxyChangeSource>(Target);
79 Записывает в ProxyChangeSource->bOverrideSetPivotMode значение true
80 Вызывает RepositionStateTarget->DependentChangeSources.Add(MoveTemp(ProxyChangeSource))
83 Объявляет — FTransformSubGizmoSharedState SharedStateToUse;
84 Записывает в SharedStateToUse.TransformSource значение TransformSource
85 Записывает в SharedStateToUse.StateTarget значение RepositionStateTarget
87 Если (ensure(SubGizmoSharedState.IsValid()))
89   Цикл — for (int i = 0; i < 3; ++i)
91     Записывает в SharedStateToUse.CardinalAxisSources[i] значение SubGizmoSharedState->CardinalAxisSources[i]
100 Объявляет — UE::GizmoUtil::FTransformSubGizmoCommonParams Params;
101 Записывает в Params.TransformProxy значение ActiveTarget
102 Записывает в Params.TransactionProvider значение TransactionProvider
103 Записывает в Params.bManipulatesRootComponent значение true
105 Объявляет — EAxis::Type Axes[3] = { EAxis::X, EAxis::Y, EAxis::Z };
106 Объявляет — UPrimitiveComponent* TranslateAxisComponents[3]{ GizmoActor->TranslateX, GizmoActor->TranslateY, GizmoActor->TranslateZ };
107 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
109   Если (TranslateAxisComponents[AxisIndex])
111     Записывает в Params.Component значение TranslateAxisComponents[AxisIndex]
112     Записывает в Params.Axis значение Axes[AxisIndex]
113     Объявляет — UInteractiveGizmo* SubGizmo = AddAxisTranslationGizmo(Params, SharedStateToUse);
114     Вызывает ModifyPivotAxisGizmo(SubGizmo)
115     Вызывает PivotAlignmentGizmos.Add(SubGizmo)
118 Объявляет — UPrimitiveComponent* TranslatePlaneComponents[3]{ GizmoActor->TranslateYZ, GizmoActor->TranslateXZ, GizmoActor->TranslateXY };
119 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
121   Если (TranslatePlaneComponents[AxisIndex])
123     Записывает в Params.Component значение TranslatePlaneComponents[AxisIndex]
124     Записывает в Params.Axis значение Axes[AxisIndex]
125     Объявляет — UInteractiveGizmo* SubGizmo = AddPlaneTranslationGizmo(Params, SharedStateToUse);
126     Вызывает ModifyPivotPlaneGizmo(SubGizmo)
127     Вызывает PivotAlignmentGizmos.Add(SubGizmo)
130 Объявляет — UPrimitiveComponent* RotationAxisComponents[3]{ GizmoActor->RotateX, GizmoActor->RotateY, GizmoActor->RotateZ };
131 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
133   Если (RotationAxisComponents[AxisIndex])
135     Записывает в Params.Component значение RotationAxisComponents[AxisIndex]
136     Записывает в Params.Axis значение Axes[AxisIndex]
137     Объявляет — UInteractiveGizmo* SubGizmo = AddAxisRotationGizmo(Params, SharedStateToUse);
138     Вызывает ModifyPivotRotateGizmo(SubGizmo)
139     Вызывает PivotAlignmentGizmos.Add(SubGizmo)
143 Записывает в Params.Axis значение EAxis::None
144 Если (GizmoActor->FreeTranslateHandle)
146   Записывает в Params.Component значение GizmoActor->FreeTranslateHandle
147   Объявляет — UInteractiveGizmo* SubGizmo = AddFreeTranslationGizmo(Params, SharedStateToUse);
148   Вызывает ModifyPivotFreeTranslationGizmo(SubGizmo)
149   Вызывает PivotAlignmentGizmos.Add(SubGizmo)
152 Если (GizmoActor->FreeRotateHandle)
154   Записывает в Params.Component значение GizmoActor->FreeRotateHandle
155   Объявляет — UInteractiveGizmo* SubGizmo = AddFreeRotationGizmo(Params, SharedStateToUse);
156   Вызывает ModifyPivotFreeRotationGizmo(SubGizmo)
157   Вызывает PivotAlignmentGizmos.Add(SubGizmo)
```

<a id="sym-1444131"></a>

## URepositionableTransformGizmo::ModifyPivotAxisGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 165 · function

```
void URepositionableTransformGizmo::ModifyPivotAxisGizmo(UInteractiveGizmo * SubGizmoIn)
```

AST · строки 165–179

```
167 Объявляет — UAxisPositionGizmo* SubGizmo = Cast<UAxisPositionGizmo>(SubGizmoIn);
168 Вызывает check(SubGizmo)
169 Вызывает SubGizmo->MouseBehavior->SetUseMiddleMouseButton()
170 Записывает в SubGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
171 Записывает в SubGizmo->CustomDestinationFunc значение [this](const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
176 Объявляет — UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject());
177 Вызывает check(HitTarget)
178 Записывает в HitTarget->UpdateHoverFunction значение nullptr
```

<a id="sym-1444132"></a>

## URepositionableTransformGizmo::ModifyPivotAxisGizmo::__anond3f2ae640102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 170 · function

```
URepositionableTransformGizmo::ModifyPivotAxisGizmo::__anond3f2ae640102()
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [this]
170 Возвращает ShouldAlignPivot()
```

<a id="sym-1444133"></a>

## URepositionableTransformGizmo::ModifyPivotAxisGizmo::__anond3f2ae640202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 172 · function

```
URepositionableTransformGizmo::ModifyPivotAxisGizmo::__anond3f2ae640202(const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 172–174

```
172 Захват лямбды — [this]
173 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444134"></a>

## URepositionableTransformGizmo::ModifyPivotPlaneGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 185 · function

```
void URepositionableTransformGizmo::ModifyPivotPlaneGizmo(UInteractiveGizmo * SubGizmoIn)
```

AST · строки 185–199

```
187 Объявляет — UPlanePositionGizmo* SubGizmo = Cast<UPlanePositionGizmo>(SubGizmoIn);
188 Вызывает check(SubGizmo)
189 Вызывает SubGizmo->MouseBehavior->SetUseMiddleMouseButton()
190 Записывает в SubGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
191 Записывает в SubGizmo->CustomDestinationFunc значение [this](const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
196 Объявляет — UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject());
197 Вызывает check(HitTarget)
198 Записывает в HitTarget->UpdateHoverFunction значение nullptr
```

<a id="sym-1444135"></a>

## URepositionableTransformGizmo::ModifyPivotPlaneGizmo::__anond3f2ae640302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 190 · function

```
URepositionableTransformGizmo::ModifyPivotPlaneGizmo::__anond3f2ae640302()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает ShouldAlignPivot()
```

<a id="sym-1444136"></a>

## URepositionableTransformGizmo::ModifyPivotPlaneGizmo::__anond3f2ae640402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 192 · function

```
URepositionableTransformGizmo::ModifyPivotPlaneGizmo::__anond3f2ae640402(const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 192–194

```
192 Захват лямбды — [this]
193 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444137"></a>

## URepositionableTransformGizmo::ModifyPivotRotateGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 205 · function

```
void URepositionableTransformGizmo::ModifyPivotRotateGizmo(UInteractiveGizmo * SubGizmoIn)
```

AST · строки 205–227

```
207 Объявляет — UAxisAngleGizmo* SubGizmo = Cast<UAxisAngleGizmo>(SubGizmoIn);
208 Вызывает check(SubGizmo)
209 Вызывает SubGizmo->MouseBehavior->SetUseMiddleMouseButton()
210 Записывает в SubGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
211 Записывает в SubGizmo->CustomDestinationFunc значение [this](const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
216 Объявляет — UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject());
217 Вызывает check(HitTarget)
218 Записывает в HitTarget->UpdateHoverFunction значение nullptr
224 Записывает в HitTarget->Condition значение [this](const FInputDeviceRay&) { return (CurrentCoordinateSystem == EToolContextCoordinateSystem::Local); }
```

<a id="sym-1444138"></a>

## URepositionableTransformGizmo::ModifyPivotRotateGizmo::__anond3f2ae640502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 210 · function

```
URepositionableTransformGizmo::ModifyPivotRotateGizmo::__anond3f2ae640502()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Возвращает ShouldAlignPivot()
```

<a id="sym-1444139"></a>

## URepositionableTransformGizmo::ModifyPivotRotateGizmo::__anond3f2ae640602

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 212 · function

```
URepositionableTransformGizmo::ModifyPivotRotateGizmo::__anond3f2ae640602(const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 212–214

```
212 Захват лямбды — [this]
213 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444140"></a>

## URepositionableTransformGizmo::ModifyPivotRotateGizmo::__anond3f2ae640702

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 224 · function

```
URepositionableTransformGizmo::ModifyPivotRotateGizmo::__anond3f2ae640702(const FInputDeviceRay&)
```

Лямбда AST · строки 224–226

```
224 Захват лямбды — [this]
225 Возвращает (CurrentCoordinateSystem == EToolContextCoordinateSystem::Local)
```

<a id="sym-1444141"></a>

## URepositionableTransformGizmo::ModifyPivotFreeTranslationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 229 · function

```
void URepositionableTransformGizmo::ModifyPivotFreeTranslationGizmo(UInteractiveGizmo * SubGizmoIn)
```

AST · строки 229–244

```
231 Объявляет — UFreePositionSubGizmo* SubGizmo = Cast<UFreePositionSubGizmo>(SubGizmoIn);
232 Если (!ensure(SubGizmo))
232   Завершает вызов без значения
234 Вызывает SubGizmo->MouseBehavior->SetUseMiddleMouseButton()
235 Записывает в SubGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
236 Записывает в SubGizmo->CustomDestinationFunc значение [this](const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
241 Объявляет — UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject());
242 Вызывает check(HitTarget)
243 Записывает в HitTarget->UpdateHoverFunction значение nullptr
```

<a id="sym-1444142"></a>

## URepositionableTransformGizmo::ModifyPivotFreeTranslationGizmo::__anond3f2ae640802

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 235 · function

```
URepositionableTransformGizmo::ModifyPivotFreeTranslationGizmo::__anond3f2ae640802()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Возвращает ShouldAlignPivot()
```

<a id="sym-1444143"></a>

## URepositionableTransformGizmo::ModifyPivotFreeTranslationGizmo::__anond3f2ae640902

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 237 · function

```
URepositionableTransformGizmo::ModifyPivotFreeTranslationGizmo::__anond3f2ae640902(const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 237–239

```
237 Захват лямбды — [this]
238 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444144"></a>

## URepositionableTransformGizmo::ModifyPivotFreeRotationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 246 · function

```
void URepositionableTransformGizmo::ModifyPivotFreeRotationGizmo(UInteractiveGizmo * SubGizmoIn)
```

AST · строки 246–262

```
248 Объявляет — UFreeRotationSubGizmo* SubGizmo = Cast<UFreeRotationSubGizmo>(SubGizmoIn);
249 Если (!ensure(SubGizmo))
249   Завершает вызов без значения
251 Вызывает SubGizmo->MouseBehavior->SetUseMiddleMouseButton()
253 Объявляет — UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject());
254 Вызывает check(HitTarget)
255 Записывает в HitTarget->UpdateHoverFunction значение nullptr
259 Записывает в HitTarget->Condition значение [this](const FInputDeviceRay&) { return (CurrentCoordinateSystem == EToolContextCoordinateSystem::Local); }
```

<a id="sym-1444145"></a>

## URepositionableTransformGizmo::ModifyPivotFreeRotationGizmo::__anond3f2ae640a02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 259 · function

```
URepositionableTransformGizmo::ModifyPivotFreeRotationGizmo::__anond3f2ae640a02(const FInputDeviceRay&)
```

Лямбда AST · строки 259–261

```
259 Захват лямбды — [this]
260 Возвращает (CurrentCoordinateSystem == EToolContextCoordinateSystem::Local)
```

<a id="sym-1444146"></a>

## URepositionableTransformGizmo::SetWorldAlignmentFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 264 · function

```
void URepositionableTransformGizmo::SetWorldAlignmentFunctions(TUniqueFunction<bool ()> && ShouldAlignTranslationIn,TUniqueFunction<bool (const FRay &,FVector &)> && TranslationAlignmentRayCasterIn)
```

AST · строки 264–278

```
269 Вызывает UCombinedTransformGizmo::SetWorldAlignmentFunctions(MoveTemp(ShouldAlignTranslationIn), MoveTemp(TranslationAlignmentRayCasterIn))
274 Записывает в ShouldAlignPivot значение [this]() { return ShouldAlignDestination(); }
275 Записывает в PivotAlignmentRayCaster значение [this](const FRay& WorldRay, FVector& OutputPoint) { return DestinationAlignmentRayCaster(WorldRay, OutputPoint); }
```

<a id="sym-1444147"></a>

## URepositionableTransformGizmo::SetWorldAlignmentFunctions::__anond3f2ae640b02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 274 · function

```
URepositionableTransformGizmo::SetWorldAlignmentFunctions::__anond3f2ae640b02()
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [this]
274 Возвращает ShouldAlignDestination()
```

<a id="sym-1444148"></a>

## URepositionableTransformGizmo::SetWorldAlignmentFunctions::__anond3f2ae640c02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 275 · function

```
URepositionableTransformGizmo::SetWorldAlignmentFunctions::__anond3f2ae640c02(const FRay& WorldRay, FVector& OutputPoint)
```

Лямбда AST · строки 275–276

```
275 Захват лямбды — [this]
276 Возвращает DestinationAlignmentRayCaster(WorldRay, OutputPoint)
```

<a id="sym-1444149"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 280 · function

```
void URepositionableTransformGizmo::SetPivotAlignmentFunctions(TUniqueFunction<bool ()> && ShouldAlignPivotIn,TUniqueFunction<bool (const FRay &,FVector &)> && PivotAlignmentRayCasterIn)
```

AST · строки 280–324

```
285 Записывает в ShouldAlignPivot значение MoveTemp(ShouldAlignPivotIn)
286 Записывает в PivotAlignmentRayCaster значение MoveTemp(PivotAlignmentRayCasterIn)
289 Перебор — for (UInteractiveGizmo* SubGizmo : PivotAlignmentGizmos)
291   Если (UAxisPositionGizmo* CastGizmo = Cast<UAxisPositionGizmo>(SubGizmo))
293     Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
294     Записывает в CastGizmo->CustomDestinationFunc значение [this](const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
299   Если (UPlanePositionGizmo* CastGizmo = Cast<UPlanePositionGizmo>(SubGizmo))
301     Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
302     Записывает в CastGizmo->CustomDestinationFunc значение [this](const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
307   Если (UAxisAngleGizmo* CastGizmo = Cast<UAxisAngleGizmo>(SubGizmo))
309     Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
310     Записывает в CastGizmo->CustomDestinationFunc значение [this](const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
315   Если (UFreePositionSubGizmo* CastGizmo = Cast<UFreePositionSubGizmo>(SubGizmo))
317     Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignPivot(); }
318     Записывает в CastGizmo->CustomDestinationFunc значение [this](const UFreePositionSubGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
```

<a id="sym-1444150"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae640d02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 293 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae640d02()
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [this]
293 Возвращает ShouldAlignPivot()
```

<a id="sym-1444151"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae640e02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 295 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae640e02(const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 295–297

```
295 Захват лямбды — [this]
296 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444152"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae640f02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 301 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae640f02()
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает ShouldAlignPivot()
```

<a id="sym-1444153"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641002

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 303 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641002(const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 303–305

```
303 Захват лямбды — [this]
304 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444154"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 309 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641102()
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [this]
309 Возвращает ShouldAlignPivot()
```

<a id="sym-1444155"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 311 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641202(const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 311–313

```
311 Захват лямбды — [this]
312 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444156"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 317 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641302()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Возвращает ShouldAlignPivot()
```

<a id="sym-1444157"></a>

## URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/RepositionableTransformGizmo.cpp, строка 319 · function

```
URepositionableTransformGizmo::SetPivotAlignmentFunctions::__anond3f2ae641402(const UFreePositionSubGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 319–321

```
319 Захват лямбды — [this]
320 Возвращает PivotAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1444158"></a>

## UScalableSphereGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 18 · function

```
UInteractiveGizmo * UScalableSphereGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 18–22

```
20 Объявляет — UScalableSphereGizmo* NewGizmo = NewObject<UScalableSphereGizmo>(SceneState.GizmoManager);
21 Возвращает NewGizmo
```

<a id="sym-1444159"></a>

## UScalableSphereGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 26 · function

```
void UScalableSphereGizmo::Setup()
```

AST · строки 26–41

```
28 Вызывает UInteractiveGizmo::Setup()
30 Записывает в Radius значение 1000.0f
32 Записывает в TransactionDescription значение LOCTEXT("ScalableSphereGizmo", "Scale Sphere Gizmo")
34 Объявляет — UScalableSphereGizmoInputBehavior* ScalableSphereBehavior = NewObject<UScalableSphereGizmoInputBehavior>(this);
35 Вызывает ScalableSphereBehavior->Initialize(this)
36 Вызывает AddInputBehavior(ScalableSphereBehavior)
38 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>(this);
39 Вызывает HoverBehavior->Initialize(this)
40 Вызывает AddInputBehavior(HoverBehavior)
```

<a id="sym-1444160"></a>

## UScalableSphereGizmo::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 43 · function

```
void UScalableSphereGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 43–70

```
45 Если (ActiveTarget)
47   Объявляет — FColor UseColor = FColor(200, 255, 255);
50   Если (bIsHovering || bIsDragging)
52     Записывает в UseColor значение FColor::Yellow
55     Объявляет — FVector LineStart = DragCurrentPositionProjected;
56     Объявляет — float LineLength = 30.f;
57     Объявляет — FVector LineEnd = LineStart + ActiveAxis * LineLength;
60     Объявляет — const FSceneView* View = RenderAPI->GetSceneView();
61     Объявляет — float PixelToWorld = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, LineEnd);
64     Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine(LineStart, LineStart + ActiveAxis * PixelToWorld * LineLength, FLinearColor::Red, SDPG_Foreground)
65     Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine(LineStart, LineStart - ActiveAxis * PixelToWorld * LineLength, FLinearColor::Red, SDPG_Foreground)
68   Вызывает DrawWireSphereAutoSides(RenderAPI->GetPrimitiveDrawInterface(), ActiveTarget->GetTransform(), UseColor, Radius, SDPG_Foreground)
```

<a id="sym-1444161"></a>

## UScalableSphereGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 72 · function

```
FInputRayHit UScalableSphereGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 72–91

```
74 Объявляет — FHitResult HitResult;
75 Объявляет — FVector HitAxis;
76 Объявляет — FTransform DragTransform;
78 Если (HitTest(PressPos.WorldRay, HitResult, HitAxis, DragTransform))
80   Записывает в bIsHovering значение true
81   Записывает в DragStartWorldPosition значение DragTransform.GetLocation()
82   Записывает в DragCurrentPositionProjected значение DragStartWorldPosition
83   Записывает в ActiveAxis значение HitAxis
85   Возвращает FInputRayHit(HitResult.Distance)
88 Записывает в bIsHovering значение false
90 Возвращает FInputRayHit()
```

<a id="sym-1444162"></a>

## UScalableSphereGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 93 · function

```
bool UScalableSphereGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 93–121

```
95 Если (!ActiveTarget)
97   Записывает в bIsHovering значение false
98   Возвращает false
101 Объявляет — FVector Start = DevicePos.WorldRay.Origin;
102 Объявляет — const float MaxRaycastDistance = 1e6f;
103 Объявляет — FVector End = DevicePos.WorldRay.Origin + DevicePos.WorldRay.Direction * MaxRaycastDistance;
105 Объявляет — FRay HitCheckRay(Start, End - Start);
106 Объявляет — FHitResult HitResult;
107 Объявляет — FVector HitAxis;
108 Объявляет — FTransform DragTransform;
110 Если (HitTest(HitCheckRay, HitResult, HitAxis, DragTransform))
112   Записывает в bIsHovering значение true
113   Записывает в DragStartWorldPosition значение DragTransform.GetLocation()
114   Записывает в DragCurrentPositionProjected значение DragStartWorldPosition
115   Записывает в ActiveAxis значение HitAxis
116   Возвращает true
119 Записывает в bIsHovering значение false
120 Возвращает false
```

<a id="sym-1444163"></a>

## UScalableSphereGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 123 · function

```
void UScalableSphereGizmo::OnEndHover()
```

Выполняет присваивание bIsHovering из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в bIsHovering значение false
```

<a id="sym-1444164"></a>

## UScalableSphereGizmo::SetTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 128 · function

```
void UScalableSphereGizmo::SetTarget(UTransformProxy * InTarget)
```

Выполняет присваивание ActiveTarget из InTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в ActiveTarget значение InTarget
```

<a id="sym-1444165"></a>

## UScalableSphereGizmo::CheckCircleIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 133 · function

```
bool UScalableSphereGizmo::CheckCircleIntersection(const FRay & Ray,FVector CircleNormal,FVector & OutHitLocation,FVector & OutHitAxis)
```

AST · строки 133–173

```
137 Объявляет — FVector WorldOrigin = ActiveTarget->GetTransform().GetLocation();
139 Объявляет — FVector Start = Ray.Origin;
140 Объявляет — const float MaxRaycastDistance = 1e6f;
141 Объявляет — FVector End = Ray.Origin + Ray.Direction * MaxRaycastDistance;
143 Объявляет — FVector HitPos;
144 Объявляет — bool bIntersects = false;
147 Вызывает GizmoMath::RayPlaneIntersectionPoint(WorldOrigin, CircleNormal, Ray.Origin, Ray.Direction, bIntersects, HitPos)
149 Если (!bIntersects || Ray.GetParameter(HitPos) > Ray.GetParameter(End))
151   Возвращает false
155 Объявляет — FVector NearestCircle;
156 Вызывает GizmoMath::ClosetPointOnCircle(HitPos, WorldOrigin, CircleNormal, Radius, NearestCircle)
158 Объявляет — FVector NearestRay = Ray.ClosestPoint(NearestCircle);
161 Объявляет — double Distance = FVector::Distance(NearestCircle, NearestRay);
163 Если (Distance > HitErrorThreshold)
165   Возвращает false
168 Записывает в OutHitAxis значение NearestCircle - WorldOrigin
169 Вызывает OutHitAxis.Normalize()
171 Записывает в OutHitLocation значение NearestCircle
172 Возвращает true
```

<a id="sym-1444166"></a>

## UScalableSphereGizmo::HitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 175 · function

```
bool UScalableSphereGizmo::HitTest(const FRay & Ray,FHitResult & OutHit,FVector & OutAxis,FTransform & OutTransform)
```

AST · строки 175–213

```
177 Если (!ActiveTarget)
179   Возвращает false
182 Объявляет — FVector OutHitLocation;
183 Объявляет — FVector OutHitAxis;
185 Если (CheckCircleIntersection(Ray, FVector::XAxisVector, OutHitLocation, OutHitAxis))
187   Записывает в OutAxis значение OutHitAxis
188   Вызывает OutTransform.SetIdentity()
189   Вызывает OutTransform.SetTranslation(OutHitLocation)
191   Возвращает true
194 Если (CheckCircleIntersection(Ray, FVector::YAxisVector, OutHitLocation, OutHitAxis))
196   Записывает в OutAxis значение OutHitAxis
197   Вызывает OutTransform.SetIdentity()
198   Вызывает OutTransform.SetTranslation(OutHitLocation)
200   Возвращает true
203 Если (CheckCircleIntersection(Ray, FVector::ZAxisVector, OutHitLocation, OutHitAxis))
205   Записывает в OutAxis значение OutHitAxis
206   Вызывает OutTransform.SetIdentity()
207   Вызывает OutTransform.SetTranslation(OutHitLocation)
209   Возвращает true
212 Возвращает false
```

<a id="sym-1444167"></a>

## UScalableSphereGizmo::SetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 215 · function

```
void UScalableSphereGizmo::SetRadius(float InRadius)
```

AST · строки 215–229

```
218 Если (InRadius < 0)
220   Записывает в InRadius значение 0
223 Записывает в Radius значение InRadius
225 Если (UpdateRadiusFunc)
227   Вызывает UpdateRadiusFunc(Radius)
```

<a id="sym-1444168"></a>

## UScalableSphereGizmo::OnBeginDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 231 · function

```
void UScalableSphereGizmo::OnBeginDrag(const FInputDeviceRay & Ray)
```

AST · строки 231–264

```
233 Объявляет — FVector Start = Ray.WorldRay.Origin;
234 Объявляет — const float MaxRaycastDistance = 1e6f;
235 Объявляет — FVector End = Ray.WorldRay.Origin + Ray.WorldRay.Direction * MaxRaycastDistance;
237 Объявляет — FRay HitCheckRay(Start, End - Start);
238 Объявляет — FHitResult HitResult;
239 Объявляет — FVector HitAxis;
240 Объявляет — FTransform DragTransform;
243 Если (HitTest(HitCheckRay, HitResult, HitAxis, DragTransform))
245   Записывает в ActiveAxis значение HitAxis
247   Объявляет — FVector RayNearestPt;
248   Объявляет — float RayNearestParam;
249   Объявляет — FVector InteractionStartPoint;
252   Вызывает GizmoMath::NearestPointOnLineToRay(DragTransform.GetLocation(), ActiveAxis, Ray.WorldRay.Origin, Ray.WorldRay.Direction, InteractionStartPoint, InteractionStartParameter, RayNearestPt, RayNearestParam)
257   Записывает в DragStartWorldPosition значение DragTransform.GetLocation()
258   Записывает в DragCurrentPositionProjected значение DragStartWorldPosition
260   Записывает в bIsDragging значение true
262   Вызывает GetGizmoManager()->BeginUndoTransaction(TransactionDescription)
```

<a id="sym-1444169"></a>

## UScalableSphereGizmo::OnUpdateDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 266 · function

```
void UScalableSphereGizmo::OnUpdateDrag(const FInputDeviceRay & Ray)
```

AST · строки 266–289

```
268 Объявляет — FVector AxisNearestPt;
269 Объявляет — float AxisNearestParam;
270 Объявляет — FVector RayNearestPt;
271 Объявляет — float RayNearestParam;
274 Вызывает GizmoMath::NearestPointOnLineToRay(DragStartWorldPosition, ActiveAxis, Ray.WorldRay.Origin, Ray.WorldRay.Direction, AxisNearestPt, AxisNearestParam, RayNearestPt, RayNearestParam)
279 Объявляет — float InteractionCurrentParameter = AxisNearestParam;
281 Объявляет — float DeltaParam = InteractionCurrentParameter - InteractionStartParameter;
283 Записывает в InteractionStartParameter значение InteractionCurrentParameter
285 Записывает в DragCurrentPositionProjected значение AxisNearestPt
288 Вызывает SetRadius(Radius + DeltaParam)
```

<a id="sym-1444170"></a>

## UScalableSphereGizmo::OnEndDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 291 · function

```
void UScalableSphereGizmo::OnEndDrag(const FInputDeviceRay & Ray)
```

AST · строки 291–295

```
293 Вызывает GetGizmoManager()->EndUndoTransaction()
294 Записывает в bIsDragging значение false
```

<a id="sym-1444171"></a>

## UScalableSphereGizmoInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 299 · function

```
void UScalableSphereGizmoInputBehavior::Initialize(UScalableSphereGizmo * InGizmo)
```

Выполняет присваивание Gizmo из InGizmo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в Gizmo значение InGizmo
```

<a id="sym-1444172"></a>

## UScalableSphereGizmoInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 304 · function

```
FInputCaptureRequest UScalableSphereGizmoInputBehavior::WantsCapture(const FInputDeviceState & input)
```

AST · строки 304–318

```
306 Если (IsPressed(input))
308   Объявляет — FHitResult HitResult;
309   Объявляет — FVector HitAxis;
310   Объявляет — FTransform DragTransform;
311   Если (Gizmo->HitTest(input.Mouse.WorldRay, HitResult, HitAxis, DragTransform))
313     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.Distance)
317 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1444173"></a>

## UScalableSphereGizmoInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 320 · function

```
FInputCaptureUpdate UScalableSphereGizmoInputBehavior::BeginCapture(const FInputDeviceState & input,EInputCaptureSide eSide)
```

AST · строки 320–331

```
322 Объявляет — FInputDeviceRay DeviceRay(input.Mouse.WorldRay, input.Mouse.Position2D);
323 Записывает в LastWorldRay значение DeviceRay.WorldRay
324 Записывает в LastScreenPosition значение DeviceRay.ScreenPosition
327 Вызывает Gizmo->OnBeginDrag(DeviceRay)
329 Записывает в bInputDragCaptured значение true
330 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1444174"></a>

## UScalableSphereGizmoInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 333 · function

```
FInputCaptureUpdate UScalableSphereGizmoInputBehavior::UpdateCapture(const FInputDeviceState & input,const FInputCaptureData & data)
```

AST · строки 333–357

```
337 Если (!input.IsFromDevice(GetSupportedDevices()))
339   Возвращает FInputCaptureUpdate::Continue()
342 Объявляет — FInputDeviceRay DeviceRay(input.Mouse.WorldRay, input.Mouse.Position2D);
343 Записывает в LastWorldRay значение DeviceRay.WorldRay
344 Записывает в LastScreenPosition значение DeviceRay.ScreenPosition
346 Если (IsReleased(input))
348   Записывает в bInputDragCaptured значение false
349   Вызывает Gizmo->OnEndDrag(FInputDeviceRay(LastWorldRay))
350   Возвращает FInputCaptureUpdate::End()
354 Вызывает Gizmo->OnUpdateDrag(FInputDeviceRay(LastWorldRay))
356 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1444175"></a>

## UScalableSphereGizmoInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ScalableSphereGizmo.cpp, строка 359 · function

```
void UScalableSphereGizmoInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

AST · строки 359–366

```
361 Если (bInputDragCaptured)
363   Записывает в bInputDragCaptured значение false
364   Вызывает Gizmo->OnEndDrag(FInputDeviceRay(LastWorldRay))
```

<a id="sym-1444176"></a>

## USimpleSingleClickGizmo::InitializeWithComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 12 · function

```
bool USimpleSingleClickGizmo::InitializeWithComponent(UPrimitiveComponent * ComponentIn)
```

AST · строки 12–29

```
14 Если (!ComponentIn)
16   Возвращает false
19 Объявляет — UGizmoComponentHitTarget* CastHitTarget = UGizmoComponentHitTarget::Construct(ComponentIn, this);
20 Записывает в CastHitTarget->UpdateHoverFunction значение [ComponentIn](bool bHovering) { if (IGizmoBaseComponentInterface* Hoverable = Cast<IGizmoBaseComponentInterface>(ComponentIn)) { Hoverable->UpdateHoverState(bHovering); } }
27 Записывает в HitTarget значение CastHitTarget
28 Возвращает true
```

<a id="sym-1444177"></a>

## USimpleSingleClickGizmo::InitializeWithComponent::__anonaa4eb0fa0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 21 · function

```
USimpleSingleClickGizmo::InitializeWithComponent::__anonaa4eb0fa0102(bool bHovering)
```

Лямбда AST · строки 21–26

```
20 Захват лямбды — [ComponentIn]
22 Если (IGizmoBaseComponentInterface* Hoverable = Cast<IGizmoBaseComponentInterface>(ComponentIn))
24   Вызывает Hoverable->UpdateHoverState(bHovering)
```

<a id="sym-1444178"></a>

## USimpleSingleClickGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 31 · function

```
void USimpleSingleClickGizmo::Setup()
```

AST · строки 31–42

```
33 Записывает в ClickBehavior значение NewObject<USingleClickInputBehavior>(this)
34 Вызывает ClickBehavior->Initialize(this)
35 Вызывает ClickBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
36 Вызывает AddInputBehavior(ClickBehavior)
38 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>(this);
39 Вызывает HoverBehavior->Initialize(this)
40 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
41 Вызывает AddInputBehavior(HoverBehavior)
```

<a id="sym-1444179"></a>

## USimpleSingleClickGizmo::IsHitByClick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 44 · function

```
FInputRayHit USimpleSingleClickGizmo::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 44–52

```
46 Объявляет — FInputRayHit GizmoHit;
47 Если (HitTarget)
49   Записывает в GizmoHit значение HitTarget->IsHit(ClickPos)
51 Возвращает GizmoHit
```

<a id="sym-1444180"></a>

## USimpleSingleClickGizmo::OnClicked

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 54 · function

```
void USimpleSingleClickGizmo::OnClicked(const FInputDeviceRay & ClickPos)
```

Передаёт управление OnClick.Broadcast с аргументами *this, ClickPos. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает OnClick.Broadcast(*this, ClickPos)
```

<a id="sym-1444181"></a>

## USimpleSingleClickGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 59 · function

```
FInputRayHit USimpleSingleClickGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 59–67

```
61 Объявляет — FInputRayHit GizmoHit;
62 Если (HitTarget)
64   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
66 Возвращает GizmoHit
```

<a id="sym-1444182"></a>

## USimpleSingleClickGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 69 · function

```
void USimpleSingleClickGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление HitTarget->UpdateHoverState с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает HitTarget->UpdateHoverState(true)
```

<a id="sym-1444183"></a>

## USimpleSingleClickGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 74 · function

```
bool USimpleSingleClickGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–77

```
76 Возвращает true
```

<a id="sym-1444184"></a>

## USimpleSingleClickGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/SimpleSingleClickGizmo.cpp, строка 79 · function

```
void USimpleSingleClickGizmo::OnEndHover()
```

Передаёт управление HitTarget->UpdateHoverState с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает HitTarget->UpdateHoverState(false)
```

<a id="sym-1444185"></a>

## UCombinedTransformGizmoContextObject::RegisterGizmosWithManager

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 27 · function

```
void UCombinedTransformGizmoContextObject::RegisterGizmosWithManager(UInteractiveToolManager * ToolManager)
```

AST · строки 27–78

```
29 Если (ensure(!bDefaultGizmosRegistered) == false)
31   Завершает вызов без значения
34 Объявляет — UInteractiveGizmoManager* GizmoManager = ToolManager->GetPairedGizmoManager();
35 Вызывает ToolManager->GetContextObjectStore()->AddContextObject(this)
37 Объявляет — UAxisPositionGizmoBuilder* AxisTranslationBuilder = NewObject<UAxisPositionGizmoBuilder>();
38 Вызывает GizmoManager->RegisterGizmoType(DefaultAxisPositionBuilderIdentifier, AxisTranslationBuilder)
40 Объявляет — UPlanePositionGizmoBuilder* PlaneTranslationBuilder = NewObject<UPlanePositionGizmoBuilder>();
41 Вызывает GizmoManager->RegisterGizmoType(DefaultPlanePositionBuilderIdentifier, PlaneTranslationBuilder)
43 Объявляет — UAxisAngleGizmoBuilder* AxisRotationBuilder = NewObject<UAxisAngleGizmoBuilder>();
44 Вызывает GizmoManager->RegisterGizmoType(DefaultAxisAngleBuilderIdentifier, AxisRotationBuilder)
46 Объявляет — UCombinedTransformGizmoBuilder* TransformBuilder = NewObject<UCombinedTransformGizmoBuilder>();
47 Записывает в TransformBuilder->AxisPositionBuilderIdentifier значение DefaultAxisPositionBuilderIdentifier
48 Записывает в TransformBuilder->PlanePositionBuilderIdentifier значение DefaultPlanePositionBuilderIdentifier
49 Записывает в TransformBuilder->AxisAngleBuilderIdentifier значение DefaultAxisAngleBuilderIdentifier
50 Вызывает GizmoManager->RegisterGizmoType(DefaultThreeAxisTransformBuilderIdentifier, TransformBuilder)
52 Объявляет — UGizmoViewContext* GizmoViewContext = ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
53 Если (!GizmoViewContext)
55   Записывает в GizmoViewContext значение NewObject<UGizmoViewContext>()
56   Вызывает ToolManager->GetContextObjectStore()->AddContextObject(GizmoViewContext)
59 Записывает в GizmoActorBuilder значение MakeShared<FCombinedTransformGizmoActorFactory>(GizmoViewContext)
61 Объявляет — UCombinedTransformGizmoBuilder* CustomThreeAxisBuilder = NewObject<UCombinedTransformGizmoBuilder>();
62 Записывает в CustomThreeAxisBuilder->AxisPositionBuilderIdentifier значение DefaultAxisPositionBuilderIdentifier
63 Записывает в CustomThreeAxisBuilder->PlanePositionBuilderIdentifier значение DefaultPlanePositionBuilderIdentifier
64 Записывает в CustomThreeAxisBuilder->AxisAngleBuilderIdentifier значение DefaultAxisAngleBuilderIdentifier
65 Записывает в CustomThreeAxisBuilder->GizmoActorBuilder значение GizmoActorBuilder
66 Вызывает GizmoManager->RegisterGizmoType(CustomThreeAxisTransformBuilderIdentifier, CustomThreeAxisBuilder)
68 Объявляет — URepositionableTransformGizmoBuilder* CustomRepositionableThreeAxisBuilder = NewObject<URepositionableTransformGizmoBuilder>();
69 Записывает в CustomRepositionableThreeAxisBuilder->AxisPositionBuilderIdentifier значение DefaultAxisPositionBuilderIdentifier
70 Записывает в CustomRepositionableThreeAxisBuilder->PlanePositionBuilderIdentifier значение DefaultPlanePositionBuilderIdentifier
71 Записывает в CustomRepositionableThreeAxisBuilder->AxisAngleBuilderIdentifier значение DefaultAxisAngleBuilderIdentifier
72 Записывает в CustomRepositionableThreeAxisBuilder->GizmoActorBuilder значение GizmoActorBuilder
73 Вызывает GizmoManager->RegisterGizmoType(CustomRepositionableThreeAxisTransformBuilderIdentifier, CustomRepositionableThreeAxisBuilder)
75 Записывает в bDefaultGizmosRegistered значение true
```

<a id="sym-1444186"></a>

## UCombinedTransformGizmoContextObject::DeregisterGizmosWithManager

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 80 · function

```
void UCombinedTransformGizmoContextObject::DeregisterGizmosWithManager(UInteractiveToolManager * ToolManager)
```

AST · строки 80–93

```
82 Объявляет — UInteractiveGizmoManager* GizmoManager = ToolManager->GetPairedGizmoManager();
83 Вызывает ToolManager->GetContextObjectStore()->RemoveContextObject(this)
85 Вызывает ensure(bDefaultGizmosRegistered)
86 Вызывает GizmoManager->DeregisterGizmoType(DefaultAxisPositionBuilderIdentifier)
87 Вызывает GizmoManager->DeregisterGizmoType(DefaultPlanePositionBuilderIdentifier)
88 Вызывает GizmoManager->DeregisterGizmoType(DefaultAxisAngleBuilderIdentifier)
89 Вызывает GizmoManager->DeregisterGizmoType(DefaultThreeAxisTransformBuilderIdentifier)
90 Вызывает GizmoManager->DeregisterGizmoType(CustomThreeAxisTransformBuilderIdentifier)
91 Вызывает GizmoManager->DeregisterGizmoType(CustomRepositionableThreeAxisTransformBuilderIdentifier)
92 Записывает в bDefaultGizmosRegistered значение false
```

<a id="sym-1444187"></a>

## UE::TransformGizmoUtil::RegisterTransformGizmoContextObject

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 98 · function

```
bool UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 98–119

```
100 Если (ensure(ToolsContext))
102   Объявляет — UCombinedTransformGizmoContextObject* Found = ToolsContext->ContextObjectStore->FindContext<UCombinedTransformGizmoContextObject>();
103   Если (Found == nullptr)
105     Объявляет — UCombinedTransformGizmoContextObject* GizmoHelper = NewObject<UCombinedTransformGizmoContextObject>(ToolsContext->ToolManager);
106     Если (ensure(GizmoHelper))
108       Вызывает GizmoHelper->RegisterGizmosWithManager(ToolsContext->ToolManager)
109       Возвращает true
111     Иначе
113       Возвращает false
116   Возвращает true
118 Возвращает false
```

<a id="sym-1444188"></a>

## UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 122 · function

```
bool UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(UInteractiveToolsContext * ToolsContext)
```

Границы Ctags · строки 122–135

```
124 Если (ensure(ToolsContext))
126   Объявляет — UCombinedTransformGizmoContextObject* Found = ToolsContext->ContextObjectStore->FindContext<UCombinedTransformGizmoContextObject>();
127   Если (Found != nullptr)
129     Вызывает Found->DeregisterGizmosWithManager(ToolsContext->ToolManager)
130     Вызывает ToolsContext->ContextObjectStore->RemoveContextObject(Found)
132   Возвращает true
134 Возвращает false
```

<a id="sym-1444189"></a>

## UCombinedTransformGizmoContextObject::Create3AxisTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 139 · function

```
UCombinedTransformGizmo * UCombinedTransformGizmoContextObject::Create3AxisTransformGizmo(UInteractiveGizmoManager * GizmoManager,void * Owner,const FString & InstanceIdentifier)
```

AST · строки 139–152

```
141 Если (ensure(bDefaultGizmosRegistered))
143   Объявляет — UInteractiveGizmo* NewGizmo = GizmoManager->CreateGizmo(DefaultThreeAxisTransformBuilderIdentifier, InstanceIdentifier, Owner);
144   Объявляет — UCombinedTransformGizmo* CastGizmo = Cast<UCombinedTransformGizmo>(NewGizmo);
145   Если (ensure(CastGizmo))
147     Вызывает OnGizmoCreated.Broadcast(CastGizmo)
149   Возвращает CastGizmo
151 Возвращает nullptr
```

<a id="sym-1444190"></a>

## UE::TransformGizmoUtil::Create3AxisTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 153 · function

```
UCombinedTransformGizmo * UE::TransformGizmoUtil::Create3AxisTransformGizmo(UInteractiveGizmoManager * GizmoManager,void * Owner,const FString & InstanceIdentifier)
```

Границы Ctags · строки 153–164

```
155 Если (ensure(GizmoManager))
157   Объявляет — UCombinedTransformGizmoContextObject* UseThis = GizmoManager->GetContextObjectStore()->FindContext<UCombinedTransformGizmoContextObject>();
158   Если (ensure(UseThis))
160     Возвращает UseThis->Create3AxisTransformGizmo(GizmoManager, Owner, InstanceIdentifier)
163 Возвращает nullptr
```

<a id="sym-1444191"></a>

## UE::TransformGizmoUtil::Create3AxisTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 165 · function

```
UCombinedTransformGizmo * UE::TransformGizmoUtil::Create3AxisTransformGizmo(UInteractiveToolManager * ToolManager,void * Owner,const FString & InstanceIdentifier)
```

Границы Ctags · строки 165–172

```
167 Если (ensure(ToolManager))
169   Возвращает Create3AxisTransformGizmo(ToolManager->GetPairedGizmoManager(), Owner, InstanceIdentifier)
171 Возвращает nullptr
```

<a id="sym-1444192"></a>

## UCombinedTransformGizmoContextObject::CreateCustomTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 174 · function

```
UCombinedTransformGizmo * UCombinedTransformGizmoContextObject::CreateCustomTransformGizmo(UInteractiveGizmoManager * GizmoManager,ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

AST · строки 174–188

```
176 Если (ensure(bDefaultGizmosRegistered))
178   Записывает в GizmoActorBuilder->EnableElements значение Elements
179   Объявляет — UInteractiveGizmo* NewGizmo = GizmoManager->CreateGizmo(CustomThreeAxisTransformBuilderIdentifier, InstanceIdentifier, Owner);
180   Объявляет — UCombinedTransformGizmo* CastGizmo = Cast<UCombinedTransformGizmo>(NewGizmo);
181   Если (ensure(CastGizmo))
183     Вызывает OnGizmoCreated.Broadcast(CastGizmo)
185   Возвращает CastGizmo
187 Возвращает nullptr
```

<a id="sym-1444193"></a>

## UE::TransformGizmoUtil::CreateCustomTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 189 · function

```
UCombinedTransformGizmo * UE::TransformGizmoUtil::CreateCustomTransformGizmo(UInteractiveGizmoManager * GizmoManager,ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

Границы Ctags · строки 189–200

```
191 Если (ensure(GizmoManager))
193   Объявляет — UCombinedTransformGizmoContextObject* UseThis = GizmoManager->GetContextObjectStore()->FindContext<UCombinedTransformGizmoContextObject>();
194   Если (ensure(UseThis))
196     Возвращает UseThis->CreateCustomTransformGizmo(GizmoManager, Elements, Owner, InstanceIdentifier)
199 Возвращает nullptr
```

<a id="sym-1444194"></a>

## UE::TransformGizmoUtil::CreateCustomTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 201 · function

```
UCombinedTransformGizmo * UE::TransformGizmoUtil::CreateCustomTransformGizmo(UInteractiveToolManager * ToolManager,ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

Границы Ctags · строки 201–208

```
203 Если (ensure(ToolManager))
205   Возвращает CreateCustomTransformGizmo(ToolManager->GetPairedGizmoManager(), Elements, Owner, InstanceIdentifier)
207 Возвращает nullptr
```

<a id="sym-1444195"></a>

## UCombinedTransformGizmoContextObject::CreateCustomRepositionableTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 211 · function

```
UCombinedTransformGizmo * UCombinedTransformGizmoContextObject::CreateCustomRepositionableTransformGizmo(UInteractiveGizmoManager * GizmoManager,ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

AST · строки 211–226

```
213 Если (ensure(bDefaultGizmosRegistered))
215   Записывает в GizmoActorBuilder->EnableElements значение Elements
216   Объявляет — UInteractiveGizmo* NewGizmo = GizmoManager->CreateGizmo(CustomRepositionableThreeAxisTransformBuilderIdentifier, InstanceIdentifier, Owner);
217   Вызывает ensure(NewGizmo)
218   Объявляет — UCombinedTransformGizmo* CastGizmo = Cast<UCombinedTransformGizmo>(NewGizmo);
219   Если (ensure(CastGizmo))
221     Вызывает OnGizmoCreated.Broadcast(CastGizmo)
223   Возвращает CastGizmo
225 Возвращает nullptr
```

<a id="sym-1444196"></a>

## UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 227 · function

```
UCombinedTransformGizmo * UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(UInteractiveGizmoManager * GizmoManager,ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

Границы Ctags · строки 227–238

```
229 Если (ensure(GizmoManager))
231   Объявляет — UCombinedTransformGizmoContextObject* UseThis = GizmoManager->GetContextObjectStore()->FindContext<UCombinedTransformGizmoContextObject>();
232   Если (ensure(UseThis))
234     Возвращает UseThis->CreateCustomRepositionableTransformGizmo(GizmoManager, Elements, Owner, InstanceIdentifier)
237 Возвращает nullptr
```

<a id="sym-1444197"></a>

## UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformGizmoUtil.cpp, строка 239 · function

```
UCombinedTransformGizmo * UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(UInteractiveToolManager * ToolManager,ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

Границы Ctags · строки 239–246

```
241 Если (ensure(ToolManager))
243   Возвращает CreateCustomRepositionableTransformGizmo(ToolManager->GetPairedGizmoManager(), Elements, Owner, InstanceIdentifier)
245 Возвращает nullptr
```

<a id="sym-1444198"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInteractiveToolsTransformProxy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1444199"></a>

## UTransformProxy::AddComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 13 · function

```
void UTransformProxy::AddComponent(USceneComponent * Component,bool bModifyComponentOnTransform)
```

AST · строки 13–34

```
15 Вызывает check(Component)
17 Объявляет — FRelativeObject& NewObj = Objects.Emplace_GetRef();
18 Записывает в NewObj.Component значение Component
19 Записывает в NewObj.bModifyComponentOnTransform значение bModifyComponentOnTransform
20 Записывает в NewObj.GetTransformFunc значение [Component]() { return Component->GetComponentToWorld(); }
21 Записывает в NewObj.SetTransformFunc значение [Component](FTransform NewTransform) { Component->SetWorldTransform(NewTransform); // mimic behavior in USceneComponent::PostEditChangeProperty that is triggered by updating the scale3 in the transform details panel. // otherwise changes in the sign of the scale will result rendering artifacts Component->InvalidateLightingCacheDetailed(true, false); }
28 Записывает в NewObj.UserDefinedIndex значение 0
29 Записывает в NewObj.StartTransform значение NewObj.GetTransformFunc()
30 Записывает в NewObj.RelativeTransform значение FTransform::Identity
32 Вызывает UpdateSharedTransform()
33 Вызывает OnPivotChanged.Broadcast(this, SharedTransform)
```

<a id="sym-1444200"></a>

## UTransformProxy::AddComponent::__anon7bf700a00102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 20 · function

```
UTransformProxy::AddComponent::__anon7bf700a00102()
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [Component]
20 Возвращает Component->GetComponentToWorld()
```

<a id="sym-1444201"></a>

## UTransformProxy::AddComponent::__anon7bf700a00202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 22 · function

```
UTransformProxy::AddComponent::__anon7bf700a00202(FTransform NewTransform)
```

Лямбда AST · строки 22–27

```
21 Захват лямбды — [Component]
23 Вызывает Component->SetWorldTransform(NewTransform)
26 Вызывает Component->InvalidateLightingCacheDetailed(true, false)
```

<a id="sym-1444202"></a>

## UTransformProxy::AddComponentCustom

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 36 · function

```
void UTransformProxy::AddComponentCustom(USceneComponent * Component,TUniqueFunction<FTransform (void)> GetTransformFunc,TUniqueFunction<void (const FTransform &)> SetTransformFunc,int64 UserDefinedIndex,bool bModifyComponentOnTransform)
```

AST · строки 36–56

```
43 Вызывает check(Component)
45 Объявляет — FRelativeObject& NewObj = Objects.Emplace_GetRef();
46 Записывает в NewObj.Component значение Component
47 Записывает в NewObj.bModifyComponentOnTransform значение bModifyComponentOnTransform
48 Записывает в NewObj.GetTransformFunc значение MoveTemp(GetTransformFunc)
49 Записывает в NewObj.SetTransformFunc значение MoveTemp(SetTransformFunc)
50 Записывает в NewObj.UserDefinedIndex значение UserDefinedIndex
51 Записывает в NewObj.StartTransform значение NewObj.GetTransformFunc()
52 Записывает в NewObj.RelativeTransform значение FTransform::Identity
54 Вызывает UpdateSharedTransform()
55 Вызывает OnPivotChanged.Broadcast(this, SharedTransform)
```

<a id="sym-1444203"></a>

## UTransformProxy::GetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 60 · function

```
FTransform UTransformProxy::GetTransform() const
```

AST · строки 60–63

```
62 Возвращает SharedTransform
```

<a id="sym-1444204"></a>

## UTransformProxy::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 65 · function

```
void UTransformProxy::SetTransform(const FTransform & TransformIn)
```

AST · строки 65–79

```
67 Записывает в SharedTransform значение TransformIn
69 Если (bSetPivotMode)
71   Вызывает UpdateObjectTransforms()
72   Вызывает OnPivotChanged.Broadcast(this, SharedTransform)
74 Иначе
76   Вызывает UpdateObjects()
77   Вызывает OnTransformChanged.Broadcast(this, SharedTransform)
```

<a id="sym-1444205"></a>

## UTransformProxy::BeginTransformEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 82 · function

```
void UTransformProxy::BeginTransformEditSequence()
```

Передаёт управление OnBeginTransformEdit.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает OnBeginTransformEdit.Broadcast(this)
```

<a id="sym-1444206"></a>

## UTransformProxy::EndTransformEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 87 · function

```
void UTransformProxy::EndTransformEditSequence()
```

Передаёт управление OnEndTransformEdit.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает OnEndTransformEdit.Broadcast(this)
```

<a id="sym-1444207"></a>

## UTransformProxy::BeginPivotEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 92 · function

```
void UTransformProxy::BeginPivotEditSequence()
```

Передаёт управление OnBeginPivotEdit.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает OnBeginPivotEdit.Broadcast(this)
```

<a id="sym-1444208"></a>

## UTransformProxy::EndPivotEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 97 · function

```
void UTransformProxy::EndPivotEditSequence()
```

Передаёт управление OnEndPivotEdit.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает OnEndPivotEdit.Broadcast(this)
```

<a id="sym-1444209"></a>

## UTransformProxy::UpdateObjects

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 104 · function

```
void UTransformProxy::UpdateObjects()
```

AST · строки 104–138

```
106 Перебор — for (FRelativeObject& Obj : Objects)
108   Объявляет — FTransform CombinedTransform;
109   Если (bRotatePerObject && Objects.Num() > 1)
116     Записывает в CombinedTransform значение Obj.StartTransform
118     Вызывает CombinedTransform.AddToTranslation(SharedTransform.GetTranslation() - InitialSharedTransform.GetTranslation())
119     Вызывает CombinedTransform.ConcatenateRotation(InitialSharedTransform.GetRotation().Inverse())
120     Вызывает CombinedTransform.ConcatenateRotation(SharedTransform.GetRotation())
121     Вызывает CombinedTransform.SetScale3D(CombinedTransform.GetScale3D() * SharedTransform.GetScale3D() / InitialSharedTransform.GetScale3D())
123   Иначе
125     Вызывает FTransform::Multiply(&CombinedTransform, &Obj.RelativeTransform, &SharedTransform)
128   Если (Obj.Component.IsValid())
130     Если (Obj.bModifyComponentOnTransform)
132       Вызывает Obj.Component->Modify()
135     Вызывает Obj.SetTransformFunc(CombinedTransform)
```

<a id="sym-1444210"></a>

## UTransformProxy::UpdateSharedTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 143 · function

```
void UTransformProxy::UpdateSharedTransform()
```

AST · строки 143–174

```
145 Если (Objects.Num() == 0)
147   Записывает в SharedTransform значение FTransform::Identity
149 Иначе
149   Если (Objects.Num() == 1)
151     Записывает в SharedTransform значение Objects[0].StartTransform
153     Записывает в Objects[0].RelativeTransform значение FTransform::Identity
155   Иначе
157     Объявляет — FVector Origin = FVector::ZeroVector;
158     Перебор — for (const FRelativeObject& Obj : Objects)
160       Обновляет Origin операцией += с Obj.StartTransform.GetLocation()
162     Обновляет Origin операцией /= с (float)Objects.Num()
164     Записывает в SharedTransform значение FTransform(Origin)
166     Перебор — for (FRelativeObject& Obj : Objects)
168       Записывает в Obj.RelativeTransform значение Obj.StartTransform
169       Вызывает Obj.RelativeTransform.SetToRelativeTransform(SharedTransform)
173 Записывает в InitialSharedTransform значение SharedTransform
```

<a id="sym-1444211"></a>

## UTransformProxy::UpdateObjectTransforms

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 178 · function

```
void UTransformProxy::UpdateObjectTransforms()
```

AST · строки 178–191

```
180 Перебор — for (FRelativeObject& Obj : Objects)
182   Если (Obj.Component != nullptr)
184     Записывает в Obj.StartTransform значение Obj.GetTransformFunc()
186   Записывает в Obj.RelativeTransform значение Obj.StartTransform
187   Вызывает Obj.RelativeTransform.SetToRelativeTransform(SharedTransform)
190 Записывает в InitialSharedTransform значение SharedTransform
```

<a id="sym-1444212"></a>

## FTransformProxyChange::Apply

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 197 · function

```
void FTransformProxyChange::Apply(UObject * Object)
```

AST · строки 197–206

```
199 Объявляет — UTransformProxy* Proxy = CastChecked<UTransformProxy>(Object);
201 Объявляет — bool bSavedSetPivotMode = Proxy->bSetPivotMode;
202 Записывает в Proxy->bSetPivotMode значение bSetPivotMode
203 Вызывает Proxy->SetTransform(To)
204 Вызывает Proxy->OnTransformChangedUndoRedo.Broadcast(Proxy, To)
205 Записывает в Proxy->bSetPivotMode значение bSavedSetPivotMode
```

<a id="sym-1444213"></a>

## FTransformProxyChange::Revert

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 208 · function

```
void FTransformProxyChange::Revert(UObject * Object)
```

AST · строки 208–217

```
210 Объявляет — UTransformProxy* Proxy = CastChecked<UTransformProxy>(Object);
212 Объявляет — bool bSavedSetPivotMode = Proxy->bSetPivotMode;
213 Записывает в Proxy->bSetPivotMode значение bSetPivotMode
214 Вызывает Proxy->SetTransform(From)
215 Вызывает Proxy->OnTransformChangedUndoRedo.Broadcast(Proxy, From)
216 Записывает в Proxy->bSetPivotMode значение bSavedSetPivotMode
```

<a id="sym-1444214"></a>

## FTransformProxyChangeSource::BeginChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 220 · function

```
void FTransformProxyChangeSource::BeginChange()
```

AST · строки 220–239

```
222 Если (Proxy.IsValid())
224   Вызывает ensureMsgf(!ActiveChange, TEXT("FTransformProxyChangeSource: BeginChange called without finishing previous change via EndChange."))
226   Записывает в ActiveChange значение MakeUnique<FTransformProxyChange>()
227   Записывает в ActiveChange->From значение Proxy->GetTransform()
228   Записывает в ActiveChange->bSetPivotMode значение bOverrideSetPivotMode ? true : Proxy->bSetPivotMode
230   Если (ActiveChange->bSetPivotMode)
232     Вызывает Proxy->BeginPivotEditSequence()
234   Иначе
236     Вызывает Proxy->BeginTransformEditSequence()
```

<a id="sym-1444215"></a>

## FTransformProxyChangeSource::EndChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 241 · function

```
TUniquePtr<FToolCommandChange> FTransformProxyChangeSource::EndChange()
```

AST · строки 241–272

```
243 Если (Proxy.IsValid())
245   Если (!ensureMsgf(ActiveChange, TEXT("FTransformProxyChangeSource: EndChange called without a pending change.")))
249     Возвращает TUniquePtr<FToolCommandChange>()
252   Если (ActiveChange->bSetPivotMode)
254     Вызывает Proxy->EndPivotEditSequence()
256   Иначе
258     Вызывает Proxy->EndTransformEditSequence()
261   Если (!ActiveChange)
265     Вызывает UE_LOGF(LogInteractiveToolsTransformProxy, Error, "FTransformProxyChangeSource: Re-entrant EndChange invalidated ActiveChange. Did you delete a gizmo on EndPivotEditSequence/EndTransformEditSequence?")
266     Возвращает TUniquePtr<FToolCommandChange>()
268   Записывает в ActiveChange->To значение Proxy->GetTransform()
269   Возвращает MoveTemp(ActiveChange)
271 Возвращает TUniquePtr<FToolCommandChange>()
```

<a id="sym-1444216"></a>

## FTransformProxyChangeSource::CancelChange

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 274 · function

```
void FTransformProxyChangeSource::CancelChange()
```

AST · строки 274–289

```
276 Если (Proxy.IsValid() && ensureMsgf(ActiveChange, TEXT("FTransformProxyChangeSource: CancelChange called without a pending change.")))
278   Если (ActiveChange->bSetPivotMode)
280     Вызывает Proxy->EndPivotEditSequence()
282   Иначе
284     Вызывает Proxy->EndTransformEditSequence()
287   Вызывает ActiveChange.Reset()
```

<a id="sym-1444217"></a>

## FTransformProxyChangeSource::GetChangeTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 291 · function

```
UObject * FTransformProxyChangeSource::GetChangeTarget()
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает Proxy.Get()
```

<a id="sym-1444218"></a>

## FTransformProxyChangeSource::GetChangeDescription

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformProxy.cpp, строка 296 · function

```
FText FTransformProxyChangeSource::GetChangeDescription()
```

Возвращает результат LOCTEXT с аргументами "FTransformProxyChangeDescription", "TransformProxyChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает LOCTEXT("FTransformProxyChangeDescription", "TransformProxyChange")
```

<a id="sym-1444219"></a>

## UGizmoComponentWorldTransformSource::GetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 10 · function

```
FTransform UGizmoComponentWorldTransformSource::GetTransform() const
```

Возвращает результат Component->GetComponentToWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Component->GetComponentToWorld()
```

<a id="sym-1444220"></a>

## UGizmoComponentWorldTransformSource::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 15 · function

```
void UGizmoComponentWorldTransformSource::SetTransform(const FTransform & NewTransform)
```

AST · строки 15–23

```
17 Если (bModifyComponentOnTransform)
19   Вызывает Component->Modify()
21 Вызывает Component->SetWorldTransform(NewTransform)
22 Вызывает OnTransformChanged.Broadcast(this)
```

<a id="sym-1444221"></a>

## UGizmoScaledTransformSource::GetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 26 · function

```
FTransform UGizmoScaledTransformSource::GetTransform() const
```

AST · строки 26–33

```
29 Объявляет — FTransform Transform = ChildTransformSource->GetTransform();
30 Объявляет — FVector ExternalScale = ScaleProvider.GetScale();
31 Вызывает Transform.SetScale3D(ExternalScale)
32 Возвращает Transform
```

<a id="sym-1444222"></a>

## UGizmoScaledTransformSource::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 35 · function

```
void UGizmoScaledTransformSource::SetTransform(const FTransform & NewTransform)
```

AST · строки 35–47

```
38 Объявляет — FVector ExternalScale = NewTransform.GetScale3D();
39 Вызывает ScaleProvider.SetScale(ExternalScale)
42 Объявляет — FTransform Unscaled(NewTransform);
43 Вызывает Unscaled.SetScale3D(FVector::OneVector)
44 Вызывает ChildTransformSource->SetTransform(Unscaled)
46 Вызывает OnTransformChanged.Broadcast(this)
```

<a id="sym-1444223"></a>

## UGizmoTransformProxyTransformSource::GetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 52 · function

```
FTransform UGizmoTransformProxyTransformSource::GetTransform() const
```

Возвращает результат Proxy->GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Proxy->GetTransform()
```

<a id="sym-1444224"></a>

## UGizmoTransformProxyTransformSource::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 57 · function

```
void UGizmoTransformProxyTransformSource::SetTransform(const FTransform & NewTransform)
```

AST · строки 57–80

```
59 Если (bOverrideSetPivotMode)
61   Объявляет — bool bProxySetPivotOriginal = Proxy->bSetPivotMode;
62   Записывает в Proxy->bSetPivotMode значение true
63   Вызывает Proxy->SetTransform(NewTransform)
64   Записывает в Proxy->bSetPivotMode значение bProxySetPivotOriginal
66   Вызывает OnPivotChanged.Broadcast(this)
68 Иначе
70   Вызывает Proxy->SetTransform(NewTransform)
71   Если (Proxy->bSetPivotMode)
73     Вызывает OnPivotChanged.Broadcast(this)
75   Иначе
77     Вызывает OnTransformChanged.Broadcast(this)
```

<a id="sym-1444225"></a>

## UGizmoScaledAndUnscaledTransformSources::GetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 82 · function

```
FTransform UGizmoScaledAndUnscaledTransformSources::GetTransform() const
```

Возвращает результат ScaledTransformSource->GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ScaledTransformSource->GetTransform()
```

<a id="sym-1444226"></a>

## UGizmoScaledAndUnscaledTransformSources::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSources.cpp, строка 87 · function

```
void UGizmoScaledAndUnscaledTransformSources::SetTransform(const FTransform & NewTransform)
```

AST · строки 87–102

```
89 Если (UnscaledTransformSource)
91   Объявляет — FTransform Unscaled(NewTransform);
95   Вызывает Unscaled.SetScale3D(UnscaledTransformSource->GetTransform().GetScale3D())
96   Вызывает UnscaledTransformSource->SetTransform(Unscaled)
99 Вызывает ScaledTransformSource->SetTransform(NewTransform)
101 Вызывает OnTransformChanged.Broadcast(this)
```

<a id="sym-1444227"></a>

## UE::GizmoUtil::GetRotatedBasisTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSubGizmoUtil.cpp, строка 15 · function

```
FTransform UE::GizmoUtil::GetRotatedBasisTransform(const FTransform & TransformIn,EAxis::Type AxisToBeX)
```

Границы Ctags · строки 15–36

```
17 Объявляет — FTransform Result = TransformIn;
18 Если (AxisToBeX == EAxis::Y)
20   Объявляет — FQuat RotationQuat(FMatrix(FVector::YAxisVector, FVector::ZAxisVector, FVector::XAxisVector, FVector::ZeroVector));
21   Записывает в Result значение TransformIn * RotationQuat
24 Иначе
24   Если (AxisToBeX == EAxis::Z)
26     Объявляет — FQuat RotationQuat(FMatrix(FVector::ZAxisVector, FVector::XAxisVector, FVector::YAxisVector, FVector::ZeroVector));
27     Записывает в Result значение TransformIn * RotationQuat
30 Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
32   Вызывает Result.Mirror(EAxis::Y, EAxis::None)
35 Возвращает Result
```

<a id="sym-1444228"></a>

## UE::GizmoUtil::InitializeSubGizmoElementsWithMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/TransformSubGizmoUtil.cpp, строка 38 · function

```
void UE::GizmoUtil::InitializeSubGizmoElementsWithMesh(const FInitMeshSubGizmoParams & Params,TArray<TPair<ETransformGizmoSubElements,UViewAdjustedStaticMeshGizmoComponent * >> * ComponentsOut)
```

Границы Ctags · строки 38–96

```
41 Если (!ensure(Params.ParentGizmo && Params.Mesh))
43   Завершает вызов без значения
46 Объявляет — ACombinedTransformGizmoActor* GizmoActor = Params.ParentGizmo->GetGizmoActor();
47 Объявляет — UGizmoViewContext* GizmoViewContext = GetGizmoViewContext(Params.ParentGizmo->GetGizmoManager());
49 Если (!ensure(GizmoActor && GizmoViewContext))
51   Завершает вызов без значения
55 Перебор — for (ETransformGizmoSubElements Element : MakeFlagsRange(Params.Elements))
57   Объявляет — EAxis::Type ElementAxis = ToAxis(Element);
58   Объявляет — FLinearColor Color = ElementAxis == EAxis::None ? FLinearColor::Black : UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis);
61   Объявляет — UViewAdjustedStaticMeshGizmoComponent* Component = UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent( Params.Mesh, GizmoViewContext, GizmoActor, Color);
65   Вызывает Params.ParentGizmo->SetSubGizmoComponent(Element, Component, FTransform::Identity)
68   Вызывает Component->SetRelativeTransform( Params.bRotateTransformBasisBasedOnElement ? GetRotatedBasisTransform(Params.ComponentToGizmo, ElementAxis) : Params.ComponentToGizmo)
72   Вызывает UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster( Component, GizmoActor->GetRootComponent(), Params.bMirrorBasedOnOctant)
75   Если (Params.SubstituteInteractionMesh)
77     Объявляет — UViewAdjustedStaticMeshGizmoComponent* SubstituteComponent = nullptr;
79     Записывает в SubstituteComponent значение UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent( Params.SubstituteInteractionMesh, GizmoViewContext, Component, Color, // No need for hover material false)
84     Вызывает Component->SetSubstituteInteractionComponent(SubstituteComponent, Params.SubstituteMeshToComponent)
86     Вызывает SubstituteComponent->SetRelativeTransform(Params.SubstituteMeshToComponent)
87     Вызывает UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster( SubstituteComponent, GizmoActor->GetRootComponent(), Params.bMirrorBasedOnOctant)
91   Если (ComponentsOut)
93     Вызывает ComponentsOut->Emplace(Element, Component)
```

<a id="sym-1444229"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshSceneProxyDesc::FViewAdjustedStaticMeshSceneProxyDesc

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 25 · function

```
ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshSceneProxyDesc::FViewAdjustedStaticMeshSceneProxyDesc(const UViewAdjustedStaticMeshGizmoComponent * Component)
```

AST · строки 25–28

```
26 Инициализирует — : FStaticMeshSceneProxyDesc(Component)
27 Пустое тело функции.
```

<a id="sym-1444230"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshSceneProxyDesc::GetUsedMaterials

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 30 · function

```
void ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

AST · строки 30–40

```
32 Вызывает FStaticMeshSceneProxyDesc::GetUsedMaterials(OutMaterials)
33 Если (UViewAdjustedStaticMeshGizmoComponent* CastComponent = Cast<UViewAdjustedStaticMeshGizmoComponent>(Component))
35   Если (UMaterialInterface* HoverMaterial = CastComponent->GetHoverOverrideMaterial())
37     Вызывает OutMaterials.Add(HoverMaterial)
```

<a id="sym-1444231"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::FViewAdjustedStaticMeshGizmoComponentProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 46 · function

```
ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::FViewAdjustedStaticMeshGizmoComponentProxy(UViewAdjustedStaticMeshGizmoComponent * Component)
```

AST · строки 46–54

```
47 Инициализирует — : FStaticMeshSceneProxy(FViewAdjustedStaticMeshSceneProxyDesc(Component), false) , TransformAdjuster(Component->GetTransformAdjuster()) , HoverOverrideMaterial(Component->GetHoverOverrideMaterial()) , bHovered(Component->IsBeingHovered()) , bHiddenByInteraction(Component->IsHiddenByInteraction()) , RenderVisibilityFunc(Component->GetRenderVisibilityFunction())
53 Пустое тело функции.
```

<a id="sym-1444232"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::SetIsHovered

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 56 · function

```
void ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::SetIsHovered(bool bHoveredIn)
```

Выполняет присваивание bHovered из bHoveredIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в bHovered значение bHoveredIn
```

<a id="sym-1444233"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::SetIsHiddenByInteraction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 61 · function

```
void ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::SetIsHiddenByInteraction(bool bIsHidden)
```

Выполняет присваивание bHiddenByInteraction из bIsHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в bHiddenByInteraction значение bIsHidden
```

<a id="sym-1444234"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::SetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 66 · function

```
void ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::SetTransformAdjuster(TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> TransformAdjusterIn)
```

Выполняет присваивание TransformAdjuster из TransformAdjusterIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в TransformAdjuster значение TransformAdjusterIn
```

<a id="sym-1444235"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::GetDynamicMeshElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 71 · function

```
void ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 71–219

```
74 Если (bHiddenByInteraction)
76   Завершает вызов без значения
81 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
83   Объявляет — const FSceneView* View = Views[ViewIndex];
85   Если (!(IsShown(View) && (VisibilityMap & (1 << ViewIndex))))
87     Переходит к следующей итерации — continue;
91   Объявляет — const TUniformBuffer<FPrimitiveUniformShaderParameters>* AdjustedTransformBuffer = nullptr;
92   Объявляет — bool bAdjustedTransformDeterminantIsNegative = IsLocalToWorldDeterminantNegative();
93   Если (TransformAdjuster.IsValid())
95     Объявляет — UE::GizmoRenderingUtil::FSceneViewWrapper WrappedView(*View);
97     Объявляет — FTransform NewTransform = TransformAdjuster->GetAdjustedComponentToWorld_RenderThread( WrappedView, FTransform(GetLocalToWorld()));
100     Если (RenderVisibilityFunc && !RenderVisibilityFunc(WrappedView, NewTransform))
102       Переходит к следующей итерации — continue;
105     Объявляет — FMatrix NewTransformMatrix = NewTransform.ToMatrixWithScale();
106     Записывает в bAdjustedTransformDeterminantIsNegative значение (NewTransformMatrix.Determinant() < 0)
108     Объявляет — const FBoxSphereBounds3d& OriginalLocalBounds = GetLocalBounds();
111     Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
112     Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), NewTransformMatrix, NewTransformMatrix, GetLocalBounds().TransformBy(NewTransformMatrix), GetLocalBounds(), /*bReceivesDecals*/ true, /*bHasPrecomputedVolumetricLightmap*/ false, AlwaysHasVelocity())
118     Записывает в AdjustedTransformBuffer значение &DynamicPrimitiveUniformBuffer.UniformBuffer
120   Иначе
123     Если (RenderVisibilityFunc && !RenderVisibilityFunc(UE::GizmoRenderingUtil::FSceneViewWrapper(*View), FTransform(GetLocalToWorld())))
125       Переходит к следующей итерации — continue;
129   Объявляет — FLODMask LODMask = GetLODMask(View);
131   Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODResources.Num(); LODIndex++)
133     Если (!(LODMask.ContainsLOD(LODIndex) && LODIndex >= ClampedMinLOD))
135       Переходит к следующей итерации — continue;
138     Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
140     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
142       Объявляет — const int32 NumBatches = GetNumMeshBatches();
144       Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
146         Объявляет — FMeshBatch& MeshBatch = Collector.AllocateMesh();
148         Объявляет — const FLODInfo::FSectionInfo& Section = LODs[LODIndex].Sections[SectionIndex];
151         Объявляет — bool bSectionIsSelected = false;
152         Ветка препроцессора — #if WITH_EDITOR
153           Если (GIsEditor)
155             Записывает в bSectionIsSelected значение Section.bSelected
156             Записывает в MeshBatch.BatchHitProxyId значение Section.HitProxy ? Section.HitProxy->Id : FHitProxyId()
160         Если (!GetMeshElement(LODIndex, BatchIndex, SectionIndex, GetStaticDepthPriorityGroup(), bSectionIsSelected, // Not sure what this bAllowPreCulledIndices parameter is, but this is what FStaticMeshSceneProxy does true, MeshBatch))
166           Переходит к следующей итерации — continue;
170         Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
176         Объявляет — bool bShouldRenderBackFaces = bReverseCulling != bAdjustedTransformDeterminantIsNegative;
179         Объявляет — UMaterialInterface* MaterialInterface = Section.Material;
180         Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MaterialInterface->GetRenderProxy();
181         Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GetScene().GetFeatureLevel();
182         Объявляет — const FMaterial& Material = MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
183         Объявляет — const bool bUseReversedIndices = bShouldRenderBackFaces && RenderData->LODResources[LODIndex].bHasReversedDepthOnlyIndices && !Material.IsTwoSided();
188         Записывает в BatchElement.IndexBuffer значение bUseReversedIndices ? &LODModel.AdditionalIndexBuffers->ReversedIndexBuffer : &LODModel.IndexBuffer
193         Записывает в MeshBatch.ReverseCulling значение bShouldRenderBackFaces && !bUseReversedIndices
198         Записывает в MeshBatch.bCanApplyViewModeOverrides значение false
201         Если (AdjustedTransformBuffer)
203           Записывает в BatchElement.PrimitiveUniformBufferResource значение AdjustedTransformBuffer
207         Если (bHovered && HoverOverrideMaterial)
209           Записывает в MeshBatch.MaterialRenderProxy значение HoverOverrideMaterial->GetRenderProxy()
212         Вызывает Collector.AddMesh(ViewIndex, MeshBatch)
213         Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, MeshBatch.GetNumPrimitives())
```

<a id="sym-1444236"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::GetViewRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 221 · function

```
FPrimitiveViewRelevance ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 221–231

```
223 Объявляет — FPrimitiveViewRelevance Result = FStaticMeshSceneProxy::GetViewRelevance(View);
224 Записывает в Result.bDynamicRelevance значение true
225 Записывает в Result.bStaticRelevance значение false
226 Записывает в Result.bShadowRelevance значение false
228 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
230 Возвращает Result
```

<a id="sym-1444237"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::DrawStaticElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 233 · function

```
void ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1444238"></a>

## ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::CanBeOccluded

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 235 · function

```
bool ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy::CanBeOccluded() const
```

AST · строки 235–242

```
241 Возвращает !TransformAdjuster.IsValid() && FStaticMeshSceneProxy::CanBeOccluded()
```

<a id="sym-1444239"></a>

## UViewAdjustedStaticMeshGizmoComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 262 · function

```
bool UViewAdjustedStaticMeshGizmoComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 262–295

```
264 Если (!ensure(GizmoViewContext))
266   Возвращает Super::LineTraceComponent(OutHit, Start, End, Params)
270 Если (TransformAdjuster.IsValid())
272   Объявляет — FTransform OriginalComponentToWorld = GetComponentToWorld();
273   Объявляет — FTransform AdjustedComponentToWorld = TransformAdjuster->GetAdjustedComponentToWorld(*GizmoViewContext, OriginalComponentToWorld);
275   Если (RenderVisibilityFunc && !RenderVisibilityFunc(*GizmoViewContext, AdjustedComponentToWorld))
277     Возвращает false
280   Если (!OriginalComponentToWorld.Equals(AdjustedComponentToWorld))
282     Вызывает BodyInstance.SetBodyTransform(AdjustedComponentToWorld, ETeleportType::None)
283     Вызывает BodyInstance.UpdateBodyScale(AdjustedComponentToWorld.GetScale3D())
286 Иначе
288   Если (RenderVisibilityFunc && !RenderVisibilityFunc(*GizmoViewContext, GetComponentToWorld()))
290     Возвращает false
294 Возвращает Super::LineTraceComponent(OutHit, Start, End, Params)
```

<a id="sym-1444240"></a>

## UViewAdjustedStaticMeshGizmoComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 297 · function

```
FBoxSphereBounds UViewAdjustedStaticMeshGizmoComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 297–305

```
299 Объявляет — FBoxSphereBounds OriginalBounds = Super::CalcBounds(LocalToWorld);
300 Если (!TransformAdjuster.IsValid())
302   Возвращает OriginalBounds
304 Возвращает TransformAdjuster->GetViewIndependentBounds(LocalToWorld, OriginalBounds)
```

<a id="sym-1444241"></a>

## UViewAdjustedStaticMeshGizmoComponent::CreateStaticMeshSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 307 · function

```
FPrimitiveSceneProxy * UViewAdjustedStaticMeshGizmoComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 307–310

```
309 Возвращает ::new ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy(this)
```

<a id="sym-1444242"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 313 · function

```
FMaterialRelevance UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 313–316

```
315 Возвращает GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-1444243"></a>

## UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 318 · function

```
FMaterialRelevance UViewAdjustedStaticMeshGizmoComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 318–326

```
320 Объявляет — FMaterialRelevance Result = Super::GetMaterialRelevance(InShaderPlatform);
321 Если (HoverOverrideMaterial)
323   Обновляет Result операцией |= с HoverOverrideMaterial->GetRelevance_Concurrent(InShaderPlatform)
325 Возвращает Result
```

<a id="sym-1444244"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 328 · function

```
void UViewAdjustedStaticMeshGizmoComponent::SetTransformAdjuster(TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> Adjuster)
```

AST · строки 328–332

```
330 Записывает в TransformAdjuster значение Adjuster
331 Вызывает MarkRenderStateDirty()
```

<a id="sym-1444245"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetRenderVisibilityFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 334 · function

```
void UViewAdjustedStaticMeshGizmoComponent::SetRenderVisibilityFunction(TFunction<bool (const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & ComponentToWorld)> RenderVisibilityFuncIn)
```

AST · строки 334–339

```
337 Записывает в RenderVisibilityFunc значение RenderVisibilityFuncIn
338 Вызывает MarkRenderStateDirty()
```

<a id="sym-1444246"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetAllMaterials

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 341 · function

```
void UViewAdjustedStaticMeshGizmoComponent::SetAllMaterials(UMaterialInterface * Material)
```

AST · строки 341–347

```
343 Цикл — for (int i = 0; i < GetNumMaterials(); ++i)
345   Вызывает SetMaterial(i, Material)
```

<a id="sym-1444247"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetHoverOverrideMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 349 · function

```
void UViewAdjustedStaticMeshGizmoComponent::SetHoverOverrideMaterial(UMaterialInterface * Material)
```

AST · строки 349–353

```
351 Записывает в HoverOverrideMaterial значение Material
352 Вызывает MarkRenderStateDirty()
```

<a id="sym-1444248"></a>

## UViewAdjustedStaticMeshGizmoComponent::SetSubstituteInteractionComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 355 · function

```
void UViewAdjustedStaticMeshGizmoComponent::SetSubstituteInteractionComponent(UPrimitiveComponent * NewComponent,const FTransform & RelativeTransform)
```

AST · строки 355–389

```
358 Если (SubstituteInteractionComponent == NewComponent)
360   Завершает вызов без значения
363 Если (SubstituteInteractionComponent)
365   Если (SubstituteInteractionComponent->IsRegistered())
367     Вызывает SubstituteInteractionComponent->UnregisterComponent()
369   Вызывает SubstituteInteractionComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
372 Записывает в SubstituteInteractionComponent значение NewComponent
374 Если (!NewComponent)
377   Завершает вызов без значения
380 Если (NewComponent->IsRegistered())
382   Вызывает NewComponent->UnregisterComponent()
384 Вызывает NewComponent->AttachToComponent(this, FAttachmentTransformRules::KeepWorldTransform)
385 Вызывает NewComponent->SetRelativeTransform(RelativeTransform)
386 Вызывает NewComponent->RegisterComponent()
388 Вызывает UpdateInteractingState(false)
```

<a id="sym-1444249"></a>

## UViewAdjustedStaticMeshGizmoComponent::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 391 · function

```
void UViewAdjustedStaticMeshGizmoComponent::UpdateInteractingState(bool bInteracting)
```

AST · строки 391–407

```
395 Записывает в bInteracted значение bInteracting
397 Если (SubstituteInteractionComponent)
399   Вызывает SubstituteInteractionComponent->SetVisibility(bInteracting)
402 Если (FPrimitiveSceneProxy* Proxy = GetSceneProxy())
404   Вызывает static_cast<ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy*>(Proxy) ->SetIsHiddenByInteraction(bInteracted && SubstituteInteractionComponent)
```

<a id="sym-1444250"></a>

## UViewAdjustedStaticMeshGizmoComponent::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 409 · function

```
void UViewAdjustedStaticMeshGizmoComponent::UpdateHoverState(bool bHoveringIn)
```

AST · строки 409–420

```
411 Если (bHoveringIn != bHovered)
413   Записывает в bHovered значение bHoveringIn
414   Если (FPrimitiveSceneProxy* Proxy = GetSceneProxy())
416     Вызывает static_cast<ViewAdjustedStaticMeshGizmoComponentLocals::FViewAdjustedStaticMeshGizmoComponentProxy*>(Proxy) ->SetIsHovered(bHovered)
```

<a id="sym-1444251"></a>

## UViewAdjustedStaticMeshGizmoComponent::UpdateWorldLocalState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewAdjustedStaticMeshGizmoComponent.cpp, строка 422 · function

```
void UViewAdjustedStaticMeshGizmoComponent::UpdateWorldLocalState(bool bWorldIn)
```

AST · строки 422–435

```
424 Если (TransformAdjuster.IsValid())
426   Вызывает TransformAdjuster->UpdateWorldLocalState(bWorldIn)
431 Если (IGizmoBaseComponentInterface* CastSubstituteComp = Cast<IGizmoBaseComponentInterface>(SubstituteInteractionComponent))
433   Вызывает CastSubstituteComp->UpdateWorldLocalState(bWorldIn)
```

<a id="sym-1444252"></a>

## ViewBasedTransformAdjustersLocals::InfiniteBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 15 · prototype

```
FBoxSphereBounds ViewBasedTransformAdjustersLocals::InfiniteBounds(FSphere (FVector::ZeroVector,HALF_WORLD_MAX))
```

Реализация для этой записи пока не установлена.

<a id="sym-1444253"></a>

## ViewBasedTransformAdjustersLocals::GetComponentToGizmoScaling

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 17 · function

```
double ViewBasedTransformAdjustersLocals::GetComponentToGizmoScaling(const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & GizmoToWorld)
```

AST · строки 17–48

```
36 Объявляет — double ProjectedDistanceToGizmo = (GizmoToWorld.GetLocation() - View.GetViewLocation()).Dot(View.GetViewDirection());
37 Объявляет — FVector3d PointAtWhichToCheckScale = View.GetViewLocation() + ProjectedDistanceToGizmo * View.GetViewDirection();
42 Объявляет — FVector Unused;
43 Возвращает UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(&View, PointAtWhichToCheckScale, // 0.5 scale here happens to get us close to what CalculateLocalPixelToWorldScale would return // at that same position. 0.5, Unused)
```

<a id="sym-1444254"></a>

## ViewBasedTransformAdjustersLocals::GetSubGizmoAdjustedTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 51 · function

```
FTransform ViewBasedTransformAdjustersLocals::GetSubGizmoAdjustedTransform(const UE::GizmoRenderingUtil::ISceneViewInterface & View,const FTransform & CurrentComponentToWorld,const FTransform & GizmoOriginToComponent,const UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::FSettings & Settings,bool bAllowGizmoOriginTranslation)
```

AST · строки 51–124

```
58 Объявляет — bool bIsOrtho = !View.IsPerspectiveProjection();
59 Объявляет — bool bApplyOrthoGizmoTranslation = bIsOrtho && bAllowGizmoOriginTranslation && Settings.DistanceInFrontOfCameraInOrtho >= 0;
61 Если (!Settings.bKeepConstantViewSize && !Settings.bMirrorBasedOnOctant && !Settings.bUseWorldAxesForGizmo && !bApplyOrthoGizmoTranslation)
64   Возвращает CurrentComponentToWorld
67 Объявляет — FTransform GizmoToWorld = GizmoOriginToComponent * CurrentComponentToWorld;
68 Объявляет — FTransform ComponentToGizmo = CurrentComponentToWorld.GetRelativeTransform(GizmoToWorld);
70 Если (bApplyOrthoGizmoTranslation)
72   Объявляет — UE::Geometry::FFrame3d CameraFrame(View.GetViewLocation(), View.GetViewDirection(), View.GetViewRight(), View.GetViewUp());
73   Объявляет — FVector CameraSpaceLocation = CameraFrame.ToFramePoint(GizmoToWorld.GetLocation());
74   Если (CameraSpaceLocation.X < Settings.DistanceInFrontOfCameraInOrtho)
76     Записывает в CameraSpaceLocation.X значение Settings.DistanceInFrontOfCameraInOrtho
77     Вызывает GizmoToWorld.SetLocation(CameraFrame.FromFramePoint(CameraSpaceLocation))
81 Если (Settings.bUseWorldAxesForGizmo)
83   Вызывает GizmoToWorld.SetRotation(FQuat::Identity)
86 Если (Settings.bMirrorBasedOnOctant)
89   Объявляет — FVector3d GizmoSpaceDirectionTowardCamera;
90   Если (View.IsPerspectiveProjection())
92     Записывает в GizmoSpaceDirectionTowardCamera значение GizmoToWorld.InverseTransformPosition(View.GetViewLocation())
94   Иначе
96     Записывает в GizmoSpaceDirectionTowardCamera значение GizmoToWorld.InverseTransformVector(View.GetViewDirection())
99   Объявляет — EAxis::Type Axes[3] = { EAxis::X, EAxis::Y, EAxis::Z };
100   Цикл — for (int Dim = 0; Dim < 3; ++Dim)
102     Если (GizmoSpaceDirectionTowardCamera[Dim] < -KINDA_SMALL_NUMBER)
104       Вызывает ComponentToGizmo.Mirror(Axes[Dim], EAxis::None)
107   Если (AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward)
111     Вызывает ComponentToGizmo.Mirror(EAxis::Y, EAxis::None)
115 Если (Settings.bKeepConstantViewSize)
117   Объявляет — double ExtraScaling = GetComponentToGizmoScaling(View, GizmoToWorld);
119   Вызывает ComponentToGizmo.MultiplyScale3D(FVector3d(ExtraScaling))
120   Вызывает ComponentToGizmo.ScaleTranslation(ExtraScaling)
123 Возвращает ComponentToGizmo * GizmoToWorld
```

<a id="sym-1444255"></a>

## UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 129 · function

```
FTransform UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetAdjustedComponentToWorld(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Границы Ctags · строки 129–137

```
132 Объявляет — double ExtraScaling = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(&View, CurrentComponentToWorld.GetLocation());
133 Объявляет — FTransform AdjustedTransform = CurrentComponentToWorld;
134 Вызывает AdjustedTransform.MultiplyScale3D(FVector(ExtraScaling))
136 Возвращает AdjustedTransform
```

<a id="sym-1444256"></a>

## UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 139 · function

```
FBoxSphereBounds UE::GizmoRenderingUtil::FSimpleConstantViewScaleAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

Границы Ctags · строки 139–143

```
142 Возвращает ViewBasedTransformAdjustersLocals::InfiniteBounds
```

<a id="sym-1444257"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetGizmoOriginTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 148 · function

```
void UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetGizmoOriginTransform(const FTransform & GizmoOriginToComponentIn)
```

Границы Ctags · строки 148–163

```
151 Записывает в GizmoOriginToComponent_GameThread значение GizmoOriginToComponentIn
154 Вызывает ENQUEUE_RENDER_COMMAND(FViewpointOctantMirrorTransformAdjusterUpdate)( [GizmoOriginToComponentIn, WeakThis = AsWeak()](FRHICommandListImmediate& RHICmdList) { TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> ThisPinned = WeakThis.Pin(); if (ThisPinned.IsValid()) { ThisPinned->GizmoOriginToComponent_RenderThread = GizmoOriginToComponentIn; } })
```

<a id="sym-1444258"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetGizmoOriginTransform::__anon33d0872d0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 156 · function

```
UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::SetGizmoOriginTransform::__anon33d0872d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 156–162

```
155 Захват лямбды — [GizmoOriginToComponentIn, WeakThis = AsWeak()]
157 Объявляет — TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> ThisPinned = WeakThis.Pin();
158 Если (ThisPinned.IsValid())
160   Записывает в ThisPinned->GizmoOriginToComponent_RenderThread значение GizmoOriginToComponentIn
```

<a id="sym-1444259"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 165 · function

```
TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster(UViewAdjustedStaticMeshGizmoComponent * ComponentIn,USceneComponent * GizmoRootComponent,bool bMirrorBasedOnOctant)
```

Границы Ctags · строки 165–192

```
168 Если (!ComponentIn)
170   Возвращает nullptr
173 Объявляет — TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> TransformAdjuster = MakeShared<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster>();
175 Объявляет — UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::FSettings Settings;
176 Записывает в Settings.bKeepConstantViewSize значение true
177 Записывает в Settings.bMirrorBasedOnOctant значение bMirrorBasedOnOctant
181 Записывает в Settings.DistanceInFrontOfCameraInOrtho значение 1000
183 Вызывает TransformAdjuster->SetSettings(Settings)
184 Если (GizmoRootComponent)
186   Вызывает TransformAdjuster->SetGizmoOriginTransform( GizmoRootComponent->GetComponentTransform().GetRelativeTransform(ComponentIn->GetComponentToWorld()))
189 Вызывает ComponentIn->SetTransformAdjuster(TransformAdjuster)
191 Возвращает TransformAdjuster
```

<a id="sym-1444260"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 194 · function

```
FTransform UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Границы Ctags · строки 194–206

```
202 Объявляет — const bool bAllowGizmoOriginTranslation = false;
204 Возвращает ViewBasedTransformAdjustersLocals::GetSubGizmoAdjustedTransform(View, CurrentComponentToWorld, GizmoOriginToComponent_GameThread, Settings, bAllowGizmoOriginTranslation)
```

<a id="sym-1444261"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld_RenderThread

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 208 · function

```
FTransform UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetAdjustedComponentToWorld_RenderThread(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Границы Ctags · строки 208–216

```
212 Объявляет — const bool bAllowGizmoOriginTranslation = true;
214 Возвращает ViewBasedTransformAdjustersLocals::GetSubGizmoAdjustedTransform(View, CurrentComponentToWorld, GizmoOriginToComponent_RenderThread, Settings, bAllowGizmoOriginTranslation)
```

<a id="sym-1444262"></a>

## UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 218 · function

```
FBoxSphereBounds UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

Границы Ctags · строки 218–237

```
221 Если (!Settings.bKeepConstantViewSize && !Settings.bMirrorBasedOnOctant && !Settings.bUseWorldAxesForGizmo)
223   Возвращает OriginalBounds
225 Если (Settings.bKeepConstantViewSize)
227   Возвращает ViewBasedTransformAdjustersLocals::InfiniteBounds
232 Объявляет — FVector GizmoWorldLocation = LocalToWorld.TransformPosition(GizmoOriginToComponent_GameThread.GetLocation());
233 Объявляет — double DistanceToGizmoOriginWorld = (GizmoWorldLocation - OriginalBounds.Origin).Size();
234 Объявляет — double TotalRadius = DistanceToGizmoOriginWorld + FMath::Max(OriginalBounds.BoxExtent.Size(), OriginalBounds.SphereRadius);
236 Возвращает FBoxSphereBounds(FSphere(OriginalBounds.Origin, TotalRadius))
```

<a id="sym-1444263"></a>

## UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetAdjustedComponentToWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 242 · function

```
FTransform UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetAdjustedComponentToWorld(const ISceneViewInterface & View,const FTransform & CurrentComponentToWorld)
```

Границы Ctags · строки 242–260

```
245 Объявляет — UE::Geometry::FFrame3d ViewFrameAtComponent(CurrentComponentToWorld.GetLocation(), View.GetViewDirection(), View.GetViewRight(), View.GetViewUp());
246 Объявляет — FTransform ViewRelativeTransformToUse = ViewRelativeTransform;
248 Если (bKeepConstantViewSize)
253   Объявляет — double ExtraScaling = ViewBasedTransformAdjustersLocals::GetComponentToGizmoScaling(View, CurrentComponentToWorld);
255   Вызывает ViewRelativeTransformToUse.MultiplyScale3D(FVector3d(ExtraScaling))
256   Вызывает ViewRelativeTransformToUse.ScaleTranslation(ExtraScaling)
259 Возвращает ViewRelativeTransformToUse * ViewFrameAtComponent.ToFTransform()
```

<a id="sym-1444264"></a>

## UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetViewIndependentBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ViewBasedTransformAdjusters.cpp, строка 262 · function

```
FBoxSphereBounds UE::GizmoRenderingUtil::FConstantViewRelativeTransformAdjuster::GetViewIndependentBounds(const FTransform & LocalToWorld,const FBoxSphereBounds & OriginalBounds)
```

Границы Ctags · строки 262–273

```
265 Если (bKeepConstantViewSize)
267   Возвращает ViewBasedTransformAdjustersLocals::InfiniteBounds
272 Возвращает FBoxSphereBounds(FSphere(OriginalBounds.Origin, FMath::Max(OriginalBounds.BoxExtent.Size(), OriginalBounds.SphereRadius)))
```

<a id="sym-1444265"></a>

## UBrushBaseProperties::UBrushBaseProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 21 · function

```
UBrushBaseProperties::UBrushBaseProperties()
```

AST · строки 21–28

```
23 Записывает в BrushSize значение 0.25f
24 Записывает в bSpecifyRadius значение false
25 Записывает в BrushRadius значение 10.0f
26 Записывает в BrushStrength значение 0.5f
27 Записывает в BrushFalloffAmount значение 1.0f
```

<a id="sym-1444266"></a>

## UBrushAdjusterInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 30 · function

```
void UBrushAdjusterInputBehavior::Initialize(UBaseBrushTool * InBrushTool)
```

Выполняет присваивание BrushTool из InBrushTool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в BrushTool значение InBrushTool
```

<a id="sym-1444267"></a>

## UBrushAdjusterInputBehavior::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 35 · function

```
void UBrushAdjusterInputBehavior::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 35–55

```
37 Если (!bAdjustingBrush)
39   Завершает вызов без значения
42 Объявляет — FText BrushAdjustmentMessage;
43 Если (bAdjustingHorizontally)
45   Записывает в BrushAdjustmentMessage значение FText::Format(LOCTEXT("AdjustRadius", "Radius: {0}"), FText::AsNumber(BrushTool->BrushProperties->BrushRadius))
47 Иначе
49   Записывает в BrushAdjustmentMessage значение FText::Format(LOCTEXT("AdjustStrength", "Strength: {0}"), FText::AsNumber(BrushTool->BrushProperties->BrushStrength))
52 Объявляет — FCanvasTextItem TextItem(BrushOrigin, BrushAdjustmentMessage, GEngine->GetMediumFont(), FLinearColor::White);
53 Вызывает TextItem.EnableShadow(FLinearColor::Black)
54 Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-1444268"></a>

## UBrushAdjusterInputBehavior::OnDragStart

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 57 · function

```
void UBrushAdjusterInputBehavior::OnDragStart(FVector2D InScreenPosition)
```

AST · строки 57–62

```
59 Объявляет — constexpr bool bAdjustHorizontal = true;
60 Записывает в BrushOrigin значение InScreenPosition
61 Вызывает ResetAdjustmentOrigin(InScreenPosition, bAdjustHorizontal)
```

<a id="sym-1444269"></a>

## UBrushAdjusterInputBehavior::ResetAdjustmentOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 64 · function

```
void UBrushAdjusterInputBehavior::ResetAdjustmentOrigin(FVector2D InScreenPosition,bool bHorizontalAdjust)
```

AST · строки 64–77

```
66 Записывает в bAdjustingHorizontally значение bHorizontalAdjust
67 Записывает в AdjustmentOrigin значение InScreenPosition
68 Если (BrushTool->BrushProperties->bSpecifyRadius)
70   Записывает в StartBrushRadius значение BrushTool->BrushProperties->BrushRadius
72 Иначе
74   Записывает в StartBrushRadius значение BrushTool->BrushProperties->BrushSize
76 Записывает в StartBrushStrength значение BrushTool->BrushProperties->BrushStrength
```

<a id="sym-1444270"></a>

## UBrushAdjusterInputBehavior::OnDragUpdate

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 79 · function

```
void UBrushAdjusterInputBehavior::OnDragUpdate(FVector2D InScreenPosition)
```

AST · строки 79–144

```
81 Если (!bAdjustingBrush)
83   Завершает вызов без значения
87 Объявляет — const float HorizontalDelta = InScreenPosition.X - AdjustmentOrigin.X;
88 Объявляет — const float VerticalDelta = InScreenPosition.Y - AdjustmentOrigin.Y;
89 Объявляет — const float HorizDeltaMag = FMath::Abs(HorizontalDelta);
90 Объявляет — const float VertDeltaMag = FMath::Abs(VerticalDelta);
92 Если (bAdjustingHorizontally && HorizDeltaMag < VertDeltaMag)
95   Вызывает ResetAdjustmentOrigin(InScreenPosition, false)
97 Иначе
97   Если (!bAdjustingHorizontally && VertDeltaMag < HorizDeltaMag)
100     Вызывает ResetAdjustmentOrigin(InScreenPosition, true)
105 Объявляет — const float DPIScale = FGenericPlatformApplicationMisc::GetDPIScaleFactorAtPoint(InScreenPosition.X, InScreenPosition.Y);
108 Если (bAdjustingHorizontally)
111   Если (BrushTool->BrushProperties->bSpecifyRadius)
113     Объявляет — float NewRadius = StartBrushRadius + HorizontalDelta * (SizeAdjustSpeed * DPIScale * BrushTool->LastBrushStamp.HitResult.Distance);
114     Записывает в NewRadius значение FMath::Max(NewRadius, 0.01f)
115     Записывает в BrushTool->BrushProperties->BrushRadius значение NewRadius
116     Ветка препроцессора — #if WITH_EDITOR
117       Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius)));
118       Вызывает BrushTool->BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
121   Иначе
123     Объявляет — float NewSize = StartBrushRadius + HorizontalDelta * (SizeAdjustSpeed * DPIScale);
124     Записывает в NewSize значение FMath::Clamp(NewSize, 0.01f, 1.0f)
125     Записывает в BrushTool->BrushProperties->BrushSize значение NewSize
126     Ветка препроцессора — #if WITH_EDITOR
127       Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushSize)));
128       Вызывает BrushTool->BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
132 Иначе
135   Объявляет — float NewStrength = StartBrushStrength + VerticalDelta * -(StrengthAdjustSpeed * DPIScale);
136   Записывает в NewStrength значение FMath::Min(1.0f,FMath::Max(NewStrength, 0.f))
137   Записывает в BrushTool->BrushProperties->BrushStrength значение NewStrength
139   Ветка препроцессора — #if WITH_EDITOR
140     Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushStrength)));
141     Вызывает BrushTool->BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1444271"></a>

## UBrushAdjusterInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 146 · function

```
EInputDevices UBrushAdjusterInputBehavior::GetSupportedDevices()
```

AST · строки 146–149

```
148 Возвращает EInputDevices::Keyboard
```

<a id="sym-1444272"></a>

## UBrushAdjusterInputBehavior::IsPressed

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 151 · function

```
bool UBrushAdjusterInputBehavior::IsPressed(const FInputDeviceState & Input)
```

AST · строки 151–160

```
153 Если (Input.IsFromDevice(EInputDevices::Keyboard))
155   Записывает в ActiveDevice значение EInputDevices::Keyboard
156   Возвращает Input.Keyboard.ActiveKey.Button == EKeys::B && Input.Keyboard.ActiveKey.bDown
159 Возвращает false
```

<a id="sym-1444273"></a>

## UBrushAdjusterInputBehavior::IsReleased

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 162 · function

```
bool UBrushAdjusterInputBehavior::IsReleased(const FInputDeviceState & Input)
```

AST · строки 162–170

```
164 Если (Input.IsFromDevice(EInputDevices::Keyboard))
166   Возвращает Input.Keyboard.ActiveKey.Button == EKeys::B && Input.Keyboard.ActiveKey.bReleased
169 Возвращает false
```

<a id="sym-1444274"></a>

## UBrushAdjusterInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 172 · function

```
FInputCaptureRequest UBrushAdjusterInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 172–180

```
174 Если (IsPressed(Input))
176   Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, 0.f)
179 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1444275"></a>

## UBrushAdjusterInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 182 · function

```
FInputCaptureUpdate UBrushAdjusterInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

AST · строки 182–186

```
184 Записывает в bAdjustingBrush значение true
185 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1444276"></a>

## UBrushAdjusterInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 188 · function

```
FInputCaptureUpdate UBrushAdjusterInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 188–199

```
192 Если (IsReleased(Input))
194   Записывает в bAdjustingBrush значение false
195   Возвращает FInputCaptureUpdate::End()
198 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1444277"></a>

## UBrushAdjusterInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 201 · function

```
void UBrushAdjusterInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

Выполняет присваивание bAdjustingBrush из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в bAdjustingBrush значение false
```

<a id="sym-1444278"></a>

## UBaseBrushTool::UBaseBrushTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 206 · function

```
UBaseBrushTool::UBaseBrushTool()
```

AST · строки 206–209

```
208 Записывает в PropertyClass значение UBrushBaseProperties::StaticClass()
```

<a id="sym-1444279"></a>

## UBaseBrushTool::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 211 · function

```
void UBaseBrushTool::Setup()
```

AST · строки 211–294

```
213 Вызывает UMeshSurfacePointTool::Setup()
214 Записывает в BrushProperties значение NewObject<UBrushBaseProperties>(this, PropertyClass.Get(), TEXT("Brush"))
215 Объявляет — float MaxDimension = static_cast<float>( EstimateMaximumTargetDimension());
216 Записывает в BrushRelativeSizeRange значение TInterval<float>(MaxDimension*0.01f, MaxDimension)
218 Вызывает RecalculateBrushRadius()
221 Вызывает AddToolPropertySource(BrushProperties)
223 Вызывает SetupBrushStampIndicator()
226 Если (SupportsBrushAdjustmentInput())
228   Записывает в BrushEditBehavior значение NewObject<ULocalTwoAxisPropertyEditInputBehavior>(this)
230   Записывает в BrushEditBehavior->HorizontalProperty.GetValueFunc значение [this]() { if (BrushProperties->bSpecifyRadius) { return BrushProperties->BrushRadius; } else { return BrushProperties->BrushSize; } }
241   Записывает в BrushEditBehavior->HorizontalProperty.SetValueFunc значение [this](float NewValue) { if (BrushProperties->bSpecifyRadius) { BrushProperties->BrushRadius = FMath::Max(NewValue, 0.01f); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius))); BrushProperties->PostEditChangeProperty(PropertyChangedEvent); #endif } else { BrushProperties->BrushSize = FMath::Clamp(NewValue, 0.f, 1.f); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushSize))); BrushProperties->PostEditChangeProperty(PropertyChangedEvent); #endif } }
260   Записывает в BrushEditBehavior->HorizontalProperty.MutateDeltaFunc значение [this](float Delta) { // Scale delta if brush size is in world units. return Delta * (BrushProperties->bSpecifyRadius ? LastBrushStamp.HitResult.Distance : 1.f); }
265   Записывает в BrushEditBehavior->HorizontalProperty.Name значение LOCTEXT("BrushRadius", "Radius")
266   Записывает в BrushEditBehavior->HorizontalProperty.EditRate значение 0.001f
267   Записывает в BrushEditBehavior->HorizontalProperty.bEnabled значение true
269   Записывает в BrushEditBehavior->VerticalProperty.GetValueFunc значение [this]() { return BrushProperties->BrushStrength; }
273   Записывает в BrushEditBehavior->VerticalProperty.SetValueFunc значение [this](float NewValue) { BrushProperties->BrushStrength = FMath::Min(1.0f,FMath::Max(NewValue, 0.f)); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushStrength))); BrushProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
281   Записывает в BrushEditBehavior->VerticalProperty.Name значение LOCTEXT("BrushStrength", "Strength")
282   Записывает в BrushEditBehavior->VerticalProperty.EditRate значение 0.005f
283   Записывает в BrushEditBehavior->VerticalProperty.bEnabled значение true
285   Вызывает BrushEditBehavior->OnDragUpdated.AddWeakLambda(this, [this]() { RecalculateBrushRadius(); NotifyOfPropertyChangeByTool(BrushProperties); })
291   Вызывает BrushEditBehavior->Initialize()
292   Вызывает AddInputBehavior(BrushEditBehavior.Get())
```

<a id="sym-1444280"></a>

## UBaseBrushTool::Setup::__anon9ec04d170102

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 231 · function

```
UBaseBrushTool::Setup::__anon9ec04d170102()
```

Лямбда AST · строки 231–240

```
230 Захват лямбды — [this]
232 Если (BrushProperties->bSpecifyRadius)
234   Возвращает BrushProperties->BrushRadius
236 Иначе
238   Возвращает BrushProperties->BrushSize
```

<a id="sym-1444281"></a>

## UBaseBrushTool::Setup::__anon9ec04d170202

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 242 · function

```
UBaseBrushTool::Setup::__anon9ec04d170202(float NewValue)
```

Лямбда AST · строки 242–259

```
241 Захват лямбды — [this]
243 Если (BrushProperties->bSpecifyRadius)
245   Записывает в BrushProperties->BrushRadius значение FMath::Max(NewValue, 0.01f)
246   Ветка препроцессора — #if WITH_EDITOR
247     Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushRadius)));
248     Вызывает BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
251 Иначе
253   Записывает в BrushProperties->BrushSize значение FMath::Clamp(NewValue, 0.f, 1.f)
254   Ветка препроцессора — #if WITH_EDITOR
255     Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushSize)));
256     Вызывает BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1444282"></a>

## UBaseBrushTool::Setup::__anon9ec04d170302

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 261 · function

```
UBaseBrushTool::Setup::__anon9ec04d170302(float Delta)
```

Лямбда AST · строки 261–264

```
260 Захват лямбды — [this]
263 Возвращает Delta * (BrushProperties->bSpecifyRadius ? LastBrushStamp.HitResult.Distance : 1.f)
```

<a id="sym-1444283"></a>

## UBaseBrushTool::Setup::__anon9ec04d170402

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 270 · function

```
UBaseBrushTool::Setup::__anon9ec04d170402()
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [this]
271 Возвращает BrushProperties->BrushStrength
```

<a id="sym-1444284"></a>

## UBaseBrushTool::Setup::__anon9ec04d170502

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 274 · function

```
UBaseBrushTool::Setup::__anon9ec04d170502(float NewValue)
```

Лямбда AST · строки 274–280

```
273 Захват лямбды — [this]
275 Записывает в BrushProperties->BrushStrength значение FMath::Min(1.0f,FMath::Max(NewValue, 0.f))
276 Ветка препроцессора — #if WITH_EDITOR
277   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBrushBaseProperties, BrushStrength)));
278   Вызывает BrushProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1444285"></a>

## UBaseBrushTool::Setup::__anon9ec04d170602

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 286 · function

```
UBaseBrushTool::Setup::__anon9ec04d170602()
```

Лямбда AST · строки 286–289

```
285 Захват лямбды — [this]
287 Вызывает RecalculateBrushRadius()
288 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444286"></a>

## UBaseBrushTool::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 297 · function

```
void UBaseBrushTool::Shutdown(EToolShutdownType ShutdownType)
```

Передаёт управление ShutdownBrushStampIndicator без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает ShutdownBrushStampIndicator()
```

<a id="sym-1444287"></a>

## UBaseBrushTool::OnTick

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 302 · function

```
void UBaseBrushTool::OnTick(float DeltaTime)
```

AST · строки 302–305

```
304 Записывает в ActivePressure значение GetCurrentDevicePressure()
```

<a id="sym-1444288"></a>

## UBaseBrushTool::OnPropertyModified

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 307 · function

```
void UBaseBrushTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 307–313

```
309 Если (PropertySet == BrushProperties)
311   Вызывает RecalculateBrushRadius()
```

<a id="sym-1444289"></a>

## UBaseBrushTool::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 315 · function

```
FInputRayHit UBaseBrushTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 315–325

```
317 Если (!bEnabled)
320   Возвращает FInputRayHit()
324 Возвращает Super::CanBeginClickDragSequence(PressPos)
```

<a id="sym-1444290"></a>

## UBaseBrushTool::IncreaseBrushSizeAction

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 327 · function

```
void UBaseBrushTool::IncreaseBrushSizeAction()
```

AST · строки 327–340

```
329 Если (BrushProperties->bSpecifyRadius)
332   Записывает в BrushProperties->BrushRadius значение FMath::Min(BrushProperties->BrushRadius * 1.1f, 1000.f)
334 Иначе
336   Записывает в BrushProperties->BrushSize значение FMath::Clamp(BrushProperties->BrushSize + 0.025f, 0.0f, 1.0f)
338 Вызывает RecalculateBrushRadius()
339 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444291"></a>

## UBaseBrushTool::DecreaseBrushSizeAction

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 342 · function

```
void UBaseBrushTool::DecreaseBrushSizeAction()
```

AST · строки 342–354

```
344 Если (BrushProperties->bSpecifyRadius)
346   Записывает в BrushProperties->BrushRadius значение FMath::Max(BrushProperties->BrushRadius / 1.1f, 1.f)
348 Иначе
350   Записывает в BrushProperties->BrushSize значение FMath::Clamp(BrushProperties->BrushSize - 0.025f, 0.0f, 1.0f)
352 Вызывает RecalculateBrushRadius()
353 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444292"></a>

## UBaseBrushTool::IncreaseBrushStrengthAction

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 357 · function

```
void UBaseBrushTool::IncreaseBrushStrengthAction()
```

AST · строки 357–365

```
359 Объявляет — const float ChangeAmount = 0.02f;
360 Объявляет — const float OldValue = BrushProperties->BrushStrength;
362 Объявляет — float NewValue = OldValue + ChangeAmount;
363 Записывает в BrushProperties->BrushStrength значение FMath::Clamp(NewValue, 0.f, 1.f)
364 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444293"></a>

## UBaseBrushTool::DecreaseBrushStrengthAction

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 367 · function

```
void UBaseBrushTool::DecreaseBrushStrengthAction()
```

AST · строки 367–375

```
369 Объявляет — const float ChangeAmount = 0.02f;
370 Объявляет — const float OldValue = BrushProperties->BrushStrength;
372 Объявляет — float NewValue = OldValue - ChangeAmount;
373 Записывает в BrushProperties->BrushStrength значение FMath::Clamp(NewValue, 0.f, 1.f)
374 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444294"></a>

## UBaseBrushTool::IncreaseBrushFalloffAction

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 378 · function

```
void UBaseBrushTool::IncreaseBrushFalloffAction()
```

AST · строки 378–386

```
380 Объявляет — const float ChangeAmount = 0.02f;
381 Объявляет — const float OldValue = BrushProperties->BrushFalloffAmount;
383 Объявляет — float NewValue = OldValue + ChangeAmount;
384 Записывает в BrushProperties->BrushFalloffAmount значение FMath::Clamp(NewValue, 0.f, 1.f)
385 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444295"></a>

## UBaseBrushTool::DecreaseBrushFalloffAction

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 388 · function

```
void UBaseBrushTool::DecreaseBrushFalloffAction()
```

AST · строки 388–396

```
390 Объявляет — const float ChangeAmount = 0.02f;
391 Объявляет — const float OldValue = BrushProperties->BrushFalloffAmount;
393 Объявляет — float NewValue = OldValue - ChangeAmount;
394 Записывает в BrushProperties->BrushFalloffAmount значение FMath::Clamp(NewValue, 0.f, 1.f)
395 Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
```

<a id="sym-1444296"></a>

## UBaseBrushTool::GetCurrentBrushRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 398 · function

```
double UBaseBrushTool::GetCurrentBrushRadius() const
```

AST · строки 398–406

```
400 Если (BrushProperties && BrushProperties->bToolSupportsPressureSensitivity && BrushProperties->bEnablePressureSensitivity)
403   Возвращает CurrentBrushRadius * GetActivePressure()
405 Возвращает CurrentBrushRadius
```

<a id="sym-1444297"></a>

## UBaseBrushTool::SetBrushEnabled

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 408 · function

```
void UBaseBrushTool::SetBrushEnabled(bool bIsEnabled)
```

AST · строки 408–412

```
410 Записывает в bEnabled значение bIsEnabled
411 Записывает в BrushStampIndicator->bVisible значение bIsEnabled
```

<a id="sym-1444298"></a>

## UBaseBrushTool::RegisterActions

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 414 · function

```
void UBaseBrushTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 414–465

```
416 Объявляет — constexpr EToolActionKeyRepeatMode KeyRepeatOnBrushAdjust = EToolActionKeyRepeatMode::Enabled;
418 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 10, TEXT("BrushIncreaseSize"), LOCTEXT("BrushIncreaseSize", "Increase Brush Size"), LOCTEXT("BrushIncreaseSizeTooltip", "Press this key to increase brush radius by a percentage of its current size."), EModifierKey::None, EKeys::RightBracket, [this]() { IncreaseBrushSizeAction(); }, KeyRepeatOnBrushAdjust)
426 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 11, TEXT("BrushDecreaseSize"), LOCTEXT("BrushDecreaseSize", "Decrease Brush Size"), LOCTEXT("BrushDecreaseSizeTooltip", "Press this key to decrease brush radius by a percentage of its current size."), EModifierKey::None, EKeys::LeftBracket, [this]() { DecreaseBrushSizeAction(); }, KeyRepeatOnBrushAdjust)
434 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 12, TEXT("BrushIncreaseFalloff"), LOCTEXT("BrushIncreaseFalloff", "Increase Brush Falloff"), LOCTEXT("BrushIncreaseFalloffTooltip", "Press this key to increase brush falloff by a fixed increment."), EModifierKey::Shift | EModifierKey::Control, EKeys::RightBracket, [this]() { IncreaseBrushFalloffAction(); }, KeyRepeatOnBrushAdjust)
442 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 13, TEXT("BrushDecreaseFalloff"), LOCTEXT("BrushDecreaseFalloff", "Decrease Brush Falloff"), LOCTEXT("BrushDecreaseFalloffTooltip", "Press this key to decrease brush falloff by a fixed increment."), EModifierKey::Shift | EModifierKey::Control, EKeys::LeftBracket, [this]() { DecreaseBrushFalloffAction(); }, KeyRepeatOnBrushAdjust)
450 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 14, TEXT("BrushIncreaseStrength"), LOCTEXT("BrushIncreaseStrength", "Increase Brush Strength"), LOCTEXT("BrushIncreaseStrengthTooltip", "Press this key to increase brush strength by a fixed increment."), EModifierKey::Control, EKeys::RightBracket, [this]() { IncreaseBrushStrengthAction(); }, KeyRepeatOnBrushAdjust)
458 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 15, TEXT("BrushDecreaseStrength"), LOCTEXT("BrushDecreaseStrength", "Decrease Brush Strength"), LOCTEXT("BrushDecreaseStrengthTooltip", "Press this key to decrease brush strength by a fixed increment."), EModifierKey::Control, EKeys::LeftBracket, [this]() { DecreaseBrushStrengthAction(); }, KeyRepeatOnBrushAdjust)
```

<a id="sym-1444299"></a>

## UBaseBrushTool::RegisterActions::__anon9ec04d170702

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 423 · function

```
UBaseBrushTool::RegisterActions::__anon9ec04d170702()
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Вызывает IncreaseBrushSizeAction()
```

<a id="sym-1444300"></a>

## UBaseBrushTool::RegisterActions::__anon9ec04d170802

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 431 · function

```
UBaseBrushTool::RegisterActions::__anon9ec04d170802()
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [this]
431 Вызывает DecreaseBrushSizeAction()
```

<a id="sym-1444301"></a>

## UBaseBrushTool::RegisterActions::__anon9ec04d170902

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 439 · function

```
UBaseBrushTool::RegisterActions::__anon9ec04d170902()
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — [this]
439 Вызывает IncreaseBrushFalloffAction()
```

<a id="sym-1444302"></a>

## UBaseBrushTool::RegisterActions::__anon9ec04d170a02

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 447 · function

```
UBaseBrushTool::RegisterActions::__anon9ec04d170a02()
```

Лямбда AST · строки 447–447

```
447 Захват лямбды — [this]
447 Вызывает DecreaseBrushFalloffAction()
```

<a id="sym-1444303"></a>

## UBaseBrushTool::RegisterActions::__anon9ec04d170b02

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 455 · function

```
UBaseBrushTool::RegisterActions::__anon9ec04d170b02()
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — [this]
455 Вызывает IncreaseBrushStrengthAction()
```

<a id="sym-1444304"></a>

## UBaseBrushTool::RegisterActions::__anon9ec04d170c02

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 463 · function

```
UBaseBrushTool::RegisterActions::__anon9ec04d170c02()
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — [this]
463 Вызывает DecreaseBrushStrengthAction()
```

<a id="sym-1444305"></a>

## UBaseBrushTool::RecalculateBrushRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 470 · function

```
void UBaseBrushTool::RecalculateBrushRadius()
```

AST · строки 470–484

```
472 Объявляет — TInterval<float> ScaledBrushSizeRange(BrushRelativeSizeRange.Min/WorldToLocalScale, BrushRelativeSizeRange.Max/WorldToLocalScale);
474 Если (BrushProperties->bSpecifyRadius)
476   Записывает в CurrentBrushRadius значение BrushProperties->BrushRadius
477   Записывает в BrushProperties->BrushSize значение static_cast<float>( (2 * CurrentBrushRadius - ScaledBrushSizeRange.Min) / ScaledBrushSizeRange.Size() )
479 Иначе
481   Записывает в CurrentBrushRadius значение 0.5 * ScaledBrushSizeRange.Interpolate(BrushProperties->BrushSize)
482   Записывает в BrushProperties->BrushRadius значение static_cast<float>( CurrentBrushRadius )
```

<a id="sym-1444306"></a>

## UBaseBrushTool::OnBeginDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 487 · function

```
void UBaseBrushTool::OnBeginDrag(const FRay & Ray)
```

AST с фрагментами · строки 487–502

```
489 Объявляет — FHitResult OutHit;
490 Если (HitTest(Ray, OutHit))
492   Записывает в LastBrushStamp.Radius значение BrushProperties->BrushRadius
493   Записывает в LastBrushStamp.WorldPosition значение OutHit.ImpactPoint
494   Записывает в LastBrushStamp.WorldNormal значение OutHit.Normal
495   Записывает в LastBrushStamp.HitResult значение OutHit
496   Записывает в LastBrushStamp.Falloff значение BrushProperties->BrushFalloffAmount
499 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bInBrushStroke = true;
501 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1444307"></a>

## UBaseBrushTool::OnUpdateDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 504 · function

```
void UBaseBrushTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 504–515

```
506 Объявляет — FHitResult OutHit;
507 Если (HitTest(Ray, OutHit))
509   Записывает в LastBrushStamp.Radius значение BrushProperties->BrushRadius
510   Записывает в LastBrushStamp.WorldPosition значение OutHit.ImpactPoint
511   Записывает в LastBrushStamp.WorldNormal значение OutHit.Normal
512   Записывает в LastBrushStamp.HitResult значение OutHit
513   Записывает в LastBrushStamp.Falloff значение BrushProperties->BrushFalloffAmount
```

<a id="sym-1444308"></a>

## UBaseBrushTool::OnEndDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 517 · function

```
void UBaseBrushTool::OnEndDrag(const FRay & Ray)
```

AST с фрагментами · строки 517–522

```
519 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bInBrushStroke = false;
521 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1444309"></a>

## UBaseBrushTool::OnCancelDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 524 · function

```
void UBaseBrushTool::OnCancelDrag()
```

AST с фрагментами · строки 524–529

```
526 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bInBrushStroke = false;
528 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1444310"></a>

## UBaseBrushTool::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 531 · function

```
bool UBaseBrushTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 531–555

```
533 Если (BrushEditBehavior.IsValid())
535   Если (BrushEditBehavior->IsEditing())
537     Возвращает true
542   Вызывает BrushEditBehavior->ResetOrigin(DevicePos.ScreenPosition)
545 Объявляет — FHitResult OutHit;
546 Если (HitTest(DevicePos.WorldRay, OutHit))
548   Записывает в LastBrushStamp.Radius значение BrushProperties->BrushRadius
549   Записывает в LastBrushStamp.WorldPosition значение OutHit.ImpactPoint
550   Записывает в LastBrushStamp.WorldNormal значение OutHit.Normal
551   Записывает в LastBrushStamp.HitResult значение OutHit
552   Записывает в LastBrushStamp.Falloff значение BrushProperties->BrushFalloffAmount
554 Возвращает true
```

<a id="sym-1444311"></a>

## UBaseBrushTool::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 557 · function

```
void UBaseBrushTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 557–564

```
559 Если (bEnabled)
561   Вызывает UMeshSurfacePointTool::Render(RenderAPI)
562   Вызывает UpdateBrushStampIndicator()
```

<a id="sym-1444312"></a>

## UBaseBrushTool::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 566 · function

```
void UBaseBrushTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 566–573

```
568 Вызывает Super::DrawHUD(Canvas, RenderAPI)
569 Если (BrushEditBehavior.IsValid())
571   Вызывает BrushEditBehavior->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-1444313"></a>

## UBaseBrushTool::SetupBrushStampIndicator

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 577 · function

```
void UBaseBrushTool::SetupBrushStampIndicator()
```

AST · строки 577–585

```
579 Если (!BrushStampIndicator)
582   Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(BaseBrushIndicatorGizmoType, NewObject<UBrushStampIndicatorBuilder>())
583   Записывает в BrushStampIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UBrushStampIndicator>(BaseBrushIndicatorGizmoType, FString(), this)
```

<a id="sym-1444314"></a>

## UBaseBrushTool::UpdateBrushStampIndicator

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 587 · function

```
void UBaseBrushTool::UpdateBrushStampIndicator()
```

AST · строки 587–598

```
589 Если (BrushStampIndicator)
591   Если (BrushEditBehavior.IsValid())
593     Записывает в BrushStampIndicator->LineColor значение BrushEditBehavior->IsEditing() ? FLinearColor::White : FLinearColor::Green
596   Вызывает BrushStampIndicator->Update(BrushProperties->BrushRadius, LastBrushStamp.WorldPosition, LastBrushStamp.WorldNormal, BrushProperties->BrushFalloffAmount, BrushProperties->BrushStrength)
```

<a id="sym-1444315"></a>

## UBaseBrushTool::ShutdownBrushStampIndicator

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/BaseBrushTool.cpp, строка 600 · function

```
void UBaseBrushTool::ShutdownBrushStampIndicator()
```

AST · строки 600–608

```
602 Если (BrushStampIndicator)
604   Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(BrushStampIndicator)
605   Записывает в BrushStampIndicator значение nullptr
606   Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(BaseBrushIndicatorGizmoType)
```

<a id="sym-1444316"></a>

## UClickDragToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 17 · function

```
bool UClickDragToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-1444317"></a>

## UClickDragToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 22 · function

```
UInteractiveTool * UClickDragToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 22–26

```
24 Объявляет — UClickDragTool* NewTool = NewObject<UClickDragTool>(SceneState.ToolManager);
25 Возвращает NewTool
```

<a id="sym-1444318"></a>

## UClickDragTool::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 35 · function

```
void UClickDragTool::Setup()
```

AST · строки 35–43

```
37 Вызывает UInteractiveTool::Setup()
40 Объявляет — UClickDragInputBehavior* MouseBehavior = NewObject<UClickDragInputBehavior>();
41 Вызывает MouseBehavior->Initialize(this)
42 Вызывает AddInputBehavior(MouseBehavior)
```

<a id="sym-1444319"></a>

## UClickDragTool::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 46 · function

```
FInputRayHit UClickDragTool::CanBeginClickDragSequence(const FInputDeviceRay & ClickPos)
```

Возвращает результат FInputRayHit с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FInputRayHit(0.0f)
```

<a id="sym-1444320"></a>

## UClickDragTool::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 52 · function

```
void UClickDragTool::OnClickPress(const FInputDeviceRay & ClickPos)
```

AST · строки 52–59

```
55 Вызывает GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("OnClickPressMessage", "UClickDragTool::OnClickPress: clicked at ({0},{1})"), FText::AsNumber(ClickPos.ScreenPosition.X), FText::AsNumber(ClickPos.ScreenPosition.Y)), EToolMessageLevel::Internal)
```

<a id="sym-1444321"></a>

## UClickDragTool::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 61 · function

```
void UClickDragTool::OnClickDrag(const FInputDeviceRay & ClickPos)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1444322"></a>

## UClickDragTool::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 66 · function

```
void UClickDragTool::OnClickRelease(const FInputDeviceRay & ClickPos)
```

AST · строки 66–73

```
69 Вызывает GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("OnClickReleaseMessage", "UClickDragTool::OnClickRelease: released at ({0},{1})"), FText::AsNumber(ClickPos.ScreenPosition.X), FText::AsNumber(ClickPos.ScreenPosition.Y)), EToolMessageLevel::Internal)
```

<a id="sym-1444323"></a>

## UClickDragTool::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/ClickDragTool.cpp, строка 76 · function

```
void UClickDragTool::OnTerminateDragSequence()
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-1444324"></a>

## UMeshSurfacePointToolBuilder::GetTargetRequirements

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 24 · function

```
const FToolTargetTypeRequirements & UMeshSurfacePointToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FToolTargetTypeRequirements TypeRequirements(UPrimitiveComponentBackedTarget::StaticClass());
27 Возвращает TypeRequirements
```

<a id="sym-1444325"></a>

## UMeshSurfacePointToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 30 · function

```
bool UMeshSurfacePointToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 30–33

```
32 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-1444326"></a>

## UMeshSurfacePointToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 35 · function

```
UInteractiveTool * UMeshSurfacePointToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–40

```
37 Объявляет — UMeshSurfacePointTool* NewTool = CreateNewTool(SceneState);
38 Вызывает InitializeNewTool(NewTool, SceneState)
39 Возвращает NewTool
```

<a id="sym-1444327"></a>

## UMeshSurfacePointToolBuilder::CreateNewTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 42 · function

```
UMeshSurfacePointTool * UMeshSurfacePointToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–45

```
44 Возвращает NewObject<UMeshSurfacePointTool>(SceneState.ToolManager)
```

<a id="sym-1444328"></a>

## UMeshSurfacePointToolBuilder::InitializeNewTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 47 · function

```
void UMeshSurfacePointToolBuilder::InitializeNewTool(UMeshSurfacePointTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 47–54

```
49 Объявляет — UToolTarget* Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
50 Вызывает check(Target)
51 Вызывает NewTool->SetTarget(Target)
52 Вызывает NewTool->SetStylusAPI(this->StylusAPI)
53 Вызывает NewTool->SetWorld(SceneState.World)
```

<a id="sym-1444329"></a>

## UMeshSurfacePointTool::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 59 · function

```
void UMeshSurfacePointTool::Setup()
```

AST · строки 59–78

```
61 Вызывает UInteractiveTool::Setup()
63 Записывает в bShiftToggle значение false
64 Записывает в bCtrlToggle значение false
67 Объявляет — UClickDragInputBehavior* DragBehavior = NewObject<UClickDragInputBehavior>();
68 Вызывает DragBehavior->Modifiers.RegisterModifier(ShiftModifier, FInputDeviceState::IsShiftKeyDown)
69 Вызывает DragBehavior->Modifiers.RegisterModifier(CtrlModifier, FInputDeviceState::IsCtrlKeyDown)
70 Вызывает DragBehavior->Initialize(this)
71 Вызывает AddInputBehavior(DragBehavior)
73 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
74 Вызывает HoverBehavior->Modifiers.RegisterModifier(ShiftModifier, FInputDeviceState::IsShiftKeyDown)
75 Вызывает HoverBehavior->Modifiers.RegisterModifier(CtrlModifier, FInputDeviceState::IsCtrlKeyDown)
76 Вызывает HoverBehavior->Initialize(this)
77 Вызывает AddInputBehavior(HoverBehavior)
```

<a id="sym-1444330"></a>

## UMeshSurfacePointTool::SetStylusAPI

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 80 · function

```
void UMeshSurfacePointTool::SetStylusAPI(IToolStylusStateProviderAPI * StylusAPIIn)
```

Выполняет присваивание this->StylusAPI из StylusAPIIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в this->StylusAPI значение StylusAPIIn
```

<a id="sym-1444331"></a>

## UMeshSurfacePointTool::HitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 85 · function

```
bool UMeshSurfacePointTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 85–88

```
87 Возвращает Cast<IPrimitiveComponentBackedTarget>(Target)->HitTestComponent(Ray, OutHit)
```

<a id="sym-1444332"></a>

## UMeshSurfacePointTool::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 91 · function

```
bool UMeshSurfacePointTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

AST · строки 91–100

```
93 Объявляет — FHitResult HitResult;
94 Если (HitTest(WorldRay, HitResult))
96   Записывает в PointOut значение HitResult.ImpactPoint
97   Возвращает true
99 Возвращает false
```

<a id="sym-1444333"></a>

## UMeshSurfacePointTool::OnBeginDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 104 · function

```
void UMeshSurfacePointTool::OnBeginDrag(const FRay & Ray)
```

AST · строки 104–107

```
105 Пустое тело функции.
```

<a id="sym-1444334"></a>

## UMeshSurfacePointTool::OnUpdateDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 110 · function

```
void UMeshSurfacePointTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 110–120

```
112 Объявляет — FHitResult OutHit;
113 Если ( HitTest(Ray, OutHit) )
115   Вызывает GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("OnUpdateDragMessage", "UMeshSurfacePointTool::OnUpdateDrag: Hit triangle index {0} at ray distance {1}"), FText::AsNumber(OutHit.FaceIndex), FText::AsNumber(OutHit.Distance)), EToolMessageLevel::Internal)
```

<a id="sym-1444335"></a>

## UMeshSurfacePointTool::OnEndDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 122 · function

```
void UMeshSurfacePointTool::OnEndDrag(const FRay & Ray)
```

AST · строки 122–125

```
123 Пустое тело функции.
```

<a id="sym-1444336"></a>

## UMeshSurfacePointTool::SetShiftToggle

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 128 · function

```
void UMeshSurfacePointTool::SetShiftToggle(bool bShiftDown)
```

Выполняет присваивание bShiftToggle из bShiftDown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в bShiftToggle значение bShiftDown
```

<a id="sym-1444337"></a>

## UMeshSurfacePointTool::SetCtrlToggle

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 133 · function

```
void UMeshSurfacePointTool::SetCtrlToggle(bool bCtrlDown)
```

Выполняет присваивание bCtrlToggle из bCtrlDown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в bCtrlToggle значение bCtrlDown
```

<a id="sym-1444338"></a>

## UMeshSurfacePointTool::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 140 · function

```
void UMeshSurfacePointTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 140–150

```
142 Если (ModifierID == ShiftModifier)
144   Записывает в bShiftToggle значение bIsOn
146 Иначе
146   Если (ModifierID == CtrlModifier)
148     Записывает в bCtrlToggle значение bIsOn
```

<a id="sym-1444339"></a>

## UMeshSurfacePointTool::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 153 · function

```
FInputRayHit UMeshSurfacePointTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 153–161

```
155 Объявляет — FHitResult OutHit;
156 Если (HitTest(PressPos.WorldRay, OutHit))
158   Возвращает FInputRayHit(OutHit.Distance)
160 Возвращает FInputRayHit()
```

<a id="sym-1444340"></a>

## UMeshSurfacePointTool::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 163 · function

```
void UMeshSurfacePointTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 163–167

```
165 Записывает в LastWorldRay значение PressPos.WorldRay
166 Вызывает OnBeginDrag(PressPos.WorldRay)
```

<a id="sym-1444341"></a>

## UMeshSurfacePointTool::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 169 · function

```
void UMeshSurfacePointTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 169–173

```
171 Записывает в LastWorldRay значение DragPos.WorldRay
172 Вызывает OnUpdateDrag(DragPos.WorldRay)
```

<a id="sym-1444342"></a>

## UMeshSurfacePointTool::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 175 · function

```
void UMeshSurfacePointTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 175–179

```
177 Записывает в LastWorldRay значение ReleasePos.WorldRay
178 Вызывает OnEndDrag(ReleasePos.WorldRay)
```

<a id="sym-1444343"></a>

## UMeshSurfacePointTool::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 181 · function

```
void UMeshSurfacePointTool::OnTerminateDragSequence()
```

Передаёт управление OnCancelDrag без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает OnCancelDrag()
```

<a id="sym-1444344"></a>

## UMeshSurfacePointTool::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 189 · function

```
FInputRayHit UMeshSurfacePointTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 189–198

```
191 Записывает в LastWorldRay значение PressPos.WorldRay
192 Объявляет — FHitResult OutHit;
193 Если (HitTest(PressPos.WorldRay, OutHit))
195   Возвращает FInputRayHit(OutHit.Distance)
197 Возвращает FInputRayHit()
```

<a id="sym-1444345"></a>

## UMeshSurfacePointTool::GetCurrentDevicePressure

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 201 · function

```
float UMeshSurfacePointTool::GetCurrentDevicePressure() const
```

AST · строки 201–204

```
203 Возвращает (StylusAPI != nullptr) ? FMath::Clamp(StylusAPI->GetCurrentPressure(), 0.0f, 1.0f) : 1.0f
```

<a id="sym-1444346"></a>

## UMeshSurfacePointTool::SetWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 206 · function

```
void UMeshSurfacePointTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в TargetWorld значение World
```

<a id="sym-1444347"></a>

## UMeshSurfacePointTool::GetTargetWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/MeshSurfacePointTool.cpp, строка 211 · function

```
UWorld * UMeshSurfacePointTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает TargetWorld.Get()
```

<a id="sym-1444348"></a>

## USingleClickToolBuilder::CanBuildTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleClickTool.cpp, строка 16 · function

```
bool USingleClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-1444349"></a>

## USingleClickToolBuilder::BuildTool

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleClickTool.cpp, строка 21 · function

```
UInteractiveTool * USingleClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 21–25

```
23 Объявляет — USingleClickTool* NewTool = NewObject<USingleClickTool>(SceneState.ToolManager);
24 Возвращает NewTool
```

<a id="sym-1444350"></a>

## USingleClickTool::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleClickTool.cpp, строка 34 · function

```
void USingleClickTool::Setup()
```

AST · строки 34–42

```
36 Вызывает UInteractiveTool::Setup()
39 Объявляет — USingleClickInputBehavior* MouseBehavior = NewObject<USingleClickInputBehavior>();
40 Вызывает MouseBehavior->Initialize(this)
41 Вызывает AddInputBehavior(MouseBehavior)
```

<a id="sym-1444351"></a>

## USingleClickTool::IsHitByClick

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleClickTool.cpp, строка 45 · function

```
FInputRayHit USingleClickTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат FInputRayHit с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FInputRayHit(0.0f)
```

<a id="sym-1444352"></a>

## USingleClickTool::OnClicked

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleClickTool.cpp, строка 51 · function

```
void USingleClickTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 51–58

```
54 Вызывает GetToolManager()->DisplayMessage( FText::Format(LOCTEXT("OnClickedMessage", "USingleClickTool::OnClicked at ({0},{1})"), FText::AsNumber(ClickPos.ScreenPosition.X), FText::AsNumber(ClickPos.ScreenPosition.Y)), EToolMessageLevel::Internal )
```

<a id="sym-1444353"></a>

## USingleSelectionTool::SupportsWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleSelectionTool.cpp, строка 12 · function

```
bool USingleSelectionTool::SupportsWorldSpaceFocusBox()
```

AST · строки 12–15

```
14 Возвращает Target && Cast<ISceneComponentBackedTarget>(Target) != nullptr
```

<a id="sym-1444354"></a>

## USingleSelectionTool::GetWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleSelectionTool.cpp, строка 18 · function

```
FBox USingleSelectionTool::GetWorldSpaceFocusBox()
```

AST · строки 18–33

```
20 Если (Target)
22   Объявляет — ISceneComponentBackedTarget* PrimTarget = Cast<ISceneComponentBackedTarget>(Target);
23   Если (PrimTarget)
25     Объявляет — USceneComponent* Component = PrimTarget->GetOwnerSceneComponent();
26     Если (Component)
28       Возвращает Component->Bounds.GetBox()
32 Возвращает FBox()
```

<a id="sym-1444355"></a>

## USingleSelectionTool::SupportsWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleSelectionTool.cpp, строка 36 · function

```
bool USingleSelectionTool::SupportsWorldSpaceFocusPoint()
```

AST · строки 36–40

```
38 Возвращает Target && Cast<IPrimitiveComponentBackedTarget>(Target) != nullptr
```

<a id="sym-1444356"></a>

## USingleSelectionTool::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Private/BaseTools/SingleSelectionTool.cpp, строка 41 · function

```
bool USingleSelectionTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

AST · строки 41–57

```
43 Если (Target)
45   Объявляет — IPrimitiveComponentBackedTarget* PrimTarget = Cast<IPrimitiveComponentBackedTarget>(Target);
46   Если (PrimTarget)
48     Объявляет — FHitResult HitResult;
49     Если (PrimTarget->HitTestComponent(WorldRay, HitResult))
51       Записывает в PointOut значение HitResult.ImpactPoint
52       Возвращает true
56 Возвращает false
```

<a id="sym-1444357"></a>

## FComponentWorldTransformChange::FComponentWorldTransformChange

Source/Runtime/InteractiveToolsFramework/Private/Changes/TransformChange.cpp, строка 6 · function

```
FComponentWorldTransformChange::FComponentWorldTransformChange()
```

AST · строки 6–9

```
8 Записывает в FromWorldTransform значение ToWorldTransform = FTransform::Identity
```

<a id="sym-1444358"></a>

## FComponentWorldTransformChange::FComponentWorldTransformChange

Source/Runtime/InteractiveToolsFramework/Private/Changes/TransformChange.cpp, строка 11 · function

```
FComponentWorldTransformChange::FComponentWorldTransformChange(const FTransform & From,const FTransform & To)
```

AST · строки 11–15

```
13 Записывает в FromWorldTransform значение From
14 Записывает в ToWorldTransform значение To
```

<a id="sym-1444359"></a>

## FComponentWorldTransformChange::Apply

Source/Runtime/InteractiveToolsFramework/Private/Changes/TransformChange.cpp, строка 17 · function

```
void FComponentWorldTransformChange::Apply(UObject * Object)
```

AST · строки 17–26

```
19 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(Object);
20 Вызывает SceneComponent->SetWorldTransform(ToWorldTransform)
22 Если (OnChangeAppliedFunc)
24   Вызывает OnChangeAppliedFunc(this, Object, true)
```

<a id="sym-1444360"></a>

## FComponentWorldTransformChange::Revert

Source/Runtime/InteractiveToolsFramework/Private/Changes/TransformChange.cpp, строка 28 · function

```
void FComponentWorldTransformChange::Revert(UObject * Object)
```

AST · строки 28–37

```
30 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(Object);
31 Вызывает SceneComponent->SetWorldTransform(FromWorldTransform)
33 Если (OnChangeAppliedFunc)
35   Вызывает OnChangeAppliedFunc(this, Object, false)
```

<a id="sym-1444361"></a>

## FComponentWorldTransformChange::ToString

Source/Runtime/InteractiveToolsFramework/Private/Changes/TransformChange.cpp, строка 40 · function

```
FString FComponentWorldTransformChange::ToString() const
```

Возвращает результат FString с аргументами "Transform Change". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FString("Transform Change")
```

<a id="sym-1444362"></a>

## AddComponentTargetFactory

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 18 · function

```
int32 AddComponentTargetFactory(TUniquePtr<FComponentTargetFactory> Factory)
```

AST · строки 18–23

```
20 Объявляет — int32 NewFactoryKey = FactoryUniqueKeyGenerator++;
21 Вызывает Factories.Add(NewFactoryKey, MoveTemp(Factory))
22 Возвращает NewFactoryKey
```

<a id="sym-1444363"></a>

## FindComponentTargetFactoryByKey

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 26 · function

```
FComponentTargetFactory * FindComponentTargetFactoryByKey(int32 Key)
```

AST · строки 26–30

```
28 Объявляет — TUniquePtr<FComponentTargetFactory>* Found = Factories.Find(Key);
29 Возвращает (Found != nullptr) ? Found->Get() : nullptr
```

<a id="sym-1444364"></a>

## RemoveComponentTargetFactoryByKey

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 33 · function

```
bool RemoveComponentTargetFactoryByKey(int32 Key)
```

AST · строки 33–36

```
35 Возвращает Factories.Remove(Key) != 0
```

<a id="sym-1444365"></a>

## RemoveAllComponentTargetFactoryies

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 38 · function

```
void RemoveAllComponentTargetFactoryies()
```

Передаёт управление Factories.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Factories.Reset()
```

<a id="sym-1444366"></a>

## CanMakeComponentTarget

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 44 · function

```
bool CanMakeComponentTarget(UActorComponent * Component)
```

AST · строки 44–54

```
46 Перебор — for ( const auto& FactoryPair : Factories )
48   Если (FactoryPair.Value->CanBuild(Component) )
50     Возвращает true
53 Возвращает false
```

<a id="sym-1444367"></a>

## MakeComponentTarget

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 56 · function

```
TUniquePtr<FPrimitiveComponentTarget> MakeComponentTarget(UPrimitiveComponent * Component)
```

AST · строки 56–66

```
58 Перебор — for (const auto& FactoryPair : Factories)
60   Если (FactoryPair.Value->CanBuild( Component ) )
62     Возвращает FactoryPair.Value->Build( Component )
65 Возвращает {}
```

<a id="sym-1444368"></a>

## FPrimitiveComponentTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 70 · function

```
bool FPrimitiveComponentTarget::IsValid() const
```

AST · строки 70–73

```
72 Возвращает IsValidChecked(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel()
```

<a id="sym-1444369"></a>

## FPrimitiveComponentTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 75 · function

```
AActor * FPrimitiveComponentTarget::GetOwnerActor() const
```

AST · строки 75–78

```
77 Возвращает IsValid() ? Component->GetOwner() : nullptr
```

<a id="sym-1444370"></a>

## FPrimitiveComponentTarget::GetOwnerComponent

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 80 · function

```
UPrimitiveComponent * FPrimitiveComponentTarget::GetOwnerComponent() const
```

AST · строки 80–83

```
82 Возвращает IsValid() ? Component : nullptr
```

<a id="sym-1444371"></a>

## FPrimitiveComponentTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 86 · function

```
void FPrimitiveComponentTarget::SetOwnerVisibility(bool bVisible) const
```

AST · строки 86–92

```
88 Если (IsValid())
90   Вызывает Component->SetVisibility(bVisible)
```

<a id="sym-1444372"></a>

## FPrimitiveComponentTarget::GetNumMaterials

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 95 · function

```
int32 FPrimitiveComponentTarget::GetNumMaterials() const
```

AST · строки 95–98

```
97 Возвращает IsValid() ? Component->GetNumMaterials() : 0
```

<a id="sym-1444373"></a>

## FPrimitiveComponentTarget::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 100 · function

```
UMaterialInterface * FPrimitiveComponentTarget::GetMaterial(int32 MaterialIndex) const
```

AST · строки 100–103

```
102 Возвращает IsValid() ? Component->GetMaterial(MaterialIndex) : nullptr
```

<a id="sym-1444374"></a>

## FPrimitiveComponentTarget::GetMaterialSet

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 105 · function

```
void FPrimitiveComponentTarget::GetMaterialSet(FComponentMaterialSet & MaterialSetOut,bool bAssetMaterials) const
```

AST · строки 105–116

```
107 Если (IsValid())
109   Объявляет — int32 NumMaterials = Component->GetNumMaterials();
110   Вызывает MaterialSetOut.Materials.SetNum(NumMaterials)
111   Цикл — for (int32 k = 0; k < NumMaterials; ++k)
113     Записывает в MaterialSetOut.Materials[k] значение Component->GetMaterial(k)
```

<a id="sym-1444375"></a>

## FPrimitiveComponentTarget::CommitMaterialSetUpdate

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 119 · function

```
void FPrimitiveComponentTarget::CommitMaterialSetUpdate(const FComponentMaterialSet & MaterialSet,bool bApplyToAsset)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает check(false)
```

<a id="sym-1444376"></a>

## FPrimitiveComponentTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 127 · function

```
FTransform FPrimitiveComponentTarget::GetWorldTransform() const
```

AST · строки 127–130

```
129 Возвращает IsValid() ? Component->GetComponentTransform() : FTransform::Identity
```

<a id="sym-1444377"></a>

## FPrimitiveComponentTarget::HitTest

Source/Runtime/InteractiveToolsFramework/Private/ComponentSourceInterfaces.cpp, строка 132 · function

```
bool FPrimitiveComponentTarget::HitTest(const FRay & WorldRay,FHitResult & OutHit) const
```

AST · строки 132–140

```
134 Объявляет — FVector End = WorldRay.PointAt(HALF_WORLD_MAX);
135 Если (IsValid() && Component->LineTraceComponent(OutHit, WorldRay.Origin, End, FCollisionQueryParams(SCENE_QUERY_STAT(HitTest), true)))
137   Возвращает true
139 Возвращает false
```

<a id="sym-1444378"></a>

## UContextObjectStore::FindContextByClass

Source/Runtime/InteractiveToolsFramework/Private/ContextObjectStore.cpp, строка 7 · function

```
UObject * UContextObjectStore::FindContextByClass(UClass * InClass) const
```

AST · строки 7–36

```
9 Если (InClass->HasAnyClassFlags(CLASS_Interface))
11   Перебор — for (UObject* ContextObject : ContextObjects)
13     Если (ContextObject && ContextObject->GetClass()->ImplementsInterface(InClass))
15       Возвращает ContextObject
19 Иначе
21   Перебор — for (UObject* ContextObject : ContextObjects)
23     Если (ContextObject && ContextObject->IsA(InClass))
25       Возвращает ContextObject
30 Если (UContextObjectStore* ParentStore = Cast<UContextObjectStore>(GetOuter()))
32   Возвращает ParentStore->FindContextByClass(InClass)
35 Возвращает nullptr
```

<a id="sym-1444379"></a>

## UContextObjectStore::AddContextObject

Source/Runtime/InteractiveToolsFramework/Private/ContextObjectStore.cpp, строка 38 · function

```
bool UContextObjectStore::AddContextObject(UObject * InContextObject)
```

AST · строки 38–46

```
40 Если (InContextObject)
42   Возвращает ContextObjects.AddUnique(InContextObject) != INDEX_NONE
45 Возвращает false
```

<a id="sym-1444380"></a>

## UContextObjectStore::RemoveContextObject

Source/Runtime/InteractiveToolsFramework/Private/ContextObjectStore.cpp, строка 48 · function

```
bool UContextObjectStore::RemoveContextObject(UObject * InContextObject)
```

AST · строки 48–51

```
50 Возвращает ContextObjects.RemoveSingle(InContextObject) != 0
```

<a id="sym-1444381"></a>

## UContextObjectStore::RemoveContextObjectsOfType

Source/Runtime/InteractiveToolsFramework/Private/ContextObjectStore.cpp, строка 53 · function

```
bool UContextObjectStore::RemoveContextObjectsOfType(const UClass * InClass)
```

AST · строки 53–59

```
55 Возвращает (ContextObjects.RemoveAll([InClass](UObject* InObject) { return InObject->IsA(InClass); }) > 0)
```

<a id="sym-1444382"></a>

## UContextObjectStore::RemoveContextObjectsOfType::__anon28cb1ee80102

Source/Runtime/InteractiveToolsFramework/Private/ContextObjectStore.cpp, строка 56 · function

```
UContextObjectStore::RemoveContextObjectsOfType::__anon28cb1ee80102(UObject* InObject)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [InClass]
57 Возвращает InObject->IsA(InClass)
```

<a id="sym-1444383"></a>

## UContextObjectStore::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/ContextObjectStore.cpp, строка 61 · function

```
void UContextObjectStore::Shutdown()
```

Передаёт управление ContextObjects.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ContextObjects.Empty()
```

<a id="sym-1444384"></a>

## operator <

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 9 · function

```
bool operator <(const FInputCaptureRequest & l,const FInputCaptureRequest & r)
```

AST · строки 9–19

```
11 Если (l.Source->GetPriority() == r.Source->GetPriority())
13   Возвращает l.HitDepth < r.HitDepth
15 Иначе
17   Возвращает l.Source->GetPriority() < r.Source->GetPriority()
```

<a id="sym-1444385"></a>

## UInputBehavior::UInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 23 · function

```
UInputBehavior::UInputBehavior()
```

AST · строки 23–26

```
25 Записывает в DefaultPriority значение FInputCapturePriority(100)
```

<a id="sym-1444386"></a>

## UInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 28 · function

```
FInputCapturePriority UInputBehavior::GetPriority()
```

AST · строки 28–31

```
30 Возвращает DefaultPriority
```

<a id="sym-1444387"></a>

## UInputBehavior::SetDefaultPriority

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 33 · function

```
void UInputBehavior::SetDefaultPriority(const FInputCapturePriority & Priority)
```

Выполняет присваивание DefaultPriority из Priority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в DefaultPriority значение Priority
```

<a id="sym-1444388"></a>

## UInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 38 · function

```
EInputDevices UInputBehavior::GetSupportedDevices()
```

AST · строки 38–41

```
40 Возвращает EInputDevices::Mouse
```

<a id="sym-1444389"></a>

## UInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 44 · function

```
FInputCaptureRequest UInputBehavior::WantsCapture(const FInputDeviceState & input)
```

Возвращает результат FInputCaptureRequest::Ignore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1444390"></a>

## UInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 49 · function

```
FInputCaptureUpdate UInputBehavior::BeginCapture(const FInputDeviceState & input,EInputCaptureSide eSide)
```

Возвращает результат FInputCaptureUpdate::Ignore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FInputCaptureUpdate::Ignore()
```

<a id="sym-1444391"></a>

## UInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 54 · function

```
FInputCaptureUpdate UInputBehavior::UpdateCapture(const FInputDeviceState & input,const FInputCaptureData & data)
```

Возвращает результат FInputCaptureUpdate::End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1444392"></a>

## UInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 59 · function

```
void UInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

AST · строки 59–62

```
61 Завершает вызов без значения
```

<a id="sym-1444393"></a>

## UInputBehavior::WantsHoverEvents

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 65 · function

```
bool UInputBehavior::WantsHoverEvents()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–68

```
67 Возвращает false
```

<a id="sym-1444394"></a>

## UInputBehavior::WantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 70 · function

```
FInputCaptureRequest UInputBehavior::WantsHoverCapture(const FInputDeviceState & input)
```

Возвращает результат FInputCaptureRequest::Ignore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1444395"></a>

## UInputBehavior::BeginHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 76 · function

```
FInputCaptureUpdate UInputBehavior::BeginHoverCapture(const FInputDeviceState & input,EInputCaptureSide eSide)
```

Возвращает результат FInputCaptureUpdate::Ignore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FInputCaptureUpdate::Ignore()
```

<a id="sym-1444396"></a>

## UInputBehavior::UpdateHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 82 · function

```
FInputCaptureUpdate UInputBehavior::UpdateHoverCapture(const FInputDeviceState & input)
```

Возвращает результат FInputCaptureUpdate::End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1444397"></a>

## UInputBehavior::EndHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 87 · function

```
void UInputBehavior::EndHoverCapture()
```

AST · строки 87–90

```
89 Завершает вызов без значения
```

<a id="sym-1444398"></a>

## UInputBehavior::WantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 92 · function

```
bool UInputBehavior::WantsForceEndCapture()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-1444399"></a>

## UInputBehavior::AllowsCaptureStealing

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 97 · function

```
bool UInputBehavior::AllowsCaptureStealing()
```

AST · строки 97–100

```
99 Возвращает CaptureStealing.IsSet() ? CaptureStealing.Get() : false
```

<a id="sym-1444400"></a>

## UInputBehavior::SetAllowsCaptureStealing

Source/Runtime/InteractiveToolsFramework/Private/InputBehavior.cpp, строка 102 · function

```
void UInputBehavior::SetAllowsCaptureStealing(TAttribute<bool> InAllowsCaptureStealing)
```

Выполняет присваивание CaptureStealing из InAllowsCaptureStealing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в CaptureStealing значение InAllowsCaptureStealing
```

<a id="sym-1444401"></a>

## UE::ITF::Private::UseInputBindingComplexity

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorBindingComplexity.h, строка 8 · prototype

```
bool UE::ITF::Private::UseInputBindingComplexity()
```

[Разбор связанной реализации](symbols-1445.md#sym-1444418)

<a id="sym-1444402"></a>

## UInputBehaviorSet::UInputBehaviorSet

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 8 · function

```
UInputBehaviorSet::UInputBehaviorSet()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1444403"></a>

## UInputBehaviorSet::~UInputBehaviorSet

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 12 · function

```
UInputBehaviorSet::~UInputBehaviorSet()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1444404"></a>

## UInputBehaviorSet::IsEmpty

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 17 · function

```
bool UInputBehaviorSet::IsEmpty() const
```

AST · строки 17–20

```
19 Возвращает Behaviors.Num() == 0
```

<a id="sym-1444405"></a>

## UInputBehaviorSet::Add

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 22 · function

```
void UInputBehaviorSet::Add(UInputBehavior * Behavior,void * Source,const FString & Group)
```

AST · строки 22–34

```
27 Объявляет — FBehaviorInfo Info;
28 Записывает в Info.Behavior значение Behavior
29 Записывает в Info.Source значение Source
30 Записывает в Info.Group значение Group
32 Вызывает Behaviors.Add(Info)
33 Вызывает BehaviorsModified()
```

<a id="sym-1444406"></a>

## UInputBehaviorSet::Add

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 37 · function

```
void UInputBehaviorSet::Add(const UInputBehaviorSet * OtherSet,void * NewSource,const FString & NewGroup)
```

AST · строки 37–51

```
39 Перебор — for (const FBehaviorInfo& OtherInfo : OtherSet->Behaviors)
41   Объявляет — FBehaviorInfo Info;
42   Записывает в Info.Behavior значение OtherInfo.Behavior
43   Записывает в Info.Source значение (NewSource == nullptr) ? OtherInfo.Source : NewSource
44   Записывает в Info.Group значение (NewGroup.IsEmpty()) ? OtherInfo.Group : NewGroup
45   Вызывает Behaviors.Add(Info)
47 Если (OtherSet->Behaviors.Num() > 0)
49   Вызывает BehaviorsModified()
```

<a id="sym-1444407"></a>

## UInputBehaviorSet::Remove

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 54 · function

```
bool UInputBehaviorSet::Remove(UInputBehavior * behavior)
```

AST · строки 54–65

```
56 Объявляет — int32 idx = Behaviors.IndexOfByPredicate( [behavior] (const FBehaviorInfo& b) { return b.Behavior == behavior; } );
59 Если ( idx != INDEX_NONE )
60   Вызывает Behaviors.RemoveAt(idx)
61   Вызывает BehaviorsModified()
62   Возвращает true
64 Возвращает false
```

<a id="sym-1444408"></a>

## UInputBehaviorSet::Remove::__anonabf7bacb0102

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 57 · function

```
UInputBehaviorSet::Remove::__anonabf7bacb0102(const FBehaviorInfo& b)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [behavior]
57 Возвращает b.Behavior == behavior
```

<a id="sym-1444409"></a>

## UInputBehaviorSet::RemoveByGroup

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 68 · function

```
bool UInputBehaviorSet::RemoveByGroup(const FString & Group)
```

AST · строки 68–78

```
70 Объявляет — int RemovedCount = Behaviors.RemoveAll( [Group](const FBehaviorInfo& b) { return b.Group == Group; } );
73 Если (RemovedCount > 0)
75   Вызывает BehaviorsModified()
77 Возвращает (RemovedCount > 0)
```

<a id="sym-1444410"></a>

## UInputBehaviorSet::RemoveByGroup::__anonabf7bacb0202

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 71 · function

```
UInputBehaviorSet::RemoveByGroup::__anonabf7bacb0202(const FBehaviorInfo& b)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [Group]
71 Возвращает b.Group == Group
```

<a id="sym-1444411"></a>

## UInputBehaviorSet::RemoveBySource

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 82 · function

```
bool UInputBehaviorSet::RemoveBySource(void * Source)
```

AST · строки 82–92

```
84 Объявляет — int RemovedCount = Behaviors.RemoveAll( [Source](const FBehaviorInfo& b) { return b.Source == Source; } );
87 Если (RemovedCount > 0)
89   Вызывает BehaviorsModified()
91 Возвращает (RemovedCount > 0)
```

<a id="sym-1444412"></a>

## UInputBehaviorSet::RemoveBySource::__anonabf7bacb0302

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 85 · function

```
UInputBehaviorSet::RemoveBySource::__anonabf7bacb0302(const FBehaviorInfo& b)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [Source]
85 Возвращает b.Source == Source
```

<a id="sym-1444413"></a>

## UInputBehaviorSet::RemoveAll

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 95 · function

```
void UInputBehaviorSet::RemoveAll()
```

AST · строки 95–99

```
97 Вызывает Behaviors.Reset()
98 Вызывает BehaviorsModified()
```

<a id="sym-1444414"></a>

## UInputBehaviorSet::CollectWantsCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 102 · function

```
void UInputBehaviorSet::CollectWantsCapture(const FInputDeviceState & input,TArray<FInputCaptureRequest> & result)
```

AST · строки 102–117

```
104 Перебор — for (FBehaviorInfo& BehaviorInfo : Behaviors)
107   Если (SupportsInputType(BehaviorInfo.Behavior, input))
109     Объявляет — FInputCaptureRequest request = BehaviorInfo.Behavior->WantsCapture(input);
110     Если ( request.Type != EInputCaptureRequestType::Ignore )
112       Записывает в request.Owner значение BehaviorInfo.Source
113       Вызывает result.Add(request)
```

<a id="sym-1444415"></a>

## UInputBehaviorSet::CollectWantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 121 · function

```
void UInputBehaviorSet::CollectWantsHoverCapture(const FInputDeviceState & input,TArray<FInputCaptureRequest> & result)
```

AST · строки 121–136

```
123 Перебор — for (FBehaviorInfo& BehaviorInfo : Behaviors)
126   Если (BehaviorInfo.Behavior->WantsHoverEvents() && SupportsInputType(BehaviorInfo.Behavior, input))
128     Объявляет — FInputCaptureRequest request = BehaviorInfo.Behavior->WantsHoverCapture(input);
129     Если (request.Type != EInputCaptureRequestType::Ignore)
131       Записывает в request.Owner значение BehaviorInfo.Source
132       Вызывает result.Add(request)
```

<a id="sym-1444416"></a>

## UInputBehaviorSet::CollectWantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 138 · function

```
void UInputBehaviorSet::CollectWantsForceEndCapture(TArray<UInputBehavior * > & ResultOut)
```

AST · строки 138–150

```
140 Перебор — for (const FBehaviorInfo& BehaviorInfo : Behaviors)
142   Если (UInputBehavior* const Behavior = BehaviorInfo.Behavior)
144     Если (Behavior->WantsForceEndCapture())
146       Вызывает ResultOut.Add(Behavior)
```

<a id="sym-1444417"></a>

## UInputBehaviorSet::BehaviorsModified

Source/Runtime/InteractiveToolsFramework/Private/InputBehaviorSet.cpp, строка 152 · function

```
void UInputBehaviorSet::BehaviorsModified()
```

Передаёт управление Behaviors.StableSort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–159

```
155 Вызывает Behaviors.StableSort()
```

<a id="sym-1444418"></a>

## UE::ITF::Private::UseInputBindingComplexity

Source/Runtime/InteractiveToolsFramework/Private/InputBindingComplexity.cpp, строка 16 · function

```
bool UE::ITF::Private::UseInputBindingComplexity()
```

Результат определяет оператор > для левого операнда ITFWideBindingComplexityPriority и правого операнда 0.

AST · строки 16–19

```
18 Возвращает ITFWideBindingComplexityPriority > 0
```

<a id="sym-1444419"></a>

## UInputRouter::UInputRouter

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 12 · function

```
UInputRouter::UInputRouter()
```

AST · строки 12–31

```
14 Записывает в ActiveLeftCapture значение nullptr
15 Записывает в ActiveLeftCaptureOwner значение nullptr
16 Записывает в ActiveRightCapture значение nullptr
17 Записывает в ActiveRightCaptureOwner значение nullptr
18 Записывает в ActiveKeyboardCapture значение nullptr
19 Записывает в ActiveKeyboardCaptureOwner значение nullptr
21 Записывает в bAutoInvalidateOnHover значение false
22 Записывает в bAutoInvalidateOnCapture значение false
24 Записывает в ActiveInputBehaviors значение NewObject<UInputBehaviorSet>(this, "InputBehaviors")
26 Если (FSlateApplication::IsInitialized())
29   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().AddUObject(this, &UInputRouter::OnApplicationFocusChanged)
```

<a id="sym-1444420"></a>

## UInputRouter::Initialize

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 35 · function

```
void UInputRouter::Initialize(IToolsContextTransactionsAPI * TransactionsAPIIn)
```

Выполняет присваивание this->TransactionsAPI из TransactionsAPIIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в this->TransactionsAPI значение TransactionsAPIIn
```

<a id="sym-1444421"></a>

## UInputRouter::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 40 · function

```
void UInputRouter::Shutdown()
```

Выполняет присваивание this->TransactionsAPI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в this->TransactionsAPI значение nullptr
```

<a id="sym-1444422"></a>

## UInputRouter::RegisterSource

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 48 · function

```
void UInputRouter::RegisterSource(IInputBehaviorSource * Source)
```

AST · строки 48–51

```
50 Вызывает ActiveInputBehaviors->Add(Source->GetInputBehaviors(), Source)
```

<a id="sym-1444423"></a>

## UInputRouter::DeregisterSource

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 54 · function

```
void UInputRouter::DeregisterSource(IInputBehaviorSource * Source)
```

AST · строки 54–59

```
56 Вызывает ForceTerminateSource(Source)
58 Вызывает ActiveInputBehaviors->RemoveBySource(Source)
```

<a id="sym-1444424"></a>

## UInputRouter::PostInputEvent

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 62 · function

```
bool UInputRouter::PostInputEvent(const FInputDeviceState & Input)
```

AST · строки 62–118

```
64 Если (ActiveInputBehaviors->IsEmpty())
66   Возвращает false
69 Если (Input.IsFromDevice(EInputDevices::Mouse))
71   Объявляет — const bool bHadMouseCapture = HasActiveMouseCapture();
72   Вызывает PostInputEvent_Mouse(Input)
73   Записывает в LastMouseInputState значение Input
74   Возвращает HasActiveMouseCapture() || bHadMouseCapture
76 Иначе
76   Если (Input.IsFromDevice(EInputDevices::Keyboard))
80     Если ( (HasActiveMouseCapture() || ActiveLeftHoverCapture != nullptr) && Input.Keyboard.ActiveKey.Button.IsModifierKey() )
83       Если ((LastMouseInputState.bAltKeyDown != Input.bAltKeyDown) || (LastMouseInputState.bShiftKeyDown != Input.bShiftKeyDown) || (LastMouseInputState.bCtrlKeyDown != Input.bCtrlKeyDown) || (LastMouseInputState.bCmdKeyDown != Input.bCmdKeyDown))
88         Вызывает LastMouseInputState.SetModifierKeyStates(Input.bShiftKeyDown, Input.bAltKeyDown, Input.bCtrlKeyDown, Input.bCmdKeyDown)
94         Если (ActiveLeftCapture != nullptr )
96           Вызывает HandleCapturedMouseInput(Input)
98         Иначе
100           Объявляет — bool bHoverStateUpdated = UpdateExistingHoverCaptureIfPresent(Input);
101           Если (bHoverStateUpdated && bAutoInvalidateOnHover)
103             Вызывает TransactionsAPI->PostInvalidation()
109     Вызывает PostInputEvent_Keyboard(Input)
110     Возвращает (ActiveKeyboardCapture != nullptr)
112   Иначе
114     Вызывает unimplemented()
115     Вызывает TransactionsAPI->DisplayMessage(LOCTEXT("PostInputEventMessage", "UInteractiveToolManager::PostInputEvent - input device is not currently supported."), EToolMessageLevel::Internal)
116     Возвращает false
```

<a id="sym-1444425"></a>

## UInputRouter::PostInputEvent_Keyboard

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 127 · function

```
void UInputRouter::PostInputEvent_Keyboard(const FInputDeviceState & Input)
```

AST · строки 127–138

```
129 Если (ActiveKeyboardCapture != nullptr)
131   Вызывает HandleCapturedKeyboardInput(Input)
133 Иначе
135   Записывает в ActiveKeyboardCaptureData значение FInputCaptureData()
136   Вызывает CheckForKeyboardCaptures(Input)
```

<a id="sym-1444426"></a>

## UInputRouter::CheckForKeyboardCaptures

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 141 · function

```
void UInputRouter::CheckForKeyboardCaptures(const FInputDeviceState & Input)
```

AST · строки 141–165

```
143 Объявляет — TArray<FInputCaptureRequest> CaptureRequests;
144 Вызывает ActiveInputBehaviors->CollectWantsCapture(Input, CaptureRequests)
145 Если (CaptureRequests.Num() == 0)
147   Завершает вызов без значения
150 Вызывает CaptureRequests.StableSort()
152 Объявляет — bool bAccepted = false;
153 Цикл — for (int i = 0; i < CaptureRequests.Num() && bAccepted == false; ++i)
155   Объявляет — FInputCaptureUpdate Result = CaptureRequests[i].Source->BeginCapture(Input, EInputCaptureSide::Left);
157   Если (Result.State == EInputCaptureState::Begin)
159     Записывает в ActiveKeyboardCapture значение Result.Source
160     Записывает в ActiveKeyboardCaptureOwner значение CaptureRequests[i].Owner
161     Записывает в ActiveKeyboardCaptureData значение Result.Data
162     Записывает в bAccepted значение true
```

<a id="sym-1444427"></a>

## UInputRouter::HandleCapturedKeyboardInput

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 168 · function

```
void UInputRouter::HandleCapturedKeyboardInput(const FInputDeviceState & Input)
```

AST · строки 168–234

```
170 Если (ActiveKeyboardCapture == nullptr)
172   Завершает вызов без значения
176 Объявляет — bool bStoleCapture = false;
177 Если (ActiveKeyboardCapture->AllowsCaptureStealing())
179   Объявляет — TArray<FInputCaptureRequest> CaptureRequests;
180   Вызывает ActiveInputBehaviors->CollectWantsCapture(Input, CaptureRequests)
182   Если (!CaptureRequests.IsEmpty())
184     Вызывает CaptureRequests.StableSort()
186     Объявляет — const FInputCaptureRequest& TopRequest = CaptureRequests[0];
187     Объявляет — UInputBehavior* const TopCapture = TopRequest.Source;
189     Если (TopCapture != ActiveKeyboardCapture)
191       Если (TopCapture->GetPriority() < ActiveKeyboardCapture->GetPriority())
193         Вызывает ActiveKeyboardCapture->ForceEndCapture(ActiveKeyboardCaptureData)
195         Записывает в ActiveKeyboardCapture значение nullptr
196         Записывает в ActiveKeyboardCaptureOwner значение nullptr
197         Записывает в ActiveKeyboardCaptureData значение FInputCaptureData()
199         Объявляет — FInputCaptureUpdate Result = TopRequest.Source->BeginCapture(Input, EInputCaptureSide::Left);
200         Если (Result.State == EInputCaptureState::Begin)
202           Записывает в ActiveKeyboardCapture значение Result.Source
203           Записывает в ActiveKeyboardCaptureOwner значение TopRequest.Owner
204           Записывает в ActiveKeyboardCaptureData значение Result.Data
207         Записывает в bStoleCapture значение true
213 Если (!bStoleCapture)
215   Объявляет — FInputCaptureUpdate Result = ActiveKeyboardCapture->UpdateCapture(Input, ActiveKeyboardCaptureData);
218   Если (Result.State == EInputCaptureState::End)
220     Записывает в ActiveKeyboardCapture значение nullptr
221     Записывает в ActiveKeyboardCaptureOwner значение nullptr
222     Записывает в ActiveKeyboardCaptureData значение FInputCaptureData()
224   Иначе
224     Если (Result.State != EInputCaptureState::Continue)
226       Вызывает TransactionsAPI->DisplayMessage(LOCTEXT("HandleCapturedKeyboardInputMessage", "UInteractiveToolManager::HandleCapturedKeyboardInput - unexpected capture state!"), EToolMessageLevel::Internal)
230 Если (bAutoInvalidateOnCapture)
232   Вызывает TransactionsAPI->PostInvalidation()
```

<a id="sym-1444428"></a>

## UInputRouter::PostInputEvent_Mouse

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 244 · function

```
void UInputRouter::PostInputEvent_Mouse(const FInputDeviceState & Input)
```

AST · строки 244–266

```
246 Если (ActiveLeftCapture != nullptr)
248   Вызывает HandleCapturedMouseInput(Input)
250 Иначе
252   Записывает в ActiveLeftCaptureData значение FInputCaptureData()
253   Вызывает CheckForMouseCaptures(Input)
257 Если (ActiveLeftCapture == nullptr)
259   Объявляет — bool bHoverStateUpdated = ProcessMouseHover(Input);
260   Если (bHoverStateUpdated && bAutoInvalidateOnHover)
262     Вызывает TransactionsAPI->PostInvalidation()
```

<a id="sym-1444429"></a>

## UInputRouter::PostHoverInputEvent

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 269 · function

```
void UInputRouter::PostHoverInputEvent(const FInputDeviceState & Input)
```

AST · строки 269–276

```
271 Объявляет — bool bHoverStateUpdated = ProcessMouseHover(Input);
272 Если (bHoverStateUpdated && bAutoInvalidateOnHover)
274   Вызывает TransactionsAPI->PostInvalidation()
```

<a id="sym-1444430"></a>

## UInputRouter::HasActiveMouseCapture

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 281 · function

```
bool UInputRouter::HasActiveMouseCapture() const
```

AST · строки 281–284

```
283 Возвращает (ActiveLeftCapture != nullptr)
```

<a id="sym-1444431"></a>

## UInputRouter::CheckForMouseCaptures

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 287 · function

```
void UInputRouter::CheckForMouseCaptures(const FInputDeviceState & Input)
```

AST · строки 287–315

```
289 Объявляет — TArray<FInputCaptureRequest> CaptureRequests;
290 Вызывает ActiveInputBehaviors->CollectWantsCapture(Input, CaptureRequests)
291 Если (CaptureRequests.Num() == 0)
293   Завершает вызов без значения
296 Вызывает CaptureRequests.StableSort()
299 Вызывает TerminateHover(EInputCaptureSide::Left)
301 Объявляет — bool bAccepted = false;
302 Цикл — for (int i = 0; i < CaptureRequests.Num() && bAccepted == false; ++i)
304   Объявляет — FInputCaptureUpdate Result = CaptureRequests[i].Source->BeginCapture(Input, EInputCaptureSide::Left);
306   Если (Result.State == EInputCaptureState::Begin)
308     Записывает в ActiveLeftCapture значение Result.Source
309     Записывает в ActiveLeftCaptureOwner значение CaptureRequests[i].Owner
310     Записывает в ActiveLeftCaptureData значение Result.Data
311     Записывает в bAccepted значение true
```

<a id="sym-1444432"></a>

## UInputRouter::HandleCapturedMouseInput

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 318 · function

```
void UInputRouter::HandleCapturedMouseInput(const FInputDeviceState & Input)
```

AST · строки 318–394

```
320 Если (Input.IsFromDevice(EInputDevices::Mouse))
324   Объявляет — TArray<FInputCaptureRequest> CaptureRequests;
325   Вызывает ActiveInputBehaviors->CollectWantsCapture(Input, CaptureRequests)
328 Если (ActiveLeftCapture == nullptr)
330   Завершает вызов без значения
334 Объявляет — bool bStoleCapture = false;
335 Если (ActiveLeftCapture->AllowsCaptureStealing())
337   Объявляет — TArray<FInputCaptureRequest> CaptureRequests;
338   Вызывает ActiveInputBehaviors->CollectWantsCapture(Input, CaptureRequests)
340   Если (!CaptureRequests.IsEmpty())
342     Вызывает CaptureRequests.StableSort()
344     Объявляет — const FInputCaptureRequest& TopRequest = CaptureRequests[0];
345     Объявляет — UInputBehavior* const TopCapture = TopRequest.Source;
347     Если (TopCapture != ActiveLeftCapture)
349       Если (TopCapture->GetPriority() < ActiveLeftCapture->GetPriority())
351         Вызывает ActiveLeftCapture->ForceEndCapture(ActiveLeftCaptureData)
353         Записывает в ActiveLeftCapture значение nullptr
354         Записывает в ActiveLeftCaptureOwner значение nullptr
355         Записывает в ActiveLeftCaptureData значение FInputCaptureData()
357         Объявляет — FInputCaptureUpdate Result = TopRequest.Source->BeginCapture(Input, EInputCaptureSide::Left);
358         Если (Result.State == EInputCaptureState::Begin)
360           Записывает в ActiveLeftCapture значение Result.Source
361           Записывает в ActiveLeftCaptureOwner значение TopRequest.Owner
362           Записывает в ActiveLeftCaptureData значение Result.Data
365         Записывает в bStoleCapture значение true
373 Если (!bStoleCapture)
375   Объявляет — FInputCaptureUpdate Result = ActiveLeftCapture->UpdateCapture(Input, ActiveLeftCaptureData);
378   Если (Result.State == EInputCaptureState::End)
380     Записывает в ActiveLeftCapture значение nullptr
381     Записывает в ActiveLeftCaptureOwner значение nullptr
382     Записывает в ActiveLeftCaptureData значение FInputCaptureData()
384   Иначе
384     Если (Result.State != EInputCaptureState::Continue)
386       Вызывает TransactionsAPI->DisplayMessage(LOCTEXT("HandleCapturedMouseInputMessage", "UInteractiveToolManager::HandleCapturedMouseInput - unexpected capture state!"), EToolMessageLevel::Internal)
390 Если (bAutoInvalidateOnCapture)
392   Вызывает TransactionsAPI->PostInvalidation()
```

<a id="sym-1444433"></a>

## UInputRouter::TerminateHover

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 399 · function

```
void UInputRouter::TerminateHover(EInputCaptureSide Side)
```

AST · строки 399–407

```
401 Если (Side == EInputCaptureSide::Left && ActiveLeftHoverCapture != nullptr)
403   Вызывает ActiveLeftHoverCapture->EndHoverCapture()
404   Записывает в ActiveLeftHoverCapture значение nullptr
405   Записывает в ActiveLeftHoverCaptureOwner значение nullptr
```

<a id="sym-1444434"></a>

## UInputRouter::UpdateExistingHoverCaptureIfPresent

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 410 · function

```
bool UInputRouter::UpdateExistingHoverCaptureIfPresent(const FInputDeviceState & Input)
```

AST · строки 410–423

```
412 Если (ActiveLeftHoverCapture != nullptr)
414   Объявляет — FInputCaptureUpdate Result = ActiveLeftHoverCapture->UpdateHoverCapture(Input);
415   Если (Result.State == EInputCaptureState::End)
417     Вызывает TerminateHover(EInputCaptureSide::Left)
418     Возвращает true
422 Возвращает false
```

<a id="sym-1444435"></a>

## UInputRouter::OnApplicationFocusChanged

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 425 · function

```
void UInputRouter::OnApplicationFocusChanged(bool bInIsFocused)
```

AST · строки 425–431

```
427 Если (!bInIsFocused)
429   Вызывает ForceTerminateAll()
```

<a id="sym-1444436"></a>

## UInputRouter::ProcessMouseHover

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 433 · function

```
bool UInputRouter::ProcessMouseHover(const FInputDeviceState & Input)
```

AST · строки 433–484

```
435 Объявляет — TArray<FInputCaptureRequest> CaptureRequests;
436 Вызывает ActiveInputBehaviors->CollectWantsHoverCapture(Input, CaptureRequests)
438 Если (CaptureRequests.Num() == 0 )
440   Если (ActiveLeftHoverCapture != nullptr)
442     Вызывает TerminateHover(EInputCaptureSide::Left)
443     Возвращает true
445   Возвращает false
448 Объявляет — UInputBehavior* PreviousCapture = ActiveLeftHoverCapture;
449 Вызывает CaptureRequests.StableSort()
452 Если (CaptureRequests[0].Source == ActiveLeftHoverCapture)
454   Вызывает UpdateExistingHoverCaptureIfPresent(Input)
457 Иначе
459   Вызывает TerminateHover(EInputCaptureSide::Left)
463 Если (ActiveLeftHoverCapture == nullptr)
465   Цикл — for (int i = 0; i < CaptureRequests.Num(); ++i)
467     Объявляет — FInputCaptureUpdate Result = CaptureRequests[i].Source->BeginHoverCapture(Input, EInputCaptureSide::Left);
469     Если (Result.State == EInputCaptureState::Begin)
471       Записывает в ActiveLeftHoverCapture значение Result.Source
472       Записывает в ActiveLeftHoverCaptureOwner значение CaptureRequests[i].Owner
478       Возвращает true
483 Возвращает PreviousCapture != ActiveLeftHoverCapture
```

<a id="sym-1444437"></a>

## UInputRouter::ForceTerminateAll

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 490 · function

```
void UInputRouter::ForceTerminateAll()
```

AST · строки 490–527

```
492 Если (ActiveKeyboardCapture != nullptr)
494   Вызывает ActiveKeyboardCapture->ForceEndCapture(ActiveKeyboardCaptureData)
495   Записывает в ActiveKeyboardCapture значение nullptr
496   Записывает в ActiveKeyboardCaptureOwner значение nullptr
497   Записывает в ActiveKeyboardCaptureData значение FInputCaptureData()
500 Если (ActiveLeftCapture != nullptr)
502   Вызывает ActiveLeftCapture->ForceEndCapture(ActiveLeftCaptureData)
503   Записывает в ActiveLeftCapture значение nullptr
504   Записывает в ActiveLeftCaptureOwner значение nullptr
505   Записывает в ActiveLeftCaptureData значение FInputCaptureData()
508 Если (ActiveRightCapture != nullptr)
510   Вызывает ActiveRightCapture->ForceEndCapture(ActiveRightCaptureData)
511   Записывает в ActiveRightCapture значение nullptr
512   Записывает в ActiveRightCaptureOwner значение nullptr
513   Записывает в ActiveRightCaptureData значение FInputCaptureData()
516 Если (ActiveLeftHoverCapture != nullptr)
518   Вызывает TerminateHover(EInputCaptureSide::Left)
521 Объявляет — TArray<UInputBehavior*> ForceEndCaptureBehaviors;
522 Вызывает ActiveInputBehaviors->CollectWantsForceEndCapture(ForceEndCaptureBehaviors)
523 Перебор — for (UInputBehavior* const Behavior : ForceEndCaptureBehaviors)
525   Вызывает Behavior->ForceEndCapture(FInputCaptureData())
```

<a id="sym-1444438"></a>

## UInputRouter::ForceTerminateSource

Source/Runtime/InteractiveToolsFramework/Private/InputRouter.cpp, строка 530 · function

```
void UInputRouter::ForceTerminateSource(IInputBehaviorSource * Source)
```

AST · строки 530–560

```
532 Если (ActiveKeyboardCapture != nullptr && ActiveKeyboardCaptureOwner == Source)
534   Вызывает ActiveKeyboardCapture->ForceEndCapture(ActiveKeyboardCaptureData)
535   Записывает в ActiveKeyboardCapture значение nullptr
536   Записывает в ActiveKeyboardCaptureOwner значение nullptr
537   Записывает в ActiveKeyboardCaptureData значение FInputCaptureData()
540 Если (ActiveLeftCapture != nullptr && ActiveLeftCaptureOwner == Source)
542   Вызывает ActiveLeftCapture->ForceEndCapture(ActiveLeftCaptureData)
543   Записывает в ActiveLeftCapture значение nullptr
544   Записывает в ActiveLeftCaptureOwner значение nullptr
545   Записывает в ActiveLeftCaptureData значение FInputCaptureData()
548 Если (ActiveRightCapture != nullptr && ActiveRightCaptureOwner == Source)
550   Вызывает ActiveRightCapture->ForceEndCapture(ActiveRightCaptureData)
551   Записывает в ActiveRightCapture значение nullptr
552   Записывает в ActiveRightCaptureOwner значение nullptr
553   Записывает в ActiveRightCaptureData значение FInputCaptureData()
556 Если (ActiveLeftHoverCapture != nullptr && ActiveLeftHoverCaptureOwner == Source)
558   Вызывает TerminateHover(EInputCaptureSide::Left)
```

<a id="sym-1444439"></a>

## UE::Editor::Private::DownState

Source/Runtime/InteractiveToolsFramework/Private/InputState.cpp, строка 9 · function

```
FDeviceButtonState UE::Editor::Private::DownState(const FKey & InKey,bool bInDown)
```

AST · строки 9–14

```
11 Объявляет — FDeviceButtonState State(InKey);
12 Записывает в State.bDown значение bInDown
13 Возвращает State
```

<a id="sym-1444440"></a>

## FInputDeviceState::GetButtonState

Source/Runtime/InteractiveToolsFramework/Private/InputState.cpp, строка 17 · function

```
FDeviceButtonState FInputDeviceState::GetButtonState(const FKey & Key) const
```

AST с фрагментами · строки 17–68

```
19 Объявляет — using namespace UE::Editor::Private;
21 Если (IsFromDevice(EInputDevices::Mouse))
23   Если (Key == EKeys::LeftMouseButton)
25     Возвращает Mouse.Left
27   Если (Key == EKeys::MiddleMouseButton)
29     Возвращает Mouse.Middle
31   Если (Key == EKeys::RightMouseButton)
33     Возвращает Mouse.Right
37 Если (IsFromDevice(EInputDevices::Keyboard) && Key == Keyboard.ActiveKey.Button)
39   Возвращает Keyboard.ActiveKey
43 Если (Key == EKeys::LeftControl || Key == EKeys::RightControl)
45   Возвращает DownState(Key, bCtrlKeyDown)
47 Если (Key == EKeys::LeftShift || Key == EKeys::RightShift)
49   Возвращает DownState(Key, bShiftKeyDown)
51 Если (Key == EKeys::LeftAlt || Key == EKeys::RightAlt)
53   Возвращает DownState(Key, bAltKeyDown)
55 Если (Key == EKeys::LeftCommand || Key == EKeys::RightCommand)
57   Возвращает DownState(Key, bCmdKeyDown)
60 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS if (OnGetButtonStateFallback.IsBound())
63 Возвращает OnGetButtonStateFallback.Execute(Key)
65 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return FDeviceButtonState();
```

<a id="sym-1444441"></a>

## UInteractionMechanic::UInteractionMechanic

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 8 · function

```
UInteractionMechanic::UInteractionMechanic()
```

AST · строки 8–12

```
9 Пустое тело функции.
```

<a id="sym-1444442"></a>

## UInteractionMechanic::Setup

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 15 · function

```
void UInteractionMechanic::Setup(UInteractiveTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-1444443"></a>

## UInteractionMechanic::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 20 · function

```
void UInteractionMechanic::Shutdown()
```

Выполняет присваивание ParentTool из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в ParentTool значение nullptr
```

<a id="sym-1444444"></a>

## UInteractionMechanic::Render

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 26 · function

```
void UInteractionMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1444445"></a>

## UInteractionMechanic::Tick

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 31 · function

```
void UInteractionMechanic::Tick(float DeltaTime)
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-1444446"></a>

## UInteractionMechanic::GetParentTool

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 37 · function

```
UInteractiveTool * UInteractionMechanic::GetParentTool() const
```

Возвращает результат ParentTool.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ParentTool.Get()
```

<a id="sym-1444447"></a>

## UInteractionMechanic::AddToolPropertySource

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 44 · function

```
void UInteractionMechanic::AddToolPropertySource(UInteractiveToolPropertySet * PropertySet)
```

AST · строки 44–50

```
46 Если (ParentTool.IsValid())
48   Вызывает ParentTool->AddToolPropertySource(PropertySet)
```

<a id="sym-1444448"></a>

## UInteractionMechanic::SetToolPropertySourceEnabled

Source/Runtime/InteractiveToolsFramework/Private/InteractionMechanic.cpp, строка 52 · function

```
bool UInteractionMechanic::SetToolPropertySourceEnabled(UInteractiveToolPropertySet * PropertySet,bool bEnabled)
```

AST · строки 52–59

```
54 Если (ParentTool.IsValid())
56   Возвращает ParentTool->SetToolPropertySourceEnabled(PropertySet, bEnabled)
58 Возвращает false
```

<a id="sym-1444449"></a>

## UInteractiveGizmo::UInteractiveGizmo

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 10 · function

```
UInteractiveGizmo::UInteractiveGizmo()
```

AST · строки 10–16

```
13 Вызывает SetFlags(RF_Transient)
15 Записывает в InputBehaviors значение NewObject<UInputBehaviorSet>(this, TEXT("GizmoInputBehaviors"))
```

<a id="sym-1444450"></a>

## UInteractiveGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 18 · function

```
void UInteractiveGizmo::Setup()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1444451"></a>

## UInteractiveGizmo::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 22 · function

```
void UInteractiveGizmo::Shutdown()
```

Передаёт управление InputBehaviors->RemoveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает InputBehaviors->RemoveAll()
```

<a id="sym-1444452"></a>

## UInteractiveGizmo::Render

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 27 · function

```
void UInteractiveGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1444453"></a>

## UInteractiveGizmo::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 31 · function

```
void UInteractiveGizmo::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1444454"></a>

## UInteractiveGizmo::AddInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 35 · function

```
void UInteractiveGizmo::AddInputBehavior(UInputBehavior * Behavior)
```

Передаёт управление InputBehaviors->Add с аргументами Behavior. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает InputBehaviors->Add(Behavior)
```

<a id="sym-1444455"></a>

## UInteractiveGizmo::RemoveInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 40 · function

```
void UInteractiveGizmo::RemoveInputBehavior(UInputBehavior * Behavior)
```

Передаёт управление InputBehaviors->Remove с аргументами Behavior. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает InputBehaviors->Remove(Behavior)
```

<a id="sym-1444456"></a>

## UInteractiveGizmo::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 45 · function

```
const UInputBehaviorSet * UInteractiveGizmo::GetInputBehaviors() const
```

AST · строки 45–48

```
47 Возвращает InputBehaviors
```

<a id="sym-1444457"></a>

## UInteractiveGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 52 · function

```
void UInteractiveGizmo::Tick(float DeltaTime)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1444458"></a>

## UInteractiveGizmo::GetGizmoManager

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmo.cpp, строка 57 · function

```
UInteractiveGizmoManager * UInteractiveGizmo::GetGizmoManager() const
```

AST · строки 57–62

```
59 Объявляет — UInteractiveGizmoManager* GizmoManager = Cast<UInteractiveGizmoManager>(GetOuter());
60 Вызывает ensure(GizmoManager != nullptr)
61 Возвращает GizmoManager
```

<a id="sym-1444459"></a>

## UInteractiveGizmoManager::UInteractiveGizmoManager

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 21 · function

```
UInteractiveGizmoManager::UInteractiveGizmoManager()
```

AST · строки 21–26

```
23 Записывает в QueriesAPI значение nullptr
24 Записывает в TransactionsAPI значение nullptr
25 Записывает в InputRouter значение nullptr
```

<a id="sym-1444460"></a>

## UInteractiveGizmoManager::Initialize

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 29 · function

```
void UInteractiveGizmoManager::Initialize(IToolsContextQueriesAPI * QueriesAPIIn,IToolsContextTransactionsAPI * TransactionsAPIIn,UInputRouter * InputRouterIn)
```

AST · строки 29–34

```
31 Записывает в this->QueriesAPI значение QueriesAPIIn
32 Записывает в this->TransactionsAPI значение TransactionsAPIIn
33 Записывает в this->InputRouter значение InputRouterIn
```

<a id="sym-1444461"></a>

## UInteractiveGizmoManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 37 · function

```
void UInteractiveGizmoManager::Shutdown()
```

AST · строки 37–58

```
39 Записывает в this->QueriesAPI значение nullptr
41 Объявляет — TArray<FActiveGizmo> AllGizmos = ActiveGizmos;
42 Перебор — for (FActiveGizmo& ActiveGizmo : AllGizmos)
44   Вызывает DestroyGizmo(ActiveGizmo.Gizmo)
46 Вызывает ActiveGizmos.Reset()
48 Записывает в this->TransactionsAPI значение nullptr
50 Если (bDefaultGizmosRegistered)
52   Вызывает DeregisterGizmoType(DefaultAxisPositionBuilderIdentifier)
53   Вызывает DeregisterGizmoType(DefaultPlanePositionBuilderIdentifier)
54   Вызывает DeregisterGizmoType(DefaultAxisAngleBuilderIdentifier)
55   Вызывает DeregisterGizmoType(DefaultThreeAxisTransformBuilderIdentifier)
56   Вызывает DeregisterGizmoType(DefaultScalableSphereBuilderIdentifier)
```

<a id="sym-1444462"></a>

## UInteractiveGizmoManager::RegisterGizmoType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 62 · function

```
void UInteractiveGizmoManager::RegisterGizmoType(const FString & Identifier,UInteractiveGizmoBuilder * Builder)
```

AST · строки 62–68

```
64 Если (ensure(GizmoBuilders.Contains(Identifier) == false))
66   Вызывает GizmoBuilders.Add(Identifier, Builder)
```

<a id="sym-1444463"></a>

## UInteractiveGizmoManager::DeregisterGizmoType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 71 · function

```
bool UInteractiveGizmoManager::DeregisterGizmoType(const FString & BuilderIdentifier)
```

AST · строки 71–82

```
73 Если (GizmoBuilders.Contains(BuilderIdentifier) == false)
75   Вызывает DisplayMessage( FText::Format(LOCTEXT("DeregisterFailedMessage", "UInteractiveGizmoManager::DeregisterGizmoType: could not find requested type {0}"), FText::FromString(BuilderIdentifier) ), EToolMessageLevel::Internal)
78   Возвращает false
80 Вызывает GizmoBuilders.Remove(BuilderIdentifier)
81 Возвращает true
```

<a id="sym-1444464"></a>

## UInteractiveGizmoManager::CreateGizmo

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 87 · function

```
UInteractiveGizmo * UInteractiveGizmoManager::CreateGizmo(const FString & BuilderIdentifier,const FString & InstanceIdentifier,void * Owner)
```

AST · строки 87–134

```
89 Если ( GizmoBuilders.Contains(BuilderIdentifier) == false )
91   Вызывает DisplayMessage( FText::Format(LOCTEXT("CreateGizmoCannotFindFailedMessage", "UInteractiveGizmoManager::CreateGizmo: could not find requested type {0}"), FText::FromString(BuilderIdentifier) ), EToolMessageLevel::Internal)
94   Возвращает nullptr
96 Объявляет — UInteractiveGizmoBuilder* FoundBuilder = GizmoBuilders[BuilderIdentifier];
99 Если (InstanceIdentifier.IsEmpty() == false)
101   Перебор — for (FActiveGizmo& ActiveGizmo : ActiveGizmos)
103     Если (ActiveGizmo.InstanceIdentifier == InstanceIdentifier)
105       Вызывает DisplayMessage( FText::Format(LOCTEXT("CreateGizmoExistsMessage", "UInteractiveGizmoManager::CreateGizmo: instance identifier {0} already in use!"), FText::FromString(InstanceIdentifier) ), EToolMessageLevel::Internal)
108       Возвращает nullptr
113 Объявляет — FToolBuilderState CurrentSceneState;
114 Вызывает QueriesAPI->GetCurrentSelectionState(CurrentSceneState)
116 Объявляет — UInteractiveGizmo* NewGizmo = FoundBuilder->BuildGizmo(CurrentSceneState);
117 Если (NewGizmo == nullptr)
119   Вызывает DisplayMessage(LOCTEXT("CreateGizmoReturnNullMessage", "UInteractiveGizmoManager::CreateGizmo: BuildGizmo() returned null"), EToolMessageLevel::Internal)
120   Возвращает nullptr
123 Вызывает NewGizmo->Setup()
126 Вызывает InputRouter->RegisterSource(NewGizmo)
128 Вызывает PostInvalidation()
130 Объявляет — FActiveGizmo ActiveGizmo = { NewGizmo, BuilderIdentifier, InstanceIdentifier, Owner };
131 Вызывает ActiveGizmos.Add(ActiveGizmo)
133 Возвращает NewGizmo
```

<a id="sym-1444465"></a>

## UInteractiveGizmoManager::DestroyGizmo

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 138 · function

```
bool UInteractiveGizmoManager::DestroyGizmo(UInteractiveGizmo * Gizmo)
```

AST · строки 138–155

```
140 Объявляет — auto Pred = [Gizmo](const FActiveGizmo& ActiveGizmo) {return ActiveGizmo.Gizmo == Gizmo; };
141 Если (!ensure(ActiveGizmos.FindByPredicate(Pred)))
143   Возвращает false
146 Вызывает InputRouter->DeregisterSource(Gizmo)
148 Вызывает Gizmo->Shutdown()
150 Вызывает ActiveGizmos.RemoveAll(Pred)
152 Вызывает PostInvalidation()
154 Возвращает true
```

<a id="sym-1444466"></a>

## UInteractiveGizmoManager::DestroyGizmo::__anon4d4b131e0102

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 140 · function

```
UInteractiveGizmoManager::DestroyGizmo::__anon4d4b131e0102(const FActiveGizmo& ActiveGizmo)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [Gizmo]
140 Возвращает ActiveGizmo.Gizmo == Gizmo
```

<a id="sym-1444467"></a>

## UInteractiveGizmoManager::FindAllGizmosOfType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 160 · function

```
TArray<UInteractiveGizmo * > UInteractiveGizmoManager::FindAllGizmosOfType(const FString & BuilderIdentifier)
```

AST · строки 160–171

```
162 Объявляет — TArray<UInteractiveGizmo*> Found;
163 Цикл — for (int i = 0; i < ActiveGizmos.Num(); ++i)
165   Если (ActiveGizmos[i].BuilderIdentifier == BuilderIdentifier)
167     Вызывает Found.Add(ActiveGizmos[i].Gizmo)
170 Возвращает Found
```

<a id="sym-1444468"></a>

## UInteractiveGizmoManager::DestroyAllGizmosOfType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 174 · function

```
void UInteractiveGizmoManager::DestroyAllGizmosOfType(const FString & BuilderIdentifier)
```

AST · строки 174–182

```
176 Объявляет — TArray<UInteractiveGizmo*> ToRemove = FindAllGizmosOfType(BuilderIdentifier);
178 Цикл — for (int i = 0; i < ToRemove.Num(); ++i)
180   Вызывает DestroyGizmo(ToRemove[i])
```

<a id="sym-1444469"></a>

## UInteractiveGizmoManager::DestroyAllGizmosByOwner

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 185 · function

```
void UInteractiveGizmoManager::DestroyAllGizmosByOwner(void * Owner)
```

AST · строки 185–199

```
187 Объявляет — TArray<UInteractiveGizmo*> Found;
188 Перебор — for ( const FActiveGizmo& ActiveGizmo : ActiveGizmos )
190   Если (ActiveGizmo.Owner == Owner)
192     Вызывает Found.Add(ActiveGizmo.Gizmo)
195 Перебор — for (UInteractiveGizmo* Gizmo : Found)
197   Вызывает DestroyGizmo(Gizmo)
```

<a id="sym-1444470"></a>

## UInteractiveGizmoManager::FindGizmoByInstanceIdentifier

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 203 · function

```
UInteractiveGizmo * UInteractiveGizmoManager::FindGizmoByInstanceIdentifier(const FString & Identifier) const
```

AST · строки 203–213

```
205 Цикл — for (int i = 0; i < ActiveGizmos.Num(); ++i)
207   Если (ActiveGizmos[i].InstanceIdentifier == Identifier)
209     Возвращает ActiveGizmos[i].Gizmo
212 Возвращает nullptr
```

<a id="sym-1444471"></a>

## UInteractiveGizmoManager::Tick

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 217 · function

```
void UInteractiveGizmoManager::Tick(float DeltaTime)
```

AST · строки 217–223

```
219 Перебор — for (FActiveGizmo& ActiveGizmo : ActiveGizmos)
221   Вызывает ActiveGizmo.Gizmo->Tick(DeltaTime)
```

<a id="sym-1444472"></a>

## UInteractiveGizmoManager::Render

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 226 · function

```
void UInteractiveGizmoManager::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 226–233

```
228 Перебор — for (FActiveGizmo& ActiveGizmo : ActiveGizmos)
230   Вызывает ActiveGizmo.Gizmo->Render(RenderAPI)
```

<a id="sym-1444473"></a>

## UInteractiveGizmoManager::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 235 · function

```
void UInteractiveGizmoManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 235–241

```
237 Перебор — for (FActiveGizmo& ActiveGizmo : ActiveGizmos)
239   Вызывает ActiveGizmo.Gizmo->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-1444474"></a>

## UInteractiveGizmoManager::DisplayMessage

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 243 · function

```
void UInteractiveGizmoManager::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

Передаёт управление TransactionsAPI->DisplayMessage с аргументами Message, Level. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает TransactionsAPI->DisplayMessage(Message, Level)
```

<a id="sym-1444475"></a>

## UInteractiveGizmoManager::PostInvalidation

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 248 · function

```
void UInteractiveGizmoManager::PostInvalidation()
```

Передаёт управление TransactionsAPI->PostInvalidation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает TransactionsAPI->PostInvalidation()
```

<a id="sym-1444476"></a>

## UInteractiveGizmoManager::BeginUndoTransaction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 254 · function

```
void UInteractiveGizmoManager::BeginUndoTransaction(const FText & Description)
```

Передаёт управление TransactionsAPI->BeginUndoTransaction с аргументами Description. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает TransactionsAPI->BeginUndoTransaction(Description)
```

<a id="sym-1444477"></a>

## UInteractiveGizmoManager::EndUndoTransaction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 259 · function

```
void UInteractiveGizmoManager::EndUndoTransaction()
```

Передаёт управление TransactionsAPI->EndUndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-1444478"></a>

## UInteractiveGizmoManager::CancelUndoTransaction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 264 · function

```
void UInteractiveGizmoManager::CancelUndoTransaction()
```

Передаёт управление TransactionsAPI->CancelUndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает TransactionsAPI->CancelUndoTransaction()
```

<a id="sym-1444479"></a>

## UInteractiveGizmoManager::EmitObjectChange

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 269 · function

```
void UInteractiveGizmoManager::EmitObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST · строки 269–272

```
271 Вызывает TransactionsAPI->AppendChange(TargetObject, MoveTemp(Change), Description )
```

<a id="sym-1444480"></a>

## UInteractiveGizmoManager::GetContextObjectStore

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 274 · function

```
UContextObjectStore * UInteractiveGizmoManager::GetContextObjectStore() const
```

AST · строки 274–277

```
276 Возвращает Cast<UInteractiveToolsContext>(GetOuter())->ContextObjectStore
```

<a id="sym-1444481"></a>

## UInteractiveGizmoManager::RegisterDefaultGizmos

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 289 · function

```
void UInteractiveGizmoManager::RegisterDefaultGizmos()
```

AST · строки 289–334

```
291 Вызывает check(bDefaultGizmosRegistered == false)
293 Объявляет — UAxisPositionGizmoBuilder* AxisTranslationBuilder = NewObject<UAxisPositionGizmoBuilder>();
294 Вызывает RegisterGizmoType(DefaultAxisPositionBuilderIdentifier, AxisTranslationBuilder)
296 Объявляет — UPlanePositionGizmoBuilder* PlaneTranslationBuilder = NewObject<UPlanePositionGizmoBuilder>();
297 Вызывает RegisterGizmoType(DefaultPlanePositionBuilderIdentifier, PlaneTranslationBuilder)
299 Объявляет — UAxisAngleGizmoBuilder* AxisRotationBuilder = NewObject<UAxisAngleGizmoBuilder>();
300 Вызывает RegisterGizmoType(DefaultAxisAngleBuilderIdentifier, AxisRotationBuilder)
302 Объявляет — UCombinedTransformGizmoBuilder* TransformBuilder = NewObject<UCombinedTransformGizmoBuilder>();
303 Записывает в TransformBuilder->AxisPositionBuilderIdentifier значение DefaultAxisPositionBuilderIdentifier
304 Записывает в TransformBuilder->PlanePositionBuilderIdentifier значение DefaultPlanePositionBuilderIdentifier
305 Записывает в TransformBuilder->AxisAngleBuilderIdentifier значение DefaultAxisAngleBuilderIdentifier
306 Вызывает RegisterGizmoType(DefaultThreeAxisTransformBuilderIdentifier, TransformBuilder)
308 Объявляет — UGizmoViewContext* GizmoViewContext = GetContextObjectStore()->FindContext<UGizmoViewContext>();
309 Если (!GizmoViewContext)
311   Записывает в GizmoViewContext значение NewObject<UGizmoViewContext>()
312   Вызывает GetContextObjectStore()->AddContextObject(GizmoViewContext)
314 Записывает в GizmoActorBuilder значение MakeShared<FCombinedTransformGizmoActorFactory>(GizmoViewContext)
316 Объявляет — UCombinedTransformGizmoBuilder* CustomThreeAxisBuilder = NewObject<UCombinedTransformGizmoBuilder>();
317 Записывает в CustomThreeAxisBuilder->AxisPositionBuilderIdentifier значение DefaultAxisPositionBuilderIdentifier
318 Записывает в CustomThreeAxisBuilder->PlanePositionBuilderIdentifier значение DefaultPlanePositionBuilderIdentifier
319 Записывает в CustomThreeAxisBuilder->AxisAngleBuilderIdentifier значение DefaultAxisAngleBuilderIdentifier
320 Записывает в CustomThreeAxisBuilder->GizmoActorBuilder значение GizmoActorBuilder
321 Вызывает RegisterGizmoType(CustomThreeAxisTransformBuilderIdentifier, CustomThreeAxisBuilder)
323 Объявляет — URepositionableTransformGizmoBuilder* CustomRepositionableThreeAxisBuilder = NewObject<URepositionableTransformGizmoBuilder>();
324 Записывает в CustomRepositionableThreeAxisBuilder->AxisPositionBuilderIdentifier значение DefaultAxisPositionBuilderIdentifier
325 Записывает в CustomRepositionableThreeAxisBuilder->PlanePositionBuilderIdentifier значение DefaultPlanePositionBuilderIdentifier
326 Записывает в CustomRepositionableThreeAxisBuilder->AxisAngleBuilderIdentifier значение DefaultAxisAngleBuilderIdentifier
327 Записывает в CustomRepositionableThreeAxisBuilder->GizmoActorBuilder значение GizmoActorBuilder
328 Вызывает RegisterGizmoType(CustomRepositionableThreeAxisTransformBuilderIdentifier, CustomRepositionableThreeAxisBuilder)
330 Объявляет — UScalableSphereGizmoBuilder* ScalableSphereBuilder = NewObject<UScalableSphereGizmoBuilder>();
331 Вызывает RegisterGizmoType(DefaultScalableSphereBuilderIdentifier, ScalableSphereBuilder)
333 Записывает в bDefaultGizmosRegistered значение true
```

<a id="sym-1444482"></a>

## UInteractiveGizmoManager::Create3AxisTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 336 · function

```
UCombinedTransformGizmo * UInteractiveGizmoManager::Create3AxisTransformGizmo(void * Owner,const FString & InstanceIdentifier)
```

AST · строки 336–342

```
338 Вызывает check(bDefaultGizmosRegistered)
339 Объявляет — UInteractiveGizmo* NewGizmo = CreateGizmo(DefaultThreeAxisTransformBuilderIdentifier, InstanceIdentifier, Owner);
340 Вызывает check(NewGizmo)
341 Возвращает Cast<UCombinedTransformGizmo>(NewGizmo)
```

<a id="sym-1444483"></a>

## UInteractiveGizmoManager::CreateCustomTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 344 · function

```
UCombinedTransformGizmo * UInteractiveGizmoManager::CreateCustomTransformGizmo(ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

AST · строки 344–351

```
346 Вызывает check(bDefaultGizmosRegistered)
347 Записывает в GizmoActorBuilder->EnableElements значение Elements
348 Объявляет — UInteractiveGizmo* NewGizmo = CreateGizmo(CustomThreeAxisTransformBuilderIdentifier, InstanceIdentifier, Owner);
349 Вызывает check(NewGizmo)
350 Возвращает Cast<UCombinedTransformGizmo>(NewGizmo)
```

<a id="sym-1444484"></a>

## UInteractiveGizmoManager::CreateCustomRepositionableTransformGizmo

Source/Runtime/InteractiveToolsFramework/Private/InteractiveGizmoManager.cpp, строка 353 · function

```
UCombinedTransformGizmo * UInteractiveGizmoManager::CreateCustomRepositionableTransformGizmo(ETransformGizmoSubElements Elements,void * Owner,const FString & InstanceIdentifier)
```

AST · строки 353–360

```
355 Вызывает check(bDefaultGizmosRegistered)
356 Записывает в GizmoActorBuilder->EnableElements значение Elements
357 Объявляет — UInteractiveGizmo* NewGizmo = CreateGizmo(CustomRepositionableThreeAxisTransformBuilderIdentifier, InstanceIdentifier, Owner);
358 Вызывает check(NewGizmo)
359 Возвращает Cast<UCombinedTransformGizmo>(NewGizmo)
```

<a id="sym-1444485"></a>

## UInteractiveToolPropertySet::PostEditChangeProperty

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 18 · function

```
void UInteractiveToolPropertySet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 18–23

```
20 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
22 Вызывает OnModified.Broadcast(this, PropertyChangedEvent.Property)
```

<a id="sym-1444486"></a>

## UInteractiveTool::UInteractiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 26 · function

```
UInteractiveTool::UInteractiveTool()
```

AST · строки 26–42

```
29 Вызывает SetFlags(RF_Transactional)
34 Записывает в InputBehaviors значение NewObject<UInputBehaviorSet>(this, TEXT("InputBehaviors"))
37 Ветка препроцессора — #if WITH_EDITORONLY_DATA
38   Записывает в DefaultToolInfo.ToolDisplayName значение GetClass()->GetDisplayNameText()
39   Ветка препроцессора — #else
40     Записывает в DefaultToolInfo.ToolDisplayName значение FText(LOCTEXT("DefaultInteractiveToolName", "DefaultToolName"))
```

<a id="sym-1444487"></a>

## UInteractiveTool::Setup

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 44 · function

```
void UInteractiveTool::Setup()
```

AST · строки 44–49

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Вызывает FEditorToolDelegates::OnEditorToolStarted.Broadcast(GetClass()->GetName())
```

<a id="sym-1444488"></a>

## UInteractiveTool::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 51 · function

```
void UInteractiveTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 51–55

```
53 Вызывает InputBehaviors->RemoveAll()
54 Вызывает ToolPropertyObjects.Reset()
```

<a id="sym-1444489"></a>

## UInteractiveTool::Render

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 57 · function

```
void UInteractiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1444490"></a>

## UInteractiveTool::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 61 · function

```
void UInteractiveTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1444491"></a>

## UInteractiveTool::AddInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 65 · function

```
void UInteractiveTool::AddInputBehavior(UInputBehavior * Behavior,void * Source)
```

Передаёт управление InputBehaviors->Add с аргументами Behavior, Source. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает InputBehaviors->Add(Behavior, Source)
```

<a id="sym-1444492"></a>

## UInteractiveTool::RemoveInputBehaviorsBySource

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 70 · function

```
void UInteractiveTool::RemoveInputBehaviorsBySource(void * Source)
```

Передаёт управление InputBehaviors->RemoveBySource с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает InputBehaviors->RemoveBySource(Source)
```

<a id="sym-1444493"></a>

## UInteractiveTool::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 75 · function

```
const UInputBehaviorSet * UInteractiveTool::GetInputBehaviors() const
```

AST · строки 75–78

```
77 Возвращает InputBehaviors
```

<a id="sym-1444494"></a>

## UInteractiveTool::AddToolPropertySource

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 81 · function

```
void UInteractiveTool::AddToolPropertySource(UObject * PropertyObject)
```

AST · строки 81–87

```
83 Вызывает check(ToolPropertyObjects.Contains(PropertyObject) == false)
84 Вызывает ToolPropertyObjects.Add(PropertyObject)
86 Вызывает OnPropertySetsModified.Broadcast()
```

<a id="sym-1444495"></a>

## UInteractiveTool::AddToolPropertySource

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 89 · function

```
void UInteractiveTool::AddToolPropertySource(UInteractiveToolPropertySet * PropertySet)
```

AST · строки 89–100

```
91 Вызывает check(ToolPropertyObjects.Contains(PropertySet) == false)
92 Вызывает ToolPropertyObjects.Add(PropertySet)
94 Вызывает PropertySet->GetOnModified().AddLambda([this](UObject* PropertySetArg, FProperty* PropertyArg) { OnPropertyModified(PropertySetArg, PropertyArg); })
99 Вызывает OnPropertySetsModified.Broadcast()
```

<a id="sym-1444496"></a>

## UInteractiveTool::AddToolPropertySource::__anonc2214b3b0102

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 95 · function

```
UInteractiveTool::AddToolPropertySource::__anonc2214b3b0102(UObject* PropertySetArg, FProperty* PropertyArg)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this]
96 Вызывает OnPropertyModified(PropertySetArg, PropertyArg)
```

<a id="sym-1444497"></a>

## UInteractiveTool::RemoveToolPropertySource

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 102 · function

```
bool UInteractiveTool::RemoveToolPropertySource(UInteractiveToolPropertySet * PropertySet)
```

AST · строки 102–113

```
104 Объявляет — int32 NumRemoved = ToolPropertyObjects.Remove(PropertySet);
105 Если (NumRemoved == 0)
107   Возвращает false
110 Вызывает PropertySet->GetOnModified().Clear()
111 Вызывает OnPropertySetsModified.Broadcast()
112 Возвращает true
```

<a id="sym-1444498"></a>

## UInteractiveTool::ReplaceToolPropertySource

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 115 · function

```
bool UInteractiveTool::ReplaceToolPropertySource(UInteractiveToolPropertySet * CurPropertySet,UInteractiveToolPropertySet * ReplaceWith,bool bSetToEnabled)
```

AST · строки 115–138

```
117 Объявляет — int32 Index = ToolPropertyObjects.Find(CurPropertySet);
118 Если (Index == INDEX_NONE)
120   Возвращает false
122 Вызывает CurPropertySet->GetOnModified().Clear()
124 Вызывает ReplaceWith->GetOnModified().AddLambda([this](UObject* PropertySetArg, FProperty* PropertyArg) { OnPropertyModified(PropertySetArg, PropertyArg); })
129 Записывает в ToolPropertyObjects[Index] значение ReplaceWith
131 Если (bSetToEnabled)
133   Записывает в ReplaceWith->bIsPropertySetEnabled значение true
136 Вызывает OnPropertySetsModified.Broadcast()
137 Возвращает true
```

<a id="sym-1444499"></a>

## UInteractiveTool::ReplaceToolPropertySource::__anonc2214b3b0202

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 125 · function

```
UInteractiveTool::ReplaceToolPropertySource::__anonc2214b3b0202(UObject* PropertySetArg, FProperty* PropertyArg)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Вызывает OnPropertyModified(PropertySetArg, PropertyArg)
```

<a id="sym-1444500"></a>

## UInteractiveTool::SetToolPropertySourceEnabled

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 140 · function

```
bool UInteractiveTool::SetToolPropertySourceEnabled(UInteractiveToolPropertySet * PropertySet,bool bEnabled)
```

AST · строки 140–153

```
142 Объявляет — int32 Index = ToolPropertyObjects.Find(PropertySet);
143 Если (Index == INDEX_NONE)
145   Возвращает false
147 Если (PropertySet->bIsPropertySetEnabled != bEnabled)
149   Записывает в PropertySet->bIsPropertySetEnabled значение bEnabled
150   Вызывает OnPropertySetsModified.Broadcast()
152 Возвращает true
```

<a id="sym-1444501"></a>

## UInteractiveTool::NotifyOfPropertyChangeByTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 155 · function

```
void UInteractiveTool::NotifyOfPropertyChangeByTool(UInteractiveToolPropertySet * PropertySet) const
```

Передаёт управление OnPropertyModifiedDirectlyByTool.Broadcast с аргументами PropertySet. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает OnPropertyModifiedDirectlyByTool.Broadcast(PropertySet)
```

<a id="sym-1444502"></a>

## UInteractiveTool::GetToolProperties

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 160 · function

```
TArray<UObject * > UInteractiveTool::GetToolProperties(bool bEnabledOnly) const
```

AST · строки 160–178

```
162 Если (bEnabledOnly == false)
164   Возвращает ToolPropertyObjects
167 Объявляет — TArray<UObject*> Properties;
168 Перебор — for (UObject* Object : ToolPropertyObjects)
170   Объявляет — UInteractiveToolPropertySet* Prop = Cast<UInteractiveToolPropertySet>(Object);
171   Если (Prop == nullptr || Prop->IsPropertySetEnabled())
173     Вызывает Properties.Add(Object)
177 Возвращает Properties
```

<a id="sym-1444503"></a>

## UInteractiveToolPropertySet::SaveProperties

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 180 · function

```
void UInteractiveToolPropertySet::SaveProperties(UInteractiveTool * SaveFromTool,const FString & CacheIdentifier)
```

Передаёт управление SaveRestoreProperties с аргументами SaveFromTool, CacheIdentifier, true. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает SaveRestoreProperties(SaveFromTool, CacheIdentifier, true)
```

<a id="sym-1444504"></a>

## UInteractiveToolPropertySet::RestoreProperties

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 185 · function

```
void UInteractiveToolPropertySet::RestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier)
```

Передаёт управление SaveRestoreProperties с аргументами RestoreToTool, CacheIdentifier, false. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает SaveRestoreProperties(RestoreToTool, CacheIdentifier, false)
```

<a id="sym-1444505"></a>

## UInteractiveToolPropertySet::SaveRestoreProperties

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 190 · function

```
void UInteractiveToolPropertySet::SaveRestoreProperties(UInteractiveTool * RestoreToTool,const FString & CacheIdentifier,bool bSaving)
```

AST с фрагментами · строки 190–212

```
192 Объявляет — UInteractiveToolPropertySet* PropertyCache = bSaving ? FindOrAddDynamicPropertyCache(CacheIdentifier) : FindDynamicPropertyCache(CacheIdentifier);
193 Если (PropertyCache == nullptr)
195   Завершает вызов без значения
197 Перебор — for ( FProperty* Prop : TFieldRange<FProperty>(GetClass()) )
199   Ветка препроцессора — #if WITH_EDITOR
200     Если (!Prop->HasMetaData(TEXT("TransientToolProperty")))
200       Операция — 
203   Объявляет — void* DestValue = Prop->ContainerPtrToValuePtr<void>(this);
204   Объявляет — void* SrcValue = Prop->ContainerPtrToValuePtr<void>(PropertyCache);
205   Если ( bSaving )
207     Вызывает Swap(SrcValue, DestValue)
209   Вызывает Prop->CopySingleValue(DestValue, SrcValue)
```

<a id="sym-1444506"></a>

## UInteractiveToolPropertySet::GetDynamicPropertyCache

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 215 · function

```
TObjectPtr<UInteractiveToolPropertySet> UInteractiveToolPropertySet::GetDynamicPropertyCache(const FString & CacheIdentifier,bool & bWasCreatedOut)
```

AST · строки 215–240

```
217 Записывает в bWasCreatedOut значение false
218 Объявляет — UInteractiveToolPropertySet* CDO = GetMutableDefault<UInteractiveToolPropertySet>(GetClass());
219 Объявляет — TObjectPtr<UInteractiveToolPropertySet>* Found = CDO->CachedPropertiesMap.Find(CacheIdentifier);
220 Если (Found == nullptr)
222   Объявляет — TObjectPtr<UInteractiveToolPropertySet> NewPropCache = NewObject<UInteractiveToolPropertySet>((UObject*)GetTransientPackage(), GetClass());
223   Вызывает ensure(NewPropCache != nullptr)
224   Вызывает CDO->CachedPropertiesMap.Add(CacheIdentifier, NewPropCache)
225   Записывает в bWasCreatedOut значение true
226   Возвращает NewPropCache
229 Если ( ensure(*Found != nullptr) == false )
232   Объявляет — TObjectPtr<UInteractiveToolPropertySet> NewPropCache = NewObject<UInteractiveToolPropertySet>((UObject*)GetTransientPackage(), GetClass());
233   Вызывает ensure(NewPropCache != nullptr)
234   Записывает в CDO->CachedPropertiesMap[CacheIdentifier] значение NewPropCache
235   Записывает в bWasCreatedOut значение true
236   Возвращает NewPropCache
239 Возвращает *Found
```

<a id="sym-1444507"></a>

## UInteractiveToolPropertySet::FindDynamicPropertyCache

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 243 · function

```
TObjectPtr<UInteractiveToolPropertySet> UInteractiveToolPropertySet::FindDynamicPropertyCache(const FString & CacheIdentifier) const
```

AST · строки 243–248

```
245 Объявляет — UInteractiveToolPropertySet* CDO = GetMutableDefault<UInteractiveToolPropertySet>(GetClass());
246 Объявляет — TObjectPtr<UInteractiveToolPropertySet>* Found = CDO->CachedPropertiesMap.Find(CacheIdentifier);
247 Возвращает Found ? *Found : nullptr
```

<a id="sym-1444508"></a>

## UInteractiveToolPropertySet::FindOrAddDynamicPropertyCache

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 251 · function

```
TObjectPtr<UInteractiveToolPropertySet> UInteractiveToolPropertySet::FindOrAddDynamicPropertyCache(const FString & CacheIdentifier) const
```

AST · строки 251–273

```
253 Объявляет — UInteractiveToolPropertySet* CDO = GetMutableDefault<UInteractiveToolPropertySet>(GetClass());
254 Объявляет — TObjectPtr<UInteractiveToolPropertySet>* Found = CDO->CachedPropertiesMap.Find(CacheIdentifier);
255 Если (Found == nullptr)
257   Объявляет — TObjectPtr<UInteractiveToolPropertySet> NewPropCache = NewObject<UInteractiveToolPropertySet>((UObject*)GetTransientPackage(), GetClass());
258   Вызывает ensure(NewPropCache != nullptr)
259   Вызывает CDO->CachedPropertiesMap.Add(CacheIdentifier, NewPropCache)
260   Возвращает NewPropCache
263 Если ( ensure(*Found != nullptr) == false )
266   Объявляет — TObjectPtr<UInteractiveToolPropertySet> NewPropCache = NewObject<UInteractiveToolPropertySet>((UObject*)GetTransientPackage(), GetClass());
267   Вызывает ensure(NewPropCache != nullptr)
268   Записывает в CDO->CachedPropertiesMap[CacheIdentifier] значение NewPropCache
269   Возвращает NewPropCache
272 Возвращает *Found
```

<a id="sym-1444509"></a>

## UInteractiveTool::RegisterActions

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 276 · function

```
void UInteractiveTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 276–278

```
277 Пустое тело функции.
```

<a id="sym-1444510"></a>

## UInteractiveTool::GetActionSet

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 280 · function

```
FInteractiveToolActionSet * UInteractiveTool::GetActionSet()
```

AST · строки 280–288

```
282 Если (ToolActionSet == nullptr)
284   Записывает в ToolActionSet значение new FInteractiveToolActionSet()
285   Вызывает RegisterActions(*ToolActionSet)
287 Возвращает ToolActionSet
```

<a id="sym-1444511"></a>

## UInteractiveTool::ExecuteAction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 290 · function

```
void UInteractiveTool::ExecuteAction(int32 ActionID)
```

AST · строки 290–293

```
292 Вызывает GetActionSet()->ExecuteAction(ActionID)
```

<a id="sym-1444512"></a>

## UInteractiveTool::HasCancel

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 297 · function

```
bool UInteractiveTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 297–300

```
299 Возвращает false
```

<a id="sym-1444513"></a>

## UInteractiveTool::HasAccept

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 302 · function

```
bool UInteractiveTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–305

```
304 Возвращает false
```

<a id="sym-1444514"></a>

## UInteractiveTool::CanAccept

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 307 · function

```
bool UInteractiveTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 307–310

```
309 Возвращает false
```

<a id="sym-1444515"></a>

## UInteractiveTool::UpdateAcceptWarnings

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 313 · function

```
void UInteractiveTool::UpdateAcceptWarnings(EAcceptWarning Warning)
```

AST · строки 313–332

```
315 Выбор ветви — switch (Warning)
317   Ветка EAcceptWarning::NoWarning
318     Если (bLastShowedAcceptWarning)
321       Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
323     Выходит из ближайшего цикла или switch — break;
324   Ветка EAcceptWarning::EmptyForbidden
325     Вызывает GetToolManager()->DisplayMessage(LOCTEXT("CannotCreateEmptyMesh", "WARNING: Tool doesn't allow creation of an empty mesh."), EToolMessageLevel::UserWarning)
327     Выходит из ближайшего цикла или switch — break;
328   Ветка default
329     Вызывает check(false)
331 Записывает в bLastShowedAcceptWarning значение Warning != EAcceptWarning::NoWarning
```

<a id="sym-1444516"></a>

## UInteractiveTool::Tick

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 335 · function

```
void UInteractiveTool::Tick(float DeltaTime)
```

AST · строки 335–353

```
337 Перебор — for (auto& Object : ToolPropertyObjects)
339   Объявляет — auto* Propset = Cast<UInteractiveToolPropertySet>(ToRawPtr(Object));
340   Если ( Propset != nullptr )
342     Если ( Propset->IsPropertySetEnabled() )
344       Вызывает Propset->CheckAndUpdateWatched()
346     Иначе
348       Вызывает Propset->SilentUpdateWatched()
352 Вызывает OnTick(DeltaTime)
```

<a id="sym-1444517"></a>

## UInteractiveTool::GetToolManager

Source/Runtime/InteractiveToolsFramework/Private/InteractiveTool.cpp, строка 355 · function

```
UInteractiveToolManager * UInteractiveTool::GetToolManager() const
```

AST · строки 355–360

```
357 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(GetOuter());
358 Вызывает check(ToolManager != nullptr)
359 Возвращает ToolManager
```

<a id="sym-1444518"></a>

## FInteractiveToolActionSet::RegisterAction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolActionSet.cpp, строка 8 · function

```
void FInteractiveToolActionSet::RegisterAction(UInteractiveTool * Tool,int32 ActionID,const FString & ActionName,const FText & ShortUIName,const FText & DescriptionText,EModifierKey::Type Modifiers,const FKey & ShortcutKey,TFunction<void ()> ActionFunction,EToolActionKeyRepeatMode KeyRepeatMode)
```

AST · строки 8–28

```
14 Вызывает checkf(FindActionByID(ActionID) == nullptr, TEXT("InteractiveToolActionSet::RegisterAction: Action ID is already registered!"))
16 Объявляет — FInteractiveToolAction NewAction;
17 Записывает в NewAction.ClassType значение Tool->GetClass()
18 Записывает в NewAction.ActionID значение ActionID
19 Записывает в NewAction.ActionName значение ActionName
20 Записывает в NewAction.ShortName значение ShortUIName
21 Записывает в NewAction.Description значение DescriptionText
22 Записывает в NewAction.DefaultModifiers значение Modifiers
23 Записывает в NewAction.DefaultKey значение ShortcutKey
24 Записывает в NewAction.KeyRepeatMode значение KeyRepeatMode
25 Записывает в NewAction.OnAction значение ActionFunction
27 Вызывает Actions.Add(NewAction)
```

<a id="sym-1444519"></a>

## FInteractiveToolActionSet::FindActionByID

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolActionSet.cpp, строка 31 · function

```
const FInteractiveToolAction * FInteractiveToolActionSet::FindActionByID(int32 ActionID) const
```

AST · строки 31–41

```
33 Перебор — for (const FInteractiveToolAction& Action : Actions)
35   Если (Action.ActionID == ActionID)
37     Возвращает &Action
40 Возвращает nullptr
```

<a id="sym-1444520"></a>

## FInteractiveToolActionSet::CollectActions

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolActionSet.cpp, строка 45 · function

```
void FInteractiveToolActionSet::CollectActions(TArray<FInteractiveToolAction> & OutActions) const
```

AST · строки 45–51

```
47 Перебор — for (const FInteractiveToolAction& Action : Actions)
49   Вызывает OutActions.Add(Action)
```

<a id="sym-1444521"></a>

## FInteractiveToolActionSet::ExecuteAction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolActionSet.cpp, строка 54 · function

```
void FInteractiveToolActionSet::ExecuteAction(int32 ActionID) const
```

AST · строки 54–61

```
56 Объявляет — const FInteractiveToolAction* Found = FindActionByID(ActionID);
57 Если (Found != nullptr)
59   Вызывает Found->OnAction()
```

<a id="sym-1444522"></a>

## UInteractiveToolManager::UInteractiveToolManager

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 15 · function

```
UInteractiveToolManager::UInteractiveToolManager()
```

AST · строки 15–28

```
17 Записывает в QueriesAPI значение nullptr
18 Записывает в TransactionsAPI значение nullptr
19 Записывает в InputRouter значение nullptr
21 Записывает в ActiveLeftBuilder значение nullptr
22 Записывает в ActiveLeftTool значение nullptr
24 Записывает в ActiveRightBuilder значение nullptr
25 Записывает в ActiveRightTool значение nullptr
27 Записывает в ActiveToolChangeTrackingMode значение EToolChangeTrackingMode::UndoToExit
```

<a id="sym-1444523"></a>

## UInteractiveToolManager::Initialize

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 31 · function

```
void UInteractiveToolManager::Initialize(IToolsContextQueriesAPI * queriesAPI,IToolsContextTransactionsAPI * transactionsAPI,UInputRouter * InputRouterIn)
```

AST · строки 31–38

```
33 Записывает в this->QueriesAPI значение queriesAPI
34 Записывает в this->TransactionsAPI значение transactionsAPI
35 Записывает в this->InputRouter значение InputRouterIn
37 Записывает в bIsActive значение true
```

<a id="sym-1444524"></a>

## UInteractiveToolManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 41 · function

```
void UInteractiveToolManager::Shutdown()
```

AST · строки 41–57

```
43 Записывает в this->QueriesAPI значение nullptr
45 Если (ActiveLeftTool != nullptr)
47   Вызывает DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
49 Если (ActiveRightTool != nullptr)
51   Вызывает DeactivateTool(EToolSide::Right, EToolShutdownType::Cancel)
54 Записывает в this->TransactionsAPI значение nullptr
56 Записывает в bIsActive значение false
```

<a id="sym-1444525"></a>

## UInteractiveToolManager::DoPostBuild

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 59 · function

```
void UInteractiveToolManager::DoPostBuild(EToolSide Side,UInteractiveTool * InBuiltTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & InBuilderState)
```

AST · строки 59–63

```
61 Вызывает InToolBuilder->PostBuildTool(InBuiltTool, InBuilderState)
62 Вызывает OnToolPostBuild.Broadcast(this, Side, InBuiltTool, InToolBuilder, InBuilderState)
```

<a id="sym-1444526"></a>

## UInteractiveToolManager::DoPostSetup

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 65 · function

```
void UInteractiveToolManager::DoPostSetup(EToolSide Side,UInteractiveTool * InInteractiveTool,UInteractiveToolBuilder * InToolBuilder,const FToolBuilderState & InBuilderState)
```

AST · строки 65–69

```
67 Вызывает InToolBuilder->PostSetupTool(InInteractiveTool, InBuilderState)
68 Вызывает OnToolPostSetup.Broadcast(this, Side, InInteractiveTool)
```

<a id="sym-1444527"></a>

## UInteractiveToolManager::RegisterToolType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 72 · function

```
void UInteractiveToolManager::RegisterToolType(const FString & Identifier,UInteractiveToolBuilder * Builder)
```

AST · строки 72–78

```
74 Если (ensure(ToolBuilders.Contains(Identifier) == false))
76   Вызывает ToolBuilders.Add(Identifier, Builder)
```

<a id="sym-1444528"></a>

## UInteractiveToolManager::UnregisterToolType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 80 · function

```
void UInteractiveToolManager::UnregisterToolType(const FString & Identifier)
```

AST · строки 80–91

```
82 Если (ActiveLeftToolName == Identifier)
84   Вызывает DeactivateTool(EToolSide::Left, EToolShutdownType::Cancel)
86 Если (ActiveRightToolName == Identifier)
88   Вызывает DeactivateTool(EToolSide::Right, EToolShutdownType::Cancel)
90 Вызывает ToolBuilders.Remove(Identifier)
```

<a id="sym-1444529"></a>

## UInteractiveToolManager::SelectActiveToolType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 94 · function

```
bool UInteractiveToolManager::SelectActiveToolType(EToolSide Side,const FString & Identifier)
```

AST · строки 94–112

```
96 Если (ToolBuilders.Contains(Identifier))
98   Объявляет — UInteractiveToolBuilder* Builder = ToolBuilders[Identifier];
99   Если (Side == EToolSide::Right)
101     Записывает в ActiveRightBuilder значение Builder
102     Записывает в ActiveRightBuilderName значение Identifier
104   Иначе
106     Записывает в ActiveLeftBuilder значение Builder
107     Записывает в ActiveLeftBuilderName значение Identifier
109   Возвращает true
111 Возвращает false
```

<a id="sym-1444530"></a>

## UInteractiveToolManager::GetActiveToolType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 115 · function

```
const FString & UInteractiveToolManager::GetActiveToolType(EToolSide Side) const
```

Границы Ctags · строки 115–118

```
117 Возвращает Side == EToolSide::Right ? ActiveRightBuilderName : ActiveLeftBuilderName
```

<a id="sym-1444531"></a>

## UInteractiveToolManager::CanActivateTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 121 · function

```
bool UInteractiveToolManager::CanActivateTool(EToolSide Side,FString Identifier)
```

AST · строки 121–138

```
123 Если (ensure(Side == EToolSide::Left) == false)
125   Возвращает false
128 Если (ToolBuilders.Contains(Identifier))
130   Объявляет — FToolBuilderState InputState;
131   Вызывает QueriesAPI->GetCurrentSelectionState(InputState)
133   Объявляет — UInteractiveToolBuilder* Builder = ToolBuilders[Identifier];
134   Возвращает Builder->CanBuildTool(InputState)
137 Возвращает false
```

<a id="sym-1444532"></a>

## UInteractiveToolManager::ActivateTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 141 · function

```
bool UInteractiveToolManager::ActivateTool(EToolSide Side)
```

AST · строки 141–188

```
143 Если (ensure(Side == EToolSide::Left) == false)
145   Возвращает false
149 Объявляет — bool bInTransaction = false;
150 Если (ActiveToolChangeTrackingMode == EToolChangeTrackingMode::FullUndoRedo)
152   Вызывает BeginUndoTransaction(LOCTEXT("ToolChange", "Change Tool"))
153   Записывает в bInTransaction значение true
156 Если (ActiveLeftTool != nullptr)
158   Вызывает DeactivateTool(EToolSide::Left, GetPreferredShutdownType(EToolSide::Left, EToolShutdownReason::SwitchTool))
161 Если (ActiveLeftBuilder == nullptr || ActivateToolInternal(Side) == false)
163   Если (bInTransaction)
165     Вызывает EndUndoTransaction()
167   Возвращает false
170 Если (ActiveToolChangeTrackingMode == EToolChangeTrackingMode::FullUndoRedo)
172   Если (ensure(TransactionsAPI))
174     Вызывает TransactionsAPI->AppendChange(this, MakeUnique<FActivateToolChange>(Side, ActiveLeftToolName), LOCTEXT("ActivateToolChange", "Activate Tool"))
177 Иначе
177   Если (ActiveToolChangeTrackingMode == EToolChangeTrackingMode::UndoToExit)
179     Вызывает EmitObjectChange(this, MakeUnique<FBeginToolChange>(), LOCTEXT("ActivateToolChange", "Activate Tool"))
182 Если (bInTransaction)
184   Вызывает EndUndoTransaction()
187 Возвращает true
```

<a id="sym-1444533"></a>

## UInteractiveToolManager::ActivateToolInternal

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 191 · function

```
bool UInteractiveToolManager::ActivateToolInternal(EToolSide Side)
```

AST · строки 191–233

```
194 Объявляет — FToolBuilderState InputState;
195 Вызывает QueriesAPI->GetCurrentSelectionState(InputState)
197 Если (ActiveLeftBuilder->CanBuildTool(InputState) == false)
199   Вызывает TransactionsAPI->DisplayMessage(LOCTEXT("ActivateToolCanBuildFailMessage", "UInteractiveToolManager::ActivateTool: CanBuildTool returned false."), EToolMessageLevel::Internal)
200   Возвращает false
203 Записывает в ActiveLeftTool значение ActiveLeftBuilder->BuildTool(InputState)
204 Если (ActiveLeftTool == nullptr)
206   Возвращает false
208 Записывает в ActiveLeftToolName значение ActiveLeftBuilderName
209 Вызывает DoPostBuild(Side, ActiveLeftTool, ActiveLeftBuilder, InputState)
211 Записывает в bInToolSetup значение true
212 Вызывает ActiveLeftTool->Setup()
213 Записывает в bInToolSetup значение false
214 Если (bToolRequestedTerminationDuringSetup)
216   Записывает в bToolRequestedTerminationDuringSetup значение false
217   Вызывает ActiveLeftTool->Shutdown(EToolShutdownType::Cancel)
218   Записывает в ActiveLeftTool значение nullptr
219   Вызывает ActiveLeftToolName.Empty()
220   Возвращает false
223 Вызывает DoPostSetup(Side, ActiveLeftTool, ActiveLeftBuilder, InputState)
226 Вызывает InputRouter->RegisterSource(ActiveLeftTool)
228 Вызывает PostInvalidation()
230 Вызывает OnToolStarted.Broadcast(this, ActiveLeftTool)
232 Возвращает true
```

<a id="sym-1444534"></a>

## UInteractiveToolManager::DeactivateTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 237 · function

```
void UInteractiveToolManager::DeactivateTool(EToolSide Side,EToolShutdownType ShutdownType)
```

AST · строки 237–260

```
239 Если (ensure(Side == EToolSide::Left) == false)
241   Завершает вызов без значения
243 Если (bInToolShutdown)
245   Завершает вызов без значения
248 Если (ActiveLeftTool != nullptr)
250   Если (ActiveToolChangeTrackingMode == EToolChangeTrackingMode::FullUndoRedo)
252     Если (ensure(TransactionsAPI))
254       Вызывает TransactionsAPI->AppendChange(this, MakeUnique<FActivateToolChange>(Side, ActiveLeftToolName, ShutdownType), LOCTEXT("DeactivateToolChange", "Deactivate Tool"))
258   Вызывает DeactivateToolInternal(Side, ShutdownType)
```

<a id="sym-1444535"></a>

## UInteractiveToolManager::GetPreferredShutdownType

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 262 · function

```
EToolShutdownType UInteractiveToolManager::GetPreferredShutdownType(EToolSide Side,EToolShutdownReason ShutdownReason)
```

AST · строки 262–294

```
265 Объявляет — EToolShutdownType ShutdownType = EToolShutdownType::Completed;
266 Выбор ветви — switch (ToolSwitchMode)
268   Ветка EToolManagerToolSwitchMode::AcceptIfAble
269   Ветка EToolManagerToolSwitchMode::CustomizableAcceptIfAble
270     Записывает в ShutdownType значение CanAcceptActiveTool(Side) ? EToolShutdownType::Accept : CanCancelActiveTool(Side) ? EToolShutdownType::Cancel : EToolShutdownType::Completed
273     Выходит из ближайшего цикла или switch — break;
274   Ветка EToolManagerToolSwitchMode::CancelIfAble
275   Ветка EToolManagerToolSwitchMode::CustomizableCancelIfAble
276     Записывает в ShutdownType значение CanCancelActiveTool(Side) ? EToolShutdownType::Cancel : EToolShutdownType::Completed
277     Выходит из ближайшего цикла или switch — break;
278   Ветка default
279     Вызывает ensure(false)
283 Если (ToolSwitchMode == EToolManagerToolSwitchMode::CustomizableAcceptIfAble || ToolSwitchMode == EToolManagerToolSwitchMode::CustomizableCancelIfAble)
286   Если (IInteractiveToolShutdownQueryAPI* ShutdownQueryAPI = Cast<IInteractiveToolShutdownQueryAPI>(ActiveLeftTool))
288     Записывает в ShutdownType значение ShutdownQueryAPI->GetPreferredShutdownType( ShutdownReason, ShutdownType)
293 Возвращает ShutdownType
```

<a id="sym-1444536"></a>

## UInteractiveToolManager::DeactivateToolInternal

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 296 · function

```
void UInteractiveToolManager::DeactivateToolInternal(EToolSide Side,EToolShutdownType ShutdownType)
```

AST · строки 296–325

```
298 Если (Side == EToolSide::Left)
300   Если (!ensure(ActiveLeftTool))
302     Завершает вызов без значения
305   Записывает в bInToolShutdown значение true
309   Вызывает InputRouter->DeregisterSource(ActiveLeftTool)
311   Вызывает ActiveLeftTool->Shutdown(ShutdownType)
314   Объявляет — UInteractiveTool* DoneTool = ActiveLeftTool;
315   Записывает в ActiveLeftTool значение nullptr
316   Вызывает ActiveLeftToolName.Empty()
318   Вызывает PostInvalidation()
320   Вызывает OnToolEndedWithStatus.Broadcast(this, DoneTool, ShutdownType)
321   Вызывает OnToolEnded.Broadcast(this, DoneTool)
323   Записывает в bInToolShutdown значение false
```

<a id="sym-1444537"></a>

## UInteractiveToolManager::HasActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 329 · function

```
bool UInteractiveToolManager::HasActiveTool(EToolSide Side) const
```

AST · строки 329–332

```
331 Возвращает (Side == EToolSide::Left) ? (ActiveLeftTool != nullptr) : (ActiveRightTool != nullptr)
```

<a id="sym-1444538"></a>

## UInteractiveToolManager::HasAnyActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 334 · function

```
bool UInteractiveToolManager::HasAnyActiveTool() const
```

AST · строки 334–337

```
336 Возвращает ActiveLeftTool != nullptr || ActiveRightTool != nullptr
```

<a id="sym-1444539"></a>

## UInteractiveToolManager::GetActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 340 · function

```
UInteractiveTool * UInteractiveToolManager::GetActiveTool(EToolSide Side)
```

AST · строки 340–343

```
342 Возвращает (Side == EToolSide::Left) ? ActiveLeftTool : ActiveRightTool
```

<a id="sym-1444540"></a>

## UInteractiveToolManager::GetActiveToolBuilder

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 345 · function

```
UInteractiveToolBuilder * UInteractiveToolManager::GetActiveToolBuilder(EToolSide Side)
```

AST · строки 345–348

```
347 Возвращает (Side == EToolSide::Left) ? ActiveLeftBuilder : ActiveRightBuilder
```

<a id="sym-1444541"></a>

## UInteractiveToolManager::GetActiveToolName

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 350 · function

```
FString UInteractiveToolManager::GetActiveToolName(EToolSide Side)
```

AST · строки 350–357

```
352 Если (GetActiveTool(Side) == nullptr)
354   Возвращает FString()
356 Возвращает (Side == EToolSide::Left) ? ActiveLeftToolName : ActiveRightToolName
```

<a id="sym-1444542"></a>

## UInteractiveToolManager::CanAcceptActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 360 · function

```
bool UInteractiveToolManager::CanAcceptActiveTool(EToolSide Side)
```

AST · строки 360–367

```
362 Если (ActiveLeftTool != nullptr)
364   Возвращает ActiveLeftTool->HasAccept() && ActiveLeftTool->CanAccept()
366 Возвращает false
```

<a id="sym-1444543"></a>

## UInteractiveToolManager::CanCancelActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 369 · function

```
bool UInteractiveToolManager::CanCancelActiveTool(EToolSide Side)
```

AST · строки 369–376

```
371 Если (ActiveLeftTool != nullptr)
373   Возвращает ActiveLeftTool->HasCancel()
375 Возвращает false
```

<a id="sym-1444544"></a>

## UInteractiveToolManager::ConfigureChangeTrackingMode

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 380 · function

```
void UInteractiveToolManager::ConfigureChangeTrackingMode(EToolChangeTrackingMode ChangeMode)
```

Выполняет присваивание ActiveToolChangeTrackingMode из ChangeMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–383

```
382 Записывает в ActiveToolChangeTrackingMode значение ChangeMode
```

<a id="sym-1444545"></a>

## UInteractiveToolManager::GetChangeTrackingMode

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 385 · function

```
EToolChangeTrackingMode UInteractiveToolManager::GetChangeTrackingMode() const
```

AST · строки 385–388

```
387 Возвращает ActiveToolChangeTrackingMode
```

<a id="sym-1444546"></a>

## UInteractiveToolManager::Tick

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 391 · function

```
void UInteractiveToolManager::Tick(float DeltaTime)
```

AST · строки 391–402

```
393 Если (ActiveLeftTool != nullptr)
395   Вызывает ActiveLeftTool->Tick(DeltaTime)
398 Если (ActiveRightTool!= nullptr)
400   Вызывает ActiveRightTool->Tick(DeltaTime)
```

<a id="sym-1444547"></a>

## UInteractiveToolManager::Render

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 405 · function

```
void UInteractiveToolManager::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 405–416

```
407 Если (ActiveLeftTool != nullptr)
409   Вызывает ActiveLeftTool->Render(RenderAPI)
412 Если (ActiveRightTool != nullptr)
414   Вызывает ActiveRightTool->Render(RenderAPI)
```

<a id="sym-1444548"></a>

## UInteractiveToolManager::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 418 · function

```
void UInteractiveToolManager::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 418–429

```
420 Если (ActiveLeftTool != nullptr)
422   Вызывает ActiveLeftTool->DrawHUD(Canvas, RenderAPI)
425 Если (ActiveRightTool != nullptr)
427   Вызывает ActiveRightTool->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-1444549"></a>

## UInteractiveToolManager::GetPairedGizmoManager

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 433 · function

```
UInteractiveGizmoManager * UInteractiveToolManager::GetPairedGizmoManager()
```

AST · строки 433–436

```
435 Возвращает Cast<UInteractiveToolsContext>(GetOuter())->GizmoManager
```

<a id="sym-1444550"></a>

## UInteractiveToolManager::GetContextObjectStore

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 438 · function

```
UContextObjectStore * UInteractiveToolManager::GetContextObjectStore() const
```

AST · строки 438–441

```
440 Возвращает Cast<UInteractiveToolsContext>(GetOuter())->ContextObjectStore
```

<a id="sym-1444551"></a>

## UInteractiveToolManager::DisplayMessage

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 443 · function

```
void UInteractiveToolManager::DisplayMessage(const FText & Message,EToolMessageLevel Level)
```

Передаёт управление TransactionsAPI->DisplayMessage с аргументами Message, Level. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает TransactionsAPI->DisplayMessage(Message, Level)
```

<a id="sym-1444552"></a>

## UInteractiveToolManager::PostInvalidation

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 448 · function

```
void UInteractiveToolManager::PostInvalidation()
```

Передаёт управление TransactionsAPI->PostInvalidation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает TransactionsAPI->PostInvalidation()
```

<a id="sym-1444553"></a>

## UInteractiveToolManager::BeginUndoTransaction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 454 · function

```
void UInteractiveToolManager::BeginUndoTransaction(const FText & Description)
```

Передаёт управление TransactionsAPI->BeginUndoTransaction с аргументами Description. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает TransactionsAPI->BeginUndoTransaction(Description)
```

<a id="sym-1444554"></a>

## UInteractiveToolManager::EndUndoTransaction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 459 · function

```
void UInteractiveToolManager::EndUndoTransaction()
```

Передаёт управление TransactionsAPI->EndUndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-1444555"></a>

## UInteractiveToolManager::CancelUndoTransaction

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 464 · function

```
void UInteractiveToolManager::CancelUndoTransaction()
```

Передаёт управление TransactionsAPI->CancelUndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает TransactionsAPI->CancelUndoTransaction()
```

<a id="sym-1444556"></a>

## UInteractiveToolManager::EmitObjectChange

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 469 · function

```
void UInteractiveToolManager::EmitObjectChange(UObject * TargetObject,TUniquePtr<FToolCommandChange> Change,const FText & Description)
```

AST · строки 469–493

```
484 Если (ensure(HasActiveTool(EToolSide::Left)))
486   Объявляет — TUniquePtr<FToolChangeWrapperChange> Wrapper = MakeUnique<FToolChangeWrapperChange>();
487   Записывает в Wrapper->ToolManager значение this
488   Записывает в Wrapper->ActiveTool значение GetActiveTool(EToolSide::Left)
489   Записывает в Wrapper->ToolChange значение MoveTemp(Change)
491   Вызывает TransactionsAPI->AppendChange(TargetObject, MoveTemp(Wrapper), Description)
```

<a id="sym-1444557"></a>

## UInteractiveToolManager::RequestSelectionChange

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 495 · function

```
bool UInteractiveToolManager::RequestSelectionChange(const FSelectedObjectsChangeList & SelectionChange)
```

Возвращает результат TransactionsAPI->RequestSelectionChange с аргументами SelectionChange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает TransactionsAPI->RequestSelectionChange(SelectionChange)
```

<a id="sym-1444558"></a>

## UInteractiveToolManager::PostActiveToolShutdownRequest

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 501 · function

```
bool UInteractiveToolManager::PostActiveToolShutdownRequest(UInteractiveTool * Tool,EToolShutdownType ShutdownType,bool bShowUnexpectedShutdownMessage,const FText & UnexpectedShutdownMessage)
```

AST · строки 501–556

```
504 Если (bShowUnexpectedShutdownMessage)
506   Если (OnToolUnexpectedShutdownMessage.IsBound() == false )
508     Если ( UnexpectedShutdownMessage.IsEmpty() )
510       Объявляет — FString ToolName = (Tool != nullptr) ? Tool->GetToolInfo().ToolDisplayName.ToString() : FString("(Null Tool)");
511       Если ( bInToolSetup )
513         Вызывает UE_LOGF(LogTemp, Error, "[InteractiveToolManager] Tool %ls Could not be Initialized", *ToolName)
515       Иначе
517         Вызывает UE_LOGF(LogTemp, Error, "[InteractiveToolManager] Tool %ls was Shut Down Automatically, no message provided", *ToolName)
520     Иначе
522       Вызывает UE_LOGF(LogTemp, Error, "[InteractiveToolManager] %ls", *UnexpectedShutdownMessage.ToString())
525   Иначе
527     Вызывает OnToolUnexpectedShutdownMessage.Broadcast(this, Tool, UnexpectedShutdownMessage, bInToolSetup)
533 Если (bInToolSetup)
535   Записывает в bToolRequestedTerminationDuringSetup значение true
536   Возвращает true
539 Объявляет — bool bIsActiveTool = (Tool != nullptr) && (ActiveLeftTool == Tool || ActiveRightTool == Tool);
540 Если (!bIsActiveTool)
542   Возвращает false
545 Объявляет — bool bHandled = false;
546 Если (OnToolShutdownRequest.IsBound())
548   Записывает в bHandled значение OnToolShutdownRequest.Execute(this, Tool, ShutdownType)
550 Если (!bHandled)
552   Объявляет — EToolSide WhichSide = (ActiveLeftTool == Tool) ? EToolSide::Left : EToolSide::Right;
553   Вызывает DeactivateTool(WhichSide, ShutdownType)
555 Возвращает true
```

<a id="sym-1444559"></a>

## FBeginToolChange::Apply

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 562 · function

```
void FBeginToolChange::Apply(UObject * Object)
```

AST · строки 562–565

```
563 Пустое тело функции.
```

<a id="sym-1444560"></a>

## FBeginToolChange::Revert

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 567 · function

```
void FBeginToolChange::Revert(UObject * Object)
```

AST · строки 567–577

```
572 Объявляет — UInteractiveToolManager* ToolManager = CastChecked<UInteractiveToolManager>(Object);
573 Если (ToolManager->HasAnyActiveTool())
575   Вызывает ToolManager->DeactivateToolInternal(EToolSide::Left, EToolShutdownType::Cancel)
```

<a id="sym-1444561"></a>

## FBeginToolChange::HasExpired

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 579 · function

```
bool FBeginToolChange::HasExpired(UObject * Object) const
```

AST · строки 579–583

```
581 Объявляет — UInteractiveToolManager* ToolManager = CastChecked<UInteractiveToolManager>(Object);
582 Возвращает (ToolManager == nullptr) || (ToolManager->IsActive() == false) || (ToolManager->HasAnyActiveTool() == false)
```

<a id="sym-1444562"></a>

## FBeginToolChange::ToString

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 585 · function

```
FString FBeginToolChange::ToString() const
```

Возвращает результат FString с аргументами "Begin Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает FString("Begin Tool")
```

<a id="sym-1444563"></a>

## FActivateToolChange::Apply

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 594 · function

```
void FActivateToolChange::Apply(UObject * Object)
```

AST · строки 594–609

```
596 Объявляет — UInteractiveToolManager* ToolManager = CastChecked<UInteractiveToolManager>(Object);
597 Если (ToolManager)
599   Если (bIsDeactivate)
601     Вызывает ToolManager->DeactivateToolInternal(Side, ShutdownType)
603   Иначе
605     Вызывает ToolManager->SelectActiveToolType(Side, ToolType)
606     Вызывает ToolManager->ActivateToolInternal(Side)
```

<a id="sym-1444564"></a>

## FActivateToolChange::Revert

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 611 · function

```
void FActivateToolChange::Revert(UObject * Object)
```

AST · строки 611–626

```
613 Объявляет — UInteractiveToolManager* ToolManager = CastChecked<UInteractiveToolManager>(Object);
614 Если (ToolManager)
616   Если (bIsDeactivate)
618     Вызывает ToolManager->SelectActiveToolType(Side, ToolType)
619     Вызывает ToolManager->ActivateToolInternal(Side)
621   Иначе
623     Вызывает ToolManager->DeactivateToolInternal(Side, ShutdownType)
```

<a id="sym-1444565"></a>

## FActivateToolChange::HasExpired

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 628 · function

```
bool FActivateToolChange::HasExpired(UObject * Object) const
```

AST · строки 628–632

```
630 Объявляет — UInteractiveToolManager* ToolManager = CastChecked<UInteractiveToolManager>(Object);
631 Возвращает (ToolManager == nullptr) || (ToolManager->IsActive() == false)
```

<a id="sym-1444566"></a>

## FActivateToolChange::ToString

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 634 · function

```
FString FActivateToolChange::ToString() const
```

Возвращает результат FString с аргументами "Change Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает FString("Change Tool")
```

<a id="sym-1444567"></a>

## FToolChangeWrapperChange::Apply

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 645 · function

```
void FToolChangeWrapperChange::Apply(UObject * Object)
```

AST · строки 645–651

```
647 Если (ToolChange.IsValid())
649   Вызывает ToolChange->Apply(Object)
```

<a id="sym-1444568"></a>

## FToolChangeWrapperChange::Revert

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 653 · function

```
void FToolChangeWrapperChange::Revert(UObject * Object)
```

AST · строки 653–659

```
655 Если (ToolChange.IsValid())
657   Вызывает ToolChange->Revert(Object)
```

<a id="sym-1444569"></a>

## FToolChangeWrapperChange::HasExpired

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 661 · function

```
bool FToolChangeWrapperChange::HasExpired(UObject * Object) const
```

AST · строки 661–675

```
663 Если (ToolChange.IsValid() && ToolManager.IsValid() && ActiveTool.IsValid())
665   Если (ToolChange->HasExpired(Object))
667     Возвращает true
669   Если (ToolManager->GetActiveTool(EToolSide::Left) == ActiveTool.Get())
671     Возвращает false
674 Возвращает true
```

<a id="sym-1444570"></a>

## FToolChangeWrapperChange::ToString

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolManager.cpp, строка 677 · function

```
FString FToolChangeWrapperChange::ToString() const
```

AST · строки 677–684

```
679 Если (ToolChange.IsValid())
681   Возвращает ToolChange->ToString()
683 Возвращает FString()
```

<a id="sym-1444571"></a>

## UInteractiveToolsContext::UInteractiveToolsContext

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 11 · function

```
UInteractiveToolsContext::UInteractiveToolsContext()
```

AST · строки 11–86

```
13 Записывает в InputRouter значение nullptr
14 Записывает в ToolManager значение nullptr
15 Записывает в GizmoManager значение nullptr
16 Записывает в TargetManager значение nullptr
17 Записывает в ToolGroupManager значение nullptr
18 Записывает в ContextObjectStore значение nullptr
19 Записывает в ToolManagerClass значение UInteractiveToolManager::StaticClass()
21 Вызывает SetCreateInputRouterFunc([](const FContextInitInfo& ContextInfo) { UInputRouter* NewInputRouter = NewObject<UInputRouter>(ContextInfo.ToolsContext); NewInputRouter->Initialize(ContextInfo.TransactionsAPI); return NewInputRouter; })
27 Вызывает SetShutdownInputRouterFunc([](UInputRouter* InputRouterIn) { InputRouterIn->ForceTerminateAll(); InputRouterIn->Shutdown(); })
33 Вызывает SetCreateToolManagerFunc([this](const FContextInitInfo& ContextInfo) { UInteractiveToolManager* NewToolManager = NewObject<UInteractiveToolManager>(ContextInfo.ToolsContext, this->ToolManagerClass.Get()); NewToolManager->Initialize(ContextInfo.QueriesAPI, ContextInfo.TransactionsAPI, ContextInfo.InputRouter); return NewToolManager; })
39 Вызывает SetShutdownToolManagerFunc([](UInteractiveToolManager* ToolManagerIn) { ToolManagerIn->Shutdown(); })
44 Вызывает SetCreateToolTargetManagerFunc([](const FContextInitInfo& ContextInfo) { UToolTargetManager* NewTargetManager = NewObject<UToolTargetManager>(ContextInfo.ToolsContext); NewTargetManager->Initialize(); return NewTargetManager; })
50 Вызывает SetShutdownToolTargetManagerFunc([](UToolTargetManager* TargetManagerIn) { })
54 Вызывает SetCreateGizmoManagerFunc([](const FContextInitInfo& ContextInfo) { UInteractiveGizmoManager* NewGizmoManager = NewObject<UInteractiveGizmoManager>(ContextInfo.ToolsContext); NewGizmoManager->Initialize(ContextInfo.QueriesAPI, ContextInfo.TransactionsAPI, ContextInfo.InputRouter); NewGizmoManager->RegisterDefaultGizmos(); return NewGizmoManager; })
61 Вызывает SetShutdownGizmoManagerFunc([](UInteractiveGizmoManager* GizmoManagerIn) { GizmoManagerIn->Shutdown(); })
66 Вызывает SetCreateContextStoreFunc([](const FContextInitInfo& ContextInfo) { UContextObjectStore* NewContextStore = NewObject<UContextObjectStore>(ContextInfo.ToolsContext); return NewContextStore; })
71 Вызывает SetShutdownContextStoreFunc([](UContextObjectStore* ContextStoreIn) { ContextStoreIn->Shutdown(); })
76 Вызывает SetCreateToolGroupManagerFunc( [](const FContextInitInfo& ContextInfo) { UToolGroupManager* NewToolGroupManager = NewObject<UToolGroupManager>(ContextInfo.ToolsContext); return NewToolGroupManager; })
82 Вызывает SetShutdownToolGroupManagerFunc( [] (UToolGroupManager* ToolGroupManagerIn) { ToolGroupManagerIn->Shutdown(); })
```

<a id="sym-1444572"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930102

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 22 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930102(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 22–26

```
21 Захват лямбды — []
23 Объявляет — UInputRouter* NewInputRouter = NewObject<UInputRouter>(ContextInfo.ToolsContext);
24 Вызывает NewInputRouter->Initialize(ContextInfo.TransactionsAPI)
25 Возвращает NewInputRouter
```

<a id="sym-1444573"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930202

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 28 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930202(UInputRouter* InputRouterIn)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — []
29 Вызывает InputRouterIn->ForceTerminateAll()
30 Вызывает InputRouterIn->Shutdown()
```

<a id="sym-1444574"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930302

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 34 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930302(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 34–38

```
33 Захват лямбды — [this]
35 Объявляет — UInteractiveToolManager* NewToolManager = NewObject<UInteractiveToolManager>(ContextInfo.ToolsContext, this->ToolManagerClass.Get());
36 Вызывает NewToolManager->Initialize(ContextInfo.QueriesAPI, ContextInfo.TransactionsAPI, ContextInfo.InputRouter)
37 Возвращает NewToolManager
```

<a id="sym-1444575"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930402

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 40 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930402(UInteractiveToolManager* ToolManagerIn)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Вызывает ToolManagerIn->Shutdown()
```

<a id="sym-1444576"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930502

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 45 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930502(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 45–49

```
44 Захват лямбды — []
46 Объявляет — UToolTargetManager* NewTargetManager = NewObject<UToolTargetManager>(ContextInfo.ToolsContext);
47 Вызывает NewTargetManager->Initialize()
48 Возвращает NewTargetManager
```

<a id="sym-1444577"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930602

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 51 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930602(UToolTargetManager* TargetManagerIn)
```

Лямбда AST · строки 51–52

```
50 Захват лямбды — []
51 Пустое тело функции.
```

<a id="sym-1444578"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930702

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 55 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930702(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — []
56 Объявляет — UInteractiveGizmoManager* NewGizmoManager = NewObject<UInteractiveGizmoManager>(ContextInfo.ToolsContext);
57 Вызывает NewGizmoManager->Initialize(ContextInfo.QueriesAPI, ContextInfo.TransactionsAPI, ContextInfo.InputRouter)
58 Вызывает NewGizmoManager->RegisterDefaultGizmos()
59 Возвращает NewGizmoManager
```

<a id="sym-1444579"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930802

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 62 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930802(UInteractiveGizmoManager* GizmoManagerIn)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Вызывает GizmoManagerIn->Shutdown()
```

<a id="sym-1444580"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930902

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 67 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930902(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — []
68 Объявляет — UContextObjectStore* NewContextStore = NewObject<UContextObjectStore>(ContextInfo.ToolsContext);
69 Возвращает NewContextStore
```

<a id="sym-1444581"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930a02

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 72 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930a02(UContextObjectStore* ContextStoreIn)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Вызывает ContextStoreIn->Shutdown()
```

<a id="sym-1444582"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930b02

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 77 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930b02(const FContextInitInfo& ContextInfo)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — []
78 Объявляет — UToolGroupManager* NewToolGroupManager = NewObject<UToolGroupManager>(ContextInfo.ToolsContext);
79 Возвращает NewToolGroupManager
```

<a id="sym-1444583"></a>

## UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930c02

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 83 · function

```
UInteractiveToolsContext::UInteractiveToolsContext::__anonc6afe7930c02(UToolGroupManager* ToolGroupManagerIn)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Вызывает ToolGroupManagerIn->Shutdown()
```

<a id="sym-1444584"></a>

## UInteractiveToolsContext::SetCreateInputRouterFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 89 · function

```
void UInteractiveToolsContext::SetCreateInputRouterFunc(TUniqueFunction<UInputRouter * (const FContextInitInfo &)> Func)
```

AST · строки 89–92

```
91 Записывает в CreateInputRouterFunc значение MoveTemp(Func)
```

<a id="sym-1444585"></a>

## UInteractiveToolsContext::SetCreateToolManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 93 · function

```
void UInteractiveToolsContext::SetCreateToolManagerFunc(TUniqueFunction<UInteractiveToolManager * (const FContextInitInfo &)> Func)
```

AST · строки 93–96

```
95 Записывает в CreateToolManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444586"></a>

## UInteractiveToolsContext::SetCreateToolTargetManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 97 · function

```
void UInteractiveToolsContext::SetCreateToolTargetManagerFunc(TUniqueFunction<UToolTargetManager * (const FContextInitInfo &)> Func)
```

AST · строки 97–100

```
99 Записывает в CreateToolTargetManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444587"></a>

## UInteractiveToolsContext::SetCreateGizmoManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 101 · function

```
void UInteractiveToolsContext::SetCreateGizmoManagerFunc(TUniqueFunction<UInteractiveGizmoManager * (const FContextInitInfo &)> Func)
```

AST · строки 101–104

```
103 Записывает в CreateGizmoManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444588"></a>

## UInteractiveToolsContext::SetCreateContextStoreFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 105 · function

```
void UInteractiveToolsContext::SetCreateContextStoreFunc(TUniqueFunction<UContextObjectStore * (const FContextInitInfo &)> Func)
```

AST · строки 105–108

```
107 Записывает в CreateContextStoreFunc значение MoveTemp(Func)
```

<a id="sym-1444589"></a>

## UInteractiveToolsContext::SetCreateToolGroupManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 110 · function

```
void UInteractiveToolsContext::SetCreateToolGroupManagerFunc(TUniqueFunction<UToolGroupManager * (const FContextInitInfo &)> Func)
```

AST · строки 110–113

```
112 Записывает в CreateToolGroupManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444590"></a>

## UInteractiveToolsContext::SetShutdownInputRouterFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 116 · function

```
void UInteractiveToolsContext::SetShutdownInputRouterFunc(TUniqueFunction<void (UInputRouter *)> Func)
```

AST · строки 116–119

```
118 Записывает в ShutdownInputRouterFunc значение MoveTemp(Func)
```

<a id="sym-1444591"></a>

## UInteractiveToolsContext::SetShutdownToolManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 120 · function

```
void UInteractiveToolsContext::SetShutdownToolManagerFunc(TUniqueFunction<void (UInteractiveToolManager *)> Func)
```

AST · строки 120–123

```
122 Записывает в ShutdownToolManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444592"></a>

## UInteractiveToolsContext::SetShutdownToolTargetManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 124 · function

```
void UInteractiveToolsContext::SetShutdownToolTargetManagerFunc(TUniqueFunction<void (UToolTargetManager *)> Func)
```

AST · строки 124–127

```
126 Записывает в ShutdownToolTargetManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444593"></a>

## UInteractiveToolsContext::SetShutdownGizmoManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 128 · function

```
void UInteractiveToolsContext::SetShutdownGizmoManagerFunc(TUniqueFunction<void (UInteractiveGizmoManager *)> Func)
```

AST · строки 128–131

```
130 Записывает в ShutdownGizmoManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444594"></a>

## UInteractiveToolsContext::SetShutdownContextStoreFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 132 · function

```
void UInteractiveToolsContext::SetShutdownContextStoreFunc(TUniqueFunction<void (UContextObjectStore *)> Func)
```

AST · строки 132–135

```
134 Записывает в ShutdownContextStoreFunc значение MoveTemp(Func)
```

<a id="sym-1444595"></a>

## UInteractiveToolsContext::SetShutdownToolGroupManagerFunc

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 137 · function

```
void UInteractiveToolsContext::SetShutdownToolGroupManagerFunc(TUniqueFunction<void (UToolGroupManager *)> Func)
```

AST · строки 137–140

```
139 Записывает в ShutdownToolGroupManagerFunc значение MoveTemp(Func)
```

<a id="sym-1444596"></a>

## UInteractiveToolsContext::Initialize

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 143 · function

```
void UInteractiveToolsContext::Initialize(IToolsContextQueriesAPI * QueriesAPI,IToolsContextTransactionsAPI * TransactionsAPI)
```

AST · строки 143–159

```
145 Объявляет — FContextInitInfo InitInfo;
146 Записывает в InitInfo.ToolsContext значение this
147 Записывает в InitInfo.QueriesAPI значение QueriesAPI
148 Записывает в InitInfo.TransactionsAPI значение TransactionsAPI
150 Записывает в InputRouter значение CreateInputRouterFunc(InitInfo)
151 Записывает в InitInfo.InputRouter значение InputRouter
154 Записывает в ContextObjectStore значение CreateContextStoreFunc(InitInfo)
155 Записывает в ToolManager значение CreateToolManagerFunc(InitInfo)
156 Записывает в TargetManager значение CreateToolTargetManagerFunc(InitInfo)
157 Записывает в GizmoManager значение CreateGizmoManagerFunc(InitInfo)
158 Записывает в ToolGroupManager значение CreateToolGroupManagerFunc(InitInfo)
```

<a id="sym-1444597"></a>

## UInteractiveToolsContext::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 162 · function

```
void UInteractiveToolsContext::Shutdown()
```

AST · строки 162–181

```
164 Вызывает ShutdownToolGroupManagerFunc(ToolGroupManager)
165 Записывает в ToolGroupManager значение nullptr
167 Вызывает ShutdownInputRouterFunc(InputRouter)
168 Записывает в InputRouter значение nullptr
170 Вызывает ShutdownGizmoManagerFunc(GizmoManager)
171 Записывает в GizmoManager значение nullptr
173 Вызывает ShutdownToolManagerFunc(ToolManager)
174 Записывает в ToolManager значение nullptr
176 Вызывает ShutdownToolTargetManagerFunc(TargetManager)
177 Записывает в TargetManager значение nullptr
179 Вызывает ShutdownContextStoreFunc(ContextObjectStore)
180 Записывает в ContextObjectStore значение nullptr
```

<a id="sym-1444598"></a>

## UInteractiveToolsContext::DeactivateActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 184 · function

```
void UInteractiveToolsContext::DeactivateActiveTool(EToolSide WhichSide,EToolShutdownType ShutdownType)
```

Передаёт управление ToolManager->DeactivateTool с аргументами WhichSide, ShutdownType. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает ToolManager->DeactivateTool(WhichSide, ShutdownType)
```

<a id="sym-1444599"></a>

## UInteractiveToolsContext::DeactivateAllActiveTools

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 189 · function

```
void UInteractiveToolsContext::DeactivateAllActiveTools(EToolShutdownType ShutdownType)
```

AST · строки 189–227

```
191 Если (!ToolManager)
193   Завершает вызов без значения
195 Объявляет — auto DeactivateTool = [this, ShutdownType](EToolSide WhichSide) { if (ToolManager->HasActiveTool(WhichSide)) { EToolShutdownType ShutdownTypeToUse = ShutdownType; // We do not allow passing an "accept" shutdown type if the tool says that it cannot accept. // For complete-style tools, which can never accept, it should theoretically not matter what // we pass because we would like them to respond the same way to all three shutdown types. // However, we currently have one complete-style tool that responds differently to cancel, and we // can't change that in a hotfix. So, we pass "complete" to complete-style tools. if (ShutdownType != EToolShutdownType::Cancel) { if (!ToolManager->GetActiveTool(WhichSide)->HasAccept()) { ShutdownTypeToUse = EToolShutdownType::Completed; } else if (ToolManager->CanAcceptActiveTool(WhichSide)) { ShutdownTypeToUse = EToolShutdownType::Accept; } else { ShutdownTypeToUse = EToolShutdownType::Cancel; } } ToolManager->DeactivateTool(WhichSide, ShutdownTypeToUse); } };
225 Вызывает DeactivateTool(EToolSide::Left)
226 Вызывает DeactivateTool(EToolSide::Right)
```

<a id="sym-1444600"></a>

## UInteractiveToolsContext::DeactivateAllActiveTools::__anonc6afe7930d02

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 195 · function

```
UInteractiveToolsContext::DeactivateAllActiveTools::__anonc6afe7930d02(EToolSide WhichSide)
```

Лямбда AST · строки 195–223

```
195 Захват лямбды — [this, ShutdownType]
196 Если (ToolManager->HasActiveTool(WhichSide))
198   Объявляет — EToolShutdownType ShutdownTypeToUse = ShutdownType;
205   Если (ShutdownType != EToolShutdownType::Cancel)
207     Если (!ToolManager->GetActiveTool(WhichSide)->HasAccept())
209       Записывает в ShutdownTypeToUse значение EToolShutdownType::Completed
211     Иначе
211       Если (ToolManager->CanAcceptActiveTool(WhichSide))
213         Записывает в ShutdownTypeToUse значение EToolShutdownType::Accept
215       Иначе
217         Записывает в ShutdownTypeToUse значение EToolShutdownType::Cancel
221   Вызывает ToolManager->DeactivateTool(WhichSide, ShutdownTypeToUse)
```

<a id="sym-1444601"></a>

## UInteractiveToolsContext::CanStartTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 230 · function

```
bool UInteractiveToolsContext::CanStartTool(EToolSide WhichSide,const FString & ToolTypeIdentifier) const
```

Возвращает результат ToolManager->CanActivateTool с аргументами WhichSide, ToolTypeIdentifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает ToolManager->CanActivateTool(WhichSide, ToolTypeIdentifier)
```

<a id="sym-1444602"></a>

## UInteractiveToolsContext::HasActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 235 · function

```
bool UInteractiveToolsContext::HasActiveTool(EToolSide WhichSide) const
```

Возвращает результат ToolManager->HasActiveTool с аргументами WhichSide. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает ToolManager->HasActiveTool(WhichSide)
```

<a id="sym-1444603"></a>

## UInteractiveToolsContext::GetActiveToolName

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 240 · function

```
FString UInteractiveToolsContext::GetActiveToolName(EToolSide WhichSide) const
```

Возвращает результат ToolManager->GetActiveToolName с аргументами WhichSide. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает ToolManager->GetActiveToolName(WhichSide)
```

<a id="sym-1444604"></a>

## UInteractiveToolsContext::ActiveToolHasAccept

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 245 · function

```
bool UInteractiveToolsContext::ActiveToolHasAccept(EToolSide WhichSide) const
```

AST · строки 245–249

```
247 Возвращает ToolManager->HasActiveTool(WhichSide) && ToolManager->GetActiveTool(WhichSide)->HasAccept()
```

<a id="sym-1444605"></a>

## UInteractiveToolsContext::CanAcceptActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 251 · function

```
bool UInteractiveToolsContext::CanAcceptActiveTool(EToolSide WhichSide) const
```

Возвращает результат ToolManager->CanAcceptActiveTool с аргументами WhichSide. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает ToolManager->CanAcceptActiveTool(WhichSide)
```

<a id="sym-1444606"></a>

## UInteractiveToolsContext::CanCancelActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 256 · function

```
bool UInteractiveToolsContext::CanCancelActiveTool(EToolSide WhichSide) const
```

Возвращает результат ToolManager->CanCancelActiveTool с аргументами WhichSide. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает ToolManager->CanCancelActiveTool(WhichSide)
```

<a id="sym-1444607"></a>

## UInteractiveToolsContext::CanCompleteActiveTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 261 · function

```
bool UInteractiveToolsContext::CanCompleteActiveTool(EToolSide WhichSide) const
```

AST · строки 261–264

```
263 Возвращает ToolManager->HasActiveTool(WhichSide) && CanCancelActiveTool(WhichSide) == false
```

<a id="sym-1444608"></a>

## UInteractiveToolsContext::StartTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 266 · function

```
bool UInteractiveToolsContext::StartTool(EToolSide WhichSide,const FString & ToolTypeIdentifier)
```

AST · строки 266–278

```
268 Если (ToolManager->SelectActiveToolType(WhichSide, ToolTypeIdentifier) == false)
270   Вызывает UE_LOGF(LogTemp, Warning, "ToolManager: Unknown Tool Type %ls", *ToolTypeIdentifier)
271   Возвращает false
273 Иначе
275   Вызывает ToolManager->ActivateTool(WhichSide)
276   Возвращает true
```

<a id="sym-1444609"></a>

## UInteractiveToolsContext::EndTool

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 280 · function

```
void UInteractiveToolsContext::EndTool(EToolSide WhichSide,EToolShutdownType ShutdownType)
```

Передаёт управление DeactivateActiveTool с аргументами WhichSide, ShutdownType. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает DeactivateActiveTool(WhichSide, ShutdownType)
```

<a id="sym-1444610"></a>

## UInteractiveToolsContext::IsToolActive

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 287 · function

```
bool UInteractiveToolsContext::IsToolActive(EToolSide WhichSide,const FString ToolIdentifier) const
```

AST · строки 287–290

```
289 Возвращает GetActiveToolName(WhichSide) == ToolIdentifier
```

<a id="sym-1444611"></a>

## UInteractiveToolsContext::PostToolNotificationMessage

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 292 · function

```
void UInteractiveToolsContext::PostToolNotificationMessage(const FText & Message)
```

Передаёт управление OnToolNotificationMessage.Broadcast с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает OnToolNotificationMessage.Broadcast(Message)
```

<a id="sym-1444612"></a>

## UInteractiveToolsContext::PostToolWarningMessage

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsContext.cpp, строка 297 · function

```
void UInteractiveToolsContext::PostToolWarningMessage(const FText & Message)
```

Передаёт управление OnToolWarningMessage.Broadcast с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает OnToolWarningMessage.Broadcast(Message)
```

<a id="sym-1444613"></a>

## FInteractiveToolsFrameworkModule::StartupModule

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsFramework.cpp, строка 7 · function

```
void FInteractiveToolsFrameworkModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-1444614"></a>

## FInteractiveToolsFrameworkModule::ShutdownModule

Source/Runtime/InteractiveToolsFramework/Private/InteractiveToolsFramework.cpp, строка 12 · function

```
void FInteractiveToolsFrameworkModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-1444615"></a>

## UMultiSelectionTool::SupportsWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Private/MultiSelectionTool.cpp, строка 9 · function

```
bool UMultiSelectionTool::SupportsWorldSpaceFocusBox()
```

AST · строки 9–20

```
11 Объявляет — int32 PrimitiveCount = 0;
12 Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
14   Если (Cast<ISceneComponentBackedTarget>(Target) != nullptr)
16     Операция — PrimitiveCount++
19 Возвращает PrimitiveCount > 0
```

<a id="sym-1444616"></a>

## UMultiSelectionTool::GetWorldSpaceFocusBox

Source/Runtime/InteractiveToolsFramework/Private/MultiSelectionTool.cpp, строка 23 · function

```
FBox UMultiSelectionTool::GetWorldSpaceFocusBox()
```

AST · строки 23–40

```
25 Объявляет — FBox AccumBox(EForceInit::ForceInit);
26 Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
28   Объявляет — ISceneComponentBackedTarget* PrimTarget = Cast<ISceneComponentBackedTarget>(Target);
29   Если (PrimTarget)
31     Объявляет — USceneComponent* Component = PrimTarget->GetOwnerSceneComponent();
32     Если (Component)
34       Объявляет — FBox ComponentBounds = Component->Bounds.GetBox();
35       Обновляет AccumBox операцией += с ComponentBounds
39 Возвращает AccumBox
```

<a id="sym-1444617"></a>

## UMultiSelectionTool::SupportsWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Private/MultiSelectionTool.cpp, строка 43 · function

```
bool UMultiSelectionTool::SupportsWorldSpaceFocusPoint()
```

AST · строки 43–54

```
45 Объявляет — int32 PrimitiveCount = 0;
46 Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
48   Если (Cast<IPrimitiveComponentBackedTarget>(Target) != nullptr)
50     Операция — PrimitiveCount++
53 Возвращает PrimitiveCount > 0
```

<a id="sym-1444618"></a>

## UMultiSelectionTool::GetWorldSpaceFocusPoint

Source/Runtime/InteractiveToolsFramework/Private/MultiSelectionTool.cpp, строка 56 · function

```
bool UMultiSelectionTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

AST · строки 56–80

```
58 Объявляет — double NearestRayParam = (double)HALF_WORLD_MAX;
59 Записывает в PointOut значение FVector::ZeroVector
61 Перебор — for (const TObjectPtr<UToolTarget>& Target : Targets)
63   Объявляет — IPrimitiveComponentBackedTarget* PrimTarget = Cast<IPrimitiveComponentBackedTarget>(Target);
64   Если (PrimTarget)
66     Объявляет — FHitResult HitResult;
67     Если (PrimTarget->HitTestComponent(WorldRay, HitResult))
69       Объявляет — double HitRayParam = (double)WorldRay.GetParameter(HitResult.ImpactPoint);
70       Если (HitRayParam < NearestRayParam)
72         Записывает в NearestRayParam значение HitRayParam
73         Записывает в PointOut значение HitResult.ImpactPoint
79 Возвращает (NearestRayParam < (double)HALF_WORLD_MAX)
```

<a id="sym-1444619"></a>

## UELocal::IsHiddenActor

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 17 · function

```
bool UELocal::IsHiddenActor(const AActor * Actor)
```

AST · строки 17–24

```
19 Ветка препроцессора — #if WITH_EDITOR
20   Возвращает ( Actor->IsHiddenEd() )
21   Ветка препроцессора — #else
22     Возвращает ( Actor->IsHidden() )
```

<a id="sym-1444620"></a>

## UELocal::IsHiddenComponent

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 26 · function

```
bool UELocal::IsHiddenComponent(const UPrimitiveComponent * Component)
```

AST · строки 26–33

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Возвращает (Component->IsVisibleInEditor() == false)
30   Ветка препроцессора — #else
31     Возвращает (Component->IsVisible() == false)
```

<a id="sym-1444621"></a>

## UELocal::IsVisibleObject

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 36 · function

```
bool UELocal::IsVisibleObject(const UPrimitiveComponent * Component)
```

AST · строки 36–58

```
38 Если (Component == nullptr)
40   Возвращает false
42 Объявляет — AActor* Actor = Component->GetOwner();
43 Если (Actor == nullptr)
45   Возвращает false
48 Если (IsHiddenActor(Actor))
50   Возвращает false
53 Если ( IsHiddenComponent(Component) )
55   Возвращает false
57 Возвращает true
```

<a id="sym-1444622"></a>

## FSceneQueryVisibilityFilter::IsVisible

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 64 · function

```
bool FSceneQueryVisibilityFilter::IsVisible(const UPrimitiveComponent * Component) const
```

AST · строки 64–77

```
66 Если (Component == nullptr)
68   Возвращает false
71 Объявляет — bool bIsVisible = UELocal::IsVisibleObject(Component);
72 Если (bIsVisible || (InvisibleComponentsToInclude != nullptr && InvisibleComponentsToInclude->Contains(Component)))
74   Возвращает (ComponentsToIgnore == nullptr) || (ComponentsToIgnore->Contains(Component) == false)
76 Возвращает false
```

<a id="sym-1444623"></a>

## FSceneHitQueryResult::InitializeHitResult

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 84 · function

```
void FSceneHitQueryResult::InitializeHitResult(const FSceneHitQueryRequest & FromRequest)
```

AST · строки 84–91

```
86 Записывает в HitResult значение FHitResult(TargetActor, TargetComponent, (FVector)Position, (FVector)Normal)
88 Записывает в HitResult.Distance значение static_cast<float>( FromRequest.WorldRay.GetParameter(Position) )
89 Записывает в HitResult.FaceIndex значение HitTriIndex
```

<a id="sym-1444624"></a>

## FSceneSnapQueryTargetHandler::SnapPosition

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 93 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 93–107

```
97 Объявляет — FSceneSnapQueryResult SnapResult;
98 Записывает в SnapResult.TargetType значение GetTargetTypes()
100 Объявляет — const ESceneSnapQueryTargetResult TargetResult = SnapPosition(InRequest.Position, SnapResult.Position, InRequest.AxisList);
101 Если (TargetResult == ESceneSnapQueryTargetResult::Snapped)
103   Вызывает OutResults.Emplace(SnapResult)
106 Возвращает TargetResult
```

<a id="sym-1444625"></a>

## FSceneSnapQueryTargetHandler::SnapRotation

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 109 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapRotation(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 109–123

```
113 Объявляет — FSceneSnapQueryResult SnapResult;
114 Записывает в SnapResult.TargetType значение GetTargetTypes()
116 Объявляет — const ESceneSnapQueryTargetResult TargetResult = SnapRotation(InRequest.DeltaRotation, SnapResult.DeltaRotation, InRequest.AxisList);
117 Если (TargetResult == ESceneSnapQueryTargetResult::Snapped)
119   Вызывает OutResults.Emplace(SnapResult)
122 Возвращает TargetResult
```

<a id="sym-1444626"></a>

## FSceneSnapQueryTargetHandler::SnapScale

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 125 · function

```
ESceneSnapQueryTargetResult FSceneSnapQueryTargetHandler::SnapScale(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 125–139

```
129 Объявляет — FSceneSnapQueryResult SnapResult;
130 Записывает в SnapResult.TargetType значение GetTargetTypes()
132 Объявляет — const ESceneSnapQueryTargetResult TargetResult = SnapScale(InRequest.Scale, SnapResult.Scale, InRequest.AxisList);
133 Если (TargetResult == ESceneSnapQueryTargetResult::Snapped)
135   Вызывает OutResults.Emplace(SnapResult)
138 Возвращает TargetResult
```

<a id="sym-1444627"></a>

## FSceneSnapQueryRequest::GetResultCoordinateSpace

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 141 · function

```
EToolContextCoordinateSystem FSceneSnapQueryRequest::GetResultCoordinateSpace() const
```

Возвращает результат ResultCoordinateSpace.Get с аргументами RequestCoordinateSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает ResultCoordinateSpace.Get(RequestCoordinateSpace)
```

<a id="sym-1444628"></a>

## FSceneSnapQueryResult::GetCoordinateSpace

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 146 · function

```
EToolContextCoordinateSystem FSceneSnapQueryResult::GetCoordinateSpace(const FSceneSnapQueryRequest & InFromRequest) const
```

AST · строки 146–149

```
148 Возвращает CoordinateSpace.Get(InFromRequest.GetResultCoordinateSpace())
```

<a id="sym-1444629"></a>

## USceneSnappingManager::Find

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 151 · function

```
USceneSnappingManager * USceneSnappingManager::Find(UInteractiveToolManager * ToolManager)
```

AST · строки 151–162

```
153 Если (ensure(ToolManager))
155   Объявляет — USceneSnappingManager* Found = ToolManager->GetContextObjectStore()->FindContext<USceneSnappingManager>();
156   Если (Found != nullptr)
158     Возвращает Found
161 Возвращает nullptr
```

<a id="sym-1444630"></a>

## USceneSnappingManager::Find

Source/Runtime/InteractiveToolsFramework/Private/SceneQueries/SceneSnappingManager.cpp, строка 165 · function

```
USceneSnappingManager * USceneSnappingManager::Find(UInteractiveGizmoManager * GizmoManager)
```

AST · строки 165–176

```
167 Если (ensure(GizmoManager))
169   Объявляет — USceneSnappingManager* Found = GizmoManager->GetContextObjectStore()->FindContext<USceneSnappingManager>();
170   Если (Found != nullptr)
172     Возвращает Found
175 Возвращает nullptr
```

<a id="sym-1444631"></a>

## UMeshSelectionSet::UMeshSelectionSet

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 8 · function

```
UMeshSelectionSet::UMeshSelectionSet()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-1444632"></a>

## UMeshSelectionSet::GetElements

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 14 · function

```
TArray<int> & UMeshSelectionSet::GetElements(EMeshSelectionElementType ElementType)
```

Границы Ctags · строки 14–28

```
16 Выбор ветви — switch (ElementType)
18   Ветка default
19   Ветка EMeshSelectionElementType::Vertex
20     Возвращает Vertices
21   Ветка EMeshSelectionElementType::Edge
22     Возвращает Edges
23   Ветка EMeshSelectionElementType::Face
24     Возвращает Faces
25   Ветка EMeshSelectionElementType::Group
26     Возвращает Groups
```

<a id="sym-1444633"></a>

## UMeshSelectionSet::GetElements

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 30 · function

```
const TArray<int> & UMeshSelectionSet::GetElements(EMeshSelectionElementType ElementType) const
```

Границы Ctags · строки 30–44

```
32 Выбор ветви — switch (ElementType)
34   Ветка default
35   Ветка EMeshSelectionElementType::Vertex
36     Возвращает Vertices
37   Ветка EMeshSelectionElementType::Edge
38     Возвращает Edges
39   Ветка EMeshSelectionElementType::Face
40     Возвращает Faces
41   Ветка EMeshSelectionElementType::Group
42     Возвращает Groups
```

<a id="sym-1444634"></a>

## UMeshSelectionSet::AddIndices

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 48 · function

```
void UMeshSelectionSet::AddIndices(EMeshSelectionElementType ElementType,const TArray<int32> & Indices)
```

AST · строки 48–58

```
50 Объявляет — TArray<int32>& CurElements = GetElements(ElementType);
52 Объявляет — int N = Indices.Num();
53 Цикл — for (int k = 0; k < N; ++k)
55   Вызывает CurElements.Add(Indices[k])
57 Вызывает NotifySelectionSetModified()
```

<a id="sym-1444635"></a>

## UMeshSelectionSet::AddIndices

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 60 · function

```
void UMeshSelectionSet::AddIndices(EMeshSelectionElementType ElementType,const TSet<int32> & Indices)
```

AST · строки 60–69

```
62 Объявляет — TArray<int>& CurElements = GetElements(ElementType);
64 Перебор — for ( int32 Index : Indices )
66   Вызывает CurElements.Add(Index)
68 Вызывает NotifySelectionSetModified()
```

<a id="sym-1444636"></a>

## UMeshSelectionSet::RemoveIndices

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 72 · function

```
void UMeshSelectionSet::RemoveIndices(EMeshSelectionElementType ElementType,const TArray<int32> & Indices)
```

AST · строки 72–76

```
74 Объявляет — TSet<int32> IndicesSet(Indices);
75 Вызывает RemoveIndices(ElementType, IndicesSet)
```

<a id="sym-1444637"></a>

## UMeshSelectionSet::RemoveIndices

Source/Runtime/InteractiveToolsFramework/Private/SelectionSet.cpp, строка 79 · function

```
void UMeshSelectionSet::RemoveIndices(EMeshSelectionElementType ElementType,const TSet<int32> & Indices)
```

AST · строки 79–95

```
81 Объявляет — TArray<int32>& CurElements = GetElements(ElementType);
83 Объявляет — TArray<int32> NewElements;
84 Вызывает NewElements.Reserve(FMath::Max(0, CurElements.Num() - Indices.Num()))
85 Перебор — for (int32 Index : CurElements)
87   Если (Indices.Contains(Index) == false)
89     Вызывает NewElements.Add(Index)
92 Записывает в CurElements значение MoveTemp(NewElements)
94 Вызывает NotifySelectionSetModified()
```

<a id="sym-1444638"></a>

## ToolBuilderUtil::CountComponents

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 12 · function

```
int ToolBuilderUtil::CountComponents(const FToolBuilderState & InputState,const TFunction<bool (UActorComponent *)> & Predicate)
```

AST · строки 12–31

```
14 Объявляет — int nTypedComponents{};
16 Если (InputState.SelectedComponents.Num() > 0)
18   Записывает в nTypedComponents значение static_cast<int>( Algo::CountIf(InputState.SelectedComponents, Predicate) )
20 Иначе
22   Записывает в nTypedComponents значение Algo::TransformAccumulate(InputState.SelectedActors, [&Predicate](AActor* Actor) { return static_cast<int>( Algo::CountIf(Actor->GetComponents(), Predicate)); }, 0)
30 Возвращает nTypedComponents
```

<a id="sym-1444639"></a>

## ToolBuilderUtil::CountComponents::__anon83004c220102

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 25 · function

```
ToolBuilderUtil::CountComponents::__anon83004c220102(AActor* Actor)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&Predicate]
26 Возвращает static_cast<int>( Algo::CountIf(Actor->GetComponents(), Predicate))
```

<a id="sym-1444640"></a>

## ToolBuilderUtil::FindFirstComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 36 · function

```
UActorComponent * ToolBuilderUtil::FindFirstComponent(const FToolBuilderState & InputState,const TFunction<bool (UActorComponent *)> & Predicate)
```

AST · строки 36–58

```
38 Если (InputState.SelectedComponents.Num() > 0)
40   Объявляет — UActorComponent* const* ComponentPtr = InputState.SelectedComponents.FindByPredicate(Predicate);
41   Если (ComponentPtr)
43     Возвращает *ComponentPtr
46 Иначе
48   Перебор — for ( AActor* Actor : InputState.SelectedActors )
50     Объявляет — UActorComponent* const* ComponentPtr = Algo::FindByPredicate(Actor->GetComponents(), Predicate);
51     Если (ComponentPtr)
53       Возвращает *ComponentPtr
57 Возвращает nullptr
```

<a id="sym-1444641"></a>

## ToolBuilderUtil::FindAllComponents

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 63 · function

```
TArray<UActorComponent * > ToolBuilderUtil::FindAllComponents(const FToolBuilderState & InputState,const TFunction<bool (UActorComponent *)> & Predicate)
```

AST · строки 63–85

```
65 Если (InputState.SelectedComponents.Num() > 0)
67   Возвращает InputState.SelectedComponents.FilterByPredicate(Predicate)
69 Иначе
71   Возвращает Algo::TransformAccumulate(InputState.SelectedActors, [&Predicate](AActor* Actor) { TInlineComponentArray<UActorComponent*> ActorComponents; Actor->GetComponents(ActorComponents); return ActorComponents.FilterByPredicate(Predicate); }, TArray<UActorComponent*>{}, [](TArray<UActorComponent*> FoundComponents, TArray<UActorComponent*> ActorComponents) { FoundComponents.Insert(MoveTemp(ActorComponents), FoundComponents.Num()); return FoundComponents; })
```

<a id="sym-1444642"></a>

## ToolBuilderUtil::FindAllComponents::__anon83004c220202

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 73 · function

```
ToolBuilderUtil::FindAllComponents::__anon83004c220202(AActor* Actor)
```

Лямбда AST · строки 73–77

```
72 Захват лямбды — [&Predicate]
74 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
75 Вызывает Actor->GetComponents(ActorComponents)
76 Возвращает ActorComponents.FilterByPredicate(Predicate)
```

<a id="sym-1444643"></a>

## ToolBuilderUtil::FindAllComponents::__anon83004c220302

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 78 · function

```
ToolBuilderUtil::FindAllComponents::__anon83004c220302(AActor* Actor)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1444643)

<a id="sym-1444644"></a>

## ToolBuilderUtil::FindAllComponents::__anon83004c220402

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 80 · function

```
ToolBuilderUtil::FindAllComponents::__anon83004c220402(TArray<UActorComponent*> FoundComponents, TArray<UActorComponent*> ActorComponents)
```

Лямбда AST · строки 80–83

```
79 Захват лямбды — []
81 Вызывает FoundComponents.Insert(MoveTemp(ActorComponents), FoundComponents.Num())
82 Возвращает FoundComponents
```

<a id="sym-1444645"></a>

## ToolBuilderUtil::EnumerateComponents

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 88 · function

```
void ToolBuilderUtil::EnumerateComponents(const FToolBuilderState & InputState,TFunctionRef<void (UActorComponent *)> ComponentFunc)
```

AST · строки 88–107

```
90 Если (InputState.SelectedComponents.Num() > 0)
92   Перебор — for (UActorComponent* Component : InputState.SelectedComponents)
94     Вызывает ComponentFunc(Component)
97 Иначе
99   Перебор — for (AActor* Actor : InputState.SelectedActors)
101     Вызывает Actor->ForEachComponent(true, [&ComponentFunc](UActorComponent* Component) { ComponentFunc(Component); })
```

<a id="sym-1444646"></a>

## ToolBuilderUtil::EnumerateComponents::__anon83004c220502

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 102 · function

```
ToolBuilderUtil::EnumerateComponents::__anon83004c220502(UActorComponent* Component)
```

Лямбда AST · строки 102–104

```
102 Захват лямбды — [&ComponentFunc]
103 Вызывает ComponentFunc(Component)
```

<a id="sym-1444647"></a>

## ToolBuilderUtil::CountActors

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 112 · function

```
int32 ToolBuilderUtil::CountActors(const FToolBuilderState & InputState,const TFunction<bool (AActor *)> & Predicate)
```

AST · строки 112–115

```
114 Возвращает static_cast<int32>( Algo::CountIf(InputState.SelectedActors, Predicate) )
```

<a id="sym-1444648"></a>

## ToolBuilderUtil::FindFirstActor

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 118 · function

```
AActor * ToolBuilderUtil::FindFirstActor(const FToolBuilderState & InputState,const TFunction<bool (AActor *)> & Predicate)
```

AST · строки 118–127

```
120 Объявляет — AActor* const* Actor = InputState.SelectedActors.FindByPredicate(Predicate);
121 Если (Actor)
123   Возвращает *Actor
125 Возвращает nullptr
```

<a id="sym-1444649"></a>

## ToolBuilderUtil::FindAllActors

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 129 · function

```
TArray<AActor * > ToolBuilderUtil::FindAllActors(const FToolBuilderState & InputState,const TFunction<bool (AActor *)> & Predicate)
```

Возвращает результат InputState.SelectedActors.FilterByPredicate с аргументами Predicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает InputState.SelectedActors.FilterByPredicate(Predicate)
```

<a id="sym-1444650"></a>

## ToolBuilderUtil::ComponentTypeCouldHaveUVs

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 135 · function

```
bool ToolBuilderUtil::ComponentTypeCouldHaveUVs(const UActorComponent & Component)
```

AST · строки 135–138

```
137 Возвращает Cast<UMeshComponent>(&Component) != nullptr
```

<a id="sym-1444651"></a>

## ToolBuilderUtil::IsVolume

Source/Runtime/InteractiveToolsFramework/Private/ToolBuilderUtil.cpp, строка 141 · function

```
bool ToolBuilderUtil::IsVolume(const UActorComponent & Component)
```

AST · строки 141–144

```
143 Возвращает Cast<UBrushComponent>(&Component) != nullptr
```

<a id="sym-1444652"></a>

## FToolDataVisualizer::FToolDataVisualizer

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 20 · function

```
FToolDataVisualizer::FToolDataVisualizer()
```

AST · строки 20–25

```
22 Записывает в LineColor значение FLinearColor(0.95f, 0.05f, 0.05f)
23 Записывает в PointColor значение FLinearColor(0.95f, 0.05f, 0.05f)
24 Вызывает PopAllTransforms()
```

<a id="sym-1444653"></a>

## FToolDataVisualizer::FToolDataVisualizer

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 27 · prototype

```
FToolDataVisualizer::FToolDataVisualizer(const FToolDataVisualizer &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444654"></a>

## FToolDataVisualizer::~FToolDataVisualizer

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 28 · prototype

```
FToolDataVisualizer::~FToolDataVisualizer()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444655"></a>

## FToolDataVisualizer::BeginFrame

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 30 · function

```
void FToolDataVisualizer::BeginFrame(IToolsContextRenderAPI * RenderAPI,const FViewCameraState & CameraStateIn)
```

AST · строки 30–37

```
32 Вызывает checkf(CurrentPDI == nullptr, TEXT("FToolDataVisualizer::BeginFrame: matching EndFrame was not called last frame!"))
33 Записывает в CurrentPDI значение RenderAPI->GetPrimitiveDrawInterface()
34 Записывает в CameraState значение CameraStateIn
35 Записывает в PDISizeScale значение CameraState.GetPDIScalingFactor()
36 Записывает в bHaveCameraState значение true
```

<a id="sym-1444656"></a>

## FToolDataVisualizer::BeginFrame

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 39 · function

```
void FToolDataVisualizer::BeginFrame(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 39–46

```
41 Вызывает checkf(CurrentPDI == nullptr, TEXT("FToolDataVisualizer::BeginFrame: matching EndFrame was not called last frame!"))
42 Записывает в CurrentPDI значение RenderAPI->GetPrimitiveDrawInterface()
43 Записывает в CameraState значение RenderAPI->GetCameraState()
44 Записывает в PDISizeScale значение CameraState.GetPDIScalingFactor()
45 Записывает в bHaveCameraState значение true
```

<a id="sym-1444657"></a>

## FToolDataVisualizer::EndFrame

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 48 · function

```
void FToolDataVisualizer::EndFrame()
```

Выполняет присваивание CurrentPDI из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–52

```
51 Записывает в CurrentPDI значение nullptr
```

<a id="sym-1444658"></a>

## FToolDataVisualizer::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 55 · function

```
void FToolDataVisualizer::SetTransform(const FTransform & Transform)
```

AST · строки 55–60

```
57 Вызывает TransformStack.Reset()
58 Вызывает TransformStack.Add(Transform)
59 Записывает в TotalTransform значение Transform
```

<a id="sym-1444659"></a>

## FToolDataVisualizer::PushTransform

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 63 · function

```
void FToolDataVisualizer::PushTransform(const FTransform & Transform)
```

AST · строки 63–67

```
65 Вызывает TransformStack.Add(Transform)
66 Обновляет TotalTransform операцией *= с Transform
```

<a id="sym-1444660"></a>

## FToolDataVisualizer::PopTransform

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 69 · function

```
void FToolDataVisualizer::PopTransform()
```

AST · строки 69–77

```
71 Вызывает TransformStack.Pop(EAllowShrinking::No)
72 Записывает в TotalTransform значение FTransform::Identity
73 Перебор — for (const FTransform& Transform : TransformStack)
75   Обновляет TotalTransform операцией *= с Transform
```

<a id="sym-1444661"></a>

## FToolDataVisualizer::PopAllTransforms

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 79 · function

```
void FToolDataVisualizer::PopAllTransforms()
```

AST · строки 79–83

```
81 Вызывает TransformStack.Reset()
82 Записывает в TotalTransform значение FTransform::Identity
```

<a id="sym-1444662"></a>

## FToolDataVisualizer::InternalDrawTransformedLine

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 88 · function

```
void FToolDataVisualizer::InternalDrawTransformedLine(const FVector & A,const FVector & B,const FLinearColor & ColorIn,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 88–93

```
90 Вызывает CurrentPDI->DrawLine(A, B, ColorIn, uint8( (bDepthTestedIn) ? SDPG_World : SDPG_Foreground), LineThicknessIn * PDISizeScale, DepthBias, true)
```

<a id="sym-1444663"></a>

## FToolDataVisualizer::InternalDrawDirectionalArrow

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 95 · function

```
void FToolDataVisualizer::InternalDrawDirectionalArrow(const FVector & A,const FVector & B,const FVector & InNormal,const FLinearColor & Color,const float InHeadSize,float InLineThickness,bool bInDepthTested)
```

AST · строки 95–146

```
97 Объявляет — FVector Direction = B - A;
98 Вызывает Direction.Normalize()
100 Объявляет — FVector Up = FVector::UpVector;
101 Объявляет — FVector Right = Direction ^ Up;
103 Если (!Right.IsNormalized())
105   Вызывает Direction.FindBestAxisVectors(Up, Right)
108 Объявляет — FMatrix Transform = FMatrix::Identity;
109 Вызывает Transform.SetAxes(&Direction, &Right, &Up, &B)
111 Вызывает CurrentPDI->DrawLine( A, B, Color, uint8( (bInDepthTested) ? SDPG_World : SDPG_Foreground), InLineThickness * PDISizeScale, DepthBias, true)
120 Объявляет — const float ArrowSqrt = FMath::Sqrt(InHeadSize);
122 Объявляет — const FVector ArrowPos0 = FVector(-ArrowSqrt, +ArrowSqrt, +ArrowSqrt);
123 Объявляет — const FVector ArrowPos1 = FVector(-ArrowSqrt, +ArrowSqrt, -ArrowSqrt);
124 Объявляет — const FVector ArrowPos2 = FVector(-ArrowSqrt, -ArrowSqrt, +ArrowSqrt);
125 Объявляет — const FVector ArrowPos3 = FVector(-ArrowSqrt, -ArrowSqrt, -ArrowSqrt);
127 Объявляет — auto DrawHeadLine = [&](const FVector& InB) { const FVector HeadA = Transform.TransformPosition(FVector::ZeroVector); const FVector HeadB = Transform.TransformPosition(InB); CurrentPDI->DrawLine( HeadA, HeadB, Color, uint8( (bInDepthTested) ? SDPG_World : SDPG_Foreground), InLineThickness * PDISizeScale, DepthBias, true); };
142 Вызывает DrawHeadLine(ArrowPos0)
143 Вызывает DrawHeadLine(ArrowPos1)
144 Вызывает DrawHeadLine(ArrowPos2)
145 Вызывает DrawHeadLine(ArrowPos3)
```

<a id="sym-1444664"></a>

## FToolDataVisualizer::InternalDrawDirectionalArrow::__anonb97d18a50102

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 128 · function

```
FToolDataVisualizer::InternalDrawDirectionalArrow::__anonb97d18a50102(const FVector& InB)
```

Лямбда AST · строки 128–140

```
127 Захват лямбды — [&]
129 Объявляет — const FVector HeadA = Transform.TransformPosition(FVector::ZeroVector);
130 Объявляет — const FVector HeadB = Transform.TransformPosition(InB);
132 Вызывает CurrentPDI->DrawLine( HeadA, HeadB, Color, uint8( (bInDepthTested) ? SDPG_World : SDPG_Foreground), InLineThickness * PDISizeScale, DepthBias, true)
```

<a id="sym-1444665"></a>

## FToolDataVisualizer::InternalDrawTransformedPoint

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 149 · function

```
void FToolDataVisualizer::InternalDrawTransformedPoint(const FVector & Position,const FLinearColor & ColorIn,float PointSizeIn,bool bDepthTestedIn)
```

AST · строки 149–153

```
151 Вызывает CurrentPDI->DrawPoint(Position, ColorIn, PointSizeIn * PDISizeScale, uint8( (bDepthTestedIn) ? SDPG_World : SDPG_Foreground) )
```

<a id="sym-1444666"></a>

## FToolDataVisualizer::InternalDrawCircle

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 156 · function

```
void FToolDataVisualizer::InternalDrawCircle(const FVector & Position,const FVector & Normal,float Radius,int Steps,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 156–167

```
158 Объявляет — FVector Tan1, Tan2;
159 Вызывает GizmoMath::MakeNormalPlaneBasis((FVector)TransformN(Normal), Tan1, Tan2)
160 Вызывает Tan1.Normalize()
160 Вызывает Tan2.Normalize()
163 Вызывает ::DrawCircle(CurrentPDI, TransformP(Position), (FVector)Tan1, (FVector)Tan2, Color, Radius, Steps, uint8( (bDepthTestedIn) ? SDPG_World : SDPG_Foreground), LineThicknessIn * PDISizeScale, DepthBias, true)
```

<a id="sym-1444667"></a>

## FToolDataVisualizer::InternalDrawArc

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 169 · function

```
void FToolDataVisualizer::InternalDrawArc(const FVector & InPosition,const FVector & InNormal,const float InRadius,const int InSteps,const float InMinAngle,const float InMaxAngle,const FLinearColor & Color,float LineThicknessIn,const bool bDepthTestedIn)
```

AST · строки 169–180

```
171 Объявляет — FVector Tan1, Tan2;
172 Вызывает GizmoMath::MakeNormalPlaneBasis(TransformN(InNormal), Tan1, Tan2)
173 Вызывает Tan1.Normalize()
173 Вызывает Tan2.Normalize()
176 Вызывает ::DrawArc(CurrentPDI, TransformP(InPosition), Tan1, Tan2, InMinAngle, InMaxAngle, InRadius, InSteps, Color, static_cast<uint8>(bDepthTestedIn ? SDPG_World : SDPG_Foreground))
```

<a id="sym-1444668"></a>

## FToolDataVisualizer::InternalDrawWireBox

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 182 · function

```
void FToolDataVisualizer::InternalDrawWireBox(const FBox & Box,const FLinearColor & ColorIn,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 182–204

```
185 Объявляет — FVector Corners[8] = { TransformP(Box.Min), TransformP(FVector(Box.Max.X, Box.Min.Y, Box.Min.Z)), TransformP(FVector(Box.Max.X, Box.Max.Y, Box.Min.Z)), TransformP(FVector(Box.Min.X, Box.Max.Y, Box.Min.Z)), TransformP(FVector(Box.Min.X, Box.Min.Y, Box.Max.Z)), TransformP(FVector(Box.Max.X, Box.Min.Y, Box.Max.Z)), TransformP(Box.Max), TransformP(FVector(Box.Min.X, Box.Max.Y, Box.Max.Z)) };
196 Цикл — for (int FaceIdx = 0; FaceIdx < 6; FaceIdx++)
198   Цикл — for (int Last = 3, Cur = 0; Cur < 4; Last = Cur++)
200     Вызывает InternalDrawTransformedLine(Corners[BoxFaces[FaceIdx][Last]], Corners[BoxFaces[FaceIdx][Cur]], ColorIn, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1444669"></a>

## FToolDataVisualizer::InternalDrawSquare

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 206 · function

```
void FToolDataVisualizer::InternalDrawSquare(const FVector & Center,const FVector & SideA,const FVector & SideB,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 206–220

```
208 Объявляет — FVector CC = TransformP(Center);
209 Объявляет — FVector SA = TransformV(SideA);
210 Объявляет — FVector SB = TransformV(SideB);
211 Объявляет — FVector HalfDiag = (SA + SB) * .5f;
212 Объявляет — FVector C00 = CC - HalfDiag;
213 Объявляет — FVector C11 = CC + HalfDiag;
214 Объявляет — FVector C01 = C00 + SB;
215 Объявляет — FVector C10 = C00 + SA;
216 Вызывает InternalDrawTransformedLine(C00, C01, Color, LineThicknessIn, bDepthTestedIn)
217 Вызывает InternalDrawTransformedLine(C01, C11, Color, LineThicknessIn, bDepthTestedIn)
218 Вызывает InternalDrawTransformedLine(C10, C11, Color, LineThicknessIn, bDepthTestedIn)
219 Вызывает InternalDrawTransformedLine(C00, C10, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1444670"></a>

## FToolDataVisualizer::InternalDrawGrid

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 223 · function

```
void FToolDataVisualizer::InternalDrawGrid(const FVector & Center,const FVector & Normal,const FVector & Size,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 223–229

```
225 Объявляет — FVector Tan1, Tan2;
226 Вызывает GizmoMath::MakeNormalPlaneBasis(Normal, Tan1, Tan2)
228 Вызывает InternalDrawGrid(Center, Normal, Tan1, Tan2, Size, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1444671"></a>

## FToolDataVisualizer::InternalDrawGrid

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 231 · function

```
void FToolDataVisualizer::InternalDrawGrid(const FVector & Center,const FVector & Normal,const FVector & Up,const FVector & Side,const FVector & Size,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 231–266

```
233 Объявляет — const ESceneDepthPriorityGroup DepthPriority = (bDepthTestedIn) ? SDPG_World : SDPG_Foreground;
235 Объявляет — const FVector CC = TransformP(Center);
236 Объявляет — const FVector SA = TransformV(Up);
237 Объявляет — const FVector SB = TransformV(Side);
240 Объявляет — constexpr int32 NumGridLines = (FMath::DivideAndRoundUp(16, 2) * 2) + 1;
241 Объявляет — const float GridLineSpacing = Size.X / (NumGridLines - 1);
243 Объявляет — const double Width = static_cast<double>(NumGridLines - 1) * GridLineSpacing;
244 Объявляет — const double Extent = Width * 0.5;
246 Объявляет — constexpr int32 LineSteps = FMath::DivideAndRoundUp(NumGridLines, 2);
247 Цикл — for (int32 LineIndex = 0; LineIndex < LineSteps; ++LineIndex)
249   Объявляет — const double DistanceX = static_cast<double>(LineIndex) * GridLineSpacing;
250   Объявляет — FVector3d A = CC - Extent * SB - DistanceX * SA;
251   Объявляет — FVector3d B = CC + Extent * SB - DistanceX * SA;
252   Вызывает CurrentPDI->DrawLine(A, B, Color, DepthPriority, LineThicknessIn, 0, true)
254   Записывает в A значение CC - Extent * SB + DistanceX * SA
255   Записывает в B значение CC + Extent * SB + DistanceX * SA
256   Вызывает CurrentPDI->DrawLine(A, B, Color, DepthPriority, LineThicknessIn, 0, true)
258   Записывает в A значение CC - Extent * SA - DistanceX * SB
259   Записывает в B значение CC + Extent * SA - DistanceX * SB
260   Вызывает CurrentPDI->DrawLine(A, B, Color, DepthPriority, LineThicknessIn, 0, true)
262   Записывает в A значение CC - Extent * SA + DistanceX * SB
263   Записывает в B значение CC + Extent * SA + DistanceX * SB
264   Вызывает CurrentPDI->DrawLine(A, B, Color, DepthPriority, LineThicknessIn, 0, true)
```

<a id="sym-1444672"></a>

## FToolDataVisualizer::InternalDrawWireCylinder

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 268 · function

```
void FToolDataVisualizer::InternalDrawWireCylinder(const FVector & Position,const FVector & Normal,float Radius,float Height,int Steps,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 268–292

```
270 Объявляет — FVector Tan1, Tan2;
271 Вызывает GizmoMath::MakeNormalPlaneBasis(Normal, Tan1, Tan2)
273 Объявляет — const float AngleDelta = 2.0f * PI / Steps;
274 Объявляет — FVector X(Tan1), Y(Tan2);
275 Объявляет — FVector LastVertex = TransformP(Position + X * Radius);
276 Объявляет — FVector LastVertexB = TransformP(Position + X * Radius + Normal * Height);
278 Цикл — for (int32 Step = 0; Step < Steps; Step++)
280   Объявляет — float Angle = (Step + 1) * AngleDelta;
281   Объявляет — FVector A = Position + (X * FMath::Cos(Angle) + Y * FMath::Sin(Angle)) * Radius;
282   Объявляет — FVector B = A + Normal * Height;
283   Объявляет — FVector Vertex = TransformP(A);
284   Объявляет — FVector VertexB = TransformP(B);
285   Вызывает InternalDrawTransformedLine(LastVertex, Vertex, Color, LineThicknessIn, bDepthTestedIn)
286   Вызывает InternalDrawTransformedLine(Vertex, VertexB, Color, LineThicknessIn, bDepthTestedIn)
287   Вызывает InternalDrawTransformedLine(LastVertexB, VertexB, Color, LineThicknessIn, bDepthTestedIn)
288   Записывает в LastVertex значение Vertex
289   Записывает в LastVertexB значение VertexB
```

<a id="sym-1444673"></a>

## FToolDataVisualizer::InternalDrawViewFacingCircle

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 295 · function

```
void FToolDataVisualizer::InternalDrawViewFacingCircle(const FVector & Position,float Radius,int Steps,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 295–310

```
297 Вызывает checkf(bHaveCameraState, TEXT("To call this function, you must first call the version of BeginFrame that takes the CameraState"))
299 Объявляет — FVector WorldPosition = TransformP(Position);
300 Объявляет — FVector WorldNormal = (CameraState.Position - WorldPosition);
301 Вызывает WorldNormal.Normalize()
302 Объявляет — FVector Tan1, Tan2;
303 Вызывает GizmoMath::MakeNormalPlaneBasis(WorldNormal, Tan1, Tan2)
306 Вызывает ::DrawCircle(CurrentPDI, WorldPosition, (FVector)Tan1, (FVector)Tan2, Color, Radius, Steps, uint8( (bDepthTestedIn) ? SDPG_World : SDPG_Foreground), LineThicknessIn * PDISizeScale, DepthBias, true)
```

<a id="sym-1444674"></a>

## FToolDataVisualizer::InternalDrawViewFacingArc

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 313 · function

```
void FToolDataVisualizer::InternalDrawViewFacingArc(const FVector & InPosition,const float InRadius,const int InSteps,const float InMinAngle,const float InMaxAngle,const FLinearColor & Color,float LineThicknessIn,const bool bDepthTestedIn)
```

AST · строки 313–328

```
315 Вызывает checkf(bHaveCameraState, TEXT("To call this function, you must first call the version of BeginFrame that takes the CameraState"))
317 Объявляет — const FVector WorldPosition = TransformP(InPosition);
318 Объявляет — FVector WorldNormal = (CameraState.Position - WorldPosition);
319 Вызывает WorldNormal.Normalize()
320 Объявляет — FVector Tan1, Tan2;
321 Вызывает GizmoMath::MakeNormalPlaneBasis(WorldNormal, Tan1, Tan2)
324 Вызывает ::DrawArc(CurrentPDI, WorldPosition, Tan1, Tan2, InMinAngle, InMaxAngle, InRadius, InSteps, Color, static_cast<uint8>(bDepthTestedIn ? SDPG_World : SDPG_Foreground))
```

<a id="sym-1444675"></a>

## FToolDataVisualizer::InternalDrawViewFacingX

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 330 · function

```
void FToolDataVisualizer::InternalDrawViewFacingX(const FVector & Position,float Width,const FLinearColor & Color,float LineThicknessIn,bool bDepthTestedIn)
```

AST · строки 330–347

```
332 Вызывает checkf(bHaveCameraState, TEXT("To call this function, you must first call the version of BeginFrame that takes the CameraState"))
334 Объявляет — FVector WorldPosition = TransformP(Position);
336 Объявляет — FVector UpOffset = CameraState.Up() * Width / 2;
337 Объявляет — FVector RightOffset = CameraState.Right() * Width / 2;
338 Вызывает InternalDrawTransformedLine( WorldPosition - UpOffset - RightOffset, WorldPosition + UpOffset + RightOffset, Color, LineThicknessIn, bDepthTestedIn)
343 Вызывает InternalDrawTransformedLine( WorldPosition + UpOffset - RightOffset, WorldPosition - UpOffset + RightOffset, Color, LineThicknessIn, bDepthTestedIn)
```

<a id="sym-1444676"></a>

## FToolDataVisualizer::InternalDrawDisc

Source/Runtime/InteractiveToolsFramework/Private/ToolDataVisualizer.cpp, строка 349 · function

```
void FToolDataVisualizer::InternalDrawDisc(const FVector & Position,const FVector & Normal,float Radius,int Steps,const FColor & Color,FMaterialRenderProxy * RenderProxy,bool bDepthTestedIn)
```

AST · строки 349–363

```
351 Объявляет — const FVector TransformNormal = TransformN(Normal);
352 Объявляет — FVector Tan1;
353 Объявляет — FVector Tan2;
354 Вызывает GizmoMath::MakeNormalPlaneBasis(TransformNormal, Tan1, Tan2)
355 Вызывает Tan1.Normalize()
356 Вызывает Tan2.Normalize()
359 Объявляет — const uint8 DepthPriority = uint8( (bDepthTestedIn) ? SDPG_World : SDPG_Foreground );
360 Объявляет — const FVector TransformPosition = TransformP(Position);
361 Вызывает ::DrawDisc(CurrentPDI, TransformPosition, Tan1, Tan2, Color, Radius, Steps, RenderProxy, DepthPriority)
```

<a id="sym-1444677"></a>

## __anon1bc694e50111::FBehaviorSetSource::FBehaviorSetSource

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 16 · function

```
__anon1bc694e50111::FBehaviorSetSource::FBehaviorSetSource(const UInputBehaviorSet * InSet)
```

AST · строки 16–18

```
17 Инициализирует — : Set(InSet)
18 Пустое тело функции.
```

<a id="sym-1444678"></a>

## __anon1bc694e50111::FBehaviorSetSource::GetInputBehaviors

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 20 · function

```
const UInputBehaviorSet * __anon1bc694e50111::FBehaviorSetSource::GetInputBehaviors() const
```

AST · строки 20–23

```
22 Возвращает Set
```

<a id="sym-1444679"></a>

## UToolGroupManager::Initialize

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 30 · function

```
void UToolGroupManager::Initialize()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1444680"></a>

## UToolGroupManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 34 · function

```
void UToolGroupManager::Shutdown()
```

AST · строки 34–39

```
36 Вызывает DisableAllToolGroups()
37 Вызывает RegisteredGroups.Empty()
38 Вызывает EnabledGroups.Empty()
```

<a id="sym-1444681"></a>

## UToolGroupManager::RegisterToolGroup

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 41 · function

```
bool UToolGroupManager::RegisterToolGroup(FName GroupName,TSharedPtr<const FToolGroup> ToolGroup)
```

AST · строки 41–55

```
43 Если (GroupName.IsNone() || !ToolGroup.IsValid())
45   Возвращает false
48 Если (RegisteredGroups.Contains(GroupName))
50   Возвращает false
53 Вызывает RegisteredGroups.Add(GroupName, ToolGroup)
54 Возвращает true
```

<a id="sym-1444682"></a>

## UToolGroupManager::HasToolGroup

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 57 · function

```
bool UToolGroupManager::HasToolGroup(FName GroupName) const
```

Возвращает результат RegisteredGroups.Contains с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает RegisteredGroups.Contains(GroupName)
```

<a id="sym-1444683"></a>

## UToolGroupManager::IsToolGroupEnabled

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 62 · function

```
bool UToolGroupManager::IsToolGroupEnabled(FName GroupName) const
```

Возвращает результат EnabledGroups.Contains с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает EnabledGroups.Contains(GroupName)
```

<a id="sym-1444684"></a>

## UToolGroupManager::GetEnabledToolGroupNames

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 67 · function

```
TArray<FName> UToolGroupManager::GetEnabledToolGroupNames() const
```

AST · строки 67–72

```
69 Объявляет — TArray<FName> Names;
70 Вызывает EnabledGroups.GetKeys(Names)
71 Возвращает Names
```

<a id="sym-1444685"></a>

## UToolGroupManager::FindEnabledGroupOwningActiveTool

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 74 · function

```
TOptional<FName> UToolGroupManager::FindEnabledGroupOwningActiveTool(EToolSide Side) const
```

AST · строки 74–92

```
76 Объявляет — UInteractiveToolsContext* Context = GetOwningContext();
77 Если (!Context || !Context->HasActiveTool(Side))
79   Возвращает {}
82 Объявляет — const FString ActiveTool = Context->GetActiveToolName(Side);
84 Перебор — for (const TPair<FName, FEnabledToolGroupState>& Pair : EnabledGroups)
86   Если (Pair.Value.RegisteredToolTypeIds.Contains(ActiveTool))
88     Возвращает Pair.Key
91 Возвращает {}
```

<a id="sym-1444686"></a>

## UToolGroupManager::HasAnyEnabledToolGroups

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 94 · function

```
bool UToolGroupManager::HasAnyEnabledToolGroups()
```

AST · строки 94–97

```
96 Возвращает EnabledGroups.Num() > 0
```

<a id="sym-1444687"></a>

## UToolGroupManager::EnableToolGroup

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 99 · function

```
bool UToolGroupManager::EnableToolGroup(FName GroupName)
```

AST · строки 99–134

```
101 Объявляет — UInteractiveToolsContext* Context = GetOwningContext();
102 Если (!Context || !Context->ToolManager)
104   Возвращает false
107 Если (EnabledGroups.Contains(GroupName))
109   Возвращает true
112 Объявляет — TSharedPtr<const FToolGroup>* Found = RegisteredGroups.Find(GroupName);
113 Если (!Found || !Found->IsValid())
115   Возвращает false
118 Объявляет — const FToolGroup& ToolGroup = *Found->Get();
119 Объявляет — UInteractiveToolManager* ToolManager = Context->ToolManager;
121 Объявляет — FEnabledToolGroupState State;
124 Вызывает RegisterGroupTools(ToolGroup, State, *ToolManager)
127 Вызывает AcquireGroupFeatures(ToolGroup, State, *Context)
130 Вызывает RegisterGroupBehaviors(ToolGroup, State, *Context)
132 Вызывает EnabledGroups.Add(GroupName, MoveTemp(State))
133 Возвращает true
```

<a id="sym-1444688"></a>

## UToolGroupManager::DisableToolGroup

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 136 · function

```
bool UToolGroupManager::DisableToolGroup(FName GroupName)
```

AST · строки 136–184

```
138 Объявляет — UInteractiveToolsContext* Context = GetOwningContext();
139 Если (!Context || !Context->ToolManager)
141   Возвращает false
144 Объявляет — FEnabledToolGroupState* State = EnabledGroups.Find(GroupName);
145 Если (!State)
147   Возвращает false
150 Объявляет — TSharedPtr<const FToolGroup>* Found = RegisteredGroups.Find(GroupName);
151 Если (!Found || !Found->IsValid())
154   Вызывает UnregisterGroupBehaviors(*State, *Context)
155   Вызывает UnregisterGroupTools(*State, *Context->ToolManager)
156   Вызывает ReleaseAllFeaturesForGroup(*State, *Context)
157   Вызывает EnabledGroups.Remove(GroupName)
158   Возвращает true
161 Объявляет — const FToolGroup& Descriptor = *Found->Get();
164 Если (Context->HasActiveTool(EToolSide::Mouse))
166   Объявляет — const FString ActiveTool = Context->GetActiveToolName(EToolSide::Mouse);
167   Если (State->RegisteredToolTypeIds.Contains(ActiveTool))
169     Вызывает Context->EndTool(EToolSide::Mouse, EToolShutdownType::Cancel)
174 Вызывает UnregisterGroupBehaviors(*State, *Context)
177 Вызывает UnregisterGroupTools(*State, *Context->ToolManager)
180 Вызывает ReleaseAllFeaturesForGroup(*State, *Context)
182 Вызывает EnabledGroups.Remove(GroupName)
183 Возвращает true
```

<a id="sym-1444689"></a>

## UToolGroupManager::DisableAllToolGroups

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 186 · function

```
void UToolGroupManager::DisableAllToolGroups()
```

AST · строки 186–194

```
188 Объявляет — TArray<FName> Names;
189 Вызывает EnabledGroups.GetKeys(Names)
190 Перебор — for (FName Name : Names)
192   Вызывает DisableToolGroup(Name)
```

<a id="sym-1444690"></a>

## UToolGroupManager::AcquireGroupFeatures

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 195 · function

```
void UToolGroupManager::AcquireGroupFeatures(const FToolGroup & ToolGroup,FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

AST · строки 195–206

```
200 Вызывает ToolGroup.EnumerateFeatures([&](const FToolGroup::FFeature& Feature) { FeatureRegistry.Acquire(Feature.Key, Context, Feature.Install, Feature.Uninstall); State.AcquiredFeatures.Add(Feature.Key); return true; })
```

<a id="sym-1444691"></a>

## UToolGroupManager::AcquireGroupFeatures::__anon1bc694e50202

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 201 · function

```
UToolGroupManager::AcquireGroupFeatures::__anon1bc694e50202(const FToolGroup::FFeature& Feature)
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — [&]
202 Вызывает FeatureRegistry.Acquire(Feature.Key, Context, Feature.Install, Feature.Uninstall)
203 Вызывает State.AcquiredFeatures.Add(Feature.Key)
204 Возвращает true
```

<a id="sym-1444692"></a>

## UToolGroupManager::ReleaseAllFeaturesForGroup

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 208 · function

```
void UToolGroupManager::ReleaseAllFeaturesForGroup(FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

AST · строки 208–215

```
210 Перебор — for (FToolGroupFeatureKey Key : State.AcquiredFeatures)
212   Вызывает FeatureRegistry.Release(Key, Context)
214 Вызывает State.AcquiredFeatures.Reset()
```

<a id="sym-1444693"></a>

## UToolGroupManager::RegisterGroupTools

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 217 · function

```
void UToolGroupManager::RegisterGroupTools(const FToolGroup & ToolGroup,FEnabledToolGroupState & State,UInteractiveToolManager & ToolManager)
```

AST · строки 217–238

```
219 Вызывает ToolGroup.EnumerateTools([&](const FTool& Tool) { if (!Tool.BuilderClass) { return true; } // If/when namespacing is added later, compute ToolTypeId here and store that. const FString ToolTypeId = Tool.Name; UInteractiveToolBuilder* Builder = NewObject<UInteractiveToolBuilder>(&ToolManager, Tool.BuilderClass); if (!ensureMsgf(Builder, TEXT("Failed to allocate tool builder for ToolTypeId '%s' (%s)"), *ToolTypeId, *GetNameSafe(Tool.BuilderClass))) { return true; // continue enumeration but skip this tool } ToolManager.RegisterToolType(ToolTypeId, Builder); State.RegisteredToolTypeIds.Add(ToolTypeId); return true; })
```

<a id="sym-1444694"></a>

## UToolGroupManager::RegisterGroupTools::__anon1bc694e50302

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 220 · function

```
UToolGroupManager::RegisterGroupTools::__anon1bc694e50302(const FTool& Tool)
```

Лямбда AST · строки 220–237

```
219 Захват лямбды — [&]
221 Если (!Tool.BuilderClass)
223   Возвращает true
227 Объявляет — const FString ToolTypeId = Tool.Name;
229 Объявляет — UInteractiveToolBuilder* Builder = NewObject<UInteractiveToolBuilder>(&ToolManager, Tool.BuilderClass);
230 Если (!ensureMsgf(Builder, TEXT("Failed to allocate tool builder for ToolTypeId '%s' (%s)"), *ToolTypeId, *GetNameSafe(Tool.BuilderClass)))
232   Возвращает true
234 Вызывает ToolManager.RegisterToolType(ToolTypeId, Builder)
235 Вызывает State.RegisteredToolTypeIds.Add(ToolTypeId)
236 Возвращает true
```

<a id="sym-1444695"></a>

## UToolGroupManager::UnregisterGroupTools

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 240 · function

```
void UToolGroupManager::UnregisterGroupTools(FEnabledToolGroupState & State,UInteractiveToolManager & ToolManager)
```

AST · строки 240–247

```
242 Перебор — for (const FString& ToolTypeId : State.RegisteredToolTypeIds)
244   Вызывает ToolManager.UnregisterToolType(ToolTypeId)
246 Вызывает State.RegisteredToolTypeIds.Reset()
```

<a id="sym-1444696"></a>

## UToolGroupManager::RegisterGroupBehaviors

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 249 · function

```
void UToolGroupManager::RegisterGroupBehaviors(const FToolGroup & ToolGroup,FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

AST · строки 249–269

```
251 Если (!Context.InputRouter)
253   Завершает вызов без значения
256 Если (!IsValid(State.BehaviorSet))
259   Записывает в State.BehaviorSet значение NewObject<UInputBehaviorSet>(this)
260   Вызывает ToolGroup.BuildInputBehaviors(Context, *State.BehaviorSet.Get())
263 Если (!State.bRegisteredAsBehaviorSource)
265   Записывает в State.BehaviorSource значение MakeShared<FBehaviorSetSource>(State.BehaviorSet.Get())
266   Вызывает Context.InputRouter->RegisterSource(State.BehaviorSource.Get())
267   Записывает в State.bRegisteredAsBehaviorSource значение true
```

<a id="sym-1444697"></a>

## UToolGroupManager::UnregisterGroupBehaviors

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 271 · function

```
void UToolGroupManager::UnregisterGroupBehaviors(FEnabledToolGroupState & State,UInteractiveToolsContext & Context)
```

AST · строки 271–281

```
273 Если (Context.InputRouter && State.bRegisteredAsBehaviorSource && State.BehaviorSource.IsValid())
275   Вызывает Context.InputRouter->DeregisterSource(State.BehaviorSource.Get())
278 Записывает в State.bRegisteredAsBehaviorSource значение false
279 Вызывает State.BehaviorSource.Reset()
280 Записывает в State.BehaviorSet значение nullptr
```

<a id="sym-1444698"></a>

## UToolGroupManager::GetOwningContext

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 282 · function

```
UInteractiveToolsContext * UToolGroupManager::GetOwningContext() const
```

AST · строки 282–285

```
284 Возвращает Cast<UInteractiveToolsContext>(GetOuter())
```

<a id="sym-1444699"></a>

## FToolGroupFeatureRegistry::Acquire

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 287 · function

```
void FToolGroupFeatureRegistry::Acquire(FToolGroupFeatureKey Key,UInteractiveToolsContext & Context,TFunction<void (UInteractiveToolsContext &)> Install,TFunction<void (UInteractiveToolsContext &)> Uninstall)
```

AST · строки 287–313

```
293 Объявляет — FToolGroupFeatureEntry& Entry = Features.FindOrAdd(Key);
296 Если (Entry.RefCount == 0)
298   Записывает в Entry.Install значение MoveTemp(Install)
299   Записывает в Entry.Uninstall значение MoveTemp(Uninstall)
301   Если (Entry.Install)
303     Вызывает Entry.Install(Context)
306 Иначе
312 Операция — ++Entry.RefCount
```

<a id="sym-1444700"></a>

## FToolGroupFeatureRegistry::Release

Source/Runtime/InteractiveToolsFramework/Private/ToolGroupManager.cpp, строка 315 · function

```
void FToolGroupFeatureRegistry::Release(FToolGroupFeatureKey Key,UInteractiveToolsContext & Context)
```

AST · строки 315–332

```
317 Объявляет — FToolGroupFeatureEntry* Entry = Features.Find(Key);
318 Если (!Entry)
320   Завершает вызов без значения
323 Операция — Entry->RefCount--
324 Если (Entry->RefCount <= 0)
326   Если (Entry->Uninstall)
328     Вызывает Entry->Uninstall(Context)
330   Вызывает Features.Remove(Key)
```

<a id="sym-1444701"></a>

## ToolTargetManagerLocals::RemoveByFlags

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 14 · function

```
int32 ToolTargetManagerLocals::RemoveByFlags(TArray<UObject * > & ObjectsInOut,const TArray<bool> & RemoveFlags)
```

AST · строки 14–34

```
16 Если (!ensure(RemoveFlags.Num() == ObjectsInOut.Num()))
18   Возвращает 0
21 Объявляет — int32 OutIndex = 0;
22 Объявляет — int32 InIndex = 0;
23 Цикл с условием — while (InIndex < ObjectsInOut.Num())
25   Если (!RemoveFlags[InIndex])
27     Записывает в ObjectsInOut[OutIndex] значение ObjectsInOut[InIndex]
28     Операция — ++OutIndex
30   Операция — ++InIndex
32 Вызывает ObjectsInOut.SetNum(OutIndex)
33 Возвращает InIndex - OutIndex
```

<a id="sym-1444702"></a>

## UToolTargetManager::Initialize

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 37 · function

```
void UToolTargetManager::Initialize()
```

Выполняет присваивание bIsActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в bIsActive значение true
```

<a id="sym-1444703"></a>

## UToolTargetManager::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 42 · function

```
void UToolTargetManager::Shutdown()
```

AST · строки 42–46

```
44 Вызывает Factories.Empty()
45 Записывает в bIsActive значение false
```

<a id="sym-1444704"></a>

## UToolTargetManager::AddTargetFactory

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 48 · function

```
void UToolTargetManager::AddTargetFactory(UToolTargetFactory * Factory)
```

AST · строки 48–60

```
51 Если (Factories.ContainsByPredicate( [Factory](UToolTargetFactory* ExistingFactory) { return ExistingFactory->GetClass() == Factory->GetClass(); }))
56   Завершает вызов без значения
59 Вызывает Factories.Add(Factory)
```

<a id="sym-1444705"></a>

## UToolTargetManager::AddTargetFactory::__anon33c4f7ff0102

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 52 · function

```
UToolTargetManager::AddTargetFactory::__anon33c4f7ff0102(UToolTargetFactory* ExistingFactory)
```

Лямбда AST · строки 52–54

```
52 Захват лямбды — [Factory]
53 Возвращает ExistingFactory->GetClass() == Factory->GetClass()
```

<a id="sym-1444706"></a>

## UToolTargetManager::RemoveTargetFactoriesByPredicate

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 62 · function

```
void UToolTargetManager::RemoveTargetFactoriesByPredicate(TFunctionRef<bool (UToolTargetFactory *)> Predicate)
```

Передаёт управление Factories.RemoveAll с аргументами Predicate. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Factories.RemoveAll(Predicate)
```

<a id="sym-1444707"></a>

## UToolTargetManager::FindFirstFactoryByPredicate

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 67 · function

```
UToolTargetFactory * UToolTargetManager::FindFirstFactoryByPredicate(TFunctionRef<bool (UToolTargetFactory *)> Predicate)
```

AST · строки 67–71

```
69 Объявляет — TObjectPtr<UToolTargetFactory>* Found = Factories.FindByPredicate(Predicate);
70 Возвращает (Found) ? Found->Get() : nullptr
```

<a id="sym-1444708"></a>

## UToolTargetManager::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 74 · function

```
bool UToolTargetManager::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetType) const
```

AST · строки 74–88

```
76 Если (InputFilterFunction && !InputFilterFunction(SourceObject))
78   Возвращает false
80 Перебор — for (UToolTargetFactory* Factory : Factories)
82   Если (Factory->CanBuildTarget(SourceObject, TargetType))
84     Возвращает true
87 Возвращает false
```

<a id="sym-1444709"></a>

## UToolTargetManager::BuildTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 90 · function

```
UToolTarget * UToolTargetManager::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetType)
```

AST · строки 90–108

```
92 Если (InputFilterFunction && !InputFilterFunction(SourceObject))
94   Возвращает nullptr
96 Перебор — for (UToolTargetFactory* Factory : Factories)
98   Если (Factory->CanBuildTarget(SourceObject, TargetType))
100     Объявляет — UToolTarget* Result = Factory->BuildTarget(SourceObject, TargetType);
101     Если (Result != nullptr)
103       Возвращает Result
107 Возвращает nullptr
```

<a id="sym-1444710"></a>

## UToolTargetManager::CountSelectedAndTargetable

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 110 · function

```
int32 UToolTargetManager::CountSelectedAndTargetable(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetType) const
```

AST · строки 110–116

```
112 Возвращает CountSelectedAndTargetableWithPredicate(SceneState, TargetType, // We currently only ever get components out of our scene state, so it is ok to // use the predicate that takes an actor component [](UActorComponent& Component) { return true; })
```

<a id="sym-1444711"></a>

## UToolTargetManager::CountSelectedAndTargetable::__anon33c4f7ff0202

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 115 · function

```
UToolTargetManager::CountSelectedAndTargetable::__anon33c4f7ff0202(UActorComponent& Component)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает true
```

<a id="sym-1444712"></a>

## UToolTargetManager::EnumerateSelectedAndTargetableComponents

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 119 · function

```
void UToolTargetManager::EnumerateSelectedAndTargetableComponents(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements,TFunctionRef<void (UActorComponent *)> ComponentFunc) const
```

AST · строки 119–168

```
124 Объявляет — TArray<UObject*> InputObjects;
125 Вызывает InputObjects.Append(ToolBuilderUtil::FindAllComponents(SceneState, [this](UActorComponent* Component) { return Component && (!InputFilterFunction || InputFilterFunction(Component)); }))
135 Объявляет — TArray<bool> Targetable;
136 Вызывает Targetable.Init(false, InputObjects.Num())
138 Объявляет — TArray<UObject*> Remaining = InputObjects;
139 Объявляет — TArray<bool> Used;
140 Перебор — for (TObjectPtr<UToolTargetFactory> Factory : Factories)
142   Если (Remaining.IsEmpty())
144     Выходит из ближайшего цикла или switch — break;
146   Если (Factory->CanBuildTargets(Remaining, TargetRequirements, Used) > 0)
148     Объявляет — int32 RemainingIndex = 0;
149     Цикл — for (int32 Index = 0; Index < InputObjects.Num(); ++Index)
151       Если (!Targetable[Index])
153         Записывает в Targetable[Index] значение Used[RemainingIndex++]
156     Вызывает ensureMsgf(ToolTargetManagerLocals::RemoveByFlags(Remaining, Used) > 0, TEXT("Factory claimed it could build target(s) without using any objects."))
161 Цикл — for (int32 Index = 0; Index < InputObjects.Num(); ++Index)
163   Если (Targetable[Index])
165     Вызывает ComponentFunc(static_cast<UActorComponent*>(InputObjects[Index]))
```

<a id="sym-1444713"></a>

## UToolTargetManager::EnumerateSelectedAndTargetableComponents::__anon33c4f7ff0302

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 126 · function

```
UToolTargetManager::EnumerateSelectedAndTargetableComponents::__anon33c4f7ff0302(UActorComponent* Component)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [this]
127 Возвращает Component && (!InputFilterFunction || InputFilterFunction(Component))
```

<a id="sym-1444714"></a>

## UToolTargetManager::CountSelectedAndTargetableWithPredicate

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 170 · function

```
int32 UToolTargetManager::CountSelectedAndTargetableWithPredicate(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetRequirements,TFunctionRef<bool (UActorComponent &)> ComponentPred) const
```

AST · строки 170–201

```
175 Объявляет — TArray<UObject*> InputObjects;
176 Вызывает InputObjects.Append(ToolBuilderUtil::FindAllComponents(SceneState, [this, &ComponentPred](UActorComponent* Component) { return Component && (!InputFilterFunction || InputFilterFunction(Component)) && ComponentPred(*Component); }))
183 Объявляет — int32 Count = 0;
184 Объявляет — TArray<bool> Used;
185 Перебор — for (TObjectPtr<UToolTargetFactory> Factory : Factories)
187   Объявляет — int32 NumTargets = Factory->CanBuildTargets(InputObjects, TargetRequirements, Used);
188   Если (NumTargets > 0)
190     Обновляет Count операцией += с NumTargets
191     Вызывает ensureMsgf(ToolTargetManagerLocals::RemoveByFlags(InputObjects, Used) > 0, TEXT("Factory claimed it could build target(s) without using any objects."))
193     Если (InputObjects.IsEmpty())
195       Выходит из ближайшего цикла или switch — break;
200 Возвращает Count
```

<a id="sym-1444715"></a>

## UToolTargetManager::CountSelectedAndTargetableWithPredicate::__anon33c4f7ff0402

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 177 · function

```
UToolTargetManager::CountSelectedAndTargetableWithPredicate::__anon33c4f7ff0402(UActorComponent* Component)
```

Лямбда AST · строки 177–181

```
176 Захват лямбды — [this, &ComponentPred]
178 Возвращает Component && (!InputFilterFunction || InputFilterFunction(Component)) && ComponentPred(*Component)
```

<a id="sym-1444716"></a>

## UToolTargetManager::BuildFirstSelectedTargetable

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 203 · function

```
UToolTarget * UToolTargetManager::BuildFirstSelectedTargetable(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetType)
```

AST · строки 203–239

```
206 Объявляет — TArray<UObject*> InputObjects;
207 Вызывает InputObjects.Append(ToolBuilderUtil::FindAllComponents(SceneState, [this](UActorComponent* Component) { return Component && (!InputFilterFunction || InputFilterFunction(Component)); }))
216 Объявляет — UToolTargetFactory* FirstFactory = nullptr;
217 Объявляет — int32 FirstIndex = MAX_int32;
218 Объявляет — TArray<bool> Used;
219 Перебор — for (TObjectPtr<UToolTargetFactory> Factory : Factories)
221   Если (Factory->CanBuildTargets(InputObjects, TargetType, Used) > 0)
223     Цикл — for (int32 Index = 0; Index < Used.Num(); ++Index)
225       Если (Used[Index])
227         Если (Index < FirstIndex)
229           Записывает в FirstIndex значение Index
230           Записывает в FirstFactory значение Factory
232         Выходит из ближайшего цикла или switch — break;
238 Возвращает FirstFactory ? FirstFactory->BuildFirstTarget(InputObjects, TargetType, Used) : nullptr
```

<a id="sym-1444717"></a>

## UToolTargetManager::BuildFirstSelectedTargetable::__anon33c4f7ff0502

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 208 · function

```
UToolTargetManager::BuildFirstSelectedTargetable::__anon33c4f7ff0502(UActorComponent* Component)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Возвращает Component && (!InputFilterFunction || InputFilterFunction(Component))
```

<a id="sym-1444718"></a>

## UToolTargetManager::BuildAllSelectedTargetable

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 241 · function

```
TArray<TObjectPtr<UToolTarget>> UToolTargetManager::BuildAllSelectedTargetable(const FToolBuilderState & SceneState,const FToolTargetTypeRequirements & TargetType)
```

AST · строки 241–318

```
245 Объявляет — TArray<UObject*> InputObjects;
246 Вызывает InputObjects.Append(ToolBuilderUtil::FindAllComponents(SceneState, [this](UActorComponent* Component) { return Component && (!InputFilterFunction || InputFilterFunction(Component)); }))
256 Объявляет — TArray<TArray<UToolTarget*>> TargetsPerInput;
257 Вызывает TargetsPerInput.SetNum(InputObjects.Num())
258 Объявляет — TArray<bool> Claimed;
259 Вызывает Claimed.Init(false, InputObjects.Num())
261 Объявляет — TArray<UObject*> Remaining = InputObjects;
262 Объявляет — TArray<bool> Used;
263 Перебор — for (TObjectPtr<UToolTargetFactory> Factory : Factories)
265   Если (Remaining.IsEmpty())
267     Выходит из ближайшего цикла или switch — break;
269   Если (Factory->CanBuildTargets(Remaining, TargetType, Used) > 0)
271     Объявляет — TArray<UToolTarget*> Built = Factory->BuildTargets(Remaining, TargetType, Used);
275     Объявляет — TArray<int32> ClaimedThisRound;
276     Объявляет — int32 RemainingIndex = 0;
277     Цикл — for (int32 Index = 0; Index < InputObjects.Num(); ++Index)
279       Если (!Claimed[Index])
281         Если (Used[RemainingIndex++])
283           Записывает в Claimed[Index] значение true
284           Вызывает ClaimedThisRound.Add(Index)
289     Если (Built.Num() == ClaimedThisRound.Num())
292       Цикл — for (int32 Index = 0; Index < Built.Num(); ++Index)
294         Вызывает TargetsPerInput[ClaimedThisRound[Index]].Add(Built[Index])
297     Иначе
297       Если (ClaimedThisRound.Num() > 0)
301         Вызывает TargetsPerInput[ClaimedThisRound[0]].Append(Built)
304     Вызывает ensureMsgf(ToolTargetManagerLocals::RemoveByFlags(Remaining, Used) > 0, TEXT("Factory claimed it could build target(s) without using any objects."))
309 Объявляет — TArray<TObjectPtr<UToolTarget>> TargetsOut;
310 Перебор — for (const TArray<UToolTarget*>& InputTargets : TargetsPerInput)
312   Перебор — for (UToolTarget* Target : InputTargets)
314     Вызывает TargetsOut.Add(Target)
317 Возвращает TargetsOut
```

<a id="sym-1444719"></a>

## UToolTargetManager::BuildAllSelectedTargetable::__anon33c4f7ff0602

Source/Runtime/InteractiveToolsFramework/Private/ToolTargetManager.cpp, строка 247 · function

```
UToolTargetManager::BuildAllSelectedTargetable::__anon33c4f7ff0602(UActorComponent* Component)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [this]
248 Возвращает Component && (!InputFilterFunction || InputFilterFunction(Component))
```

<a id="sym-1444720"></a>

## UPrimitiveComponentToolTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 9 · function

```
bool UPrimitiveComponentToolTarget::IsValid() const
```

Возвращает результат Component.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Component.IsValid()
```

<a id="sym-1444721"></a>

## UPrimitiveComponentToolTarget::GetOwnerComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 14 · function

```
UPrimitiveComponent * UPrimitiveComponentToolTarget::GetOwnerComponent() const
```

AST · строки 14–19

```
18 Возвращает IsValid() ? Component.Get() : nullptr
```

<a id="sym-1444722"></a>

## UPrimitiveComponentToolTarget::GetOwnerSceneComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 21 · function

```
USceneComponent * UPrimitiveComponentToolTarget::GetOwnerSceneComponent() const
```

AST · строки 21–24

```
23 Возвращает StaticCast<USceneComponent*>(GetOwnerComponent())
```

<a id="sym-1444723"></a>

## UPrimitiveComponentToolTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 27 · function

```
AActor * UPrimitiveComponentToolTarget::GetOwnerActor() const
```

AST · строки 27–30

```
29 Возвращает IsValid() ? Component->GetOwner() : nullptr
```

<a id="sym-1444724"></a>

## UPrimitiveComponentToolTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 32 · function

```
void UPrimitiveComponentToolTarget::SetOwnerVisibility(bool bVisible) const
```

AST · строки 32–38

```
34 Если (IsValid())
36   Вызывает Component->SetVisibility(bVisible)
```

<a id="sym-1444725"></a>

## UPrimitiveComponentToolTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 40 · function

```
FTransform UPrimitiveComponentToolTarget::GetWorldTransform() const
```

AST · строки 40–43

```
42 Возвращает IsValid() ? Component->GetComponentTransform() : FTransform::Identity
```

<a id="sym-1444726"></a>

## UPrimitiveComponentToolTarget::HitTestComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 45 · function

```
bool UPrimitiveComponentToolTarget::HitTestComponent(const FRay & WorldRay,FHitResult & OutHit) const
```

AST · строки 45–53

```
47 Объявляет — FVector End = WorldRay.PointAt(HALF_WORLD_MAX);
48 Если (IsValid() && Component->LineTraceComponent(OutHit, WorldRay.Origin, End, FCollisionQueryParams(SCENE_QUERY_STAT(HitTest), true)))
50   Возвращает true
52 Возвращает false
```

<a id="sym-1444727"></a>

## UPrimitiveComponentToolTarget::InitializeComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 55 · function

```
void UPrimitiveComponentToolTarget::InitializeComponent(UPrimitiveComponent * ComponentIn)
```

AST · строки 55–66

```
57 Записывает в Component значение ComponentIn
59 Если (ensure(Component.IsValid()))
61   Ветка препроцессора — #if WITH_EDITOR
63     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UPrimitiveComponentToolTarget::OnObjectsReplaced)
```

<a id="sym-1444728"></a>

## UPrimitiveComponentToolTarget::BeginDestroy

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 68 · function

```
void UPrimitiveComponentToolTarget::BeginDestroy()
```

AST · строки 68–75

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
74 Вызывает Super::BeginDestroy()
```

<a id="sym-1444729"></a>

## UPrimitiveComponentToolTarget::OnObjectsReplaced

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 78 · function

```
void UPrimitiveComponentToolTarget::OnObjectsReplaced(const FCoreUObjectDelegates::FReplacementObjectMap & Map)
```

AST · строки 78–92

```
87 Объявляет — UObject* const * MappedObject = Map.Find(Component.Get(/* bEvenIfPendingKill = */ true));
88 Если (MappedObject)
90   Записывает в Component значение Cast<UPrimitiveComponent>(*MappedObject)
```

<a id="sym-1444730"></a>

## UPrimitiveComponentToolTargetFactory::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 98 · function

```
bool UPrimitiveComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 98–106

```
100 Объявляет — UPrimitiveComponent* Component = Cast<UPrimitiveComponent>(SourceObject);
101 Возвращает Component && ::IsValid(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel() && Requirements.AreSatisfiedBy(UPrimitiveComponentToolTarget::StaticClass())
```

<a id="sym-1444731"></a>

## UPrimitiveComponentToolTargetFactory::BuildTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/PrimitiveComponentToolTarget.cpp, строка 108 · function

```
UToolTarget * UPrimitiveComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 108–114

```
110 Объявляет — UPrimitiveComponentToolTarget* Target = NewObject<UPrimitiveComponentToolTarget>();
111 Вызывает Target->InitializeComponent(Cast<UPrimitiveComponent>(SourceObject))
112 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
113 Возвращает Target
```

<a id="sym-1444732"></a>

## USceneComponentToolTarget::IsValid

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 10 · function

```
bool USceneComponentToolTarget::IsValid() const
```

Возвращает результат Component.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Component.IsValid()
```

<a id="sym-1444733"></a>

## USceneComponentToolTarget::GetOwnerSceneComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 15 · function

```
USceneComponent * USceneComponentToolTarget::GetOwnerSceneComponent() const
```

AST · строки 15–20

```
19 Возвращает IsValid() ? Component.Get() : nullptr
```

<a id="sym-1444734"></a>

## USceneComponentToolTarget::GetOwnerActor

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 22 · function

```
AActor * USceneComponentToolTarget::GetOwnerActor() const
```

AST · строки 22–25

```
24 Возвращает IsValid() ? Component->GetOwner() : nullptr
```

<a id="sym-1444735"></a>

## USceneComponentToolTarget::SetOwnerVisibility

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 27 · function

```
void USceneComponentToolTarget::SetOwnerVisibility(bool bVisible) const
```

AST · строки 27–33

```
29 Если (IsValid())
31   Вызывает Component->SetVisibility(bVisible)
```

<a id="sym-1444736"></a>

## USceneComponentToolTarget::GetWorldTransform

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 35 · function

```
FTransform USceneComponentToolTarget::GetWorldTransform() const
```

AST · строки 35–38

```
37 Возвращает IsValid() ? Component->GetComponentTransform() : FTransform::Identity
```

<a id="sym-1444737"></a>

## USceneComponentToolTarget::InitializeComponent

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 40 · function

```
void USceneComponentToolTarget::InitializeComponent(USceneComponent * ComponentIn)
```

AST · строки 40–51

```
42 Записывает в Component значение ComponentIn
44 Если (ensure(Component.IsValid()))
46   Ветка препроцессора — #if WITH_EDITOR
48     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &USceneComponentToolTarget::OnObjectsReplaced)
```

<a id="sym-1444738"></a>

## USceneComponentToolTarget::BeginDestroy

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 53 · function

```
void USceneComponentToolTarget::BeginDestroy()
```

AST · строки 53–60

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
59 Вызывает Super::BeginDestroy()
```

<a id="sym-1444739"></a>

## USceneComponentToolTarget::OnObjectsReplaced

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 63 · function

```
void USceneComponentToolTarget::OnObjectsReplaced(const FCoreUObjectDelegates::FReplacementObjectMap & Map)
```

AST · строки 63–77

```
72 Объявляет — UObject* const * MappedObject = Map.Find(Component.Get(/* bEvenIfPendingKill = */ true));
73 Если (MappedObject)
75   Записывает в Component значение Cast<USceneComponent>(*MappedObject)
```

<a id="sym-1444740"></a>

## USceneComponentToolTargetFactory::CanBuildTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 83 · function

```
bool USceneComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 83–91

```
85 Объявляет — USceneComponent* Component = Cast<USceneComponent>(SourceObject);
86 Возвращает Component && ::IsValid(Component) && !Component->IsUnreachable() && Component->IsValidLowLevel() && Requirements.AreSatisfiedBy(USceneComponentToolTarget::StaticClass())
```

<a id="sym-1444741"></a>

## USceneComponentToolTargetFactory::BuildTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/SceneComponentToolTarget.cpp, строка 93 · function

```
UToolTarget * USceneComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 93–99

```
95 Объявляет — USceneComponentToolTarget* Target = NewObject<USceneComponentToolTarget>();
96 Вызывает Target->InitializeComponent(Cast<USceneComponent>(SourceObject))
97 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
98 Возвращает Target
```

<a id="sym-1444742"></a>

## FToolTargetTypeRequirements::AreSatisfiedBy

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/ToolTarget.cpp, строка 7 · function

```
bool FToolTargetTypeRequirements::AreSatisfiedBy(UClass * Class) const
```

AST · строки 7–18

```
10 Перебор — for (const UClass* Interface : Interfaces)
12   Если (!Class->ImplementsInterface(Interface))
14     Возвращает false
17 Возвращает true
```

<a id="sym-1444743"></a>

## FToolTargetTypeRequirements::AreSatisfiedBy

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/ToolTarget.cpp, строка 20 · function

```
bool FToolTargetTypeRequirements::AreSatisfiedBy(UToolTarget * ToolTarget) const
```

AST · строки 20–23

```
22 Возвращает !ToolTarget ? false : AreSatisfiedBy(ToolTarget->GetClass())
```

<a id="sym-1444744"></a>

## UToolTargetFactory::CanBuildTargets

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/ToolTarget.cpp, строка 25 · function

```
int32 UToolTargetFactory::CanBuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WouldBeUsedOut)
```

AST · строки 25–36

```
27 Объявляет — int32 Count = 0;
28 Вызывает WouldBeUsedOut.SetNum(InputObjects.Num())
29 Цикл — for (int32 ObjIndex = 0; ObjIndex < InputObjects.Num(); ++ObjIndex)
31   Объявляет — UObject* Object = InputObjects[ObjIndex];
32   Записывает в WouldBeUsedOut[ObjIndex] значение CanBuildTarget(Object, TargetTypeInfo)
33   Обновляет Count операцией += с WouldBeUsedOut[ObjIndex]
35 Возвращает Count
```

<a id="sym-1444745"></a>

## UToolTargetFactory::BuildTargets

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/ToolTarget.cpp, строка 38 · function

```
TArray<UToolTarget * > UToolTargetFactory::BuildTargets(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

AST · строки 38–53

```
40 Объявляет — TArray<UToolTarget*> Output;
41 Вызывает WasUsedOut.SetNum(InputObjects.Num())
42 Цикл — for (int32 ObjIndex = 0; ObjIndex < InputObjects.Num(); ++ObjIndex)
44   Объявляет — UObject* Object = InputObjects[ObjIndex];
45   Записывает в WasUsedOut[ObjIndex] значение CanBuildTarget(Object, TargetTypeInfo)
46   Если (WasUsedOut[ObjIndex])
48     Вызывает Output.Add(BuildTarget(Object, TargetTypeInfo))
52 Возвращает Output
```

<a id="sym-1444746"></a>

## UToolTargetFactory::BuildFirstTarget

Source/Runtime/InteractiveToolsFramework/Private/ToolTargets/ToolTarget.cpp, строка 55 · function

```
UToolTarget * UToolTargetFactory::BuildFirstTarget(const TArray<UObject * > & InputObjects,const FToolTargetTypeRequirements & TargetTypeInfo,TArray<bool> & WasUsedOut)
```

AST · строки 55–69

```
57 Вызывает WasUsedOut.SetNumZeroed(InputObjects.Num())
58 Цикл — for (int32 ObjIndex = 0; ObjIndex < InputObjects.Num(); ++ObjIndex)
60   Объявляет — UObject* Object = InputObjects[ObjIndex];
61   Записывает в WasUsedOut[ObjIndex] значение CanBuildTarget(Object, TargetTypeInfo)
62   Если (WasUsedOut[ObjIndex])
64     Возвращает BuildTarget(Object, TargetTypeInfo)
68 Возвращает nullptr
```

<a id="sym-1444747"></a>

## UAnyButtonInputBehavior::UAnyButtonInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 37 · prototype

```
UAnyButtonInputBehavior::UAnyButtonInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443035)

<a id="sym-1444748"></a>

## UAnyButtonInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 40 · prototype

```
EInputDevices UAnyButtonInputBehavior::GetSupportedDevices()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443036)

Комментарий исходника

```
Return set of devices supported by this behavior
```

<a id="sym-1444749"></a>

## UAnyButtonInputBehavior::IsPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 43 · prototype

```
bool UAnyButtonInputBehavior::IsPressed(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443037)

Комментарий исходника

```
@return true if Target Button has been pressed this frame
```

<a id="sym-1444750"></a>

## UAnyButtonInputBehavior::IsDown

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 46 · prototype

```
bool UAnyButtonInputBehavior::IsDown(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443038)

Комментарий исходника

```
@return true if Target Button is currently held down
```

<a id="sym-1444751"></a>

## UAnyButtonInputBehavior::IsReleased

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 49 · prototype

```
bool UAnyButtonInputBehavior::IsReleased(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443039)

Комментарий исходника

```
@return true if Target Button was released this frame
```

<a id="sym-1444752"></a>

## UAnyButtonInputBehavior::IsDoubleClicked

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 52 · prototype

```
bool UAnyButtonInputBehavior::IsDoubleClicked(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443040)

Комментарий исходника

```
@return true if Target Button was double clicked this frame
```

<a id="sym-1444753"></a>

## UAnyButtonInputBehavior::GetClickPoint

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 55 · prototype

```
FVector2D UAnyButtonInputBehavior::GetClickPoint(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443041)

Комментарий исходника

```
@return current 2D position of Target Device, or zero if device does not have 2D position
```

<a id="sym-1444754"></a>

## UAnyButtonInputBehavior::GetWorldRay

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 58 · prototype

```
FRay UAnyButtonInputBehavior::GetWorldRay(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443042)

Комментарий исходника

```
@return current 3D world ray for Target Device position
```

<a id="sym-1444755"></a>

## UAnyButtonInputBehavior::GetDeviceRay

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 61 · prototype

```
FInputDeviceRay UAnyButtonInputBehavior::GetDeviceRay(const FInputDeviceState & input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443043)

Комментарий исходника

```
@return current 3D world ray and optional 2D position for Target Device
```

<a id="sym-1444756"></a>

## UAnyButtonInputBehavior::GetActiveDevice

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 64 · prototype

```
EInputDevices UAnyButtonInputBehavior::GetActiveDevice() const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443044)

Комментарий исходника

```
@return last-active supported Device
```

<a id="sym-1444757"></a>

## UAnyButtonInputBehavior::SetUseLeftMouseButton

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 69 · prototype

```
void UAnyButtonInputBehavior::SetUseLeftMouseButton()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443045)

Комментарий исходника

```
Configure the target Mouse button to be the left button
```

<a id="sym-1444758"></a>

## UAnyButtonInputBehavior::SetUseMiddleMouseButton

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 71 · prototype

```
void UAnyButtonInputBehavior::SetUseMiddleMouseButton()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443047)

Комментарий исходника

```
Configure the target Mouse button to be the middle button
```

<a id="sym-1444759"></a>

## UAnyButtonInputBehavior::SetUseRightMouseButton

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 73 · prototype

```
void UAnyButtonInputBehavior::SetUseRightMouseButton()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443049)

Комментарий исходника

```
Configure the target Mouse button to be the right button
```

<a id="sym-1444760"></a>

## UAnyButtonInputBehavior::SetUseCustomMouseButton

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 75 · prototype

```
void UAnyButtonInputBehavior::SetUseCustomMouseButton(TUniqueFunction<FDeviceButtonState (const FInputDeviceState & Input)>)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443051)

Комментарий исходника

```
Configure a custom target mouse button
```

<a id="sym-1444761"></a>

## UAnyButtonInputBehavior::GetButtonStateFunc

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/AnyButtonInputBehavior.h, строка 86 · prototype

```
FDeviceButtonState UAnyButtonInputBehavior::GetButtonStateFunc(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443052)

Комментарий исходника

```
Returns FDeviceButtonState for target active device button
```

<a id="sym-1444762"></a>

## IModifierToggleBehaviorTarget::~IModifierToggleBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 17 · prototype

```
IModifierToggleBehaviorTarget::~IModifierToggleBehaviorTarget()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444763"></a>

## IModifierToggleBehaviorTarget::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 24 · function

```
void IModifierToggleBehaviorTarget::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1444764"></a>

## IModifierToggleBehaviorTarget::OnForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 31 · function

```
void IModifierToggleBehaviorTarget::OnForceEndCapture()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1444765"></a>

## IKeyInputBehaviorTarget::~IKeyInputBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 43 · prototype

```
IKeyInputBehaviorTarget::~IKeyInputBehaviorTarget()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444766"></a>

## IKeyInputBehaviorTarget::OnKeyPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 45 · function

```
void IKeyInputBehaviorTarget::OnKeyPressed(const FKey & KeyID)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1444767"></a>

## IKeyInputBehaviorTarget::OnKeyReleased

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 49 · function

```
void IKeyInputBehaviorTarget::OnKeyReleased(const FKey & KeyID)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1444768"></a>

## IKeyInputBehaviorTarget::OnForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 53 · function

```
void IKeyInputBehaviorTarget::OnForceEndCapture()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1444769"></a>

## IClickBehaviorTarget::~IClickBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 66 · prototype

```
IClickBehaviorTarget::~IClickBehaviorTarget()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444770"></a>

## IClickBehaviorTarget::IsHitByClick

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 73 · prototype

```
FInputRayHit IClickBehaviorTarget::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444771"></a>

## IClickBehaviorTarget::OnClicked

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 80 · prototype

```
void IClickBehaviorTarget::OnClicked(const FInputDeviceRay & ClickPos)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444772"></a>

## IClickDragBehaviorTarget::~IClickDragBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 93 · prototype

```
IClickDragBehaviorTarget::~IClickDragBehaviorTarget()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444773"></a>

## IClickDragBehaviorTarget::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 100 · prototype

```
FInputRayHit IClickDragBehaviorTarget::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444774"></a>

## IClickDragBehaviorTarget::OnClickPress

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 107 · prototype

```
void IClickDragBehaviorTarget::OnClickPress(const FInputDeviceRay & PressPos)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444775"></a>

## IClickDragBehaviorTarget::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 113 · prototype

```
void IClickDragBehaviorTarget::OnClickDrag(const FInputDeviceRay & DragPos)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444776"></a>

## IClickDragBehaviorTarget::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 119 · prototype

```
void IClickDragBehaviorTarget::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444777"></a>

## IClickDragBehaviorTarget::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 124 · prototype

```
void IClickDragBehaviorTarget::OnTerminateDragSequence()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444778"></a>

## IMouseWheelBehaviorTarget::~IMouseWheelBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 134 · prototype

```
IMouseWheelBehaviorTarget::~IMouseWheelBehaviorTarget()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444779"></a>

## IMouseWheelBehaviorTarget::ShouldRespondToMouseWheel

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 143 · prototype

```
FInputRayHit IMouseWheelBehaviorTarget::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444780"></a>

## IMouseWheelBehaviorTarget::OnMouseWheelScrollUp

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 150 · prototype

```
void IMouseWheelBehaviorTarget::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444781"></a>

## IMouseWheelBehaviorTarget::OnMouseWheelScrollDown

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 156 · prototype

```
void IMouseWheelBehaviorTarget::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444782"></a>

## IClickSequenceBehaviorTarget::~IClickSequenceBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 172 · prototype

```
IClickSequenceBehaviorTarget::~IClickSequenceBehaviorTarget()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444783"></a>

## IClickSequenceBehaviorTarget::OnBeginSequencePreview

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 178 · function

```
void IClickSequenceBehaviorTarget::OnBeginSequencePreview(const FInputDeviceRay & ClickPos)
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1444784"></a>

## IClickSequenceBehaviorTarget::CanBeginClickSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 186 · prototype

```
bool IClickSequenceBehaviorTarget::CanBeginClickSequence(const FInputDeviceRay & ClickPos)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444785"></a>

## IClickSequenceBehaviorTarget::OnBeginClickSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 192 · prototype

```
void IClickSequenceBehaviorTarget::OnBeginClickSequence(const FInputDeviceRay & ClickPos)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444786"></a>

## IClickSequenceBehaviorTarget::OnNextSequencePreview

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 198 · function

```
void IClickSequenceBehaviorTarget::OnNextSequencePreview(const FInputDeviceRay & ClickPos)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1444787"></a>

## IClickSequenceBehaviorTarget::OnNextSequenceClick

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 205 · prototype

```
bool IClickSequenceBehaviorTarget::OnNextSequenceClick(const FInputDeviceRay & ClickPos)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444788"></a>

## IClickSequenceBehaviorTarget::OnTerminateClickSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 211 · prototype

```
void IClickSequenceBehaviorTarget::OnTerminateClickSequence()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444789"></a>

## IClickSequenceBehaviorTarget::RequestAbortClickSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 217 · function

```
bool IClickSequenceBehaviorTarget::RequestAbortClickSequence()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–217

```
217 Возвращает false
```

<a id="sym-1444790"></a>

## IHoverBehaviorTarget::~IHoverBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 232 · prototype

```
IHoverBehaviorTarget::~IHoverBehaviorTarget()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444791"></a>

## IHoverBehaviorTarget::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 237 · prototype

```
FInputRayHit IHoverBehaviorTarget::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444792"></a>

## IHoverBehaviorTarget::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 242 · prototype

```
void IHoverBehaviorTarget::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444793"></a>

## IHoverBehaviorTarget::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 247 · prototype

```
bool IHoverBehaviorTarget::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444794"></a>

## IHoverBehaviorTarget::OnEndHover

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 252 · prototype

```
void IHoverBehaviorTarget::OnEndHover()
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444795"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::~IPropertyInterface

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 267 · prototype

```
ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::~IPropertyInterface()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444796"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::GetName

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 269 · prototype

```
FText ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::GetName()
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444797"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::GetValue

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 270 · prototype

```
float ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::GetValue()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444798"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::SetValue

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 271 · prototype

```
void ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::SetValue(float NewValue)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444799"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::GetEditRate

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 272 · function

```
float ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::GetEditRate()
```

AST · строки 272–272

```
272 Возвращает 0.003f
```

<a id="sym-1444800"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::MutateDelta

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 273 · function

```
float ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::MutateDelta(float Delta)
```

AST · строки 273–273

```
273 Возвращает Delta
```

<a id="sym-1444801"></a>

## ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::IsEnabled

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 274 · function

```
bool ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface::IsEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–274

```
274 Возвращает false
```

<a id="sym-1444802"></a>

## ITwoAxisPropertyEditBehaviorTarget::~ITwoAxisPropertyEditBehaviorTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 279 · prototype

```
ITwoAxisPropertyEditBehaviorTarget::~ITwoAxisPropertyEditBehaviorTarget()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1444803"></a>

## ITwoAxisPropertyEditBehaviorTarget::GetHorizontalProperty

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 281 · prototype

```
IPropertyInterface * ITwoAxisPropertyEditBehaviorTarget::GetHorizontalProperty()
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444804"></a>

## ITwoAxisPropertyEditBehaviorTarget::GetVerticalProperty

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 282 · prototype

```
IPropertyInterface * ITwoAxisPropertyEditBehaviorTarget::GetVerticalProperty()
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1444805"></a>

## ITwoAxisPropertyEditBehaviorTarget::GetCaptureKey

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 284 · function

```
FKey ITwoAxisPropertyEditBehaviorTarget::GetCaptureKey()
```

AST · строки 284–284

```
284 Возвращает EKeys::B
```

<a id="sym-1444806"></a>

## ITwoAxisPropertyEditBehaviorTarget::PostDragUpdated

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/BehaviorTargetInterfaces.h, строка 285 · function

```
void ITwoAxisPropertyEditBehaviorTarget::PostDragUpdated()
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1444807"></a>

## UClickDragInputBehavior::UClickDragInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 37 · prototype

```
UClickDragInputBehavior::UClickDragInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443053)

<a id="sym-1444808"></a>

## UClickDragInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 48 · prototype

```
void UClickDragInputBehavior::Initialize(IClickDragBehaviorTarget * Target)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443054)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of hit-test and on-clicked functions
```

<a id="sym-1444809"></a>

## UClickDragInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 59 · prototype

```
FInputCapturePriority UClickDragInputBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443055)

<a id="sym-1444810"></a>

## UClickDragInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 60 · prototype

```
FInputCaptureRequest UClickDragInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443056)

<a id="sym-1444811"></a>

## UClickDragInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 61 · prototype

```
FInputCaptureUpdate UClickDragInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443057)

<a id="sym-1444812"></a>

## UClickDragInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 62 · prototype

```
FInputCaptureUpdate UClickDragInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443058)

<a id="sym-1444813"></a>

## UClickDragInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 63 · prototype

```
void UClickDragInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443059)

<a id="sym-1444814"></a>

## UClickDragInputBehavior::OnClickPressInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 83 · prototype

```
void UClickDragInputBehavior::OnClickPressInternal(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443060)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickPress, you can customize behavior here
```

<a id="sym-1444815"></a>

## UClickDragInputBehavior::OnClickDragInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 88 · prototype

```
void UClickDragInputBehavior::OnClickDragInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443061)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickDrag, you can customize behavior here
```

<a id="sym-1444816"></a>

## UClickDragInputBehavior::OnClickReleaseInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 93 · prototype

```
void UClickDragInputBehavior::OnClickReleaseInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443062)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickRelease, you can customize behavior here
```

<a id="sym-1444817"></a>

## ULocalClickDragInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 114 · function

```
void ULocalClickDragInputBehavior::Initialize()
```

Передаёт управление this->Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает this->Initialize(this)
```

<a id="sym-1444818"></a>

## ULocalClickDragInputBehavior::__anon7d0fab490102

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 120 · function

```
ULocalClickDragInputBehavior::__anon7d0fab490102(const FInputDeviceRay&)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — []
120 Возвращает FInputRayHit()
```

<a id="sym-1444819"></a>

## ULocalClickDragInputBehavior::__anon7d0fab490202

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 123 · function

```
ULocalClickDragInputBehavior::__anon7d0fab490202(const FInputDeviceRay&)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Пустое тело функции.
```

<a id="sym-1444820"></a>

## ULocalClickDragInputBehavior::__anon7d0fab490302

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 126 · function

```
ULocalClickDragInputBehavior::__anon7d0fab490302(const FInputDeviceRay&)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Пустое тело функции.
```

<a id="sym-1444821"></a>

## ULocalClickDragInputBehavior::__anon7d0fab490402

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 129 · function

```
ULocalClickDragInputBehavior::__anon7d0fab490402(const FInputDeviceRay&)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Пустое тело функции.
```

<a id="sym-1444822"></a>

## ULocalClickDragInputBehavior::__anon7d0fab490502

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 132 · function

```
ULocalClickDragInputBehavior::__anon7d0fab490502()
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — []
132 Пустое тело функции.
```

<a id="sym-1444823"></a>

## ULocalClickDragInputBehavior::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 139 · function

```
FInputRayHit ULocalClickDragInputBehavior::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

Возвращает результат CanBeginClickDragFunc с аргументами PressPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает CanBeginClickDragFunc(PressPos)
```

<a id="sym-1444824"></a>

## ULocalClickDragInputBehavior::OnClickPress

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 144 · function

```
void ULocalClickDragInputBehavior::OnClickPress(const FInputDeviceRay & PressPos)
```

Передаёт управление OnClickPressFunc с аргументами PressPos. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает OnClickPressFunc(PressPos)
```

<a id="sym-1444825"></a>

## ULocalClickDragInputBehavior::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 149 · function

```
void ULocalClickDragInputBehavior::OnClickDrag(const FInputDeviceRay & DragPos)
```

Передаёт управление OnClickDragFunc с аргументами DragPos. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает OnClickDragFunc(DragPos)
```

<a id="sym-1444826"></a>

## ULocalClickDragInputBehavior::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 154 · function

```
void ULocalClickDragInputBehavior::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

Передаёт управление OnClickReleaseFunc с аргументами ReleasePos. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает OnClickReleaseFunc(ReleasePos)
```

<a id="sym-1444827"></a>

## ULocalClickDragInputBehavior::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/ClickDragBehavior.h, строка 159 · function

```
void ULocalClickDragInputBehavior::OnTerminateDragSequence()
```

Передаёт управление OnTerminateFunc без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает OnTerminateFunc()
```

<a id="sym-1444828"></a>

## UDoubleClickInputBehavior::UDoubleClickInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 42 · prototype

```
UDoubleClickInputBehavior::UDoubleClickInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443063)

<a id="sym-1444829"></a>

## UDoubleClickInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 45 · prototype

```
FInputCaptureRequest UDoubleClickInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443064)

Комментарий исходника

```
UInputBehavior implementation
```

<a id="sym-1444830"></a>

## ULocalDoubleClickInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 62 · function

```
void ULocalDoubleClickInputBehavior::Initialize()
```

Передаёт управление this->Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает this->Initialize(this)
```

<a id="sym-1444831"></a>

## ULocalDoubleClickInputBehavior::__anoncbbd07c60102

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 68 · function

```
ULocalDoubleClickInputBehavior::__anoncbbd07c60102(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает FInputRayHit()
```

<a id="sym-1444832"></a>

## ULocalDoubleClickInputBehavior::__anoncbbd07c60202

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 71 · function

```
ULocalDoubleClickInputBehavior::__anoncbbd07c60202(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Пустое тело функции.
```

<a id="sym-1444833"></a>

## ULocalDoubleClickInputBehavior::__anoncbbd07c60302

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 74 · function

```
ULocalDoubleClickInputBehavior::__anoncbbd07c60302(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Пустое тело функции.
```

<a id="sym-1444834"></a>

## ULocalDoubleClickInputBehavior::IsHitByClick

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 79 · function

```
FInputRayHit ULocalDoubleClickInputBehavior::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат IsHitByClickFunc с аргументами ClickPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает IsHitByClickFunc(ClickPos)
```

<a id="sym-1444835"></a>

## ULocalDoubleClickInputBehavior::OnClicked

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 84 · function

```
void ULocalDoubleClickInputBehavior::OnClicked(const FInputDeviceRay & ClickPos)
```

Возвращает результат OnClickedFunc с аргументами ClickPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает OnClickedFunc(ClickPos)
```

<a id="sym-1444836"></a>

## ULocalDoubleClickInputBehavior::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/DoubleClickBehavior.h, строка 90 · function

```
void ULocalDoubleClickInputBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Возвращает результат OnUpdateModifierStateFunc с аргументами ModifierID,bIsOn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает OnUpdateModifierStateFunc(ModifierID,bIsOn)
```

<a id="sym-1444837"></a>

## FInputBehaviorModifierStates::RegisterModifier

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/InputBehaviorModifierStates.h, строка 38 · function

```
void FInputBehaviorModifierStates::RegisterModifier(int ModifierID,const FModifierTestFunction & ModifierTest)
```

AST · строки 38–44

```
40 Вызывает check(ModifierIDs.Contains(ModifierID) == false)
41 Вызывает ModifierIDs.Add(ModifierID)
42 Вызывает ModifierTests.Add(ModifierID, ModifierTest)
43 Вызывает ModifierStates.Add(ModifierID, false)
```

<a id="sym-1444838"></a>

## FInputBehaviorModifierStates::HasModifiers

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/InputBehaviorModifierStates.h, строка 50 · function

```
bool FInputBehaviorModifierStates::HasModifiers() const
```

AST · строки 50–53

```
52 Возвращает (ModifierIDs.Num() > 0)
```

<a id="sym-1444839"></a>

## FInputBehaviorModifierStates::GetActiveModifierCount

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/InputBehaviorModifierStates.h, строка 58 · function

```
int32 FInputBehaviorModifierStates::GetActiveModifierCount() const
```

AST · строки 58–69

```
60 Объявляет — int32 Result = 0;
61 Перебор — for (const TPair<int, bool>& Pair : ModifierStates)
63   Если (Pair.Value)
65     Обновляет Result операцией += с 1
68 Возвращает Result
```

<a id="sym-1444840"></a>

## FInputBehaviorModifierStates::UpdateModifiers

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/InputBehaviorModifierStates.h, строка 76 · function

```
void FInputBehaviorModifierStates::UpdateModifiers(const FInputDeviceState & Input,IModifierToggleBehaviorTarget * ModifiersTarget)
```

AST · строки 76–84

```
78 Перебор — for (int ModifierID : ModifierIDs)
80   Объявляет — const bool bIsOn = ModifierTests[ModifierID](Input);
81   Записывает в ModifierStates[ModifierID] значение bIsOn
82   Вызывает ModifiersTarget->OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-1444841"></a>

## FInputBehaviorModifierStates::CacheModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/InputBehaviorModifierStates.h, строка 90 · function

```
void FInputBehaviorModifierStates::CacheModifierState(const FInputDeviceState & Input)
```

AST · строки 90–97

```
92 Перебор — for (int ModifierID : ModifierIDs)
94   Объявляет — const bool bIsOn = ModifierTests[ModifierID](Input);
95   Записывает в ModifierStates[ModifierID] значение bIsOn
```

<a id="sym-1444842"></a>

## UKeyAsModifierInputBehavior::UKeyAsModifierInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 35 · prototype

```
UKeyAsModifierInputBehavior::UKeyAsModifierInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443065)

<a id="sym-1444843"></a>

## UKeyAsModifierInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 37 · function

```
EInputDevices UKeyAsModifierInputBehavior::GetSupportedDevices()
```

AST · строки 37–40

```
39 Возвращает EInputDevices::Keyboard
```

<a id="sym-1444844"></a>

## UKeyAsModifierInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 48 · prototype

```
void UKeyAsModifierInputBehavior::Initialize(IModifierToggleBehaviorTarget * Target,int ModifierID,const FKey & ModifierKey)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443066)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of modifier-toggle behavior
@param ModifierID integer ID that identifiers the modifier toggle
@param ModifierKey the key that will be used as the modifier toggle
```

<a id="sym-1444845"></a>

## UKeyAsModifierInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 56 · prototype

```
void UKeyAsModifierInputBehavior::Initialize(IModifierToggleBehaviorTarget * TargetIn,int ModifierID,TFunction<bool (const FInputDeviceState &)> ModifierCheckFunc)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443068)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of modifier-toggle behavior
@param ModifierID integer ID that identifiers the modifier toggle
@param ModifierCheckFunc the function that will be checked to set the the modifier.
```

<a id="sym-1444846"></a>

## UKeyAsModifierInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 59 · prototype

```
FInputCaptureRequest UKeyAsModifierInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443069)

Комментарий исходника

```
UInputBehavior implementation
```

<a id="sym-1444847"></a>

## UKeyAsModifierInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 60 · prototype

```
FInputCaptureUpdate UKeyAsModifierInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443070)

<a id="sym-1444848"></a>

## UKeyAsModifierInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 61 · prototype

```
FInputCaptureUpdate UKeyAsModifierInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443071)

<a id="sym-1444849"></a>

## UKeyAsModifierInputBehavior::WantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 62 · prototype

```
bool UKeyAsModifierInputBehavior::WantsForceEndCapture()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443072)

<a id="sym-1444850"></a>

## UKeyAsModifierInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 63 · prototype

```
void UKeyAsModifierInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443073)

<a id="sym-1444851"></a>

## UMouseButtonAsModifierInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyAsModifierInputBehavior.h, строка 82 · function

```
EInputDevices UMouseButtonAsModifierInputBehavior::GetSupportedDevices()
```

AST · строки 82–85

```
84 Возвращает EInputDevices::Mouse
```

<a id="sym-1444852"></a>

## UKeyInputBehavior::UKeyInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 50 · prototype

```
UKeyInputBehavior::UKeyInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443074)

<a id="sym-1444853"></a>

## UKeyInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 52 · function

```
EInputDevices UKeyInputBehavior::GetSupportedDevices()
```

AST · строки 52–55

```
54 Возвращает EInputDevices::Keyboard
```

<a id="sym-1444854"></a>

## UKeyInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 62 · prototype

```
void UKeyInputBehavior::Initialize(IKeyInputBehaviorTarget * Target,const FKey & Key)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443075)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of modifier-toggle behavior
@param Key FKey that indicates the keyboard key for the behavior to watch for
```

<a id="sym-1444855"></a>

## UKeyInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 69 · prototype

```
void UKeyInputBehavior::Initialize(IKeyInputBehaviorTarget * Target,const TArray<FKey> & Keys)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443076)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of modifier-toggle behavior
@param Keys array of FKey that indicates the keyboard keys for the behavior to watch for
```

<a id="sym-1444856"></a>

## UKeyInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 77 · prototype

```
FInputCaptureRequest UKeyInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443077)

Комментарий исходника

```
UInputBehavior implementation
```

<a id="sym-1444857"></a>

## UKeyInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 78 · prototype

```
FInputCaptureUpdate UKeyInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443078)

<a id="sym-1444858"></a>

## UKeyInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 79 · prototype

```
FInputCaptureUpdate UKeyInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443079)

<a id="sym-1444859"></a>

## UKeyInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 80 · prototype

```
void UKeyInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443080)

<a id="sym-1444860"></a>

## UKeyInputBehavior::WantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 81 · prototype

```
bool UKeyInputBehavior::WantsForceEndCapture()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443081)

<a id="sym-1444861"></a>

## UKeyInputBehavior::IsKeyPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 86 · prototype

```
bool UKeyInputBehavior::IsKeyPressed(FKey InKey) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443082)

Комментарий исходника

```
@return Whether the given key is detected as pressed.
```

<a id="sym-1444862"></a>

## UKeyInputBehavior::OnKeyPressedInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 104 · prototype

```
void UKeyInputBehavior::OnKeyPressedInternal(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443083)

<a id="sym-1444863"></a>

## UKeyInputBehavior::OnKeyReleasedInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 105 · prototype

```
void UKeyInputBehavior::OnKeyReleasedInternal(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443084)

<a id="sym-1444864"></a>

## UKeyInputBehavior::InitializeKeyActivations

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 114 · prototype

```
void UKeyInputBehavior::InitializeKeyActivations()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443085)

<a id="sym-1444865"></a>

## UKeyInputBehavior::IsTargetedKey

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 115 · prototype

```
bool UKeyInputBehavior::IsTargetedKey(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443086)

<a id="sym-1444866"></a>

## UKeyInputBehavior::UpdateActivations

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 116 · prototype

```
bool UKeyInputBehavior::UpdateActivations(const FInputDeviceState & Input,bool bEmitOnChange)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443087)

<a id="sym-1444867"></a>

## UKeyInputBehavior::IsAnyKeyPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 117 · prototype

```
bool UKeyInputBehavior::IsAnyKeyPressed() const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443088)

<a id="sym-1444868"></a>

## UKeyInputBehavior::AreAllKeysPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/KeyInputBehavior.h, строка 118 · prototype

```
bool UKeyInputBehavior::AreAllKeysPressed() const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443089)

<a id="sym-1444869"></a>

## UMouseHoverBehavior::UMouseHoverBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 31 · prototype

```
UMouseHoverBehavior::UMouseHoverBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443090)

<a id="sym-1444870"></a>

## UMouseHoverBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 38 · prototype

```
void UMouseHoverBehavior::Initialize(IHoverBehaviorTarget * Target)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443092)

<a id="sym-1444871"></a>

## UMouseHoverBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 51 · prototype

```
EInputDevices UMouseHoverBehavior::GetSupportedDevices()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443091)

<a id="sym-1444872"></a>

## UMouseHoverBehavior::WantsHoverEvents

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 53 · prototype

```
bool UMouseHoverBehavior::WantsHoverEvents()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443093)

<a id="sym-1444873"></a>

## UMouseHoverBehavior::WantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 54 · prototype

```
FInputCaptureRequest UMouseHoverBehavior::WantsHoverCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443094)

<a id="sym-1444874"></a>

## UMouseHoverBehavior::BeginHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 55 · prototype

```
FInputCaptureUpdate UMouseHoverBehavior::BeginHoverCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443095)

<a id="sym-1444875"></a>

## UMouseHoverBehavior::UpdateHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 56 · prototype

```
FInputCaptureUpdate UMouseHoverBehavior::UpdateHoverCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443096)

<a id="sym-1444876"></a>

## UMouseHoverBehavior::EndHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 57 · prototype

```
void UMouseHoverBehavior::EndHoverCapture()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443097)

<a id="sym-1444877"></a>

## ULocalMouseHoverBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 78 · function

```
void ULocalMouseHoverBehavior::Initialize()
```

Передаёт управление this->Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает this->Initialize(this)
```

<a id="sym-1444878"></a>

## ULocalMouseHoverBehavior::__anon8e6d9e720102

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 84 · function

```
ULocalMouseHoverBehavior::__anon8e6d9e720102(const FInputDeviceRay&)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает FInputRayHit()
```

<a id="sym-1444879"></a>

## ULocalMouseHoverBehavior::__anon8e6d9e720202

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 87 · function

```
ULocalMouseHoverBehavior::__anon8e6d9e720202(const FInputDeviceRay&)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Пустое тело функции.
```

<a id="sym-1444880"></a>

## ULocalMouseHoverBehavior::__anon8e6d9e720302

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 90 · function

```
ULocalMouseHoverBehavior::__anon8e6d9e720302(const FInputDeviceRay&)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает false
```

<a id="sym-1444881"></a>

## ULocalMouseHoverBehavior::__anon8e6d9e720402

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 93 · function

```
ULocalMouseHoverBehavior::__anon8e6d9e720402()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Пустое тело функции.
```

<a id="sym-1444882"></a>

## ULocalMouseHoverBehavior::__anon8e6d9e720502

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 96 · function

```
ULocalMouseHoverBehavior::__anon8e6d9e720502(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Пустое тело функции.
```

<a id="sym-1444883"></a>

## ULocalMouseHoverBehavior::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 100 · function

```
FInputRayHit ULocalMouseHoverBehavior::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

Возвращает результат BeginHitTestFunc с аргументами PressPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает BeginHitTestFunc(PressPos)
```

<a id="sym-1444884"></a>

## ULocalMouseHoverBehavior::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 105 · function

```
void ULocalMouseHoverBehavior::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnBeginHoverFunc с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает OnBeginHoverFunc(DevicePos)
```

<a id="sym-1444885"></a>

## ULocalMouseHoverBehavior::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 110 · function

```
bool ULocalMouseHoverBehavior::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Возвращает результат OnUpdateHoverFunc с аргументами DevicePos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает OnUpdateHoverFunc(DevicePos)
```

<a id="sym-1444886"></a>

## ULocalMouseHoverBehavior::OnEndHover

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 115 · function

```
void ULocalMouseHoverBehavior::OnEndHover()
```

Передаёт управление OnEndHoverFunc без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает OnEndHoverFunc()
```

<a id="sym-1444887"></a>

## ULocalMouseHoverBehavior::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseHoverBehavior.h, строка 121 · function

```
void ULocalMouseHoverBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Возвращает результат OnUpdateModifierStateFunc с аргументами ModifierID, bIsOn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает OnUpdateModifierStateFunc(ModifierID, bIsOn)
```

<a id="sym-1444888"></a>

## UMouseWheelInputBehavior::UMouseWheelInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelBehavior.h, строка 25 · prototype

```
UMouseWheelInputBehavior::UMouseWheelInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443098)

<a id="sym-1444889"></a>

## UMouseWheelInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelBehavior.h, строка 31 · prototype

```
void UMouseWheelInputBehavior::Initialize(IMouseWheelBehaviorTarget * Target)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443099)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of hit-test and on-clicked functions
```

<a id="sym-1444890"></a>

## UMouseWheelInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelBehavior.h, строка 41 · prototype

```
FInputCaptureRequest UMouseWheelInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443100)

Комментарий исходника

```
UInputBehavior implementation
```

<a id="sym-1444891"></a>

## UMouseWheelInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelBehavior.h, строка 42 · prototype

```
FInputCaptureUpdate UMouseWheelInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443101)

<a id="sym-1444892"></a>

## UMouseWheelInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelBehavior.h, строка 43 · prototype

```
FInputCaptureUpdate UMouseWheelInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443102)

<a id="sym-1444893"></a>

## UMouseWheelInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelBehavior.h, строка 44 · prototype

```
void UMouseWheelInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443103)

<a id="sym-1444894"></a>

## UMouseWheelModifierInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MouseWheelModifierInputBehavior.h, строка 19 · prototype

```
UE_API FInputCaptureRequest UMouseWheelModifierInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443104)

<a id="sym-1444895"></a>

## UMultiClickSequenceInputBehavior::UMultiClickSequenceInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 43 · prototype

```
UMultiClickSequenceInputBehavior::UMultiClickSequenceInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443105)

<a id="sym-1444896"></a>

## UMultiClickSequenceInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 54 · prototype

```
void UMultiClickSequenceInputBehavior::Initialize(IClickSequenceBehaviorTarget * Target)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443106)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of hit-test and on-clicked functions
```

<a id="sym-1444897"></a>

## UMultiClickSequenceInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 73 · prototype

```
FInputCaptureRequest UMultiClickSequenceInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443107)

<a id="sym-1444898"></a>

## UMultiClickSequenceInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 74 · prototype

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443108)

<a id="sym-1444899"></a>

## UMultiClickSequenceInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 75 · prototype

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443109)

<a id="sym-1444900"></a>

## UMultiClickSequenceInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 76 · prototype

```
void UMultiClickSequenceInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443110)

<a id="sym-1444901"></a>

## UMultiClickSequenceInputBehavior::WantsHoverEvents

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 78 · prototype

```
bool UMultiClickSequenceInputBehavior::WantsHoverEvents()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443111)

<a id="sym-1444902"></a>

## UMultiClickSequenceInputBehavior::WantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 79 · prototype

```
FInputCaptureRequest UMultiClickSequenceInputBehavior::WantsHoverCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443112)

<a id="sym-1444903"></a>

## UMultiClickSequenceInputBehavior::BeginHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 80 · prototype

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::BeginHoverCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443113)

<a id="sym-1444904"></a>

## UMultiClickSequenceInputBehavior::UpdateHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 81 · prototype

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::UpdateHoverCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443114)

<a id="sym-1444905"></a>

## UMultiClickSequenceInputBehavior::EndHoverCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/MultiClickSequenceInputBehavior.h, строка 82 · prototype

```
void UMultiClickSequenceInputBehavior::EndHoverCapture()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443115)

<a id="sym-1444906"></a>

## USingleClickInputBehavior::USingleClickInputBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 38 · prototype

```
USingleClickInputBehavior::USingleClickInputBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443116)

<a id="sym-1444907"></a>

## USingleClickInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 44 · prototype

```
void USingleClickInputBehavior::Initialize(IClickBehaviorTarget * Target)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443117)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of hit-test and on-clicked functions
```

<a id="sym-1444908"></a>

## USingleClickInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 55 · prototype

```
FInputCapturePriority USingleClickInputBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443118)

<a id="sym-1444909"></a>

## USingleClickInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 56 · prototype

```
FInputCaptureRequest USingleClickInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443119)

<a id="sym-1444910"></a>

## USingleClickInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 57 · prototype

```
FInputCaptureUpdate USingleClickInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443120)

<a id="sym-1444911"></a>

## USingleClickInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 58 · prototype

```
FInputCaptureUpdate USingleClickInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443121)

<a id="sym-1444912"></a>

## USingleClickInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 59 · prototype

```
void USingleClickInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443122)

<a id="sym-1444913"></a>

## USingleClickInputBehavior::Clicked

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 80 · prototype

```
void USingleClickInputBehavior::Clicked(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443123)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClicked, you can customize behavior here
```

<a id="sym-1444914"></a>

## ULocalSingleClickInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 97 · function

```
void ULocalSingleClickInputBehavior::Initialize()
```

Передаёт управление this->Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает this->Initialize(this)
```

<a id="sym-1444915"></a>

## ULocalSingleClickInputBehavior::__anon930a7ded0102

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 103 · function

```
ULocalSingleClickInputBehavior::__anon930a7ded0102(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Возвращает FInputRayHit()
```

<a id="sym-1444916"></a>

## ULocalSingleClickInputBehavior::__anon930a7ded0202

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 106 · function

```
ULocalSingleClickInputBehavior::__anon930a7ded0202(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Пустое тело функции.
```

<a id="sym-1444917"></a>

## ULocalSingleClickInputBehavior::__anon930a7ded0302

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 109 · function

```
ULocalSingleClickInputBehavior::__anon930a7ded0302(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Пустое тело функции.
```

<a id="sym-1444918"></a>

## ULocalSingleClickInputBehavior::IsHitByClick

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 114 · function

```
FInputRayHit ULocalSingleClickInputBehavior::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат IsHitByClickFunc с аргументами ClickPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает IsHitByClickFunc(ClickPos)
```

<a id="sym-1444919"></a>

## ULocalSingleClickInputBehavior::OnClicked

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 119 · function

```
void ULocalSingleClickInputBehavior::OnClicked(const FInputDeviceRay & ClickPos)
```

Возвращает результат OnClickedFunc с аргументами ClickPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает OnClickedFunc(ClickPos)
```

<a id="sym-1444920"></a>

## ULocalSingleClickInputBehavior::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickBehavior.h, строка 125 · function

```
void ULocalSingleClickInputBehavior::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

Возвращает результат OnUpdateModifierStateFunc с аргументами ModifierID,bIsOn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает OnUpdateModifierStateFunc(ModifierID,bIsOn)
```

<a id="sym-1444921"></a>

## USingleClickOrDragInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 56 · prototype

```
void USingleClickOrDragInputBehavior::Initialize(IClickBehaviorTarget * ClickTarget,IClickDragBehaviorTarget * DragTarget)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443124)

Комментарий исходника

```
Set the targets for Click and Drag interactions
```

<a id="sym-1444922"></a>

## USingleClickOrDragInputBehavior::SetDragTarget

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 61 · prototype

```
void USingleClickOrDragInputBehavior::SetDragTarget(IClickDragBehaviorTarget * DragTarget)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443125)

Комментарий исходника

```
Change the Drag BehaviorTarget
```

<a id="sym-1444923"></a>

## USingleClickOrDragInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 72 · prototype

```
FInputCapturePriority USingleClickOrDragInputBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443126)

<a id="sym-1444924"></a>

## USingleClickOrDragInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 73 · prototype

```
FInputCaptureRequest USingleClickOrDragInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443127)

<a id="sym-1444925"></a>

## USingleClickOrDragInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 74 · prototype

```
FInputCaptureUpdate USingleClickOrDragInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443128)

<a id="sym-1444926"></a>

## USingleClickOrDragInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 75 · prototype

```
FInputCaptureUpdate USingleClickOrDragInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443129)

<a id="sym-1444927"></a>

## USingleClickOrDragInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 76 · prototype

```
void USingleClickOrDragInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443130)

<a id="sym-1444928"></a>

## USingleClickOrDragInputBehavior::OnClickedInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 116 · prototype

```
void USingleClickOrDragInputBehavior::OnClickedInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443131)

Комментарий исходника

```
Internal function that forwards click evens to ClickTarget::OnClicked, you can customize behavior here
```

<a id="sym-1444929"></a>

## USingleClickOrDragInputBehavior::OnClickDragPressInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 121 · prototype

```
void USingleClickOrDragInputBehavior::OnClickDragPressInternal(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443132)

Комментарий исходника

```
Internal function that forwards click evens to DragTarget::OnClickPress, you can customize behavior here
```

<a id="sym-1444930"></a>

## USingleClickOrDragInputBehavior::OnClickDragInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 126 · prototype

```
void USingleClickOrDragInputBehavior::OnClickDragInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443133)

Комментарий исходника

```
Internal function that forwards click evens to DragTarget::OnClickDrag, you can customize behavior here
```

<a id="sym-1444931"></a>

## USingleClickOrDragInputBehavior::OnClickDragReleaseInternal

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleClickOrDragBehavior.h, строка 131 · prototype

```
void USingleClickOrDragInputBehavior::OnClickDragReleaseInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443134)

Комментарий исходника

```
Internal function that forwards click evens to DragTarget::OnClickRelease, you can customize behavior here
```

<a id="sym-1444932"></a>

## USingleKeyCaptureBehavior::USingleKeyCaptureBehavior

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 33 · prototype

```
USingleKeyCaptureBehavior::USingleKeyCaptureBehavior()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443135)

<a id="sym-1444933"></a>

## USingleKeyCaptureBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 35 · function

```
EInputDevices USingleKeyCaptureBehavior::GetSupportedDevices()
```

AST · строки 35–38

```
37 Возвращает EInputDevices::Keyboard
```

<a id="sym-1444934"></a>

## USingleKeyCaptureBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 49 · prototype

```
void USingleKeyCaptureBehavior::Initialize(IModifierToggleBehaviorTarget * Target,int ModifierID,const FKey & ModifierKey)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443136)

Комментарий исходника

```
Initialize this behavior with the given Target. Note that though it interacts through the
IModifierToggleBehaviorTarget interface, the modifier here captures keyboard input, unlike
the modifiers in UKeyAsMOdifierInputBehavior and other places.

@param Target implementor of IModifierToggleBehaviorTarget
@param ModifierID integer ID that identifiers the modifier toggle
@param ModifierKey the key that will be used as the modifier toggle
```

<a id="sym-1444935"></a>

## USingleKeyCaptureBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 59 · prototype

```
FInputCaptureRequest USingleKeyCaptureBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443138)

<a id="sym-1444936"></a>

## USingleKeyCaptureBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 60 · prototype

```
FInputCaptureUpdate USingleKeyCaptureBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443139)

<a id="sym-1444937"></a>

## USingleKeyCaptureBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 61 · prototype

```
FInputCaptureUpdate USingleKeyCaptureBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443140)

<a id="sym-1444938"></a>

## USingleKeyCaptureBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/SingleKeyCaptureBehavior.h, строка 62 · prototype

```
void USingleKeyCaptureBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443141)

<a id="sym-1444939"></a>

## UTwoAxisPropertyEditInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 25 · prototype

```
void UTwoAxisPropertyEditInputBehavior::Initialize(ITwoAxisPropertyEditBehaviorTarget * InTarget)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443142)

<a id="sym-1444940"></a>

## UTwoAxisPropertyEditInputBehavior::ResetOrigin

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 28 · prototype

```
void UTwoAxisPropertyEditInputBehavior::ResetOrigin(FVector2D InScreenPosition,bool bHorizontalAdjust=true,bool bResetStartOrigin=false)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443143)

Комментарий исходника

```
Used to define the initial adjustment frame or to update the current reference point alternating between editing the 2 properties.
```

<a id="sym-1444941"></a>

## UTwoAxisPropertyEditInputBehavior::DrawHUD

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 29 · prototype

```
void UTwoAxisPropertyEditInputBehavior::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443144)

<a id="sym-1444942"></a>

## UTwoAxisPropertyEditInputBehavior::IsEditing

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 30 · function

```
bool UTwoAxisPropertyEditInputBehavior::IsEditing() const
```

AST · строки 30–30

```
30 Возвращает bInDrag
```

<a id="sym-1444943"></a>

## UTwoAxisPropertyEditInputBehavior::OnDragStart

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 34 · prototype

```
void UTwoAxisPropertyEditInputBehavior::OnDragStart(FVector2D InScreenPosition)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443145)

<a id="sym-1444944"></a>

## UTwoAxisPropertyEditInputBehavior::OnDragUpdate

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 35 · prototype

```
void UTwoAxisPropertyEditInputBehavior::OnDragUpdate(FVector2D InScreenPosition)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443146)

<a id="sym-1444945"></a>

## UTwoAxisPropertyEditInputBehavior::OnDragEnd

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 36 · prototype

```
void UTwoAxisPropertyEditInputBehavior::OnDragEnd()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443147)

<a id="sym-1444946"></a>

## UTwoAxisPropertyEditInputBehavior::ResetDragState

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 37 · prototype

```
void UTwoAxisPropertyEditInputBehavior::ResetDragState()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443148)

<a id="sym-1444947"></a>

## UTwoAxisPropertyEditInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 41 · function

```
EInputDevices UTwoAxisPropertyEditInputBehavior::GetSupportedDevices()
```

AST · строки 41–41

```
41 Возвращает EInputDevices::Mouse | EInputDevices::Keyboard
```

<a id="sym-1444948"></a>

## UTwoAxisPropertyEditInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 42 · prototype

```
FInputCaptureRequest UTwoAxisPropertyEditInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443149)

<a id="sym-1444949"></a>

## UTwoAxisPropertyEditInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 43 · prototype

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443150)

<a id="sym-1444950"></a>

## UTwoAxisPropertyEditInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 44 · prototype

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443151)

<a id="sym-1444951"></a>

## UTwoAxisPropertyEditInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 45 · prototype

```
void UTwoAxisPropertyEditInputBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443152)

<a id="sym-1444952"></a>

## UTwoAxisPropertyEditInputBehavior::WantsMouseCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 49 · prototype

```
FInputCaptureRequest UTwoAxisPropertyEditInputBehavior::WantsMouseCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443153)

Комментарий исходника

```
Mouse input handling - In these functions we assume input is from mouse device.
This code is responsible for invoking OnDrag* functions at the proper times.
```

<a id="sym-1444953"></a>

## UTwoAxisPropertyEditInputBehavior::BeginMouseCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 50 · prototype

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::BeginMouseCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443154)

<a id="sym-1444954"></a>

## UTwoAxisPropertyEditInputBehavior::UpdateMouseCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 51 · prototype

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::UpdateMouseCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443155)

<a id="sym-1444955"></a>

## UTwoAxisPropertyEditInputBehavior::IsMousePressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 52 · prototype

```
bool UTwoAxisPropertyEditInputBehavior::IsMousePressed(const FInputDeviceState & InputState) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443156)

<a id="sym-1444956"></a>

## UTwoAxisPropertyEditInputBehavior::WantsKeyboardCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 56 · prototype

```
FInputCaptureRequest UTwoAxisPropertyEditInputBehavior::WantsKeyboardCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443157)

Комментарий исходника

```
Keyboard input handling - In these functions we assume input is from keyboard device.
This code is responsible for keeping bKeyPressed in the proper state.
```

<a id="sym-1444957"></a>

## UTwoAxisPropertyEditInputBehavior::BeginKeyboardCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 57 · prototype

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::BeginKeyboardCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443158)

<a id="sym-1444958"></a>

## UTwoAxisPropertyEditInputBehavior::UpdateKeyboardCapture

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 58 · prototype

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::UpdateKeyboardCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443159)

<a id="sym-1444959"></a>

## UTwoAxisPropertyEditInputBehavior::IsKeyboardPressed

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 59 · prototype

```
bool UTwoAxisPropertyEditInputBehavior::IsKeyboardPressed(const FInputDeviceState & InputState) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443160)

<a id="sym-1444960"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::__anone9f01f3f0102

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 101 · function

```
ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::__anone9f01f3f0102(float Delta)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает Delta
```

<a id="sym-1444961"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::IsValid

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 107 · function

```
bool ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::IsValid() const
```

AST · строки 107–112

```
110 Если (bEnabled)
110   Возвращает !Name.IsEmpty() && GetValueFunc && SetValueFunc
111 Возвращает true
```

<a id="sym-1444962"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::GetName

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 116 · function

```
FText ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::GetName()
```

AST · строки 116–116

```
116 Возвращает Name
```

<a id="sym-1444963"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::GetValue

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 117 · function

```
float ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::GetValue()
```

Возвращает результат GetValueFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает GetValueFunc()
```

<a id="sym-1444964"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::SetValue

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 118 · function

```
void ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::SetValue(float NewValue)
```

Передаёт управление SetValueFunc с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает SetValueFunc(NewValue)
```

<a id="sym-1444965"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::GetEditRate

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 119 · function

```
float ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::GetEditRate()
```

AST · строки 119–119

```
119 Возвращает EditRate
```

<a id="sym-1444966"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::MutateDelta

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 120 · function

```
float ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::MutateDelta(float Delta)
```

Возвращает результат MutateDeltaFunc с аргументами Delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает MutateDeltaFunc(Delta)
```

<a id="sym-1444967"></a>

## ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::IsEnabled

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 121 · function

```
bool ULocalTwoAxisPropertyEditInputBehavior::FPropertyInterface::IsEnabled()
```

AST · строки 121–121

```
121 Возвращает bEnabled
```

<a id="sym-1444968"></a>

## ULocalTwoAxisPropertyEditInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 127 · function

```
void ULocalTwoAxisPropertyEditInputBehavior::Initialize()
```

Передаёт управление UTwoAxisPropertyEditInputBehavior::Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает UTwoAxisPropertyEditInputBehavior::Initialize(this)
```

<a id="sym-1444969"></a>

## ULocalTwoAxisPropertyEditInputBehavior::__anone9f01f3f0202

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 134 · function

```
ULocalTwoAxisPropertyEditInputBehavior::__anone9f01f3f0202()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает EKeys::B
```

<a id="sym-1444970"></a>

## ULocalTwoAxisPropertyEditInputBehavior::GetHorizontalProperty

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 141 · function

```
IPropertyInterface * ULocalTwoAxisPropertyEditInputBehavior::GetHorizontalProperty()
```

Применяет унарный оператор & к HorizontalProperty и возвращает результат.

AST · строки 141–141

```
141 Возвращает &HorizontalProperty
```

<a id="sym-1444971"></a>

## ULocalTwoAxisPropertyEditInputBehavior::GetVerticalProperty

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 142 · function

```
IPropertyInterface * ULocalTwoAxisPropertyEditInputBehavior::GetVerticalProperty()
```

Применяет унарный оператор & к VerticalProperty и возвращает результат.

AST · строки 142–142

```
142 Возвращает &VerticalProperty
```

<a id="sym-1444972"></a>

## ULocalTwoAxisPropertyEditInputBehavior::GetCaptureKey

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 143 · function

```
FKey ULocalTwoAxisPropertyEditInputBehavior::GetCaptureKey()
```

Возвращает результат GetCaptureKeyFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает GetCaptureKeyFunc()
```

<a id="sym-1444973"></a>

## ULocalTwoAxisPropertyEditInputBehavior::PostDragUpdated

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/TwoAxisPropertyEditBehavior.h, строка 144 · function

```
void ULocalTwoAxisPropertyEditInputBehavior::PostDragUpdated()
```

Передаёт управление OnDragUpdated.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает OnDragUpdated.Broadcast()
```

<a id="sym-1444974"></a>

## IWidgetBaseBehavior::OnKeyChar

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 30 · prototype

```
bool IWidgetBaseBehavior::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443161)

Комментарий исходника

```
~Begin SWidget "Proxy" Interface
```

<a id="sym-1444975"></a>

## IWidgetBaseBehavior::OnKeyDown

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 31 · prototype

```
bool IWidgetBaseBehavior::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443162)

<a id="sym-1444976"></a>

## IWidgetBaseBehavior::OnKeyUp

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 32 · prototype

```
bool IWidgetBaseBehavior::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443163)

<a id="sym-1444977"></a>

## IWidgetBaseBehavior::OnMouseButtonDown

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 33 · prototype

```
bool IWidgetBaseBehavior::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443164)

<a id="sym-1444978"></a>

## IWidgetBaseBehavior::OnMouseButtonUp

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 34 · prototype

```
bool IWidgetBaseBehavior::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443165)

<a id="sym-1444979"></a>

## IWidgetBaseBehavior::OnMouseMove

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 35 · prototype

```
bool IWidgetBaseBehavior::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443166)

<a id="sym-1444980"></a>

## IWidgetBaseBehavior::OnMouseWheel

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 36 · prototype

```
bool IWidgetBaseBehavior::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443167)

<a id="sym-1444981"></a>

## IWidgetBaseBehavior::OnMouseButtonDoubleClick

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 37 · prototype

```
bool IWidgetBaseBehavior::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443168)

<a id="sym-1444982"></a>

## IWidgetBaseBehavior::OnDragDetected

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 38 · prototype

```
bool IWidgetBaseBehavior::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443169)

<a id="sym-1444983"></a>

## IWidgetBaseBehavior::OnMouseCaptureLost

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 39 · prototype

```
void IWidgetBaseBehavior::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443170)

<a id="sym-1444984"></a>

## IWidgetBaseBehavior::OnPaint

Source/Runtime/InteractiveToolsFramework/Public/BaseBehaviors/Widgets/WidgetBaseBehavior.h, строка 40 · prototype

```
int32 IWidgetBaseBehavior::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443171)

<a id="sym-1444985"></a>

## UAxisAngleGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 41 · prototype

```
UInteractiveGizmo * UAxisAngleGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443172)

<a id="sym-1444986"></a>

## UAxisAngleGizmo::InitializeAsRotateGizmo

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 58 · prototype

```
bool UAxisAngleGizmo::InitializeAsRotateGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & InitializationParams,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443174)

Комментарий исходника

```
Helper that initializes AxisSource, AngleSource, HitTarget, and StateTarget for the common case 
 of being used to control the rotation of a transform. Safe to use for reinitialization.
```

<a id="sym-1444987"></a>

## UAxisAngleGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 64 · prototype

```
void UAxisAngleGizmo::Setup()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443173)

<a id="sym-1444988"></a>

## UAxisAngleGizmo::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 68 · prototype

```
FInputRayHit UAxisAngleGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443176)

<a id="sym-1444989"></a>

## UAxisAngleGizmo::OnClickPress

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 69 · prototype

```
void UAxisAngleGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443177)

<a id="sym-1444990"></a>

## UAxisAngleGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 70 · prototype

```
void UAxisAngleGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443178)

<a id="sym-1444991"></a>

## UAxisAngleGizmo::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 71 · prototype

```
void UAxisAngleGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443179)

<a id="sym-1444992"></a>

## UAxisAngleGizmo::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 72 · prototype

```
void UAxisAngleGizmo::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443180)

<a id="sym-1444993"></a>

## UAxisAngleGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 75 · prototype

```
FInputRayHit UAxisAngleGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443181)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-1444994"></a>

## UAxisAngleGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 76 · prototype

```
void UAxisAngleGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443182)

<a id="sym-1444995"></a>

## UAxisAngleGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 77 · prototype

```
bool UAxisAngleGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443183)

<a id="sym-1444996"></a>

## UAxisAngleGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 78 · prototype

```
void UAxisAngleGizmo::OnEndHover()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443184)

<a id="sym-1444997"></a>

## UAxisAngleGizmo::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 81 · prototype

```
void UAxisAngleGizmo::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443175)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation (inherited via IClickDragBehaviorTarget)
```

<a id="sym-1444998"></a>

## UAxisAngleGizmo::__anon690ca62d0102

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 107 · function

```
UAxisAngleGizmo::__anon690ca62d0102()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает false
```

<a id="sym-1444999"></a>

## UAxisAngleGizmo::__anon690ca62d0202

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisAngleGizmo.h, строка 126 · function

```
UAxisAngleGizmo::__anon690ca62d0202(const FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает false
```

<a id="sym-1445000"></a>

## UAxisPositionGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Public/BaseGizmos/AxisPositionGizmo.h, строка 42 · prototype

```
UInteractiveGizmo * UAxisPositionGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-1444.md#sym-1443185)

