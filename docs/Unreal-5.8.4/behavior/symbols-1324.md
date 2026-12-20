# Записи 1323001–1324000

[По модулям](README.md) · [Предыдущий том](symbols-1323.md) · [Следующий том](symbols-1325.md)

<a id="sym-1323001"></a>

## ASkyLight::OnRep_bEnabled

Source/Runtime/Engine/Private/Components/SkyLightComponent.cpp, строка 1232 · function

```
void ASkyLight::OnRep_bEnabled()
```

Передаёт управление LightComponent->SetVisibility с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1232–1235

```
1234 Вызывает LightComponent->SetVisibility(bEnabled)
```

<a id="sym-1323002"></a>

## USphereComponent::USphereComponent

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 16 · function

```
USphereComponent::USphereComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–23

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SphereRadius значение 32.0f
20 Записывает в ShapeColor значение FColor(255, 0, 0, 255)
22 Записывает в bUseEditorCompositing значение true
```

<a id="sym-1323003"></a>

## USphereComponent::CalcBounds

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 25 · function

```
FBoxSphereBounds USphereComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 25–28

```
27 Возвращает FBoxSphereBounds( FVector::ZeroVector, FVector(SphereRadius), SphereRadius ).TransformBy(LocalToWorld)
```

<a id="sym-1323004"></a>

## USphereComponent::CalcBoundingCylinder

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 30 · function

```
void USphereComponent::CalcBoundingCylinder(float & CylinderRadius,float & CylinderHalfHeight) const
```

AST · строки 30–34

```
32 Записывает в CylinderRadius значение SphereRadius * GetComponentTransform().GetMaximumAxisScale()
33 Записывает в CylinderHalfHeight значение CylinderRadius
```

<a id="sym-1323005"></a>

## InvalidateOrUpdateSphereBodySetup

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 37 · function

```
bool InvalidateOrUpdateSphereBodySetup(BodySetupType & ShapeBodySetup,bool bUseArchetypeBodySetup,float SphereRadius)
```

AST · строки 37–66

```
39 Вызывает check((bUseArchetypeBodySetup && UpdateBodySetupAction == EShapeBodySetupHelper::InvalidateSharingIfStale) || (!bUseArchetypeBodySetup && UpdateBodySetupAction == EShapeBodySetupHelper::UpdateBodySetup) )
40 Вызывает check(ShapeBodySetup->AggGeom.SphereElems.Num() == 1)
41 Объявляет — FKSphereElem* SphereElem = ShapeBodySetup->AggGeom.SphereElems.GetData();
44 Объявляет — float Radius = SphereRadius;
45 Если (Radius < UE_KINDA_SMALL_NUMBER)
47   Записывает в Radius значение 0.1f
50 Если (UpdateBodySetupAction == EShapeBodySetupHelper::UpdateBodySetup)
53   Записывает в SphereElem->Center значение FVector::ZeroVector
54   Записывает в SphereElem->Radius значение Radius
56 Иначе
58   Если (SphereElem->Radius != Radius)
60     Записывает в ShapeBodySetup значение nullptr
61     Записывает в bUseArchetypeBodySetup значение false
65 Возвращает bUseArchetypeBodySetup
```

<a id="sym-1323006"></a>

## USphereComponent::UpdateBodySetup

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 68 · function

```
void USphereComponent::UpdateBodySetup()
```

AST · строки 68–81

```
70 Если (PrepareSharedBodySetup<USphereComponent>())
72   Записывает в bUseArchetypeBodySetup значение InvalidateOrUpdateSphereBodySetup<EShapeBodySetupHelper::InvalidateSharingIfStale>(ShapeBodySetup, bUseArchetypeBodySetup, SphereRadius)
75 Вызывает CreateShapeBodySetupIfNeeded<FKSphereElem>()
77 Если (!bUseArchetypeBodySetup)
79   Вызывает InvalidateOrUpdateSphereBodySetup<EShapeBodySetupHelper::UpdateBodySetup>(ShapeBodySetup, bUseArchetypeBodySetup, SphereRadius)
```

<a id="sym-1323007"></a>

## USphereComponent::SetSphereRadius

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 83 · function

```
void USphereComponent::SetSphereRadius(float InSphereRadius,bool bUpdateOverlaps)
```

AST · строки 83–100

```
85 Записывает в SphereRadius значение InSphereRadius
86 Вызывает UpdateBounds()
87 Вызывает UpdateBodySetup()
88 Вызывает MarkRenderStateDirty()
90 Если (bPhysicsStateCreated)
93   Вызывает BodyInstance.UpdateBodyScale(GetComponentTransform().GetScale3D(), true)
95   Если ( bUpdateOverlaps && IsCollisionEnabled() && GetOwner() )
97     Вызывает UpdateOverlaps()
```

<a id="sym-1323008"></a>

## USphereComponent::IsZeroExtent

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 102 · function

```
bool USphereComponent::IsZeroExtent() const
```

AST · строки 102–105

```
104 Возвращает SphereRadius == 0.f
```

<a id="sym-1323009"></a>

## USphereComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 108 · function

```
FPrimitiveSceneProxy * USphereComponent::CreateSceneProxy()
```

AST · строки 108–198

```
111 Операция — class FSphereSceneProxy final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } /** Initialization constructor. */ FSphereSceneProxy(const USphereComponent* InComponent) : FPrimitiveSceneProxy(InComponent) , bDrawOnlyIfSelected( InComponent->bDrawOnlyIfSelected ) , SphereColor(InComponent->ShapeColor) , SphereRadius(InComponent->SphereRadius) , LineThickness(InComponent->LineThickness) { bWillEverBeLit = false; } // FPrimitiveSceneProxy interface. virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER( STAT_SphereSceneProxy_GetDynamicMeshElements ); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex); const FMatrix& LocalToWorld = GetLocalToWorld(); const FLinearColor DrawSphereColor = GetViewSelectionColor(SphereColor, *View, IsSelected(), IsHovered(), false, IsIndividuallySelected() ); // Taking into account the min and maximum drawing distance const float DistanceSqr = (View->ViewMatrices.GetViewOrigin() - LocalToWorld.GetOrigin()).SizeSquared(); if (DistanceSqr < FMath::Square(GetMinDrawDistance()) || DistanceSqr > FMath::Square(GetMaxDrawDistance()) ) { continue; } float AbsScaleX = LocalToWorld.GetScaledAxis(EAxis::X).Size(); float AbsScaleY = LocalToWorld.GetScaledAxis(EAxis::Y).Size(); float AbsScaleZ = LocalToWorld.GetScaledAxis(EAxis::Z).Size(); float MinAbsScale = FMath::Min3(AbsScaleX, AbsScaleY, AbsScaleZ); FVector ScaledX = LocalToWorld.GetUnitAxis(EAxis::X) * MinAbsScale; FVector ScaledY = LocalToWorld.GetUnitAxis(EAxis::Y) * MinAbsScale; FVector ScaledZ = LocalToWorld.GetUnitAxis(EAxis::Z) * MinAbsScale; const int32 SphereSides = FMath::Clamp<int32>(SphereRadius / 4.f, 16, 64); DrawCircle(PDI, LocalToWorld.GetOrigin(), ScaledX, ScaledY, DrawSphereColor, SphereRadius, SphereSides, SDPG_World, LineThickness); DrawCircle(PDI, LocalToWorld.GetOrigin(), ScaledX, ScaledZ, DrawSphereColor, SphereRadius, SphereSides, SDPG_World, LineThickness); DrawCircle(PDI, LocalToWorld.GetOrigin(), ScaledY, ScaledZ, DrawSphereColor, SphereRadius, SphereSides, SDPG_World, LineThickness); } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { const bool bVisibleForSelection = !bDrawOnlyIfSelected || IsSelected(); const bool bVisibleForShowFlags = true; // @TODO // Should we draw this because collision drawing is enabled, and we have collision const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled(); FPrimitiveViewRelevance Result; Result.bDrawRelevance = (IsShown(View) && bVisibleForSelection && bVisibleForShowFlags) || bShowForCollision; Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint( void ) const override { return( sizeof( *this ) + GetAllocatedSize() ); } uint32 GetAllocatedSize( void ) const { return( FPrimitiveSceneProxy::GetAllocatedSize() ); } private: const uint32 bDrawOnlyIfSelected:1; const FColor SphereColor; const float SphereRadius; const float LineThickness; }
197 Возвращает new FSphereSceneProxy( this )
```

<a id="sym-1323010"></a>

## USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 114 · function

```
SIZE_T USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetTypeHash() const
```

AST · строки 114–118

```
116 Объявляет — static size_t UniquePointer;
117 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1323011"></a>

## USphereComponent::CreateSceneProxy::FSphereSceneProxy::FSphereSceneProxy

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 121 · function

```
USphereComponent::CreateSceneProxy::FSphereSceneProxy::FSphereSceneProxy(const USphereComponent * InComponent)
```

AST · строки 121–129

```
122 Инициализирует — : FPrimitiveSceneProxy(InComponent) , bDrawOnlyIfSelected( InComponent->bDrawOnlyIfSelected ) , SphereColor(InComponent->ShapeColor) , SphereRadius(InComponent->SphereRadius) , LineThickness(InComponent->LineThickness)
128 Записывает в bWillEverBeLit значение false
```

<a id="sym-1323012"></a>

## USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 133 · function

```
void USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 133–169

```
135 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_SphereSceneProxy_GetDynamicMeshElements )
137 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
139   Если (VisibilityMap & (1 << ViewIndex))
141     Объявляет — const FSceneView* View = Views[ViewIndex];
142     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
144     Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
145     Объявляет — const FLinearColor DrawSphereColor = GetViewSelectionColor(SphereColor, *View, IsSelected(), IsHovered(), false, IsIndividuallySelected() );
148     Объявляет — const float DistanceSqr = (View->ViewMatrices.GetViewOrigin() - LocalToWorld.GetOrigin()).SizeSquared();
149     Если (DistanceSqr < FMath::Square(GetMinDrawDistance()) || DistanceSqr > FMath::Square(GetMaxDrawDistance()) )
151       Переходит к следующей итерации — continue;
154     Объявляет — float AbsScaleX = LocalToWorld.GetScaledAxis(EAxis::X).Size();
155     Объявляет — float AbsScaleY = LocalToWorld.GetScaledAxis(EAxis::Y).Size();
156     Объявляет — float AbsScaleZ = LocalToWorld.GetScaledAxis(EAxis::Z).Size();
157     Объявляет — float MinAbsScale = FMath::Min3(AbsScaleX, AbsScaleY, AbsScaleZ);
159     Объявляет — FVector ScaledX = LocalToWorld.GetUnitAxis(EAxis::X) * MinAbsScale;
160     Объявляет — FVector ScaledY = LocalToWorld.GetUnitAxis(EAxis::Y) * MinAbsScale;
161     Объявляет — FVector ScaledZ = LocalToWorld.GetUnitAxis(EAxis::Z) * MinAbsScale;
163     Объявляет — const int32 SphereSides = FMath::Clamp<int32>(SphereRadius / 4.f, 16, 64);
164     Вызывает DrawCircle(PDI, LocalToWorld.GetOrigin(), ScaledX, ScaledY, DrawSphereColor, SphereRadius, SphereSides, SDPG_World, LineThickness)
165     Вызывает DrawCircle(PDI, LocalToWorld.GetOrigin(), ScaledX, ScaledZ, DrawSphereColor, SphereRadius, SphereSides, SDPG_World, LineThickness)
166     Вызывает DrawCircle(PDI, LocalToWorld.GetOrigin(), ScaledY, ScaledZ, DrawSphereColor, SphereRadius, SphereSides, SDPG_World, LineThickness)
```

<a id="sym-1323013"></a>

## USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 171 · function

```
FPrimitiveViewRelevance USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 171–185

```
173 Объявляет — const bool bVisibleForSelection = !bDrawOnlyIfSelected || IsSelected();
174 Объявляет — const bool bVisibleForShowFlags = true;
177 Объявляет — const bool bShowForCollision = View->Family->EngineShowFlags.Collision && IsCollisionEnabled();
179 Объявляет — FPrimitiveViewRelevance Result;
180 Записывает в Result.bDrawRelevance значение (IsShown(View) && bVisibleForSelection && bVisibleForShowFlags) || bShowForCollision
181 Записывает в Result.bDynamicRelevance значение true
182 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
183 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
184 Возвращает Result
```

<a id="sym-1323014"></a>

## USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 187 · function

```
uint32 USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 187–187

```
187 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1323015"></a>

## USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 188 · function

```
uint32 USphereComponent::CreateSceneProxy::FSphereSceneProxy::GetAllocatedSize(void) const
```

AST · строки 188–188

```
188 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-1323016"></a>

## USphereComponent::GetCollisionShape

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 201 · function

```
FCollisionShape USphereComponent::GetCollisionShape(float Inflation) const
```

AST · строки 201–205

```
203 Объявляет — const float Radius = GetScaledSphereRadius();
204 Возвращает FCollisionShape::MakeSphere(Radius).Inflate(Inflation)
```

<a id="sym-1323017"></a>

## USphereComponent::AreSymmetricRotations

Source/Runtime/Engine/Private/Components/SphereComponent.cpp, строка 207 · function

```
bool USphereComponent::AreSymmetricRotations(const FQuat & A,const FQuat & B,const FVector & Scale3D) const
```

AST · строки 207–212

```
211 Возвращает Scale3D.GetAbs().AllComponentsEqual() || A.Equals(B)
```

<a id="sym-1323018"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSplineComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1323019"></a>

## UE::SplineComponent::GetEffectiveLastAuthority

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 121 · function

```
ELastAuthority UE::SplineComponent::GetEffectiveLastAuthority(const ELastAuthority InLastAuthority)
```

AST · строки 121–131

```
123 Объявляет — ELastAuthority UseLastAuthority = InLastAuthority;
124 Выбор ветви — switch (GForceLastAuthority)
126   Ветка 1
126     Записывает в UseLastAuthority значение ELastAuthority::SplineCurves
126     Выходит из ближайшего цикла или switch — break;
127   Ветка 2
127     Записывает в UseLastAuthority значение ELastAuthority::Spline
127     Выходит из ближайшего цикла или switch — break;
128   Ветка default
128     Выходит из ближайшего цикла или switch — break;
130 Возвращает UseLastAuthority
```

<a id="sym-1323020"></a>

## UE::SplineComponent::ShouldUseSplineCurvesStatic

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 133 · function

```
bool UE::SplineComponent::ShouldUseSplineCurvesStatic()
```

AST · строки 133–136

```
135 Возвращает GUseSplineCurves || FSpline::GetDefaultImplementation() != UE::Spline::ESplineType::Tangent
```

<a id="sym-1323021"></a>

## USplineMetadata::USplineMetadata

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 140 · function

```
USplineMetadata::USplineMetadata(const FObjectInitializer & ObjectInitializer)
```

AST · строки 140–143

```
141 Инициализирует — : Super(ObjectInitializer)
142 Пустое тело функции.
```

<a id="sym-1323022"></a>

## USplineComponent::Validate

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 145 · function

```
bool USplineComponent::Validate() const
```

AST · строки 145–311

```
147 Если (Spline.GetCurrentImplementation() != UE::Spline::ESplineType::Tangent)
150   Возвращает true
153 Объявляет — const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
154 Если (!ensureAlways(TangentSpline))
157   Возвращает false
160 Объявляет — auto StringifySplinePointType = [](const ESplinePointType::Type InSplinePointType) { switch (InSplinePointType) { case ESplinePointType::Linear: return TEXT("Linear"); case ESplinePointType::Curve: return TEXT("Curve"); case ESplinePointType::Constant: return TEXT("Constant"); case ESplinePointType::CurveClamped: return TEXT("CurveClamped"); case ESplinePointType::CurveCustomTangent: return TEXT("CurveCustomTangent"); default: return TEXT("Unknown"); } };
173 Объявляет — bool bValid = true;
175 Объявляет — const int32 NumSplineCurvesPoints = WarninglessSplineCurves().Position.Points.Num();
176 Объявляет — const int32 NumSplinePoints = TangentSpline->GetNumberOfPoints();
177 Объявляет — const int32 NumPoints = FMath::Min(NumSplinePoints, NumSplineCurvesPoints);
179 Вызывает UE_LOGF(LogSplineComponent, Display, "Validating SplineComponent (%ls) - Authority: %ls", *GetPathName(), ShouldUseSplineCurves() ? TEXT("FSplineCurves") : TEXT("FSpline"))
181 Если (NumSplineCurvesPoints != NumSplinePoints)
183   Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent number of points (%d vs %d)!", NumSplineCurvesPoints, NumSplinePoints)
184   Записывает в bValid значение false
187 Объявляет — auto IsNearlyEqual = [](const double& A, const double& B, float RelTol, float AbsTol) { const float Tolerance = FMath::Max(AbsTol, RelTol * FMath::Max(FMath::Abs(A), FMath::Abs(B))); return FMath::IsNearlyEqual(A, B, Tolerance); };
193 Объявляет — const float SplineCurvesLength = WarninglessSplineCurves().GetSplineLength();
194 Объявляет — const float SplineLength = TangentSpline->GetDistanceAtParameter(TangentSpline->GetParameterSpace().Max);
195 Если (!IsNearlyEqual(SplineCurvesLength, SplineLength, UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER))
197   Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent spline lengths (%f vs %f)!", SplineCurvesLength, SplineLength)
198   Вызывает UE_LOGF(LogSplineComponent, Display, "Scale: %ls", *GetComponentTransform().GetScale3D().ToCompactString())
200   Записывает в bValid значение false
202 Вызывает UE_LOGF(LogSplineComponent, Display, "Spline lengths: (%f vs %f)", SplineCurvesLength, SplineLength)
204 Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
206   Объявляет — const auto& SplineCurvesPositionPoint = WarninglessSplineCurves().Position.Points[Idx];
207   Объявляет — const auto& SplineCurvesRotationPoint = WarninglessSplineCurves().Rotation.Points[Idx];
208   Объявляет — const auto& SplineCurvesScalePoint = WarninglessSplineCurves().Scale.Points[Idx];
210   Объявляет — const float SplineCurvesParameter = SplineCurvesPositionPoint.InVal;
211   Объявляет — const float SplineParameter = TangentSpline->GetParameterAtIndex(Idx);
212   Если (!IsNearlyEqual(SplineCurvesParameter, SplineParameter, UE_SMALL_NUMBER, UE_SMALL_NUMBER))
214     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent knot (%f vs %f) at index %d!", SplineCurvesParameter, SplineParameter, Idx )
215     Записывает в bValid значение false
218   Объявляет — const ESplinePointType::Type SplineCurvesPointType = ConvertInterpCurveModeToSplinePointType(SplineCurvesPositionPoint.InterpMode);
219   Объявляет — const ESplinePointType::Type SplinePointType = ConvertInterpCurveModeToSplinePointType(TangentSpline->GetSplinePointType(Idx));
220   Если (SplineCurvesPointType != SplinePointType)
222     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent point type (%ls vs %ls) at index %d!", StringifySplinePointType(SplineCurvesPointType), StringifySplinePointType(SplinePointType), Idx )
223     Записывает в bValid значение false
226   Объявляет — const FVector SplineCurvesPosition = SplineCurvesPositionPoint.OutVal;
227   Объявляет — const FVector SplinePosition = TangentSpline->GetLocation(Idx);
228   Если (!SplineCurvesPosition.Equals(SplinePosition))
230     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent position (%ls vs %ls) at index %d!", *SplineCurvesPosition.ToCompactString(), *SplinePosition.ToCompactString(), Idx )
231     Записывает в bValid значение false
234   Объявляет — const FVector SplineCurvesInTangent = SplineCurvesPositionPoint.ArriveTangent;
235   Объявляет — const FVector SplineInTangent = TangentSpline->GetInTangent(Idx);
236   Если (!SplineCurvesInTangent.Equals(SplineInTangent))
238     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent arrive tangent (%ls vs %ls) at index %d!", *SplineCurvesInTangent.ToCompactString(), *SplineInTangent.ToCompactString(), Idx )
239     Вызывает UE_LOGF(LogSplineComponent, Display, "Point types: %ls and %ls", StringifySplinePointType(SplineCurvesPointType), StringifySplinePointType(SplinePointType))
241     Объявляет — bool bWasValid = bValid;
242     Записывает в bValid значение false
244     Если (SplineCurvesPointType == ESplinePointType::CurveClamped && UE::SplineComponent::GIgnoreCurveClampedPointTangentsForValidation)
246       Записывает в bValid значение bWasValid
247       Вызывает UE_LOGF(LogSplineComponent, Display, "Ignoring inconsistent arrive tangent for CurveClamped point.")
250     Если (!IsClosedLoop() && Idx == 0 /* && UE::SplineComponent::GIgnoreEndpointInTangentMismatchForValidation */)
252       Записывает в bValid значение bWasValid
253       Вызывает UE_LOGF(LogSplineComponent, Display, "Ignoring inconsistent arrive tangent for first point on open spline.")
257   Объявляет — const FVector SplineCurvesOutTangent = SplineCurvesPositionPoint.LeaveTangent;
258   Объявляет — const FVector SplineOutTangent = TangentSpline->GetOutTangent(Idx);
259   Если (!SplineCurvesOutTangent.Equals(SplineOutTangent))
261     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent leave tangent (%ls vs %ls) at index %d!", *SplineCurvesOutTangent.ToCompactString(), *SplineOutTangent.ToCompactString(), Idx )
262     Вызывает UE_LOGF(LogSplineComponent, Display, "Point types: %ls and %ls", StringifySplinePointType(SplineCurvesPointType), StringifySplinePointType(SplinePointType))
264     Объявляет — bool bWasValid = bValid;
265     Записывает в bValid значение false
267     Если (SplineCurvesPointType == ESplinePointType::CurveClamped && UE::SplineComponent::GIgnoreCurveClampedPointTangentsForValidation)
269       Записывает в bValid значение bWasValid
270       Вызывает UE_LOGF(LogSplineComponent, Display, "Ignoring inconsistent leave tangent for CurveClamped point.")
273     Если (!IsClosedLoop() && Idx == GetNumberOfSplinePoints() - 1 /* && UE::SplineComponent::GIgnoreEndpointOutTangentMismatchForValidation */)
275       Записывает в bValid значение bWasValid
276       Вызывает UE_LOGF(LogSplineComponent, Display, "Ignoring inconsistent leave tangent for last point on open spline.")
280   Объявляет — const float SplineCurvesParam = SplineCurvesPositionPoint.InVal;
281   Объявляет — const float SplineParam = TangentSpline->GetParameterAtIndex(Idx);
282   Если (!FMath::IsNearlyEqual(SplineCurvesParam, SplineParam))
284     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent parameter (%f vs %f) at index %d!", SplineCurvesParam, SplineParam, Idx )
285     Записывает в bValid значение false
288   Объявляет — const FQuat SplineCurvesRotation = SplineCurvesRotationPoint.OutVal;
289   Объявляет — const FQuat SplineRotation = TangentSpline->GetRotation(Idx);
290   Если (!SplineCurvesRotation.Equals(SplineRotation))
292     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent rotation (%ls vs %ls) at index %d!", *SplineCurvesRotation.ToString(), *SplineRotation.ToString(), Idx )
293     Записывает в bValid значение false
296   Объявляет — const FVector SplineCurvesScale = SplineCurvesScalePoint.OutVal;
297   Объявляет — const FVector SplineScale = TangentSpline->GetScale(Idx);
298   Если (!SplineCurvesScale.Equals(SplineScale))
300     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent scale (%ls vs %ls) at index %d!", *SplineCurvesScale.ToCompactString(), *SplineScale.ToCompactString(), Idx )
301     Записывает в bValid значение false
305 Если (UE::SplineComponent::GFailedValidationEnsures)
307   Вызывает ensureAlways(bValid)
310 Возвращает bValid
```

<a id="sym-1323023"></a>

## USplineComponent::Validate::__anon64ba132b0102

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 161 · function

```
USplineComponent::Validate::__anon64ba132b0102(const ESplinePointType::Type InSplinePointType)
```

Лямбда AST · строки 161–171

```
160 Захват лямбды — []
162 Выбор ветви — switch (InSplinePointType)
164   Ветка ESplinePointType::Linear
164     Возвращает TEXT("Linear")
165   Ветка ESplinePointType::Curve
165     Возвращает TEXT("Curve")
166   Ветка ESplinePointType::Constant
166     Возвращает TEXT("Constant")
167   Ветка ESplinePointType::CurveClamped
167     Возвращает TEXT("CurveClamped")
168   Ветка ESplinePointType::CurveCustomTangent
168     Возвращает TEXT("CurveCustomTangent")
169   Ветка default
169     Возвращает TEXT("Unknown")
```

<a id="sym-1323024"></a>

## USplineComponent::Validate::__anon64ba132b0202

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 188 · function

```
USplineComponent::Validate::__anon64ba132b0202(const double& A, const double& B, float RelTol, float AbsTol)
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — []
189 Объявляет — const float Tolerance = FMath::Max(AbsTol, RelTol * FMath::Max(FMath::Abs(A), FMath::Abs(B)));
190 Возвращает FMath::IsNearlyEqual(A, B, Tolerance)
```

<a id="sym-1323025"></a>

## USplineComponent::GetSplinePropertyName

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 313 · function

```
FName USplineComponent::GetSplinePropertyName()
```

AST с фрагментами · строки 313–325

```
315 Если (UE::SplineComponent::ShouldUseSplineCurvesStatic())
317   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(USplineComponent, SplineCurves);
319   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
321 Иначе
323   Возвращает GET_MEMBER_NAME_CHECKED(USplineComponent, Spline)
```

<a id="sym-1323026"></a>

## USplineComponent::GetSplinePropertyNames

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 327 · function

```
TSet<FName> USplineComponent::GetSplinePropertyNames()
```

AST с фрагментами · строки 327–332

```
329 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return {GET_MEMBER_NAME_CHECKED(USplineComponent, SplineCurves), GET_MEMBER_NAME_CHECKED(USplineComponent, Spline)};
331 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1323027"></a>

## USplineComponent::USplineComponent

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 334 · function

```
USplineComponent::USplineComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 334–383

```
335 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bAllowSplineEditingPerInstance_DEPRECATED(true) #endif , ReparamStepsPerSegment(10) , Duration(1.0f) , bStationaryEndpoints(false) , bSplineHasBeenEdited(false) , bModifiedByConstructionScript(false) , bInputSplinePointsToConstructionScript(false) , bDrawDebug(true) , bClosedLoop(false) , DefaultUpVector(FVector::UpVector) #if WITH_EDITORONLY_DATA , EditorUnselectedSplineSegmentColor(FStyleColors::White.GetSpecifiedColor()) , EditorSelectedSplineSegmentColor(FStyleColors::AccentOrange.GetSpecifiedColor()) , EditorTangentColor(FLinearColor(0.718f, 0.589f, 0.921f)) , bAllowDiscontinuousSpline(false) , bAdjustTangentsOnSnap(true) , bShouldVisualizeScale(false) , ScaleVisualizationWidth(30.0f)
358 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
359 Вызывает SetGenerateOverlapEvents(false)
361 Вызывает SetDefaultSpline()
363 Ветка препроцессора — #if WITH_EDITORONLY_DATA
364   Если (GEngine)
366     Записывает в EditorSelectedSplineSegmentColor значение GEngine->GetSelectionOutlineColor()
370 Вызывает UpdateSpline()
372 Ветка препроцессора — #if WITH_EDITORONLY_DATA
374   Записывает в SplineInfo_DEPRECATED значение WarninglessSplineCurves().Position
375   Записывает в SplineRotInfo_DEPRECATED значение WarninglessSplineCurves().Rotation
376   Записывает в SplineScaleInfo_DEPRECATED значение WarninglessSplineCurves().Scale
377   Записывает в SplineReparamTable_DEPRECATED значение WarninglessSplineCurves().ReparamTable
381 Записывает в LineMaterial значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/Engine/EngineMaterials/LineSetComponentMaterial.LineSetComponentMaterial")))
382 Записывает в PointMaterial значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/Engine/EngineMaterials/LineSetComponentMaterial.LineSetComponentMaterial")))
```

<a id="sym-1323028"></a>

## USplineComponent::ResetToDefault

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 385 · function

```
void USplineComponent::ResetToDefault()
```

AST · строки 385–412

```
387 Вызывает SetDefaultSpline()
389 Записывает в ReparamStepsPerSegment значение 10
390 Записывает в Duration значение 1.0f
391 Записывает в bStationaryEndpoints значение false
392 Записывает в bSplineHasBeenEdited значение false
393 Записывает в bModifiedByConstructionScript значение false
394 Записывает в bInputSplinePointsToConstructionScript значение false
395 Записывает в bDrawDebug значение true
396 Записывает в bClosedLoop значение false
397 Записывает в DefaultUpVector значение FVector::UpVector
398 Ветка препроцессора — #if WITH_EDITORONLY_DATA
399   Записывает в bAllowSplineEditingPerInstance_DEPRECATED значение true
400   Записывает в EditorUnselectedSplineSegmentColor значение FStyleColors::White.GetSpecifiedColor()
401   Записывает в EditorSelectedSplineSegmentColor значение FStyleColors::AccentOrange.GetSpecifiedColor()
402   Записывает в EditorTangentColor значение FLinearColor(0.718f, 0.589f, 0.921f)
403   Записывает в bAllowDiscontinuousSpline значение false
404   Записывает в bShouldVisualizeScale значение false
405   Записывает в ScaleVisualizationWidth значение 30.0f
408 Если (UE::SplineComponent::GValidateOnChange)
410   Вызывает Validate()
```

<a id="sym-1323029"></a>

## USplineComponent::CanResetToDefault

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 414 · function

```
bool USplineComponent::CanResetToDefault() const
```

AST · строки 414–417

```
416 Возвращает Spline != CastChecked<USplineComponent>(GetArchetype())->Spline
```

<a id="sym-1323030"></a>

## USplineComponent::GetDefaultSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 419 · function

```
FSpline USplineComponent::GetDefaultSpline()
```

AST · строки 419–422

```
421 Возвращает StaticClass()->GetDefaultObject<USplineComponent>()->Spline
```

<a id="sym-1323031"></a>

## USplineComponent::SetDefaultSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 424 · function

```
void USplineComponent::SetDefaultSpline()
```

AST · строки 424–465

```
426 Если (UE::SplineComponent::GUseSplineCurves)
428   Записывает в Spline значение FSpline(UE::Spline::ESplineType::Unimplemented)
430 Иначе
432   Записывает в Spline значение FSpline(UE::Spline::ESplineType::Tangent)
435 Объявляет — const FVector StartPoint(0.0, 0.0, 0.0);
436 Объявляет — const FVector EndPoint(100.0, 0.0, 0.0);
437 Объявляет — constexpr float StartParam = 0.f;
438 Объявляет — constexpr float EndParam = 1.f;
440 Вызывает WarninglessSplineCurves().Position.Points.Reset(10)
441 Вызывает WarninglessSplineCurves().Rotation.Points.Reset(10)
442 Вызывает WarninglessSplineCurves().Scale.Points.Reset(10)
444 Вызывает WarninglessSplineCurves().Position.Points.Emplace(StartParam, StartPoint, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
445 Вызывает WarninglessSplineCurves().Rotation.Points.Emplace(StartParam, FQuat::Identity, FQuat::Identity, FQuat::Identity, CIM_CurveAuto)
446 Вызывает WarninglessSplineCurves().Scale.Points.Emplace(StartParam, FVector(1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
448 Вызывает WarninglessSplineCurves().Position.Points.Emplace(EndParam, EndPoint, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
449 Вызывает WarninglessSplineCurves().Rotation.Points.Emplace(EndParam, FQuat::Identity, FQuat::Identity, FQuat::Identity, CIM_CurveAuto)
450 Вызывает WarninglessSplineCurves().Scale.Points.Emplace(EndParam, FVector(1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
452 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
454   Вызывает TangentSpline->Reset()
455   Вызывает TangentSpline->AddPoint(FSplinePoint(StartParam, StartPoint))
456   Вызывает TangentSpline->AddPoint(FSplinePoint(EndParam, EndPoint))
459 Вызывает OnSplineChanged.Broadcast()
461 Если (UE::SplineComponent::GValidateOnChange)
463   Вызывает Validate()
```

<a id="sym-1323032"></a>

## USplineComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 467 · function

```
void USplineComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 467–474

```
469 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
473 Вызывает DISABLE_ALL_CLASS_REPLICATED_PROPERTIES(USplineComponent, EFieldIteratorFlags::ExcludeSuper)
```

<a id="sym-1323033"></a>

## ConvertSplinePointTypeToInterpCurveMode

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 476 · function

```
EInterpCurveMode ConvertSplinePointTypeToInterpCurveMode(ESplinePointType::Type SplinePointType)
```

AST · строки 476–488

```
478 Выбор ветви — switch (SplinePointType)
480   Ветка ESplinePointType::Linear
480     Возвращает CIM_Linear
481   Ветка ESplinePointType::Curve
481     Возвращает CIM_CurveAuto
482   Ветка ESplinePointType::Constant
482     Возвращает CIM_Constant
483   Ветка ESplinePointType::CurveCustomTangent
483     Возвращает CIM_CurveUser
484   Ветка ESplinePointType::CurveClamped
484     Возвращает CIM_CurveAutoClamped
486   Ветка default
486     Возвращает CIM_Unknown
```

<a id="sym-1323034"></a>

## ConvertInterpCurveModeToSplinePointType

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 490 · function

```
ESplinePointType::Type ConvertInterpCurveModeToSplinePointType(EInterpCurveMode InterpCurveMode)
```

AST · строки 490–502

```
492 Выбор ветви — switch (InterpCurveMode)
494   Ветка CIM_Linear
494     Возвращает ESplinePointType::Linear
495   Ветка CIM_CurveAuto
495     Возвращает ESplinePointType::Curve
496   Ветка CIM_Constant
496     Возвращает ESplinePointType::Constant
497   Ветка CIM_CurveUser
497     Возвращает ESplinePointType::CurveCustomTangent
498   Ветка CIM_CurveAutoClamped
498     Возвращает ESplinePointType::CurveClamped
500   Ветка default
500     Возвращает ESplinePointType::Constant
```

<a id="sym-1323035"></a>

## USplineComponent::Serialize

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 504 · function

```
void USplineComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 504–670

```
506 Если (Ar.IsSaving())
508   Записывает в LastAuthority значение ShouldUseSplineCurves() ? ELastAuthority::SplineCurves : ELastAuthority::Spline
511 Вызывает Super::Serialize(Ar)
513 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
514 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
516 Ветка препроцессора — #if WITH_EDITORONLY_DATA
517   Если (Ar.IsLoading())
520     Если (Ar.CustomVer(FEditorObjectVersion::GUID) < FEditorObjectVersion::SplineComponentCurvesInStruct)
522       Записывает в WarninglessSplineCurves().Position значение SplineInfo_DEPRECATED
523       Записывает в WarninglessSplineCurves().Rotation значение SplineRotInfo_DEPRECATED
524       Записывает в WarninglessSplineCurves().Scale значение SplineScaleInfo_DEPRECATED
525       Записывает в WarninglessSplineCurves().ReparamTable значение SplineReparamTable_DEPRECATED
529     Объявляет — bool bHasSynchronized = false;
531     Ветка препроцессора — #if WITH_EDITOR
534       Если (Spline.GetPreviousImplementation() == UE::Spline::ESplineType::Unimplemented && !UE::SplineComponent::GUseSplineCurves)
536         Записывает в Spline значение WarninglessSplineCurves()
537         Записывает в bHasSynchronized значение true
541     Объявляет — auto Synchronize = [this, &bHasSynchronized]() -> void { switch (UE::SplineComponent::GetEffectiveLastAuthority(LastAuthority)) { case ELastAuthority::Unset: // Intentional fallthrough - at the time this property was added, the authority had been Spline for some time. case ELastAuthority::Spline: UE_LOGF(LogSplineComponent, Display, "Populating SplineCurves from Spline...") WarninglessSplineCurves() = FSplineCurves::FromSplineInterface(Spline); break; case ELastAuthority::SplineCurves: UE_LOGF(LogSplineComponent, Display, "Populating Spline from SplineCurves...") SetSpline(WarninglessSplineCurves()); break; } UpdateSpline(); bHasSynchronized = true; };
564     Если (!bHasSynchronized && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SplineComponentReparameterizeOnLoad)
567       Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
569         Объявляет — const int32 NumTangentSplinePoints = TangentSpline->GetNumberOfPoints();
570         Объявляет — const int32 NumSplineCurvesPoints = WarninglessSplineCurves().Position.Points.Num();
572         Если (NumTangentSplinePoints != NumSplineCurvesPoints)
574           Вызывает UE_LOGF(LogSplineComponent, Display, "Mismatched number of spline points, uniformly parameterizing TangentSpline.")
575           Вызывает UE_LOGF(LogSplineComponent, Display, "Path: %ls", *GetPathName())
577           Вызывает TangentSpline->Reparameterize(UE::Geometry::Spline::EParameterizationPolicy::Uniform)
579         Иначе
581           Объявляет — TArray<float> SplineCurvesParameters;
583           Цикл — for (int32 SplineCurvesIdx = 0; SplineCurvesIdx < NumSplineCurvesPoints; ++SplineCurvesIdx)
585             Вызывает SplineCurvesParameters.Add(WarninglessSplineCurves().Position.Points[SplineCurvesIdx].InVal)
588           Вызывает TangentSpline->SetParameters(SplineCurvesParameters)
591           Объявляет — FTangentSpline::FUpdateSplineParams Params{bClosedLoop, bStationaryEndpoints, ReparamStepsPerSegment, bLoopPositionOverride, LoopPosition, GetComponentTransform().GetScale3D()};
592           Вызывает TangentSpline->UpdateSpline(Params)
597     Если (!bHasSynchronized && UE::SplineComponent::GSynchronizeOnLoad && Spline.GetCurrentImplementation() == UE::Spline::ESplineType::Tangent && !Validate())
602       Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent SplineComponent (%ls) at load time!", *GetPathName())
604       Вызывает Synchronize()
607       Если (!Validate())
609         Вызывает UE_LOGF(LogSplineComponent, Warning, "Internally inconsistent SplineComponent (%ls) after synchronization on load!", *GetPathName())
611       Иначе
613         Вызывает UE_LOGF(LogSplineComponent, Display, "Successfully synchronized SplineComponent (%ls) on load.", *GetPathName())
616     Иначе
616       Если (UE::SplineComponent::GValidateOnLoad && Spline.GetCurrentImplementation() == UE::Spline::ESplineType::Tangent && !Validate())
618         Вызывает UE_LOGF(LogSplineComponent, Warning, "Internally inconsistent spline data at load time!")
623 Если (Ar.IsSaving())
625   Если (UE::SplineComponent::GValidateOnSave && !Validate())
627     Вызывает UE_LOGF(LogSplineComponent, Display, "Internally inconsistent spline data at save time!")
632 Объявляет — const FPackageFileVersion ArchiveUEVersion = Ar.UEVer();
633 Если (ArchiveUEVersion < VER_UE4_INTERPCURVE_SUPPORTS_LOOPING)
635   Объявляет — FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
637   Объявляет — int32 LegacyNumPoints = WarninglessSplineCurves().Position.Points.Num();
640   Если (bClosedLoop && ( GetLocationAtSplinePoint(0, ESplineCoordinateSpace::Local) == GetLocationAtSplinePoint(GetNumberOfSplinePoints() - 1, ESplineCoordinateSpace::Local)))
642     Если (TangentSpline)
644       Вызывает TangentSpline->RemovePoint(TangentSpline->GetNumberOfPoints() - 1)
646     Вызывает WarninglessSplineCurves().Position.Points.RemoveAt(LegacyNumPoints - 1, EAllowShrinking::No)
647     Операция — LegacyNumPoints--
652   Вызывает WarninglessSplineCurves().Rotation.Points.Reset(LegacyNumPoints)
653   Вызывает WarninglessSplineCurves().Scale.Points.Reset(LegacyNumPoints)
654   Цикл — for (int32 Count = 0; Count < LegacyNumPoints; Count++)
656     Вызывает WarninglessSplineCurves().Rotation.Points.Emplace(0.0f, FQuat::Identity, FQuat::Identity, FQuat::Identity, CIM_CurveAuto)
657     Вызывает WarninglessSplineCurves().Scale.Points.Emplace(0.0f, FVector(1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
662   Если (TangentSpline)
664     Вызывает TangentSpline->ResetRotation()
665     Вызывает TangentSpline->ResetScale()
668   Вызывает UpdateSpline()
```

<a id="sym-1323036"></a>

## USplineComponent::Serialize::__anon64ba132b0302

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 542 · function

```
void USplineComponent::Serialize::__anon64ba132b0302()
```

Лямбда AST с фрагментами · строки 542–560

```
541 Захват лямбды — [this, &bHasSynchronized]
543 Выбор ветви — switch (UE::SplineComponent::GetEffectiveLastAuthority(LastAuthority))
545   Ветка ELastAuthority::Unset
546   Ветка ELastAuthority::Spline
547     Вызывает UE_LOGF(LogSplineComponent, Display, "Populating SplineCurves from Spline...")
548     Записывает в WarninglessSplineCurves() значение FSplineCurves::FromSplineInterface(Spline)
549     Выходит из ближайшего цикла или switch — break;
551   Ветка ELastAuthority::SplineCurves
552     Вызывает UE_LOGF(LogSplineComponent, Display, "Populating Spline from SplineCurves...")
553     Вызывает SetSpline(WarninglessSplineCurves())
554     Выходит из ближайшего цикла или switch — break;
557 Вызывает UpdateSpline()
559 Записывает в bHasSynchronized значение true
```

<a id="sym-1323037"></a>

## USplineComponent::PostLoad

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 672 · function

```
void USplineComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 672–675

```
674 Вызывает Super::PostLoad()
```

<a id="sym-1323038"></a>

## USplineComponent::OnRegister

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 677 · function

```
void USplineComponent::OnRegister()
```

AST · строки 677–690

```
679 Вызывает Super::OnRegister()
681 Ветка препроцессора — #if WITH_EDITOR
682   Если (GetWorld() && !GetWorld()->IsGameWorld())
685     Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::UsedInGame);
686     Операция — (void)LineMaterial.LoadSynchronous()
687     Операция — (void)PointMaterial.LoadSynchronous()
```

<a id="sym-1323039"></a>

## FSplineCurves::FromSplineInterface

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 692 · function

```
FSplineCurves FSplineCurves::FromSplineInterface(const FSpline & InProxy)
```

AST · строки 692–731

```
694 Объявляет — FSplineCurves NewCurve;
696 Если (const FTangentSpline* TangentSpline = InProxy.Get<UE::Spline::ESplineType::Tangent>())
698   Записывает в NewCurve.Position значение TangentSpline->GetSplinePointsPosition()
699   Записывает в NewCurve.Rotation значение TangentSpline->GetSplinePointsRotation()
700   Записывает в NewCurve.Scale значение TangentSpline->GetSplinePointsScale()
703   Если (TangentSpline->IsClosedLoop())
705     Объявляет — const int32 NumPoints = NewCurve.Position.Points.Num();
706     Если (NumPoints > 0)
708       Объявляет — const float LastInKey = NewCurve.Position.Points.Last().InVal;
711       Объявляет — const float ClosingParam = TangentSpline->GetParameterAtIndex(NumPoints);
712       Объявляет — const float LoopKeyOffset = ClosingParam - LastInKey;
714       Если (LoopKeyOffset > 0.f)
716         Записывает в NewCurve.Position.bIsLooped значение true
717         Записывает в NewCurve.Position.LoopKeyOffset значение LoopKeyOffset
720         Записывает в NewCurve.Rotation.bIsLooped значение true
721         Записывает в NewCurve.Rotation.LoopKeyOffset значение LoopKeyOffset
722         Записывает в NewCurve.Scale.bIsLooped значение true
723         Записывает в NewCurve.Scale.LoopKeyOffset значение LoopKeyOffset
729 Вызывает NewCurve.UpdateSpline(NewCurve.Position.bIsLooped, false)
730 Возвращает NewCurve
```

<a id="sym-1323040"></a>

## FSplineCurves::UpdateSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 733 · function

```
void FSplineCurves::UpdateSpline(bool bClosedLoop,bool bStationaryEndpoints,int32 ReparamStepsPerSegment,bool bLoopPositionOverride,float LoopPosition,const FVector & Scale3D)
```

AST · строки 733–788

```
735 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSplineCurves::UpdateSpline)
737 Объявляет — const int32 NumPoints = Position.Points.Num();
738 Вызывает check(Rotation.Points.Num() == NumPoints && Scale.Points.Num() == NumPoints)
740 Ветка препроцессора — #if DO_CHECK
742   Цикл — for (int32 Index = 1; Index < NumPoints; Index++)
744     Вызывает ensureAlways(Position.Points[Index - 1].InVal < Position.Points[Index].InVal)
749 Если (bClosedLoop)
751   Объявляет — const float LastKey = Position.Points.Num() > 0 ? Position.Points.Last().InVal : 0.0f;
752   Объявляет — const float LoopKey = bLoopPositionOverride ? LoopPosition : LastKey + 1.0f;
753   Вызывает Position.SetLoopKey(LoopKey)
754   Вызывает Rotation.SetLoopKey(LoopKey)
755   Вызывает Scale.SetLoopKey(LoopKey)
757 Иначе
759   Вызывает Position.ClearLoopKey()
760   Вызывает Rotation.ClearLoopKey()
761   Вызывает Scale.ClearLoopKey()
765 Вызывает Position.AutoSetTangents(0.0f, bStationaryEndpoints)
766 Вызывает Rotation.AutoSetTangents(0.0f, bStationaryEndpoints)
767 Вызывает Scale.AutoSetTangents(0.0f, bStationaryEndpoints)
770 Объявляет — const int32 NumSegments = Position.bIsLooped ? NumPoints : FMath::Max(0, NumPoints - 1);
773 Вызывает ReparamTable.Points.Reset(NumSegments * ReparamStepsPerSegment + 1)
774 Объявляет — float AccumulatedLength = 0.0f;
775 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
777   Цикл — for (int32 Step = 0; Step < ReparamStepsPerSegment; ++Step)
779     Объявляет — const float Param = static_cast<float>(Step) / ReparamStepsPerSegment;
780     Объявляет — const float SegmentLength = (Step == 0) ? 0.0f : GetSegmentLength(SegmentIndex, Param, Position.bIsLooped, Scale3D);
782     Вызывает ReparamTable.Points.Emplace(SegmentLength + AccumulatedLength, SegmentIndex + Param, 0.0f, 0.0f, CIM_Linear)
784   Обновляет AccumulatedLength операцией += с GetSegmentLength(SegmentIndex, 1.0f, Position.bIsLooped, Scale3D)
786 Вызывает ReparamTable.Points.Emplace(AccumulatedLength, static_cast<float>(NumSegments), 0.0f, 0.0f, CIM_Linear)
787 Операция — ++Version
```

<a id="sym-1323041"></a>

## USplineComponent::UpdateSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 790 · function

```
void USplineComponent::UpdateSpline()
```

AST · строки 790–847

```
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USplineComponent::UpdateSpline)
795 Если (UE::SplineComponent::GUseSplineCurves == false && Spline.GetCurrentImplementation() != UE::Spline::ESplineType::Tangent)
797   Записывает в Spline значение WarninglessSplineCurves()
800 Объявляет — FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
802 Объявляет — FTangentSpline::FUpdateSplineParams Params{bClosedLoop, bStationaryEndpoints, ReparamStepsPerSegment, bLoopPositionOverride, LoopPosition, GetComponentTransform().GetScale3D()};
803 Если (UE::SplineComponent::GOnlyUpdateActiveSpline)
805   Если (ShouldUseSplineCurves())
807     Вызывает WarninglessSplineCurves().UpdateSpline(Params.bClosedLoop, Params.bStationaryEndpoints, Params.ReparamStepsPerSegment, Params.bLoopPositionOverride, Params.LoopPosition, Params.Scale3D)
809   Иначе
809     Если (ensureAlways(TangentSpline))
811       Вызывает TangentSpline->UpdateSpline(Params)
814 Иначе
816   Вызывает WarninglessSplineCurves().UpdateSpline(Params.bClosedLoop, Params.bStationaryEndpoints, Params.ReparamStepsPerSegment, Params.bLoopPositionOverride, Params.LoopPosition, Params.Scale3D)
818   Если (TangentSpline)
820     Вызывает TangentSpline->UpdateSpline(Params)
824 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, SplineCurves, this)
825 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, bClosedLoop, this)
826 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, bStationaryEndpoints, this)
827 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, ReparamStepsPerSegment, this)
828 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, bLoopPositionOverride, this)
829 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, LoopPosition, this)
830 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, DefaultUpVector, this)
831 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, bSplineHasBeenEdited, this)
832 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(USplineComponent, bInputSplinePointsToConstructionScript, this)
834 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
835   Если (bDrawDebug)
837     Вызывает MarkRenderStateDirty()
841 Вызывает OnSplineUpdated.Broadcast()
843 Если (UE::SplineComponent::GValidateOnChange)
845   Вызывает Validate()
```

<a id="sym-1323042"></a>

## USplineComponent::SetOverrideConstructionScript

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 849 · function

```
void USplineComponent::SetOverrideConstructionScript(bool bInOverride)
```

Выполняет присваивание bSplineHasBeenEdited из bInOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 849–852

```
851 Записывает в bSplineHasBeenEdited значение bInOverride
```

<a id="sym-1323043"></a>

## FSplineCurves::GetSegmentLength

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 854 · function

```
float FSplineCurves::GetSegmentLength(const int32 Index,const float Param,bool bClosedLoop,const FVector & Scale3D) const
```

AST · строки 854–920

```
856 Объявляет — const int32 NumPoints = Position.Points.Num();
857 Объявляет — const int32 LastPoint = NumPoints - 1;
859 Вызывает check(Index >= 0 && ((bClosedLoop && Index < NumPoints) || (!bClosedLoop && Index < LastPoint)))
860 Вызывает check(Param >= 0.0f && Param <= 1.0f)
868 Операция — struct FLegendreGaussCoefficient { float Abscissa; float Weight; }
874 Объявляет — static const FLegendreGaussCoefficient LegendreGaussCoefficients[] = { { 0.0f, 0.5688889f }, { -0.5384693f, 0.47862867f }, { 0.5384693f, 0.47862867f }, { -0.90617985f, 0.23692688f }, { 0.90617985f, 0.23692688f } };
883 Объявляет — const auto& StartPoint = Position.Points[Index];
884 Объявляет — const auto& EndPoint = Position.Points[Index == LastPoint ? 0 : Index + 1];
886 Объявляет — const auto& P0 = StartPoint.OutVal;
887 Объявляет — const auto& T0 = StartPoint.LeaveTangent;
888 Объявляет — const auto& P1 = EndPoint.OutVal;
889 Объявляет — const auto& T1 = EndPoint.ArriveTangent;
892 Если (StartPoint.InterpMode == CIM_Linear)
894   Возвращает ((P1 - P0) * Scale3D).Size() * Param
896 Иначе
896   Если (StartPoint.InterpMode == CIM_Constant)
899     Возвращает Param == 1.f ? ((P1 - P0) * Scale3D).Size() : 0.0f
903 Объявляет — const FVector Coeff1 = ((P0 - P1) * 2.0f + T0 + T1) * 3.0f;
904 Объявляет — const FVector Coeff2 = (P1 - P0) * 6.0f - T0 * 4.0f - T1 * 2.0f;
905 Объявляет — const FVector Coeff3 = T0;
907 Объявляет — const float HalfParam = Param * 0.5f;
909 Объявляет — float Length = 0.0f;
910 Перебор — for (const auto& LegendreGaussCoefficient : LegendreGaussCoefficients)
913   Объявляет — const float Alpha = HalfParam * (1.0f + LegendreGaussCoefficient.Abscissa);
914   Объявляет — const FVector Derivative = ((Coeff1 * Alpha + Coeff2) * Alpha + Coeff3) * Scale3D;
915   Обновляет Length операцией += с Derivative.Size() * LegendreGaussCoefficient.Weight
917 Обновляет Length операцией *= с HalfParam
919 Возвращает Length
```

<a id="sym-1323044"></a>

## USplineComponent::GetSegmentLength

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 922 · function

```
float USplineComponent::GetSegmentLength(const int32 Index,const float Param) const
```

AST · строки 922–935

```
924 Если (ShouldUseSplineCurves())
926   Возвращает WarninglessSplineCurves().GetSegmentLength(Index, Param, bClosedLoop, GetComponentTransform().GetScale3D())
928 Иначе
928   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
930     Возвращает TangentSpline->GetSegmentLength(Index, Param, GetComponentTransform().GetScale3D())
933 Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
934 Возвращает 0.f
```

<a id="sym-1323045"></a>

## USplineComponent::GetSegmentParamFromLength

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 937 · function

```
float USplineComponent::GetSegmentParamFromLength(const int32 Index,const float Length,const float SegmentLength) const
```

AST · строки 937–1001

```
939 Если (SegmentLength == 0.0f)
941   Возвращает 0.0f
964 Объявляет — int32 NumPoints = 0;
965 Если (ShouldUseSplineCurves())
967   Записывает в NumPoints значение WarninglessSplineCurves().Position.Points.Num()
969 Иначе
969   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
971     Записывает в NumPoints значение TangentSpline->GetNumberOfPoints()
973   Иначе
975     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
976     Возвращает 0.f
979 Объявляет — const int32 LastPoint = NumPoints - 1;
981 Вызывает check(Index >= 0 && ((bClosedLoop && Index < NumPoints) || (!bClosedLoop && Index < LastPoint)))
982 Вызывает check(Length >= 0.0f && Length <= SegmentLength)
984 Объявляет — float Param = Length / SegmentLength;
987 Цикл — for (int32 Iteration = 0; Iteration < 2; ++Iteration)
989   Объявляет — float TangentMagnitude = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.EvalDerivative(Index + Param, FVector::ZeroVector).Size() : Spline.EvaluateDerivative(Index + Param).Size();
993   Если (TangentMagnitude > 0.0f)
995     Обновляет Param операцией -= с (GetSegmentLength(Index, Param) - Length) / TangentMagnitude
996     Записывает в Param значение FMath::Clamp(Param, 0.0f, 1.0f)
1000 Возвращает Param
```

<a id="sym-1323046"></a>

## USplineComponent::GetLocationAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1003 · function

```
FVector USplineComponent::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1003–1015

```
1005 Объявляет — FVector Location = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.Eval(InKey, FVector::ZeroVector) : Spline.Evaluate(InKey);
1009 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1011   Записывает в Location значение GetComponentTransform().TransformPosition(Location)
1014 Возвращает Location
```

<a id="sym-1323047"></a>

## USplineComponent::GetTangentAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1017 · function

```
FVector USplineComponent::GetTangentAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1017–1029

```
1019 Объявляет — FVector Tangent = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.EvalDerivative(InKey, FVector::ZeroVector) : Spline.EvaluateDerivative(InKey);
1023 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1025   Записывает в Tangent значение GetComponentTransform().TransformVector(Tangent)
1028 Возвращает Tangent
```

<a id="sym-1323048"></a>

## USplineComponent::GetDirectionAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1031 · function

```
FVector USplineComponent::GetDirectionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1031–1044

```
1033 Объявляет — FVector Direction = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.EvalDerivative(InKey, FVector::ZeroVector).GetSafeNormal() : Spline.EvaluateDerivative(InKey).GetSafeNormal();
1037 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1039   Записывает в Direction значение GetComponentTransform().TransformVector(Direction)
1040   Вызывает Direction.Normalize()
1043 Возвращает Direction
```

<a id="sym-1323049"></a>

## USplineComponent::GetRotationAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1046 · function

```
FRotator USplineComponent::GetRotationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1046–1049

```
1048 Возвращает GetQuaternionAtSplineInputKey(InKey, CoordinateSpace).Rotator()
```

<a id="sym-1323050"></a>

## USplineComponent::GetQuaternionAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1051 · function

```
FQuat USplineComponent::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1051–1083

```
1053 Объявляет — FQuat Quat = FQuat::Identity;
1054 Если (ShouldUseSplineCurves())
1056   Записывает в Quat значение WarninglessSplineCurves().Rotation.Eval(InKey, FQuat::Identity)
1058 Иначе
1058   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1060     Записывает в Quat значение TangentSpline->EvaluateRotation(InKey)
1062   Иначе
1064     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
1065     Возвращает Quat
1067 Вызывает Quat.Normalize()
1069 Объявляет — FVector Direction = ShouldUseSplineCurves() ? WarninglessSplineCurves().Position.EvalDerivative(InKey, FVector::ZeroVector).GetSafeNormal() : Spline.EvaluateDerivative(InKey).GetSafeNormal();
1073 Объявляет — const FVector UpVector = Quat.RotateVector(DefaultUpVector);
1075 Объявляет — FQuat Rot = (FRotationMatrix::MakeFromXZ(Direction, UpVector)).ToQuat();
1077 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1079   Записывает в Rot значение GetComponentTransform().GetRotation() * Rot
1082 Возвращает Rot
```

<a id="sym-1323051"></a>

## USplineComponent::GetUpVectorAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1085 · function

```
FVector USplineComponent::GetUpVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1085–1096

```
1087 Объявляет — const FQuat Quat = GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local);
1088 Объявляет — FVector UpVector = Quat.RotateVector(FVector::UpVector);
1090 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1092   Записывает в UpVector значение GetComponentTransform().TransformVectorNoScale(UpVector)
1095 Возвращает UpVector
```

<a id="sym-1323052"></a>

## USplineComponent::GetRightVectorAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1098 · function

```
FVector USplineComponent::GetRightVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1098–1109

```
1100 Объявляет — const FQuat Quat = GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local);
1101 Объявляет — FVector RightVector = Quat.RotateVector(FVector::RightVector);
1103 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1105   Записывает в RightVector значение GetComponentTransform().TransformVectorNoScale(RightVector)
1108 Возвращает RightVector
```

<a id="sym-1323053"></a>

## USplineComponent::GetTransformAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1111 · function

```
FTransform USplineComponent::GetTransformAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale) const
```

AST · строки 1111–1125

```
1113 Объявляет — const FVector Location(GetLocationAtSplineInputKey(InKey, ESplineCoordinateSpace::Local));
1114 Объявляет — const FQuat Rotation(GetQuaternionAtSplineInputKey(InKey, ESplineCoordinateSpace::Local));
1115 Объявляет — const FVector Scale = bUseScale ? GetScaleAtSplineInputKey(InKey) : FVector(1.0f);
1117 Объявляет — FTransform Transform(Rotation, Location, Scale);
1119 Если (CoordinateSpace == ESplineCoordinateSpace::World)
1121   Записывает в Transform значение Transform * GetComponentTransform()
1124 Возвращает Transform
```

<a id="sym-1323054"></a>

## USplineComponent::GetRollAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1127 · function

```
float USplineComponent::GetRollAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1127–1130

```
1129 Возвращает GetRotationAtSplineInputKey(InKey, CoordinateSpace).Roll
```

<a id="sym-1323055"></a>

## USplineComponent::GetScaleAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1133 · function

```
FVector USplineComponent::GetScaleAtSplineInputKey(float InKey) const
```

AST · строки 1133–1151

```
1135 Объявляет — FVector Scale = FVector::OneVector;
1137 Если (ShouldUseSplineCurves())
1139   Записывает в Scale значение WarninglessSplineCurves().Scale.Eval(InKey, FVector::OneVector)
1141 Иначе
1141   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1143     Записывает в Scale значение TangentSpline->EvaluateScale(InKey)
1145   Иначе
1147     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
1150 Возвращает Scale
```

<a id="sym-1323056"></a>

## USplineComponent::GetDistanceAlongSplineAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1153 · function

```
float USplineComponent::GetDistanceAlongSplineAtSplineInputKey(float InKey) const
```

AST · строки 1153–1199

```
1155 Объявляет — int32 NumPoints = 0;
1156 Объявляет — const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
1158 Если (ShouldUseSplineCurves())
1160   Записывает в NumPoints значение WarninglessSplineCurves().Position.Points.Num()
1162 Иначе
1162   Если (TangentSpline)
1164     Записывает в NumPoints значение TangentSpline->GetNumberOfPoints()
1166   Иначе
1168     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
1169     Возвращает 0.f
1172 Объявляет — const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1;
1174 Если ((InKey >= 0) && (InKey < NumSegments))
1176   Объявляет — float Distance;
1179   Если (!TangentSpline)
1181     Объявляет — const int32 PointIndex = FMath::FloorToInt(InKey);
1182     Объявляет — const float Fraction = InKey - PointIndex;
1183     Объявляет — const int32 ReparamPointIndex = PointIndex * ReparamStepsPerSegment;
1184     Записывает в Distance значение WarninglessSplineCurves().ReparamTable.Points[ReparamPointIndex].InVal + GetSegmentLength(PointIndex, Fraction)
1186   Иначе
1188     Записывает в Distance значение TangentSpline->GetDistanceAtParameter(InKey)
1191   Возвращает Distance
1193 Иначе
1193   Если (InKey >= NumSegments)
1195     Возвращает GetSplineLength()
1198 Возвращает 0.0f
```

<a id="sym-1323057"></a>

## USplineComponent::GetDistanceAlongSplineAtLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1201 · function

```
float USplineComponent::GetDistanceAlongSplineAtLocation(const FVector & InLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 1201–1222

```
1203 Объявляет — const FVector LocalLocation = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformPosition(InLocation) : InLocation;
1204 Объявляет — float Dummy;
1206 Объявляет — float Key;
1207 Если (ShouldUseSplineCurves())
1209   Записывает в Key значение WarninglessSplineCurves().Position.FindNearest(LocalLocation, Dummy)
1211 Иначе
1211   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1213     Записывает в Key значение TangentSpline->FindNearest(LocalLocation, Dummy)
1215   Иначе
1217     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
1218     Возвращает 0.f
1221 Возвращает GetDistanceAlongSplineAtSplineInputKey(Key)
```

<a id="sym-1323058"></a>

## USplineComponent::GetNumberOfPropertyValues

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1224 · function

```
int32 USplineComponent::GetNumberOfPropertyValues(FName PropertyName) const
```

AST · строки 1224–1235

```
1226 Если (ShouldUseSplineCurves() == false)
1228   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1230     Возвращает TangentSpline->NumAttributeValues<float>(PropertyName)
1234 Возвращает 0
```

<a id="sym-1323059"></a>

## USplineComponent::GetFloatPropertyChannels

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1237 · function

```
TArray<FName> USplineComponent::GetFloatPropertyChannels() const
```

AST · строки 1237–1248

```
1239 Если (ShouldUseSplineCurves() == false)
1241   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1243     Возвращает TangentSpline->GetAttributeChannelNamesByValueType<float>()
1247 Возвращает TArray<FName>()
```

<a id="sym-1323060"></a>

## CreatePropertyChannel

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1251 · function

```
bool CreatePropertyChannel(const USplineMetadata * Metadata,FSpline & Spline,FName PropertyName)
```

AST · строки 1251–1277

```
1253 Если (Metadata && Metadata->GetClass()->FindPropertyByName(PropertyName))
1256   Возвращает false
1259 Если (UE::SplineComponent::GUseSplineCurves == false)
1261   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1263     Если (!TangentSpline->HasAttributeChannel(PropertyName))
1265       Если (UE::Geometry::Spline::TTangentBezierSpline<T>* NewAttrChannel = TangentSpline->CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<T>>(PropertyName))
1267         Вызывает NewAttrChannel->SetPreInfinityMode(UE::Geometry::Spline::EOutOfBoundsHandlingMode::Constant)
1268         Вызывает NewAttrChannel->SetPostInfinityMode(UE::Geometry::Spline::EOutOfBoundsHandlingMode::Constant)
1270         Возвращает true
1276 Возвращает false
```

<a id="sym-1323061"></a>

## GetPropertyAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1280 · function

```
T GetPropertyAtSplineInputKey(const USplineMetadata * Metadata,const FSpline & Spline,float InKey,FName PropertyName)
```

AST · строки 1280–1303

```
1282 Если (Metadata)
1284   Если (FProperty* Property = Metadata->GetClass()->FindPropertyByName(PropertyName))
1286     Объявляет — const FInterpCurve<T>* Curve = Property->ContainerPtrToValuePtr<FInterpCurve<T>>(Metadata);
1287     Возвращает Curve->Eval(InKey, T(0))
1291 Если (UE::SplineComponent::GUseSplineCurves == false)
1293   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1295     Если (TangentSpline->HasAttributeChannel(PropertyName))
1297       Возвращает TangentSpline->EvaluateAttribute<T>(PropertyName, InKey)
1302 Возвращает T(0)
```

<a id="sym-1323062"></a>

## AddPropertyAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1306 · function

```
int32 AddPropertyAtSplineInputKey(FSpline & Spline,float InKey,const T & InValue,FName PropertyName)
```

AST · строки 1306–1320

```
1308 Если (UE::SplineComponent::GUseSplineCurves == false)
1310   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1312     Если (TangentSpline->HasAttributeChannel(PropertyName))
1314       Возвращает TangentSpline->AddAttributeValue<T>(PropertyName, InValue, InKey)
1319 Возвращает INDEX_NONE
```

<a id="sym-1323063"></a>

## GetInputKeyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1322 · function

```
float GetInputKeyAtIndex(const FSpline & Spline,int32 Index,FName PropertyName)
```

AST · строки 1322–1336

```
1324 Если (UE::SplineComponent::GUseSplineCurves == false)
1326   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1328     Если (TangentSpline->HasAttributeChannel(PropertyName))
1330       Возвращает TangentSpline->GetAttributeParameter<float>(PropertyName, Index)
1335 Возвращает 0.f
```

<a id="sym-1323064"></a>

## SetInputKeyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1338 · function

```
int32 SetInputKeyAtIndex(FSpline & Spline,int32 Index,float InKey,FName PropertyName)
```

AST · строки 1338–1352

```
1340 Если (UE::SplineComponent::GUseSplineCurves == false)
1342   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1344     Если (TangentSpline->HasAttributeChannel(PropertyName))
1346       Возвращает TangentSpline->SetAttributeParameter<float>(PropertyName, Index, InKey)
1351 Возвращает INDEX_NONE
```

<a id="sym-1323065"></a>

## GetPropertyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1355 · function

```
float GetPropertyAtIndex(const FSpline & Spline,int32 Index,FName PropertyName)
```

AST · строки 1355–1369

```
1357 Если (UE::SplineComponent::GUseSplineCurves == false)
1359   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1361     Если (TangentSpline->HasAttributeChannel(PropertyName))
1363       Возвращает TangentSpline->GetAttributeValue<T>(PropertyName, Index)
1368 Возвращает 0.f
```

<a id="sym-1323066"></a>

## SetPropertyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1372 · function

```
void SetPropertyAtIndex(FSpline & Spline,int32 Index,float Value,FName PropertyName)
```

AST · строки 1372–1384

```
1374 Если (UE::SplineComponent::GUseSplineCurves == false)
1376   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1378     Если (TangentSpline->HasAttributeChannel(PropertyName))
1380       Вызывает TangentSpline->SetAttributeValue<T>(PropertyName, Value, Index)
```

<a id="sym-1323067"></a>

## USplineComponent::RemovePropertyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1386 · function

```
void USplineComponent::RemovePropertyAtIndex(int32 Index,FName PropertyName)
```

AST · строки 1386–1398

```
1388 Если (ShouldUseSplineCurves() == false)
1390   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1392     Если (TangentSpline->HasAttributeChannel(PropertyName))
1394       Вызывает TangentSpline->RemoveAttributeValue<float>(PropertyName, Index)
```

<a id="sym-1323068"></a>

## USplineComponent::SupportsAttributes

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1400 · function

```
bool USplineComponent::SupportsAttributes() const
```

AST · строки 1400–1409

```
1403 Если (ShouldUseSplineCurves() == false && Spline.Get<UE::Spline::ESplineType::Tangent>())
1405   Возвращает true
1408 Возвращает false
```

<a id="sym-1323069"></a>

## USplineComponent::RemovePropertyChannel

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1411 · function

```
bool USplineComponent::RemovePropertyChannel(FName PropertyName)
```

AST · строки 1411–1425

```
1413 Если (ShouldUseSplineCurves() == false)
1415   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1417     Если (TangentSpline->HasAttributeChannel(PropertyName))
1419       Возвращает TangentSpline->RemoveAttributeChannel(PropertyName)
1424 Возвращает false
```

<a id="sym-1323070"></a>

## USplineComponent::CreateFloatPropertyChannel

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1427 · function

```
void USplineComponent::CreateFloatPropertyChannel(FName PropertyName)
```

AST · строки 1427–1430

```
1429 Вызывает CreatePropertyChannel<float>(GetSplinePointsMetadata(), Spline, PropertyName)
```

<a id="sym-1323071"></a>

## USplineComponent::GetFloatPropertyAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1432 · function

```
float USplineComponent::GetFloatPropertyAtSplineInputKey(float InKey,FName PropertyName) const
```

AST · строки 1432–1435

```
1434 Возвращает GetPropertyAtSplineInputKey<float>(GetSplinePointsMetadata(), Spline, InKey, PropertyName)
```

<a id="sym-1323072"></a>

## USplineComponent::AddFloatPropertyAtSplineInputKey

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1437 · function

```
int32 USplineComponent::AddFloatPropertyAtSplineInputKey(float InKey,float Value,FName PropertyName)
```

AST · строки 1437–1440

```
1439 Возвращает AddPropertyAtSplineInputKey<float>(Spline, InKey, Value, PropertyName)
```

<a id="sym-1323073"></a>

## USplineComponent::GetFloatPropertyInputKeyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1442 · function

```
float USplineComponent::GetFloatPropertyInputKeyAtIndex(int32 Index,FName PropertyName) const
```

Возвращает результат GetInputKeyAtIndex с аргументами Spline, Index, PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1442–1445

```
1444 Возвращает GetInputKeyAtIndex(Spline, Index, PropertyName)
```

<a id="sym-1323074"></a>

## USplineComponent::SetFloatPropertyInputKeyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1447 · function

```
int32 USplineComponent::SetFloatPropertyInputKeyAtIndex(int32 Index,float InputKey,FName PropertyName)
```

Возвращает результат SetInputKeyAtIndex с аргументами Spline, Index, InputKey, PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1447–1450

```
1449 Возвращает SetInputKeyAtIndex(Spline, Index, InputKey, PropertyName)
```

<a id="sym-1323075"></a>

## USplineComponent::GetFloatPropertyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1452 · function

```
float USplineComponent::GetFloatPropertyAtIndex(int32 Index,FName PropertyName) const
```

AST · строки 1452–1455

```
1454 Возвращает GetPropertyAtIndex<float>(Spline, Index, PropertyName)
```

<a id="sym-1323076"></a>

## USplineComponent::SetFloatPropertyAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1457 · function

```
void USplineComponent::SetFloatPropertyAtIndex(int32 Index,float Value,FName PropertyName)
```

AST · строки 1457–1460

```
1459 Вызывает SetPropertyAtIndex<float>(Spline, Index, Value, PropertyName)
```

<a id="sym-1323077"></a>

## USplineComponent::SetClosedLoop

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1462 · function

```
void USplineComponent::SetClosedLoop(bool bInClosedLoop,bool bUpdateSpline)
```

AST · строки 1462–1477

```
1464 Записывает в bClosedLoop значение bInClosedLoop
1465 Записывает в bLoopPositionOverride значение false
1466 Если (bUpdateSpline)
1468   Вызывает UpdateSpline()
1471 Вызывает OnSplineChanged.Broadcast()
1473 Если (UE::SplineComponent::GValidateOnChange)
1475   Вызывает Validate()
```

<a id="sym-1323078"></a>

## USplineComponent::SetClosedLoopAtPosition

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1479 · function

```
void USplineComponent::SetClosedLoopAtPosition(bool bInClosedLoop,float Key,bool bUpdateSpline)
```

AST · строки 1479–1496

```
1481 Записывает в bClosedLoop значение bInClosedLoop
1482 Записывает в bLoopPositionOverride значение bInClosedLoop
1483 Записывает в LoopPosition значение Key
1485 Если (bUpdateSpline)
1487   Вызывает UpdateSpline()
1490 Вызывает OnSplineChanged.Broadcast()
1492 Если (UE::SplineComponent::GValidateOnChange)
1494   Вызывает Validate()
```

<a id="sym-1323079"></a>

## USplineComponent::IsClosedLoop

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1498 · function

```
bool USplineComponent::IsClosedLoop() const
```

AST · строки 1498–1501

```
1500 Возвращает bClosedLoop
```

<a id="sym-1323080"></a>

## USplineComponent::SetUnselectedSplineSegmentColor

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1503 · function

```
void USplineComponent::SetUnselectedSplineSegmentColor(const FLinearColor & Color)
```

AST · строки 1503–1508

```
1505 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1506   Записывает в EditorUnselectedSplineSegmentColor значение Color
```

<a id="sym-1323081"></a>

## USplineComponent::SetSelectedSplineSegmentColor

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1511 · function

```
void USplineComponent::SetSelectedSplineSegmentColor(const FLinearColor & Color)
```

AST · строки 1511–1516

```
1513 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1514   Записывает в EditorSelectedSplineSegmentColor значение Color
```

<a id="sym-1323082"></a>

## USplineComponent::SetTangentColor

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1518 · function

```
void USplineComponent::SetTangentColor(const FLinearColor & Color)
```

AST · строки 1518–1523

```
1520 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1521   Записывает в EditorTangentColor значение Color
```

<a id="sym-1323083"></a>

## USplineComponent::SetDrawDebug

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1525 · function

```
void USplineComponent::SetDrawDebug(bool bShow)
```

AST · строки 1525–1529

```
1527 Записывает в bDrawDebug значение bShow
1528 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323084"></a>

## USplineComponent::ClearSplinePoints

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1531 · function

```
void USplineComponent::ClearSplinePoints(bool bUpdateSpline)
```

AST · строки 1531–1553

```
1533 Вызывает Spline.Reset()
1535 Вызывает WarninglessSplineCurves().Position.Points.Reset()
1536 Вызывает WarninglessSplineCurves().Rotation.Points.Reset()
1537 Вызывает WarninglessSplineCurves().Scale.Points.Reset()
1539 Если (USplineMetadata* Metadata = GetSplinePointsMetadata())
1541   Вызывает Metadata->Reset(0)
1544 Если (bUpdateSpline)
1546   Вызывает UpdateSpline()
1549 Если (UE::SplineComponent::GValidateOnChange)
1551   Вызывает Validate()
```

<a id="sym-1323085"></a>

## UpperBound

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1555 · function

```
int32 UpperBound(const TArray<FInterpCurvePoint<FVector>> & SplinePoints,float Value)
```

AST · строки 1555–1575

```
1557 Объявляет — int32 Count = SplinePoints.Num();
1558 Объявляет — int32 First = 0;
1560 Цикл с условием — while (Count > 0)
1562   Объявляет — const int32 Middle = Count / 2;
1563   Если (Value >= SplinePoints[First + Middle].InVal)
1565     Обновляет First операцией += с Middle + 1
1566     Обновляет Count операцией -= с Middle + 1
1568   Иначе
1570     Записывает в Count значение Middle
1574 Возвращает First
```

<a id="sym-1323086"></a>

## USplineComponent::AddPoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1577 · function

```
void USplineComponent::AddPoint(const FSplinePoint & InSplinePoint,bool bUpdateSpline)
```

AST · строки 1577–1645

```
1579 Объявляет — int32 Index = UpperBound(WarninglessSplineCurves().Position.Points, InSplinePoint.InputKey);
1581 Если (Index > 0 && FMath::IsNearlyEqual(InSplinePoint.InputKey, GetInputKeyValueAtSplinePoint(Index - 1)))
1584   Операция — Index--
1587   Цикл — for (int I = GetNumberOfSplinePoints() - 1; I >= Index; --I)
1589     Вызывает SetInputKeyValueAtSplinePoint(I, GetInputKeyValueAtSplinePoint(I) + 1.f)
1593 Вызывает WarninglessSplineCurves().Position.Points.Insert(FInterpCurvePoint<FVector>( InSplinePoint.InputKey, InSplinePoint.Position, InSplinePoint.ArriveTangent, InSplinePoint.LeaveTangent, ConvertSplinePointTypeToInterpCurveMode(InSplinePoint.Type) ), Index)
1601 Вызывает WarninglessSplineCurves().Rotation.Points.Insert(FInterpCurvePoint<FQuat>( InSplinePoint.InputKey, InSplinePoint.Rotation.Quaternion(), FQuat::Identity, FQuat::Identity, CIM_CurveAuto ), Index)
1609 Вызывает WarninglessSplineCurves().Scale.Points.Insert(FInterpCurvePoint<FVector>( InSplinePoint.InputKey, InSplinePoint.Scale, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto ), Index)
1617 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1619   Вызывает TangentSpline->AddPoint(InSplinePoint)
1622 Если (USplineMetadata* Metadata = GetSplinePointsMetadata())
1624   Вызывает Metadata->AddPoint(InSplinePoint.InputKey)
1627 Объявляет — const float LastPointKey = GetInputKeyValueAtSplinePoint(GetNumberOfSplinePoints() - 1);
1629 Если (bLoopPositionOverride && LoopPosition <= LastPointKey)
1631   Записывает в bLoopPositionOverride значение false
1634 Если (bUpdateSpline)
1636   Вызывает UpdateSpline()
1639 Если (UE::SplineComponent::GValidateOnChange)
1641   Вызывает Validate()
1644 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323087"></a>

## USplineComponent::AddPoints

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1647 · function

```
void USplineComponent::AddPoints(const TArray<FSplinePoint> & InSplinePoints,bool bUpdateSpline)
```

AST · строки 1647–1671

```
1649 Объявляет — const int32 NumPoints = WarninglessSplineCurves().Position.Points.Num() + InSplinePoints.Num();
1651 Вызывает WarninglessSplineCurves().Position.Points.Reserve(NumPoints)
1652 Вызывает WarninglessSplineCurves().Rotation.Points.Reserve(NumPoints)
1653 Вызывает WarninglessSplineCurves().Scale.Points.Reserve(NumPoints)
1655 Перебор — for (const auto& SplinePoint : InSplinePoints)
1657   Вызывает AddPoint(SplinePoint, false)
1660 Если (bUpdateSpline)
1662   Вызывает UpdateSpline()
1665 Если (UE::SplineComponent::GValidateOnChange)
1667   Вызывает Validate()
1670 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323088"></a>

## USplineComponent::AddSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1674 · function

```
void USplineComponent::AddSplinePoint(const FVector & Position,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 1674–1729

```
1676 Объявляет — const FVector TransformedPosition = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformPosition(Position) : Position;
1681 Объявляет — const float InKey = GetNumberOfSplinePoints() > 0 ? GetInputKeyValueAtSplinePoint(GetNumberOfSplinePoints() - 1) + 1.0f : 0.0f;
1685 Объявляет — FSplinePoint NewPoint;
1686 Записывает в NewPoint.InputKey значение InKey
1687 Записывает в NewPoint.Position значение TransformedPosition
1688 Записывает в NewPoint.ArriveTangent значение FVector::ZeroVector
1689 Записывает в NewPoint.LeaveTangent значение FVector::ZeroVector
1690 Записывает в NewPoint.Rotation значение FQuat::Identity.Rotator()
1691 Записывает в NewPoint.Scale значение FVector(1.f)
1692 Записывает в NewPoint.Type значение ConvertInterpCurveModeToSplinePointType(CIM_CurveAuto)
1694 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1696   Выбор ветви — switch (UE::SplineComponent::GAddSplinePointImplementation)
1698     Ветка default
1699     Ветка 0
1699       Вызывает TangentSpline->AddPoint(NewPoint)
1699       Выходит из ближайшего цикла или switch — break;
1700     Ветка 1
1700       Вызывает TangentSpline->InsertPoint(NewPoint, GetNumberOfSplinePoints())
1700       Выходит из ближайшего цикла или switch — break;
1704 Вызывает WarninglessSplineCurves().Position.Points.Emplace(InKey, TransformedPosition, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
1705 Вызывает WarninglessSplineCurves().Rotation.Points.Emplace(InKey, FQuat::Identity, FQuat::Identity, FQuat::Identity, CIM_CurveAuto)
1706 Вызывает WarninglessSplineCurves().Scale.Points.Emplace(InKey, FVector(1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
1708 Если (USplineMetadata* Metadata = GetSplinePointsMetadata())
1710   Вызывает Metadata->AddPoint(InKey)
1713 Если (bLoopPositionOverride)
1715   Обновляет LoopPosition операцией += с 1.0f
1718 Если (bUpdateSpline)
1720   Вызывает UpdateSpline()
1723 Если (UE::SplineComponent::GValidateOnChange)
1725   Вызывает Validate()
1728 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323089"></a>

## USplineComponent::AddSplinePointAtIndex

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1731 · function

```
void USplineComponent::AddSplinePointAtIndex(const FVector & Position,int32 Index,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 1731–1796

```
1733 Объявляет — int32 NumPoints = GetNumberOfSplinePoints();
1735 Объявляет — const FVector TransformedPosition = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformPosition(Position) : Position;
1738 Если (Index >= 0 && Index <= NumPoints)
1740   Объявляет — const float InKey = (Index == 0) ? 0.0f : GetInputKeyValueAtSplinePoint(Index - 1) + 1.0f;
1742   Объявляет — FSplinePoint NewPoint;
1743   Записывает в NewPoint.InputKey значение InKey
1744   Записывает в NewPoint.Position значение TransformedPosition
1745   Записывает в NewPoint.ArriveTangent значение FVector::ZeroVector
1746   Записывает в NewPoint.LeaveTangent значение FVector::ZeroVector
1747   Записывает в NewPoint.Rotation значение FQuat::Identity.Rotator()
1748   Записывает в NewPoint.Scale значение FVector(1.f)
1750   Объявляет — FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
1753   Цикл — for (int I = NumPoints - 1; I >= Index; --I)
1755     Если (TangentSpline)
1757       Вызывает TangentSpline->SetParameterAtIndex(I, TangentSpline->GetParameterAtIndex(I) + 1.0f)
1760     Обновляет WarninglessSplineCurves().Position.Points[I].InVal операцией += с 1.0f
1761     Обновляет WarninglessSplineCurves().Rotation.Points[I].InVal операцией += с 1.0f
1762     Обновляет WarninglessSplineCurves().Scale.Points[I].InVal операцией += с 1.0f
1765   Если (TangentSpline)
1767     Вызывает TangentSpline->InsertPoint(NewPoint, Index)
1770   Вызывает WarninglessSplineCurves().Position.Points.Insert(FInterpCurvePoint<FVector>(InKey, TransformedPosition, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto), Index)
1771   Вызывает WarninglessSplineCurves().Rotation.Points.Insert(FInterpCurvePoint<FQuat>(InKey, FQuat::Identity, FQuat::Identity, FQuat::Identity, CIM_CurveAuto), Index)
1772   Вызывает WarninglessSplineCurves().Scale.Points.Insert(FInterpCurvePoint<FVector>(InKey, FVector(1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto), Index)
1774   Если (USplineMetadata* Metadata = GetSplinePointsMetadata())
1776     Вызывает Metadata->InsertPoint(Index, 0.5f, bClosedLoop)
1779   Если (bLoopPositionOverride)
1781     Обновляет LoopPosition операцией += с 1.0f
1785 Если (bUpdateSpline)
1787   Вызывает UpdateSpline()
1790 Если (UE::SplineComponent::GValidateOnChange)
1792   Вызывает Validate()
1795 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323090"></a>

## USplineComponent::RemoveSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1798 · function

```
void USplineComponent::RemoveSplinePoint(int32 Index,bool bUpdateSpline)
```

AST · строки 1798–1876

```
1800 Объявляет — int32 NumPoints = GetNumberOfSplinePoints();
1802 Если (Index >= 0 && Index < NumPoints)
1804   Объявляет — FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
1806   Объявляет — float SplineCurvesKnotDelta = 0.0f;
1807   Объявляет — float SplineKnotDelta = 0.f;
1809   Если (Index > 0)
1811     Записывает в SplineCurvesKnotDelta значение WarninglessSplineCurves().Position.Points[Index].InVal - WarninglessSplineCurves().Position.Points[Index - 1].InVal
1813     Если (TangentSpline)
1815       Записывает в SplineKnotDelta значение TangentSpline->GetParameterAtIndex(Index) - TangentSpline->GetParameterAtIndex(Index - 1)
1818   Иначе
1818     Если (NumPoints >= 2)
1820       Записывает в SplineCurvesKnotDelta значение WarninglessSplineCurves().Position.Points[Index + 1].InVal - WarninglessSplineCurves().Position.Points[Index].InVal
1822       Если (TangentSpline)
1824         Записывает в SplineKnotDelta значение TangentSpline->GetParameterAtIndex(Index + 1) - TangentSpline->GetParameterAtIndex(Index)
1828   Если (TangentSpline)
1830     Вызывает TangentSpline->RemovePoint(Index)
1833   Вызывает WarninglessSplineCurves().Position.Points.RemoveAt(Index, EAllowShrinking::No)
1834   Вызывает WarninglessSplineCurves().Rotation.Points.RemoveAt(Index, EAllowShrinking::No)
1835   Вызывает WarninglessSplineCurves().Scale.Points.RemoveAt(Index, EAllowShrinking::No)
1837   Если (USplineMetadata* Metadata = GetSplinePointsMetadata())
1839     Вызывает Metadata->RemovePoint(Index)
1842   Операция — NumPoints--
1845   Цикл с условием — while (Index < NumPoints)
1847     Если (TangentSpline)
1849       Вызывает TangentSpline->SetParameterAtIndex(Index, TangentSpline->GetParameterAtIndex(Index) - SplineKnotDelta)
1852     Обновляет WarninglessSplineCurves().Position.Points[Index].InVal операцией -= с SplineCurvesKnotDelta
1853     Обновляет WarninglessSplineCurves().Rotation.Points[Index].InVal операцией -= с SplineCurvesKnotDelta
1854     Обновляет WarninglessSplineCurves().Scale.Points[Index].InVal операцией -= с SplineCurvesKnotDelta
1856     Операция — Index++
1859   Если (bLoopPositionOverride)
1861     Обновляет LoopPosition операцией -= с 1.0f
1865 Если (bUpdateSpline)
1867   Вызывает UpdateSpline()
1870 Если (UE::SplineComponent::GValidateOnChange)
1872   Вызывает Validate()
1875 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323091"></a>

## USplineComponent::SetSplinePoints

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1878 · function

```
void USplineComponent::SetSplinePoints(const TArray<FVector> & Points,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 1878–1939

```
1880 Объявляет — const int32 NumPoints = Points.Num();
1882 Вызывает WarninglessSplineCurves().Position.Points.Reset(NumPoints)
1883 Вызывает WarninglessSplineCurves().Rotation.Points.Reset(NumPoints)
1884 Вызывает WarninglessSplineCurves().Scale.Points.Reset(NumPoints)
1886 Вызывает Spline.Reset()
1888 Объявляет — USplineMetadata* Metadata = GetSplinePointsMetadata();
1889 Если (Metadata)
1891   Вызывает Metadata->Reset(NumPoints)
1894 Объявляет — float InputKey = 0.0f;
1895 Объявляет — FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>();
1896 Перебор — for (const auto& Point : Points)
1898   Объявляет — const FVector TransformedPoint = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformPosition(Point) : Point;
1901   Объявляет — FSplinePoint NewPoint;
1902   Записывает в NewPoint.InputKey значение InputKey
1903   Записывает в NewPoint.Position значение TransformedPoint
1904   Записывает в NewPoint.ArriveTangent значение FVector::ZeroVector
1905   Записывает в NewPoint.LeaveTangent значение FVector::ZeroVector
1906   Записывает в NewPoint.Rotation значение FQuat::Identity.Rotator()
1907   Записывает в NewPoint.Scale значение FVector(1.f)
1909   Если (TangentSpline)
1911     Вызывает TangentSpline->AddPoint(NewPoint)
1914   Вызывает WarninglessSplineCurves().Position.Points.Emplace(InputKey, TransformedPoint, FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
1915   Вызывает WarninglessSplineCurves().Rotation.Points.Emplace(InputKey, FQuat::Identity, FQuat::Identity, FQuat::Identity, CIM_CurveAuto)
1916   Вызывает WarninglessSplineCurves().Scale.Points.Emplace(InputKey, FVector(1.0f), FVector::ZeroVector, FVector::ZeroVector, CIM_CurveAuto)
1918   Если (Metadata)
1920     Вызывает Metadata->AddPoint(InputKey)
1923   Обновляет InputKey операцией += с 1.0f
1926 Записывает в bLoopPositionOverride значение false
1928 Если (bUpdateSpline)
1930   Вызывает UpdateSpline()
1933 Если (UE::SplineComponent::GValidateOnChange)
1935   Вызывает Validate()
1938 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323092"></a>

## USplineComponent::SetLocationAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1941 · function

```
void USplineComponent::SetLocationAtSplinePoint(int32 PointIndex,const FVector & InLocation,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 1941–1969

```
1943 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
1945 Если ((PointIndex >= 0) && (PointIndex < NumPoints))
1947   Объявляет — const FVector TransformedLocation = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformPosition(InLocation) : InLocation;
1950   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1952     Вызывает TangentSpline->SetLocation(PointIndex, TransformedLocation)
1955   Записывает в WarninglessSplineCurves().Position.Points[PointIndex].OutVal значение TransformedLocation
1957   Если (bUpdateSpline)
1959     Вызывает UpdateSpline()
1962   Если (UE::SplineComponent::GValidateOnChange)
1964     Вызывает Validate()
1967   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323093"></a>

## USplineComponent::SetTangentAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1971 · function

```
void USplineComponent::SetTangentAtSplinePoint(int32 PointIndex,const FVector & InTangent,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

Передаёт управление SetTangentsAtSplinePoint с аргументами PointIndex, InTangent, InTangent, CoordinateSpace, bUpdateSpline. Сам вызов записан как отдельная инструкция.

AST · строки 1971–1974

```
1973 Вызывает SetTangentsAtSplinePoint(PointIndex, InTangent, InTangent, CoordinateSpace, bUpdateSpline)
```

<a id="sym-1323094"></a>

## USplineComponent::SetTangentsAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 1976 · function

```
void USplineComponent::SetTangentsAtSplinePoint(int32 PointIndex,const FVector & InArriveTangent,const FVector & InLeaveTangent,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 1976–2009

```
1978 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
1980 Если ((PointIndex >= 0) && (PointIndex < NumPoints))
1982   Объявляет — const FVector TransformedArriveTangent = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformVector(InArriveTangent) : InArriveTangent;
1984   Объявляет — const FVector TransformedLeaveTangent = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformVector(InLeaveTangent) : InLeaveTangent;
1987   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
1989     Вызывает TangentSpline->SetInTangent(PointIndex, TransformedArriveTangent)
1990     Вызывает TangentSpline->SetOutTangent(PointIndex, TransformedLeaveTangent)
1993   Записывает в WarninglessSplineCurves().Position.Points[PointIndex].ArriveTangent значение TransformedArriveTangent
1994   Записывает в WarninglessSplineCurves().Position.Points[PointIndex].LeaveTangent значение TransformedLeaveTangent
1995   Записывает в WarninglessSplineCurves().Position.Points[PointIndex].InterpMode значение CIM_CurveUser
1997   Если (bUpdateSpline)
1999     Вызывает UpdateSpline()
2002   Если (UE::SplineComponent::GValidateOnChange)
2004     Вызывает Validate()
2007   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323095"></a>

## USplineComponent::SetUpVectorAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2011 · function

```
void USplineComponent::SetUpVectorAtSplinePoint(int32 PointIndex,const FVector & InUpVector,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 2011–2041

```
2013 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2015 Если ((PointIndex >= 0) && (PointIndex < NumPoints))
2017   Объявляет — const FVector TransformedUpVector = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformVector(InUpVector.GetSafeNormal()) : InUpVector.GetSafeNormal();
2020   Объявляет — FQuat Quat = FQuat::FindBetween(DefaultUpVector, TransformedUpVector);
2022   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2024     Вызывает TangentSpline->SetRotation(PointIndex, Quat)
2027   Записывает в WarninglessSplineCurves().Rotation.Points[PointIndex].OutVal значение Quat
2029   Если (bUpdateSpline)
2031     Вызывает UpdateSpline()
2034   Если (UE::SplineComponent::GValidateOnChange)
2036     Вызывает Validate()
2039   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323096"></a>

## USplineComponent::SetRotationAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2043 · function

```
void USplineComponent::SetRotationAtSplinePoint(int32 PointIndex,const FRotator & InRotation,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 2043–2046

```
2045 Вызывает SetQuaternionAtSplinePoint(PointIndex, InRotation.Quaternion(), CoordinateSpace, bUpdateSpline)
```

<a id="sym-1323097"></a>

## USplineComponent::SetQuaternionAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2048 · function

```
void USplineComponent::SetQuaternionAtSplinePoint(int32 PointIndex,const FQuat & InQuaternion,ESplineCoordinateSpace::Type CoordinateSpace,bool bUpdateSpline)
```

AST · строки 2048–2086

```
2050 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2052 Если ((PointIndex >= 0) && (PointIndex < NumPoints))
2055   Объявляет — const FQuat Quat = (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().InverseTransformRotation(InQuaternion) : InQuaternion;
2059   Объявляет — const FQuat RelativeQuat = Quat * GetQuaternionAtSplinePoint(PointIndex, ESplineCoordinateSpace::Local).Inverse();
2062   Вызывает SetUpVectorAtSplinePoint(PointIndex, Quat.GetUpVector(), ESplineCoordinateSpace::Local, false)
2065   Объявляет — const FVector OldArriveTangent = GetArriveTangentAtSplinePoint(PointIndex, ESplineCoordinateSpace::Local);
2066   Объявляет — const FVector OldArriveTangentDirection = OldArriveTangent.GetSafeNormal();
2067   Объявляет — const float ArriveTangentMag = OldArriveTangent.Length();
2068   Объявляет — const FVector NewArriveTangent = ArriveTangentMag * RelativeQuat.RotateVector(OldArriveTangentDirection);
2070   Объявляет — const FVector OldLeaveTangent = GetLeaveTangentAtSplinePoint(PointIndex, ESplineCoordinateSpace::Local);
2071   Объявляет — const FVector OldLeaveTangentDirection = OldLeaveTangent.GetSafeNormal();
2072   Объявляет — const float LeaveTangentMag = OldLeaveTangent.Length();
2073   Объявляет — const FVector NewLeaveTangent = LeaveTangentMag * RelativeQuat.RotateVector(OldLeaveTangentDirection);
2075   Вызывает SetTangentsAtSplinePoint(PointIndex, NewArriveTangent, NewLeaveTangent, ESplineCoordinateSpace::Local, false)
2077   Если (bUpdateSpline)
2079     Вызывает UpdateSpline()
2084   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323098"></a>

## USplineComponent::SetScaleAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2088 · function

```
void USplineComponent::SetScaleAtSplinePoint(int32 PointIndex,const FVector & InScaleVector,bool bUpdateSpline)
```

AST · строки 2088–2113

```
2090 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2092 Если ((PointIndex >= 0) && (PointIndex < NumPoints))
2094   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2096     Вызывает TangentSpline->SetScale(PointIndex, InScaleVector)
2099   Записывает в WarninglessSplineCurves().Scale.Points[PointIndex].OutVal значение InScaleVector
2101   Если (bUpdateSpline)
2103     Вызывает UpdateSpline()
2106   Если (UE::SplineComponent::GValidateOnChange)
2108     Вызывает Validate()
2111   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323099"></a>

## USplineComponent::GetSplinePointType

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2115 · function

```
ESplinePointType::Type USplineComponent::GetSplinePointType(int32 PointIndex) const
```

AST · строки 2115–2140

```
2117 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2119 Если (PointIndex >= 0 && PointIndex < NumPoints)
2121   Объявляет — EInterpCurveMode Mode = CIM_Unknown;
2123   Если (ShouldUseSplineCurves())
2125     Записывает в Mode значение WarninglessSplineCurves().Position.Points[PointIndex].InterpMode.GetValue()
2127   Иначе
2127     Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2129       Записывает в Mode значение TangentSpline->GetSplinePointType(PointIndex)
2131     Иначе
2133       Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2136   Возвращает ConvertInterpCurveModeToSplinePointType(Mode)
2139 Возвращает ESplinePointType::Constant
```

<a id="sym-1323100"></a>

## USplineComponent::SetSplinePointType

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2142 · function

```
void USplineComponent::SetSplinePointType(int32 PointIndex,ESplinePointType::Type Type,bool bUpdateSpline)
```

AST · строки 2142–2167

```
2144 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2146 Если (PointIndex >= 0 && PointIndex < NumPoints)
2148   Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2150     Вызывает TangentSpline->SetSplinePointType(PointIndex, ConvertSplinePointTypeToInterpCurveMode(Type))
2153   Записывает в WarninglessSplineCurves().Position.Points[PointIndex].InterpMode значение ConvertSplinePointTypeToInterpCurveMode(Type)
2155   Если (bUpdateSpline)
2157     Вызывает UpdateSpline()
2160   Если (UE::SplineComponent::GValidateOnChange)
2162     Вызывает Validate()
2165   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323101"></a>

## USplineComponent::GetNumberOfSplinePoints

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2169 · function

```
int32 USplineComponent::GetNumberOfSplinePoints() const
```

AST · строки 2169–2184

```
2171 Если (ShouldUseSplineCurves())
2173   Возвращает WarninglessSplineCurves().Position.Points.Num()
2175 Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2177   Возвращает TangentSpline->GetNumberOfPoints()
2179 Иначе
2181   Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2182   Возвращает 0
```

<a id="sym-1323102"></a>

## USplineComponent::GetNumberOfSplineSegments

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2186 · function

```
int32 USplineComponent::GetNumberOfSplineSegments() const
```

AST · строки 2186–2212

```
2188 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2190 Если (NumPoints < 2)
2192   Возвращает 0
2198 Если (ShouldUseSplineCurves())
2200   Возвращает WarninglessSplineCurves().Position.bIsLooped ? NumPoints : FMath::Max(0, NumPoints - 1)
2202 Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2204   Возвращает TangentSpline->GetNumberOfSegments()
2206 Иначе
2208   Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2209   Возвращает 0
```

<a id="sym-1323103"></a>

## USplineComponent::GetInputKeyValueAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2214 · function

```
float USplineComponent::GetInputKeyValueAtSplinePoint(int32 PointIndex) const
```

AST · строки 2214–2266

```
2216 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2218 Если (NumPoints == 0)
2220   Возвращает 0.f
2226 Если (bClosedLoop && NumPoints >= 2 && PointIndex == NumPoints)
2228   Если (ShouldUseSplineCurves())
2230     Если (!WarninglessSplineCurves().Position.bIsLooped)
2233       Возвращает 0.f
2236     Возвращает WarninglessSplineCurves().Position.Points[PointIndex - 1].InVal + WarninglessSplineCurves().Position.LoopKeyOffset
2238   Иначе
2238     Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2240       Возвращает TangentSpline->GetParameterAtIndex(PointIndex)
2242     Иначе
2244       Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2245       Возвращает 0.f
2248 Иначе
2250   Записывает в PointIndex значение GetClampedIndex(PointIndex)
2252   Если (ShouldUseSplineCurves())
2254     Возвращает WarninglessSplineCurves().Position.Points[PointIndex].InVal
2256   Иначе
2256     Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2258       Возвращает TangentSpline->GetParameterAtIndex(PointIndex)
2260     Иначе
2262       Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2263       Возвращает 0.f
```

<a id="sym-1323104"></a>

## USplineComponent::SetInputKeyValueAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2268 · function

```
void USplineComponent::SetInputKeyValueAtSplinePoint(int32 PointIndex,float InputKey,bool bUpdateSpline)
```

AST · строки 2268–2300

```
2270 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2272 Если (NumPoints == 0)
2274   Завершает вызов без значения
2277 Записывает в PointIndex значение GetClampedIndex(PointIndex)
2280 Если ((PointIndex + 1 < NumPoints && InputKey >= GetInputKeyValueAtSplinePoint(PointIndex + 1)) || (PointIndex - 1 >= 0 && InputKey <= GetInputKeyValueAtSplinePoint(PointIndex - 1)))
2283   Вызывает UE_LOGF(LogSplineComponent, Warning, "Input Key change would reorder the spline, ignoring!")
2284   Завершает вызов без значения
2287 Записывает в WarninglessSplineCurves().Position.Points[PointIndex].InVal значение InputKey
2288 Записывает в WarninglessSplineCurves().Rotation.Points[PointIndex].InVal значение InputKey
2289 Записывает в WarninglessSplineCurves().Scale.Points[PointIndex].InVal значение InputKey
2291 Если (FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2293   Вызывает TangentSpline->SetParameterAtIndex(PointIndex, InputKey)
2296 Если (bUpdateSpline)
2298   Вызывает UpdateSpline()
```

<a id="sym-1323105"></a>

## USplineComponent::GetSplinePointAt

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2302 · function

```
FSplinePoint USplineComponent::GetSplinePointAt(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2302–2313

```
2304 Записывает в PointIndex значение GetClampedIndex(PointIndex)
2306 Возвращает FSplinePoint(GetInputKeyValueAtSplinePoint(PointIndex), GetLocationAtSplinePoint(PointIndex, CoordinateSpace), GetArriveTangentAtSplinePoint(PointIndex, CoordinateSpace), GetLeaveTangentAtSplinePoint(PointIndex, CoordinateSpace), GetRotationAtSplinePoint(PointIndex, CoordinateSpace), GetScaleAtSplinePoint(PointIndex), GetSplinePointType(PointIndex))
```

<a id="sym-1323106"></a>

## USplineComponent::GetLocationAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2315 · function

```
FVector USplineComponent::GetLocationAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2315–2340

```
2317 Если (GetNumberOfSplinePoints() == 0)
2319   Возвращает FVector::ZeroVector
2322 Записывает в PointIndex значение GetClampedIndex(PointIndex)
2324 Объявляет — FVector Location = FVector::Zero();
2325 Если (ShouldUseSplineCurves())
2327   Записывает в Location значение WarninglessSplineCurves().Position.Points[PointIndex].OutVal
2329 Иначе
2329   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2331     Записывает в Location значение TangentSpline->GetLocation(PointIndex)
2333   Иначе
2335     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2336     Возвращает Location
2339 Возвращает (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().TransformPosition(Location) : Location
```

<a id="sym-1323107"></a>

## USplineComponent::GetDirectionAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2342 · function

```
FVector USplineComponent::GetDirectionAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2342–2345

```
2344 Возвращает GetTangentAtSplinePoint(PointIndex, CoordinateSpace).GetSafeNormal()
```

<a id="sym-1323108"></a>

## USplineComponent::GetTangentAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2347 · function

```
FVector USplineComponent::GetTangentAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

Возвращает результат GetLeaveTangentAtSplinePoint с аргументами PointIndex, CoordinateSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2347–2350

```
2349 Возвращает GetLeaveTangentAtSplinePoint(PointIndex, CoordinateSpace)
```

<a id="sym-1323109"></a>

## USplineComponent::GetArriveTangentAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2352 · function

```
FVector USplineComponent::GetArriveTangentAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2352–2378

```
2354 Если (GetNumberOfSplinePoints() == 0)
2356   Возвращает FVector::ForwardVector
2359 Записывает в PointIndex значение GetClampedIndex(PointIndex)
2361 Объявляет — FVector Tangent = FVector::ZeroVector;
2363 Если (ShouldUseSplineCurves())
2365   Записывает в Tangent значение WarninglessSplineCurves().Position.Points[PointIndex].ArriveTangent
2367 Иначе
2367   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2369     Записывает в Tangent значение TangentSpline->GetInTangent(PointIndex)
2371   Иначе
2373     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2374     Возвращает Tangent
2377 Возвращает (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().TransformVector(Tangent) : Tangent
```

<a id="sym-1323110"></a>

## USplineComponent::GetLeaveTangentAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2380 · function

```
FVector USplineComponent::GetLeaveTangentAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2380–2406

```
2382 Если (GetNumberOfSplinePoints() == 0)
2384   Возвращает FVector::ForwardVector
2387 Записывает в PointIndex значение GetClampedIndex(PointIndex)
2389 Объявляет — FVector Tangent = FVector::ZeroVector;
2391 Если (ShouldUseSplineCurves())
2393   Записывает в Tangent значение WarninglessSplineCurves().Position.Points[PointIndex].LeaveTangent
2395 Иначе
2395   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2397     Записывает в Tangent значение TangentSpline->GetOutTangent(PointIndex)
2399   Иначе
2401     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2402     Возвращает Tangent
2405 Возвращает (CoordinateSpace == ESplineCoordinateSpace::World) ? GetComponentTransform().TransformVector(Tangent) : Tangent
```

<a id="sym-1323111"></a>

## USplineComponent::GetQuaternionAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2408 · function

```
FQuat USplineComponent::GetQuaternionAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2408–2411

```
2410 Возвращает GetQuaternionAtSplineInputKey(GetInputKeyValueAtSplinePoint(PointIndex), CoordinateSpace)
```

<a id="sym-1323112"></a>

## USplineComponent::GetRotationAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2413 · function

```
FRotator USplineComponent::GetRotationAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2413–2416

```
2415 Возвращает GetRotationAtSplineInputKey(GetInputKeyValueAtSplinePoint(PointIndex), CoordinateSpace)
```

<a id="sym-1323113"></a>

## USplineComponent::GetUpVectorAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2418 · function

```
FVector USplineComponent::GetUpVectorAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2418–2421

```
2420 Возвращает GetUpVectorAtSplineInputKey(GetInputKeyValueAtSplinePoint(PointIndex), CoordinateSpace)
```

<a id="sym-1323114"></a>

## USplineComponent::GetRightVectorAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2423 · function

```
FVector USplineComponent::GetRightVectorAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2423–2426

```
2425 Возвращает GetRightVectorAtSplineInputKey(GetInputKeyValueAtSplinePoint(PointIndex), CoordinateSpace)
```

<a id="sym-1323115"></a>

## USplineComponent::GetRollAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2428 · function

```
float USplineComponent::GetRollAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2428–2431

```
2430 Возвращает GetRollAtSplineInputKey(GetInputKeyValueAtSplinePoint(PointIndex), CoordinateSpace)
```

<a id="sym-1323116"></a>

## USplineComponent::GetScaleAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2433 · function

```
FVector USplineComponent::GetScaleAtSplinePoint(int32 PointIndex) const
```

AST · строки 2433–2458

```
2435 Если (GetNumberOfSplinePoints() == 0)
2437   Возвращает FVector::OneVector
2440 Записывает в PointIndex значение GetClampedIndex(PointIndex)
2442 Объявляет — FVector Scale = FVector::OneVector;
2444 Если (ShouldUseSplineCurves())
2446   Записывает в Scale значение WarninglessSplineCurves().Scale.Points[PointIndex].OutVal
2448 Иначе
2448   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2450     Записывает в Scale значение TangentSpline->GetScale(PointIndex)
2452   Иначе
2454     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2457 Возвращает Scale
```

<a id="sym-1323117"></a>

## USplineComponent::GetTransformAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2460 · function

```
FTransform USplineComponent::GetTransformAtSplinePoint(int32 PointIndex,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale) const
```

AST · строки 2460–2463

```
2462 Возвращает GetTransformAtSplineInputKey(GetInputKeyValueAtSplinePoint(PointIndex), CoordinateSpace, bUseScale)
```

<a id="sym-1323118"></a>

## USplineComponent::GetLocationAndTangentAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2465 · function

```
void USplineComponent::GetLocationAndTangentAtSplinePoint(int32 PointIndex,FVector & Location,FVector & Tangent,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2465–2470

```
2467 Объявляет — const float InputKey = GetInputKeyValueAtSplinePoint(PointIndex);
2468 Записывает в Location значение GetLocationAtSplineInputKey(InputKey, CoordinateSpace)
2469 Записывает в Tangent значение GetTangentAtSplineInputKey(InputKey, CoordinateSpace)
```

<a id="sym-1323119"></a>

## USplineComponent::GetDistanceAlongSplineAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2472 · function

```
float USplineComponent::GetDistanceAlongSplineAtSplinePoint(int32 PointIndex) const
```

AST · строки 2472–2504

```
2474 Если (IsClosedLoop() && PointIndex == GetNumberOfSplinePoints())
2477   Возвращает GetSplineLength()
2480 Если (ShouldUseSplineCurves())
2482   Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2483   Объявляет — const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1;
2484   Объявляет — const int32 NumReparamPoints = WarninglessSplineCurves().ReparamTable.Points.Num();
2488   Если ((PointIndex >= 0) && (PointIndex < NumSegments + 1) && ((PointIndex * ReparamStepsPerSegment) < NumReparamPoints))
2490     Возвращает WarninglessSplineCurves().ReparamTable.Points[PointIndex * ReparamStepsPerSegment].InVal
2493 Иначе
2493   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2495     Объявляет — const float ParameterAtIndex = TangentSpline->GetParameterAtIndex(PointIndex);
2496     Возвращает TangentSpline->GetDistanceAtParameter(ParameterAtIndex)
2498   Иначе
2500     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2503 Возвращает 0.0f
```

<a id="sym-1323120"></a>

## FSplineCurves::GetSplineLength

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2506 · function

```
float FSplineCurves::GetSplineLength() const
```

AST · строки 2506–2517

```
2508 Объявляет — const int32 NumPoints = ReparamTable.Points.Num();
2511 Если (NumPoints > 0)
2513   Возвращает ReparamTable.Points.Last().InVal
2516 Возвращает 0.0f
```

<a id="sym-1323121"></a>

## USplineComponent::GetSplineLength

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2519 · function

```
float USplineComponent::GetSplineLength() const
```

AST · строки 2519–2535

```
2521 Если (ShouldUseSplineCurves())
2523   Возвращает WarninglessSplineCurves().GetSplineLength()
2525 Иначе
2525   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2527     Объявляет — const float MaxParameter = TangentSpline->GetParameterSpace().Max;
2528     Возвращает TangentSpline->GetDistanceAtParameter(MaxParameter)
2530   Иначе
2532     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2533     Возвращает 0.f
```

<a id="sym-1323122"></a>

## USplineComponent::SetDefaultUpVector

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2537 · function

```
void USplineComponent::SetDefaultUpVector(const FVector & UpVector,ESplineCoordinateSpace::Type CoordinateSpace)
```

AST · строки 2537–2551

```
2539 Если (CoordinateSpace == ESplineCoordinateSpace::World)
2541   Записывает в DefaultUpVector значение GetComponentTransform().InverseTransformVector(UpVector)
2543 Иначе
2545   Записывает в DefaultUpVector значение UpVector
2548 Вызывает UpdateSpline()
2550 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323123"></a>

## USplineComponent::GetDefaultUpVector

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2553 · function

```
FVector USplineComponent::GetDefaultUpVector(ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2553–2563

```
2555 Если (CoordinateSpace == ESplineCoordinateSpace::World)
2557   Возвращает GetComponentTransform().TransformVector(DefaultUpVector)
2559 Иначе
2561   Возвращает DefaultUpVector
```

<a id="sym-1323124"></a>

## USplineComponent::GetInputKeyAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2565 · function

```
float USplineComponent::GetInputKeyAtDistanceAlongSpline(float Distance) const
```

Возвращает результат GetTimeAtDistanceAlongSpline с аргументами Distance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2565–2568

```
2567 Возвращает GetTimeAtDistanceAlongSpline(Distance)
```

<a id="sym-1323125"></a>

## USplineComponent::GetInputKeyValueAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2570 · function

```
float USplineComponent::GetInputKeyValueAtTime(float Time) const
```

AST · строки 2570–2574

```
2572 Объявляет — float T = Duration > 0.f ? FMath::Clamp(Time, 0.f, Duration) / Duration : 0.f;
2573 Возвращает GetInputKeyRange().Interpolate(T)
```

<a id="sym-1323126"></a>

## USplineComponent::GetInputKeyValueAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2576 · function

```
float USplineComponent::GetInputKeyValueAtDistanceAlongSpline(float Distance) const
```

AST · строки 2576–2598

```
2578 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2580 Если (NumPoints < 2)
2582   Возвращает 0.0f
2585 Если (ShouldUseSplineCurves())
2587   Возвращает WarninglessSplineCurves().ReparamTable.Eval(Distance, 0.0f)
2589 Иначе
2589   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2591     Возвращает TangentSpline->GetParameterAtDistance(Distance)
2593   Иначе
2595     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2596     Возвращает 0.f
```

<a id="sym-1323127"></a>

## USplineComponent::GetTimeAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2600 · function

```
float USplineComponent::GetTimeAtDistanceAlongSpline(float Distance) const
```

AST · строки 2600–2626

```
2602 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
2604 Если (NumPoints < 2)
2606   Возвращает 0.0f
2609 Объявляет — float Param;
2610 Если (ShouldUseSplineCurves())
2612   Записывает в Param значение WarninglessSplineCurves().ReparamTable.Eval(Distance, 0.0f)
2614 Иначе
2614   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2616     Записывает в Param значение TangentSpline->GetParameterAtDistance(Distance)
2618   Иначе
2620     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2621     Возвращает 0.f
2625 Возвращает UE::Geometry::FInterval1f(0.f, Duration).Interpolate(GetInputKeyRange().GetT(Param))
```

<a id="sym-1323128"></a>

## USplineComponent::GetLocationAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2628 · function

```
FVector USplineComponent::GetLocationAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2628–2632

```
2630 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2631 Возвращает GetLocationAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323129"></a>

## USplineComponent::GetTangentAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2634 · function

```
FVector USplineComponent::GetTangentAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2634–2638

```
2636 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2637 Возвращает GetTangentAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323130"></a>

## USplineComponent::GetDirectionAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2641 · function

```
FVector USplineComponent::GetDirectionAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2641–2645

```
2643 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2644 Возвращает GetDirectionAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323131"></a>

## USplineComponent::GetQuaternionAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2647 · function

```
FQuat USplineComponent::GetQuaternionAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2647–2651

```
2649 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2650 Возвращает GetQuaternionAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323132"></a>

## USplineComponent::GetRotationAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2653 · function

```
FRotator USplineComponent::GetRotationAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2653–2657

```
2655 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2656 Возвращает GetRotationAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323133"></a>

## USplineComponent::GetUpVectorAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2659 · function

```
FVector USplineComponent::GetUpVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2659–2663

```
2661 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2662 Возвращает GetUpVectorAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323134"></a>

## USplineComponent::GetRightVectorAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2665 · function

```
FVector USplineComponent::GetRightVectorAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2665–2669

```
2667 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2668 Возвращает GetRightVectorAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323135"></a>

## USplineComponent::GetRollAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2671 · function

```
float USplineComponent::GetRollAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2671–2675

```
2673 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2674 Возвращает GetRollAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323136"></a>

## USplineComponent::GetScaleAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2677 · function

```
FVector USplineComponent::GetScaleAtDistanceAlongSpline(float Distance) const
```

AST · строки 2677–2681

```
2679 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2680 Возвращает GetScaleAtSplineInputKey(Param)
```

<a id="sym-1323137"></a>

## USplineComponent::GetTransformAtDistanceAlongSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2683 · function

```
FTransform USplineComponent::GetTransformAtDistanceAlongSpline(float Distance,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale) const
```

AST · строки 2683–2687

```
2685 Объявляет — const float Param = GetInputKeyValueAtDistanceAlongSpline(Distance);
2686 Возвращает GetTransformAtSplineInputKey(Param, CoordinateSpace, bUseScale)
```

<a id="sym-1323138"></a>

## USplineComponent::GetLocationAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2689 · function

```
FVector USplineComponent::GetLocationAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2689–2704

```
2691 Если (Duration == 0.0f)
2693   Возвращает FVector::ZeroVector
2696 Если (bUseConstantVelocity)
2698   Возвращает GetLocationAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2700 Иначе
2702   Возвращает GetLocationAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323139"></a>

## USplineComponent::GetDirectionAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2706 · function

```
FVector USplineComponent::GetDirectionAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2706–2721

```
2708 Если (Duration == 0.0f)
2710   Возвращает FVector::ZeroVector
2713 Если (bUseConstantVelocity)
2715   Возвращает GetDirectionAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2717 Иначе
2719   Возвращает GetDirectionAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323140"></a>

## USplineComponent::GetTangentAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2723 · function

```
FVector USplineComponent::GetTangentAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2723–2738

```
2725 Если (Duration == 0.0f)
2727   Возвращает FVector::ZeroVector
2730 Если (bUseConstantVelocity)
2732   Возвращает GetTangentAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2734 Иначе
2736   Возвращает GetTangentAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323141"></a>

## USplineComponent::GetRotationAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2740 · function

```
FRotator USplineComponent::GetRotationAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2740–2755

```
2742 Если (Duration == 0.0f)
2744   Возвращает FRotator::ZeroRotator
2747 Если (bUseConstantVelocity)
2749   Возвращает GetRotationAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2751 Иначе
2753   Возвращает GetRotationAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323142"></a>

## USplineComponent::GetQuaternionAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2757 · function

```
FQuat USplineComponent::GetQuaternionAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2757–2772

```
2759 Если (Duration == 0.0f)
2761   Возвращает FQuat::Identity
2764 Если (bUseConstantVelocity)
2766   Возвращает GetQuaternionAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2768 Иначе
2770   Возвращает GetQuaternionAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323143"></a>

## USplineComponent::GetUpVectorAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2774 · function

```
FVector USplineComponent::GetUpVectorAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2774–2789

```
2776 Если (Duration == 0.0f)
2778   Возвращает FVector::ZeroVector
2781 Если (bUseConstantVelocity)
2783   Возвращает GetUpVectorAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2785 Иначе
2787   Возвращает GetUpVectorAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323144"></a>

## USplineComponent::GetRightVectorAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2791 · function

```
FVector USplineComponent::GetRightVectorAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2791–2806

```
2793 Если (Duration == 0.0f)
2795   Возвращает FVector::ZeroVector
2798 Если (bUseConstantVelocity)
2800   Возвращает GetRightVectorAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2802 Иначе
2804   Возвращает GetRightVectorAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323145"></a>

## USplineComponent::GetRollAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2808 · function

```
float USplineComponent::GetRollAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity) const
```

AST · строки 2808–2823

```
2810 Если (Duration == 0.0f)
2812   Возвращает 0.0f
2815 Если (bUseConstantVelocity)
2817   Возвращает GetRollAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace)
2819 Иначе
2821   Возвращает GetRollAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace)
```

<a id="sym-1323146"></a>

## USplineComponent::GetTransformAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2825 · function

```
FTransform USplineComponent::GetTransformAtTime(float Time,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseConstantVelocity,bool bUseScale) const
```

AST · строки 2825–2840

```
2827 Если (Duration == 0.0f)
2829   Возвращает FTransform::Identity
2832 Если (bUseConstantVelocity)
2834   Возвращает GetTransformAtDistanceAlongSpline(Time / Duration * GetSplineLength(), CoordinateSpace, bUseScale)
2836 Иначе
2838   Возвращает GetTransformAtSplineInputKey(GetInputKeyValueAtTime(Time), CoordinateSpace, bUseScale)
```

<a id="sym-1323147"></a>

## USplineComponent::GetScaleAtTime

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2842 · function

```
FVector USplineComponent::GetScaleAtTime(float Time,bool bUseConstantVelocity) const
```

AST · строки 2842–2857

```
2844 Если (Duration == 0.0f)
2846   Возвращает FVector(1.0f)
2849 Если (bUseConstantVelocity)
2851   Возвращает GetScaleAtDistanceAlongSpline(Time / Duration * GetSplineLength())
2853 Иначе
2855   Возвращает GetScaleAtSplineInputKey(GetInputKeyValueAtTime(Time))
```

<a id="sym-1323148"></a>

## USplineComponent::FindInputKeyClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2859 · function

```
float USplineComponent::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

AST · строки 2859–2877

```
2861 Объявляет — const FVector LocalLocation = GetComponentTransform().InverseTransformPosition(WorldLocation);
2862 Объявляет — float Dummy;
2864 Если (ShouldUseSplineCurves())
2866   Возвращает WarninglessSplineCurves().Position.FindNearest(LocalLocation, Dummy)
2868 Иначе
2868   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2870     Возвращает TangentSpline->FindNearest(LocalLocation, Dummy)
2872   Иначе
2874     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2875     Возвращает 0.f
```

<a id="sym-1323149"></a>

## USplineComponent::FindInputKeyOnSegmentClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2879 · function

```
float USplineComponent::FindInputKeyOnSegmentClosestToWorldLocation(const FVector & WorldLocation,int32 Index) const
```

AST · строки 2879–2897

```
2881 Объявляет — const FVector LocalLocation = GetComponentTransform().InverseTransformPosition(WorldLocation);
2882 Объявляет — float Dummy;
2884 Если (ShouldUseSplineCurves())
2886   Возвращает WarninglessSplineCurves().Position.FindNearestOnSegment(LocalLocation, Index, Dummy)
2888 Иначе
2888   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
2890     Возвращает TangentSpline->FindNearestOnSegment(LocalLocation, Index, Dummy)
2892   Иначе
2894     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
2895     Возвращает 0.f
```

<a id="sym-1323150"></a>

## USplineComponent::FindLocationClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2899 · function

```
FVector USplineComponent::FindLocationClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2899–2903

```
2901 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2902 Возвращает GetLocationAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323151"></a>

## USplineComponent::FindDirectionClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2905 · function

```
FVector USplineComponent::FindDirectionClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2905–2909

```
2907 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2908 Возвращает GetDirectionAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323152"></a>

## USplineComponent::FindTangentClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2911 · function

```
FVector USplineComponent::FindTangentClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2911–2915

```
2913 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2914 Возвращает GetTangentAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323153"></a>

## USplineComponent::FindQuaternionClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2917 · function

```
FQuat USplineComponent::FindQuaternionClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2917–2921

```
2919 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2920 Возвращает GetQuaternionAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323154"></a>

## USplineComponent::FindRotationClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2923 · function

```
FRotator USplineComponent::FindRotationClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2923–2927

```
2925 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2926 Возвращает GetRotationAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323155"></a>

## USplineComponent::FindUpVectorClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2929 · function

```
FVector USplineComponent::FindUpVectorClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2929–2933

```
2931 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2932 Возвращает GetUpVectorAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323156"></a>

## USplineComponent::FindRightVectorClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2935 · function

```
FVector USplineComponent::FindRightVectorClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2935–2939

```
2937 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2938 Возвращает GetRightVectorAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323157"></a>

## USplineComponent::FindRollClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2941 · function

```
float USplineComponent::FindRollClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace) const
```

AST · строки 2941–2945

```
2943 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2944 Возвращает GetRollAtSplineInputKey(Param, CoordinateSpace)
```

<a id="sym-1323158"></a>

## USplineComponent::FindScaleClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2947 · function

```
FVector USplineComponent::FindScaleClosestToWorldLocation(const FVector & WorldLocation) const
```

AST · строки 2947–2951

```
2949 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2950 Возвращает GetScaleAtSplineInputKey(Param)
```

<a id="sym-1323159"></a>

## USplineComponent::FindTransformClosestToWorldLocation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2953 · function

```
FTransform USplineComponent::FindTransformClosestToWorldLocation(const FVector & WorldLocation,ESplineCoordinateSpace::Type CoordinateSpace,bool bUseScale) const
```

AST · строки 2953–2957

```
2955 Объявляет — const float Param = FindInputKeyClosestToWorldLocation(WorldLocation);
2956 Возвращает GetTransformAtSplineInputKey(Param, CoordinateSpace, bUseScale)
```

<a id="sym-1323160"></a>

## USplineComponent::DivideSplineIntoPolylineRecursiveWithDistances

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2959 · function

```
bool USplineComponent::DivideSplineIntoPolylineRecursiveWithDistances(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

Возвращает результат ConvertSplineToPolyline_InDistanceRange с аргументами CoordinateSpace, MaxSquareDistanceFromSpline, StartDistanceAlongSpline, EndDistanceAlongSpline, OutPoints, OutDistancesAlongSpline, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2959–2962

```
2961 Возвращает ConvertSplineToPolyline_InDistanceRange(CoordinateSpace, MaxSquareDistanceFromSpline, StartDistanceAlongSpline, EndDistanceAlongSpline, OutPoints, OutDistancesAlongSpline, false)
```

<a id="sym-1323161"></a>

## USplineComponent::DivideSplineIntoPolylineRecursiveWithDistancesHelper

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 2964 · function

```
bool USplineComponent::DivideSplineIntoPolylineRecursiveWithDistancesHelper(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

AST с фрагментами · строки 2964–3011

```
2966 Объявляет — double Dist = EndDistanceAlongSpline - StartDistanceAlongSpline;
2967 Если (Dist <= 0.0f)
2969   Возвращает false
2971 Объявляет — double MiddlePointDistancAlongSpline = StartDistanceAlongSpline + Dist / 2.0f;
2972 Объявляет — FVector Samples[3];
2973 Записывает в Samples[0] значение GetLocationAtDistanceAlongSpline(StartDistanceAlongSpline, CoordinateSpace)
2974 Записывает в Samples[1] значение GetLocationAtDistanceAlongSpline(MiddlePointDistancAlongSpline, CoordinateSpace)
2975 Записывает в Samples[2] значение GetLocationAtDistanceAlongSpline(EndDistanceAlongSpline, CoordinateSpace)
2977 Если (FMath::PointDistToSegmentSquared(Samples[1], Samples[0], Samples[2]) > MaxSquareDistanceFromSpline)
2979   Объявляет — TArray<FVector> NewPoints[2];
2980   Объявляет — TArray<double> NewDistancesAlongSpline[2];
2981   Вызывает DivideSplineIntoPolylineRecursiveWithDistancesHelper(StartDistanceAlongSpline, MiddlePointDistancAlongSpline, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints[0], NewDistancesAlongSpline[0])
2982   Вызывает DivideSplineIntoPolylineRecursiveWithDistancesHelper(MiddlePointDistancAlongSpline, EndDistanceAlongSpline, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints[1], NewDistancesAlongSpline[1])
2983   Если ((NewPoints[0].Num() > 0) && (NewPoints[1].Num() > 0))
2985     Вызывает check(NewPoints[0].Last() == NewPoints[1][0])
2986     Вызывает check(NewDistancesAlongSpline[0].Last() == NewDistancesAlongSpline[1][0])
2987     Вызывает NewPoints[0].RemoveAt(NewPoints[0].Num() - 1)
2988     Вызывает NewDistancesAlongSpline[0].RemoveAt(NewDistancesAlongSpline[0].Num() - 1)
2990   Вызывает NewPoints[0].Append(NewPoints[1])
2991   Вызывает NewDistancesAlongSpline[0].Append(NewDistancesAlongSpline[1])
2992   Вызывает OutPoints.Append(NewPoints[0])
2993   Вызывает OutDistancesAlongSpline.Append(NewDistancesAlongSpline[0])
2995 Иначе
2998   Вызывает OutPoints.Add(Samples[0])
2999   Вызывает OutDistancesAlongSpline.Add(StartDistanceAlongSpline)
3001   Если (Samples[0] != Samples[2])
3003     Вызывает OutPoints.Add(Samples[2])
3004     Вызывает OutDistancesAlongSpline.Add(EndDistanceAlongSpline)
3009 Вызывает check(OutPoints.Num() == OutDistancesAlongSpline.Num()) return (OutPoints.Num() > 0)
```

<a id="sym-1323162"></a>

## USplineComponent::DivideSplineIntoPolylineRecursiveHelper

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3013 · function

```
bool USplineComponent::DivideSplineIntoPolylineRecursiveHelper(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

AST · строки 3013–3017

```
3015 Объявляет — TArray<double> DummyDistancesAlongSpline;
3016 Возвращает DivideSplineIntoPolylineRecursiveWithDistancesHelper(StartDistanceAlongSpline, EndDistanceAlongSpline, CoordinateSpace, MaxSquareDistanceFromSpline, OutPoints, DummyDistancesAlongSpline)
```

<a id="sym-1323163"></a>

## USplineComponent::DivideSplineIntoPolylineRecursive

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3019 · function

```
bool USplineComponent::DivideSplineIntoPolylineRecursive(float StartDistanceAlongSpline,float EndDistanceAlongSpline,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

AST · строки 3019–3023

```
3021 Объявляет — TArray<double> DummyDistancesAlongSpline;
3022 Возвращает ConvertSplineToPolyline_InDistanceRange(CoordinateSpace, MaxSquareDistanceFromSpline, StartDistanceAlongSpline, EndDistanceAlongSpline, OutPoints, DummyDistancesAlongSpline, false)
```

<a id="sym-1323164"></a>

## USplineComponent::ConvertSplineSegmentToPolyLine

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3025 · function

```
bool USplineComponent::ConvertSplineSegmentToPolyLine(int32 SplinePointStartIndex,ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

AST · строки 3025–3062

```
3027 Вызывает OutPoints.Empty()
3029 Объявляет — const double StartDist = GetDistanceAlongSplineAtSplinePoint(SplinePointStartIndex);
3030 Объявляет — const double StopDist = GetDistanceAlongSplineAtSplinePoint(SplinePointStartIndex + 1);
3032 Объявляет — const int32 NumLines = 2;
3033 Объявляет — double Dist = StopDist - StartDist;
3034 Объявляет — double SubstepSize = Dist / NumLines;
3035 Если (SubstepSize == 0.0)
3038   Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(StopDist, CoordinateSpace))
3039   Возвращает true
3042 Объявляет — double SubstepStartDist = StartDist;
3043 Цикл — for (int32 i = 0; i < NumLines; ++i)
3045   Объявляет — double SubstepEndDist = SubstepStartDist + SubstepSize;
3046   Объявляет — TArray<FVector> NewPoints;
3048   Если (DivideSplineIntoPolylineRecursiveHelper(SubstepStartDist, SubstepEndDist, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints))
3050     Если (OutPoints.Num() > 0)
3052       Вызывает check(OutPoints.Last() == NewPoints[0])
3053       Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
3055     Вызывает OutPoints.Append(NewPoints)
3058   Записывает в SubstepStartDist значение SubstepEndDist
3061 Возвращает (OutPoints.Num() > 0)
```

<a id="sym-1323165"></a>

## USplineComponent::ConvertSplineToPolyLine

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3064 · function

```
bool USplineComponent::ConvertSplineToPolyLine(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints) const
```

AST · строки 3064–3085

```
3066 Объявляет — int32 NumSegments = GetNumberOfSplineSegments();
3067 Вызывает OutPoints.Empty()
3068 Вызывает OutPoints.Reserve(NumSegments * 2)
3070 Объявляет — TArray<FVector> SegmentPoints;
3071 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
3073   Если (ConvertSplineSegmentToPolyLine(SegmentIndex, CoordinateSpace, MaxSquareDistanceFromSpline, SegmentPoints))
3075     Если (OutPoints.Num() > 0)
3077       Вызывает check(OutPoints.Last() == SegmentPoints[0])
3078       Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
3080     Вызывает OutPoints.Append(SegmentPoints)
3084 Возвращает (OutPoints.Num() > 0)
```

<a id="sym-1323166"></a>

## USplineComponent::ConvertSplineToPolyLineWithDistances

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3087 · function

```
bool USplineComponent::ConvertSplineToPolyLineWithDistances(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline) const
```

AST · строки 3087–3090

```
3089 Возвращает ConvertSplineToPolyline_InDistanceRange(CoordinateSpace, MaxSquareDistanceFromSpline, 0, GetSplineLength(), OutPoints, OutDistancesAlongSpline, false)
```

<a id="sym-1323167"></a>

## USplineComponent::ConvertSplineToPolyline_InDistanceRange

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3092 · function

```
bool USplineComponent::ConvertSplineToPolyline_InDistanceRange(ESplineCoordinateSpace::Type CoordinateSpace,const float InMaxSquareDistanceFromSpline,float RangeStart,float RangeEnd,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline,bool bAllowWrappingIfClosed) const
```

AST · строки 3092–3257

```
3094 Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
3095 Если (NumPoints == 0)
3097   Возвращает false
3099 Объявляет — const int32 NumSegments = GetNumberOfSplineSegments();
3101 Объявляет — float SplineLength = GetSplineLength();
3102 Если (SplineLength <= 0)
3104   Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(0, CoordinateSpace))
3105   Вызывает OutDistancesAlongSpline.Add(0)
3106   Возвращает false
3110 Объявляет — const float MaxSquareDistanceFromSpline = FMath::Max(UE_SMALL_NUMBER, InMaxSquareDistanceFromSpline);
3113 Объявляет — bool bNeedsWrap = false;
3114 Если (!bClosedLoop || !bAllowWrappingIfClosed)
3116   Записывает в RangeStart значение FMath::Clamp(RangeStart, 0, SplineLength)
3117   Записывает в RangeEnd значение FMath::Clamp(RangeEnd, 0, SplineLength)
3119 Иначе
3119   Если (RangeStart < 0 || RangeEnd > SplineLength)
3121     Записывает в bNeedsWrap значение true
3123 Если (RangeStart > RangeEnd)
3125   Возвращает false
3129 Объявляет — int32 EstimatedPoints = 2 * NumSegments * static_cast<int32>((RangeEnd - RangeStart) / SplineLength);
3130 Вызывает OutPoints.Empty()
3131 Вызывает OutPoints.Reserve(EstimatedPoints)
3132 Вызывает OutDistancesAlongSpline.Empty()
3133 Вызывает OutDistancesAlongSpline.Reserve(EstimatedPoints)
3135 Если (RangeStart == RangeEnd)
3137   Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(RangeStart, CoordinateSpace))
3138   Вызывает OutDistancesAlongSpline.Add(RangeStart)
3139   Возвращает true
3143 Если (bNeedsWrap)
3145   Объявляет — float TotalRange = RangeEnd - RangeStart;
3146   Объявляет — auto WrapDistance = [SplineLength](float Distance, int32& LoopIdx) -> float { LoopIdx = FMath::FloorToInt32(Distance / SplineLength); float WrappedDistance = FMath::Fmod(Distance, SplineLength); if (WrappedDistance < 0) { WrappedDistance += SplineLength; } return WrappedDistance; };
3156   Объявляет — int32 StartLoopIdx, EndLoopIdx;
3157   Объявляет — float WrappedStart = WrapDistance(RangeStart, StartLoopIdx);
3158   Объявляет — float WrappedEnd = WrapDistance(RangeEnd, EndLoopIdx);
3159   Объявляет — float WrappedLoc = WrappedStart;
3160   Объявляет — bool bHasAdded = false;
3161   Цикл — for (int32 LoopIdx = StartLoopIdx; LoopIdx <= EndLoopIdx; ++LoopIdx)
3163     Если (bHasAdded && ensure(OutPoints.Num()))
3165       Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1, EAllowShrinking::No)
3166       Вызывает OutDistancesAlongSpline.RemoveAt(OutDistancesAlongSpline.Num() - 1, EAllowShrinking::No)
3168     Объявляет — float EndLoc = LoopIdx == EndLoopIdx ? WrappedEnd : SplineLength;
3170     Объявляет — TArray<FVector> Points;
3171     Объявляет — TArray<double> Distances;
3172     Вызывает ConvertSplineToPolyline_InDistanceRange(CoordinateSpace, MaxSquareDistanceFromSpline, WrappedLoc, EndLoc, Points, Distances, false)
3173     Вызывает OutPoints.Append(Points)
3174     Вызывает OutDistancesAlongSpline.Append(Distances)
3176     Записывает в bHasAdded значение true
3177     Записывает в WrappedLoc значение 0
3179   Возвращает bHasAdded
3182 Объявляет — int32 SegmentStart;
3183 Объявляет — int32 SegmentEnd;
3184 Если (ShouldUseSplineCurves())
3186   Объявляет — int32 StartIndex = WarninglessSplineCurves().ReparamTable.GetPointIndexForInputValue(RangeStart);
3187   Объявляет — int32 EndIndex = WarninglessSplineCurves().ReparamTable.GetPointIndexForInputValue(RangeEnd);
3188   Записывает в SegmentStart значение StartIndex / ReparamStepsPerSegment
3189   Записывает в SegmentEnd значение FMath::Min(NumSegments, 1 + EndIndex / ReparamStepsPerSegment)
3191 Иначе
3191   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
3193     Объявляет — const float RangeStartParam = GetInputKeyValueAtDistanceAlongSpline(RangeStart);
3194     Объявляет — const float RangeEndParam = GetInputKeyValueAtDistanceAlongSpline(RangeEnd);
3196     Записывает в SegmentStart значение TangentSpline->GetIndexAtParameter(RangeStartParam)
3197     Записывает в SegmentEnd значение FMath::Min(NumSegments, 1 + TangentSpline->GetIndexAtParameter(RangeEndParam))
3199   Иначе
3201     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
3202     Возвращает false
3205 Объявляет — TArray<FVector> NewPoints;
3206 Объявляет — TArray<double> NewDistances;
3207 Цикл — for (int32 SegmentIndex = SegmentStart; SegmentIndex < SegmentEnd; ++SegmentIndex)
3209   Если (SegmentIndex == INDEX_NONE)
3211     Переходит к следующей итерации — continue;
3215   Объявляет — double StartDist = FMath::Max(RangeStart, GetDistanceAlongSplineAtSplinePoint(SegmentIndex));
3216   Объявляет — double StopDist = FMath::Min(RangeEnd, GetDistanceAlongSplineAtSplinePoint(SegmentIndex + 1));
3217   Объявляет — bool bIsLast = SegmentIndex + 1 == SegmentEnd;
3219   Объявляет — const int32 NumLines = 2;
3220   Объявляет — double Dist = StopDist - StartDist;
3221   Объявляет — double SubstepSize = Dist / NumLines;
3222   Если (SubstepSize == 0.0)
3225     Если (bIsLast)
3227       Вызывает OutPoints.Add(GetLocationAtDistanceAlongSpline(StopDist, CoordinateSpace))
3228       Вызывает OutDistancesAlongSpline.Add(StopDist)
3230     Переходит к следующей итерации — continue;
3233   Объявляет — double SubstepStartDist = StartDist;
3234   Цикл — for (int32 i = 0; i < NumLines; ++i)
3236     Объявляет — double SubstepEndDist = SubstepStartDist + SubstepSize;
3237     Вызывает NewPoints.Reset()
3238     Вызывает NewDistances.Reset()
3240     Если (DivideSplineIntoPolylineRecursiveWithDistancesHelper(SubstepStartDist, SubstepEndDist, CoordinateSpace, MaxSquareDistanceFromSpline, NewPoints, NewDistances))
3242       Если (OutPoints.Num() > 0)
3244         Вызывает check(OutPoints.Last() == NewPoints[0])
3245         Вызывает OutPoints.RemoveAt(OutPoints.Num() - 1)
3246         Вызывает OutDistancesAlongSpline.RemoveAt(OutDistancesAlongSpline.Num() - 1)
3248       Вызывает OutPoints.Append(NewPoints)
3249       Вызывает OutDistancesAlongSpline.Append(NewDistances)
3252     Записывает в SubstepStartDist значение SubstepEndDist
3256 Возвращает !OutPoints.IsEmpty()
```

<a id="sym-1323168"></a>

## USplineComponent::ConvertSplineToPolyline_InDistanceRange::__anon64ba132b0402

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3147 · function

```
float USplineComponent::ConvertSplineToPolyline_InDistanceRange::__anon64ba132b0402(float Distance, int32& LoopIdx)
```

Лямбда AST · строки 3147–3155

```
3146 Захват лямбды — [SplineLength]
3148 Записывает в LoopIdx значение FMath::FloorToInt32(Distance / SplineLength)
3149 Объявляет — float WrappedDistance = FMath::Fmod(Distance, SplineLength);
3150 Если (WrappedDistance < 0)
3152   Обновляет WrappedDistance операцией += с SplineLength
3154 Возвращает WrappedDistance
```

<a id="sym-1323169"></a>

## USplineComponent::ConvertSplineToPolyline_InTimeRange

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3259 · function

```
bool USplineComponent::ConvertSplineToPolyline_InTimeRange(ESplineCoordinateSpace::Type CoordinateSpace,const float MaxSquareDistanceFromSpline,float StartTimeAlongSpline,float EndTimeAlongSpline,bool bUseConstantVelocity,TArray<FVector> & OutPoints,TArray<double> & OutDistancesAlongSpline,bool bAllowWrappingIfClosed) const
```

AST · строки 3259–3303

```
3261 Если (GetNumberOfSplinePoints() == 0)
3263   Возвращает false
3267 Объявляет — auto TimeToDistance = [this, bUseConstantVelocity, bAllowWrappingIfClosed](float Time) -> float { float TimeFrac = Time / Duration; // fraction of spline travelled if (bUseConstantVelocity) { return TimeFrac * GetSplineLength(); } else { const int32 NumPoints = GetNumberOfSplinePoints(); const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1; // Note: 'InputKey' values correspond to the spline in parameter space, in the range of 0 to NumSegments float InputKey = TimeFrac * NumSegments; if (bClosedLoop && bAllowWrappingIfClosed) { // Note the GetDistanceAlongSplineAtSplineInputKey() requires values in the 0-NumSegments range // So we wrap (modulus) into that range, find the distance, and then translate back to the original un-wrapped range. float DistanceAtStartOfLoop = FMath::Floor(TimeFrac) * GetSplineLength(); float InRangeInputKey = FMath::Fmod(InputKey, NumSegments); if (InRangeInputKey < 0) { InRangeInputKey += NumSegments; } float DistanceWrapped = GetDistanceAlongSplineAtSplineInputKey(InRangeInputKey); return DistanceWrapped + DistanceAtStartOfLoop; } else { // If wrapping is not allowed, clamp to the valid range float ClampedInputKey = FMath::Clamp(InputKey, 0, NumSegments); return GetDistanceAlongSplineAtSplineInputKey(InputKey); } } };
3302 Возвращает ConvertSplineToPolyline_InDistanceRange(CoordinateSpace, MaxSquareDistanceFromSpline, TimeToDistance(StartTimeAlongSpline), TimeToDistance(EndTimeAlongSpline), OutPoints, OutDistancesAlongSpline, bAllowWrappingIfClosed)
```

<a id="sym-1323170"></a>

## USplineComponent::ConvertSplineToPolyline_InTimeRange::__anon64ba132b0502

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3268 · function

```
float USplineComponent::ConvertSplineToPolyline_InTimeRange::__anon64ba132b0502(float Time)
```

Лямбда AST · строки 3268–3300

```
3267 Захват лямбды — [this, bUseConstantVelocity, bAllowWrappingIfClosed]
3269 Объявляет — float TimeFrac = Time / Duration;
3270 Если (bUseConstantVelocity)
3272   Возвращает TimeFrac * GetSplineLength()
3274 Иначе
3276   Объявляет — const int32 NumPoints = GetNumberOfSplinePoints();
3277   Объявляет — const int32 NumSegments = bClosedLoop ? NumPoints : NumPoints - 1;
3279   Объявляет — float InputKey = TimeFrac * NumSegments;
3280   Если (bClosedLoop && bAllowWrappingIfClosed)
3284     Объявляет — float DistanceAtStartOfLoop = FMath::Floor(TimeFrac) * GetSplineLength();
3285     Объявляет — float InRangeInputKey = FMath::Fmod(InputKey, NumSegments);
3286     Если (InRangeInputKey < 0)
3288       Обновляет InRangeInputKey операцией += с NumSegments
3290     Объявляет — float DistanceWrapped = GetDistanceAlongSplineAtSplineInputKey(InRangeInputKey);
3291     Возвращает DistanceWrapped + DistanceAtStartOfLoop
3293   Иначе
3296     Объявляет — float ClampedInputKey = FMath::Clamp(InputKey, 0, NumSegments);
3297     Возвращает GetDistanceAlongSplineAtSplineInputKey(InputKey)
```

<a id="sym-1323171"></a>

## GetPropertyValueAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3306 · function

```
T GetPropertyValueAtSplinePoint(const USplineMetadata * Metadata,int32 Index,FName PropertyName)
```

AST · строки 3306–3324

```
3308 Если (Metadata)
3310   Если (FProperty* Property = Metadata->GetClass()->FindPropertyByName(PropertyName))
3312     Объявляет — const FInterpCurve<T>* Curve = Property->ContainerPtrToValuePtr<FInterpCurve<T>>(Metadata);
3313     Объявляет — const TArray<FInterpCurvePoint<T>>& Points = Curve->Points;
3314     Объявляет — const int32 NumPoints = Points.Num();
3315     Если (NumPoints > 0)
3317       Объявляет — const int32 ClampedIndex = FMath::Clamp(Index, 0, NumPoints - 1);
3318       Возвращает Points[ClampedIndex].OutVal
3323 Возвращает T()
```

<a id="sym-1323172"></a>

## USplineComponent::GetFloatPropertyAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3326 · function

```
float USplineComponent::GetFloatPropertyAtSplinePoint(int32 Index,FName PropertyName) const
```

AST · строки 3326–3329

```
3328 Возвращает GetPropertyValueAtSplinePoint<float>(GetSplinePointsMetadata(), Index, PropertyName)
```

<a id="sym-1323173"></a>

## USplineComponent::GetVectorPropertyAtSplinePoint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3331 · function

```
FVector USplineComponent::GetVectorPropertyAtSplinePoint(int32 Index,FName PropertyName) const
```

AST · строки 3331–3334

```
3333 Возвращает GetPropertyValueAtSplinePoint<FVector>(GetSplinePointsMetadata(), Index, PropertyName)
```

<a id="sym-1323174"></a>

## USplineComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3337 · function

```
void USplineComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 3337–3341

```
3339 Если (LineMaterial)
3339   Вызывает OutMaterials.Add(LineMaterial.Get())
3340 Если (PointMaterial)
3340   Вызывает OutMaterials.Add(PointMaterial.Get())
```

<a id="sym-1323175"></a>

## USplineComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3343 · function

```
FPrimitiveSceneProxy * USplineComponent::CreateSceneProxy()
```

AST с фрагментами · строки 3343–3831

```
3345 Операция — class FSplinePDISceneProxy final : public FPrimitiveSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FSplinePDISceneProxy(const USplineComponent* InComponent) : FPrimitiveSceneProxy(InComponent) , bDrawDebug(InComponent->bDrawDebug) , SplineInfo(InComponent->GetSplinePointsPosition()) #if WITH_EDITORONLY_DATA , LineColor(InComponent->EditorUnselectedSplineSegmentColor) #else , LineColor(FLinearColor::White) #endif {} virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER(STAT_SplineSceneProxy_GetDynamicMeshElements); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { const FSceneView* View = Views[ViewIndex]; FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex); const FMatrix& LocalToWorld = GetLocalToWorld(); // Taking into account the min and maximum drawing distance const float DistanceSqr = (View->ViewMatrices.GetViewOrigin() - LocalToWorld.GetOrigin()).SizeSquared(); if (DistanceSqr < FMath::Square(GetMinDrawDistance()) || DistanceSqr > FMath::Square(GetMaxDrawDistance())) { continue; } USplineComponent::Draw(PDI, View, SplineInfo, LocalToWorld, LineColor, SDPG_World); } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { FPrimitiveViewRelevance Result; Result.bDrawRelevance = bDrawDebug && IsShown(View) && View->Family->EngineShowFlags.Splines; Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); return Result; } virtual uint32 GetMemoryFootprint(void) const override { return sizeof *this + GetAllocatedSize(); } uint32 GetAllocatedSize(void) const { return FPrimitiveSceneProxy::GetAllocatedSize(); } private: bool bDrawDebug; FInterpCurveVector SplineInfo; FLinearColor LineColor; }
3409 Операция — class FSplineMeshSceneProxy final : public FPrimitiveSceneProxy { /** Inspired by FLineMeshBatchData and FPointMeshBatchData. */ struct FMeshBatchData { FMaterialRenderProxy* MaterialProxy = nullptr; int32 StartIndex = 0; int32 NumPrimitives = 0; int32 MinVertexIndex = 0; int32 MaxVertexIndex = 0; }; public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FSplineMeshSceneProxy(const USplineComponent* InComponent) : FPrimitiveSceneProxy(InComponent) , bDrawDebug(InComponent->bDrawDebug) , SplineInfo(InComponent->GetSplinePointsPosition()) #if WITH_EDITORONLY_DATA , LineColor(InComponent->EditorUnselectedSplineSegmentColor) #else , LineColor(FLinearColor::White) #endif , LineVertexFactory(GetScene().GetFeatureLevel(), "FSplineProxyLineVertexFactory") , PointVertexFactory(GetScene().GetFeatureLevel(), "FSplineProxyPointVertexFactory") { CSV_SCOPED_TIMING_STAT_GLOBAL(FSplineSceneProxy_FSplineSceneProxy) constexpr int32 NumStepsPerSegment = 21; const int32 NumPoints = SplineInfo.Points.Num(); const int32 NumSegments = FMath::Max(SplineInfo.bIsLooped ? NumPoints : NumPoints - 1, 0); const int32 NumLines = NumSegments * NumStepsPerSegment; const int32 NumLineVertices = NumLines * 4; const int32 NumLineIndices = NumLines * 6; const int32 NumPointVertices = NumPoints * 4; const int32 NumPointIndices = NumPoints * 6; constexpr int32 NumTextureCoordinates = 1; LineVertexBuffers.PositionVertexBuffer.Init(NumLineVertices); LineVertexBuffers.StaticMeshVertexBuffer.Init(NumLineVertices, NumTextureCoordinates); LineVertexBuffers.ColorVertexBuffer.Init(NumLineVertices); LineIndexBuffer.Indices.SetNumUninitialized(NumLineIndices); int32 LineVertexBufferIndex = 0; int32 LineIndexBufferIndex = 0; LineBatchData.MinVertexIndex = LineVertexBufferIndex; LineBatchData.MaxVertexIndex = LineVertexBufferIndex + NumLineVertices - 1; LineBatchData.StartIndex = LineIndexBufferIndex; LineBatchData.NumPrimitives = NumLines * 2; LineBatchData.MaterialProxy = InComponent->LineMaterialLifetimePtr->GetRenderProxy(); PointVertexBuffers.PositionVertexBuffer.Init(NumPointVertices); PointVertexBuffers.StaticMeshVertexBuffer.Init(NumPointVertices, NumTextureCoordinates); PointVertexBuffers.ColorVertexBuffer.Init(NumPointVertices); PointIndexBuffer.Indices.SetNumUninitialized(NumPointIndices); int32 PointVertexBufferIndex = 0; int32 PointIndexBufferIndex = 0; PointBatchData.MinVertexIndex = PointVertexBufferIndex; PointBatchData.MaxVertexIndex = PointVertexBufferIndex + NumPointVertices - 1; PointBatchData.StartIndex = PointIndexBufferIndex; PointBatchData.NumPrimitives = NumPoints * 2; PointBatchData.MaterialProxy = InComponent->PointMaterialLifetimePtr->GetRenderProxy(); auto AppendLineToBuffers = [this, &LineVertexBufferIndex, &LineIndexBufferIndex](FVector Start, FVector End, FColor Color, float Thickness, float DepthBias = 0.f) -> void { const FVector LineDirection = (End - Start).GetSafeNormal(); const FVector2f UV(Thickness, DepthBias); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 0) = static_cast<FVector3f>(Start); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 1) = static_cast<FVector3f>(End); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 2) = static_cast<FVector3f>(End); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 3) = static_cast<FVector3f>(Start); // On each end of the line, we store the line direction pointing in opposite directions so that the verts // are moved in opposite directions to make the rectangle LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 0, 0, UV); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 1, 0, UV); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 2, 0, UV); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 3, 0, UV); // The color stored in the vertices actually gets interpreted as a linear color by the material, // whereas it is more convenient for the user of the LineSet to specify colors as sRGB. So we actually // have to convert it back to linear. The ToFColor(false) call just scales back into 0-255 space. const FColor ConvertedColor = FLinearColor::FromSRGBColor(Color).ToFColor(false); LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 0) = ConvertedColor; LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 1) = ConvertedColor; LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 2) = ConvertedColor; LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 3) = ConvertedColor; LineIndexBuffer.Indices[LineIndexBufferIndex + 0] = LineVertexBufferIndex + 0; LineIndexBuffer.Indices[LineIndexBufferIndex + 1] = LineVertexBufferIndex + 1; LineIndexBuffer.Indices[LineIndexBufferIndex + 2] = LineVertexBufferIndex + 2; LineIndexBuffer.Indices[LineIndexBufferIndex + 3] = LineVertexBufferIndex + 2; LineIndexBuffer.Indices[LineIndexBufferIndex + 4] = LineVertexBufferIndex + 3; LineIndexBuffer.Indices[LineIndexBufferIndex + 5] = LineVertexBufferIndex + 0; LineVertexBufferIndex += 4; LineIndexBufferIndex += 6; }; auto AppendPointToBuffers = [this, &PointVertexBufferIndex, &PointIndexBufferIndex](FVector Position, FColor Color, float Size, float DepthBias = 0.f) -> void { const FVector2f UV(Size, DepthBias); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 0) = static_cast<FVector3f>(Position); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 1) = static_cast<FVector3f>(Position); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 2) = static_cast<FVector3f>(Position); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 3) = static_cast<FVector3f>(Position); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 0, 0, UV); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 1, 0, UV); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 2, 0, UV); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 3, 0, UV); // The color stored in the vertices actually gets interpreted as a linear color by the material, // whereas it is more convenient for the user of the LineSet to specify colors as sRGB. So we actually // have to convert it back to linear. The ToFColor(false) call just scales back into 0-255 space. const FColor ConvertedColor = FLinearColor::FromSRGBColor(Color).ToFColor(false); PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 0) = ConvertedColor; PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 1) = ConvertedColor; PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 2) = ConvertedColor; PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 3) = ConvertedColor; PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(1.0f, -1.0f, 0.0f)); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(1.0f, 1.0f, 0.0f)); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(-1.0f, 1.0f, 0.0f)); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(-1.0f, -1.0f, 0.0f)); PointIndexBuffer.Indices[PointIndexBufferIndex + 0] = PointVertexBufferIndex + 0; PointIndexBuffer.Indices[PointIndexBufferIndex + 1] = PointVertexBufferIndex + 1; PointIndexBuffer.Indices[PointIndexBufferIndex + 2] = PointVertexBufferIndex + 2; PointIndexBuffer.Indices[PointIndexBufferIndex + 3] = PointVertexBufferIndex + 2; PointIndexBuffer.Indices[PointIndexBufferIndex + 4] = PointVertexBufferIndex + 3; PointIndexBuffer.Indices[PointIndexBufferIndex + 5] = PointVertexBufferIndex + 0; PointVertexBufferIndex += 4; PointIndexBufferIndex += 6; }; for (int32 KeyIdx = 0; KeyIdx < NumSegments + 1 && NumPoints > 0; KeyIdx++) { const float InputKey = KeyIdx < SplineInfo.Points.Num() ? SplineInfo.Points[KeyIdx].InVal : SplineInfo.Points.Last().InVal + SplineInfo.LoopKeyOffset; const FVector NewKeyPos = SplineInfo.Eval(InputKey); // Draw the keypoint if (KeyIdx < NumPoints) { constexpr int32 GrabHandleSize = 6; AppendPointToBuffers(NewKeyPos, LineColor.ToFColorSRGB(), GrabHandleSize); } // If not the first keypoint, draw a line to the previous keypoint. if (KeyIdx > 0) { const FInterpCurvePoint<FVector> OldKey = SplineInfo.Points[KeyIdx - 1]; FVector OldKeyPos = OldKey.OutVal; // This initial value of 1.4f is an experimentally determined value which gives the same effective segment thickness as the // previous PDI rendering when the level editor thickness adjustment setting was at its default value (0). PDI special cases // lines of 0 thickness while our approach does not, so if we are not artificially increasing it here we will get invisible // lines by default. float SegmentLineThickness = 1.4f; #if WITH_EDITOR SegmentLineThickness += GetDefault<ULevelEditorViewportSettings>()->SplineLineThicknessAdjustment; #endif // For constant interpolation - don't draw ticks - just draw dotted line. if (SplineInfo.Points[KeyIdx - 1].InterpMode == CIM_Constant) { FVector OldPos = OldKeyPos; const FVector SegmentVector = NewKeyPos - OldKeyPos; const float SegmentLength = SegmentVector.Length(); const FVector SegmentDirection = SegmentVector.GetSafeNormal(); const float StepLength = SegmentLength / NumStepsPerSegment; const FVector SegmentStep = SegmentDirection * StepLength; for (int32 StepIdx = 1; StepIdx <= NumStepsPerSegment; StepIdx++) { const FVector NewPos = OldPos + SegmentStep; // In order to get a dashed line (which was the old behavior), we subdivide the line in the same way that we draw normal segments // but we hide every other subdivision by giving it a thickness of 0. While the fact that we render more lines than before may seem // wasteful, we do it for 2 reasons: // 1) Consistent logic for subdivision makes preallocating the vertex buffers trivial // 2) We are rendering lines in a much more efficient way than before const bool bHideLine = SplineInfo.Points[KeyIdx - 1].InterpMode == CIM_Constant && StepIdx % 2 == 0; AppendLineToBuffers(OldPos, NewPos, LineColor.ToFColorSRGB(), bHideLine ? 0.f : SegmentLineThickness); OldPos = NewPos; } } else { UE::Geometry::FInterval1f SegmentParameterRange(OldKey.InVal, InputKey); FVector OldPos = OldKeyPos; for (int32 StepIdx = 1; StepIdx <= NumStepsPerSegment; StepIdx++) { const float Key = SegmentParameterRange.Interpolate(static_cast<float>(StepIdx) / NumStepsPerSegment); const FVector NewPos = SplineInfo.Eval(Key, FVector(0)); AppendLineToBuffers(OldPos, NewPos, LineColor.ToFColorSRGB(), SegmentLineThickness); OldPos = NewPos; } } } } if (NumLines > 0) { ENQUEUE_RENDER_COMMAND(LineSetVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { LineVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); LineVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); LineVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; LineVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&LineVertexFactory, Data); LineVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&LineVertexFactory, Data); LineVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&LineVertexFactory, Data); LineVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&LineVertexFactory, Data); LineVertexFactory.SetData(RHICmdList, Data); LineVertexFactory.InitResource(RHICmdList); LineIndexBuffer.InitResource(RHICmdList); }); } if (NumPoints > 0) { ENQUEUE_RENDER_COMMAND(OverlayVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { PointVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); PointVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); PointVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; PointVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&PointVertexFactory, Data); PointVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&PointVertexFactory, Data); PointVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&PointVertexFactory, Data); PointVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&PointVertexFactory, Data); PointVertexFactory.SetData(RHICmdList, Data); PointVertexFactory.InitResource(RHICmdList); PointIndexBuffer.InitResource(RHICmdList); }); } } virtual ~FSplineMeshSceneProxy() override { if (LineVertexBuffers.PositionVertexBuffer.IsInitialized()) { LineVertexBuffers.PositionVertexBuffer.ReleaseResource(); LineVertexBuffers.StaticMeshVertexBuffer.ReleaseResource(); LineVertexBuffers.ColorVertexBuffer.ReleaseResource(); LineIndexBuffer.ReleaseResource(); LineVertexFactory.ReleaseResource(); } if (PointVertexBuffers.PositionVertexBuffer.IsInitialized()) { PointVertexBuffers.PositionVertexBuffer.ReleaseResource(); PointVertexBuffers.StaticMeshVertexBuffer.ReleaseResource(); PointVertexBuffers.ColorVertexBuffer.ReleaseResource(); PointIndexBuffer.ReleaseResource(); PointVertexFactory.ReleaseResource(); } } virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& ViewFamily, uint32 VisibilityMap, FMeshElementCollector& Collector) const override { QUICK_SCOPE_CYCLE_COUNTER(STAT_SplineSceneProxy_GetDynamicMeshElements); for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { if (VisibilityMap & (1 << ViewIndex)) { if (LineVertexBuffers.PositionVertexBuffer.IsInitialized()) { FMeshBatch& Mesh = Collector.AllocateMesh(); FMeshBatchElement& BatchElement = Mesh.Elements[0]; BatchElement.IndexBuffer = &LineIndexBuffer; Mesh.bWireframe = false; Mesh.VertexFactory = &LineVertexFactory; Mesh.MaterialRenderProxy = LineBatchData.MaterialProxy; FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>(); DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), false, false, AlwaysHasVelocity()); BatchElement.PrimitiveUniformBufferResource = &DynamicPrimitiveUniformBuffer.UniformBuffer; BatchElement.FirstIndex = LineBatchData.StartIndex; BatchElement.NumPrimitives = LineBatchData.NumPrimitives; BatchElement.MinVertexIndex = LineBatchData.MinVertexIndex; BatchElement.MaxVertexIndex = LineBatchData.MaxVertexIndex; Mesh.ReverseCulling = IsLocalToWorldDeterminantNegative(); Mesh.Type = PT_TriangleList; Mesh.DepthPriorityGroup = SDPG_World; Mesh.bCanApplyViewModeOverrides = false; Collector.AddMesh(ViewIndex, Mesh); } if (PointVertexBuffers.PositionVertexBuffer.IsInitialized()) { FMeshBatch& Mesh = Collector.AllocateMesh(); FMeshBatchElement& BatchElement = Mesh.Elements[0]; BatchElement.IndexBuffer = &PointIndexBuffer; Mesh.bWireframe = false; Mesh.VertexFactory = &PointVertexFactory; Mesh.MaterialRenderProxy = PointBatchData.MaterialProxy; FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>(); DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity()); BatchElement.PrimitiveUniformBufferResource = &DynamicPrimitiveUniformBuffer.UniformBuffer; BatchElement.FirstIndex = PointBatchData.StartIndex; BatchElement.NumPrimitives = PointBatchData.NumPrimitives; BatchElement.MinVertexIndex = PointBatchData.MinVertexIndex; BatchElement.MaxVertexIndex = PointBatchData.MaxVertexIndex; Mesh.ReverseCulling = IsLocalToWorldDeterminantNegative(); Mesh.Type = PT_TriangleList; Mesh.DepthPriorityGroup = SDPG_World; Mesh.bCanApplyViewModeOverrides = false; Collector.AddMesh(ViewIndex, Mesh); } } } } virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { FPrimitiveViewRelevance Result; Result.bDrawRelevance = bDrawDebug && !IsSelected() && IsShown(View) && View->Family->EngineShowFlags.Splines; Result.bDynamicRelevance = true; Result.bShadowRelevance = IsShadowCast(View); Result.bEditorPrimitiveRelevance = UseEditorCompositing(View); Result.bRenderInMainPass = ShouldRenderInMainPass(); Result.bUsesLightingChannels = GetLightingChannelMask() != GetDefaultLightingChannelMask(); Result.bRenderCustomDepth = ShouldRenderCustomDepth(); Result.bTranslucentSelfShadow = bCastVolumetricTranslucentShadow; Result.bVelocityRelevance = DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass; return Result; } virtual uint32 GetMemoryFootprint(void) const override { return sizeof *this + GetAllocatedSize(); } uint32 GetAllocatedSize(void) const { return FPrimitiveSceneProxy::GetAllocatedSize(); } private: bool bDrawDebug; FInterpCurveVector SplineInfo; FLinearColor LineColor; FMeshBatchData LineBatchData; FLocalVertexFactory LineVertexFactory; FStaticMeshVertexBuffers LineVertexBuffers; FDynamicMeshIndexBuffer32 LineIndexBuffer; FMeshBatchData PointBatchData; FLocalVertexFactory PointVertexFactory; FStaticMeshVertexBuffers PointVertexBuffers; FDynamicMeshIndexBuffer32 PointIndexBuffer; }
3790 Если (!bDrawDebug)
3792   Возвращает Super::CreateSceneProxy()
3795 Если (!LineMaterialLifetimePtr && LineMaterialLoadID == INDEX_NONE)
3797   Записывает в LineMaterialLoadID значение LineMaterial.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateWeakLambda(this, [this](const FSoftObjectPath&, UObject* LoadedObject) -> void { if (UMaterialInterface* LoadedMaterial = Cast<UMaterialInterface>(LoadedObject)) { LineMaterialLifetimePtr = LoadedMaterial; MarkRenderStateDirty(); } // We do not revert LineMaterialLoadID to INDEX_NONE to prevent multiple async load attempts }))
3809 Если (!PointMaterialLifetimePtr && PointMaterialLoadID == INDEX_NONE)
3811   Записывает в PointMaterialLoadID значение PointMaterial.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateWeakLambda(this, [this](const FSoftObjectPath&, UObject* LoadedObject) -> void { if (UMaterialInterface* LoadedMaterial = Cast<UMaterialInterface>(LoadedObject)) { PointMaterialLifetimePtr = LoadedMaterial; MarkRenderStateDirty(); } // We do not revert PointMaterialLoadID to INDEX_NONE to prevent multiple async load attempts }))
3823 Если (!LineMaterialLifetimePtr || !PointMaterialLifetimePtr)
3825   Возвращает new FSplinePDISceneProxy(this)
3827 Иначе
3829   Возвращает new FSplineMeshSceneProxy(this)
```

<a id="sym-1323176"></a>

## USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3348 · function

```
SIZE_T USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetTypeHash() const
```

AST · строки 3348–3352

```
3350 Объявляет — static size_t UniquePointer;
3351 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1323177"></a>

## USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::FSplinePDISceneProxy

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3354 · function

```
USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::FSplinePDISceneProxy(const USplineComponent * InComponent)
```

AST · строки 3354–3363

```
3355 Инициализирует — : FPrimitiveSceneProxy(InComponent) , bDrawDebug(InComponent->bDrawDebug) , SplineInfo(InComponent->GetSplinePointsPosition()) #if WITH_EDITORONLY_DATA , LineColor(InComponent->EditorUnselectedSplineSegmentColor) #else , LineColor(FLinearColor::White)
3363 Пустое тело функции.
```

<a id="sym-1323178"></a>

## USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3365 · function

```
void USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 3365–3388

```
3367 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SplineSceneProxy_GetDynamicMeshElements)
3369 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
3371   Если (VisibilityMap & (1 << ViewIndex))
3373     Объявляет — const FSceneView* View = Views[ViewIndex];
3374     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
3376     Объявляет — const FMatrix& LocalToWorld = GetLocalToWorld();
3379     Объявляет — const float DistanceSqr = (View->ViewMatrices.GetViewOrigin() - LocalToWorld.GetOrigin()).SizeSquared();
3380     Если (DistanceSqr < FMath::Square(GetMinDrawDistance()) || DistanceSqr > FMath::Square(GetMaxDrawDistance()))
3382       Переходит к следующей итерации — continue;
3385     Вызывает USplineComponent::Draw(PDI, View, SplineInfo, LocalToWorld, LineColor, SDPG_World)
```

<a id="sym-1323179"></a>

## USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3390 · function

```
FPrimitiveViewRelevance USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 3390–3398

```
3392 Объявляет — FPrimitiveViewRelevance Result;
3393 Записывает в Result.bDrawRelevance значение bDrawDebug && IsShown(View) && View->Family->EngineShowFlags.Splines
3394 Записывает в Result.bDynamicRelevance значение true
3395 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
3396 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
3397 Возвращает Result
```

<a id="sym-1323180"></a>

## USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3400 · function

```
uint32 USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetMemoryFootprint(void) const
```

AST · строки 3400–3400

```
3400 Возвращает sizeof *this + GetAllocatedSize()
```

<a id="sym-1323181"></a>

## USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3401 · function

```
uint32 USplineComponent::CreateSceneProxy::FSplinePDISceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3401–3401

```
3401 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1323182"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3422 · function

```
SIZE_T USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetTypeHash() const
```

AST · строки 3422–3426

```
3424 Объявляет — static size_t UniquePointer;
3425 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1323183"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3428 · function

```
USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy(const USplineComponent * InComponent)
```

AST с фрагментами · строки 3428–3674

```
3429 Инициализирует — : FPrimitiveSceneProxy(InComponent) , bDrawDebug(InComponent->bDrawDebug) , SplineInfo(InComponent->GetSplinePointsPosition()) #if WITH_EDITORONLY_DATA , LineColor(InComponent->EditorUnselectedSplineSegmentColor) #else , LineColor(FLinearColor::White) #endif , LineVertexFactory(GetScene().GetFeatureLevel(), "FSplineProxyLineVertexFactory") , PointVertexFactory(GetScene().GetFeatureLevel(), "FSplineProxyPointVertexFactory")
3440 Фрагмент с неоднозначным синтаксисом — CSV_SCOPED_TIMING_STAT_GLOBAL(FSplineSceneProxy_FSplineSceneProxy) constexpr
3442 Объявляет — int32 NumStepsPerSegment = 21;
3444 Объявляет — const int32 NumPoints = SplineInfo.Points.Num();
3445 Объявляет — const int32 NumSegments = FMath::Max(SplineInfo.bIsLooped ? NumPoints : NumPoints - 1, 0);
3446 Объявляет — const int32 NumLines = NumSegments * NumStepsPerSegment;
3448 Объявляет — const int32 NumLineVertices = NumLines * 4;
3449 Объявляет — const int32 NumLineIndices = NumLines * 6;
3450 Объявляет — const int32 NumPointVertices = NumPoints * 4;
3451 Объявляет — const int32 NumPointIndices = NumPoints * 6;
3452 Объявляет — constexpr int32 NumTextureCoordinates = 1;
3454 Вызывает LineVertexBuffers.PositionVertexBuffer.Init(NumLineVertices)
3455 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.Init(NumLineVertices, NumTextureCoordinates)
3456 Вызывает LineVertexBuffers.ColorVertexBuffer.Init(NumLineVertices)
3457 Вызывает LineIndexBuffer.Indices.SetNumUninitialized(NumLineIndices)
3458 Объявляет — int32 LineVertexBufferIndex = 0;
3459 Объявляет — int32 LineIndexBufferIndex = 0;
3461 Записывает в LineBatchData.MinVertexIndex значение LineVertexBufferIndex
3462 Записывает в LineBatchData.MaxVertexIndex значение LineVertexBufferIndex + NumLineVertices - 1
3463 Записывает в LineBatchData.StartIndex значение LineIndexBufferIndex
3464 Записывает в LineBatchData.NumPrimitives значение NumLines * 2
3465 Записывает в LineBatchData.MaterialProxy значение InComponent->LineMaterialLifetimePtr->GetRenderProxy()
3467 Вызывает PointVertexBuffers.PositionVertexBuffer.Init(NumPointVertices)
3468 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.Init(NumPointVertices, NumTextureCoordinates)
3469 Вызывает PointVertexBuffers.ColorVertexBuffer.Init(NumPointVertices)
3470 Вызывает PointIndexBuffer.Indices.SetNumUninitialized(NumPointIndices)
3471 Объявляет — int32 PointVertexBufferIndex = 0;
3472 Объявляет — int32 PointIndexBufferIndex = 0;
3474 Записывает в PointBatchData.MinVertexIndex значение PointVertexBufferIndex
3475 Записывает в PointBatchData.MaxVertexIndex значение PointVertexBufferIndex + NumPointVertices - 1
3476 Записывает в PointBatchData.StartIndex значение PointIndexBufferIndex
3477 Записывает в PointBatchData.NumPrimitives значение NumPoints * 2
3478 Записывает в PointBatchData.MaterialProxy значение InComponent->PointMaterialLifetimePtr->GetRenderProxy()
3480 Объявляет — auto AppendLineToBuffers = [this, &LineVertexBufferIndex, &LineIndexBufferIndex](FVector Start, FVector End, FColor Color, float Thickness, float DepthBias = 0.f) -> void { const FVector LineDirection = (End - Start).GetSafeNormal(); const FVector2f UV(Thickness, DepthBias); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 0) = static_cast<FVector3f>(Start); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 1) = static_cast<FVector3f>(End); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 2) = static_cast<FVector3f>(End); LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 3) = static_cast<FVector3f>(Start); // On each end of the line, we store the line direction pointing in opposite directions so that the verts // are moved in opposite directions to make the rectangle LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection)); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 0, 0, UV); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 1, 0, UV); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 2, 0, UV); LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 3, 0, UV); // The color stored in the vertices actually gets interpreted as a linear color by the material, // whereas it is more convenient for the user of the LineSet to specify colors as sRGB. So we actually // have to convert it back to linear. The ToFColor(false) call just scales back into 0-255 space. const FColor ConvertedColor = FLinearColor::FromSRGBColor(Color).ToFColor(false); LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 0) = ConvertedColor; LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 1) = ConvertedColor; LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 2) = ConvertedColor; LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 3) = ConvertedColor; LineIndexBuffer.Indices[LineIndexBufferIndex + 0] = LineVertexBufferIndex + 0; LineIndexBuffer.Indices[LineIndexBufferIndex + 1] = LineVertexBufferIndex + 1; LineIndexBuffer.Indices[LineIndexBufferIndex + 2] = LineVertexBufferIndex + 2; LineIndexBuffer.Indices[LineIndexBufferIndex + 3] = LineVertexBufferIndex + 2; LineIndexBuffer.Indices[LineIndexBufferIndex + 4] = LineVertexBufferIndex + 3; LineIndexBuffer.Indices[LineIndexBufferIndex + 5] = LineVertexBufferIndex + 0; LineVertexBufferIndex += 4; LineIndexBufferIndex += 6; };
3522 Объявляет — auto AppendPointToBuffers = [this, &PointVertexBufferIndex, &PointIndexBufferIndex](FVector Position, FColor Color, float Size, float DepthBias = 0.f) -> void { const FVector2f UV(Size, DepthBias); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 0) = static_cast<FVector3f>(Position); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 1) = static_cast<FVector3f>(Position); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 2) = static_cast<FVector3f>(Position); PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 3) = static_cast<FVector3f>(Position); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 0, 0, UV); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 1, 0, UV); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 2, 0, UV); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 3, 0, UV); // The color stored in the vertices actually gets interpreted as a linear color by the material, // whereas it is more convenient for the user of the LineSet to specify colors as sRGB. So we actually // have to convert it back to linear. The ToFColor(false) call just scales back into 0-255 space. const FColor ConvertedColor = FLinearColor::FromSRGBColor(Color).ToFColor(false); PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 0) = ConvertedColor; PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 1) = ConvertedColor; PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 2) = ConvertedColor; PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 3) = ConvertedColor; PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(1.0f, -1.0f, 0.0f)); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(1.0f, 1.0f, 0.0f)); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(-1.0f, 1.0f, 0.0f)); PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(-1.0f, -1.0f, 0.0f)); PointIndexBuffer.Indices[PointIndexBufferIndex + 0] = PointVertexBufferIndex + 0; PointIndexBuffer.Indices[PointIndexBufferIndex + 1] = PointVertexBufferIndex + 1; PointIndexBuffer.Indices[PointIndexBufferIndex + 2] = PointVertexBufferIndex + 2; PointIndexBuffer.Indices[PointIndexBufferIndex + 3] = PointVertexBufferIndex + 2; PointIndexBuffer.Indices[PointIndexBufferIndex + 4] = PointVertexBufferIndex + 3; PointIndexBuffer.Indices[PointIndexBufferIndex + 5] = PointVertexBufferIndex + 0; PointVertexBufferIndex += 4; PointIndexBufferIndex += 6; };
3561 Цикл — for (int32 KeyIdx = 0; KeyIdx < NumSegments + 1 && NumPoints > 0; KeyIdx++)
3563   Объявляет — const float InputKey = KeyIdx < SplineInfo.Points.Num() ? SplineInfo.Points[KeyIdx].InVal : SplineInfo.Points.Last().InVal + SplineInfo.LoopKeyOffset;
3564   Объявляет — const FVector NewKeyPos = SplineInfo.Eval(InputKey);
3567   Если (KeyIdx < NumPoints)
3569     Объявляет — constexpr int32 GrabHandleSize = 6;
3570     Вызывает AppendPointToBuffers(NewKeyPos, LineColor.ToFColorSRGB(), GrabHandleSize)
3574   Если (KeyIdx > 0)
3576     Объявляет — const FInterpCurvePoint<FVector> OldKey = SplineInfo.Points[KeyIdx - 1];
3577     Объявляет — FVector OldKeyPos = OldKey.OutVal;
3583     Объявляет — float SegmentLineThickness = 1.4f;
3584     Ветка препроцессора — #if WITH_EDITOR
3585       Обновляет SegmentLineThickness операцией += с GetDefault<ULevelEditorViewportSettings>()->SplineLineThicknessAdjustment
3589     Если (SplineInfo.Points[KeyIdx - 1].InterpMode == CIM_Constant)
3591       Объявляет — FVector OldPos = OldKeyPos;
3593       Объявляет — const FVector SegmentVector = NewKeyPos - OldKeyPos;
3594       Объявляет — const float SegmentLength = SegmentVector.Length();
3595       Объявляет — const FVector SegmentDirection = SegmentVector.GetSafeNormal();
3596       Объявляет — const float StepLength = SegmentLength / NumStepsPerSegment;
3597       Объявляет — const FVector SegmentStep = SegmentDirection * StepLength;
3599       Цикл — for (int32 StepIdx = 1; StepIdx <= NumStepsPerSegment; StepIdx++)
3601         Объявляет — const FVector NewPos = OldPos + SegmentStep;
3608         Объявляет — const bool bHideLine = SplineInfo.Points[KeyIdx - 1].InterpMode == CIM_Constant && StepIdx % 2 == 0;
3609         Вызывает AppendLineToBuffers(OldPos, NewPos, LineColor.ToFColorSRGB(), bHideLine ? 0.f : SegmentLineThickness)
3611         Записывает в OldPos значение NewPos
3614     Иначе
3616       Объявляет — UE::Geometry::FInterval1f SegmentParameterRange(OldKey.InVal, InputKey);
3618       Объявляет — FVector OldPos = OldKeyPos;
3620       Цикл — for (int32 StepIdx = 1; StepIdx <= NumStepsPerSegment; StepIdx++)
3622         Объявляет — const float Key = SegmentParameterRange.Interpolate(static_cast<float>(StepIdx) / NumStepsPerSegment);
3623         Объявляет — const FVector NewPos = SplineInfo.Eval(Key, FVector(0));
3625         Вызывает AppendLineToBuffers(OldPos, NewPos, LineColor.ToFColorSRGB(), SegmentLineThickness)
3627         Записывает в OldPos значение NewPos
3633 Если (NumLines > 0)
3635   Вызывает ENQUEUE_RENDER_COMMAND(LineSetVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { LineVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); LineVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); LineVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; LineVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&LineVertexFactory, Data); LineVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&LineVertexFactory, Data); LineVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&LineVertexFactory, Data); LineVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&LineVertexFactory, Data); LineVertexFactory.SetData(RHICmdList, Data); LineVertexFactory.InitResource(RHICmdList); LineIndexBuffer.InitResource(RHICmdList); })
3654 Если (NumPoints > 0)
3656   Вызывает ENQUEUE_RENDER_COMMAND(OverlayVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { PointVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); PointVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); PointVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; PointVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&PointVertexFactory, Data); PointVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&PointVertexFactory, Data); PointVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&PointVertexFactory, Data); PointVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&PointVertexFactory, Data); PointVertexFactory.SetData(RHICmdList, Data); PointVertexFactory.InitResource(RHICmdList); PointIndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-1323184"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0602

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3481 · function

```
void USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0602(FVector Start, FVector End, FColor Color, float Thickness, float DepthBias = 0.f)
```

Лямбда AST · строки 3481–3520

```
3480 Захват лямбды — [this, &LineVertexBufferIndex, &LineIndexBufferIndex]
3482 Объявляет — const FVector LineDirection = (End - Start).GetSafeNormal();
3483 Объявляет — const FVector2f UV(Thickness, DepthBias);
3485 Записывает в LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 0) значение static_cast<FVector3f>(Start)
3486 Записывает в LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 1) значение static_cast<FVector3f>(End)
3487 Записывает в LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 2) значение static_cast<FVector3f>(End)
3488 Записывает в LineVertexBuffers.PositionVertexBuffer.VertexPosition(LineVertexBufferIndex + 3) значение static_cast<FVector3f>(Start)
3492 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection))
3493 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection))
3494 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection))
3495 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(LineVertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection))
3497 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 0, 0, UV)
3498 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 1, 0, UV)
3499 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 2, 0, UV)
3500 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(LineVertexBufferIndex + 3, 0, UV)
3505 Объявляет — const FColor ConvertedColor = FLinearColor::FromSRGBColor(Color).ToFColor(false);
3506 Записывает в LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 0) значение ConvertedColor
3507 Записывает в LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 1) значение ConvertedColor
3508 Записывает в LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 2) значение ConvertedColor
3509 Записывает в LineVertexBuffers.ColorVertexBuffer.VertexColor(LineVertexBufferIndex + 3) значение ConvertedColor
3511 Записывает в LineIndexBuffer.Indices[LineIndexBufferIndex + 0] значение LineVertexBufferIndex + 0
3512 Записывает в LineIndexBuffer.Indices[LineIndexBufferIndex + 1] значение LineVertexBufferIndex + 1
3513 Записывает в LineIndexBuffer.Indices[LineIndexBufferIndex + 2] значение LineVertexBufferIndex + 2
3514 Записывает в LineIndexBuffer.Indices[LineIndexBufferIndex + 3] значение LineVertexBufferIndex + 2
3515 Записывает в LineIndexBuffer.Indices[LineIndexBufferIndex + 4] значение LineVertexBufferIndex + 3
3516 Записывает в LineIndexBuffer.Indices[LineIndexBufferIndex + 5] значение LineVertexBufferIndex + 0
3518 Обновляет LineVertexBufferIndex операцией += с 4
3519 Обновляет LineIndexBufferIndex операцией += с 6
```

<a id="sym-1323185"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0702

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3523 · function

```
void USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0702(FVector Position, FColor Color, float Size, float DepthBias = 0.f)
```

Лямбда AST · строки 3523–3559

```
3522 Захват лямбды — [this, &PointVertexBufferIndex, &PointIndexBufferIndex]
3524 Объявляет — const FVector2f UV(Size, DepthBias);
3526 Записывает в PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 0) значение static_cast<FVector3f>(Position)
3527 Записывает в PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 1) значение static_cast<FVector3f>(Position)
3528 Записывает в PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 2) значение static_cast<FVector3f>(Position)
3529 Записывает в PointVertexBuffers.PositionVertexBuffer.VertexPosition(PointVertexBufferIndex + 3) значение static_cast<FVector3f>(Position)
3531 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 0, 0, UV)
3532 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 1, 0, UV)
3533 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 2, 0, UV)
3534 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(PointVertexBufferIndex + 3, 0, UV)
3539 Объявляет — const FColor ConvertedColor = FLinearColor::FromSRGBColor(Color).ToFColor(false);
3540 Записывает в PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 0) значение ConvertedColor
3541 Записывает в PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 1) значение ConvertedColor
3542 Записывает в PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 2) значение ConvertedColor
3543 Записывает в PointVertexBuffers.ColorVertexBuffer.VertexColor(PointVertexBufferIndex + 3) значение ConvertedColor
3545 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(1.0f, -1.0f, 0.0f))
3546 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(1.0f, 1.0f, 0.0f))
3547 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(-1.0f, 1.0f, 0.0f))
3548 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(PointVertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f(-1.0f, -1.0f, 0.0f))
3550 Записывает в PointIndexBuffer.Indices[PointIndexBufferIndex + 0] значение PointVertexBufferIndex + 0
3551 Записывает в PointIndexBuffer.Indices[PointIndexBufferIndex + 1] значение PointVertexBufferIndex + 1
3552 Записывает в PointIndexBuffer.Indices[PointIndexBufferIndex + 2] значение PointVertexBufferIndex + 2
3553 Записывает в PointIndexBuffer.Indices[PointIndexBufferIndex + 3] значение PointVertexBufferIndex + 2
3554 Записывает в PointIndexBuffer.Indices[PointIndexBufferIndex + 4] значение PointVertexBufferIndex + 3
3555 Записывает в PointIndexBuffer.Indices[PointIndexBufferIndex + 5] значение PointVertexBufferIndex + 0
3557 Обновляет PointVertexBufferIndex операцией += с 4
3558 Обновляет PointIndexBufferIndex операцией += с 6
```

<a id="sym-1323186"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0802

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3637 · function

```
USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3637–3651

```
3636 Захват лямбды — [this]
3638 Вызывает LineVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
3639 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
3640 Вызывает LineVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
3642 Объявляет — FLocalVertexFactory::FDataType Data;
3643 Вызывает LineVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&LineVertexFactory, Data)
3644 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&LineVertexFactory, Data)
3645 Вызывает LineVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&LineVertexFactory, Data)
3646 Вызывает LineVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&LineVertexFactory, Data)
3647 Вызывает LineVertexFactory.SetData(RHICmdList, Data)
3649 Вызывает LineVertexFactory.InitResource(RHICmdList)
3650 Вызывает LineIndexBuffer.InitResource(RHICmdList)
```

<a id="sym-1323187"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0902

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3658 · function

```
USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::FSplineMeshSceneProxy::__anon64ba132b0902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 3658–3672

```
3657 Захват лямбды — [this]
3659 Вызывает PointVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
3660 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
3661 Вызывает PointVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
3663 Объявляет — FLocalVertexFactory::FDataType Data;
3664 Вызывает PointVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&PointVertexFactory, Data)
3665 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&PointVertexFactory, Data)
3666 Вызывает PointVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&PointVertexFactory, Data)
3667 Вызывает PointVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&PointVertexFactory, Data)
3668 Вызывает PointVertexFactory.SetData(RHICmdList, Data)
3670 Вызывает PointVertexFactory.InitResource(RHICmdList)
3671 Вызывает PointIndexBuffer.InitResource(RHICmdList)
```

<a id="sym-1323188"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::~FSplineMeshSceneProxy

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3676 · function

```
USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::~FSplineMeshSceneProxy()
```

AST · строки 3676–3695

```
3678 Если (LineVertexBuffers.PositionVertexBuffer.IsInitialized())
3680   Вызывает LineVertexBuffers.PositionVertexBuffer.ReleaseResource()
3681   Вызывает LineVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
3682   Вызывает LineVertexBuffers.ColorVertexBuffer.ReleaseResource()
3683   Вызывает LineIndexBuffer.ReleaseResource()
3684   Вызывает LineVertexFactory.ReleaseResource()
3687 Если (PointVertexBuffers.PositionVertexBuffer.IsInitialized())
3689   Вызывает PointVertexBuffers.PositionVertexBuffer.ReleaseResource()
3690   Вызывает PointVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
3691   Вызывает PointVertexBuffers.ColorVertexBuffer.ReleaseResource()
3692   Вызывает PointIndexBuffer.ReleaseResource()
3693   Вызывает PointVertexFactory.ReleaseResource()
```

<a id="sym-1323189"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3697 · function

```
void USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 3697–3754

```
3699 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SplineSceneProxy_GetDynamicMeshElements)
3701 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
3703   Если (VisibilityMap & (1 << ViewIndex))
3705     Если (LineVertexBuffers.PositionVertexBuffer.IsInitialized())
3707       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
3708       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
3709       Записывает в BatchElement.IndexBuffer значение &LineIndexBuffer
3710       Записывает в Mesh.bWireframe значение false
3711       Записывает в Mesh.VertexFactory значение &LineVertexFactory
3712       Записывает в Mesh.MaterialRenderProxy значение LineBatchData.MaterialProxy
3714       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
3715       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), false, false, AlwaysHasVelocity())
3716       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
3718       Записывает в BatchElement.FirstIndex значение LineBatchData.StartIndex
3719       Записывает в BatchElement.NumPrimitives значение LineBatchData.NumPrimitives
3720       Записывает в BatchElement.MinVertexIndex значение LineBatchData.MinVertexIndex
3721       Записывает в BatchElement.MaxVertexIndex значение LineBatchData.MaxVertexIndex
3722       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
3723       Записывает в Mesh.Type значение PT_TriangleList
3724       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
3725       Записывает в Mesh.bCanApplyViewModeOverrides значение false
3726       Вызывает Collector.AddMesh(ViewIndex, Mesh)
3729     Если (PointVertexBuffers.PositionVertexBuffer.IsInitialized())
3731       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
3732       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
3733       Записывает в BatchElement.IndexBuffer значение &PointIndexBuffer
3734       Записывает в Mesh.bWireframe значение false
3735       Записывает в Mesh.VertexFactory значение &PointVertexFactory
3736       Записывает в Mesh.MaterialRenderProxy значение PointBatchData.MaterialProxy
3738       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
3739       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
3740       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
3742       Записывает в BatchElement.FirstIndex значение PointBatchData.StartIndex
3743       Записывает в BatchElement.NumPrimitives значение PointBatchData.NumPrimitives
3744       Записывает в BatchElement.MinVertexIndex значение PointBatchData.MinVertexIndex
3745       Записывает в BatchElement.MaxVertexIndex значение PointBatchData.MaxVertexIndex
3746       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
3747       Записывает в Mesh.Type значение PT_TriangleList
3748       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
3749       Записывает в Mesh.bCanApplyViewModeOverrides значение false
3750       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-1323190"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3756 · function

```
FPrimitiveViewRelevance USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 3756–3769

```
3758 Объявляет — FPrimitiveViewRelevance Result;
3759 Записывает в Result.bDrawRelevance значение bDrawDebug && !IsSelected() && IsShown(View) && View->Family->EngineShowFlags.Splines
3760 Записывает в Result.bDynamicRelevance значение true
3761 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
3762 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
3763 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
3764 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
3765 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
3766 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
3767 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
3768 Возвращает Result
```

<a id="sym-1323191"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3771 · function

```
uint32 USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 3771–3771

```
3771 Возвращает sizeof *this + GetAllocatedSize()
```

<a id="sym-1323192"></a>

## USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3772 · function

```
uint32 USplineComponent::CreateSceneProxy::FSplineMeshSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3772–3772

```
3772 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1323193"></a>

## USplineComponent::CreateSceneProxy::__anon64ba132b0a02

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3798 · function

```
void USplineComponent::CreateSceneProxy::__anon64ba132b0a02(const FSoftObjectPath&, UObject* LoadedObject)
```

Лямбда AST · строки 3798–3806

```
3797 Захват лямбды — [this]
3799 Если (UMaterialInterface* LoadedMaterial = Cast<UMaterialInterface>(LoadedObject))
3801   Записывает в LineMaterialLifetimePtr значение LoadedMaterial
3802   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323194"></a>

## USplineComponent::CreateSceneProxy::__anon64ba132b0b02

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3812 · function

```
void USplineComponent::CreateSceneProxy::__anon64ba132b0b02(const FSoftObjectPath&, UObject* LoadedObject)
```

Лямбда AST · строки 3812–3820

```
3811 Захват лямбды — [this]
3813 Если (UMaterialInterface* LoadedMaterial = Cast<UMaterialInterface>(LoadedObject))
3815   Записывает в PointMaterialLifetimePtr значение LoadedMaterial
3816   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323195"></a>

## USplineComponent::PushSelectionToProxy

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3836 · function

```
void USplineComponent::PushSelectionToProxy()
```

AST · строки 3836–3843

```
3838 Если (!IsComponentIndividuallySelected())
3840   Вызывает OnDeselectedInEditor.Broadcast(this)
3842 Вызывает Super::PushSelectionToProxy()
```

<a id="sym-1323196"></a>

## USplineComponent::Draw

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3848 · function

```
void USplineComponent::Draw(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FInterpCurveVector & SplineInfo,const FMatrix & LocalToWorld,const FLinearColor & LineColor,uint8 DepthPriorityGroup)
```

AST · строки 3848–3922

```
3850 Объявляет — const int32 GrabHandleSize = 6;
3852 Объявляет — auto GetLineColor = [LineColor](int32 KeyIdx, int32 NumSegments, int32 NumSteps) -> FLinearColor { #if 1 return LineColor; #else float Normalized = (KeyIdx + (NumSegments * NumSteps)) / static_cast<float>(NumSegments * NumSteps); return FLinearColor::MakeFromHSV8(static_cast<uint8>(Normalized * 255), 255, 255); #endif };
3862 Объявляет — const int32 NumPoints = SplineInfo.Points.Num();
3863 Объявляет — const int32 NumSegments = SplineInfo.bIsLooped ? NumPoints : NumPoints - 1;
3864 Цикл — for (int32 KeyIdx = 0; KeyIdx < NumSegments + 1 && NumPoints > 0; KeyIdx++)
3866   Объявляет — const float InputKey = KeyIdx < SplineInfo.Points.Num() ? SplineInfo.Points[KeyIdx].InVal : SplineInfo.Points.Last().InVal + SplineInfo.LoopKeyOffset;
3867   Объявляет — const FVector NewKeyPos = LocalToWorld.TransformPosition(SplineInfo.Eval(InputKey));
3870   Если (KeyIdx < NumPoints)
3872     Вызывает PDI->DrawPoint(NewKeyPos, LineColor, GrabHandleSize, DepthPriorityGroup)
3876   Если (KeyIdx > 0)
3878     Объявляет — const FInterpCurvePoint<FVector>& OldKey = SplineInfo.Points[KeyIdx - 1];
3879     Объявляет — const FVector OldKeyPos = LocalToWorld.TransformPosition(OldKey.OutVal);
3882     Если (OldKey.InterpMode == CIM_Constant)
3885       Объявляет — const float StartW = View->WorldToScreen(OldKeyPos).W;
3886       Объявляет — const float EndW = View->WorldToScreen(NewKeyPos).W;
3888       Объявляет — constexpr float WLimit = 10.0f;
3889       Если (StartW > WLimit || EndW > WLimit)
3891         Объявляет — constexpr float Scale = 0.03f;
3892         Вызывает DrawDashedLine(PDI, OldKeyPos, NewKeyPos, LineColor, FMath::Max(StartW, EndW) * Scale, DepthPriorityGroup)
3895     Иначе
3897       Объявляет — UE::Geometry::FInterval1f SegmentParameterRange(OldKey.InVal, InputKey);
3900       Объявляет — FVector OldPos = OldKeyPos;
3903       Объявляет — constexpr int32 NumSteps = 20;
3904       Ветка препроцессора — #if WITH_EDITOR
3905         Объявляет — const float SegmentLineThickness = GetDefault<ULevelEditorViewportSettings>()->SplineLineThicknessAdjustment;
3908       Цикл — for (int32 StepIdx = 1; StepIdx <= NumSteps; StepIdx++)
3910         Объявляет — const float SampleKey = SegmentParameterRange.Interpolate(static_cast<float>(StepIdx) / NumSteps);
3911         Объявляет — const FVector NewPos = LocalToWorld.TransformPosition(SplineInfo.Eval(SampleKey, FVector(0)));
3912         Ветка препроцессора — #if WITH_EDITOR
3913           Вызывает PDI->DrawTranslucentLine(OldPos, NewPos, GetLineColor(KeyIdx * NumSteps + StepIdx, NumSegments, NumSteps), DepthPriorityGroup, SegmentLineThickness)
3914           Ветка препроцессора — #else
3915             Вызывает PDI->DrawTranslucentLine(OldPos, NewPos, LineColor, DepthPriorityGroup)
3917         Записывает в OldPos значение NewPos
```

<a id="sym-1323197"></a>

## USplineComponent::Draw::__anon64ba132b0c02

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3853 · function

```
FLinearColor USplineComponent::Draw::__anon64ba132b0c02(int32 KeyIdx, int32 NumSegments, int32 NumSteps)
```

Лямбда AST · строки 3853–3860

```
3852 Захват лямбды — [LineColor]
3854 Ветка препроцессора — #if 1
3855   Возвращает LineColor
3856   Ветка препроцессора — #else
3857     Объявляет — float Normalized = (KeyIdx + (NumSegments * NumSteps)) / static_cast<float>(NumSegments * NumSteps);
3858     Возвращает FLinearColor::MakeFromHSV8(static_cast<uint8>(Normalized * 255), 255, 255)
```

<a id="sym-1323198"></a>

## USplineComponent::CalcBounds

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3925 · function

```
FBoxSphereBounds USplineComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 3925–3971

```
3927 Объявляет — const auto& InterpCurve = GetSplinePointsPosition();
3929 Ветка препроцессора — #if SPLINE_FAST_BOUNDS_CALCULATION
3930   Объявляет — FBox BoundingBox(0);
3931   Перебор — for (const auto& InterpPoint : InterpCurve.Points)
3933     Обновляет BoundingBox операцией += с InterpPoint.OutVal
3936   Возвращает FBoxSphereBounds(BoundingBox.TransformBy(LocalToWorld))
3937   Ветка препроцессора — #else
3938     Объявляет — const int32 NumPoints = InterpCurve.Points.Num();
3939     Объявляет — const int32 NumSegments = InterpCurve.bIsLooped ? NumPoints : NumPoints - 1;
3941     Объявляет — FVector Min(WORLD_MAX);
3942     Объявляет — FVector Max(-WORLD_MAX);
3943     Если (NumSegments > 0)
3945       Цикл — for (int32 Index = 0; Index < NumSegments; Index++)
3947         Объявляет — const bool bLoopSegment = (Index == NumPoints - 1);
3948         Объявляет — const int32 NextIndex = bLoopSegment ? 0 : Index + 1;
3949         Объявляет — const FInterpCurvePoint<FVector>& ThisInterpPoint = InterpCurve.Points[Index];
3950         Объявляет — FInterpCurvePoint<FVector> NextInterpPoint = InterpCurve.Points[NextIndex];
3951         Если (bLoopSegment)
3953           Записывает в NextInterpPoint.InVal значение ThisInterpPoint.InVal + InterpCurve.LoopKeyOffset
3956         Вызывает CurveVectorFindIntervalBounds(ThisInterpPoint, NextInterpPoint, Min, Max)
3959     Иначе
3959       Если (NumPoints == 1)
3961         Записывает в Min значение Max = InterpCurve.Points[0].OutVal
3963       Иначе
3965         Записывает в Min значение FVector::ZeroVector
3966         Записывает в Max значение FVector::ZeroVector
3969     Возвращает FBoxSphereBounds(FBox(Min, Max).TransformBy(LocalToWorld))
```

<a id="sym-1323199"></a>

## USplineComponent::GetIgnoreBoundsForEditorFocus

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3973 · function

```
bool USplineComponent::GetIgnoreBoundsForEditorFocus() const
```

AST · строки 3973–3977

```
3976 Возвращает Super::GetIgnoreBoundsForEditorFocus() || GetNumberOfSplinePoints() == 0
```

<a id="sym-1323200"></a>

## USplineComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 3979 · function

```
TStructOnScope<FActorComponentInstanceData> USplineComponent::GetComponentInstanceData() const
```

AST · строки 3979–4016

```
3981 Если (ShouldUseSplineCurves())
3983   Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData = MakeStructOnScope<FActorComponentInstanceData, FSplineInstanceData>(this);
3984   Объявляет — FSplineInstanceData* SplineInstanceData = InstanceData.Cast<FSplineInstanceData>();
3986   Если (bSplineHasBeenEdited)
3988     Записывает в SplineInstanceData->SplineCurves значение GetSplineCurves()
3989     Записывает в SplineInstanceData->bClosedLoop значение bClosedLoop
3991   Записывает в SplineInstanceData->bSplineHasBeenEdited значение bSplineHasBeenEdited
3993   Возвращает InstanceData
3995 Иначе
3997   Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData;
3999   Если (bSplineHasBeenEdited)
4001     Записывает в InstanceData значение MakeStructOnScope<FActorComponentInstanceData, FSplineComponentInstanceData>(this, Spline)
4002     Объявляет — FSplineComponentInstanceData* SplineComponentInstanceData = InstanceData.Cast<FSplineComponentInstanceData>();
4004     Записывает в SplineComponentInstanceData->bClosedLoop значение bClosedLoop
4005     Записывает в SplineComponentInstanceData->bSplineHasBeenEdited значение bSplineHasBeenEdited
4007   Иначе
4009     Записывает в InstanceData значение MakeStructOnScope<FActorComponentInstanceData, FSplineComponentInstanceData>(this)
4010     Объявляет — FSplineComponentInstanceData* SplineComponentInstanceData = InstanceData.Cast<FSplineComponentInstanceData>();
4011     Записывает в SplineComponentInstanceData->bSplineHasBeenEdited значение bSplineHasBeenEdited
4014   Возвращает InstanceData
```

<a id="sym-1323201"></a>

## USplineComponent::GetSplineCurves

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4018 · function

```
FSplineCurves USplineComponent::GetSplineCurves() const
```

AST · строки 4018–4023

```
4020 Возвращает ShouldUseSplineCurves() ? WarninglessSplineCurves() : FSplineCurves::FromSplineInterface(Spline)
```

<a id="sym-1323202"></a>

## USplineComponent::GetSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4025 · function

```
FSpline USplineComponent::GetSpline() const
```

AST · строки 4025–4037

```
4027 Если (ShouldUseSplineCurves())
4029   Объявляет — FSpline Intermediate;
4030   Записывает в Intermediate значение WarninglessSplineCurves()
4031   Возвращает Intermediate
4033 Иначе
4035   Возвращает Spline
```

<a id="sym-1323203"></a>

## USplineComponent::SetSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4039 · function

```
void USplineComponent::SetSpline(const FSpline & InSpline)
```

AST · строки 4039–4050

```
4041 Записывает в WarninglessSplineCurves() значение FSplineCurves::FromSplineInterface(InSpline)
4042 Записывает в Spline значение InSpline
4044 Если (UE::SplineComponent::GValidateOnChange)
4046   Вызывает Validate()
4049 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323204"></a>

## USplineComponent::SetSpline

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4052 · function

```
void USplineComponent::SetSpline(const FSplineCurves & InSplineCurves)
```

AST · строки 4052–4069

```
4054 Записывает в WarninglessSplineCurves() значение InSplineCurves
4058 Если (Spline.GetCurrentImplementation() == UE::Spline::ESplineType::Tangent || !UE::SplineComponent::GUseSplineCurves)
4060   Записывает в Spline значение InSplineCurves
4063 Если (UE::SplineComponent::GValidateOnChange)
4065   Вызывает Validate()
4068 Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323205"></a>

## USplineComponent::GetVersion

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4071 · function

```
int32 USplineComponent::GetVersion() const
```

AST · строки 4071–4086

```
4073 Если (ShouldUseSplineCurves())
4075   Возвращает WarninglessSplineCurves().Version
4077 Иначе
4077   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
4079     Возвращает TangentSpline->GetVersion()
4081   Иначе
4083     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
4084     Возвращает 0
```

<a id="sym-1323206"></a>

## USplineComponent::GetSplinePointsPosition

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4088 · function

```
const FInterpCurveVector & USplineComponent::GetSplinePointsPosition() const
```

Границы Ctags · строки 4088–4103

```
4090 Если (ShouldUseSplineCurves())
4092   Возвращает WarninglessSplineCurves().Position
4094 Иначе
4094   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
4096     Возвращает TangentSpline->GetSplinePointsPosition()
4098   Иначе
4100     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
4101     Возвращает DummyPointPosition
```

<a id="sym-1323207"></a>

## USplineComponent::GetSplinePointsRotation

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4105 · function

```
const FInterpCurveQuat & USplineComponent::GetSplinePointsRotation() const
```

Границы Ctags · строки 4105–4120

```
4107 Если (ShouldUseSplineCurves())
4109   Возвращает WarninglessSplineCurves().Rotation
4111 Иначе
4111   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
4113     Возвращает TangentSpline->GetSplinePointsRotation()
4115   Иначе
4117     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
4118     Возвращает DummyPointRotation
```

<a id="sym-1323208"></a>

## USplineComponent::GetSplinePointsScale

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4122 · function

```
const FInterpCurveVector & USplineComponent::GetSplinePointsScale() const
```

Границы Ctags · строки 4122–4137

```
4124 Если (ShouldUseSplineCurves())
4126   Возвращает WarninglessSplineCurves().Scale
4128 Иначе
4128   Если (const FTangentSpline* TangentSpline = Spline.Get<UE::Spline::ESplineType::Tangent>())
4130     Возвращает TangentSpline->GetSplinePointsScale()
4132   Иначе
4134     Вызывает ensureAlwaysMsgf(false, TEXT("ShouldUseSplineCurves() returned false but Spline failed to yield an FTangentSpline!"))
4135     Возвращает DummyPointScale
```

<a id="sym-1323209"></a>

## USplineComponent::GetEnabledSplinePointTypes

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4139 · function

```
TArray<ESplinePointType::Type> USplineComponent::GetEnabledSplinePointTypes() const
```

AST · строки 4139–4149

```
4141 Возвращает { ESplinePointType::Linear, ESplinePointType::Curve, ESplinePointType::Constant, ESplinePointType::CurveClamped, ESplinePointType::CurveCustomTangent }
```

<a id="sym-1323210"></a>

## USplineComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4151 · function

```
void USplineComponent::ApplyComponentInstanceData(FSplineInstanceData * SplineInstanceData,const bool bPostUCS)
```

AST · строки 4151–4193

```
4153 Вызывает check(SplineInstanceData)
4155 Если (bPostUCS)
4157   Если (bInputSplinePointsToConstructionScript)
4161     Завершает вызов без значения
4163   Иначе
4165     Записывает в bModifiedByConstructionScript значение SplineInstanceData->SplineCurvesPreUCS != GetSplineCurves()
4169     Объявляет — TArray<FProperty*> SplineProperties;
4170     Перебор — for (const FName& Property : GetSplinePropertyNames())
4172       Вызывает SplineProperties.Add(FindFProperty<FProperty>(StaticClass(), Property))
4175     Вызывает RemoveUCSModifiedProperties(SplineProperties)
4178 Иначе
4180   Записывает в SplineInstanceData->SplineCurvesPreUCS значение GetSplineCurves()
4183 Если (SplineInstanceData->bSplineHasBeenEdited)
4185   Вызывает SetSpline(SplineInstanceData->SplineCurves)
4186   Записывает в bClosedLoop значение SplineInstanceData->bClosedLoop
4187   Записывает в bModifiedByConstructionScript значение false
4190 Записывает в bSplineHasBeenEdited значение SplineInstanceData->bSplineHasBeenEdited
4192 Вызывает UpdateSpline()
```

<a id="sym-1323211"></a>

## USplineComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4195 · function

```
void USplineComponent::ApplyComponentInstanceData(struct FSplineComponentInstanceData * SplineInstanceData,const bool bPostUCS)
```

AST · строки 4195–4237

```
4197 Вызывает check(SplineInstanceData)
4199 Если (bPostUCS)
4201   Если (bInputSplinePointsToConstructionScript)
4205     Завершает вызов без значения
4207   Иначе
4209     Записывает в bModifiedByConstructionScript значение SplineInstanceData->SplinePreUCS != Spline
4213     Объявляет — TArray<FProperty*> SplineProperties;
4214     Перебор — for (const FName& Property : GetSplinePropertyNames())
4216       Вызывает SplineProperties.Add(FindFProperty<FProperty>(StaticClass(), Property))
4219     Вызывает RemoveUCSModifiedProperties(SplineProperties)
4222 Иначе
4224   Записывает в SplineInstanceData->SplinePreUCS значение Spline
4227 Если (SplineInstanceData->bSplineHasBeenEdited)
4229   Вызывает SetSpline(SplineInstanceData->Spline)
4230   Записывает в bClosedLoop значение SplineInstanceData->bClosedLoop
4231   Записывает в bModifiedByConstructionScript значение false
4234 Записывает в bSplineHasBeenEdited значение SplineInstanceData->bSplineHasBeenEdited
4236 Вызывает UpdateSpline()
```

<a id="sym-1323212"></a>

## USplineComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4240 · function

```
void USplineComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 4240–4287

```
4242 Если (PropertyChangedEvent.Property != nullptr)
4244   Объявляет — const FName PropertyName(PropertyChangedEvent.Property->GetFName());
4246   Объявляет — static const FName ReparamStepsPerSegmentName = GET_MEMBER_NAME_CHECKED(USplineComponent, ReparamStepsPerSegment);
4247   Объявляет — static const FName StationaryEndpointsName = GET_MEMBER_NAME_CHECKED(USplineComponent, bStationaryEndpoints);
4248   Объявляет — static const FName DefaultUpVectorName = GET_MEMBER_NAME_CHECKED(USplineComponent, DefaultUpVector);
4249   Объявляет — static const FName ClosedLoopName = GET_MEMBER_NAME_CHECKED(USplineComponent, bClosedLoop);
4250   Объявляет — static const FName LoopPositionOverrideName = GET_MEMBER_NAME_CHECKED(USplineComponent, bLoopPositionOverride);
4251   Объявляет — static const FName LoopPositionName = GET_MEMBER_NAME_CHECKED(USplineComponent, LoopPosition);
4253   Если (PropertyName == ReparamStepsPerSegmentName || PropertyName == StationaryEndpointsName || PropertyName == DefaultUpVectorName || PropertyName == ClosedLoopName || PropertyName == LoopPositionOverrideName || PropertyName == LoopPositionName)
4260     Вызывает UpdateSpline()
4262     Вызывает OnSplineChanged.Broadcast()
4265   Объявляет — static const FName EditorUnselectedSplineSegmentColorName = GET_MEMBER_NAME_CHECKED(USplineComponent, EditorUnselectedSplineSegmentColor);
4266   Объявляет — static const FName EditorSelectedSplineSegmentColorName = GET_MEMBER_NAME_CHECKED(USplineComponent, EditorSelectedSplineSegmentColor);
4267   Объявляет — static const FName EditorTangentColorName = GET_MEMBER_NAME_CHECKED(USplineComponent, EditorTangentColor);
4268   Объявляет — static const FName AllowDiscontinuousSplineName = GET_MEMBER_NAME_CHECKED(USplineComponent, bAllowDiscontinuousSpline);
4269   Объявляет — static const FName AdjustTangentsOnSnapName = GET_MEMBER_NAME_CHECKED(USplineComponent, bAdjustTangentsOnSnap);
4270   Объявляет — static const FName ShouldVisualizeScaleName = GET_MEMBER_NAME_CHECKED(USplineComponent, bShouldVisualizeScale);
4271   Объявляет — static const FName ScaleVisualizationWidthName = GET_MEMBER_NAME_CHECKED(USplineComponent, ScaleVisualizationWidth);
4273   Если (PropertyName == EditorUnselectedSplineSegmentColorName || PropertyName == EditorSelectedSplineSegmentColorName || PropertyName == EditorTangentColorName || PropertyName == AllowDiscontinuousSplineName || PropertyName == AdjustTangentsOnSnapName || PropertyName == ShouldVisualizeScaleName || PropertyName == ScaleVisualizationWidthName)
4281     Вызывает OnSplineDisplayChanged.Broadcast()
4286 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1323213"></a>

## USplineComponent::PostTransacted

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4289 · function

```
void USplineComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 4289–4303

```
4291 Вызывает Super::PostTransacted(TransactionEvent)
4294 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
4296   Если (UE::SplineComponent::GValidateOnChange)
4298     Вызывает Validate()
4301   Вызывает OnSplineChanged.Broadcast()
```

<a id="sym-1323214"></a>

## USplineComponent::ShouldUseSplineCurves

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4306 · function

```
bool USplineComponent::ShouldUseSplineCurves() const
```

AST · строки 4306–4309

```
4308 Возвращает UE::SplineComponent::GUseSplineCurves || Spline.GetCurrentImplementation() != UE::Spline::ESplineType::Tangent
```

<a id="sym-1323215"></a>

## USplineComponent::GetInputKeyRange

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4311 · function

```
UE::Geometry::FInterval1f USplineComponent::GetInputKeyRange() const
```

AST · строки 4311–4328

```
4313 Объявляет — UE::Geometry::FInterval1f Range;
4315 Если (WarninglessSplineCurves().Position.Points.Num() > 0)
4317   Записывает в Range.Min значение WarninglessSplineCurves().Position.Points[0].InVal
4318   Записывает в Range.Max значение WarninglessSplineCurves().Position.Points.Last().InVal
4321   Если (WarninglessSplineCurves().Position.bIsLooped)
4323     Обновляет Range.Max операцией += с WarninglessSplineCurves().Position.LoopKeyOffset
4327 Возвращает Range
```

<a id="sym-1323216"></a>

## FSplinePositionLinearApproximation::Build

Source/Runtime/Engine/Private/Components/SplineComponent.cpp, строка 4330 · function

```
void FSplinePositionLinearApproximation::Build(const FSplineCurves & InCurves,TArray<FSplinePositionLinearApproximation> & OutPoints,float InDensity)
```

AST · строки 4330–4346

```
4332 Вызывает OutPoints.Reset()
4334 Объявляет — const float SplineLength = InCurves.GetSplineLength();
4335 Объявляет — int32 NumLinearPoints = FMath::Max((int32)(SplineLength * InDensity), 2);
4337 Цикл — for (int32 LinearPointIndex = 0; LinearPointIndex < NumLinearPoints; ++LinearPointIndex)
4339   Объявляет — const float DistanceAlpha = (float)LinearPointIndex / (float)NumLinearPoints;
4340   Объявляет — const float SplineDistance = SplineLength * DistanceAlpha;
4341   Объявляет — const float Param = InCurves.ReparamTable.Eval(SplineDistance, 0.0f);
4342   Вызывает OutPoints.Emplace(InCurves.Position.Eval(Param, FVector::ZeroVector), Param)
4345 Вызывает OutPoints.Emplace(InCurves.Position.Points.Last().OutVal, InCurves.ReparamTable.Points.Last().OutVal)
```

<a id="sym-1323217"></a>

## UE::SplineMesh::RealToFloatChecked

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 41 · function

```
float UE::SplineMesh::RealToFloatChecked(const double Value)
```

AST · строки 41–45

```
43 Вызывает ensureMsgf(Value >= TNumericLimits<float>::Lowest() && Value <= TNumericLimits<float>::Max(), TEXT("Value %f exceeds float limits"), Value)
44 Возвращает static_cast<float>(Value)
```

<a id="sym-1323218"></a>

## __anone7fcd1d80102

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 61 · function

```
__anone7fcd1d80102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1323219"></a>

## USplineMeshComponent::ShouldRenderNaniteSplineMeshes

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 67 · function

```
bool USplineMeshComponent::ShouldRenderNaniteSplineMeshes()
```

AST · строки 67–70

```
69 Возвращает NaniteSplineMeshesSupported() && GSplineMeshRenderNanite != 0
```

<a id="sym-1323220"></a>

## PackSplineMeshParams

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 72 · function

```
void PackSplineMeshParams(const FSplineMeshShaderParams & Params,const TArrayView<FVector4f> & Output)
```

AST · строки 72–110

```
74 Объявляет — auto PackF16 = [](float Value, uint32 Shift = 0) -> uint32 { return uint32(FFloat16(Value).Encoded) << Shift; };
78 Объявляет — auto PackSNorm16 = [](float Value, uint32 Shift = 0) -> uint32 { const float N = FMath::Clamp(Value, -1.0f, 1.0f) * 0.5f + 0.5f; return uint32(N * 65535.0f) << Shift; };
84 Операция — static_assert(SPLINE_MESH_PARAMS_FLOAT4_SIZE == 7, "If you changed the packed size of FSplineMeshShaderParams, this function needs to be updated");
85 Вызывает check(Output.Num() >= SPLINE_MESH_PARAMS_FLOAT4_SIZE)
87 Записывает в Output[0] значение FVector4f(Params.StartPos, Params.EndTangent.X)
88 Записывает в Output[1] значение FVector4f(Params.EndPos, Params.EndTangent.Y)
89 Записывает в Output[2] значение FVector4f(Params.StartTangent, Params.EndTangent.Z)
90 Записывает в Output[3] значение FVector4f(Params.StartOffset, Params.EndOffset)
92 Записывает в Output[4].X значение FMath::AsFloat(PackF16(Params.StartRoll) | PackF16(Params.EndRoll, 16u))
93 Записывает в Output[4].Y значение FMath::AsFloat(PackF16(Params.StartScale.X) | PackF16(Params.StartScale.Y, 16u))
94 Записывает в Output[4].Z значение FMath::AsFloat(PackF16(Params.EndScale.X) | PackF16(Params.EndScale.Y, 16u))
95 Записывает в Output[4].W значение FMath::AsFloat((Params.TextureCoord.X & 0xFFFFu) | (Params.TextureCoord.Y << 16u))
97 Записывает в Output[5].X значение Params.MeshZScale
98 Записывает в Output[5].Y значение Params.MeshZOffset
99 Записывает в Output[5].Z значение FMath::AsFloat(PackF16(Params.MeshDeformScaleMinMax.X) | PackF16(Params.MeshDeformScaleMinMax.Y, 16u))
100 Записывает в Output[5].W значение FMath::AsFloat(PackF16(Params.SplineDistToTexelScale) | PackF16(Params.SplineDistToTexelOffset, 16u))
102 Записывает в Output[6].X значение FMath::AsFloat(PackSNorm16(Params.SplineUpDir.X) | PackSNorm16(Params.SplineUpDir.Y, 16u))
103 Записывает в Output[6].Y значение FMath::AsFloat(PackSNorm16(Params.SplineUpDir.Z) | PackF16(FMath::Max(0.0f, Params.NaniteClusterBoundsScale), 16u) | (Params.bSmoothInterpRollScale ? (1 << 31u) : 0u))
107 Объявляет — const FQuat4f MeshRot = FQuat4f(FMatrix44f(Params.MeshDir, Params.MeshX, Params.MeshY, FVector3f::ZeroVector));
108 Записывает в Output[6].Z значение FMath::AsFloat(PackSNorm16(MeshRot.X) | PackSNorm16(MeshRot.Y, 16u))
109 Записывает в Output[6].W значение FMath::AsFloat(PackSNorm16(MeshRot.Z) | PackSNorm16(MeshRot.W, 16u))
```

<a id="sym-1323221"></a>

## PackSplineMeshParams::__anone7fcd1d80202

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 75 · function

```
uint32 PackSplineMeshParams::__anone7fcd1d80202(float Value, uint32 Shift = 0)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Возвращает uint32(FFloat16(Value).Encoded) << Shift
```

<a id="sym-1323222"></a>

## PackSplineMeshParams::__anone7fcd1d80302

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 79 · function

```
uint32 PackSplineMeshParams::__anone7fcd1d80302(float Value, uint32 Shift = 0)
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — []
80 Объявляет — const float N = FMath::Clamp(Value, -1.0f, 1.0f) * 0.5f + 0.5f;
81 Возвращает uint32(N * 65535.0f) << Shift
```

<a id="sym-1323223"></a>

## FSplineMeshInstanceData::FSplineMeshInstanceData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 113 · function

```
FSplineMeshInstanceData::FSplineMeshInstanceData(const USplineMeshComponent * SourceComponent)
```

AST · строки 113–120

```
114 Инициализирует — : FStaticMeshComponentInstanceData(SourceComponent)
116 Записывает в StartPos значение SourceComponent->SplineParams.StartPos
117 Записывает в EndPos значение SourceComponent->SplineParams.EndPos
118 Записывает в StartTangent значение SourceComponent->SplineParams.StartTangent
119 Записывает в EndTangent значение SourceComponent->SplineParams.EndTangent
```

<a id="sym-1323224"></a>

## FSplineMeshVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 126 · function

```
void FSplineMeshVertexFactoryShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * View,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 126–167

```
138 Объявляет — const EShaderPlatform ShaderPlatform = Scene ? Scene->GetShaderPlatform() : (View ? View->GetShaderPlatform() : GetFeatureLevelShaderPlatform(FeatureLevel));
141 Объявляет — const bool bUseGPUScene = UseGPUScene(ShaderPlatform);
142 Объявляет — const auto* LocalVertexFactory = static_cast<const FLocalVertexFactory*>(VertexFactory);
144 Если (BatchElement.bUserDataIsColorVertexBuffer)
146   Объявляет — const FColorVertexBuffer* OverrideColorVertexBuffer = (FColorVertexBuffer*)BatchElement.UserData;
147   Вызывает check(OverrideColorVertexBuffer)
149   Если (!LocalVertexFactory->SupportsManualVertexFetch(FeatureLevel))
151     Вызывает LocalVertexFactory->GetColorOverrideStream(OverrideColorVertexBuffer, VertexStreams)
155 Если (bUseGPUScene)
157   Объявляет — FRHIUniformBuffer* VertexFactoryUniformBuffer = static_cast<FRHIUniformBuffer*>(BatchElement.VertexFactoryUserData);
159   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FLocalVertexFactoryUniformShaderParameters>(), VertexFactoryUniformBuffer != nullptr ? VertexFactoryUniformBuffer : LocalVertexFactory->GetUniformBuffer())
162 Если (BatchElement.LooseParametersUniformBuffer)
164   Вызывает ShaderBindings.Add(Shader->GetUniformBufferParameter<FSplineMeshVFPrimitiveShaderParameters>(), BatchElement.LooseParametersUniformBuffer)
```

<a id="sym-1323225"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 172 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FSplineMeshVertexFactory,SF_Vertex,FSplineMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1323226"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 174 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FSplineMeshVertexFactory,SF_RayHitGroup,FSplineMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1323227"></a>

## IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 175 · prototype

```
IMPLEMENT_VERTEX_FACTORY_PARAMETER_TYPE(FSplineMeshVertexFactory,SF_Compute,FSplineMeshVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-680)

<a id="sym-1323228"></a>

## InitSplineMeshVertexFactoryComponents

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 192 · function

```
void InitSplineMeshVertexFactoryComponents(const FStaticMeshVertexBuffers & VertexBuffers,const FSplineMeshVertexFactory * VertexFactory,int32 LightMapCoordinateIndex,bool bOverrideColorVertexBuffer,FLocalVertexFactory::FDataType & OutData)
```

AST · строки 192–211

```
199 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(VertexFactory, OutData)
200 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(VertexFactory, OutData)
201 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(VertexFactory, OutData)
202 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(VertexFactory, OutData, LightMapCoordinateIndex)
203 Если (bOverrideColorVertexBuffer)
205   Вызывает FColorVertexBuffer::BindDefaultColorVertexBuffer(VertexFactory, OutData, FColorVertexBuffer::NullBindStride::FColorSizeForComponentOverride)
207 Иначе
209   Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(VertexFactory, OutData)
```

<a id="sym-1323229"></a>

## USplineMeshComponent::USplineMeshComponent

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 216 · function

```
USplineMeshComponent::USplineMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 216–241

```
217 Инициализирует — : Super(ObjectInitializer)
219 Записывает в Mobility значение EComponentMobility::Static
221 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
222 Записывает в bAllowSplineEditingPerInstance значение false
223 Записывает в bSmoothInterpRollScale значение false
224 Записывает в bNeverNeedsCookedCollisionData значение false
225 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
227 Записывает в SplineUpDir.Z значение 1.0f
230 Записывает в SplineParams.StartTangent значение FVector(100.f, 0.f, 0.f)
231 Записывает в SplineParams.StartScale значение FVector2D(1.f, 1.f)
233 Записывает в SplineParams.EndPos значение FVector(100.f, 0.f, 0.f)
234 Записывает в SplineParams.EndTangent значение FVector(100.f, 0.f, 0.f)
235 Записывает в SplineParams.EndScale значение FVector2D(1.f, 1.f)
237 Записывает в SplineBoundaryMin значение 0
238 Записывает в SplineBoundaryMax значение 0
240 Записывает в bMeshDirty значение false
```

<a id="sym-1323230"></a>

## USplineMeshComponent::InitVertexFactory

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 243 · function

```
void USplineMeshComponent::InitVertexFactory(int32 InLODIndex,FColorVertexBuffer * InOverrideColorVertexBuffer)
```

AST · строки 243–246

```
245 Вызывает FSplineMeshSceneProxyDesc::InitVertexFactory(GetStaticMesh(), GetWorld()->GetFeatureLevel(), InLODIndex, InOverrideColorVertexBuffer)
```

<a id="sym-1323231"></a>

## USplineMeshComponent::GetStartPosition

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 248 · function

```
FVector USplineMeshComponent::GetStartPosition() const
```

AST · строки 248–251

```
250 Возвращает SplineParams.StartPos
```

<a id="sym-1323232"></a>

## USplineMeshComponent::SetStartPosition

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 253 · function

```
void USplineMeshComponent::SetStartPosition(FVector StartPos,bool bUpdateMesh)
```

AST · строки 253–261

```
255 Записывает в SplineParams.StartPos значение StartPos
256 Записывает в bMeshDirty значение true
257 Если (bUpdateMesh)
259   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323233"></a>

## USplineMeshComponent::GetStartTangent

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 263 · function

```
FVector USplineMeshComponent::GetStartTangent() const
```

AST · строки 263–266

```
265 Возвращает SplineParams.StartTangent
```

<a id="sym-1323234"></a>

## USplineMeshComponent::SetStartTangent

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 268 · function

```
void USplineMeshComponent::SetStartTangent(FVector StartTangent,bool bUpdateMesh)
```

AST · строки 268–276

```
270 Записывает в SplineParams.StartTangent значение StartTangent
271 Записывает в bMeshDirty значение true
272 Если (bUpdateMesh)
274   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323235"></a>

## USplineMeshComponent::GetEndPosition

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 278 · function

```
FVector USplineMeshComponent::GetEndPosition() const
```

AST · строки 278–281

```
280 Возвращает SplineParams.EndPos
```

<a id="sym-1323236"></a>

## USplineMeshComponent::SetEndPosition

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 283 · function

```
void USplineMeshComponent::SetEndPosition(FVector EndPos,bool bUpdateMesh)
```

AST · строки 283–291

```
285 Записывает в SplineParams.EndPos значение EndPos
286 Записывает в bMeshDirty значение true
287 Если (bUpdateMesh)
289   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323237"></a>

## USplineMeshComponent::GetEndTangent

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 293 · function

```
FVector USplineMeshComponent::GetEndTangent() const
```

AST · строки 293–296

```
295 Возвращает SplineParams.EndTangent
```

<a id="sym-1323238"></a>

## USplineMeshComponent::SetEndTangent

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 298 · function

```
void USplineMeshComponent::SetEndTangent(FVector EndTangent,bool bUpdateMesh)
```

AST · строки 298–311

```
300 Если (SplineParams.EndTangent == EndTangent)
302   Завершает вызов без значения
305 Записывает в SplineParams.EndTangent значение EndTangent
306 Записывает в bMeshDirty значение true
307 Если (bUpdateMesh)
309   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323239"></a>

## USplineMeshComponent::SetStartAndEnd

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 313 · function

```
void USplineMeshComponent::SetStartAndEnd(FVector StartPos,FVector StartTangent,FVector EndPos,FVector EndTangent,bool bUpdateMesh)
```

AST · строки 313–329

```
315 Если (SplineParams.StartPos == StartPos && SplineParams.StartTangent == StartTangent && SplineParams.EndPos == EndPos && SplineParams.EndTangent == EndTangent)
317   Завершает вызов без значения
320 Записывает в SplineParams.StartPos значение StartPos
321 Записывает в SplineParams.StartTangent значение StartTangent
322 Записывает в SplineParams.EndPos значение EndPos
323 Вызывает SetEndTangent(EndTangent, false)
324 Записывает в bMeshDirty значение true
325 Если (bUpdateMesh)
327   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323240"></a>

## USplineMeshComponent::GetStartScale

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 331 · function

```
FVector2D USplineMeshComponent::GetStartScale() const
```

AST · строки 331–334

```
333 Возвращает SplineParams.StartScale
```

<a id="sym-1323241"></a>

## USplineMeshComponent::SetStartScale

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 336 · function

```
void USplineMeshComponent::SetStartScale(FVector2D StartScale,bool bUpdateMesh)
```

AST · строки 336–349

```
338 Если (SplineParams.StartScale == StartScale)
340   Завершает вызов без значения
343 Записывает в SplineParams.StartScale значение StartScale
344 Записывает в bMeshDirty значение true
345 Если (bUpdateMesh)
347   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323242"></a>

## USplineMeshComponent::GetStartRoll

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 351 · function

```
float USplineMeshComponent::GetStartRoll() const
```

AST · строки 351–354

```
353 Возвращает SplineParams.StartRoll
```

<a id="sym-1323243"></a>

## USplineMeshComponent::SetStartRoll

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 356 · function

```
void USplineMeshComponent::SetStartRoll(float StartRoll,bool bUpdateMesh)
```

AST · строки 356–364

```
358 Записывает в SplineParams.StartRoll значение StartRoll
359 Записывает в bMeshDirty значение true
360 Если (bUpdateMesh)
362   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323244"></a>

## USplineMeshComponent::SetStartRollDegrees

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 366 · function

```
void USplineMeshComponent::SetStartRollDegrees(float StartRollDegrees,bool bUpdateMesh)
```

AST · строки 366–369

```
368 Вызывает SetStartRoll(FMath::DegreesToRadians(StartRollDegrees), bUpdateMesh)
```

<a id="sym-1323245"></a>

## USplineMeshComponent::GetStartOffset

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 371 · function

```
FVector2D USplineMeshComponent::GetStartOffset() const
```

AST · строки 371–374

```
373 Возвращает SplineParams.StartOffset
```

<a id="sym-1323246"></a>

## USplineMeshComponent::SetStartOffset

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 376 · function

```
void USplineMeshComponent::SetStartOffset(FVector2D StartOffset,bool bUpdateMesh)
```

AST · строки 376–384

```
378 Записывает в SplineParams.StartOffset значение StartOffset
379 Записывает в bMeshDirty значение true
380 Если (bUpdateMesh)
382   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323247"></a>

## USplineMeshComponent::GetEndScale

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 386 · function

```
FVector2D USplineMeshComponent::GetEndScale() const
```

AST · строки 386–389

```
388 Возвращает SplineParams.EndScale
```

<a id="sym-1323248"></a>

## USplineMeshComponent::SetEndScale

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 391 · function

```
void USplineMeshComponent::SetEndScale(FVector2D EndScale,bool bUpdateMesh)
```

AST · строки 391–404

```
393 Если (SplineParams.EndScale == EndScale)
395   Завершает вызов без значения
398 Записывает в SplineParams.EndScale значение EndScale
399 Записывает в bMeshDirty значение true
400 Если (bUpdateMesh)
402   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323249"></a>

## USplineMeshComponent::GetEndRoll

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 406 · function

```
float USplineMeshComponent::GetEndRoll() const
```

AST · строки 406–409

```
408 Возвращает SplineParams.EndRoll
```

<a id="sym-1323250"></a>

## USplineMeshComponent::SetEndRoll

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 411 · function

```
void USplineMeshComponent::SetEndRoll(float EndRoll,bool bUpdateMesh)
```

AST · строки 411–419

```
413 Записывает в SplineParams.EndRoll значение EndRoll
414 Записывает в bMeshDirty значение true
415 Если (bUpdateMesh)
417   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323251"></a>

## USplineMeshComponent::SetEndRollDegrees

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 421 · function

```
void USplineMeshComponent::SetEndRollDegrees(float EndRollDegrees,bool bUpdateMesh)
```

AST · строки 421–424

```
423 Вызывает SetEndRoll(FMath::DegreesToRadians(EndRollDegrees), bUpdateMesh)
```

<a id="sym-1323252"></a>

## USplineMeshComponent::GetEndOffset

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 426 · function

```
FVector2D USplineMeshComponent::GetEndOffset() const
```

AST · строки 426–429

```
428 Возвращает SplineParams.EndOffset
```

<a id="sym-1323253"></a>

## USplineMeshComponent::SetEndOffset

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 431 · function

```
void USplineMeshComponent::SetEndOffset(FVector2D EndOffset,bool bUpdateMesh)
```

AST · строки 431–439

```
433 Записывает в SplineParams.EndOffset значение EndOffset
434 Записывает в bMeshDirty значение true
435 Если (bUpdateMesh)
437   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323254"></a>

## USplineMeshComponent::GetForwardAxis

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 441 · function

```
ESplineMeshAxis::Type USplineMeshComponent::GetForwardAxis() const
```

AST · строки 441–444

```
443 Возвращает ForwardAxis
```

<a id="sym-1323255"></a>

## USplineMeshComponent::SetForwardAxis

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 446 · function

```
void USplineMeshComponent::SetForwardAxis(ESplineMeshAxis::Type InForwardAxis,bool bUpdateMesh)
```

AST · строки 446–459

```
448 Если (ForwardAxis == InForwardAxis)
450   Завершает вызов без значения
453 Записывает в ForwardAxis значение InForwardAxis
454 Записывает в bMeshDirty значение true
455 Если (bUpdateMesh)
457   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323256"></a>

## USplineMeshComponent::GetSplineUpDir

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 461 · function

```
FVector USplineMeshComponent::GetSplineUpDir() const
```

AST · строки 461–464

```
463 Возвращает SplineUpDir
```

<a id="sym-1323257"></a>

## USplineMeshComponent::SetSplineUpDir

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 466 · function

```
void USplineMeshComponent::SetSplineUpDir(const FVector & InSplineUpDir,bool bUpdateMesh)
```

AST · строки 466–474

```
468 Записывает в SplineUpDir значение InSplineUpDir.GetSafeNormal()
469 Записывает в bMeshDirty значение true
470 Если (bUpdateMesh)
472   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323258"></a>

## USplineMeshComponent::GetBoundaryMin

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 476 · function

```
float USplineMeshComponent::GetBoundaryMin() const
```

AST · строки 476–479

```
478 Возвращает SplineBoundaryMin
```

<a id="sym-1323259"></a>

## USplineMeshComponent::SetBoundaryMin

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 481 · function

```
void USplineMeshComponent::SetBoundaryMin(float InBoundaryMin,bool bUpdateMesh)
```

AST · строки 481–489

```
483 Записывает в SplineBoundaryMin значение InBoundaryMin
484 Записывает в bMeshDirty значение true
485 Если (bUpdateMesh)
487   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323260"></a>

## USplineMeshComponent::GetBoundaryMax

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 491 · function

```
float USplineMeshComponent::GetBoundaryMax() const
```

AST · строки 491–494

```
493 Возвращает SplineBoundaryMax
```

<a id="sym-1323261"></a>

## USplineMeshComponent::SetBoundaryMax

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 496 · function

```
void USplineMeshComponent::SetBoundaryMax(float InBoundaryMax,bool bUpdateMesh)
```

AST · строки 496–504

```
498 Записывает в SplineBoundaryMax значение InBoundaryMax
499 Записывает в bMeshDirty значение true
500 Если (bUpdateMesh)
502   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323262"></a>

## USplineMeshComponent::SetbNeverNeedsCookedCollisionData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 506 · function

```
void USplineMeshComponent::SetbNeverNeedsCookedCollisionData(bool bInValue)
```

AST · строки 506–513

```
508 Записывает в bNeverNeedsCookedCollisionData значение bInValue
509 Если (BodySetup != nullptr)
511   Записывает в BodySetup->bNeverNeedsCookedCollisionData значение bInValue
```

<a id="sym-1323263"></a>

## USplineMeshComponent::UpdateMesh

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 515 · function

```
void USplineMeshComponent::UpdateMesh()
```

AST · строки 515–521

```
517 Если (bMeshDirty)
519   Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323264"></a>

## USplineMeshComponent::UpdateMesh_Concurrent

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 523 · function

```
void USplineMeshComponent::UpdateMesh_Concurrent()
```

AST · строки 523–529

```
525 Если (bMeshDirty)
527   Вызывает UpdateRenderStateAndCollision_Internal(true)
```

<a id="sym-1323265"></a>

## USplineMeshComponent::CalculateShaderParams

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 531 · function

```
FSplineMeshShaderParams USplineMeshComponent::CalculateShaderParams() const
```

AST · строки 531–534

```
533 Возвращает FSplineMeshSceneProxyDesc(this).CalculateShaderParams()
```

<a id="sym-1323266"></a>

## USplineMeshComponent::UpdateRenderStateAndCollision

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 536 · function

```
void USplineMeshComponent::UpdateRenderStateAndCollision()
```

Передаёт управление UpdateRenderStateAndCollision_Internal с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает UpdateRenderStateAndCollision_Internal(false)
```

<a id="sym-1323267"></a>

## USplineMeshComponent::UpdateRenderStateAndCollision_Internal

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 541 · function

```
void USplineMeshComponent::UpdateRenderStateAndCollision_Internal(bool bConcurrent)
```

AST · строки 541–577

```
543 Если (GNoRecreateSplineMeshProxy && bRenderStateCreated && SceneProxy)
545   Если (bConcurrent)
547     Вызывает SendRenderTransform_Concurrent()
549   Иначе
551     Вызывает MarkRenderTransformDirty()
554   Вызывает ENQUEUE_RENDER_COMMAND(UpdateSplineParamsRTCommand)( [SceneProxy=SceneProxy, Params=CalculateShaderParams()](FRHICommandList&) { UpdateSplineMeshParams_RenderThread(SceneProxy, Params); } )
561 Иначе
563   Если (bConcurrent)
565     Вызывает RecreateRenderState_Concurrent()
567   Иначе
569     Вызывает MarkRenderStateDirty()
573 Вызывает CachedMeshBodySetupGuid.Invalidate()
574 Вызывает RecreatePhysicsState()
576 Записывает в bMeshDirty значение false
```

<a id="sym-1323268"></a>

## USplineMeshComponent::UpdateRenderStateAndCollision_Internal::__anone7fcd1d80402

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 556 · function

```
USplineMeshComponent::UpdateRenderStateAndCollision_Internal::__anone7fcd1d80402(FRHICommandList&)
```

Лямбда AST · строки 556–558

```
555 Захват лямбды — [SceneProxy=SceneProxy, Params=CalculateShaderParams()]
557 Вызывает UpdateSplineMeshParams_RenderThread(SceneProxy, Params)
```

<a id="sym-1323269"></a>

## USplineMeshComponent::Serialize

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 579 · function

```
void USplineMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 579–603

```
581 Вызывает Super::Serialize(Ar)
583 Если (Ar.UEVer() < VER_UE4_SPLINE_MESH_ORIENTATION)
585   Записывает в ForwardAxis значение ESplineMeshAxis::Z
586   Обновляет SplineParams.StartRoll операцией -= с UE_HALF_PI
587   Обновляет SplineParams.EndRoll операцией -= с UE_HALF_PI
589   Объявляет — double Temp = SplineParams.StartOffset.X;
590   Записывает в SplineParams.StartOffset.X значение -SplineParams.StartOffset.Y
591   Записывает в SplineParams.StartOffset.Y значение Temp
592   Записывает в Temp значение SplineParams.EndOffset.X
593   Записывает в SplineParams.EndOffset.X значение -SplineParams.EndOffset.Y
594   Записывает в SplineParams.EndOffset.Y значение Temp
597 Ветка препроцессора — #if WITH_EDITOR
598   Если (BodySetup != nullptr)
600     Вызывает BodySetup->SetFlags(RF_Transactional)
```

<a id="sym-1323270"></a>

## USplineMeshComponent::IsRelevantForSplinePartitioning

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 606 · function

```
bool USplineMeshComponent::IsRelevantForSplinePartitioning() const
```

AST · строки 606–627

```
610 Если (Super::IsEditorOnly())
612   Возвращает false
615 Если (GetStaticMesh() == nullptr)
617   Возвращает false
621 Если (GetStaticMesh() == GetDefault<ULandscapeSplinesComponent>()->SplineEditorMesh)
623   Возвращает false
626 Возвращает true
```

<a id="sym-1323271"></a>

## USplineMeshComponent::GetHLODLayerForSplinePartitioning

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 629 · function

```
UHLODLayer * USplineMeshComponent::GetHLODLayerForSplinePartitioning() const
```

AST · строки 629–642

```
631 Если (HLODLayerOverrideForSplinePartitioning)
633   Возвращает HLODLayerOverrideForSplinePartitioning
636 Если (GetOwner())
638   Возвращает GetOwner()->GetHLODLayer()
641 Возвращает nullptr
```

<a id="sym-1323272"></a>

## USplineMeshComponent::IsEditorOnly

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 644 · function

```
bool USplineMeshComponent::IsEditorOnly() const
```

AST · строки 644–660

```
646 Если (Super::IsEditorOnly())
648   Возвращает true
652 Объявляет — const ALandscapeSplineActor* SplineActor = Cast<ALandscapeSplineActor>(GetOwner());
653 Если (SplineActor && SplineActor->HasGeneratedLandscapeSplineMeshesActors())
656   Возвращает IsRelevantForSplinePartitioning()
659 Возвращает false
```

<a id="sym-1323273"></a>

## USplineMeshComponent::Modify

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 662 · function

```
bool USplineMeshComponent::Modify(bool bAlwaysMarkDirty)
```

AST · строки 662–675

```
664 Объявляет — const bool bSavedToTransactionBuffer = Super::Modify(bAlwaysMarkDirty);
666 Если (BodySetup != nullptr)
671   Вызывает BodySetup->Modify(false)
674 Возвращает bSavedToTransactionBuffer
```

<a id="sym-1323274"></a>

## USplineMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 678 · function

```
void USplineMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 678–709

```
680 Если (GetStaticMesh() == nullptr || GetStaticMesh()->GetRenderData() == nullptr)
682   Завершает вызов без значения
685 Объявляет — const FVertexFactoryType* VertexFactoryType = &FSplineMeshVertexFactory::StaticType;
686 Объявляет — int32 LightMapCoordinateIndex = GetStaticMesh()->GetLightMapCoordinateIndex();
688 Объявляет — auto SMC_GetElements = [LightMapCoordinateIndex, &LODData = this->LODData](const FStaticMeshLODResources& LODRenderData, int32 LODIndex, bool bSupportsManualVertexFetch, FVertexDeclarationElementList& Elements) { bool bOverrideColorVertexBuffer = LODIndex < LODData.Num() && LODData[LODIndex].OverrideVertexColors != nullptr; FLocalVertexFactory::FDataType Data; InitSplineMeshVertexFactoryComponents(LODRenderData.VertexBuffers, nullptr /*VertexFactory*/, LightMapCoordinateIndex, bOverrideColorVertexBuffer, Data); FLocalVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, Elements); };
696 Объявляет — FPSOPrecacheParams SplineMeshPSOParams = BasePrecachePSOParams;
697 Записывает в SplineMeshPSOParams.bSplineMesh значение true
698 Обновляет SplineMeshPSOParams.bReverseCulling операцией ^= с (SplineParams.StartScale.X < 0) ^ (SplineParams.StartScale.Y < 0)
700 Объявляет — Nanite::FMaterialAudit NaniteMaterials{};
701 Если (ShouldCreateNaniteProxy(&NaniteMaterials))
703   Вызывает CollectPSOPrecacheDataImpl(&FNaniteVertexFactory::StaticType, SplineMeshPSOParams, SMC_GetElements, OutParams)
705 Иначе
707   Вызывает CollectPSOPrecacheDataImpl(VertexFactoryType, SplineMeshPSOParams, SMC_GetElements, OutParams)
```

<a id="sym-1323275"></a>

## USplineMeshComponent::CollectPSOPrecacheData::__anone7fcd1d80502

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 689 · function

```
USplineMeshComponent::CollectPSOPrecacheData::__anone7fcd1d80502(const FStaticMeshLODResources& LODRenderData, int32 LODIndex, bool bSupportsManualVertexFetch, FVertexDeclarationElementList& Elements)
```

Лямбда AST · строки 689–694

```
688 Захват лямбды — [LightMapCoordinateIndex, &LODData = this->LODData]
690 Объявляет — bool bOverrideColorVertexBuffer = LODIndex < LODData.Num() && LODData[LODIndex].OverrideVertexColors != nullptr;
691 Объявляет — FLocalVertexFactory::FDataType Data;
692 Вызывает InitSplineMeshVertexFactoryComponents(LODRenderData.VertexBuffers, nullptr /*VertexFactory*/, LightMapCoordinateIndex, bOverrideColorVertexBuffer, Data)
693 Вызывает FLocalVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, Elements)
```

<a id="sym-1323276"></a>

## USplineMeshComponent::CreateStaticMeshSceneProxy

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 711 · function

```
FPrimitiveSceneProxy * USplineMeshComponent::CreateStaticMeshSceneProxy(Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 711–726

```
713 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
715 Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
717   Возвращает nullptr
720 Если (bCreateNanite && ShouldRenderNaniteSplineMeshes())
722   Возвращает ::new FNaniteSplineMeshSceneProxy(NaniteMaterials, this)
725 Возвращает ::new FSplineMeshSceneProxy(this)
```

<a id="sym-1323277"></a>

## USplineMeshComponent::CalcBounds

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 728 · function

```
FBoxSphereBounds USplineMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 728–738

```
730 Объявляет — const UStaticMesh* Mesh = GetStaticMesh();
731 Если (Mesh == nullptr)
733   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
733   Операция — ;
736 Объявляет — const FBox ComputedBounds = ComputeDistortedBounds(LocalToWorld, Mesh->GetBounds());
737 Возвращает ComputedBounds
```

<a id="sym-1323278"></a>

## USplineMeshComponent::UpdateBounds

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 740 · function

```
void USplineMeshComponent::UpdateBounds()
```

AST · строки 740–761

```
742 Вызывает Super::UpdateBounds()
744 Записывает в CachedNavigationBounds значение Bounds.GetBox()
746 Если (const UStaticMesh* Mesh = GetStaticMesh())
748   Если (const UNavCollisionBase* NavCollision = Mesh->GetNavCollision())
751     Объявляет — const FBox NavCollisionBounds = NavCollision->GetBounds();
752     Если (ensure(!NavCollision->IsDynamicObstacle()) && NavCollision->HasConvexGeometry() && NavCollisionBounds.IsValid)
756       Объявляет — const FBoxSphereBounds NavCollisionBoxSphereBounds(NavCollisionBounds);
757       Записывает в CachedNavigationBounds значение ComputeDistortedBounds(GetComponentTransform(), Mesh->GetBounds(), &NavCollisionBoxSphereBounds)
```

<a id="sym-1323279"></a>

## USplineMeshComponent::ComputeRatioAlongSpline

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 763 · function

```
float USplineMeshComponent::ComputeRatioAlongSpline(const float DistanceAlong) const
```

AST · строки 763–766

```
765 Возвращает FSplineMeshSceneProxyDesc(this).ComputeRatioAlongSpline(DistanceAlong)
```

<a id="sym-1323280"></a>

## USplineMeshComponent::ComputeVisualMeshSplineTRange

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 768 · function

```
void USplineMeshComponent::ComputeVisualMeshSplineTRange(float & MinT,float & MaxT) const
```

AST · строки 768–771

```
770 Возвращает FSplineMeshSceneProxyDesc(this).ComputeVisualMeshSplineTRange(MinT, MaxT)
```

<a id="sym-1323281"></a>

## USplineMeshComponent::ComputeDistortedBounds

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 773 · function

```
FBox USplineMeshComponent::ComputeDistortedBounds(const FTransform & InLocalToWorld,const FBoxSphereBounds & InMeshBounds,const FBoxSphereBounds * InBoundsToDistort) const
```

AST · строки 773–776

```
775 Возвращает FSplineMeshSceneProxyDesc(this).ComputeDistortedBounds(InLocalToWorld, InMeshBounds, InBoundsToDistort)
```

<a id="sym-1323282"></a>

## USplineMeshComponent::SupportsDefaultCollision

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 778 · function

```
bool USplineMeshComponent::SupportsDefaultCollision()
```

AST · строки 778–784

```
783 Возвращает GetBodySetup() != nullptr
```

<a id="sym-1323283"></a>

## USplineMeshComponent::GetSocketTransform

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 786 · function

```
FTransform USplineMeshComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 786–819

```
788 Если (InSocketName != NAME_None)
790   Объявляет — UStaticMeshSocket const* const Socket = GetSocketByName(InSocketName);
791   Если (Socket)
793     Объявляет — FTransform SocketTransform(Socket->RelativeRotation, Socket->RelativeLocation * GetAxisMask(ForwardAxis), Socket->RelativeScale);
794     Записывает в SocketTransform значение SocketTransform * CalcSliceTransform(UE::SplineMesh::RealToFloatChecked(GetAxisValueRef(Socket->RelativeLocation, ForwardAxis)))
796     Выбор ветви — switch (TransformSpace)
798       Ветка RTS_World
800         Возвращает SocketTransform * GetComponentToWorld()
802       Ветка RTS_Actor
804         Если (const AActor* Actor = GetOwner())
806           Возвращает (SocketTransform * GetComponentToWorld()).GetRelativeTransform(Actor->GetTransform())
808         Выходит из ближайшего цикла или switch — break;
810       Ветка RTS_Component
812         Возвращает SocketTransform
818 Возвращает Super::GetSocketTransform(InSocketName, TransformSpace)
```

<a id="sym-1323284"></a>

## USplineMeshComponent::CalcSliceTransform

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 821 · function

```
FTransform USplineMeshComponent::CalcSliceTransform(const float DistanceAlong) const
```

AST · строки 821–824

```
823 Возвращает FSplineMeshSceneProxyDesc(this).CalcSliceTransform(DistanceAlong)
```

<a id="sym-1323285"></a>

## USplineMeshComponent::CalcSliceTransformAtSplineOffset

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 826 · function

```
FTransform USplineMeshComponent::CalcSliceTransformAtSplineOffset(const float Alpha,const float MinT,const float MaxT) const
```

AST · строки 826–829

```
828 Возвращает FSplineMeshSceneProxyDesc(this).CalcSliceTransformAtSplineOffset(Alpha, MinT, MaxT)
```

<a id="sym-1323286"></a>

## USplineMeshComponent::PropagateSplineDeformationToMesh

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 831 · function

```
void USplineMeshComponent::PropagateSplineDeformationToMesh(FMeshDescription & InOutMeshDescription) const
```

AST · строки 831–866

```
833 Объявляет — FStaticMeshAttributes Attributes(InOutMeshDescription);
835 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
836 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
837 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
838 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
841 Объявляет — int32 WedgeIndex = 0;
842 Перебор — for (const FTriangleID TriangleID : InOutMeshDescription.Triangles().GetElementIDs())
844   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner, ++WedgeIndex)
846     Объявляет — const FVertexInstanceID VertexInstanceID = InOutMeshDescription.GetTriangleVertexInstance(TriangleID, Corner);
847     Объявляет — const FVertexID VertexID = InOutMeshDescription.GetVertexInstanceVertex(VertexInstanceID);
848     Объявляет — const float& AxisValue = USplineMeshComponent::GetAxisValueRef(VertexPositions[VertexID], ForwardAxis);
849     Объявляет — FTransform SliceTransform = CalcSliceTransform(AxisValue);
850     Объявляет — FVector TangentY = FVector::CrossProduct((FVector)VertexInstanceNormals[VertexInstanceID], (FVector)VertexInstanceTangents[VertexInstanceID]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceID];
851     Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)SliceTransform.TransformVector((FVector)VertexInstanceTangents[VertexInstanceID])
852     Записывает в TangentY значение SliceTransform.TransformVector(TangentY)
853     Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)SliceTransform.TransformVector((FVector)VertexInstanceNormals[VertexInstanceID])
854     Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign((FVector)VertexInstanceTangents[VertexInstanceID], TangentY, (FVector)VertexInstanceNormals[VertexInstanceID])
859 Перебор — for (const FVertexID VertexID : InOutMeshDescription.Vertices().GetElementIDs())
861   Объявляет — float& AxisValue = USplineMeshComponent::GetAxisValueRef(VertexPositions[VertexID], ForwardAxis);
862   Объявляет — FTransform SliceTransform = CalcSliceTransform(AxisValue);
863   Записывает в AxisValue значение 0.0f
864   Записывает в VertexPositions[VertexID] значение (FVector3f)SliceTransform.TransformPosition((FVector)VertexPositions[VertexID])
```

<a id="sym-1323287"></a>

## USplineMeshComponent::GetPhysicsTriMeshData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 868 · function

```
bool USplineMeshComponent::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

AST · строки 868–888

```
870 Если (GetStaticMesh())
872   Вызывает GetStaticMesh()->GetPhysicsTriMeshData(CollisionData, InUseAllTriData)
874   Объявляет — FVector3f Mask = FVector3f(1, 1, 1);
875   Вложенное определение — GetAxisValueRef(Mask, ForwardAxis) = 0;
877   Перебор — for (FVector3f& CollisionVert : CollisionData->Vertices)
879     Записывает в CollisionVert значение (FVector3f)CalcSliceTransform(GetAxisValueRef(CollisionVert, ForwardAxis)).TransformPosition(FVector(CollisionVert * Mask))
882   Записывает в CollisionData->bDeformableMesh значение true
884   Возвращает true
887 Возвращает false
```

<a id="sym-1323288"></a>

## USplineMeshComponent::ContainsPhysicsTriMeshData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 890 · function

```
bool USplineMeshComponent::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

AST · строки 890–898

```
892 Если (GetStaticMesh())
894   Возвращает GetStaticMesh()->ContainsPhysicsTriMeshData(InUseAllTriData)
897 Возвращает false
```

<a id="sym-1323289"></a>

## USplineMeshComponent::GetTriMeshSizeEstimates

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 900 · function

```
bool USplineMeshComponent::GetTriMeshSizeEstimates(struct FTriMeshCollisionDataEstimates & OutTriMeshEstimates,bool bInUseAllTriData) const
```

AST · строки 900–908

```
902 Если (GetStaticMesh())
904   Возвращает GetStaticMesh()->GetTriMeshSizeEstimates(OutTriMeshEstimates, bInUseAllTriData)
907 Возвращает false
```

<a id="sym-1323290"></a>

## USplineMeshComponent::GetNavigationBounds

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 910 · function

```
FBox USplineMeshComponent::GetNavigationBounds() const
```

AST · строки 910–913

```
912 Возвращает CachedNavigationBounds
```

<a id="sym-1323291"></a>

## USplineMeshComponent::GetMeshId

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 915 · function

```
void USplineMeshComponent::GetMeshId(FString & OutMeshId)
```

AST · строки 915–919

```
918 Возвращает const_cast<const USplineMeshComponent*>(this)->GetMeshId(OutMeshId)
```

<a id="sym-1323292"></a>

## USplineMeshComponent::GetMeshId

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 921 · function

```
void USplineMeshComponent::GetMeshId(FString & OutMeshId) const
```

AST · строки 921–973

```
924 Если (GetStaticMesh())
926   Вызывает GetStaticMesh()->GetMeshId(OutMeshId)
936 Если (BodySetup != nullptr && BodySetup->BodySetupGuid == CachedMeshBodySetupGuid)
938   Объявляет — FSplineMeshParams MutableSplineParams = SplineParams;
939   Объявляет — FVector MutableSplineUpDir = SplineUpDir;
940   Объявляет — float MutableSplineBoundaryMin = SplineBoundaryMin;
941   Объявляет — float MutableSplineBoundaryMax = SplineBoundaryMax;
942   Объявляет — TEnumAsByte<ESplineMeshAxis::Type> MutableForwardAxis = ForwardAxis;
943   Объявляет — bool bMutableSmoothInterp = bSmoothInterpRollScale;
945   Объявляет — TArray<uint8> TempBytes;
946   Вызывает TempBytes.Reserve(256)
948   Объявляет — FMemoryWriter Ar(TempBytes);
949   Операция — Ar << MutableSplineParams.StartPos
950   Операция — Ar << MutableSplineParams.StartTangent
951   Операция — Ar << MutableSplineParams.StartScale
952   Операция — Ar << MutableSplineParams.StartRoll
953   Операция — Ar << MutableSplineParams.StartOffset
954   Операция — Ar << MutableSplineParams.EndPos
955   Операция — Ar << MutableSplineParams.EndTangent
956   Операция — Ar << MutableSplineParams.EndScale
957   Операция — Ar << MutableSplineParams.EndRoll
958   Операция — Ar << MutableSplineParams.EndOffset
959   Операция — Ar << MutableSplineUpDir
960   Операция — Ar << bMutableSmoothInterp
961   Операция — Ar << MutableForwardAxis
962   Операция — Ar << MutableSplineBoundaryMin
963   Операция — Ar << MutableSplineBoundaryMax
966   Объявляет — const uint8* SettingsAsBytes = TempBytes.GetData();
967   Вызывает OutMeshId.Reserve(OutMeshId.Len() + TempBytes.Num() + 1)
968   Цикл — for (int32 ByteIndex = 0; ByteIndex < TempBytes.Num(); ++ByteIndex)
970     Вызывает ByteToHex(SettingsAsBytes[ByteIndex], OutMeshId)
```

<a id="sym-1323293"></a>

## USplineMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 975 · function

```
void USplineMeshComponent::OnCreatePhysicsState()
```

AST · строки 975–992

```
977 Ветка препроцессора — #if WITH_EDITOR
978   Если (IsVisualizationComponent())
980     Возвращает Super::OnCreatePhysicsState()
985 Объявляет — const FGuid MeshBodySetupGuid = (GetStaticMesh() != nullptr ? GetStaticMesh()->GetBodySetup()->BodySetupGuid : FGuid());
986 Если (CachedMeshBodySetupGuid != MeshBodySetupGuid)
988   Вызывает RecreateCollision()
991 Возвращает Super::OnCreatePhysicsState()
```

<a id="sym-1323294"></a>

## USplineMeshComponent::GetBodySetup

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 994 · function

```
UBodySetup * USplineMeshComponent::GetBodySetup()
```

AST · строки 994–998

```
997 Возвращает const_cast<const USplineMeshComponent*>(this)->GetBodySetup()
```

<a id="sym-1323295"></a>

## USplineMeshComponent::GetBodySetup

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1000 · function

```
UBodySetup * USplineMeshComponent::GetBodySetup() const
```

AST · строки 1000–1010

```
1004 Если (BodySetup != nullptr && (BodySetup->TriMeshGeometries.Num() || BodySetup->AggGeom.GetElementCount() > 0))
1006   Возвращает BodySetup
1009 Возвращает nullptr
```

<a id="sym-1323296"></a>

## USplineMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1012 · function

```
bool USplineMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 1012–1058

```
1017 Если (GetStaticMesh() != nullptr && GetStaticMesh()->GetNavCollision() != nullptr)
1019   Объявляет — const UNavCollisionBase* NavCollision = GetStaticMesh()->GetNavCollision();
1021   Если (ensure(!NavCollision->IsDynamicObstacle()))
1023     Если (NavCollision->HasConvexGeometry())
1025       Объявляет — FVector Mask = FVector(1, 1, 1);
1026       Вложенное определение — GetAxisValueRef(Mask, ForwardAxis) = 0;
1028       Объявляет — TArray<FVector> VertexBuffer;
1029       Вызывает VertexBuffer.Reserve(FMath::Max(NavCollision->GetConvexCollision().VertexBuffer.Num(), NavCollision->GetTriMeshCollision().VertexBuffer.Num()))
1031       Цикл — for (int32 i = 0; i < NavCollision->GetConvexCollision().VertexBuffer.Num(); ++i)
1033         Объявляет — FVector Vertex = NavCollision->GetConvexCollision().VertexBuffer[i];
1034         Записывает в Vertex значение CalcSliceTransform(UE::SplineMesh::RealToFloatChecked(GetAxisValueRef(Vertex, ForwardAxis))).TransformPosition(Vertex * Mask)
1035         Вызывает VertexBuffer.Add(Vertex)
1037       Вызывает GeomExport.ExportCustomMesh(VertexBuffer.GetData(), VertexBuffer.Num(), NavCollision->GetConvexCollision().IndexBuffer.GetData(), NavCollision->GetConvexCollision().IndexBuffer.Num(), GetComponentTransform())
1041       Вызывает VertexBuffer.Reset()
1042       Цикл — for (int32 i = 0; i < NavCollision->GetTriMeshCollision().VertexBuffer.Num(); ++i)
1044         Объявляет — FVector Vertex = NavCollision->GetTriMeshCollision().VertexBuffer[i];
1045         Записывает в Vertex значение CalcSliceTransform(UE::SplineMesh::RealToFloatChecked(GetAxisValueRef(Vertex, ForwardAxis))).TransformPosition(Vertex * Mask)
1046         Вызывает VertexBuffer.Add(Vertex)
1048       Вызывает GeomExport.ExportCustomMesh(VertexBuffer.GetData(), VertexBuffer.Num(), NavCollision->GetTriMeshCollision().IndexBuffer.GetData(), NavCollision->GetTriMeshCollision().IndexBuffer.Num(), GetComponentTransform())
1052       Возвращает false
1057 Возвращает true
```

<a id="sym-1323297"></a>

## USplineMeshComponent::DestroyBodySetup

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1060 · function

```
void USplineMeshComponent::DestroyBodySetup()
```

AST · строки 1060–1070

```
1062 Если (BodySetup != nullptr)
1064   Вызывает BodySetup->MarkAsGarbage()
1065   Записывает в BodySetup значение nullptr
1066   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1067     Вызывает CachedMeshBodySetupGuid.Invalidate()
```

<a id="sym-1323298"></a>

## USplineMeshComponent::RecreateCollision

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1072 · function

```
void USplineMeshComponent::RecreateCollision()
```

AST · строки 1072–1178

```
1074 Если (GetStaticMesh())
1076   Если (BodySetup == nullptr)
1078     Записывает в BodySetup значение DuplicateObject<UBodySetup>(GetStaticMesh()->GetBodySetup(), this)
1079     Вызывает BodySetup->SetFlags(RF_Transactional)
1080     Вызывает BodySetup->InvalidatePhysicsData()
1082   Иначе
1084     Объявляет — const bool bDirtyPackage = false;
1085     Вызывает BodySetup->Modify(bDirtyPackage)
1086     Вызывает BodySetup->InvalidatePhysicsData()
1087     Вызывает BodySetup->CopyBodyPropertiesFrom(GetStaticMesh()->GetBodySetup())
1088     Записывает в BodySetup->CollisionTraceFlag значение GetStaticMesh()->GetBodySetup()->CollisionTraceFlag
1090   Записывает в BodySetup->BodySetupGuid значение GetStaticMesh()->GetBodySetup()->BodySetupGuid
1091   Записывает в CachedMeshBodySetupGuid значение GetStaticMesh()->GetBodySetup()->BodySetupGuid
1093   Записывает в BodySetup->bNeverNeedsCookedCollisionData значение bNeverNeedsCookedCollisionData
1095   Если (BodySetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple)
1097     Вызывает BodySetup->AggGeom.EmptyElements()
1099   Иначе
1101     Объявляет — FVector Mask = FVector(1, 1, 1);
1102     Вложенное определение — GetAxisValueRef(Mask, ForwardAxis) = 0;
1105     Перебор — for (FKSphereElem& SphereElem : BodySetup->AggGeom.SphereElems)
1107       Объявляет — const float Z = UE::SplineMesh::RealToFloatChecked(GetAxisValueRef(SphereElem.Center, ForwardAxis));
1108       Объявляет — FTransform SliceTransform = CalcSliceTransform(Z);
1109       Обновляет SphereElem.Center операцией *= с Mask
1111       Обновляет SphereElem.Radius операцией *= с SliceTransform.GetMaximumAxisScale()
1112       Записывает в SphereElem.Center значение SliceTransform.TransformPosition(SphereElem.Center)
1116     Перебор — for (FKSphylElem& SphylElem : BodySetup->AggGeom.SphylElems)
1118       Объявляет — const float Z = UE::SplineMesh::RealToFloatChecked(GetAxisValueRef(SphylElem.Center, ForwardAxis));
1119       Объявляет — FTransform SliceTransform = CalcSliceTransform(Z);
1120       Обновляет SphylElem.Center операцией *= с Mask
1122       Объявляет — FTransform TM = SphylElem.GetTransform();
1123       Записывает в SphylElem.Length значение UE::SplineMesh::RealToFloatChecked((TM * SliceTransform).TransformVector(FVector(0, 0, SphylElem.Length)).Size())
1124       Обновляет SphylElem.Radius операцией *= с SliceTransform.GetMaximumAxisScale()
1126       Вызывает SphylElem.SetTransform(TM * SliceTransform)
1130     Перебор — for (FKBoxElem& BoxElem : BodySetup->AggGeom.BoxElems)
1132       Объявляет — FKConvexElem& ConvexElem = BodySetup->AggGeom.ConvexElems.AddDefaulted_GetRef();
1134       Объявляет — const FVector Radii = FVector(BoxElem.X / 2, BoxElem.Y / 2, BoxElem.Z / 2).ComponentMax(FVector(1.0f));
1135       Объявляет — const FTransform ElementTM = BoxElem.GetTransform();
1136       Вызывает ConvexElem.VertexData.Empty(8)
1137       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(-1, -1, -1)))
1138       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(-1, -1, 1)))
1139       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(-1, 1, -1)))
1140       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(-1, 1, 1)))
1141       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(1, -1, -1)))
1142       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(1, -1, 1)))
1143       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(1, 1, -1)))
1144       Вызывает ConvexElem.VertexData.Add(ElementTM.TransformPosition(Radii * FVector(1, 1, 1)))
1146       Вызывает ConvexElem.UpdateElemBox()
1148     Вызывает BodySetup->AggGeom.BoxElems.Empty()
1151     Перебор — for (FKConvexElem& ConvexElem : BodySetup->AggGeom.ConvexElems)
1153       Объявляет — FTransform TM = ConvexElem.GetTransform();
1154       Перебор — for (FVector& Point : ConvexElem.VertexData)
1157         Объявляет — FVector TransformedPoint = TM.TransformPosition(Point);
1159         Записывает в Point значение CalcSliceTransform(UE::SplineMesh::RealToFloatChecked(GetAxisValueRef(TransformedPoint, ForwardAxis))).TransformPosition(TransformedPoint * Mask)
1163       Вызывает ConvexElem.SetTransform(FTransform::Identity)
1164       Вызывает ConvexElem.UpdateElemBox()
1168   Вызывает BodySetup->CreatePhysicsMeshes()
1172   Вызывает UpdateCollisionFromStaticMesh()
1174 Иначе
1176   Вызывает DestroyBodySetup()
```

<a id="sym-1323299"></a>

## USplineMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1180 · function

```
TStructOnScope<FActorComponentInstanceData> USplineMeshComponent::GetComponentInstanceData() const
```

AST · строки 1180–1192

```
1182 Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData;
1183 Если (bAllowSplineEditingPerInstance)
1185   Записывает в InstanceData значение MakeStructOnScope<FActorComponentInstanceData, FSplineMeshInstanceData>(this)
1187 Иначе
1189   Записывает в InstanceData значение Super::GetComponentInstanceData()
1191 Возвращает InstanceData
```

<a id="sym-1323300"></a>

## USplineMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1194 · function

```
void USplineMeshComponent::ApplyComponentInstanceData(FSplineMeshInstanceData * SplineMeshInstanceData)
```

AST · строки 1194–1207

```
1196 Если (SplineMeshInstanceData)
1198   Если (bAllowSplineEditingPerInstance)
1200     Записывает в SplineParams.StartPos значение SplineMeshInstanceData->StartPos
1201     Записывает в SplineParams.EndPos значение SplineMeshInstanceData->EndPos
1202     Записывает в SplineParams.StartTangent значение SplineMeshInstanceData->StartTangent
1203     Вызывает SetEndTangent(SplineMeshInstanceData->EndTangent, false)
1204     Вызывает UpdateRenderStateAndCollision()
```

<a id="sym-1323301"></a>

## FSplineStaticLightingMesh::FSplineStaticLightingMesh

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1220 · function

```
FSplineStaticLightingMesh::FSplineStaticLightingMesh(const USplineMeshComponent * InPrimitive,int32 InLODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

AST · строки 1220–1224

```
1220 Инициализирует — : FStaticMeshStaticLightingMesh(InPrimitive, InLODIndex, InRelevantLights), SplineComponent(InPrimitive)
1223 Пустое тело функции.
```

<a id="sym-1323302"></a>

## FSplineStaticLightingMesh::GetSplineParameters

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1227 · function

```
const struct FSplineMeshParams * FSplineStaticLightingMesh::GetSplineParameters() const
```

Применяет унарный оператор & к SplineComponent->SplineParams и возвращает результат.

AST · строки 1227–1230

```
1229 Возвращает &SplineComponent->SplineParams
```

<a id="sym-1323303"></a>

## USplineMeshComponent::AllocateStaticLightingMesh

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1237 · function

```
FStaticMeshStaticLightingMesh * USplineMeshComponent::AllocateStaticLightingMesh(int32 LODIndex,const TArray<ULightComponent * > & InRelevantLights)
```

AST · строки 1237–1240

```
1239 Возвращает new FSplineStaticLightingMesh(this, LODIndex, InRelevantLights)
```

<a id="sym-1323304"></a>

## USplineMeshComponent::GetTextureStreamingTransformScale

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1243 · function

```
float USplineMeshComponent::GetTextureStreamingTransformScale() const
```

AST · строки 1243–1267

```
1245 Объявляет — FVector::FReal SplineDeformFactor = 1;
1247 Если (GetStaticMesh())
1250   Объявляет — constexpr float MinExtent = 1.0f;
1251   Объявляет — const FBoxSphereBounds UndeformedBounds = GetStaticMesh()->GetBounds().TransformBy(GetComponentTransform());
1252   Если (UndeformedBounds.BoxExtent.X >= MinExtent)
1254     Записывает в SplineDeformFactor значение FMath::Max(SplineDeformFactor, Bounds.BoxExtent.X / UndeformedBounds.BoxExtent.X)
1256   Если (UndeformedBounds.BoxExtent.Y >= MinExtent)
1258     Записывает в SplineDeformFactor значение FMath::Max(SplineDeformFactor, Bounds.BoxExtent.Y / UndeformedBounds.BoxExtent.Y)
1260   Если (UndeformedBounds.BoxExtent.Z >= MinExtent)
1262     Записывает в SplineDeformFactor значение FMath::Max(SplineDeformFactor, Bounds.BoxExtent.Z / UndeformedBounds.BoxExtent.Z)
1266 Возвращает UE::SplineMesh::RealToFloatChecked(SplineDeformFactor) * Super::GetTextureStreamingTransformScale()
```

<a id="sym-1323305"></a>

## USplineMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SplineMeshComponent.cpp, строка 1270 · function

```
void USplineMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1270–1294

```
1272 Объявляет — const FProperty* MemberPropertyThatChanged = PropertyChangedEvent.MemberProperty;
1273 Объявляет — const bool bIsSplineParamsChange = MemberPropertyThatChanged && MemberPropertyThatChanged->GetNameCPP() == TEXT("SplineParams");
1274 Если (bIsSplineParamsChange)
1276   Вызывает SetEndTangent(SplineParams.EndTangent, false)
1279 Вызывает UStaticMeshComponent::PostEditChangeProperty(PropertyChangedEvent)
1282 Если (bIsSplineParamsChange)
1284   Объявляет — IHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<IHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
1285   Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
1286   Вызывает Utilities->HandleActorModified(GetOwner())
1289 Если (MemberPropertyThatChanged && (MemberPropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(USplineMeshComponent, bNeverNeedsCookedCollisionData)))
1292   Вызывает SetbNeverNeedsCookedCollisionData(bNeverNeedsCookedCollisionData)
```

<a id="sym-1323306"></a>

## USpotLightComponent::USpotLightComponent

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 15 · function

```
USpotLightComponent::USpotLightComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–33

```
16 Инициализирует — : Super(ObjectInitializer)
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Если (!IsRunningCommandlet())
21     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> StaticTexture(TEXT("/Engine/EditorResources/LightIcons/S_LightSpot"));
22     Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> DynamicTexture(TEXT("/Engine/EditorResources/LightIcons/S_LightSpotMove"));
24     Записывает в StaticEditorTexture значение StaticTexture.Object
25     Записывает в StaticEditorTextureScale значение 0.5f
26     Записывает в DynamicEditorTexture значение DynamicTexture.Object
27     Записывает в DynamicEditorTextureScale значение 0.5f
31 Записывает в InnerConeAngle значение 0.0f
32 Записывает в OuterConeAngle значение 44.0f
```

<a id="sym-1323307"></a>

## USpotLightComponent::GetClampedConeAngles

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 35 · function

```
FVector2f USpotLightComponent::GetClampedConeAngles(float InInnerConeAngle,float InOuterConeAngle)
```

AST · строки 35–41

```
37 Объявляет — FVector2f ConeAngles;
38 Записывает в ConeAngles.X значение FMath::Clamp(InInnerConeAngle, 0.0f, 88.9f) * (float)UE_PI / 180.0f
39 Записывает в ConeAngles.Y значение FMath::Clamp(InOuterConeAngle * (float)UE_PI / 180.0f, ConeAngles.X + 0.001f, 88.9f * (float)UE_PI / 180.0f + 0.001f)
40 Возвращает ConeAngles
```

<a id="sym-1323308"></a>

## USpotLightComponent::GetClampedConeAngles

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 43 · function

```
FVector2f USpotLightComponent::GetClampedConeAngles() const
```

Возвращает результат GetClampedConeAngles с аргументами InnerConeAngle, OuterConeAngle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetClampedConeAngles(InnerConeAngle, OuterConeAngle)
```

<a id="sym-1323309"></a>

## USpotLightComponent::GetHalfConeAngle

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 48 · function

```
float USpotLightComponent::GetHalfConeAngle() const
```

AST · строки 48–52

```
50 Объявляет — const FVector2f ClampedConeAngles = GetClampedConeAngles();
51 Возвращает ClampedConeAngles.Y
```

<a id="sym-1323310"></a>

## USpotLightComponent::GetCosHalfConeAngle

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 54 · function

```
float USpotLightComponent::GetCosHalfConeAngle() const
```

AST · строки 54–57

```
56 Возвращает FMath::Cos(GetHalfConeAngle())
```

<a id="sym-1323311"></a>

## USpotLightComponent::SetInnerConeAngle

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 59 · function

```
void USpotLightComponent::SetInnerConeAngle(float NewInnerConeAngle)
```

AST · строки 59–67

```
61 Если (AreDynamicDataChangesAllowed(false) && NewInnerConeAngle != InnerConeAngle)
64   Записывает в InnerConeAngle значение NewInnerConeAngle
65   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323312"></a>

## USpotLightComponent::SetOuterConeAngle

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 69 · function

```
void USpotLightComponent::SetOuterConeAngle(float NewOuterConeAngle)
```

AST · строки 69–77

```
71 Если (AreDynamicDataChangesAllowed(false) && NewOuterConeAngle != OuterConeAngle)
74   Записывает в OuterConeAngle значение NewOuterConeAngle
75   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323313"></a>

## USpotLightComponent::ComputeLightBrightness

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 79 · function

```
float USpotLightComponent::ComputeLightBrightness() const
```

AST · строки 79–109

```
81 Объявляет — float LightBrightness = ULightComponent::ComputeLightBrightness();
83 Если (bUseInverseSquaredFalloff)
85   Если (IntensityUnits == ELightUnits::Candelas)
87     Обновляет LightBrightness операцией *= с (100.f * 100.f)
89   Иначе
89     Если (IntensityUnits == ELightUnits::Nits)
92       Объявляет — float AreaInCm2 = (4 * UE_PI) * SourceRadius * (SourceRadius + 0.5f * SourceLength);
93       Обновляет LightBrightness операцией *= с AreaInCm2
95     Иначе
95       Если (IntensityUnits == ELightUnits::Lumens)
97         Обновляет LightBrightness операцией *= с (100.f * 100.f / 2.f / UE_PI / (1.f - GetCosHalfConeAngle()))
99       Иначе
99         Если (IntensityUnits == ELightUnits::EV)
101           Записывает в LightBrightness значение EV100ToLuminance(LightBrightness) * (100.f * 100.f)
103         Иначе
105           Обновляет LightBrightness операцией *= с 16
108 Возвращает LightBrightness
```

<a id="sym-1323314"></a>

## USpotLightComponent::SetLightBrightness

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 112 · function

```
void USpotLightComponent::SetLightBrightness(float InBrightness)
```

AST · строки 112–143

```
114 Если (bUseInverseSquaredFalloff)
116   Если (IntensityUnits == ELightUnits::Candelas)
118     Вызывает ULightComponent::SetLightBrightness(InBrightness / (100.f * 100.f))
120   Иначе
120     Если (IntensityUnits == ELightUnits::Nits)
123       Объявляет — float AreaInCm2 = (4 * UE_PI) * SourceRadius * (SourceRadius + 0.5f * SourceLength);
124       Вызывает ULightComponent::SetLightBrightness(InBrightness / AreaInCm2)
126     Иначе
126       Если (IntensityUnits == ELightUnits::Lumens)
128         Вызывает ULightComponent::SetLightBrightness(InBrightness / (100.f * 100.f / 2.f / UE_PI / (1.f - GetCosHalfConeAngle())))
130       Иначе
130         Если (IntensityUnits == ELightUnits::EV)
132           Вызывает ULightComponent::SetLightBrightness(LuminanceToEV100(InBrightness / (100.f * 100.f)))
134         Иначе
136           Вызывает ULightComponent::SetLightBrightness(InBrightness / 16)
139 Иначе
141   Вызывает ULightComponent::SetLightBrightness(InBrightness)
```

<a id="sym-1323315"></a>

## USpotLightComponent::GetStreamingBounds

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 145 · function

```
FBox USpotLightComponent::GetStreamingBounds() const
```

AST · строки 145–149

```
147 Объявляет — const FSphere BoundingSphere = GetBoundingSphere();
148 Возвращает FBox(BoundingSphere)
```

<a id="sym-1323316"></a>

## IsSpotLightSupported

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 152 · function

```
bool IsSpotLightSupported(const USpotLightComponent * InLight)
```

AST · строки 152–163

```
154 Если (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 && InLight->IsMovable())
156   Если (!IsMobileDeferredShadingEnabled(GMaxRHIShaderPlatform))
159     Возвращает MobileForwardEnableLocalLights(GMaxRHIShaderPlatform)
162 Возвращает true
```

<a id="sym-1323317"></a>

## USpotLightComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 165 · function

```
FLightSceneProxy * USpotLightComponent::CreateSceneProxy() const
```

AST · строки 165–172

```
167 Если (IsSpotLightSupported(this) && !IsPSOPrecaching())
169   Возвращает new FSpotLightSceneProxy(this)
171 Возвращает nullptr
```

<a id="sym-1323318"></a>

## USpotLightComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 174 · function

```
void USpotLightComponent::PrecachePSOs()
```

AST · строки 174–180

```
176 Если (IsSpotLightSupported(this))
178   Вызывает Super::PrecachePSOs()
```

<a id="sym-1323319"></a>

## USpotLightComponent::GetBoundingSphere

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 182 · function

```
FSphere USpotLightComponent::GetBoundingSphere() const
```

AST · строки 182–188

```
184 Объявляет — FSphere::FReal ConeAngle = GetHalfConeAngle();
185 Объявляет — FSphere::FReal CosConeAngle = FMath::Cos(ConeAngle);
186 Объявляет — FSphere::FReal SinConeAngle = FMath::Sin(ConeAngle);
187 Возвращает FMath::ComputeBoundingSphereForCone(GetComponentTransform().GetLocation(), GetDirection(), (FSphere::FReal)AttenuationRadius, CosConeAngle, SinConeAngle)
```

<a id="sym-1323320"></a>

## USpotLightComponent::AffectsBounds

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 190 · function

```
bool USpotLightComponent::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

AST · строки 190–218

```
192 Если (!Super::AffectsBounds(InBounds))
194   Возвращает false
197 Объявляет — const FVector2f ClampedConeAngles = GetClampedConeAngles();
199 Объявляет — float Sin = FMath::Sin(ClampedConeAngles.Y), Cos = FMath::Cos(ClampedConeAngles.Y);
202 Объявляет — FVector U = GetComponentLocation() - (InBounds.SphereRadius / Sin) * GetDirection(), D = InBounds.Origin - U;
204 Объявляет — float dsqr = D | D, E = GetDirection() | D;
206 Если (E > 0.0f && E * E >= dsqr * FMath::Square(Cos))
208   Записывает в D значение InBounds.Origin - GetComponentLocation()
209   Записывает в dsqr значение D | D
210   Записывает в E значение -(GetDirection() | D)
211   Если (E > 0.0f && E * E >= dsqr * FMath::Square(Sin))
212     Возвращает dsqr <= FMath::Square(InBounds.SphereRadius)
213   Иначе
214     Возвращает true
217 Возвращает false
```

<a id="sym-1323321"></a>

## USpotLightComponent::GetLightType

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 223 · function

```
ELightComponentType USpotLightComponent::GetLightType() const
```

AST · строки 223–226

```
225 Возвращает LightType_Spot
```

<a id="sym-1323322"></a>

## USpotLightComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 230 · function

```
void USpotLightComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 230–245

```
232 Если (PropertyChangedEvent.Property)
234   Если (PropertyChangedEvent.Property->GetFName() == TEXT("InnerConeAngle"))
236     Записывает в OuterConeAngle значение FMath::Max(InnerConeAngle, OuterConeAngle)
238   Иначе
238     Если (PropertyChangedEvent.Property->GetFName() == TEXT("OuterConeAngle"))
240       Записывает в InnerConeAngle значение FMath::Min(InnerConeAngle, OuterConeAngle)
244 Вызывает UPointLightComponent::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1323323"></a>

## USpotLightComponent::BuildSceneProxyDesc

Source/Runtime/Engine/Private/Components/SpotLightComponent.cpp, строка 249 · function

```
void USpotLightComponent::BuildSceneProxyDesc(const USpotLightComponent & InLightComponent,FSpotLightSceneProxyDesc & OutProxyDesc)
```

AST · строки 249–255

```
251 Вызывает UPointLightComponent::BuildSceneProxyDesc(InLightComponent, OutProxyDesc)
253 Записывает в OutProxyDesc.InnerConeAngle значение InLightComponent.InnerConeAngle
254 Записывает в OutProxyDesc.OuterConeAngle значение InLightComponent.OuterConeAngle
```

<a id="sym-1323324"></a>

## FStaticMeshComponentInstanceData::FStaticMeshComponentInstanceData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 75 · function

```
FStaticMeshComponentInstanceData::FStaticMeshComponentInstanceData(const UStaticMeshComponent * SourceComponent)
```

AST · строки 75–102

```
76 Инициализирует — : FPrimitiveComponentInstanceData(SourceComponent) , StaticMesh(SourceComponent->GetStaticMesh())
79 Перебор — for (const FStaticMeshComponentLODInfo& LODDataEntry : SourceComponent->LODData)
81   Вызывает CachedStaticLighting.Add(LODDataEntry.OriginalMapBuildDataId)
82   Вызывает CachedStaticLighting.Add(LODDataEntry.MapBuildDataId)
86 Записывает в StreamingTextureData значение SourceComponent->StreamingTextureData
87 Ветка препроцессора — #if WITH_EDITORONLY_DATA
88   Записывает в MaterialStreamingRelativeBoxes значение SourceComponent->MaterialStreamingRelativeBoxes
92 Цикл — for (int32 LODIndex = 0; LODIndex < SourceComponent->LODData.Num(); ++LODIndex)
94   Объявляет — const FStaticMeshComponentLODInfo& LODInfo = SourceComponent->LODData[LODIndex];
97   Если (LODInfo.OverrideVertexColors && LODInfo.OverrideVertexColors->GetNumVertices() > 0)
99     Вызывает AddVertexColorData(LODInfo, LODIndex)
```

<a id="sym-1323325"></a>

## FStaticMeshComponentInstanceData::ContainsData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 104 · function

```
bool FStaticMeshComponentInstanceData::ContainsData() const
```

AST с фрагментами · строки 104–113

```
106 Возвращает Super::ContainsData() || StreamingTextureData.Num() > 0 || CachedStaticLighting.Num() > 0 #if WITH_EDITORONLY_DATA || MaterialStreamingRelativeBoxes.Num() > 0 #endif || StaticMesh != nullptr
```

<a id="sym-1323326"></a>

## FStaticMeshComponentInstanceData::ApplyToComponent

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 115 · function

```
void FStaticMeshComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 115–122

```
117 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
118 Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
120   Вызывает CastChecked<UStaticMeshComponent>(Component)->ApplyComponentInstanceData(this)
```

<a id="sym-1323327"></a>

## FStaticMeshComponentInstanceData::AddReferencedObjects

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 124 · function

```
void FStaticMeshComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 124–128

```
126 Вызывает Super::AddReferencedObjects(Collector)
127 Вызывает Collector.AddReferencedObject(StaticMesh)
```

<a id="sym-1323328"></a>

## FStaticMeshComponentInstanceData::AddVertexColorData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 131 · function

```
void FStaticMeshComponentInstanceData::AddVertexColorData(const struct FStaticMeshComponentLODInfo & LODInfo,uint32 LODIndex)
```

AST · строки 131–141

```
133 Если (VertexColorLODs.Num() <= (int32)LODIndex)
135   Вызывает VertexColorLODs.SetNum(LODIndex + 1)
137 Объявляет — FStaticMeshVertexColorLODData& VertexColorData = VertexColorLODs[LODIndex];
138 Записывает в VertexColorData.LODIndex значение LODIndex
139 Записывает в VertexColorData.PaintedVertices значение LODInfo.PaintedVertices
140 Вызывает LODInfo.OverrideVertexColors->GetVertexColors(VertexColorData.VertexBufferColors)
```

<a id="sym-1323329"></a>

## FStaticMeshComponentInstanceData::ApplyVertexColorData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 144 · function

```
bool FStaticMeshComponentInstanceData::ApplyVertexColorData(UStaticMeshComponent * StaticMeshComponent) const
```

AST · строки 144–198

```
146 Объявляет — bool bAppliedAnyData = false;
148 Если (StaticMeshComponent != NULL)
150   Вызывает StaticMeshComponent->SetLODDataCount(VertexColorLODs.Num(), StaticMeshComponent->LODData.Num())
156   Цикл — for(int32 LODIndex = 0; LODIndex < StaticMeshComponent->LODData.Num(); ++LODIndex)
158     Объявляет — FStaticMeshComponentLODInfo& LODInfo = StaticMeshComponent->LODData[LODIndex];
159     Если (CachedStaticLighting.IsValidIndex((LODIndex*2)+1))
161       Записывает в LODInfo.OriginalMapBuildDataId значение CachedStaticLighting[(LODIndex*2)]
162       Записывает в LODInfo.MapBuildDataId значение CachedStaticLighting[(LODIndex*2)+1]
166   Цикл — for (int32 LODDataIndex = 0; LODDataIndex < VertexColorLODs.Num(); ++LODDataIndex)
168     Объявляет — const FStaticMeshVertexColorLODData& VertexColorLODData = VertexColorLODs[LODDataIndex];
169     Объявляет — uint32 LODIndex = VertexColorLODData.LODIndex;
171     Если (StaticMeshComponent->LODData.IsValidIndex(LODIndex))
173       Объявляет — FStaticMeshComponentLODInfo& LODInfo = StaticMeshComponent->LODData[LODIndex];
178       Вызывает StaticMeshComponent->RemoveInstanceVertexColorsFromLOD(LODIndex)
182       Если (LODInfo.OverrideVertexColors == NULL && VertexColorLODData.VertexBufferColors.Num() > 0)
184         Записывает в LODInfo.PaintedVertices значение VertexColorLODData.PaintedVertices
186         Записывает в LODInfo.OverrideVertexColors значение new FColorVertexBuffer
187         Вызывает LODInfo.OverrideVertexColors->InitFromColorArray(VertexColorLODData.VertexBufferColors)
189         Вызывает check(LODInfo.OverrideVertexColors->GetStride() > 0)
190         Вызывает BeginInitResource(LODInfo.OverrideVertexColors)
191         Записывает в bAppliedAnyData значение true
197 Возвращает bAppliedAnyData
```

<a id="sym-1323330"></a>

## UStaticMeshComponent::UStaticMeshComponent

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 200 · function

```
UStaticMeshComponent::UStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 200–246

```
201 Инициализирует — : Super(ObjectInitializer)
203 Записывает в PrimaryComponentTick.bCanEverTick значение false
206 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
208 Записывает в WireframeColorOverride значение FColor(255, 255, 255, 255)
210 Записывает в MinLOD значение 0
211 Записывает в bOverrideLightMapRes значение false
212 Записывает в OverriddenLightMapRes значение 64
213 Записывает в SubDivisionStepSize значение 32
214 Записывает в bUseSubDivisions значение true
215 Записывает в StreamingDistanceMultiplier значение 1.0f
216 Записывает в bBoundsChangeTriggersStreamingDataRebuild значение true
217 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
218 Записывает в bOverrideNavigationExport значение false
219 Записывает в bForceNavigationObstacle значение true
220 Записывает в bSupportMeshPainting значение true
221 Записывает в bEnableVertexColorMeshPainting значение true
222 Записывает в bEnableTextureColorMeshPainting значение true
223 Записывает в bForceNaniteForMasked значение false
224 Записывает в bDisallowNanite значение false
225 Записывает в bForceDisableNanite значение false
226 Записывает в bEvaluateWorldPositionOffset значение true
227 Записывает в bWorldPositionOffsetWritesVelocity значение true
228 Записывает в bEvaluateWorldPositionOffsetInRayTracing значение false
229 Записывает в bInitialEvaluateWorldPositionOffset значение false
230 Записывает в bMipLevelCallbackRegistered значение false
231 Записывает в DistanceFieldIndirectShadowMinVisibility значение .1f
232 Записывает в GetBodyInstance()->bAutoWeld значение true
234 Ветка препроцессора — #if WITH_EDITORONLY_DATA
235   Записывает в SelectedEditorSection значение INDEX_NONE
236   Записывает в SectionIndexPreview значение INDEX_NONE
237   Записывает в SelectedEditorMaterial значение INDEX_NONE
238   Записывает в MaterialIndexPreview значение INDEX_NONE
239   Записывает в StaticMeshImportVersion значение BeforeImportStaticMeshVersionWasAdded
240   Записывает в bCustomOverrideVertexColorPerLOD значение false
241   Записывает в bDisplayVertexColors значение false
242   Записывает в bDisplayPhysicalMaterialMasks значение false
243   Записывает в bDisplayNaniteFallbackMesh значение false
244   Записывает в bRegistering значение false
```

<a id="sym-1323331"></a>

## UStaticMeshComponent::~UStaticMeshComponent

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 248 · function

```
UStaticMeshComponent::~UStaticMeshComponent()
```

AST · строки 248–251

```
249 Пустое тело функции.
```

<a id="sym-1323332"></a>

## UStaticMeshComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 255 · function

```
void UStaticMeshComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 255–262

```
257 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
259 Объявляет — FDoRepLifetimeParams Params;
260 Записывает в Params.bIsPushBased значение true
261 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UStaticMeshComponent, StaticMesh, Params)
```

<a id="sym-1323333"></a>

## UStaticMeshComponent::OnRep_StaticMesh

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 266 · function

```
void UStaticMeshComponent::OnRep_StaticMesh(class UStaticMesh * OldStaticMesh)
```

AST · строки 266–281

```
269 Если (OldStaticMesh != StaticMesh)
273   Объявляет — UStaticMesh* NewStaticMesh = StaticMesh;
276   Вызывает SetStaticMeshInternal(OldStaticMesh)
279   Вызывает SetStaticMesh(NewStaticMesh)
```

<a id="sym-1323334"></a>

## UStaticMeshComponent::HasAnySockets

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 283 · function

```
bool UStaticMeshComponent::HasAnySockets() const
```

AST · строки 283–286

```
285 Возвращает (GetStaticMesh() != NULL) && (GetStaticMesh()->Sockets.Num() > 0)
```

<a id="sym-1323335"></a>

## UStaticMeshComponent::QuerySupportedSockets

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 288 · function

```
void UStaticMeshComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 288–300

```
290 Если (GetStaticMesh() != NULL)
292   Цикл — for (int32 SocketIdx = 0; SocketIdx < GetStaticMesh()->Sockets.Num(); ++SocketIdx)
294     Если (UStaticMeshSocket* Socket = GetStaticMesh()->Sockets[SocketIdx])
296       Операция — new (OutSockets) FComponentSocketDescription(Socket->SocketName, EComponentSocketType::Socket)
```

<a id="sym-1323336"></a>

## UStaticMeshComponent::GetDetailedInfoInternal

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 302 · function

```
FString UStaticMeshComponent::GetDetailedInfoInternal() const
```

AST · строки 302–316

```
304 Объявляет — FString Result;
306 Если ( GetStaticMesh() != NULL )
308   Записывает в Result значение GetStaticMesh()->GetPathName( NULL )
310 Иначе
312   Записывает в Result значение TEXT("No_StaticMesh")
315 Возвращает Result
```

<a id="sym-1323337"></a>

## UStaticMeshComponent::AddReferencedObjects

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 319 · function

```
void UStaticMeshComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 319–332

```
321 Объявляет — UStaticMeshComponent* This = CastChecked<UStaticMeshComponent>(InThis);
322 Вызывает FPlatformMisc::Prefetch(This, offsetof(UStaticMeshComponent, LODData))
323 Вызывает Super::AddReferencedObjects(This, Collector)
325 Перебор — for (FStaticMeshComponentLODInfo& LodInfo : This->LODData)
327   Если (LodInfo.OverrideMapBuildData)
329     Вызывает LodInfo.OverrideMapBuildData->AddReferencedObjects(Collector)
```

<a id="sym-1323338"></a>

## UStaticMeshComponent::Serialize

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 335 · function

```
void UStaticMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 335–476

```
337 Вызывает NotifyIfStaticMeshChanged()
339 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
341 Вызывает Ar.UsingCustomVersion(FRenderingObjectVersion::GUID)
342 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
343 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
345 Объявляет — const bool bBeforeRemappedEvaluateWorldPositionOffset = (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) < FFortniteSeasonBranchObjectVersion::RemappedEvaluateWorldPositionOffsetInRayTracing && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::RemappedEvaluateWorldPositionOffsetInRayTracing);
350 Если (Ar.IsLoading() && bBeforeRemappedEvaluateWorldPositionOffset && !GetArchetype()->IsInBlueprint())
352   Записывает в bEvaluateWorldPositionOffset значение false
355 Вызывает Super::Serialize(Ar)
357 Ветка препроцессора — #if WITH_EDITORONLY_DATA
358   Если (Ar.IsCooking())
361     Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); LODIndex++)
363       Записывает в LODData[LODIndex].OwningComponent значение this
368 Операция — Ar << LODData
370 Если (Ar.IsLoading())
372   Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); LODIndex++)
374     Записывает в LODData[ LODIndex ].OwningComponent значение this
378 Ветка препроцессора — #if WITH_EDITORONLY_DATA
379   Если (Ar.UEVer() < VER_UE4_COMBINED_LIGHTMAP_TEXTURES)
381     Вызывает check(GetSceneData().AttachmentCounter.GetValue() == 0)
383     Вызывает IrrelevantLights_DEPRECATED.Empty()
386   Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
388     Объявляет — FMeshMapBuildLegacyData LegacyComponentData;
390     Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); LODIndex++)
392       Если (LODData[LODIndex].LegacyMapBuildData)
394         Записывает в LODData[LODIndex].LegacyMapBuildData->IrrelevantLights значение IrrelevantLights_DEPRECATED
395         Вызывает LegacyComponentData.Data.Emplace(LODData[LODIndex].OriginalMapBuildDataId, LODData[LODIndex].LegacyMapBuildData)
396         Записывает в LODData[LODIndex].LegacyMapBuildData значение nullptr
400     Вызывает GComponentsWithLegacyLightmaps.AddAnnotation(this, MoveTemp(LegacyComponentData))
403   Если (Ar.UEVer() < VER_UE4_AUTO_WELDING)
405     Записывает в GetBodyInstance()->bAutoWeld значение false
409 Если (Ar.IsLoading() && bBeforeRemappedEvaluateWorldPositionOffset)
411   Записывает в bEvaluateWorldPositionOffsetInRayTracing значение bEvaluateWorldPositionOffset
412   Записывает в bEvaluateWorldPositionOffset значение true
415 Вызывает NotifyIfStaticMeshChanged()
426 Если (Ar.IsLoading() && IsTemplate() && bUseDefaultCollision)
428   Вызывает UpdateCollisionFromStaticMesh()
429   Вызывает BodyInstance.FixupData(this)
432 Если (Ar.IsLoading())
434   Записывает в bInitialEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
438 Объявляет — const bool bMeshPaintTextureUsesEditorOnly = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::MeshPaintTextureUsesEditorOnly;
439 Если (bMeshPaintTextureUsesEditorOnly)
441   Объявляет — bool bSerializeAsCookedData = Ar.IsCooking();
442   Операция — Ar << bSerializeAsCookedData
444   Если (bSerializeAsCookedData)
447     Если (Ar.IsSaving())
449       Ветка препроцессора — #if WITH_EDITORONLY_DATA
451         Объявляет — const bool bCookMeshPaintTexture = MeshPaintVirtualTexture::IsSupported(Ar.CookingTarget());
452         Объявляет — UObject* SavedMeshPaintTexture = bCookMeshPaintTexture ? MeshPaintTexture.Get() : nullptr;
453         Ветка препроцессора — #else
455           Объявляет — UObject* SavedMeshPaintTexture = MeshPaintTextureCooked;
457       Операция — Ar << SavedMeshPaintTexture
459     Иначе
461       Ветка препроцессора — #if WITH_EDITORONLY_DATA
463         Операция — Ar << MeshPaintTexture
464         Ветка препроцессора — #else
466           Операция — Ar << MeshPaintTextureCooked
470   Иначе
```

<a id="sym-1323339"></a>

## UStaticMeshComponent::PostApplyToComponent

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 478 · function

```
void UStaticMeshComponent::PostApplyToComponent()
```

AST · строки 478–483

```
480 Вызывает NotifyIfStaticMeshChanged()
482 Вызывает Super::PostApplyToComponent()
```

<a id="sym-1323340"></a>

## UStaticMeshComponent::PostReinitProperties

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 485 · function

```
void UStaticMeshComponent::PostReinitProperties()
```

AST · строки 485–492

```
487 Вызывает NotifyIfStaticMeshChanged()
489 Вызывает Super::PostReinitProperties()
491 Записывает в bInitialEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
```

<a id="sym-1323341"></a>

## UStaticMeshComponent::PostInitProperties

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 494 · function

```
void UStaticMeshComponent::PostInitProperties()
```

AST · строки 494–506

```
496 Вызывает NotifyIfStaticMeshChanged()
498 Вызывает Super::PostInitProperties()
500 Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); LODIndex++)
502   Записывает в LODData[LODIndex].OwningComponent значение this
505 Записывает в bInitialEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
```

<a id="sym-1323342"></a>

## UStaticMeshComponent::AreNativePropertiesIdenticalTo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 508 · function

```
bool UStaticMeshComponent::AreNativePropertiesIdenticalTo(UObject * Other) const
```

AST · строки 508–523

```
510 Объявляет — bool bNativePropertiesAreIdentical = Super::AreNativePropertiesIdenticalTo( Other );
511 Объявляет — UStaticMeshComponent* OtherSMC = CastChecked<UStaticMeshComponent>(Other);
513 Если ( bNativePropertiesAreIdentical )
516   Если ( LODData.Num() || OtherSMC->LODData.Num() )
518     Записывает в bNativePropertiesAreIdentical значение false
522 Возвращает bNativePropertiesAreIdentical
```

<a id="sym-1323343"></a>

## UStaticMeshComponent::PreSave

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 526 · function

```
void UStaticMeshComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 526–547

```
528 Вызывает Super::PreSave(ObjectSaveContext)
530 Вызывает CachePaintedDataIfNecessary()
536 Если (!ObjectSaveContext.IsCooking() && !IsTemplate())
538   Вызывает UpdateStaticLightingData()
540   Объявляет — int32 LODIndex = 0;
541   Перебор — for (FStaticMeshComponentLODInfo& LODInfo : LODData)
543     Вызывает LODInfo.CreateMapBuildDataId(LODIndex)
544     Операция — LODIndex++
```

<a id="sym-1323344"></a>

## UStaticMeshComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 551 · function

```
void UStaticMeshComponent::CheckForErrors()
```

AST · строки 551–659

```
553 Вызывает Super::CheckForErrors()
554 Объявляет — AActor* Owner = GetOwner();
556 Если (GetStaticMesh() != nullptr && GetStaticMesh()->IsNaniteEnabled() != 0)
558   Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shadow.Virtual.Enable"));
559   Если (CVar->GetInt() == 0)
561     Объявляет — FFormatNamedArguments Arguments;
562     Вызывает Arguments.Add(TEXT("MeshName"), FText::FromString(GetStaticMesh()->GetName()))
563     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_NaniteNoVSM", "Static mesh '{MeshName}' uses Nanite but Virtual Shadow Maps are not enabled in the project settings. Nanite geometry does not support stationary light shadows, and may yield poor visual quality and reduced performance. Nanite geometry works best with virtual shadow maps enabled. See release notes."), Arguments)))
570 Если ( GetStaticMesh() != NULL && GetStaticMesh()->GetRenderData())
572   Объявляет — int32 ZeroTriangleElements = 0;
575   Цикл — for (int32 LODIndex = 0; LODIndex < GetStaticMesh()->GetRenderData()->LODResources.Num(); ++LODIndex)
577     Объявляет — FStaticMeshLODResources& MeshLODData = GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
578     Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshLODData.Sections.Num(); SectionIndex++)
580       Объявляет — FStaticMeshSection& Element = MeshLODData.Sections[SectionIndex];
581       Если (Element.NumTriangles == 0 && !GetStaticMesh()->IsNaniteEnabled())
583         Операция — ZeroTriangleElements++
588   Если (OverrideMaterials.Num() > GetStaticMesh()->GetStaticMaterials().Num())
590     Объявляет — FFormatNamedArguments Arguments;
591     Вызывает Arguments.Add(TEXT("OverridenCount"), OverrideMaterials.Num())
592     Вызывает Arguments.Add(TEXT("ReferencedCount"), GetStaticMesh()->GetStaticMaterials().Num())
593     Вызывает Arguments.Add(TEXT("MeshName"), FText::FromString(GetStaticMesh()->GetName()))
594     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_MoreMaterialsThanReferenced", "More overridden materials ({OverridenCount}) on static mesh component than are referenced ({ReferencedCount}) in source mesh '{MeshName}'" ), Arguments ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::MoreMaterialsThanReferenced))
600   Если (ZeroTriangleElements > 0)
602     Объявляет — FFormatNamedArguments Arguments;
603     Вызывает Arguments.Add(TEXT("ElementCount"), ZeroTriangleElements)
604     Вызывает Arguments.Add(TEXT("MeshName"), FText::FromString(GetStaticMesh()->GetName()))
605     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_ElementsWithZeroTriangles", "{ElementCount} element(s) with zero triangles in static mesh '{MeshName}'" ), Arguments ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::ElementsWithZeroTriangles))
612 Если (!GetStaticMesh() && (!Owner || !Owner->IsA(AWorldSettings::StaticClass())))
614   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_StaticMeshNull", "Static mesh actor has NULL StaticMesh property"))) ->AddToken(FMapErrorToken::Create(FMapErrors::StaticMeshNull))
620 Если ( BodyInstance.bSimulatePhysics && GetStaticMesh() != NULL && GetStaticMesh()->GetBodySetup() != NULL && GetStaticMesh()->GetBodySetup()->AggGeom.GetElementCount() == 0)
622   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT( "MapCheck_Message_SimulatePhyNoSimpleCollision", "{0} : Using bSimulatePhysics but StaticMesh has not simple collision."), FText::FromString(GetName()) ) ))
628 Если (GetStaticMesh() != NULL && GetCollisionEnabled() != ECollisionEnabled::NoCollision)
630   Объявляет — int32 NumSectionsWithCollision = GetStaticMesh()->GetNumSectionsWithCollision();
631   Объявляет — int32 NumCollisionPrims = (GetStaticMesh()->GetBodySetup() != nullptr) ? GetStaticMesh()->GetBodySetup()->AggGeom.GetElementCount() : 0;
633   Если (NumSectionsWithCollision == 0 && NumCollisionPrims == 0)
635     Объявляет — FFormatNamedArguments Arguments;
636     Вызывает Arguments.Add(TEXT("ActorName"), FText::FromString(GetName()))
637     Вызывает Arguments.Add(TEXT("StaticMeshName"), FText::FromString(GetStaticMesh()->GetName()))
639     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_CollisionEnabledNoCollisionGeom", "Collision enabled but StaticMesh ({StaticMeshName}) has no simple or complex collision."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::CollisionEnabledNoCollisionGeom))
646 Если ( Mobility == EComponentMobility::Movable && CastShadow && bCastDynamicShadow && IsRegistered() && Bounds.SphereRadius > 2000.0f && IsStaticLightingAllowed())
654   Вызывает FMessageLog("MapCheck").PerformanceWarning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_ActorLargeShadowCaster", "Large actor receives a pre-shadow and will cause an extreme performance hit unless bCastDynamicShadow is set to false.") )) ->AddToken(FMapErrorToken::Create(FMapErrors::ActorLargeShadowCaster))
```

<a id="sym-1323345"></a>

## UStaticMeshComponent::CalcBounds

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 662 · function

```
FBoxSphereBounds UStaticMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 662–677

```
664 Если (GetStaticMesh())
667   Объявляет — FBoxSphereBounds NewBounds = GetStaticMesh()->GetBounds().TransformBy(LocalToWorld);
668   Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
669   Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
671   Возвращает NewBounds
673 Иначе
675   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-1323346"></a>

## UStaticMeshComponent::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 679 · function

```
void UStaticMeshComponent::PropagateLightingScenarioChange()
```

AST · строки 679–682

```
681 Объявляет — FComponentRecreateRenderStateContext Context(this);
```

<a id="sym-1323347"></a>

## UStaticMeshComponent::GetMeshMapBuildData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 684 · function

```
const FMeshMapBuildData * UStaticMeshComponent::GetMeshMapBuildData(const FStaticMeshComponentLODInfo & LODInfo,bool bCheckForResourceCluster) const
```

AST · строки 684–713

```
686 Если (!GetStaticMesh() || !GetStaticMesh()->GetRenderData())
688   Возвращает NULL
690 Иначе
693   Объявляет — int32 NumLODs = GetStaticMesh()->GetRenderData()->LODResources.Num();
694   Объявляет — bool bLODsShareStaticLighting = GetStaticMesh()->GetRenderData()->bLODsShareStaticLighting;
696   Если (!bLODsShareStaticLighting && NumLODs != LODData.Num())
698     Возвращает NULL
702 Если (LODInfo.OverrideMapBuildData)
704   Возвращает LODInfo.OverrideMapBuildData.Get()
707 Если (UMapBuildDataRegistry* MapBuildData = UMapBuildDataRegistry::Get(this))
709   Возвращает bCheckForResourceCluster ? MapBuildData->GetMeshBuildData(LODInfo.MapBuildDataId) : MapBuildData->GetMeshBuildDataDuringBuild(LODInfo.MapBuildDataId)
712 Возвращает NULL
```

<a id="sym-1323348"></a>

## UStaticMeshComponent::NotifyIfStaticMeshChanged

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 715 · function

```
void UStaticMeshComponent::NotifyIfStaticMeshChanged()
```

AST · строки 715–738

```
717 Ветка препроцессора — #if WITH_EDITOR
718   Если (KnownStaticMesh != StaticMesh)
721     Если (KnownStaticMesh)
723       Если (bMipLevelCallbackRegistered)
725         Вызывает KnownStaticMesh->RemoveMipLevelChangeCallback(this)
726         Записывает в bMipLevelCallbackRegistered значение false
730     Записывает в KnownStaticMesh значение StaticMesh
732     Вызывает FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(GetStaticMeshComponentInterface())
735     Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
```

<a id="sym-1323349"></a>

## UStaticMeshComponent::OutdatedKnownStaticMeshDetected

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 742 · function

```
void UStaticMeshComponent::OutdatedKnownStaticMeshDetected() const
```

AST · строки 742–756

```
744 Вызывает ensureMsgf( KnownStaticMesh == StaticMesh, TEXT("StaticMesh property overwritten for component %s without a call to NotifyIfStaticMeshChanged(). KnownStaticMesh (%p) != StaticMesh (%p - %s)"), *GetFullName(), KnownStaticMesh, StaticMesh.Get(), StaticMesh ? *StaticMesh->GetFullName() : TEXT("nullptr") )
754 Объявляет — UStaticMeshComponent* MutableThis = const_cast<UStaticMeshComponent*>(this);
755 Вызывает MutableThis->NotifyIfStaticMeshChanged()
```

<a id="sym-1323350"></a>

## UStaticMeshComponent::InitializeComponent

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 758 · function

```
void UStaticMeshComponent::InitializeComponent()
```

AST · строки 758–763

```
760 Вызывает NotifyIfStaticMeshChanged()
762 Вызывает Super::InitializeComponent()
```

<a id="sym-1323351"></a>

## RecreateMeshPaintTexture

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 766 · function

```
UTexture * RecreateMeshPaintTexture(UTexture * InTexture,UPrimitiveComponent * InComponent)
```

AST · строки 766–785

```
768 Если (InTexture == nullptr || InComponent == nullptr)
770   Возвращает nullptr
773 Объявляет — UMeshPaintVirtualTexture* NewTexture = nullptr;
775 Объявляет — FImage Image;
776 Если (InTexture->Source.GetMipImage(Image, 0))
778   Записывает в NewTexture значение NewObject<UMeshPaintVirtualTexture>(InComponent)
779   Вызывает NewTexture->Source.Init(Image)
780   Записывает в NewTexture->OwningComponent значение MakeWeakObjectPtr(InComponent)
781   Вызывает NewTexture->UpdateResource()
784 Возвращает NewTexture
```

<a id="sym-1323352"></a>

## UStaticMeshComponent::PostDuplicate

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 787 · function

```
void UStaticMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 787–797

```
789 Если (!bDuplicateForPIE && MeshPaintTexture != nullptr)
791   Записывает в MeshPaintTexture значение RecreateMeshPaintTexture(MeshPaintTexture, this)
794 Вызывает NotifyIfStaticMeshChanged()
796 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-1323353"></a>

## UStaticMeshComponent::PostEditImport

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 799 · function

```
void UStaticMeshComponent::PostEditImport()
```

AST · строки 799–809

```
801 Если (MeshPaintTexture != nullptr)
803   Записывает в MeshPaintTexture значение RecreateMeshPaintTexture(MeshPaintTexture, this)
806 Вызывает NotifyIfStaticMeshChanged()
808 Вызывает Super::PostEditImport()
```

<a id="sym-1323354"></a>

## UStaticMeshComponent::OnRegister

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 813 · function

```
void UStaticMeshComponent::OnRegister()
```

AST с фрагментами · строки 813–887

```
815 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UStaticMeshComponent::OnRegister)
817 Ветка препроцессора — #if WITH_EDITORONLY_DATA
818   Вызывает FGuardValue_Bitfield(bRegistering, true)
821 Вызывает NotifyIfStaticMeshChanged()
824 Если (!IsPreRegistered())
826   Вызывает UpdateCollisionFromStaticMesh()
829 Ветка препроцессора — #if WITH_EDITORONLY_DATA
833   Если (GetStaticMesh() && StaticMeshImportVersion != GetStaticMesh()->GetImportVersion())
835     Если (OverrideMaterials.Num())
837       Объявляет — uint32 MaterialMapKey = ( (uint32)((StaticMeshImportVersion & 0xffff) << 16) | (uint32)(GetStaticMesh()->GetImportVersion() & 0xffff));
838       Перебор — for (const FMaterialRemapIndex &MaterialRemapIndex : GetStaticMesh()->GetMaterialRemapIndexPerImportVersion())
840         Если (MaterialRemapIndex.ImportVersionKey == MaterialMapKey)
842           Объявляет — const TArray<int32> &RemapMaterials = MaterialRemapIndex.MaterialRemap;
843           Объявляет — TArray<UMaterialInterface*> OldOverrideMaterials = OverrideMaterials;
844           Вызывает OverrideMaterials.Empty()
845           Цикл — for (int32 MaterialIndex = 0; MaterialIndex < OldOverrideMaterials.Num(); ++MaterialIndex)
847             Если (!RemapMaterials.IsValidIndex(MaterialIndex))
849               Переходит к следующей итерации — continue;
851             Объявляет — int32 RemapIndex = RemapMaterials[MaterialIndex];
852             Если (RemapIndex >= OverrideMaterials.Num())
855               Вызывает OverrideMaterials.AddZeroed((RemapIndex - OverrideMaterials.Num()) + 1)
857             Записывает в OverrideMaterials[RemapIndex] значение OldOverrideMaterials[MaterialIndex]
859           Выходит из ближайшего цикла или switch — break;
863     Записывает в StaticMeshImportVersion значение GetStaticMesh()->GetImportVersion()
867 Вызывает UpdateMapBuildDataId()
869 Вызывает Super::OnRegister()
871 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
872   Если (FApp::CanEverRender() && IsComponentPSOPrecachingEnabled())
874     Объявляет — bool bCanSkipPrecachePSOs = false;
875     Если (PSOPrecacheComponentData.IsPSOPrecacheCalled() && GetWorld() && GetWorld()->IsGameWorld())
878       Объявляет — const bool bIsLocalToWorldDeterminantNegative = GetRenderMatrix().Determinant() < 0;
879       Записывает в bCanSkipPrecachePSOs значение !bIsLocalToWorldDeterminantNegative
881     Если (!bCanSkipPrecachePSOs)
883       Вызывает PrecachePSOs()
```

<a id="sym-1323355"></a>

## UStaticMeshComponent::OnUnregister

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 889 · function

```
void UStaticMeshComponent::OnUnregister()
```

AST · строки 889–897

```
891 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
892   Записывает в MeshHandle значение {}
895 Вызывает Super::OnUnregister()
896 Вызывает ReleaseMaterialCacheTextures()
```

<a id="sym-1323356"></a>

## UStaticMeshComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 899 · function

```
void UStaticMeshComponent::PrecachePSOs()
```

Передаёт управление Super::PrecachePSOs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 899–902

```
901 Вызывает Super::PrecachePSOs()
```

<a id="sym-1323357"></a>

## UStaticMeshComponent::BeginPlay

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 904 · function

```
void UStaticMeshComponent::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 904–907

```
906 Вызывает Super::BeginPlay()
```

<a id="sym-1323358"></a>

## UStaticMeshComponent::RequiresGameThreadEndOfFrameRecreate

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 909 · function

```
bool UStaticMeshComponent::RequiresGameThreadEndOfFrameRecreate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 909–912

```
911 Возвращает false
```

<a id="sym-1323359"></a>

## UStaticMeshComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 914 · function

```
void UStaticMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 914–950

```
916 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
918 Если (bWritesToMaterialCache)
920   Вызывает UpdateMaterialCacheTextures()
923 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
924   Если (UseStaticMeshStateStream)
926     Объявляет — FStaticMeshStaticState Ss;
927     Объявляет — FStaticMeshDynamicState Ds;
928     Вызывает Ds.SetTransform(GetOrCreateTransformHandle())
929     Вызывает Ds.SetMesh(StaticMesh)
930     Вызывает Ds.SetOverrideMaterials(OverrideMaterials)
931     Вызывает Ds.SetOnlyOwnerSee(bOnlyOwnerSee)
932     Вызывает Ds.SetOwnerNoSee(bOwnerNoSee)
933     Если (bOnlyOwnerSee || bOwnerNoSee || bUseViewOwnerDepthPriorityGroup)
935       Объявляет — TArray<uint32> Owners;
937       Цикл — for(const AActor* CurrentOwner = GetOwner();CurrentOwner;CurrentOwner = CurrentOwner->GetOwner())
939         Вызывает Owners.Add(CurrentOwner->GetUniqueID())
941       Вызывает Ds.SetOwners(Owners)
943     Записывает в MeshHandle значение GetWorld()->GetStateStream<IStaticMeshStateStream>().Game_CreateInstance(Ss, Ds)
944     Записывает в bRenderStateCreated значение true
945     Завершает вызов без значения
947   Ветка препроцессора — #else
948     Вызывает Super::CreateRenderState_Concurrent(Context)
```

<a id="sym-1323360"></a>

## UStaticMeshComponent::OnCreatePhysicsState

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 952 · function

```
void UStaticMeshComponent::OnCreatePhysicsState()
```

AST · строки 952–966

```
954 Вызывает Super::OnCreatePhysicsState()
956 Записывает в bNavigationRelevant значение IsNavigationRelevant()
961 Если (!IsAsyncCreatePhysicsStateRunning())
963   Вызывает check(!IsPreRegistering())
964   Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1323361"></a>

## UStaticMeshComponent::OnDestroyPhysicsState

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 968 · function

```
void UStaticMeshComponent::OnDestroyPhysicsState()
```

AST · строки 968–974

```
970 Вызывает Super::OnDestroyPhysicsState()
972 Записывает в bNavigationRelevant значение IsNavigationRelevant()
973 Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1323362"></a>

## UStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 976 · function

```
void UStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 976–982

```
978 Вызывает Super::OnAsyncDestroyPhysicsStateEnd_GameThread()
980 Записывает в bNavigationRelevant значение IsNavigationRelevant()
981 Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-1323363"></a>

## PackStreamingTextureData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 994 · function

```
void PackStreamingTextureData(ITextureStreamingContainer * TextureStreamingContainer,TArray<FStreamingRenderAssetPrimitiveInfo> & UnpackedData,TArray<FStreamingTextureBuildInfo> & StreamingTextureData,const FBoxSphereBounds & RefBounds)
```

AST · строки 994–1023

```
996 Вызывает StreamingTextureData.Empty()
998 Цикл с условием — while (UnpackedData.Num())
1000   Объявляет — FStreamingRenderAssetPrimitiveInfo Info = UnpackedData[0];
1001   Вызывает UnpackedData.RemoveAtSwap(0)
1004   Цикл — for (int32 Index = 0; Index < UnpackedData.Num(); ++Index)
1006     Объявляет — const FStreamingRenderAssetPrimitiveInfo& CurrInfo = UnpackedData[Index];
1008     Если (CurrInfo.RenderAsset == Info.RenderAsset)
1010       Записывает в Info.Bounds значение Union(Info.Bounds, CurrInfo.Bounds)
1012       Записывает в Info.TexelFactor значение FMath::Max<float>(Info.TexelFactor, CurrInfo.TexelFactor)
1014       Вызывает UnpackedData.RemoveAtSwap(Index)
1015       Операция — --Index
1019   Объявляет — FStreamingTextureBuildInfo PackedInfo;
1020   Вызывает PackedInfo.PackFrom(TextureStreamingContainer, RefBounds, Info)
1021   Вызывает StreamingTextureData.Push(PackedInfo)
```

<a id="sym-1323364"></a>

## UStaticMeshComponent::GetMaterialStreamingData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1027 · function

```
bool UStaticMeshComponent::GetMaterialStreamingData(int32 MaterialIndex,FPrimitiveMaterialInfo & MaterialData) const
```

AST · строки 1027–1040

```
1029 Если (GetStaticMesh())
1031   Записывает в MaterialData.Material значение GetMaterial(MaterialIndex)
1032   Записывает в MaterialData.UVChannelData значение GetStaticMesh()->GetUVChannelData(MaterialIndex)
1033   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1034     Записывает в MaterialData.PackedRelativeBox значение MaterialStreamingRelativeBoxes.IsValidIndex(MaterialIndex) ? MaterialStreamingRelativeBoxes[MaterialIndex] : PackedRelativeBox_Identity
1035     Ветка препроцессора — #else
1036       Записывает в MaterialData.PackedRelativeBox значение PackedRelativeBox_Identity
1039 Возвращает MaterialData.IsValid()
```

<a id="sym-1323365"></a>

## UStaticMeshComponent::RemapActorTextureStreamingBuiltDataToLevel

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1043 · function

```
bool UStaticMeshComponent::RemapActorTextureStreamingBuiltDataToLevel(const UActorTextureStreamingBuildDataComponent * InActorTextureBuildData)
```

AST · строки 1043–1074

```
1045 Вызывает check(InActorTextureBuildData)
1046 Вызывает check(InActorTextureBuildData->GetOwner() == GetOwner())
1048 Объявляет — ULevel* Level = GetOwner()->GetLevel();
1049 Если (!Level || !bIsActorTextureStreamingBuiltData)
1051   Возвращает false
1054 Объявляет — FString TextureName;
1055 Объявляет — FGuid TextureGuid;
1056 Перебор — for (FStreamingTextureBuildInfo& BuildInfo : StreamingTextureData)
1058   Объявляет — uint16 TextureLevelIndex = InvalidRegisteredStreamableTexture;
1059   Если (InActorTextureBuildData->GetStreamableTexture(BuildInfo.TextureLevelIndex, TextureName, TextureGuid))
1061     Записывает в TextureLevelIndex значение Level->RegisterStreamableTexture(TextureName, TextureGuid)
1063   Если (TextureLevelIndex == InvalidRegisteredStreamableTexture)
1066     Вызывает UE_LOGF(LogStaticMesh, Warning, "Clearing invalid texture streaming built data for %ls", *GetFullName())
1067     Вызывает ClearStreamingTextureData()
1068     Возвращает false
1071   Записывает в BuildInfo.TextureLevelIndex значение TextureLevelIndex
1073 Возвращает true
```

<a id="sym-1323366"></a>

## UStaticMeshComponent::ComputeHashTextureStreamingBuiltData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1076 · function

```
uint32 UStaticMeshComponent::ComputeHashTextureStreamingBuiltData() const
```

AST · строки 1076–1084

```
1078 Объявляет — uint32 Hash = 0;
1079 Перебор — for (const FStreamingTextureBuildInfo& Data : StreamingTextureData)
1081   Записывает в Hash значение FCrc::TypeCrc32(Data.ComputeHash(), Hash)
1083 Возвращает Hash
```

<a id="sym-1323367"></a>

## UStaticMeshComponent::BuildTextureStreamingDataImpl

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1087 · function

```
bool UStaticMeshComponent::BuildTextureStreamingDataImpl(ETextureStreamingBuildType BuildType,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<FGuid> & DependentResources,bool & bOutSupportsBuildTextureStreamingData)
```

AST · строки 1087–1219

```
1089 Записывает в bOutSupportsBuildTextureStreamingData значение false
1091 Объявляет — bool bBuildDataValid = true;
1093 Ветка препроцессора — #if WITH_EDITORONLY_DATA // Only rebuild the data in editor
1094   Если (FPlatformProperties::HasEditorOnlyData())
1096     Объявляет — AActor* ComponentActor = GetOwner();
1098     Объявляет — const bool bCanBuildTextureStreamingData = FApp::CanEverRender();
1099     Если (!bCanBuildTextureStreamingData)
1101       Записывает в bBuildDataValid значение false
1103     Если (!bIgnoreInstanceForTextureStreaming && Mobility == EComponentMobility::Static && GetStaticMesh() && GetStaticMesh()->GetRenderData() && !bHiddenInGame && bCanBuildTextureStreamingData)
1106       Объявляет — const int32 NumMaterials = GetNumMaterials();
1109       Если ((BuildType == TSB_MapBuild) || (BuildType == TSB_ActorBuild) || (BuildType == TSB_ViewMode && MaterialStreamingRelativeBoxes.Num() != NumMaterials))
1112         Вызывает MaterialStreamingRelativeBoxes.Empty(NumMaterials)
1113         Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
1115           Вызывает MaterialStreamingRelativeBoxes.Add(PackRelativeBox(Bounds.GetBox(), GetStaticMesh()->GetMaterialBox(MaterialIndex, GetComponentTransform())))
1119         Вызывает MarkRenderStateDirty()
1121       Иначе
1121         Если (MaterialStreamingRelativeBoxes.Num() != NumMaterials)
1123           Записывает в bBuildDataValid значение false
1127       Если ((BuildType == TSB_MapBuild) || (BuildType == TSB_ActorBuild))
1129         Объявляет — ITextureStreamingContainer* TextureStreamingContainer = nullptr;
1130         Если (ComponentActor)
1132           Если (BuildType == TSB_ActorBuild)
1134             Записывает в TextureStreamingContainer значение ComponentActor->FindComponentByClass<UActorTextureStreamingBuildDataComponent>()
1136           Иначе
1138             Записывает в TextureStreamingContainer значение ComponentActor->GetLevel()
1141         Если (TextureStreamingContainer)
1144           Объявляет — FStreamingTextureLevelContext LevelContext(QualityLevel, FeatureLevel, true);
1145           Объявляет — TArray<FStreamingRenderAssetPrimitiveInfo> UnpackedData;
1146           Вызывает GetStreamingTextureInfoInner(LevelContext, nullptr, 1.f, UnpackedData)
1147           Вызывает PackStreamingTextureData(TextureStreamingContainer, UnpackedData, StreamingTextureData, Bounds)
1148           Записывает в bOutSupportsBuildTextureStreamingData значение true
1150         Иначе
1152           Вызывает UE_LOGF(LogStaticMesh, Warning, "No texture streaming container found : Can't build texture streaming data for %ls", *GetFullName())
1153           Записывает в bBuildDataValid значение false
1156       Иначе
1156         Если (StreamingTextureData.Num() == 0)
1160           Записывает в bBuildDataValid значение true
1163           Объявляет — TArray<UMaterialInterface*> UsedMaterials;
1164           Вызывает GetUsedMaterials(UsedMaterials)
1168           Записывает в bBuildDataValid значение true
1170           Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
1172             Объявляет — FPrimitiveMaterialInfo MaterialData;
1173             Если (GetMaterialStreamingData(MaterialIndex, MaterialData) && UsedMaterials.Contains(MaterialData.Material))
1175               Вызывает check(MaterialData.Material)
1178               Если (MaterialData.Material->UseAnyStreamingTexture() && MaterialData.UVChannelData->LocalUVDensities[0] > 0)
1180                 Записывает в bBuildDataValid значение false
1181                 Выходит из ближайшего цикла или switch — break;
1188       Если (StreamingTextureData.Num())
1190         Вызывает DependentResources.Add(GetStaticMesh()->GetLightingGuid())
1192         Объявляет — TArray<UMaterialInterface*> UsedMaterials;
1193         Вызывает GetUsedMaterials(UsedMaterials)
1194         Перебор — for (UMaterialInterface* UsedMaterial : UsedMaterials)
1197           Если (UsedMaterial && UsedMaterial->UseAnyStreamingTexture() && UsedMaterial->GetOutermost() != GetTransientPackage() && UsedMaterial->HasAnyFlags(RF_Public))
1199             Объявляет — TArray<FGuid> MaterialGuids;
1200             Вызывает UsedMaterial->GetLightingGuidChain(false, MaterialGuids)
1201             Вызывает DependentResources.Append(MaterialGuids)
1206     Иначе
1208       Вызывает ClearStreamingTextureData()
1213   Если ((BuildType == TSB_MapBuild || BuildType == TSB_ActorBuild) && !bOutSupportsBuildTextureStreamingData)
1215     Вызывает ClearStreamingTextureData()
1218 Возвращает bBuildDataValid
```

<a id="sym-1323368"></a>

## UStaticMeshComponent::ClearStreamingTextureData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1222 · function

```
void UStaticMeshComponent::ClearStreamingTextureData()
```

AST · строки 1222–1231

```
1224 Вызывает StreamingTextureData.Empty()
1226 Если (MaterialStreamingRelativeBoxes.Num())
1228   Вызывает MaterialStreamingRelativeBoxes.Empty()
1229   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323369"></a>

## UStaticMeshComponent::GetTextureStreamingTransformScale

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1234 · function

```
float UStaticMeshComponent::GetTextureStreamingTransformScale() const
```

AST · строки 1234–1237

```
1236 Возвращает GetComponentTransform().GetMaximumAxisScale()
```

<a id="sym-1323370"></a>

## UStaticMeshComponent::GetStreamableNaniteAsset

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1239 · function

```
UStreamableRenderAsset * UStaticMeshComponent::GetStreamableNaniteAsset() const
```

AST · строки 1239–1247

```
1241 Если (StaticMesh == nullptr || !StaticMesh->HasValidNaniteData() || !StaticMesh->GetStreamableResourceState().bSupportsStreaming)
1243   Возвращает nullptr
1246 Возвращает StaticMesh
```

<a id="sym-1323371"></a>

## UStaticMeshComponent::GetStreamingRenderAssetInfo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1249 · function

```
void UStaticMeshComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 1249–1302

```
1251 Если (bIgnoreInstanceForTextureStreaming || !GetStaticMesh() || GetStaticMesh()->IsCompiling() || !(GetStaticMesh()->HasValidRenderData() || GetStaticMesh()->HasValidNaniteData()))
1253   Завершает вызов без значения
1257 Объявляет — TOptional<float> LazyTransformScale;
1259 Если (!CanSkipGetTextureStreamingRenderAssetInfo())
1261   Вызывает GetStreamingTextureInfoInner(LevelContext, Mobility == EComponentMobility::Static ? &StreamingTextureData : nullptr, StreamingDistanceMultiplier, OutStreamingRenderAssets)
1265 Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); ++LODIndex)
1267   Объявляет — const FStaticMeshComponentLODInfo& LODInfo = LODData[LODIndex];
1268   Объявляет — const FMeshMapBuildData* MeshMapBuildData = GetMeshMapBuildData(LODInfo);
1269   Объявляет — FLightMap2D* Lightmap = MeshMapBuildData && MeshMapBuildData->LightMap ? MeshMapBuildData->LightMap->GetLightMap2D() : NULL;
1270   Объявляет — uint32 LightmapIndex = AllowHighQualityLightmaps(LevelContext.GetFeatureLevel()) ? 0 : 1;
1271   Если (Lightmap && Lightmap->IsValid(LightmapIndex))
1273     Объявляет — const FVector2D& Scale = Lightmap->GetCoordinateScale();
1274     Если (Scale.X > UE_SMALL_NUMBER && Scale.Y > UE_SMALL_NUMBER)
1276       Объявляет — const float TexelFactor = GetStaticMesh()->GetLightmapUVDensity() / FMath::Min(Scale.X, Scale.Y);
1277       Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(Lightmap->GetTexture(LightmapIndex), Bounds, TexelFactor, PackedRelativeBox_Identity)
1278       Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(Lightmap->GetAOMaterialMaskTexture(), Bounds, TexelFactor, PackedRelativeBox_Identity)
1279       Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(Lightmap->GetSkyOcclusionTexture(), Bounds, TexelFactor, PackedRelativeBox_Identity)
1283   Объявляет — FShadowMap2D* Shadowmap = MeshMapBuildData && MeshMapBuildData->ShadowMap ? MeshMapBuildData->ShadowMap->GetShadowMap2D() : NULL;
1284   Если (Shadowmap && Shadowmap->IsValid())
1286     Объявляет — const FVector2D& Scale = Shadowmap->GetCoordinateScale();
1287     Если (Scale.X > UE_SMALL_NUMBER && Scale.Y > UE_SMALL_NUMBER)
1289       Объявляет — const float TexelFactor = GetStaticMesh()->GetLightmapUVDensity() / FMath::Min(Scale.X, Scale.Y);
1290       Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(Shadowmap->GetTexture(), Bounds, TexelFactor, PackedRelativeBox_Identity)
1295 Если (GetStaticMesh()->RenderResourceSupportsStreaming() && (GetStaticMesh()->GetRenderAssetType() == EStreamableRenderAssetType::StaticMesh))
1297   Объявляет — const float TexelFactor = ForcedLodModel > 0 ? -(GetStaticMesh()->GetRenderData()->LODResources.Num() - ForcedLodModel + 1) : (IsRegistered() ? Bounds.SphereRadius * 2.f : 0.f);
1300   Операция — new (OutStreamingRenderAssets) FStreamingRenderAssetPrimitiveInfo(GetStaticMesh(), Bounds, TexelFactor, PackedRelativeBox_Identity, true, false)
```

<a id="sym-1323372"></a>

## UStaticMeshComponent::GetUsedTextures

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1304 · function

```
void UStaticMeshComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 1304–1312

```
1306 Если (UTexture* Texture = GetMeshPaintTexture())
1308   Вызывает OutTextures.AddUnique(Texture)
1311 Вызывает Super::GetUsedTextures(OutTextures, QualityLevel)
```

<a id="sym-1323373"></a>

## UStaticMeshComponent::GetBodySetup

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1314 · function

```
UBodySetup * UStaticMeshComponent::GetBodySetup()
```

AST · строки 1314–1331

```
1316 Если (!IsInGameThread() && !IsInParallelGameThread() && IsAsyncCreatePhysicsStateRunning())
1318   Объявляет — const FBodyInstancePhysicsCreationInputs* Cached = BodyInstance.GetAsyncPhysicsCreationInputs();
1319   Если (ensureAlwaysMsgf(Cached, TEXT("UStaticMeshComponent::GetBodySetup called outside of game thread, expected a valid cache for %s"), *GetFullName()))
1321     Возвращает Cached->ResolvedBodySetup
1325 Если (GetStaticMesh())
1327   Возвращает GetStaticMesh()->GetBodySetup()
1330 Возвращает nullptr
```

<a id="sym-1323374"></a>

## UStaticMeshComponent::CanEditSimulatePhysics

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1333 · function

```
bool UStaticMeshComponent::CanEditSimulatePhysics()
```

AST · строки 1333–1343

```
1335 Если (UBodySetup* BodySetup = GetBodySetup())
1337   Возвращает (BodySetup->AggGeom.GetElementCount() > 0) || (BodySetup->GetCollisionTraceFlag() == CTF_UseComplexAsSimple)
1339 Иначе
1341   Возвращает false
```

<a id="sym-1323375"></a>

## UStaticMeshComponent::GetWireframeColor

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1345 · function

```
FColor UStaticMeshComponent::GetWireframeColor() const
```

AST · строки 1345–1352

```
1347 Если (bOverrideWireframeColor)
1349   Возвращает WireframeColorOverride
1351 Возвращает Super::GetWireframeColorForSceneProxy()
```

<a id="sym-1323376"></a>

## UStaticMeshComponent::DoesSocketExist

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1355 · function

```
bool UStaticMeshComponent::DoesSocketExist(FName InSocketName) const
```

AST · строки 1355–1358

```
1357 Возвращает (GetSocketByName(InSocketName) != NULL)
```

<a id="sym-1323377"></a>

## UStaticMeshComponent::IsCompiling

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1362 · function

```
bool UStaticMeshComponent::IsCompiling() const
```

AST · строки 1362–1365

```
1364 Возвращает GetStaticMesh() && GetStaticMesh()->IsCompiling()
```

<a id="sym-1323378"></a>

## UStaticMeshComponent::ShouldRenderSelected

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1367 · function

```
bool UStaticMeshComponent::ShouldRenderSelected() const
```

AST · строки 1367–1371

```
1369 Объявляет — const bool bShouldRenderSelected = UMeshComponent::ShouldRenderSelected();
1370 Возвращает bShouldRenderSelected || bDisplayVertexColors || bDisplayPhysicalMaterialMasks
```

<a id="sym-1323379"></a>

## UStaticMeshComponent::GetSocketByName

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1374 · function

```
class:UStaticMeshSocket const * UStaticMeshComponent::GetSocketByName(FName InSocketName) const
```

AST · строки 1374–1384

```
1376 Объявляет — UStaticMeshSocket const* Socket = NULL;
1378 Если ( GetStaticMesh() )
1380   Записывает в Socket значение GetStaticMesh()->FindSocket( InSocketName )
1383 Возвращает Socket
```

<a id="sym-1323380"></a>

## UStaticMeshComponent::GetSocketTransform

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1386 · function

```
FTransform UStaticMeshComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 1386–1420

```
1388 Если (InSocketName != NAME_None)
1390   Объявляет — UStaticMeshSocket const* const Socket = GetSocketByName(InSocketName);
1391   Если (Socket)
1393     Объявляет — FTransform SocketWorldTransform;
1394     Если ( Socket->GetSocketTransform(SocketWorldTransform, this) )
1396       Выбор ветви — switch(TransformSpace)
1398         Ветка RTS_World
1400           Возвращает SocketWorldTransform
1402         Ветка RTS_Actor
1404           Если ( const AActor* Actor = GetOwner() )
1406             Возвращает SocketWorldTransform.GetRelativeTransform( Actor->GetTransform() )
1408           Выходит из ближайшего цикла или switch — break;
1410         Ветка RTS_Component
1412           Возвращает SocketWorldTransform.GetRelativeTransform(GetComponentTransform())
1419 Возвращает Super::GetSocketTransform(InSocketName, TransformSpace)
```

<a id="sym-1323381"></a>

## UStaticMeshComponent::RequiresOverrideVertexColorsFixup

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1423 · function

```
bool UStaticMeshComponent::RequiresOverrideVertexColorsFixup()
```

AST · строки 1423–1474

```
1425 Объявляет — UStaticMesh* Mesh = GetStaticMesh();
1426 Если (!Mesh)
1428   Возвращает false
1435 Если (Mesh->GetPackage() && Mesh->GetPackage()->HasAllPackagesFlags(PKG_Cooked))
1437   Возвращает false
1440 Если ( !Mesh->GetRenderData())
1442   Возвращает false
1445 Если (Mesh->GetRenderData()->DerivedDataKey == StaticMeshDerivedDataKey)
1447   Возвращает false
1450 Если (LODData.Num() == 0)
1452   Возвращает false
1455 Объявляет — FStaticMeshComponentLODInfo& LOD = LODData[0];
1456 Если (!LOD.OverrideVertexColors)
1458   Возвращает false
1461 Объявляет — int32 NumOverrideVertices = LOD.OverrideVertexColors->GetNumVertices();
1462 Если (NumOverrideVertices == 0)
1464   Возвращает false
1467 Объявляет — int32 NumPaintedVertices = LOD.PaintedVertices.Num();
1468 Если (NumPaintedVertices == 0)
1470   Возвращает false
1473 Возвращает true
```

<a id="sym-1323382"></a>

## UStaticMeshComponent::SetSectionPreview

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1476 · function

```
void UStaticMeshComponent::SetSectionPreview(int32 InSectionIndexPreview)
```

AST · строки 1476–1483

```
1478 Если (SectionIndexPreview != InSectionIndexPreview)
1480   Записывает в SectionIndexPreview значение InSectionIndexPreview
1481   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323383"></a>

## UStaticMeshComponent::SetMaterialPreview

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1485 · function

```
void UStaticMeshComponent::SetMaterialPreview(int32 InMaterialIndexPreview)
```

AST · строки 1485–1492

```
1487 Если (MaterialIndexPreview != InMaterialIndexPreview)
1489   Записывает в MaterialIndexPreview значение InMaterialIndexPreview
1490   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323384"></a>

## UStaticMeshComponent::RemoveInstanceVertexColorsFromLOD

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1495 · function

```
void UStaticMeshComponent::RemoveInstanceVertexColorsFromLOD(int32 LODToRemoveColorsFrom)
```

AST · строки 1495–1508

```
1497 Если (GetStaticMesh() && LODToRemoveColorsFrom < GetStaticMesh()->GetNumLODs() && LODToRemoveColorsFrom < LODData.Num())
1499   Объявляет — FStaticMeshComponentLODInfo& CurrentLODInfo = LODData[LODToRemoveColorsFrom];
1501   Вызывает CurrentLODInfo.ReleaseOverrideVertexColorsAndBlock()
1502   Вызывает CurrentLODInfo.PaintedVertices.Empty()
1504   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1505     Записывает в StaticMeshDerivedDataKey значение GetStaticMesh()->GetRenderData()->DerivedDataKey
```

<a id="sym-1323385"></a>

## UStaticMeshComponent::RemoveInstanceVertexColors

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1511 · function

```
void UStaticMeshComponent::RemoveInstanceVertexColors()
```

AST · строки 1511–1517

```
1513 Цикл — for ( int32 i=0; i < GetStaticMesh()->GetNumLODs(); i++ )
1515   Вызывает RemoveInstanceVertexColorsFromLOD( i )
```

<a id="sym-1323386"></a>

## UStaticMeshComponent::CopyInstanceVertexColorsIfCompatible

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1519 · function

```
void UStaticMeshComponent::CopyInstanceVertexColorsIfCompatible(const UStaticMeshComponent * SourceComponent)
```

AST · строки 1519–1579

```
1522 Если (( GetStaticMesh()->GetPathName() == SourceComponent->GetStaticMesh()->GetPathName() ) && ( SourceComponent->LODData.Num() != 0 ))
1525   Вызывает Modify()
1527   Объявляет — bool bIsRegistered = IsRegistered();
1528   Объявляет — FComponentReregisterContext ReregisterContext(this);
1529   Если (bIsRegistered)
1531     Вызывает FlushRenderingCommands()
1534   Вызывает RemoveInstanceVertexColors()
1536   Объявляет — int32 NumSourceLODs = SourceComponent->GetStaticMesh()->GetNumLODs();
1539   Вызывает SetLODDataCount( NumSourceLODs, NumSourceLODs )
1542   Цикл — for ( int32 CurrentLOD = 0; CurrentLOD != NumSourceLODs; CurrentLOD++ )
1544     Если (SourceComponent->LODData.IsValidIndex(CurrentLOD))
1546       Объявляет — const FStaticMeshComponentLODInfo& SourceLODInfo = SourceComponent->LODData[CurrentLOD];
1548       Объявляет — FStaticMeshComponentLODInfo& TargetLODInfo = LODData[CurrentLOD];
1550       Если ( SourceLODInfo.OverrideVertexColors != nullptr )
1553         Объявляет — const FColorVertexBuffer* SourceColorBuffer = SourceLODInfo.OverrideVertexColors;
1555         Объявляет — TArray< FColor > CopiedColors;
1556         Цикл — for ( uint32 ColorVertexIndex = 0; ColorVertexIndex < SourceColorBuffer->GetNumVertices(); ColorVertexIndex++ )
1558           Вызывает CopiedColors.Add( SourceColorBuffer->VertexColor( ColorVertexIndex ) )
1561         Если (TargetLODInfo.OverrideVertexColors != nullptr || CopiedColors.Num() > 0)
1563           Вызывает TargetLODInfo.CleanUp()
1564           Записывает в TargetLODInfo.OverrideVertexColors значение new FColorVertexBuffer
1565           Вызывает TargetLODInfo.OverrideVertexColors->InitFromColorArray( CopiedColors )
1567           Вызывает check(TargetLODInfo.OverrideVertexColors->GetStride() > 0)
1568           Вызывает BeginInitResource( TargetLODInfo.OverrideVertexColors )
1574   Вызывает CachePaintedDataIfNecessary()
1575   Записывает в StaticMeshDerivedDataKey значение GetStaticMesh()->GetRenderData()->DerivedDataKey
1577   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323387"></a>

## UStaticMeshComponent::CachePaintedDataIfNecessary

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1581 · function

```
void UStaticMeshComponent::CachePaintedDataIfNecessary()
```

AST · строки 1581–1635

```
1584 Если ( GIsEditor && GetStaticMesh() )
1587   Объявляет — int32 NumLODs = GetStaticMesh()->GetNumLODs();
1588   Цикл — for ( TArray<FStaticMeshComponentLODInfo>::TIterator LODIter( LODData ); LODIter; ++LODIter )
1590     Объявляет — FStaticMeshComponentLODInfo& CurCompLODInfo = *LODIter;
1593     Если ( CurCompLODInfo.PaintedVertices.Num() <= 1 )
1595       Вызывает CurCompLODInfo.PaintedVertices.Empty()
1601     Если ( CurCompLODInfo.OverrideVertexColors && CurCompLODInfo.OverrideVertexColors->GetNumVertices() > 0 && CurCompLODInfo.PaintedVertices.Num() == 0 && LODIter.GetIndex() < NumLODs )
1606       Объявляет — FStaticMeshLODResources* CurRenderData = &(GetStaticMesh()->GetRenderData()->LODResources[ LODIter.GetIndex() ]);
1607       Если ( CurRenderData->GetNumVertices() == CurCompLODInfo.OverrideVertexColors->GetNumVertices() )
1610         Вызывает CurCompLODInfo.PaintedVertices.Reserve( CurRenderData->GetNumVertices() )
1611         Цикл — for ( int32 VertIndex = 0; VertIndex < CurRenderData->GetNumVertices(); ++VertIndex )
1613           Объявляет — FPaintedVertex* Vertex = new( CurCompLODInfo.PaintedVertices ) FPaintedVertex;
1614           Записывает в Vertex->Position значение FVector(CurRenderData->VertexBuffers.PositionVertexBuffer.VertexPosition( VertIndex ))
1615           Записывает в Vertex->Normal значение (FVector4)CurRenderData->VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ( VertIndex )
1616           Записывает в Vertex->Color значение CurCompLODInfo.OverrideVertexColors->VertexColor( VertIndex )
1619       Иначе
1622         Если (CurCompLODInfo.OverrideVertexColors && CurCompLODInfo.OverrideVertexColors->GetNumVertices() > 0)
1624           Вызывает UE_LOGF(LogStaticMesh, Warning, "Level requires re-saving! Outdated vertex color overrides have been discarded for %ls %ls LOD%d. ", *GetFullName(), *GetStaticMesh()->GetFullName(), LODIter.GetIndex())
1625           Вызывает CurCompLODInfo.ReleaseOverrideVertexColorsAndBlock()
1627         Иначе
1629           Вызывает UE_LOGF(LogStaticMesh, Warning, "Unable to cache painted data for mesh component. Vertex color overrides will be lost if the mesh is modified. %ls %ls LOD%d.", *GetFullName(), *GetStaticMesh()->GetFullName(), LODIter.GetIndex() )
```

<a id="sym-1323388"></a>

## UStaticMeshComponent::FixupOverrideColorsIfNecessary

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1637 · function

```
bool UStaticMeshComponent::FixupOverrideColorsIfNecessary(bool bRebuildingStaticMesh)
```

AST · строки 1637–1676

```
1642 Если ( RequiresOverrideVertexColorsFixup() )
1644   Объявляет — double StartFixupTime = FPlatformTime::Seconds();
1648   Если ( bRebuildingStaticMesh )
1650     Вызывает PrivateFixupOverrideColors()
1652   Иначе
1655     Объявляет — FComponentReregisterContext ReregisterContext( this );
1656     Вызывает PrivateFixupOverrideColors()
1659   Объявляет — AActor* Owner = GetOwner();
1661   Если (Owner)
1663     Объявляет — ULevel* Level = Owner->GetLevel();
1665     Если (Level)
1667       Обновляет Level->FixupOverrideVertexColorsTimeMS операцией += с (uint64)((FPlatformTime::Seconds() - StartFixupTime) * 1000.0)
1668       Операция — Level->FixupOverrideVertexColorsCount++
1672   Возвращает true
1675 Возвращает false
```

<a id="sym-1323389"></a>

## UStaticMeshComponent::InitResources

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1679 · function

```
void UStaticMeshComponent::InitResources()
```

AST · строки 1679–1690

```
1681 Цикл — for(int32 LODIndex = 0; LODIndex < LODData.Num(); LODIndex++)
1683   Объявляет — FStaticMeshComponentLODInfo &LODInfo = LODData[LODIndex];
1684   Если (LODInfo.OverrideVertexColors)
1686     Вызывает BeginInitResource(LODInfo.OverrideVertexColors)
1687     Вызывает INC_DWORD_STAT_BY( STAT_InstVertexColorMemory, LODInfo.OverrideVertexColors->GetAllocatedSize() )
```

<a id="sym-1323390"></a>

## UStaticMeshComponent::CollectPSOPrecacheDataImpl

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1692 · function

```
void UStaticMeshComponent::CollectPSOPrecacheDataImpl(const FVertexFactoryType * VFType,const FPSOPrecacheParams & BasePrecachePSOParams,GetPSOVertexElementsFn GetVertexElements,FMaterialInterfacePSOPrecacheParamsList & OutParams) const
```

Передаёт управление FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl с аргументами *this, VFType, BasePrecachePSOParams, GetVertexElements, OutParams. Сам вызов записан как отдельная инструкция.

AST · строки 1692–1695

```
1694 Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(*this, VFType, BasePrecachePSOParams, GetVertexElements, OutParams)
```

<a id="sym-1323391"></a>

## UStaticMeshComponent::CollectPSOPrecacheData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1697 · function

```
void UStaticMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

Передаёт управление FStaticMeshComponentHelper::CollectPSOPrecacheData с аргументами *this, BasePrecachePSOParams, OutParams. Сам вызов записан как отдельная инструкция.

AST · строки 1697–1700

```
1699 Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheData(*this, BasePrecachePSOParams, OutParams)
```

<a id="sym-1323392"></a>

## UStaticMeshComponent::PrivateFixupOverrideColors

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1703 · function

```
void UStaticMeshComponent::PrivateFixupOverrideColors()
```

AST · строки 1703–1789

```
1705 Если (!GetStaticMesh() || !GetStaticMesh()->GetRenderData())
1707   Завершает вызов без значения
1710 Объявляет — const uint32 NumLODs = GetStaticMesh()->GetRenderData()->LODResources.Num();
1712 Если (NumLODs == 0)
1714   Завершает вызов без значения
1718 Вызывает SetLODDataCount(NumLODs, LODData.Num())
1719 Объявляет — bool UpdateStaticMeshDeriveDataKey = false;
1720 Объявляет — FStaticMeshComponentLODInfo& LOD0Info = LODData[0];
1721 Если (!bCustomOverrideVertexColorPerLOD && LOD0Info.OverrideVertexColors == nullptr)
1723   Завершает вызов без значения
1726 Объявляет — FStaticMeshLODResources& SourceRenderData = GetStaticMesh()->GetRenderData()->LODResources[0];
1727 Цикл — for (uint32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
1729   Объявляет — FStaticMeshComponentLODInfo& LODInfo = LODData[LODIndex];
1730   Объявляет — FStaticMeshLODResources& CurRenderData = GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
1731   Объявляет — TArray<FColor> NewOverrideColors;
1732   Если (bCustomOverrideVertexColorPerLOD)
1734     Если (LODInfo.PaintedVertices.Num() > 0)
1737       Вызывает RemapPaintedVertexColors( LODInfo.PaintedVertices, nullptr, SourceRenderData.VertexBuffers.PositionVertexBuffer, SourceRenderData.VertexBuffers.StaticMeshVertexBuffer, CurRenderData.VertexBuffers.PositionVertexBuffer, &CurRenderData.VertexBuffers.StaticMeshVertexBuffer, NewOverrideColors )
1748   Иначе
1748     Если (LOD0Info.PaintedVertices.Num() > 0)
1750       Вызывает RemapPaintedVertexColors( LOD0Info.PaintedVertices, nullptr, SourceRenderData.VertexBuffers.PositionVertexBuffer, SourceRenderData.VertexBuffers.StaticMeshVertexBuffer, CurRenderData.VertexBuffers.PositionVertexBuffer, &CurRenderData.VertexBuffers.StaticMeshVertexBuffer, NewOverrideColors )
1761   Вызывает LODInfo.CleanUp()
1762   Если (NewOverrideColors.Num())
1764     Записывает в LODInfo.OverrideVertexColors значение new FColorVertexBuffer
1765     Вызывает LODInfo.OverrideVertexColors->InitFromColorArray(NewOverrideColors)
1768     Объявляет — const int32 NumVerts = CurRenderData.GetNumVertices();
1769     Вызывает check(NumVerts == NewOverrideColors.Num())
1771     Вызывает LODInfo.PaintedVertices.Empty(NumVerts)
1772     Цикл — for (int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
1774       Объявляет — FPaintedVertex* Vertex = new(LODInfo.PaintedVertices) FPaintedVertex;
1775       Записывает в Vertex->Position значение FVector(CurRenderData.VertexBuffers.PositionVertexBuffer.VertexPosition(VertIndex))
1776       Записывает в Vertex->Normal значение (FVector4)CurRenderData.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertIndex)
1777       Записывает в Vertex->Color значение LODInfo.OverrideVertexColors->VertexColor(VertIndex)
1780     Вызывает BeginInitResource(LODInfo.OverrideVertexColors)
1781     Записывает в UpdateStaticMeshDeriveDataKey значение true
1785 Если (UpdateStaticMeshDeriveDataKey)
1787   Записывает в StaticMeshDerivedDataKey значение GetStaticMesh()->GetRenderData()->DerivedDataKey
```

<a id="sym-1323393"></a>

## UStaticMeshComponent::ReleaseResources

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1792 · function

```
void UStaticMeshComponent::ReleaseResources()
```

AST · строки 1792–1800

```
1794 Цикл — for(int32 LODIndex = 0;LODIndex < LODData.Num();LODIndex++)
1796   Вызывает LODData[LODIndex].BeginReleaseOverrideVertexColors()
1799 Вызывает DetachFence.BeginFence()
```

<a id="sym-1323394"></a>

## UStaticMeshComponent::BeginDestroy

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1802 · function

```
void UStaticMeshComponent::BeginDestroy()
```

AST · строки 1802–1817

```
1804 Если (bMipLevelCallbackRegistered && GetStaticMesh())
1806   Вызывает GetStaticMesh()->RemoveMipLevelChangeCallback(this)
1807   Записывает в bMipLevelCallbackRegistered значение false
1810 Вызывает Super::BeginDestroy()
1811 Вызывает ReleaseResources()
1813 Ветка препроцессора — #if WITH_EDITOR
1815   Вызывает FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(GetStaticMeshComponentInterface())
```

<a id="sym-1323395"></a>

## UStaticMeshComponent::ExportCustomProperties

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1819 · function

```
void UStaticMeshComponent::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 1819–1850

```
1821 Цикл — for (int32 LODIdx = 0; LODIdx < LODData.Num(); ++LODIdx)
1823   Вызывает Out.Logf(TEXT("%sCustomProperties "), FCString::Spc(Indent))
1825   Объявляет — FStaticMeshComponentLODInfo& LODInfo = LODData[LODIdx];
1827   Если ((LODInfo.PaintedVertices.Num() > 0) || LODInfo.OverrideVertexColors)
1829     Вызывает Out.Logf( TEXT("CustomLODData LOD=%d "), LODIdx )
1833   Если (LODInfo.PaintedVertices.Num() > 0)
1835     Объявляет — FString ValueStr;
1836     Вызывает LODInfo.ExportText(ValueStr)
1837     Вызывает Out.Log(ValueStr)
1841   Если (LODInfo.OverrideVertexColors && LODInfo.OverrideVertexColors->GetNumVertices() > 0)
1843     Объявляет — FString Value;
1844     Вызывает LODInfo.OverrideVertexColors->ExportText(Value)
1846     Вызывает Out.Log(Value)
1848   Вызывает Out.Logf(TEXT("\r\n"))
```

<a id="sym-1323396"></a>

## UStaticMeshComponent::ImportCustomProperties

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1852 · function

```
void UStaticMeshComponent::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 1852–1907

```
1856 Вызывает NotifyIfStaticMeshChanged()
1858 Вызывает check(SourceText)
1859 Вызывает check(Warn)
1861 Если (FParse::Command(&SourceText,TEXT("CustomLODData")))
1863   Объявляет — int32 MaxLODIndex = -1;
1864   Объявляет — int32 LODIndex;
1865   Объявляет — FString TmpStr;
1867   Объявляет — static const TCHAR LODString[] = TEXT("LOD=");
1868   Если (FParse::Value(SourceText, LODString, LODIndex))
1870     Записывает в TmpStr значение FString::Printf(TEXT("%d"), LODIndex)
1871     Обновляет SourceText операцией += с TmpStr.Len() + (UE_ARRAY_COUNT(LODString) - 1)
1874     Если (LODIndex > MaxLODIndex)
1876       Вызывает SetLODDataCount(LODIndex + 1, LODIndex + 1)
1877       Записывает в MaxLODIndex значение LODIndex
1881   Объявляет — FStaticMeshComponentLODInfo& LODInfo = LODData[LODIndex];
1884   Вызывает LODInfo.ImportText(&SourceText)
1887   Если (const TCHAR* VertColorStr = FCString::Stristr(SourceText, TEXT("ColorVertexData")))
1889     Записывает в SourceText значение VertColorStr
1895     Вызывает RemoveInstanceVertexColorsFromLOD(LODIndex)
1900     Вызывает check(LODInfo.OverrideVertexColors == nullptr)
1902     Записывает в LODInfo.OverrideVertexColors значение new FColorVertexBuffer
1903     Вызывает LODInfo.OverrideVertexColors->ImportText(SourceText)
1904     Вызывает check(LODInfo.OverrideVertexColors->GetStride() > 0)
```

<a id="sym-1323397"></a>

## UStaticMeshComponent::PreEditUndo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1911 · function

```
void UStaticMeshComponent::PreEditUndo()
```

AST · строки 1911–1921

```
1913 Вызывает Super::PreEditUndo()
1918 Вызывает check(!IsRegistered())
1919 Вызывает ReleaseResources()
1920 Вызывает DetachFence.Wait()
```

<a id="sym-1323398"></a>

## UStaticMeshComponent::PostEditUndo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1923 · function

```
void UStaticMeshComponent::PostEditUndo()
```

AST · строки 1923–1942

```
1925 Вызывает NotifyIfStaticMeshChanged()
1930 Если (GetStaticMesh() && !GetStaticMesh()->AreRenderingResourcesInitialized())
1935   Объявляет — FStaticMeshComponentRecreateRenderStateContext RecreateContext(GetStaticMesh(), false, false);
1936   Вызывает GetStaticMesh()->InitResources()
1940 Вызывает InitResources()
1941 Вызывает Super::PostEditUndo()
```

<a id="sym-1323399"></a>

## UStaticMeshComponent::PostEditChangeChainProperty

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1944 · function

```
void UStaticMeshComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1944–1949

```
1946 Вызывает NotifyIfStaticMeshChanged()
1948 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-1323400"></a>

## UStaticMeshComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 1951 · function

```
void UStaticMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1951–2022

```
1953 Вызывает NotifyIfStaticMeshChanged()
1956 Записывает в OverriddenLightMapRes значение FMath::Max(OverriddenLightMapRes + 3 & ~3,4)
1958 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
1959 Если (PropertyThatChanged)
1961   Если (((PropertyThatChanged->GetName().Contains(TEXT("OverriddenLightMapRes")) ) && (bOverrideLightMapRes == true)) || (PropertyThatChanged->GetName().Contains(TEXT("bOverrideLightMapRes")) ))
1964     Вызывает InvalidateLightingCache()
1967   Если ( PropertyThatChanged->GetName() == TEXT("StaticMesh") )
1969     Вызывает InvalidateLightingCache()
1971     Вызывает RecreatePhysicsState()
1974     Объявляет — IHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<IHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
1975     Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
1976     Вызывает Utilities->HandleActorModified(GetOwner())
1979     Вызывает OnStaticMeshChangedEvent.Broadcast(this)
1982     Вызывает StreamingTextureData.Empty()
1984     Если (OverrideMaterials.Num())
1987       Вызывает CleanUpOverrideMaterials()
1991     Вызывает CleanUpMaterialSlotsOverlayMaterial()
1994   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, OverrideMaterials))
1997     Объявляет — IHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<IHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
1998     Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
1999     Вызывает Utilities->HandleActorModified(GetOwner())
2002     Вызывает StreamingTextureData.Empty()
2006   Если (PropertyThatChanged->GetFName() == GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, MaterialCacheTileCount))
2008     Вызывает ReleaseMaterialCacheTextures()
2009     Вызывает UpdateMaterialCacheTextures()
2013 Вызывает FBodyInstanceEditorHelpers::EnsureConsistentMobilitySimulationSettingsOnPostEditChange(this, PropertyChangedEvent)
2015 Записывает в LightmassSettings.EmissiveBoost значение FMath::Max(LightmassSettings.EmissiveBoost, 0.0f)
2016 Записывает в LightmassSettings.DiffuseBoost значение FMath::Max(LightmassSettings.DiffuseBoost, 0.0f)
2019 Записывает в SubDivisionStepSize значение FMath::Clamp( SubDivisionStepSize, 1, 128 )
2021 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1323401"></a>

## UStaticMeshComponent::CanEditChange

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2024 · function

```
bool UStaticMeshComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 2024–2062

```
2026 Если (InProperty)
2028   Объявляет — FString PropertyName = InProperty->GetName();
2030   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UStaticMeshComponent, bCastDistanceFieldIndirectShadow))
2032     Возвращает Mobility != EComponentMobility::Static && CastShadow && bCastDynamicShadow && FirstPersonPrimitiveType != EFirstPersonPrimitiveType::FirstPerson
2035   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UStaticMeshComponent, DistanceFieldIndirectShadowMinVisibility))
2037     Возвращает Mobility != EComponentMobility::Static && bCastDistanceFieldIndirectShadow && CastShadow && bCastDynamicShadow && FirstPersonPrimitiveType != EFirstPersonPrimitiveType::FirstPerson
2040   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UStaticMeshComponent, bOverrideDistanceFieldSelfShadowBias))
2042     Возвращает bAffectDistanceFieldLighting
2045   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UStaticMeshComponent, DistanceFieldSelfShadowBias))
2047     Возвращает bOverrideDistanceFieldSelfShadowBias && bAffectDistanceFieldLighting
2050   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UStaticMeshComponent, bEnableVertexColorMeshPainting))
2052     Возвращает bSupportMeshPainting
2055   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UStaticMeshComponent, bEnableTextureColorMeshPainting))
2057     Возвращает bSupportMeshPainting
2061 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1323402"></a>

## UStaticMeshComponent::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2064 · function

```
void UStaticMeshComponent::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 2064–2066

```
2065 Пустое тело функции.
```

<a id="sym-1323403"></a>

## UStaticMeshComponent::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2068 · function

```
bool UStaticMeshComponent::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 2068–2071

```
2070 Возвращает !GetStaticMesh() || !GetStaticMesh()->IsCompiling()
```

<a id="sym-1323404"></a>

## UStaticMeshComponent::ReleaseMaterialCacheTextures

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2075 · function

```
void UStaticMeshComponent::ReleaseMaterialCacheTextures()
```

AST · строки 2075–2086

```
2078 Перебор — for (TObjectPtr VirtualTexture : MaterialCacheTextures)
2080   Если (VirtualTexture->OwningComponent == this)
2082     Вызывает VirtualTexture->Unregister()
2083     Вызывает VirtualTexture->ReleaseResource()
```

<a id="sym-1323405"></a>

## UStaticMeshComponent::UpdateMaterialCacheTextures

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2088 · function

```
void UStaticMeshComponent::UpdateMaterialCacheTextures()
```

AST · строки 2088–2128

```
2091 Перебор — for (TObjectPtr VirtualTexture : MaterialCacheTextures)
2093   Если (!VirtualTexture->GetResource())
2095     Вызывает VirtualTexture->UpdateResource()
2099 Цикл — for (int32 i = 0; i < GetNumMaterials(); i++)
2101   Объявляет — UMaterialInterface* Material = GetMaterial(i);
2102   Если (!Material)
2104     Переходит к следующей итерации — continue;
2107   Объявляет — const FMaterialCachedExpressionData& ExpressionData = Material->GetCachedExpressionData();
2110   Перебор — for (TObjectPtr Tag : ExpressionData.MaterialCacheTags)
2112     Объявляет — UMaterialCacheVirtualTextureTag* TagHandle = Tag.Get();
2115     Если (GetMaterialCacheVirtualTexture(TagHandle ? TagHandle->Guid : FGuid()))
2117       Переходит к следующей итерации — continue;
2120     Объявляет — UMaterialCacheVirtualTexture* VirtualTexture = NewObject<UMaterialCacheVirtualTexture>(this);
2121     Записывает в VirtualTexture->OwningComponent значение this
2122     Записывает в VirtualTexture->Tag значение Tag
2123     Записывает в VirtualTexture->TileCount значение MaterialCacheTileCount
2124     Вызывает VirtualTexture->UpdateResource()
2125     Вызывает MaterialCacheTextures.Add(VirtualTexture)
```

<a id="sym-1323406"></a>

## UStaticMeshComponent::GetMaterialCacheVirtualTexture

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2130 · function

```
UMaterialCacheVirtualTexture * UStaticMeshComponent::GetMaterialCacheVirtualTexture(FGuid TagGuid) const
```

AST · строки 2130–2143

```
2133 Перебор — for (TObjectPtr<UMaterialCacheVirtualTexture> MaterialCacheVirtualTexture : MaterialCacheTextures)
2135   Объявляет — UMaterialCacheVirtualTextureTag* TagHandle = MaterialCacheVirtualTexture->Tag.Get();
2136   Если ((TagHandle ? TagHandle->Guid : FGuid()) == TagGuid)
2138     Возвращает MaterialCacheVirtualTexture
2142 Возвращает nullptr
```

<a id="sym-1323407"></a>

## UStaticMeshComponent::SupportsDefaultCollision

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2145 · function

```
bool UStaticMeshComponent::SupportsDefaultCollision()
```

AST · строки 2145–2148

```
2147 Возвращает GetStaticMesh() && GetBodySetup() == GetStaticMesh()->GetBodySetup()
```

<a id="sym-1323408"></a>

## UStaticMeshComponent::SupportsDitheredLODTransitions

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2151 · function

```
bool UStaticMeshComponent::SupportsDitheredLODTransitions(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 2151–2154

```
2153 Возвращает SupportsDitheredLODTransitions(GetFeatureLevelShaderPlatform(FeatureLevel))
```

<a id="sym-1323409"></a>

## UStaticMeshComponent::SupportsDitheredLODTransitions

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2156 · function

```
bool UStaticMeshComponent::SupportsDitheredLODTransitions(EShaderPlatform ShaderPlatform)
```

AST · строки 2156–2173

```
2158 Если (!AllowDitheredLODTransition(ShaderPlatform))
2160   Возвращает false
2164 Объявляет — TArray<class UMaterialInterface*> Materials = GetMaterials();
2165 Перебор — for (UMaterialInterface* Material : Materials)
2167   Если (Material && !Material->IsDitheredLODTransition())
2169     Возвращает false
2172 Возвращает true
```

<a id="sym-1323410"></a>

## UStaticMeshComponent::UpdateCollisionFromStaticMesh

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2175 · function

```
void UStaticMeshComponent::UpdateCollisionFromStaticMesh()
```

AST · строки 2175–2190

```
2178 Если (GetStaticMesh() && GetStaticMesh()->IsCompiling())
2180   Завершает вызов без значения
2183 Если (bUseDefaultCollision && SupportsDefaultCollision())
2185   Если (UBodySetup* BodySetup = GetBodySetup())
2187     Вызывает BodyInstance.UseExternalCollisionProfile(BodySetup)
```

<a id="sym-1323411"></a>

## UStaticMeshComponent::PostLoad

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2192 · function

```
void UStaticMeshComponent::PostLoad()
```

AST · строки 2192–2275

```
2194 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
2195 Вызывает NotifyIfStaticMeshChanged()
2198 Если (GetStaticMesh())
2200   Вызывает GetStaticMesh()->ConditionalPostLoad()
2203 Вызывает Super::PostLoad()
2205 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2208   Если (GetStaticMesh() && GetLinkerUEVersion() < VER_UE4_REMOVE_ZERO_TRIANGLE_SECTIONS && OverrideMaterials.Num())
2210     Если (GetStaticMesh()->HasValidRenderData() && GetStaticMesh()->GetRenderData()->MaterialIndexToImportIndex.Num())
2213       Объявляет — TArray<TObjectPtr<UMaterialInterface>> OldMaterials;
2214       Объявляет — const TArray<int32>& MaterialIndexToImportIndex = GetStaticMesh()->GetRenderData()->MaterialIndexToImportIndex;
2216       Вызывает Exchange(OverrideMaterials, OldMaterials)
2217       Вызывает OverrideMaterials.Empty(MaterialIndexToImportIndex.Num())
2218       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialIndexToImportIndex.Num(); ++MaterialIndex)
2220         Объявляет — UMaterialInterface* Material = NULL;
2221         Объявляет — int32 OldMaterialIndex = MaterialIndexToImportIndex[MaterialIndex];
2222         Если (OldMaterials.IsValidIndex(OldMaterialIndex))
2224           Записывает в Material значение OldMaterials[OldMaterialIndex]
2226         Вызывает OverrideMaterials.Add(Material)
2230     Если (OverrideMaterials.Num() > GetStaticMesh()->GetStaticMaterials().Num())
2232       Вызывает OverrideMaterials.RemoveAt(GetStaticMesh()->GetStaticMaterials().Num(), OverrideMaterials.Num() - GetStaticMesh()->GetStaticMaterials().Num())
2237   Если (GetStaticMesh() && !GetStaticMesh()->IsCompiling())
2239     Вызывает CachePaintedDataIfNecessary()
2241     Вызывает FixupOverrideColorsIfNecessary()
2246 Если (!GIsEditor && !IsRunningCommandlet())
2248   Перебор — for (FStaticMeshComponentLODInfo& LOD : LODData)
2250     Вызывает LOD.PaintedVertices.Empty()
2255 Если (bDisallowMeshPaintPerInstance_DEPRECATED)
2257   Записывает в bEnableVertexColorMeshPainting значение false
2261 Если (OverriddenLightMapRes < 4)
2263   Записывает в OverriddenLightMapRes значение 4
2267 Вызывает InitResources()
2270 Если (GetStaticMesh() && !GetStaticMesh()->IsCompiling())
2273   Вызывает PrecachePSOs()
```

<a id="sym-1323412"></a>

## UStaticMeshComponent::IsPostLoadThreadSafe

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2277 · function

```
bool UStaticMeshComponent::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2277–2280

```
2279 Возвращает false
```

<a id="sym-1323413"></a>

## UStaticMeshComponent::ShouldCreateRenderState

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2282 · function

```
bool UStaticMeshComponent::ShouldCreateRenderState() const
```

AST · строки 2282–2308

```
2284 Если (!Super::ShouldCreateRenderState())
2286   Вызывает UE_LOGF(LogStaticMesh, Verbose, "ShouldCreateRenderState returned false for %ls (Base class was false)", *GetFullName())
2287   Возвращает false
2294 Если (GetStaticMesh() == nullptr)
2296   Вызывает UE_LOGF(LogStaticMesh, Verbose, "ShouldCreateRenderState returned false for %ls (StaticMesh is null)", *GetFullName())
2297   Возвращает false
2301 Если (GetStaticMesh()->IsCompiling())
2303   Вызывает UE_LOGF(LogStaticMesh, Verbose, "ShouldCreateRenderState returned false for %ls (StaticMesh is not ready)", *GetFullName())
2304   Возвращает false
2307 Возвращает true
```

<a id="sym-1323414"></a>

## UStaticMeshComponent::ShouldCreatePhysicsState

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2310 · function

```
bool UStaticMeshComponent::ShouldCreatePhysicsState() const
```

AST · строки 2310–2314

```
2313 Возвращает Super::ShouldCreatePhysicsState() && GetStaticMesh() && !GetStaticMesh()->IsCompiling()
```

<a id="sym-1323415"></a>

## UStaticMeshComponent::ShouldIncrementalPreRegister

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2316 · function

```
bool UStaticMeshComponent::ShouldIncrementalPreRegister(UWorld * WorldContext) const
```

AST · строки 2316–2322

```
2320 Вызывает const_cast<UStaticMeshComponent*>(this)->UpdateCollisionFromStaticMesh()
2321 Возвращает Super::ShouldIncrementalPreRegister(WorldContext)
```

<a id="sym-1323416"></a>

## UStaticMeshComponent::AllowsAsyncPhysicsStateCreation

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2324 · function

```
bool UStaticMeshComponent::AllowsAsyncPhysicsStateCreation() const
```

AST · строки 2324–2328

```
2327 Возвращает !BodyInstance.bAutoWeld || !Cast<UPrimitiveComponent>(GetAttachParent()) || IsStaticPhysics()
```

<a id="sym-1323417"></a>

## UStaticMeshComponent::AllowsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2330 · function

```
bool UStaticMeshComponent::AllowsAsyncPhysicsStateDestruction() const
```

Возвращает результат AllowsAsyncPhysicsStateCreation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2330–2333

```
2332 Возвращает AllowsAsyncPhysicsStateCreation()
```

<a id="sym-1323418"></a>

## UStaticMeshComponent::SetStaticMeshInternal

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2335 · function

```
void UStaticMeshComponent::SetStaticMeshInternal(UStaticMesh * NewMesh)
```

AST · строки 2335–2350

```
2337 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UStaticMeshComponent, StaticMesh, this)
2338 Записывает в StaticMesh значение NewMesh
2340 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
2341   Если (UseStaticMeshStateStream)
2343     Объявляет — FStaticMeshDynamicState Ds;
2344     Вызывает Ds.SetMesh(StaticMesh)
2345     Вызывает MeshHandle.Update(Ds)
2349 Вызывает NotifyIfStaticMeshChanged()
```

<a id="sym-1323419"></a>

## UStaticMeshComponent::GetDefaultMaterialSlotsOverlayMaterial

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2352 · function

```
void UStaticMeshComponent::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

AST · строки 2352–2364

```
2355 Вызывает OutMaterialSlotOverlayMaterials.Reset()
2356 Если (GetStaticMesh())
2358   Объявляет — const TArray<FStaticMaterial>& StaticMaterials = GetStaticMesh()->GetStaticMaterials();
2359   Перебор — for (const FStaticMaterial& StaticMaterial : StaticMaterials)
2361     Вызывает OutMaterialSlotOverlayMaterials.Add(StaticMaterial.OverlayMaterialInterface)
```

<a id="sym-1323420"></a>

## UStaticMeshComponent::SetStaticMesh

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2366 · function

```
bool UStaticMeshComponent::SetStaticMesh(UStaticMesh * NewMesh)
```

AST · строки 2366–2447

```
2369 Если (NewMesh == GetStaticMesh())
2371   Возвращает false
2375 Объявляет — AActor* Owner = GetOwner();
2376 Если (UWorld * World = GetWorld())
2378   Если (World->HasBegunPlay() && !AreDynamicDataChangesAllowed() && Owner != nullptr)
2380     Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("SetMeshOnStatic", "Calling SetStaticMesh on '{0}' but Mobility is Static."), FText::FromString(GetPathName())))
2382     Возвращает false
2386 Вызывает SetStaticMeshInternal(NewMesh)
2388 Если (StaticMesh != nullptr && !GetStaticMesh()->IsCompiling() && StaticMesh->GetRenderData() != nullptr && FApp::CanEverRender() && !StaticMesh->HasAnyFlags(RF_ClassDefaultObject))
2390   Вызывает checkf(StaticMesh->GetRenderData()->IsInitialized(), TEXT("Uninitialized Renderdata for Mesh: %s, Mesh NeedsLoad: %i, Mesh NeedsPostLoad: %i, Mesh Loaded: %i, Mesh NeedInit: %i, Mesh IsDefault: %i") , *StaticMesh->GetFName().ToString() , StaticMesh->HasAnyFlags(RF_NeedLoad) , StaticMesh->HasAnyFlags(RF_NeedPostLoad) , StaticMesh->HasAnyFlags(RF_LoadCompleted) , StaticMesh->HasAnyFlags(RF_NeedInitialization) , StaticMesh->HasAnyFlags(RF_ClassDefaultObject) )
2400 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
2401   Вызывает PrecachePSOs()
2405 Если (IsRenderStateCreated())
2407   Вызывает MarkRenderStateDirty()
2412 Иначе
2412   Если (ShouldCreateRenderState())
2414     Вызывает RecreateRenderState_Concurrent()
2418 Вызывает RecreatePhysicsState()
2421 Записывает в bNavigationRelevant значение IsNavigationRelevant()
2424 Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
2427 Вызывает UpdateBounds()
2429 Вызывает FNavigationSystem::UpdateComponentData(*this)
2432 Вызывает MarkCachedMaterialParameterNameIndicesDirty()
2434 Ветка препроцессора — #if WITH_EDITOR
2436   Вызывает OnStaticMeshChangedEvent.Broadcast(this)
2439 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2440   Если (GetStaticMesh())
2442     Записывает в StaticMeshImportVersion значение GetStaticMesh()->GetImportVersion()
2446 Возвращает true
```

<a id="sym-1323421"></a>

## UStaticMeshComponent::GetNaniteResources

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2449 · function

```
const Nanite::FResources * UStaticMeshComponent::GetNaniteResources() const
```

AST · строки 2449–2461

```
2451 Если (OnGetNaniteResources().IsBound())
2453   Возвращает OnGetNaniteResources().Execute()
2455 Иначе
2455   Если (GetStaticMesh() && GetStaticMesh()->GetRenderData())
2457     Возвращает GetStaticMesh()->GetRenderData()->NaniteResourcesPtr.Get()
2460 Возвращает nullptr
```

<a id="sym-1323422"></a>

## UStaticMeshComponent::HasValidNaniteData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2463 · function

```
bool UStaticMeshComponent::HasValidNaniteData() const
```

Возвращает результат Nanite::FNaniteResourcesHelper::HasValidNaniteData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2463–2466

```
2465 Возвращает Nanite::FNaniteResourcesHelper::HasValidNaniteData(*this)
```

<a id="sym-1323423"></a>

## UStaticMeshComponent::UseNaniteOverrideMaterials

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2468 · function

```
bool UStaticMeshComponent::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

Возвращает результат Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials с аргументами *this, bDoingMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2468–2471

```
2470 Возвращает Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials(*this, bDoingMaterialAudit)
```

<a id="sym-1323424"></a>

## UStaticMeshComponent::UseNaniteOverrideMaterials

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2473 · function

```
bool UStaticMeshComponent::UseNaniteOverrideMaterials() const
```

Возвращает результат UseNaniteOverrideMaterials с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2473–2476

```
2475 Возвращает UseNaniteOverrideMaterials(false)
```

<a id="sym-1323425"></a>

## UStaticMeshComponent::SetForcedLodModel

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2478 · function

```
void UStaticMeshComponent::SetForcedLodModel(int32 NewForcedLodModel)
```

AST · строки 2478–2485

```
2480 Если (ForcedLodModel != NewForcedLodModel)
2482   Записывает в ForcedLodModel значение NewForcedLodModel
2483   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323426"></a>

## UStaticMeshComponent::SetDistanceFieldSelfShadowBias

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2487 · function

```
void UStaticMeshComponent::SetDistanceFieldSelfShadowBias(float NewValue)
```

AST · строки 2487–2517

```
2489 Если (DistanceFieldSelfShadowBias != NewValue && GetScene() != nullptr)
2492   Записывает в DistanceFieldSelfShadowBias значение NewValue
2495   Если (!GetStaticMesh())
2497     Завершает вызов без значения
2500   Объявляет — float NewBias = FMath::Max( bOverrideDistanceFieldSelfShadowBias ? DistanceFieldSelfShadowBias : GetStaticMesh()->DistanceFieldSelfShadowBias, 0.f);
2505   Вызывает ENQUEUE_RENDER_COMMAND(UpdateDFSelfShadowBiasCmd)( [NewBias, PrimitiveSceneProxy = SceneProxy](FRHICommandList&) { if (PrimitiveSceneProxy) { PrimitiveSceneProxy->SetDistanceFieldSelfShadowBias_RenderThread(NewBias); } })
2515   Вызывает GetScene()->UpdatePrimitiveDistanceFieldSceneData_GameThread(this)
```

<a id="sym-1323427"></a>

## UStaticMeshComponent::SetDistanceFieldSelfShadowBias::__anonac5df3750102

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2507 · function

```
UStaticMeshComponent::SetDistanceFieldSelfShadowBias::__anonac5df3750102(FRHICommandList&)
```

Лямбда AST · строки 2507–2512

```
2506 Захват лямбды — [NewBias, PrimitiveSceneProxy = SceneProxy]
2508 Если (PrimitiveSceneProxy)
2510   Вызывает PrimitiveSceneProxy->SetDistanceFieldSelfShadowBias_RenderThread(NewBias)
```

<a id="sym-1323428"></a>

## UStaticMeshComponent::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2519 · function

```
void UStaticMeshComponent::SetEvaluateWorldPositionOffsetInRayTracing(bool NewValue)
```

AST · строки 2519–2550

```
2522 Если (!GetStaticMesh() || GetScene() == nullptr || SceneProxy == nullptr)
2524   Завершает вызов без значения
2527 Объявляет — const bool bHasChanged = bEvaluateWorldPositionOffsetInRayTracing != NewValue;
2530 Записывает в bEvaluateWorldPositionOffsetInRayTracing значение NewValue
2532 Если (bHasChanged)
2534   Вызывает PrecachePSOs()
2537   Вызывает ENQUEUE_RENDER_COMMAND(UpdateEvaluateWPORTCmd) ([NewValue, SceneProxy = SceneProxy](FRHICommandList& RHICmdList) { if (SceneProxy->IsNaniteMesh()) { static_cast<Nanite::FSceneProxy*>(SceneProxy)->SetEvaluateWorldPositionOffsetInRayTracing(RHICmdList, NewValue); } else { static_cast<FStaticMeshSceneProxy*>(SceneProxy)->SetEvaluateWorldPositionOffsetInRayTracing(RHICmdList, NewValue); } })
```

<a id="sym-1323429"></a>

## UStaticMeshComponent::SetEvaluateWorldPositionOffsetInRayTracing::__anonac5df3750202

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2539 · function

```
UStaticMeshComponent::SetEvaluateWorldPositionOffsetInRayTracing::__anonac5df3750202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 2539–2548

```
2538 Захват лямбды — [NewValue, SceneProxy = SceneProxy]
2540 Если (SceneProxy->IsNaniteMesh())
2542   Вызывает static_cast<Nanite::FSceneProxy*>(SceneProxy)->SetEvaluateWorldPositionOffsetInRayTracing(RHICmdList, NewValue)
2544 Иначе
2546   Вызывает static_cast<FStaticMeshSceneProxy*>(SceneProxy)->SetEvaluateWorldPositionOffsetInRayTracing(RHICmdList, NewValue)
```

<a id="sym-1323430"></a>

## UStaticMeshComponent::SetEvaluateWorldPositionOffset

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2552 · function

```
void UStaticMeshComponent::SetEvaluateWorldPositionOffset(bool NewValue)
```

AST · строки 2552–2568

```
2554 Если (bEvaluateWorldPositionOffset != NewValue)
2557   Записывает в bEvaluateWorldPositionOffset значение NewValue
2560   Если (GetStaticMesh() && GetScene() && SceneProxy)
2563     Вызывает SceneProxy->SetEvaluateWorldPositionOffset_GameThread(NewValue)
2565     Вызывает MarkRenderTransformDirty()
```

<a id="sym-1323431"></a>

## UStaticMeshComponent::SetWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2570 · function

```
void UStaticMeshComponent::SetWorldPositionOffsetDisableDistance(int32 NewValue)
```

AST · строки 2570–2586

```
2572 Если (WorldPositionOffsetDisableDistance != NewValue)
2575   Записывает в WorldPositionOffsetDisableDistance значение NewValue
2578   Если (GetStaticMesh() && GetScene() && SceneProxy)
2581     Вызывает SceneProxy->SetWorldPositionOffsetDisableDistance_GameThread(NewValue)
2583     Вызывает MarkRenderTransformDirty()
```

<a id="sym-1323432"></a>

## UStaticMeshComponent::SetReverseCulling

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2588 · function

```
void UStaticMeshComponent::SetReverseCulling(bool ReverseCulling)
```

AST · строки 2588–2595

```
2590 Если (ReverseCulling != bReverseCulling)
2592   Записывает в bReverseCulling значение ReverseCulling
2593   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323433"></a>

## UStaticMeshComponent::SetForceDisableNanite

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2597 · function

```
void UStaticMeshComponent::SetForceDisableNanite(bool bInForceDisableNanite)
```

AST · строки 2597–2606

```
2599 Записывает в bForceDisableNanite значение bInForceDisableNanite
2602 Если (SceneProxy != nullptr && SceneProxy->IsNaniteMesh() != ShouldCreateNaniteProxy())
2604   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323434"></a>

## UStaticMeshComponent::GetLocalBounds

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2608 · function

```
void UStaticMeshComponent::GetLocalBounds(FVector & Min,FVector & Max) const
```

AST · строки 2608–2616

```
2610 Если (GetStaticMesh())
2612   Объявляет — FBoxSphereBounds MeshBounds = GetStaticMesh()->GetBounds();
2613   Записывает в Min значение MeshBounds.Origin - MeshBounds.BoxExtent
2614   Записывает в Max значение MeshBounds.Origin + MeshBounds.BoxExtent
```

<a id="sym-1323435"></a>

## UStaticMeshComponent::SetCollisionProfileName

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2618 · function

```
void UStaticMeshComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps)
```

AST · строки 2618–2622

```
2620 Вызывает Super::SetCollisionProfileName(InCollisionProfileName, bUpdateOverlaps)
2621 Записывает в bUseDefaultCollision значение false
```

<a id="sym-1323436"></a>

## UStaticMeshComponent::UsesOnlyUnlitMaterials

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2624 · function

```
bool UStaticMeshComponent::UsesOnlyUnlitMaterials() const
```

AST · строки 2624–2647

```
2626 Если (GetStaticMesh() && GetStaticMesh()->GetRenderData())
2629   Объявляет — bool bUsesOnlyUnlitMaterials = true;
2630   Цикл — for (int32 LODIndex = 0; bUsesOnlyUnlitMaterials && LODIndex < GetStaticMesh()->GetRenderData()->LODResources.Num(); ++LODIndex)
2632     Объявляет — FStaticMeshLODResources& LOD = GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
2633     Цикл — for (int32 ElementIndex=0; bUsesOnlyUnlitMaterials && ElementIndex<LOD.Sections.Num(); ElementIndex++)
2635       Объявляет — UMaterialInterface* MaterialInterface = GetMaterial(LOD.Sections[ElementIndex].MaterialIndex);
2636       Объявляет — UMaterial* Material = MaterialInterface ? MaterialInterface->GetMaterial() : NULL;
2638       Записывает в bUsesOnlyUnlitMaterials значение Material && Material->GetShadingModels().IsUnlit()
2641   Возвращает bUsesOnlyUnlitMaterials
2643 Иначе
2645   Возвращает false
```

<a id="sym-1323437"></a>

## UStaticMeshComponent::GetLightMapResolution

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2650 · function

```
bool UStaticMeshComponent::GetLightMapResolution(int32 & Width,int32 & Height) const
```

AST · строки 2650–2677

```
2652 Объявляет — bool bPadded = false;
2653 Если (GetStaticMesh())
2656   Если ( bOverrideLightMapRes )
2658     Записывает в Width значение OverriddenLightMapRes
2659     Записывает в Height значение OverriddenLightMapRes
2662   Иначе
2664     Записывает в Width значение GetStaticMesh()->GetLightMapResolution()
2665     Записывает в Height значение GetStaticMesh()->GetLightMapResolution()
2667   Записывает в bPadded значение true
2670 Иначе
2672   Записывает в Width значение 0
2673   Записывает в Height значение 0
2676 Возвращает bPadded
```

<a id="sym-1323438"></a>

## UStaticMeshComponent::GetEstimatedLightMapResolution

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2680 · function

```
void UStaticMeshComponent::GetEstimatedLightMapResolution(int32 & Width,int32 & Height) const
```

AST · строки 2680–2723

```
2682 Если (GetStaticMesh())
2684   Объявляет — bool bUseSourceMesh = false;
2688   Если (bOverrideLightMapRes == true)
2690     Если (OverriddenLightMapRes != 0)
2692       Записывает в Width значение OverriddenLightMapRes
2693       Записывает в Height значение OverriddenLightMapRes
2696   Иначе
2698     Записывает в bUseSourceMesh значение true
2702   Если (bUseSourceMesh == true)
2704     Записывает в Width значение GetStaticMesh()->GetLightMapResolution()
2705     Записывает в Height значение GetStaticMesh()->GetLightMapResolution()
2709   Если (Width == 0)
2711     Объявляет — int32 TempInt = 0;
2712     Вызывает verify(GConfig->GetInt(TEXT("DevOptions.StaticLighting"), TEXT("DefaultStaticMeshLightingRes"), TempInt, GLightmassIni))
2714     Записывает в Width значение TempInt
2715     Записывает в Height значение TempInt
2718 Иначе
2720   Записывает в Width значение 0
2721   Записывает в Height значение 0
```

<a id="sym-1323439"></a>

## UStaticMeshComponent::GetStaticLightMapResolution

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2726 · function

```
int32 UStaticMeshComponent::GetStaticLightMapResolution() const
```

AST · строки 2726–2731

```
2728 Объявляет — int32 Width, Height;
2729 Вызывает GetLightMapResolution(Width, Height)
2730 Возвращает FMath::Max<int32>(Width, Height)
```

<a id="sym-1323440"></a>

## UStaticMeshComponent::HasValidSettingsForStaticLighting

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2733 · function

```
bool UStaticMeshComponent::HasValidSettingsForStaticLighting(bool bOverlookInvalidComponents) const
```

AST · строки 2733–2750

```
2735 Если (bOverlookInvalidComponents && !GetStaticMesh())
2738   Возвращает true
2740 Иначе
2742   Объявляет — int32 LightMapWidth = 0;
2743   Объявляет — int32 LightMapHeight = 0;
2744   Вызывает GetLightMapResolution(LightMapWidth, LightMapHeight)
2746   Возвращает Super::HasValidSettingsForStaticLighting(bOverlookInvalidComponents) && GetStaticMesh() && UsesTextureLightmaps(LightMapWidth, LightMapHeight)
```

<a id="sym-1323441"></a>

## UStaticMeshComponent::UsesTextureLightmaps

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2752 · function

```
bool UStaticMeshComponent::UsesTextureLightmaps(int32 InWidth,int32 InHeight) const
```

AST · строки 2752–2759

```
2754 Возвращает ( (HasLightmapTextureCoordinates()) && (InWidth > 0) && (InHeight > 0) )
```

<a id="sym-1323442"></a>

## UStaticMeshComponent::HasLightmapTextureCoordinates

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2761 · function

```
bool UStaticMeshComponent::HasLightmapTextureCoordinates() const
```

AST · строки 2761–2775

```
2763 Объявляет — const UStaticMesh* Mesh = GetStaticMesh();
2764 Если (Mesh != nullptr && Mesh->GetLightMapCoordinateIndex() >= 0 && Mesh->GetRenderData() != nullptr && Mesh->GetRenderData()->LODResources.Num() > 0)
2769   Объявляет — int32 MeshMinLOD = Mesh->GetMinLODIdx();
2770   Записывает в MeshMinLOD значение FMath::Min(MeshMinLOD, Mesh->GetRenderData()->LODResources.Num() - 1)
2772   Возвращает ((uint32)Mesh->GetLightMapCoordinateIndex() < Mesh->GetRenderData()->LODResources[MeshMinLOD].VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords())
2774 Возвращает false
```

<a id="sym-1323443"></a>

## UStaticMeshComponent::GetTextureLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2777 · function

```
void UStaticMeshComponent::GetTextureLightAndShadowMapMemoryUsage(int32 InWidth,int32 InHeight,int32 & OutLightMapMemoryUsage,int32 & OutShadowMapMemoryUsage) const
```

AST · строки 2777–2794

```
2780 Объявляет — const float MIP_FACTOR = 1.33f;
2781 Записывает в OutShadowMapMemoryUsage значение FMath::TruncToInt(MIP_FACTOR * InWidth * InHeight)
2783 Объявляет — UWorld* World = GetWorld();
2784 Объявляет — ERHIFeatureLevel::Type FeatureLevel = World ? World->GetFeatureLevel() : GMaxRHIFeatureLevel;
2786 Если (AllowHighQualityLightmaps(FeatureLevel))
2788   Записывает в OutLightMapMemoryUsage значение FMath::TruncToInt(NUM_HQ_LIGHTMAP_COEF * MIP_FACTOR * InWidth * InHeight)
2790 Иначе
2792   Записывает в OutLightMapMemoryUsage значение FMath::TruncToInt(NUM_LQ_LIGHTMAP_COEF * MIP_FACTOR * InWidth * InHeight / 2)
```

<a id="sym-1323444"></a>

## UStaticMeshComponent::GetLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2797 · function

```
void UStaticMeshComponent::GetLightAndShadowMapMemoryUsage(int32 & LightMapMemoryUsage,int32 & ShadowMapMemoryUsage) const
```

AST · строки 2797–2817

```
2800 Записывает в ShadowMapMemoryUsage значение 0
2801 Записывает в LightMapMemoryUsage значение 0
2804 Объявляет — int32 LightMapWidth = 0;
2805 Объявляет — int32 LightMapHeight = 0;
2806 Вызывает GetLightMapResolution(LightMapWidth, LightMapHeight)
2809 Если (HasStaticLighting() && GetStaticMesh())
2812   Если (UsesTextureLightmaps(LightMapWidth, LightMapHeight) == true)
2814     Вызывает GetTextureLightAndShadowMapMemoryUsage(LightMapWidth, LightMapHeight, LightMapMemoryUsage, ShadowMapMemoryUsage)
```

<a id="sym-1323445"></a>

## UStaticMeshComponent::GetEstimatedLightAndShadowMapMemoryUsage

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2820 · function

```
bool UStaticMeshComponent::GetEstimatedLightAndShadowMapMemoryUsage(int32 & TextureLightMapMemoryUsage,int32 & TextureShadowMapMemoryUsage,int32 & VertexLightMapMemoryUsage,int32 & VertexShadowMapMemoryUsage,int32 & StaticLightingResolution,bool & bIsUsingTextureMapping,bool & bHasLightmapTexCoords) const
```

AST · строки 2820–2856

```
2825 Записывает в TextureLightMapMemoryUsage значение 0
2826 Записывает в TextureShadowMapMemoryUsage значение 0
2827 Записывает в VertexLightMapMemoryUsage значение 0
2828 Записывает в VertexShadowMapMemoryUsage значение 0
2829 Записывает в bIsUsingTextureMapping значение false
2830 Записывает в bHasLightmapTexCoords значение false
2833 Объявляет — int32 LightMapWidth = 0;
2834 Объявляет — int32 LightMapHeight = 0;
2835 Вызывает GetEstimatedLightMapResolution(LightMapWidth, LightMapHeight)
2836 Записывает в StaticLightingResolution значение LightMapWidth
2838 Объявляет — int32 TrueLightMapWidth = 0;
2839 Объявляет — int32 TrueLightMapHeight = 0;
2840 Вызывает GetLightMapResolution(TrueLightMapWidth, TrueLightMapHeight)
2843 Если (HasStaticLighting() && GetStaticMesh())
2846   Записывает в bHasLightmapTexCoords значение HasLightmapTextureCoordinates()
2848   Записывает в bIsUsingTextureMapping значение UsesTextureLightmaps(TrueLightMapWidth, TrueLightMapHeight)
2850   Вызывает GetTextureLightAndShadowMapMemoryUsage(LightMapWidth, LightMapHeight, TextureLightMapMemoryUsage, TextureShadowMapMemoryUsage)
2852   Возвращает true
2855 Возвращает false
```

<a id="sym-1323446"></a>

## UStaticMeshComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2858 · function

```
int32 UStaticMeshComponent::GetNumMaterials() const
```

AST · строки 2858–2870

```
2862 Если (GetStaticMesh())
2864   Возвращает GetStaticMesh()->GetStaticMaterials().Num()
2866 Иначе
2868   Возвращает 0
```

<a id="sym-1323447"></a>

## UStaticMeshComponent::GetMaterialIndex

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2872 · function

```
int32 UStaticMeshComponent::GetMaterialIndex(FName MaterialSlotName) const
```

AST · строки 2872–2875

```
2874 Возвращает GetStaticMesh() ? GetStaticMesh()->GetMaterialIndex(MaterialSlotName) : -1
```

<a id="sym-1323448"></a>

## UStaticMeshComponent::GetMaterialSlotNames

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2877 · function

```
TArray<FName> UStaticMeshComponent::GetMaterialSlotNames() const
```

AST · строки 2877–2889

```
2879 Объявляет — TArray<FName> MaterialNames;
2880 Если (UStaticMesh* Mesh = GetStaticMesh())
2882   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < Mesh->GetStaticMaterials().Num(); ++MaterialIndex)
2884     Объявляет — const FStaticMaterial &StaticMaterial = Mesh->GetStaticMaterials()[MaterialIndex];
2885     Вызывает MaterialNames.Add(StaticMaterial.MaterialSlotName)
2888 Возвращает MaterialNames
```

<a id="sym-1323449"></a>

## UStaticMeshComponent::IsMaterialSlotNameValid

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2891 · function

```
bool UStaticMeshComponent::IsMaterialSlotNameValid(FName MaterialSlotName) const
```

AST · строки 2891–2894

```
2893 Возвращает GetMaterialIndex(MaterialSlotName) >= 0
```

<a id="sym-1323450"></a>

## UStaticMeshComponent::GetMaterial

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2896 · function

```
UMaterialInterface * UStaticMeshComponent::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit) const
```

Возвращает результат FStaticMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex, bDoingNaniteMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2896–2899

```
2898 Возвращает FStaticMeshComponentHelper::GetMaterial(*this, MaterialIndex, bDoingNaniteMaterialAudit)
```

<a id="sym-1323451"></a>

## UStaticMeshComponent::GetMaterial

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2901 · function

```
UMaterialInterface * UStaticMeshComponent::GetMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2901–2904

```
2903 Возвращает GetMaterial(MaterialIndex, false)
```

<a id="sym-1323452"></a>

## UStaticMeshComponent::GetNaniteAuditMaterial

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2906 · function

```
UMaterialInterface * UStaticMeshComponent::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2906–2909

```
2908 Возвращает GetMaterial(MaterialIndex, true)
```

<a id="sym-1323453"></a>

## UStaticMeshComponent::GetEditorMaterial

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2912 · function

```
UMaterialInterface * UStaticMeshComponent::GetEditorMaterial(int32 MaterialIndex) const
```

AST · строки 2912–2925

```
2916 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && OverrideMaterials[MaterialIndex])
2918   Возвращает OverrideMaterials[MaterialIndex]
2920 Иначе
2920   Если (GetStaticMesh())
2922     Возвращает GetStaticMesh()->GetMaterial(MaterialIndex)
2924 Возвращает nullptr
```

<a id="sym-1323454"></a>

## UStaticMeshComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2928 · function

```
void UStaticMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление FStaticMeshComponentHelper::GetUsedMaterials с аргументами *this, OutMaterials, bGetDebugMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 2928–2931

```
2930 Вызывает FStaticMeshComponentHelper::GetUsedMaterials(*this, OutMaterials, bGetDebugMaterials)
```

<a id="sym-1323455"></a>

## UStaticMeshComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2934 · function

```
bool UStaticMeshComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

AST · строки 2934–2958

```
2936 Если (OverrideMaterials.IsValidIndex(ElementIndex))
2938   Записывает в OutOwner значение this
2939   Записывает в OutPropertyPath значение FString::Printf(TEXT("%s[%d]"), GET_MEMBER_NAME_STRING_CHECKED(UMeshComponent, OverrideMaterials), ElementIndex)
2940   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(UMeshComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMeshComponent, OverrideMaterials))))
2942     Записывает в OutProperty значение ArrayProperty->Inner
2945   Возвращает true
2948 Если (GetStaticMesh())
2950   Записывает в OutOwner значение GetStaticMesh()
2951   Записывает в OutPropertyPath значение FString::Printf(TEXT("%s[%d].%s"), *UStaticMesh::GetStaticMaterialsName().ToString(), ElementIndex, GET_MEMBER_NAME_STRING_CHECKED(FStaticMaterial, MaterialInterface))
2952   Записывает в OutProperty значение FStaticMaterial::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FStaticMaterial, MaterialInterface))
2954   Возвращает true
2957 Возвращает false
```

<a id="sym-1323456"></a>

## UStaticMeshComponent::GetBlueprintCreatedComponentIndex

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2961 · function

```
int32 UStaticMeshComponent::GetBlueprintCreatedComponentIndex() const
```

AST · строки 2961–2975

```
2963 Объявляет — int32 ComponentIndex = 0;
2964 Перебор — for (const UActorComponent* Component : GetOwner()->BlueprintCreatedComponents)
2966   Если (Component == this)
2968     Возвращает ComponentIndex
2971   Операция — ComponentIndex++
2974 Возвращает INDEX_NONE
```

<a id="sym-1323457"></a>

## UStaticMeshComponent::GetComponentInstanceData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2977 · function

```
TStructOnScope<FActorComponentInstanceData> UStaticMeshComponent::GetComponentInstanceData() const
```

AST · строки 2977–2981

```
2979 Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData = MakeStructOnScope<FActorComponentInstanceData, FStaticMeshComponentInstanceData>(this);
2980 Возвращает InstanceData
```

<a id="sym-1323458"></a>

## UStaticMeshComponent::ApplyComponentInstanceData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 2983 · function

```
void UStaticMeshComponent::ApplyComponentInstanceData(FStaticMeshComponentInstanceData * StaticMeshInstanceData)
```

AST · строки 2983–3035

```
2985 Вызывает check(StaticMeshInstanceData)
2990 Если (GetStaticMesh() != StaticMeshInstanceData->StaticMesh)
2992   Завершает вызов без значения
2995 Объявляет — const int32 NumLODLightMaps = StaticMeshInstanceData->CachedStaticLighting.Num()/2;
2997 Если (HasStaticLighting() && NumLODLightMaps > 0)
3000   Если (StaticMeshInstanceData->GetComponentTransform().Equals(GetComponentTransform(), 1.e-3f))
3002     Вызывает SetLODDataCount(NumLODLightMaps, NumLODLightMaps)
3004     Цикл — for (int32 i = 0; i < NumLODLightMaps; ++i)
3006       Записывает в LODData[i].OriginalMapBuildDataId значение StaticMeshInstanceData->CachedStaticLighting[(i*2)]
3007       Записывает в LODData[i].MapBuildDataId значение StaticMeshInstanceData->CachedStaticLighting[(i*2)+1]
3010   Иначе
3013     Если (IsStaticLightingAllowed())
3015       Вызывает UE_ASSET_LOG(LogStaticMesh, Warning, this, TEXT("Cached component instance data transform did not match!  Discarding cached lighting data which will cause lighting to be unbuilt.\n%s\nCurrent: %s Cached: %s"), *GetPathName(), *GetComponentTransform().ToString(), *StaticMeshInstanceData->GetComponentTransform().ToString())
3024 Если (bSupportMeshPainting && bEnableVertexColorMeshPainting)
3026   Объявляет — FComponentReregisterContext ReregisterStaticMesh(this);
3027   Вызывает StaticMeshInstanceData->ApplyVertexColorData(this)
3031 Записывает в StreamingTextureData значение StaticMeshInstanceData->StreamingTextureData
3032 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3033   Записывает в MaterialStreamingRelativeBoxes значение StaticMeshInstanceData->MaterialStreamingRelativeBoxes
```

<a id="sym-1323459"></a>

## UStaticMeshComponent::IsHLODRelevant

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3037 · function

```
bool UStaticMeshComponent::IsHLODRelevant() const
```

AST · строки 3037–3067

```
3039 Если (!CanBeHLODRelevant(this))
3041   Возвращает false
3044 Если (!GetStaticMesh())
3046   Возвращает false
3049 Если (!IsVisible())
3051   Возвращает false
3054 Если (Mobility == EComponentMobility::Movable)
3056   Возвращает false
3059 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3060   Если (!bEnableAutoLODGeneration)
3062     Возвращает false
3066 Возвращает true
```

<a id="sym-1323460"></a>

## UStaticMeshComponent::ComputeHLODHash

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3070 · function

```
void UStaticMeshComponent::ComputeHLODHash(FHLODHashBuilder & HashBuilder) const
```

AST · строки 3070–3097

```
3072 Вызывает Super::ComputeHLODHash(HashBuilder)
3074 Если (ForcedLodModel > 0)
3076   Вызывает HashBuilder.HashField(ForcedLodModel, GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, ForcedLodModel))
3079 Объявляет — int32 Width, Height;
3080 Если (GetLightMapResolution(Width, Height))
3082   Вызывает HashBuilder.HashField(FIntVector2(Width, Height), TEXT("LightMapResolution"))
3085 Перебор — for (const FStaticMeshComponentLODInfo& LODInfo : LODData)
3087   Если (LODInfo.OverrideVertexColors)
3089     Объявляет — FArchiveCrc32 Ar;
3090     Вызывает Ar.Serialize((uint8*)LODInfo.OverrideVertexColors->GetVertexData(), LODInfo.OverrideVertexColors->GetNumVertices() * LODInfo.OverrideVertexColors->GetStride())
3091     Вызывает HashBuilder.HashField(Ar.GetCrc(), TEXT("OverrideVertexColors"))
3096 Операция — HashBuilder << GetStaticMesh().Get()
```

<a id="sym-1323461"></a>

## UStaticMeshComponent::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3100 · function

```
bool UStaticMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

Возвращает результат FStaticMeshComponentHelper::DoCustomNavigableGeometryExport с аргументами *this, GeomExport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3100–3103

```
3102 Возвращает FStaticMeshComponentHelper::DoCustomNavigableGeometryExport(*this, GeomExport)
```

<a id="sym-1323462"></a>

## UStaticMeshComponent::GetMaterialFromCollisionFaceIndex

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3105 · function

```
UMaterialInterface * UStaticMeshComponent::GetMaterialFromCollisionFaceIndex(int32 FaceIndex,int32 & SectionIndex) const
```

AST · строки 3105–3143

```
3107 Объявляет — UMaterialInterface* Result = nullptr;
3108 Записывает в SectionIndex значение 0
3110 Объявляет — UStaticMesh* Mesh = GetStaticMesh();
3111 Если (Mesh && Mesh->GetRenderData() && FaceIndex >= 0)
3114   Объявляет — int32 LODIndex = Mesh->LODForCollision;
3115   Объявляет — FStaticMeshRenderData* RenderData = Mesh->GetRenderData();
3116   Если (RenderData->LODResources.IsValidIndex(LODIndex))
3118     Объявляет — const FStaticMeshLODResources& LODResource = RenderData->LODResources[LODIndex];
3121     Объявляет — int32 TotalFaceCount = 0;
3122     Цикл — for (int32 SectionIdx = 0; SectionIdx < LODResource.Sections.Num(); SectionIdx++)
3124       Объявляет — const FStaticMeshSection& Section = LODResource.Sections[SectionIdx];
3126       Если (Section.bEnableCollision)
3128         Обновляет TotalFaceCount операцией += с Section.NumTriangles
3130         Если (FaceIndex < TotalFaceCount)
3133           Записывает в Result значение GetMaterial(Section.MaterialIndex)
3134           Записывает в SectionIndex значение SectionIdx
3135           Выходит из ближайшего цикла или switch — break;
3142 Возвращает Result
```

<a id="sym-1323463"></a>

## UStaticMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3146 · function

```
void UStaticMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && Callback,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn)
```

AST · строки 3146–3157

```
3148 Если (UStaticMesh* Mesh = GetStaticMesh())
3150   Если (LODIdx < 0)
3152     Записывает в LODIdx значение Mesh->GetMinLODIdx(true)
3154   Вызывает Mesh->RegisterMipLevelChangeCallback(GetPrimitiveComponentInterface(), LODIdx, TimeoutSecs, bOnStreamIn, MoveTemp(Callback))
3155   Записывает в bMipLevelCallbackRegistered значение true
```

<a id="sym-1323464"></a>

## UStaticMeshComponent::RegisterLODStreamingCallback

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3159 · function

```
void UStaticMeshComponent::RegisterLODStreamingCallback(FLODStreamingCallback && CallbackStreamingStart,FLODStreamingCallback && CallbackStreamingDone,float TimeoutStartSecs,float TimeoutDoneSecs)
```

AST · строки 3159–3166

```
3161 Если (UStaticMesh* Mesh = GetStaticMesh())
3163   Вызывает Mesh->RegisterMipLevelChangeCallback(GetPrimitiveComponentInterface(), TimeoutStartSecs, MoveTemp(CallbackStreamingStart), TimeoutDoneSecs, MoveTemp(CallbackStreamingDone))
3164   Записывает в bMipLevelCallbackRegistered значение true
```

<a id="sym-1323465"></a>

## UStaticMeshComponent::PrestreamMeshLODs

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3168 · function

```
bool UStaticMeshComponent::PrestreamMeshLODs(float Seconds)
```

AST · строки 3168–3178

```
3170 Если (UStaticMesh* Mesh = GetStaticMesh())
3172   Объявляет — static IConsoleVariable* CVarAllowFastForceResident = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Streaming.AllowFastForceResident"));
3173   Записывает в Mesh->bIgnoreStreamingMipBias значение CVarAllowFastForceResident && CVarAllowFastForceResident->GetInt()
3174   Вызывает Mesh->SetForceMipLevelsToBeResident(Seconds)
3175   Возвращает IStreamingManager::Get().GetRenderAssetStreamingManager().FastForceFullyResident(Mesh)
3177 Возвращает false
```

<a id="sym-1323466"></a>

## UStaticMeshComponent::GetMeshPaintTexture

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3180 · function

```
UTexture * UStaticMeshComponent::GetMeshPaintTexture() const
```

AST · строки 3180–3187

```
3182 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3183   Возвращает MeshPaintTexture
3184   Ветка препроцессора — #else
3185     Возвращает MeshPaintTextureCooked
```

<a id="sym-1323467"></a>

## UStaticMeshComponent::SetMeshPaintTexture

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3189 · function

```
void UStaticMeshComponent::SetMeshPaintTexture(UTexture * InTexture)
```

AST · строки 3189–3200

```
3191 Если (GetMeshPaintTexture() != InTexture)
3193   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3194     Записывает в MeshPaintTexture значение InTexture
3195     Ветка препроцессора — #else
3196       Записывает в MeshPaintTextureCooked значение InTexture
3198   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323468"></a>

## UStaticMeshComponent::SetMeshPaintTextureOverride

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3202 · function

```
void UStaticMeshComponent::SetMeshPaintTextureOverride(UTexture * OverrideTexture)
```

AST · строки 3202–3209

```
3204 Если (MeshPaintTextureOverride != OverrideTexture)
3206   Записывает в MeshPaintTextureOverride значение OverrideTexture
3207   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323469"></a>

## UStaticMeshComponent::GetMeshPaintTextureCoordinateIndex

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3211 · function

```
int32 UStaticMeshComponent::GetMeshPaintTextureCoordinateIndex() const
```

AST · строки 3211–3223

```
3213 Объявляет — const int32 NumTexCoords = StaticMesh ? StaticMesh->GetNumTexCoords(0) : 0;
3214 Если (bOverrideMeshPaintTextureCoordinateIndex)
3216   Возвращает FMath::Clamp(OverriddenMeshPaintTextureCoordinateIndex, 0, NumTexCoords - 1)
3218 Если (StaticMesh != nullptr)
3220   Возвращает FMath::Clamp(StaticMesh->MeshPaintTextureCoordinateIndex, 0, NumTexCoords - 1)
3222 Возвращает 0
```

<a id="sym-1323470"></a>

## UStaticMeshComponent::GetMeshPaintTextureResolution

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3225 · function

```
int32 UStaticMeshComponent::GetMeshPaintTextureResolution() const
```

AST · строки 3225–3244

```
3227 Объявляет — int32 TextureResolution = 0;
3228 Если (bOverrideMeshPaintTextureResolution)
3230   Записывает в TextureResolution значение OverriddenMeshPaintTextureResolution
3232 Иначе
3232   Если (StaticMesh != nullptr)
3234     Записывает в TextureResolution значение StaticMesh->MeshPaintTextureResolution
3237 Если (TextureResolution > 0)
3239   Возвращает MeshPaintVirtualTexture::GetAlignedTextureSize(TextureResolution)
3242 Объявляет — const int32 NumVertices = StaticMesh != nullptr ? StaticMesh->GetNumVertices(0) : 0;
3243 Возвращает MeshPaintVirtualTexture::GetDefaultTextureSize(NumVertices)
```

<a id="sym-1323471"></a>

## UStaticMeshComponent::CanMeshPaintVertexColors

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3246 · function

```
bool UStaticMeshComponent::CanMeshPaintVertexColors() const
```

AST · строки 3246–3258

```
3248 Если (!bSupportMeshPainting || !bEnableVertexColorMeshPainting)
3250   Возвращает false
3252 Если (ShouldCreateNaniteProxy())
3255   Возвращает false
3257 Возвращает true
```

<a id="sym-1323472"></a>

## UStaticMeshComponent::CanMeshPaintTextureColors

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3260 · function

```
bool UStaticMeshComponent::CanMeshPaintTextureColors() const
```

AST · строки 3260–3278

```
3262 Если (!bSupportMeshPainting || !bEnableTextureColorMeshPainting)
3264   Возвращает false
3266 Если (StaticMesh == nullptr || !StaticMesh->CanMeshPaintTextureColors())
3268   Возвращает false
3270 Если (FSceneInterface* Scene = GetScene())
3272   Если (!MeshPaintVirtualTexture::IsSupported(Scene->GetShaderPlatform()))
3274     Возвращает false
3277 Возвращает true
```

<a id="sym-1323473"></a>

## UStaticMeshComponent::IsNavigationRelevant

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3280 · function

```
bool UStaticMeshComponent::IsNavigationRelevant() const
```

Возвращает результат FStaticMeshComponentHelper::IsNavigationRelevant с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3280–3283

```
3282 Возвращает FStaticMeshComponentHelper::IsNavigationRelevant(*this)
```

<a id="sym-1323474"></a>

## UStaticMeshComponent::GetNavigationBounds

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3285 · function

```
FBox UStaticMeshComponent::GetNavigationBounds() const
```

Возвращает результат FStaticMeshComponentHelper::GetNavigationBounds с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3285–3288

```
3287 Возвращает FStaticMeshComponentHelper::GetNavigationBounds(*this)
```

<a id="sym-1323475"></a>

## UStaticMeshComponent::GetNavigationData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3290 · function

```
void UStaticMeshComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

Передаёт управление FStaticMeshComponentHelper::GetNavigationData с аргументами *this, Data. Сам вызов записан как отдельная инструкция.

AST · строки 3290–3293

```
3292 Вызывает FStaticMeshComponentHelper::GetNavigationData(*this, Data)
```

<a id="sym-1323476"></a>

## UStaticMeshComponent::ShouldExportAsObstacle

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3295 · function

```
bool UStaticMeshComponent::ShouldExportAsObstacle(const UNavCollisionBase & InNavCollision) const
```

AST · строки 3295–3298

```
3297 Возвращает bOverrideNavigationExport ? bForceNavigationObstacle : InNavCollision.IsDynamicObstacle()
```

<a id="sym-1323477"></a>

## UStaticMeshComponent::IsShown

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3300 · function

```
bool UStaticMeshComponent::IsShown(const FEngineShowFlags & ShowFlags) const
```

AST · строки 3300–3303

```
3302 Возвращает ShowFlags.StaticMeshes
```

<a id="sym-1323478"></a>

## UStaticMeshComponent::UpdateBounds

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3310 · function

```
void UStaticMeshComponent::UpdateBounds()
```

AST · строки 3310–3315

```
3312 Вызывает NotifyIfStaticMeshChanged()
3314 Вызывает Super::UpdateBounds()
```

<a id="sym-1323479"></a>

## UStaticMeshComponent::PreStaticMeshCompilation

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3317 · function

```
void UStaticMeshComponent::PreStaticMeshCompilation()
```

Передаёт управление FNavigationSystem::UnregisterComponent с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 3317–3320

```
3319 Вызывает FNavigationSystem::UnregisterComponent(*this)
```

<a id="sym-1323480"></a>

## UStaticMeshComponent::PostStaticMeshCompilation

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3322 · function

```
void UStaticMeshComponent::PostStaticMeshCompilation()
```

AST · строки 3322–3356

```
3326 Если (bRegistering)
3328   Завершает вызов без значения
3331 Вызывает CachePaintedDataIfNecessary()
3333 Вызывает FixupOverrideColorsIfNecessary(true)
3335 Вызывает PrecachePSOs()
3337 Вызывает UpdateCollisionFromStaticMesh()
3339 Вызывает RecreatePhysicsState()
3341 Если (IsRegistered())
3343   Вызывает FNavigationSystem::UpdateComponentData(*this)
3345   Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(this)
3346   Если (HasValidSettingsForStaticLighting(false))
3348     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.Broadcast(this)
3351   Если (ShouldCreateRenderState())
3353     Вызывает RecreateRenderState_Concurrent()
```

<a id="sym-1323481"></a>

## ComponentIsTouchingSelectionHelpers::GetRenderLOD

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3361 · function

```
const FStaticMeshLODResources * ComponentIsTouchingSelectionHelpers::GetRenderLOD(const UStaticMesh & StaticMesh)
```

AST · строки 3361–3367

```
3365 Объявляет — const int32 MinLODIdx = StaticMesh.GetMinLODIdx();
3366 Возвращает StaticMesh.GetRenderData()->GetCurrentFirstLOD(MinLODIdx)
```

<a id="sym-1323482"></a>

## ComponentIsTouchingSelectionHelpers::CheckSectionBounds

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3376 · function

```
ECheckSectionBoundsResult ComponentIsTouchingSelectionHelpers::CheckSectionBounds(const FStaticMeshSection & Section,const FIndexArrayView & Indices,const FPositionVertexBuffer & Vertices,const bool bMustEncompassEntireComponent)
```

AST · строки 3376–3396

```
3381 Если (Section.NumTriangles == 0)
3383   Возвращает ECheckSectionBoundsResult::InvalidContinue
3388 Если (static_cast<int32>(Section.FirstIndex + Section.NumTriangles * 3) > Indices.Num() || Section.MaxVertexIndex >= Vertices.GetNumVertices())
3392   Возвращает bMustEncompassEntireComponent ? ECheckSectionBoundsResult::InvalidFail : ECheckSectionBoundsResult::InvalidContinue
3395 Возвращает ECheckSectionBoundsResult::Valid
```

<a id="sym-1323483"></a>

## UStaticMeshComponent::OnMeshRebuild

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3401 · function

```
void UStaticMeshComponent::OnMeshRebuild(bool bRenderDataChanged)
```

AST · строки 3401–3420

```
3403 Если (bRenderDataChanged)
3407   Вызывает FixupOverrideColorsIfNecessary(true)
3408   Вызывает InvalidateLightingCache()
3410 Иначе
3414   Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentUnregistered.Broadcast(this)
3415   Если (HasValidSettingsForStaticLighting(false))
3417     Вызывает FStaticLightingSystemInterface::OnPrimitiveComponentRegistered.Broadcast(this)
```

<a id="sym-1323484"></a>

## UStaticMeshComponent::ComponentIsTouchingSelectionBox

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3422 · function

```
bool UStaticMeshComponent::ComponentIsTouchingSelectionBox(const FBox & InSelBBox,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST · строки 3422–3497

```
3424 Если (!bConsiderOnlyBSP && GetStaticMesh() != nullptr && GetStaticMesh()->HasValidRenderData())
3427   Если (Super::ComponentIsTouchingSelectionBox(InSelBBox, bConsiderOnlyBSP, true))
3429     Возвращает true
3433   Если (Super::ComponentIsTouchingSelectionBox(InSelBBox, bConsiderOnlyBSP, false))
3435     Объявляет — TArray<FVector> TriVertices;
3436     Вызывает TriVertices.SetNumUninitialized(3)
3438     Объявляет — const FStaticMeshLODResources* LOD = ComponentIsTouchingSelectionHelpers::GetRenderLOD(*GetStaticMesh());
3439     Если (!LOD)
3441       Возвращает false
3444     Объявляет — const FIndexArrayView Indices = LOD->IndexBuffer.GetArrayView();
3445     Объявляет — const FPositionVertexBuffer& Vertices = LOD->VertexBuffers.PositionVertexBuffer;
3447     Перебор — for (const FStaticMeshSection& Section : LOD->Sections)
3449       Выбор ветви — switch (ComponentIsTouchingSelectionHelpers::CheckSectionBounds(Section, Indices, Vertices, bMustEncompassEntireComponent))
3451         Ветка ComponentIsTouchingSelectionHelpers::ECheckSectionBoundsResult::Valid
3453           Выходит из ближайшего цикла или switch — break;
3454         Ветка ComponentIsTouchingSelectionHelpers::ECheckSectionBoundsResult::InvalidContinue
3456           Переходит к следующей итерации — continue;
3457         Ветка ComponentIsTouchingSelectionHelpers::ECheckSectionBoundsResult::InvalidFail
3459           Возвращает false
3463       Объявляет — const int32 SectionIndicesEnd = static_cast<int32>(Section.FirstIndex + Section.NumTriangles * 3);
3464       Цикл — for (int32 TriFirstVertexIndex = Section.FirstIndex; TriFirstVertexIndex < SectionIndicesEnd; TriFirstVertexIndex += 3)
3466         Цикл — for (int32 i = 0; i < 3; i++)
3468           Объявляет — const int32 VertexIndex = Indices[TriFirstVertexIndex + i];
3469           Объявляет — const FVector LocalPosition(Vertices.VertexPosition(VertexIndex));
3470           Записывает в TriVertices[i] значение GetComponentTransform().TransformPosition(LocalPosition)
3474         Объявляет — const FSeparatingAxisPointCheck ThePointCheck(TriVertices, InSelBBox.GetCenter(), InSelBBox.GetExtent(), false);
3476         Если (!bMustEncompassEntireComponent && ThePointCheck.bHit)
3479           Возвращает true
3481         Если (bMustEncompassEntireComponent && !ThePointCheck.bHit)
3484           Возвращает false
3492     Возвращает bMustEncompassEntireComponent
3496 Возвращает false
```

<a id="sym-1323485"></a>

## UStaticMeshComponent::ComponentIsTouchingSelectionFrustum

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3499 · function

```
bool UStaticMeshComponent::ComponentIsTouchingSelectionFrustum(const FConvexVolume & InFrustum,const bool bConsiderOnlyBSP,const bool bMustEncompassEntireComponent) const
```

AST · строки 3499–3574

```
3501 Если (!bConsiderOnlyBSP && GetStaticMesh() && GetStaticMesh()->HasValidRenderData())
3504   Объявляет — bool bIsFullyContained = false;
3505   Если (InFrustum.IntersectBox(Bounds.Origin, Bounds.BoxExtent, bIsFullyContained))
3508     Если (bIsFullyContained)
3510       Возвращает true
3513     Объявляет — const FStaticMeshLODResources* LOD = ComponentIsTouchingSelectionHelpers::GetRenderLOD(*GetStaticMesh());
3514     Если (!LOD)
3516       Возвращает false
3519     Объявляет — const FIndexArrayView Indices = LOD->IndexBuffer.GetArrayView();
3520     Объявляет — const FPositionVertexBuffer& Vertices = LOD->VertexBuffers.PositionVertexBuffer;
3522     Объявляет — const FTransform& TransformToWorld = GetComponentTransform();
3523     Перебор — for (const FStaticMeshSection& Section : LOD->Sections)
3525       Выбор ветви — switch (ComponentIsTouchingSelectionHelpers::CheckSectionBounds(Section, Indices, Vertices, bMustEncompassEntireComponent))
3527         Ветка ComponentIsTouchingSelectionHelpers::ECheckSectionBoundsResult::Valid
3529           Выходит из ближайшего цикла или switch — break;
3530         Ветка ComponentIsTouchingSelectionHelpers::ECheckSectionBoundsResult::InvalidContinue
3532           Переходит к следующей итерации — continue;
3533         Ветка ComponentIsTouchingSelectionHelpers::ECheckSectionBoundsResult::InvalidFail
3535           Возвращает false
3539       Объявляет — const int32 SectionIndicesEnd = static_cast<int32>(Section.FirstIndex + Section.NumTriangles * 3);
3540       Цикл — for (int32 TriFirstVertexIndex = Section.FirstIndex; TriFirstVertexIndex < SectionIndicesEnd; TriFirstVertexIndex += 3)
3542         Объявляет — FVector PointA(Vertices.VertexPosition(Indices[TriFirstVertexIndex]));
3543         Объявляет — FVector PointB(Vertices.VertexPosition(Indices[TriFirstVertexIndex + 1]));
3544         Объявляет — FVector PointC(Vertices.VertexPosition(Indices[TriFirstVertexIndex + 2]));
3546         Записывает в PointA значение TransformToWorld.TransformPosition(PointA)
3547         Записывает в PointB значение TransformToWorld.TransformPosition(PointB)
3548         Записывает в PointC значение TransformToWorld.TransformPosition(PointC)
3550         Объявляет — bool bFullyContained = false;
3551         Объявляет — bool bIntersect = InFrustum.IntersectTriangle(PointA, PointB, PointC, bFullyContained);
3553         Если (!bMustEncompassEntireComponent && bIntersect)
3556           Возвращает true
3558         Если (bMustEncompassEntireComponent && !bFullyContained)
3561           Возвращает false
3569     Возвращает bMustEncompassEntireComponent
3573 Возвращает false
```

<a id="sym-1323486"></a>

## GetMapDataIdForLOD

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3579 · function

```
FGuid GetMapDataIdForLOD(const FGuid & LOD0Guid,uint32 LodIndex)
```

AST · строки 3579–3591

```
3581 Объявляет — FString GuidBaseString = LOD0Guid.ToString(EGuidFormats::Digits);
3582 Обновляет GuidBaseString операцией += с TEXT("LOD_") + FString::FromInt(LodIndex)
3584 Объявляет — FSHA1 Sha;
3585 Вызывает Sha.Update((uint8*)*GuidBaseString, GuidBaseString.Len() * sizeof(TCHAR))
3586 Вызывает Sha.Final()
3588 Объявляет — uint32 Hash[5];
3589 Вызывает Sha.GetHash((uint8*)Hash)
3590 Возвращает FGuid(Hash[0] ^ Hash[4], Hash[1], Hash[2], Hash[3])
```

<a id="sym-1323487"></a>

## UStaticMeshComponent::UpdateStaticLightingData

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3593 · function

```
void UStaticMeshComponent::UpdateStaticLightingData()
```

AST · строки 3593–3610

```
3595 Объявляет — static const auto AllowStaticLightingVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowStaticLighting"));
3596 Объявляет — const bool bAllowStaticLighting = (!AllowStaticLightingVar || AllowStaticLightingVar->GetValueOnGameThread() != 0);
3598 Если (!bAllowStaticLighting)
3599   Завершает вызов без значения
3601 Если (HasStaticLighting() && StaticMesh && (LODData.Num() != StaticMesh->GetNumLODs()))
3603   Вызывает SetLODDataCount(StaticMesh->GetNumLODs(), LODData.Num())
3606 Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); LODIndex++)
3608   Вызывает LODData[LODIndex].CreateMapBuildDataId(LODIndex)
```

<a id="sym-1323488"></a>

## UStaticMeshComponent::UpdateMapBuildDataId

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3612 · function

```
void UStaticMeshComponent::UpdateMapBuildDataId()
```

AST · строки 3612–3631

```
3614 Если (GetOwner())
3617   Если (LODData.Num() && LODData[0].OriginalMapBuildDataId.IsValid())
3619     Объявляет — FGuid ActorInstanceGuid = FActorInstanceGuid::GetActorInstanceGuid(*GetOwner());
3622     Записывает в LODData[0].MapBuildDataId значение FGuid::Combine(LODData[0].OriginalMapBuildDataId, ActorInstanceGuid)
3624     Цикл — for (int i = 1; i < LODData.Num(); i++)
3626       Записывает в LODData[i].OriginalMapBuildDataId значение GetMapDataIdForLOD(LODData[0].OriginalMapBuildDataId, i)
3627       Записывает в LODData[i].MapBuildDataId значение FGuid::Combine(LODData[i].OriginalMapBuildDataId, ActorInstanceGuid)
```

<a id="sym-1323489"></a>

## FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3638 · function

```
FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo()
```

AST · строки 3638–3644

```
3639 Инициализирует — : LegacyMapBuildData(NULL) , OverrideVertexColors(NULL) , OwningComponent(NULL)
3642 Пустое тело функции.
```

<a id="sym-1323490"></a>

## FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3646 · function

```
FStaticMeshComponentLODInfo::FStaticMeshComponentLODInfo(UStaticMeshComponent * InOwningComponent)
```

AST · строки 3646–3654

```
3647 Инициализирует — : LegacyMapBuildData(NULL) , OverrideVertexColors(NULL) , OwningComponent(InOwningComponent)
3650 Пустое тело функции.
```

<a id="sym-1323491"></a>

## FStaticMeshComponentLODInfo::CreateMapBuildDataId

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3656 · function

```
bool FStaticMeshComponentLODInfo::CreateMapBuildDataId(int32 LodIndex)
```

AST · строки 3656–3687

```
3658 Объявляет — bool bReturnVal = false;
3660 Если (!OriginalMapBuildDataId.IsValid())
3662   Если (LodIndex == 0 || OwningComponent == nullptr)
3664     Записывает в OriginalMapBuildDataId значение FGuid::NewGuid()
3665     Ветка препроцессора — #if WITH_EDITOR
3666       Записывает в bMapBuildDataChanged значение true
3669   Иначе
3671     Записывает в OriginalMapBuildDataId значение GetMapDataIdForLOD(OwningComponent->LODData[0].OriginalMapBuildDataId, LodIndex)
3672     Ветка препроцессора — #if WITH_EDITOR
3673       Записывает в bMapBuildDataChanged значение true
3677   Записывает в bReturnVal значение true
3680 Если (!MapBuildDataId.IsValid() && OwningComponent)
3682   Вызывает OwningComponent->UpdateMapBuildDataId()
3683   Записывает в bReturnVal значение true
3686 Возвращает bReturnVal
```

<a id="sym-1323492"></a>

## FStaticMeshComponentLODInfo::~FStaticMeshComponentLODInfo

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3690 · function

```
FStaticMeshComponentLODInfo::~FStaticMeshComponentLODInfo()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3690–3696

```
3695 Вызывает CleanUp()
```

<a id="sym-1323493"></a>

## FStaticMeshComponentLODInfo::CleanUp

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3698 · function

```
void FStaticMeshComponentLODInfo::CleanUp()
```

AST · строки 3698–3718

```
3700 Если (OverrideVertexColors)
3702   Вызывает DEC_DWORD_STAT_BY( STAT_InstVertexColorMemory, OverrideVertexColors->GetAllocatedSize() )
3705 Объявляет — FColorVertexBuffer* LocalOverrideVertexColors = OverrideVertexColors;
3706 Записывает в OverrideVertexColors значение nullptr
3707 Вызывает PaintedVertices.Empty()
3709 Если (LocalOverrideVertexColors != nullptr)
3711   Вызывает ENQUEUE_RENDER_COMMAND(FStaticMeshComponentLODInfoCleanUp)( [LocalOverrideVertexColors](FRHICommandList&) { LocalOverrideVertexColors->ReleaseResource(); delete LocalOverrideVertexColors; })
```

<a id="sym-1323494"></a>

## FStaticMeshComponentLODInfo::CleanUp::__anonac5df3750302

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3713 · function

```
FStaticMeshComponentLODInfo::CleanUp::__anonac5df3750302(FRHICommandList&)
```

Лямбда AST · строки 3713–3716

```
3712 Захват лямбды — [LocalOverrideVertexColors]
3714 Вызывает LocalOverrideVertexColors->ReleaseResource()
3715 Операция — delete LocalOverrideVertexColors
```

<a id="sym-1323495"></a>

## FStaticMeshComponentLODInfo::BeginReleaseOverrideVertexColors

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3720 · function

```
void FStaticMeshComponentLODInfo::BeginReleaseOverrideVertexColors()
```

AST · строки 3720–3727

```
3722 Если (OverrideVertexColors)
3725   Вызывает BeginReleaseResource(OverrideVertexColors)
```

<a id="sym-1323496"></a>

## FStaticMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3729 · function

```
void FStaticMeshComponentLODInfo::ReleaseOverrideVertexColorsAndBlock()
```

AST · строки 3729–3738

```
3731 Если (OverrideVertexColors)
3734   Вызывает CleanUp()
3736   Вызывает FlushRenderingCommands()
```

<a id="sym-1323497"></a>

## FStaticMeshComponentLODInfo::ExportText

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3740 · function

```
void FStaticMeshComponentLODInfo::ExportText(FString & ValueStr)
```

AST · строки 3740–3764

```
3742 Обновляет ValueStr операцией += с FString::Printf(TEXT("PaintedVertices(%d)="), PaintedVertices.Num())
3745 Вызывает ValueStr.Reserve(ValueStr.Len() + PaintedVertices.Num() * 125)
3748 Цикл — for(int32 i = 0; i < PaintedVertices.Num(); ++i)
3750   Объявляет — FPaintedVertex& Vert = PaintedVertices[i];
3752   Обновляет ValueStr операцией += с FString::Printf(TEXT("((Position=(X=%.6f,Y=%.6f,Z=%.6f),"), Vert.Position.X, Vert.Position.Y, Vert.Position.Z)
3753   Обновляет ValueStr операцией += с FString::Printf(TEXT("(Normal=(X=%f,Y=%f,Z=%f,W=%f),"), Vert.Normal.X, Vert.Normal.Y, Vert.Normal.Z, Vert.Normal.W)
3754   Обновляет ValueStr операцией += с FString::Printf(TEXT("(Color=(B=%d,G=%d,R=%d,A=%d))"), Vert.Color.B, Vert.Color.G, Vert.Color.R, Vert.Color.A)
3757   Если ((i + 1) != PaintedVertices.Num())
3759     Обновляет ValueStr операцией += с TEXT(",")
3763 Обновляет ValueStr операцией += с TEXT(" ")
```

<a id="sym-1323498"></a>

## FStaticMeshComponentLODInfo::ImportText

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3766 · function

```
void FStaticMeshComponentLODInfo::ImportText(const TCHAR ** SourceText)
```

AST · строки 3766–3817

```
3768 Объявляет — FString TmpStr;
3769 Объявляет — int32 VertCount;
3770 Если (FParse::Value(*SourceText, TEXT("PaintedVertices("), VertCount))
3772   Записывает в TmpStr значение FString::Printf(TEXT("%d"), VertCount)
3773   Обновляет *SourceText операцией += с TmpStr.Len() + 18
3775   Объявляет — FString SourceTextStr = *SourceText;
3776   Объявляет — TArray<FString> Tokens;
3777   Объявляет — int32 TokenIdx = 0;
3778   Объявляет — bool bValidInput = true;
3781   Вызывает SourceTextStr.ParseIntoArray(Tokens, TEXT(","), false)
3784   Вызывает check(Tokens.Num() * 11 >= VertCount)
3786   Вызывает PaintedVertices.AddUninitialized(VertCount)
3788   Цикл — for (int32 Idx = 0; Idx < VertCount; ++Idx)
3791     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("X="), PaintedVertices[Idx].Position.X)
3792     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("Y="), PaintedVertices[Idx].Position.Y)
3793     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("Z="), PaintedVertices[Idx].Position.Z)
3795     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("X="), PaintedVertices[Idx].Normal.X)
3796     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("Y="), PaintedVertices[Idx].Normal.Y)
3797     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("Z="), PaintedVertices[Idx].Normal.Z)
3798     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("W="), PaintedVertices[Idx].Normal.W)
3800     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("B="), PaintedVertices[Idx].Color.B)
3801     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("G="), PaintedVertices[Idx].Color.G)
3802     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("R="), PaintedVertices[Idx].Color.R)
3803     Обновляет bValidInput операцией &= с FParse::Value(*Tokens[TokenIdx++], TEXT("A="), PaintedVertices[Idx].Color.A)
3806     Вызывает check(bValidInput)
3810   Объявляет — int32 LODDataStrLen = 0;
3811   Цикл — for (int32 Idx = 0; Idx < TokenIdx - 1; ++Idx)
3813     Обновляет LODDataStrLen операцией += с Tokens[Idx].Len() + 1
3815   Обновляет *SourceText операцией += с LODDataStrLen
```

<a id="sym-1323499"></a>

## operator <<

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3827 · function

```
FArchive & operator <<(FArchive & Ar,FStaticMeshComponentLODInfo & I)
```

Границы Ctags · строки 3827–3946

```
3829 Объявляет — const uint8 OverrideColorsStripFlag = 1;
3830 Объявляет — bool bStrippedOverrideColors = false;
3831 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3832   Если ( Ar.IsCooking() )
3835     Объявляет — int32 LODIndex = 0;
3836     Цикл — for( ; LODIndex < I.OwningComponent->LODData.Num() && &I != &I.OwningComponent->LODData[ LODIndex ]; LODIndex++ )
3838     Вызывает check( LODIndex < I.OwningComponent->LODData.Num() )
3840     Записывает в bStrippedOverrideColors значение true
3842     Если (I.OverrideVertexColors && I.OwningComponent->GetStaticMesh() && I.OwningComponent->GetStaticMesh()->GetRenderData() && I.OwningComponent->GetStaticMesh()->GetRenderData()->LODResources.IsValidIndex(LODIndex))
3847       Объявляет — const FStaticMeshLODResources& StaticMeshLODResources = I.OwningComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
3848       Объявляет — const int32 StaticMeshVertexBufferCount = StaticMeshLODResources.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices();
3849       Если (StaticMeshVertexBufferCount == I.OverrideVertexColors->GetNumVertices())
3851         Записывает в bStrippedOverrideColors значение false
3853       Иначе
3853         Если (StaticMeshVertexBufferCount == 0)
3857           Если (I.OwningComponent->GetStaticMesh()->GetPackage()->HasAllPackagesFlags(PKG_Cooked))
3860             Объявляет — uint32 MaxMaxVertexIndex = 0;
3861             Объявляет — const FStaticMeshSectionArray& SectionsList = StaticMeshLODResources.Sections;
3862             Перебор — for (const FStaticMeshSection& Section : SectionsList)
3864               Записывает в MaxMaxVertexIndex значение FMath::Max<uint32>(Section.MaxVertexIndex, MaxMaxVertexIndex)
3867             Операция — ++MaxMaxVertexIndex
3869             Если (I.OverrideVertexColors->GetNumVertices() == MaxMaxVertexIndex)
3871               Записывает в bStrippedOverrideColors значение false
3878 Объявляет — FStripDataFlags StripFlags( Ar, bStrippedOverrideColors ? OverrideColorsStripFlag : 0 );
3880 Если ( !StripFlags.IsAudioVisualDataStripped() )
3882   Если (Ar.IsLoading() && Ar.CustomVer(FRenderingObjectVersion::GUID) < FRenderingObjectVersion::MapBuildDataSeparatePackage)
3884     Записывает в I.OriginalMapBuildDataId значение FGuid::NewGuid()
3885     Записывает в I.LegacyMapBuildData значение new FMeshMapBuildData()
3886     Операция — Ar << I.LegacyMapBuildData->LightMap
3887     Операция — Ar << I.LegacyMapBuildData->ShadowMap
3889   Иначе
3893     Если (Ar.IsCooking() || Ar.IsLoadingFromCookedPackage())
3895       Операция — Ar << I.MapBuildDataId
3897     Операция — Ar << I.OriginalMapBuildDataId
3901 Если ( !StripFlags.IsClassDataStripped( OverrideColorsStripFlag ) )
3905   Объявляет — uint8 bLoadVertexColorData = (I.OverrideVertexColors != nullptr && I.OverrideVertexColors->GetNumVertices() > 0 && I.OverrideVertexColors->GetStride() > 0);
3906   Операция — Ar << bLoadVertexColorData
3908   Если (bLoadVertexColorData)
3910     Если (Ar.IsLoading())
3912       Вызывает check(!I.OverrideVertexColors)
3913       Записывает в I.OverrideVertexColors значение new FColorVertexBuffer
3917     Объявляет — const bool bNeedsCPUAccess = !Ar.IsLoading() || GIsEditor || IsRunningCommandlet() || (GKeepKeepOverrideVertexColorsOnCPU != 0);
3918     Вызывает check(I.OverrideVertexColors != nullptr)
3919     Вызывает I.OverrideVertexColors->Serialize(Ar, bNeedsCPUAccess)
3921     Если (Ar.IsLoading())
3924       Если (I.OverrideVertexColors->GetNumVertices() <= 0 || I.OverrideVertexColors->GetStride() <= 0)
3926         Вызывает UE_LOGF(LogStaticMesh, Log, "Loading a staticmesh component that is flag with override vertex color buffer, but the buffer is empty after loading(serializing) it. Resave the map to fix the component override vertex color data.")
3928         Операция — delete I.OverrideVertexColors
3929         Записывает в I.OverrideVertexColors значение nullptr
3931       Иначе
3933         Вызывает BeginInitResource(I.OverrideVertexColors)
3940 Если (!StripFlags.IsEditorDataStripped() && !(Ar.IsFilterEditorOnly() && Ar.IsCountingMemory()) && !Ar.IsObjectReferenceCollector())
3942   Операция — Ar << I.PaintedVertices
3945 Возвращает Ar
```

<a id="sym-1323500"></a>

## UStaticMeshComponent::GetPrimitiveStats

Source/Runtime/Engine/Private/Components/StaticMeshComponent.cpp, строка 3948 · function

```
void UStaticMeshComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

AST · строки 3948–3972

```
3950 Если (StaticMesh && StaticMesh->GetRenderData())
3952   Объявляет — const FStaticMeshLODResourcesArray& LODResources = StaticMesh->GetRenderData()->LODResources;
3953   Вызывает PrimitiveStats.LODStats.Reserve(LODResources.Num())
3954   Объявляет — int32 LOD = 0;
3955   Перебор — for (const FStaticMeshLODResources& LODResource : LODResources)
3957     Объявляет — FPrimitiveLODStats& LODStats = PrimitiveStats.LODStats.EmplaceAt_GetRef(LOD, LOD);
3958     Записывает в LODStats.Sections значение LODResource.Sections.Num()
3959     Записывает в LODStats.bIsOptionalLOD значение LODResource.bIsOptionalLOD
3960     Записывает в LODStats.bIsAvailable значение LODResource.bBuffersInlined || LODResource.StreamingBulkData.DoesExist()
3961     Объявляет — FResourceSizeEx ResourceSize;
3962     Вызывает LODResource.GetResourceSizeEx(ResourceSize)
3963     Записывает в LODStats.TotalResourceSize значение ResourceSize.GetTotalMemoryBytes()
3964     Перебор — for (const auto& Section : LODResource.Sections)
3966       Вызывает LODStats.MaterialIndices.Add(Section.MaterialIndex)
3967       Обновляет LODStats.Triangles операцией += с Section.NumTriangles
3969     Операция — LOD++
```

<a id="sym-1323501"></a>

## DrawStereoLayerQuad

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 23 · function

```
void DrawStereoLayerQuad(FPrimitiveDrawInterface * PDI,const FVector & Center,const FVector & XAxis,const FVector & YAxis,FColor Color,float Width,float Height,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

AST · строки 23–73

```
34 Объявляет — FVector XOffset = XAxis * Width * 0.5f;
35 Объявляет — FVector YOffset = YAxis * Height * 0.5f;
38 Объявляет — FVector Positions[4] = { Center - XOffset - YOffset, Center + XOffset - YOffset, Center + XOffset + YOffset, Center - XOffset + YOffset };
46 Объявляет — FVector2f UVs[4] = { FVector2f(0.0f,0.0f), FVector2f(0.0f,1.0f), FVector2f(1.0f,1.0f), FVector2f(1.0f,0.0f), };
54 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
56 Объявляет — int32 VertexIndices[4];
57 Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; VertexIndex++)
59   Записывает в VertexIndices[VertexIndex] значение MeshBuilder.AddVertex( (FVector3f)Positions[VertexIndex], UVs[VertexIndex], FVector3f(1.0f, 0.0f, 0.0f), FVector3f(0.0f, 1.0f, 0.0f), FVector3f(0.0f, 0.0f, 1.0f), Color )
69 Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[1])
70 Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[3], VertexIndices[2])
72 Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialRenderProxy, DepthPriority, false)
```

<a id="sym-1323502"></a>

## UStereoLayerComponent::UStereoLayerComponent

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 76 · function

```
UStereoLayerComponent::UStereoLayerComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 76–98

```
77 Инициализирует — : Super(ObjectInitializer) , bLiveTexture(false) , bSupportsDepth(false) , bNoAlphaChannel(false) , Texture(nullptr) , LeftTexture(nullptr) , bQuadPreserveTextureRatio(false) , QuadSize(FVector2D(100.0f, 100.0f)) , UVRect(FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))) , StereoLayerType(SLT_FaceLocked) , Priority(0) , LayerId(IStereoLayers::FLayerDesc::INVALID_LAYER_ID) , bIsDirty(true) , bTextureNeedsUpdate(false) , LastTransform(FTransform::Identity) , bLastVisible(false)
94 Записывает в PrimaryComponentTick.bCanEverTick значение true
95 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
```

<a id="sym-1323503"></a>

## UStereoLayerComponent::EndPlay

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 100 · function

```
void UStereoLayerComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 100–108

```
102 Вызывает Super::EndPlay(EndPlayReason)
104 Если (EndPlayReason == EEndPlayReason::EndPlayInEditor || EndPlayReason == EEndPlayReason::Quit)
106   Вызывает FStereoLayerAdditionalFlagsManager::Destroy()
```

<a id="sym-1323504"></a>

## UStereoLayerComponent::OnUnregister

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 110 · function

```
void UStereoLayerComponent::OnUnregister()
```

AST · строки 110–120

```
112 Вызывает Super::OnUnregister()
114 Объявляет — IStereoLayers* StereoLayers;
115 Если (LayerId && GEngine->StereoRenderingDevice.IsValid() && (StereoLayers = GEngine->StereoRenderingDevice->GetStereoLayers()) != nullptr)
117   Вызывает StereoLayers->DestroyLayer(LayerId)
118   Записывает в LayerId значение IStereoLayers::FLayerDesc::INVALID_LAYER_ID
```

<a id="sym-1323505"></a>

## UStereoLayerComponent::PostLoad

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 122 · function

```
void UStereoLayerComponent::PostLoad()
```

AST · строки 122–129

```
124 Вызывает Super::PostLoad()
125 Если (Shape == nullptr)
127   Записывает в Shape значение NewObject<UStereoLayerShapeQuad>(this, NAME_None, RF_Public)
```

<a id="sym-1323506"></a>

## UStereoLayerComponent::TickComponent

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 131 · function

```
void UStereoLayerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 131–238

```
133 Вызывает Super::TickComponent( DeltaTime, TickType, ThisTickFunction )
135 Объявляет — IStereoLayers* StereoLayers;
136 Если (!GEngine->StereoRenderingDevice.IsValid() || (StereoLayers = GEngine->StereoRenderingDevice->GetStereoLayers()) == nullptr)
138   Завершает вызов без значения
141 Объявляет — FTransform Transform;
142 Если (StereoLayerType == SLT_WorldLocked)
144   Записывает в Transform значение GetComponentTransform()
146 Иначе
148   Записывает в Transform значение GetRelativeTransform()
152 Если (!bIsDirty && (bLastVisible != GetVisibleFlag() || FMemory::Memcmp(&LastTransform, &Transform, sizeof(Transform)) != 0))
154   Записывает в bIsDirty значение true
157 Объявляет — bool bCurrVisible = GetVisibleFlag();
158 Если ((!Texture || !Texture->GetResource()) && LayerRequiresTexture())
160   Записывает в bCurrVisible значение false
163 Если (bIsDirty)
165   Объявляет — IStereoLayers::FLayerDesc LayerDesc;
166   Записывает в LayerDesc.Priority значение Priority
167   Записывает в LayerDesc.QuadSize значение QuadSize
168   Записывает в LayerDesc.UVRect значение UVRect
169   Записывает в LayerDesc.Transform значение Transform
171   Если (Texture)
173     Вызывает Texture->SetForceMipLevelsToBeResident(30.0f)
174     Записывает в LayerDesc.TextureObj значение Texture
175     Обновляет LayerDesc.Flags операцией |= с (Texture->GetMaterialType() == MCT_TextureExternal) ? IStereoLayers::LAYER_FLAG_TEX_EXTERNAL : 0
177   Если (LeftTexture)
179     Вызывает LeftTexture->SetForceMipLevelsToBeResident(30.0f)
180     Записывает в LayerDesc.LeftTextureObj значение LeftTexture
183   Обновляет LayerDesc.Flags операцией |= с (bLiveTexture) ? IStereoLayers::LAYER_FLAG_TEX_CONTINUOUS_UPDATE : 0
184   Обновляет LayerDesc.Flags операцией |= с (bNoAlphaChannel) ? IStereoLayers::LAYER_FLAG_TEX_NO_ALPHA_CHANNEL : 0
185   Обновляет LayerDesc.Flags операцией |= с (bQuadPreserveTextureRatio) ? IStereoLayers::LAYER_FLAG_QUAD_PRESERVE_TEX_RATIO : 0
186   Обновляет LayerDesc.Flags операцией |= с (bSupportsDepth) ? IStereoLayers::LAYER_FLAG_SUPPORT_DEPTH : 0
187   Обновляет LayerDesc.Flags операцией |= с (!bCurrVisible) ? IStereoLayers::LAYER_FLAG_HIDDEN : 0
189   Объявляет — TSharedPtr<FStereoLayerAdditionalFlagsManager> FlagsManager = FStereoLayerAdditionalFlagsManager::Get();
190   Перебор — for (FName& Flag : AdditionalFlags)
192     Обновляет LayerDesc.Flags операцией |= с FlagsManager->GetFlagValue(Flag)
195   Выбор ветви — switch (StereoLayerType)
197     Ветка SLT_WorldLocked
198       Записывает в LayerDesc.PositionType значение IStereoLayers::WorldLocked
199       Выходит из ближайшего цикла или switch — break;
200     Ветка SLT_TrackerLocked
201       Записывает в LayerDesc.PositionType значение IStereoLayers::TrackerLocked
202       Выходит из ближайшего цикла или switch — break;
203     Ветка SLT_FaceLocked
204       Записывает в LayerDesc.PositionType значение IStereoLayers::FaceLocked
205       Выходит из ближайшего цикла или switch — break;
209   Если (Shape == nullptr)
211     Записывает в Shape значение NewObject<UStereoLayerShapeQuad>(this, NAME_None, RF_Public)
213   Вызывает Shape->ApplyShape(LayerDesc)
215   Ветка препроцессора — #if WITH_EDITOR
216     Записывает в LayerDesc.Name значение GetOuter()->GetName() + TEXT('_') + GetName()
219   Если (LayerId)
221     Вызывает StereoLayers->SetLayerDesc(LayerId, LayerDesc)
223   Иначе
225     Записывает в LayerId значение StereoLayers->CreateLayer(LayerDesc)
228   Записывает в LastTransform значение Transform
229   Записывает в bLastVisible значение bCurrVisible
230   Записывает в bIsDirty значение false
233 Если (bTextureNeedsUpdate && LayerId)
235   Вызывает StereoLayers->MarkTextureForUpdate(LayerId)
236   Записывает в bTextureNeedsUpdate значение false
```

<a id="sym-1323507"></a>

## UStereoLayerComponent::SetTexture

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 240 · function

```
void UStereoLayerComponent::SetTexture(UTexture * InTexture)
```

AST · строки 240–249

```
242 Если (Texture == InTexture)
244   Завершает вызов без значения
247 Записывает в Texture значение InTexture
248 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323508"></a>

## UStereoLayerComponent::SetLeftTexture

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 251 · function

```
void UStereoLayerComponent::SetLeftTexture(UTexture * InTexture)
```

AST · строки 251–260

```
253 Если (LeftTexture == InTexture)
255   Завершает вызов без значения
258 Записывает в LeftTexture значение InTexture
259 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323509"></a>

## UStereoLayerComponent::SetQuadSize

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 262 · function

```
void UStereoLayerComponent::SetQuadSize(FVector2D InQuadSize)
```

AST · строки 262–271

```
264 Если (QuadSize == InQuadSize)
266   Завершает вызов без значения
269 Записывает в QuadSize значение InQuadSize
270 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323510"></a>

## UStereoLayerComponent::SetUVRect

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 273 · function

```
void UStereoLayerComponent::SetUVRect(FBox2D InUVRect)
```

AST · строки 273–282

```
275 Если (UVRect == InUVRect)
277   Завершает вызов без значения
280 Записывает в UVRect значение InUVRect
281 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323511"></a>

## UStereoLayerComponent::SetEquirectProps

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 284 · function

```
void UStereoLayerComponent::SetEquirectProps(FEquirectProps InEquirectProps)
```

AST · строки 284–290

```
286 Если (Shape->IsA<UStereoLayerShapeEquirect>())
288   Вызывает Cast<UStereoLayerShapeEquirect>(Shape)->SetEquirectProps(InEquirectProps)
```

<a id="sym-1323512"></a>

## UStereoLayerShapeEquirect::SetEquirectProps

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 292 · function

```
void UStereoLayerShapeEquirect::SetEquirectProps(FEquirectProps InEquirectProps)
```

AST · строки 292–307

```
294 Если (InEquirectProps == *this)
296   Завершает вызов без значения
298 Записывает в LeftUVRect значение InEquirectProps.LeftUVRect
299 Записывает в RightUVRect значение InEquirectProps.RightUVRect
300 Записывает в LeftScale значение InEquirectProps.LeftScale
301 Записывает в RightScale значение InEquirectProps.RightScale
302 Записывает в LeftBias значение InEquirectProps.LeftBias
303 Записывает в RightBias значение InEquirectProps.RightBias
304 Записывает в Radius значение InEquirectProps.Radius
306 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323513"></a>

## UStereoLayerComponent::SetPriority

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 309 · function

```
void UStereoLayerComponent::SetPriority(int32 InPriority)
```

AST · строки 309–318

```
311 Если (Priority == InPriority)
313   Завершает вызов без значения
316 Записывает в Priority значение InPriority
317 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323514"></a>

## UStereoLayerShapeCylinder::SetRadius

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 320 · function

```
void UStereoLayerShapeCylinder::SetRadius(float InRadius)
```

AST · строки 320–329

```
322 Если (Radius == InRadius)
324   Завершает вызов без значения
327 Записывает в Radius значение InRadius
328 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323515"></a>

## UStereoLayerShapeCylinder::SetOverlayArc

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 331 · function

```
void UStereoLayerShapeCylinder::SetOverlayArc(float InOverlayArc)
```

AST · строки 331–340

```
333 Если (OverlayArc == InOverlayArc)
335   Завершает вызов без значения
338 Записывает в OverlayArc значение InOverlayArc
339 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323516"></a>

## UStereoLayerShapeCylinder::SetHeight

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 342 · function

```
void UStereoLayerShapeCylinder::SetHeight(int InHeight)
```

AST · строки 342–351

```
344 Если (Height == InHeight)
346   Завершает вызов без значения
349 Записывает в Height значение InHeight
350 Вызывает MarkStereoLayerDirty()
```

<a id="sym-1323517"></a>

## UStereoLayerComponent::MarkTextureForUpdate

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 353 · function

```
void UStereoLayerComponent::MarkTextureForUpdate()
```

Выполняет присваивание bTextureNeedsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 353–356

```
355 Записывает в bTextureNeedsUpdate значение true
```

<a id="sym-1323518"></a>

## UStereoLayerComponent::MarkStereoLayerDirty

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 358 · function

```
void UStereoLayerComponent::MarkStereoLayerDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в bIsDirty значение true
```

<a id="sym-1323519"></a>

## UStereoLayerShape::MarkStereoLayerDirty

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 363 · function

```
void UStereoLayerShape::MarkStereoLayerDirty()
```

AST · строки 363–367

```
365 Вызывает check(GetOuter()->IsA<UStereoLayerComponent>())
366 Вызывает Cast<UStereoLayerComponent>(GetOuter())->MarkStereoLayerDirty()
```

<a id="sym-1323520"></a>

## UStereoLayerShapeCylinder::ApplyShape

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 369 · function

```
void UStereoLayerShapeCylinder::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

AST · строки 369–372

```
371 Вызывает LayerDesc.SetShape<FCylinderLayer>(Radius, OverlayArc, Height)
```

<a id="sym-1323521"></a>

## UStereoLayerShapeCubemap::ApplyShape

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 374 · function

```
void UStereoLayerShapeCubemap::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

AST · строки 374–377

```
376 Вызывает LayerDesc.SetShape<FCubemapLayer>()
```

<a id="sym-1323522"></a>

## UStereoLayerShapeEquirect::ApplyShape

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 379 · function

```
void UStereoLayerShapeEquirect::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

AST · строки 379–382

```
381 Вызывает LayerDesc.SetShape<FEquirectLayer>(LeftUVRect, RightUVRect, LeftScale, RightScale, LeftBias, RightBias, Radius)
```

<a id="sym-1323523"></a>

## UStereoLayerShapeQuad::ApplyShape

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 384 · function

```
void UStereoLayerShapeQuad::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

AST · строки 384–387

```
386 Вызывает LayerDesc.SetShape<FQuadLayer>()
```

<a id="sym-1323524"></a>

## UStereoLayerShape::ApplyShape

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 389 · function

```
void UStereoLayerShape::ApplyShape(IStereoLayers::FLayerDesc & LayerDesc)
```

AST · строки 389–391

```
390 Пустое тело функции.
```

<a id="sym-1323525"></a>

## UStereoLayerShape::DrawShapeVisualization

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 394 · function

```
void UStereoLayerShape::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

AST · строки 394–396

```
395 Пустое тело функции.
```

<a id="sym-1323526"></a>

## UStereoLayerShapeQuad::DrawShapeVisualization

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 398 · function

```
void UStereoLayerShapeQuad::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

AST · строки 398–436

```
400 Если (!ensure(GEngine) || !ensure(GEngine->EmissiveMeshMaterial))
402   Завершает вызов без значения
405 Объявляет — FLinearColor YellowColor = FColor(231, 239, 0, 255);
406 Вызывает check(GetOuter()->IsA<UStereoLayerComponent>())
408 Объявляет — auto StereoLayerComp = Cast<UStereoLayerComponent>(GetOuter());
409 Объявляет — const FVector2D QuadSize = StereoLayerComp->GetQuadSize() / 2.0f;
410 Объявляет — const FBox QuadBox(FVector(0.0f, -QuadSize.X, -QuadSize.Y), FVector(0.0f, QuadSize.X, QuadSize.Y));
412 Вызывает DrawWireBox(PDI, StereoLayerComp->GetComponentTransform().ToMatrixWithScale(), QuadBox, YellowColor, 0)
414 Если (!DebugTextureMaterial)
416   Записывает в DebugTextureMaterial значение DuplicateObject<UMaterial>(GEngine->EmissiveMeshMaterial, this)
417   Записывает в DebugTextureMaterial->TwoSided значение false
418   Вызывает DebugTextureMaterial->PostEditChange()
419   Вызывает DebugTextureMaterial->SetTextureParameterValueEditorOnly(NAME_LinearColor, StereoLayerComp->GetTexture())
421   Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
422   Объявляет — TArray<FGuid> OutParameterIds;
423   Вызывает DebugTextureMaterial->GetAllTextureParameterInfo(OutParameterInfo, OutParameterIds)
426 Вызывает DrawStereoLayerQuad( PDI, StereoLayerComp->GetComponentTransform().GetLocation(), FVector(0, 0, 1), FVector(0, 1, 0), YellowColor.ToFColor(true), StereoLayerComp->GetQuadSize().X, StereoLayerComp->GetQuadSize().Y, DebugTextureMaterial->GetRenderProxy(), 0)
```

<a id="sym-1323527"></a>

## UStereoLayerShapeCylinder::DrawShapeVisualization

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 438 · function

```
void UStereoLayerShapeCylinder::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

AST · строки 438–461

```
440 Объявляет — FLinearColor YellowColor = FColor(231, 239, 0, 255);
441 Вызывает check(GetOuter()->IsA<UStereoLayerComponent>())
443 Объявляет — auto StereoLayerComp = Cast<UStereoLayerComponent>(GetOuter());
444 Объявляет — float ArcAngle = OverlayArc * 180 / (Radius * UE_PI);
446 Объявляет — FVector X = StereoLayerComp->GetComponentTransform().GetUnitAxis(EAxis::Type::X);
447 Объявляет — FVector Y = StereoLayerComp->GetComponentTransform().GetUnitAxis(EAxis::Type::Y);
448 Объявляет — FVector Base = StereoLayerComp->GetComponentTransform().GetLocation();
449 Объявляет — FVector HalfHeight = FVector(0, 0, Height / 2);
451 Объявляет — FVector LeftVertex = Base + Radius * (FMath::Cos(ArcAngle / 2 * (UE_PI / 180.0f)) * X + FMath::Sin(ArcAngle / 2 * (UE_PI / 180.0f)) * Y);
452 Объявляет — FVector RightVertex = Base + Radius * (FMath::Cos(-ArcAngle / 2 * (UE_PI / 180.0f)) * X + FMath::Sin(-ArcAngle / 2 * (UE_PI / 180.0f)) * Y);
454 Вызывает DrawArc(PDI, Base + HalfHeight, X, Y, -ArcAngle / 2, ArcAngle / 2, Radius, 10, YellowColor, 0)
456 Вызывает DrawArc(PDI, Base - HalfHeight, X, Y, -ArcAngle / 2, ArcAngle / 2, Radius, 10, YellowColor, 0)
458 Вызывает PDI->DrawLine(LeftVertex - HalfHeight, LeftVertex + HalfHeight, YellowColor, 0)
460 Вызывает PDI->DrawLine(RightVertex - HalfHeight, RightVertex + HalfHeight, YellowColor, 0)
```

<a id="sym-1323528"></a>

## UStereoLayerShapeEquirect::DrawShapeVisualization

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 463 · function

```
void UStereoLayerShapeEquirect::DrawShapeVisualization(const class FSceneView * View,class FPrimitiveDrawInterface * PDI)
```

AST · строки 463–471

```
465 Объявляет — FLinearColor YellowColor = FColor(231, 239, 0, 255);
466 Вызывает check(GetOuter()->IsA<UStereoLayerComponent>())
468 Объявляет — auto StereoLayerComp = Cast<UStereoLayerComponent>(GetOuter());
470 Вызывает DrawWireSphere(PDI, StereoLayerComp->GetComponentTransform().GetTranslation(), YellowColor, (double) Radius, 32, 0)
```

<a id="sym-1323529"></a>

## FEquirectProps::operator ==

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 475 · function

```
bool FEquirectProps::operator ==(const class UStereoLayerShapeEquirect & Other) const
```

AST · строки 475–478

```
477 Возвращает (LeftUVRect == Other.LeftUVRect) && (RightUVRect == Other.RightUVRect) && (LeftScale == Other.LeftScale) && (RightScale == Other.RightScale) && (LeftBias == Other.LeftBias) && (RightBias == Other.RightBias) && (Radius == Other.Radius)
```

<a id="sym-1323530"></a>

## FEquirectProps::operator ==

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 480 · function

```
bool FEquirectProps::operator ==(const FEquirectProps & Other) const
```

AST · строки 480–483

```
482 Возвращает (LeftUVRect == Other.LeftUVRect) && (RightUVRect == Other.RightUVRect) && (LeftScale == Other.LeftScale) && (RightScale == Other.RightScale) && (LeftBias == Other.LeftBias) && (RightBias == Other.RightBias) && (Radius == Other.Radius)
```

<a id="sym-1323531"></a>

## UEditorFlagCollector::GetFlagNames

Source/Runtime/Engine/Private/Components/StereoLayerComponent.cpp, строка 485 · function

```
TArray<FName> UEditorFlagCollector::GetFlagNames()
```

AST · строки 485–490

```
487 Объявляет — TSet<FName> UniqueFlags;
488 Вызывает FStereoLayerAdditionalFlagsManager::CollectFlags(UniqueFlags)
489 Возвращает UniqueFlags.Array()
```

<a id="sym-1323532"></a>

## ATextRenderActor::ATextRenderActor

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 37 · function

```
ATextRenderActor::ATextRenderActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–67

```
38 Инициализирует — : Super(ObjectInitializer)
40 Записывает в TextRender значение CreateDefaultSubobject<UTextRenderComponent>(TEXT("NewTextRenderComponent"))
41 Записывает в RootComponent значение TextRender
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
46   Если (!IsRunningCommandlet() && (SpriteComponent != nullptr))
49     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> TextRenderTexture; FConstructorStatics() : TextRenderTexture(TEXT("/Engine/EditorResources/S_TextRenderActorIcon")) { } }
57     Объявляет — static FConstructorStatics ConstructorStatics;
59     Записывает в SpriteComponent->Sprite значение ConstructorStatics.TextRenderTexture.Get()
60     Вызывает SpriteComponent->SetRelativeScale3D_Direct(FVector(0.5f, 0.5f, 0.5f))
61     Вызывает SpriteComponent->SetupAttachment(TextRender)
62     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
63     Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
64     Записывает в SpriteComponent->bReceivesDecals значение false
```

<a id="sym-1323533"></a>

## ATextRenderActor::ATextRenderActor::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 52 · function

```
ATextRenderActor::ATextRenderActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 52–55

```
53 Инициализирует — : TextRenderTexture(TEXT("/Engine/EditorResources/S_TextRenderActorIcon"))
54 Пустое тело функции.
```

<a id="sym-1323534"></a>

## FTextIterator::FTextIterator

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 77 · function

```
FTextIterator::FTextIterator(const TCHAR * InSourceString)
```

AST · строки 77–82

```
78 Инициализирует — : SourceString(InSourceString) , CurrentPosition(InSourceString)
81 Вызывает check(InSourceString)
```

<a id="sym-1323535"></a>

## FTextIterator::NextLine

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 84 · function

```
bool FTextIterator::NextLine()
```

AST · строки 84–88

```
86 Вызывает check(CurrentPosition)
87 Возвращает (CurrentPosition[0] != '\0')
```

<a id="sym-1323536"></a>

## FTextIterator::NextCharacterInLine

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 90 · function

```
bool FTextIterator::NextCharacterInLine(TCHAR & Ch)
```

AST · строки 90–115

```
92 Объявляет — bool bRet = false;
93 Вызывает check(CurrentPosition)
95 Если (CurrentPosition[0] == '\0')
99 Иначе
99   Если (CurrentPosition[0] == '<' && CurrentPosition[1] == 'b' && CurrentPosition[2] == 'r' && CurrentPosition[3] == '>')
101     Обновляет CurrentPosition операцией += с 4
103   Иначе
103     Если (CurrentPosition[0] == '\n')
105       Операция — ++CurrentPosition
107     Иначе
109       Записывает в Ch значение *CurrentPosition
110       Операция — CurrentPosition++
111       Записывает в bRet значение true
114 Возвращает bRet
```

<a id="sym-1323537"></a>

## FTextIterator::Peek

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 117 · function

```
bool FTextIterator::Peek(TCHAR & Ch)
```

AST · строки 117–129

```
119 Вызывает check(CurrentPosition)
120 Если ( CurrentPosition[0] =='\0' || (CurrentPosition[0] == '<' && CurrentPosition[1] == 'b' && CurrentPosition[2] == 'r' && CurrentPosition[3] == '>') || (CurrentPosition[0] == '\n') )
122   Возвращает false
124 Иначе
126   Записывает в Ch значение CurrentPosition[0]
127   Возвращает true
```

<a id="sym-1323538"></a>

## ComputeTextSize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 136 · function

```
FVector2D ComputeTextSize(FTextIterator It,class UFont * Font,float XScale,float YScale,float HorizSpacingAdjust,float VertSpacingAdjust)
```

AST · строки 136–201

```
139 Объявляет — FVector2D Ret(0.f, 0.f);
141 Если (!Font)
143   Возвращает Ret
146 Объявляет — const float CharIncrement = ( (float)Font->Kerning + HorizSpacingAdjust ) * XScale;
148 Объявляет — float LineX = 0.f;
150 Объявляет — TCHAR Ch = 0;
151 Цикл с условием — while (It.NextCharacterInLine(Ch))
153   Записывает в Ch значение Font->RemapChar(Ch)
155   Если (!Font->Characters.IsValidIndex(Ch))
157     Переходит к следующей итерации — continue;
160   Объявляет — FFontCharacter& Char = Font->Characters[Ch];
162   Если (!Font->Textures.IsValidIndex(Char.TextureIndex))
164     Переходит к следующей итерации — continue;
167   Объявляет — UTexture2D* Tex = Font->Textures[Char.TextureIndex];
169   Если (Tex)
171     Объявляет — FIntPoint ImportedTextureSize = Tex->GetImportedSize();
172     Объявляет — FVector2D InvTextureSize(1.0f / (float)ImportedTextureSize.X, 1.0f / (float)ImportedTextureSize.Y);
174     Объявляет — const float X = LineX;
175     Объявляет — const float Y = Char.VerticalOffset * YScale;
176     Объявляет — float SizeX = Char.USize * XScale;
177     Объявляет — const float SizeY = (Char.VSize + VertSpacingAdjust) * YScale;
178     Объявляет — const float U = Char.StartU * InvTextureSize.X;
179     Объявляет — const float V = Char.StartV * InvTextureSize.Y;
180     Объявляет — const float SizeU = Char.USize * InvTextureSize.X;
181     Объявляет — const float SizeV = Char.VSize * InvTextureSize.Y;
183     Объявляет — const float Right = X + SizeX;
184     Объявляет — const float Bottom = Y + SizeY;
186     Записывает в Ret.X значение FMath::Max(Ret.X, Right)
187     Записывает в Ret.Y значение FMath::Max(Ret.Y, Bottom)
190     Объявляет — TCHAR NextCh = 0;
191     Если ( It.Peek(NextCh) && !FChar::IsWhitespace(NextCh) )
193       Обновляет SizeX операцией += с CharIncrement
196     Обновляет LineX операцией += с SizeX
200 Возвращает Ret
```

<a id="sym-1323539"></a>

## ComputeHorizontalAlignmentOffset

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 204 · function

```
float ComputeHorizontalAlignmentOffset(FVector2D Size,EHorizTextAligment HorizontalAlignment)
```

AST · строки 204–236

```
206 Объявляет — float Ret = 0.f;
208 Выбор ветви — switch (HorizontalAlignment)
210   Ветка EHTA_Left
213     Выходит из ближайшего цикла или switch — break;
216   Ветка EHTA_Center
218     Записывает в Ret значение -Size.X * 0.5f
219     Выходит из ближайшего цикла или switch — break;
222   Ветка EHTA_Right
224     Записывает в Ret значение -Size.X
225     Выходит из ближайшего цикла или switch — break;
228   Ветка default
231     Вызывает check(0)
235 Возвращает Ret
```

<a id="sym-1323540"></a>

## ComputeVerticalAlignmentOffset

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 238 · function

```
float ComputeVerticalAlignmentOffset(float SizeY,EVerticalTextAligment VerticalAlignment,float LegacyVerticalOffset)
```

AST · строки 238–264

```
240 Выбор ветви — switch (VerticalAlignment)
242   Ветка EVRTA_QuadTop
244     Возвращает LegacyVerticalOffset
246   Ветка EVRTA_TextBottom
248     Возвращает -SizeY
250   Ветка EVRTA_TextTop
252     Возвращает 0.f
254   Ветка EVRTA_TextCenter
256     Возвращает -SizeY / 2.0f
258   Ветка default
260     Вызывает check(0)
261     Возвращает 0.f
```

<a id="sym-1323541"></a>

## CalculateVerticalAlignmentOffset

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 270 · function

```
float CalculateVerticalAlignmentOffset(const TCHAR * Text,class UFont * Font,float XScale,float YScale,float HorizSpacingAdjust,float VertSpacingAdjust,EVerticalTextAligment VerticalAlignment)
```

AST · строки 270–310

```
279 Вызывает check(Text)
281 Если (!Font)
283   Возвращает 0.f
286 Объявляет — float FirstLineHeight = -1.f;
287 Объявляет — float StartY = 0.f;
289 Объявляет — FTextIterator It(Text);
291 Цикл с условием — while (It.NextLine())
293   Объявляет — FVector2D LineSize = ComputeTextSize(It, Font, XScale, YScale, HorizSpacingAdjust, VertSpacingAdjust);
295   Если (FirstLineHeight < 0.f)
297     Записывает в FirstLineHeight значение LineSize.Y
301   Объявляет — TCHAR Ch = 0;
302   Цикл с условием — while (It.NextCharacterInLine(Ch))
305   Обновляет StartY операцией += с LineSize.Y > 0.f ? LineSize.Y : Font->GetMaxCharHeight()
309 Возвращает -ComputeVerticalAlignmentOffset(StartY, VerticalAlignment, FirstLineHeight)
```

<a id="sym-1323542"></a>

## FTextRenderComponentMIDCache::FMIDData::FMIDData

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 322 · function

```
FTextRenderComponentMIDCache::FMIDData::FMIDData(UMaterialInterface * InMaterial,UFont * InFont)
```

AST · строки 322–366

```
324 Вызывает check(InMaterial && InFont && InFont->FontCacheType == EFontCacheType::Offline)
326 Записывает в bIsCustomMID значение false
328 Объявляет — const int32 NumFontPages = InFont->Textures.Num();
332 Если (!IsEngineExitRequested() && NumFontPages > 0)
334   Объявляет — TArray<FGuid> FontParameterIds;
335   Вызывает InMaterial->GetAllFontParameterInfo(FontParameters, FontParameterIds)
337   Если (FontParameters.Num() > 0)
339     Если (InMaterial->IsA<UMaterialInstanceDynamic>())
341       Записывает в bIsCustomMID значение true
344       Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(InMaterial);
345       Перебор — for (const FMaterialParameterInfo& FontParameterInfo : FontParameters)
347         Вызывает MID->SetFontParameterValue(FontParameterInfo, InFont, 0)
349       Вызывает MIDs.Add(ObjectPtrWrap(MID))
351     Иначе
353       Вызывает MIDs.Reserve(NumFontPages)
354       Цикл — for (int32 FontPageIndex = 0; FontPageIndex < NumFontPages; ++FontPageIndex)
356         Объявляет — UMaterialInstanceDynamic* MID = UMaterialInstanceDynamic::Create(InMaterial, nullptr);
357         Перебор — for (const FMaterialParameterInfo& FontParameterInfo : FontParameters)
359           Вызывает MID->SetFontParameterValue(FontParameterInfo, InFont, FontPageIndex)
361         Вызывает MIDs.Add(ObjectPtrWrap(MID))
```

<a id="sym-1323543"></a>

## FTextRenderComponentMIDCache::FMIDData::IsStale

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 368 · function

```
bool FTextRenderComponentMIDCache::FMIDData::IsStale(UMaterialInterface * InMaterial,UFont * InFont) const
```

AST · строки 368–393

```
370 Объявляет — bool bIsStale = false;
373 Если (GIsEditor && !bIsCustomMID)
376   Записывает в bIsStale значение MIDs.Num() != InFont->Textures.Num()
378   Если (!bIsStale)
380     Объявляет — TArray<FMaterialParameterInfo> FontParameterInfo;
381     Объявляет — TArray<FGuid> FontParameterIds;
382     Вызывает InMaterial->GetAllFontParameterInfo(FontParameterInfo, FontParameterIds)
384     Записывает в bIsStale значение FontParameters.Num() != FontParameterInfo.Num()
385     Цикл — for (int32 FontParamIndex = 0; !bIsStale && FontParamIndex < FontParameters.Num(); ++FontParamIndex)
387       Записывает в bIsStale значение FontParameters[FontParamIndex] != FontParameterInfo[FontParamIndex]
392 Возвращает bIsStale
```

<a id="sym-1323544"></a>

## FTextRenderComponentMIDCache::Initialize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 405 · function

```
void FTextRenderComponentMIDCache::Initialize()
```

AST · строки 405–409

```
407 Вызывает check(!InstancePtr)
408 Записывает в InstancePtr значение new FTextRenderComponentMIDCache()
```

<a id="sym-1323545"></a>

## FTextRenderComponentMIDCache::Shutdown

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 411 · function

```
void FTextRenderComponentMIDCache::Shutdown()
```

AST · строки 411–415

```
413 Операция — delete InstancePtr
414 Записывает в InstancePtr значение nullptr
```

<a id="sym-1323546"></a>

## FTextRenderComponentMIDCache::Get

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 417 · function

```
FTextRenderComponentMIDCache & FTextRenderComponentMIDCache::Get()
```

Границы Ctags · строки 417–421

```
419 Вызывает check(InstancePtr)
420 Возвращает *InstancePtr
```

<a id="sym-1323547"></a>

## FTextRenderComponentMIDCache::IsValid

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 423 · function

```
bool FTextRenderComponentMIDCache::IsValid()
```

Результат определяет оператор != для левого операнда InstancePtr и правого операнда nullptr.

AST · строки 423–426

```
425 Возвращает InstancePtr != nullptr
```

<a id="sym-1323548"></a>

## FTextRenderComponentMIDCache::GetMIDData

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 428 · function

```
FMIDDataRef FTextRenderComponentMIDCache::GetMIDData(UMaterialInterface * InMaterial,UFont * InFont)
```

AST · строки 428–447

```
430 Объявляет — FScopeLock Lock(&CriticalSection);
432 Вызывает check(InMaterial && InFont && InFont->FontCacheType == EFontCacheType::Offline)
434 Объявляет — FMIDDataPtr MIDData = CachedMIDs.FindRef(FKey(InMaterial, InFont));
435 Если (MIDData.IsValid() && MIDData->IsStale(InMaterial, InFont))
437   Вызывает StaleMIDs.Add(MIDData)
438   Вызывает MIDData.Reset()
441 Если (!MIDData.IsValid())
443   Записывает в MIDData значение CachedMIDs.Add(FKey(InMaterial, InFont), MakeShareable(new FMIDData(InMaterial, InFont)))
446 Возвращает MIDData.ToSharedRef()
```

<a id="sym-1323549"></a>

## FTextRenderComponentMIDCache::AddReferencedObjects

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 449 · function

```
void FTextRenderComponentMIDCache::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 449–476

```
451 Объявляет — FScopeLock Lock(&CriticalSection);
453 Перебор — for (auto& MIDDataPair : CachedMIDs)
455   Объявляет — FMIDDataPtr& MIDData = MIDDataPair.Value;
456   Если (!MIDData->bIsCustomMID)
458     Перебор — for (auto& MID : MIDData.Get()->MIDs)
460       Вызывает Collector.AddReferencedObject(ConstCast(MID))
465 Перебор — for (const FMIDDataWeakPtr& StaleMID : StaleMIDs)
467   Объявляет — FMIDDataPtr PinnedMID = StaleMID.Pin();
468   Если (PinnedMID.IsValid() && !PinnedMID->bIsCustomMID)
470     Перебор — for (auto& MID : PinnedMID.Get()->MIDs)
472       Вызывает Collector.AddReferencedObject(ConstCast(MID))
```

<a id="sym-1323550"></a>

## FTextRenderComponentMIDCache::GetReferencerName

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 478 · function

```
FString FTextRenderComponentMIDCache::GetReferencerName() const
```

AST · строки 478–481

```
480 Возвращает "FTextRenderComponentMIDCache"
```

<a id="sym-1323551"></a>

## FTextRenderComponentMIDCache::FKey::FKey

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 487 · function

```
FTextRenderComponentMIDCache::FKey::FKey(const UMaterialInterface * InMaterial,const UFont * InFont)
```

AST · строки 487–491

```
488 Инициализирует — : Material(InMaterial) , Font(InFont)
490 Пустое тело функции.
```

<a id="sym-1323552"></a>

## FTextRenderComponentMIDCache::FKey::operator ==

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 493 · function

```
bool FTextRenderComponentMIDCache::FKey::operator ==(const FKey & Other) const
```

AST · строки 493–497

```
495 Возвращает Material == Other.Material && Font == Other.Font
```

<a id="sym-1323553"></a>

## FTextRenderComponentMIDCache::FKey::operator !=

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 499 · function

```
bool FTextRenderComponentMIDCache::FKey::operator !=(const FKey & Other) const
```

AST · строки 499–503

```
501 Возвращает Material != Other.Material || Font != Other.Font
```

<a id="sym-1323554"></a>

## FTextRenderComponentMIDCache::GetTypeHash

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 505 · function

```
uint32 FTextRenderComponentMIDCache::GetTypeHash(const FKey & Key)
```

AST · строки 505–508

```
507 Возвращает HashCombine(GetTypeHash(Key.Material), GetTypeHash(Key.Font))
```

<a id="sym-1323555"></a>

## FTextRenderComponentMIDCache::FTextRenderComponentMIDCache

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 514 · function

```
FTextRenderComponentMIDCache::FTextRenderComponentMIDCache()
```

AST · строки 514–517

```
516 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FTextRenderComponentMIDCache::PurgeUnreferencedMIDsTicker), 10.0f)
```

<a id="sym-1323556"></a>

## FTextRenderComponentMIDCache::~FTextRenderComponentMIDCache

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 519 · function

```
FTextRenderComponentMIDCache::~FTextRenderComponentMIDCache()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1323557"></a>

## FTextRenderComponentMIDCache::PurgeUnreferencedMIDsTicker

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 524 · function

```
bool FTextRenderComponentMIDCache::PurgeUnreferencedMIDsTicker(float)
```

AST · строки 524–528

```
526 Вызывает PurgeUnreferencedMIDs()
527 Возвращает true
```

<a id="sym-1323558"></a>

## FTextRenderComponentMIDCache::PurgeUnreferencedMIDs

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 530 · function

```
void FTextRenderComponentMIDCache::PurgeUnreferencedMIDs()
```

AST · строки 530–568

```
532 Объявляет — FScopeLock Lock(&CriticalSection);
534 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTextRenderComponentMIDCache_PurgeUnreferencedMIDs)
536 Вызывает checkfSlow(IsInGameThread(), TEXT("FTextRenderComponentMIDCache::PurgeUnreferencedMIDs is only expected to be called from the game thread!"))
538 Объявляет — TArray<FKey> MIDsToPurgeNow;
539 Объявляет — TSet<FKey> MIDsToPurgeLater;
541 Перебор — for (const auto& MIDDataPair : CachedMIDs)
543   Объявляет — const FMIDDataPtr& MIDData = MIDDataPair.Value;
544   Если (MIDData.IsUnique())
546     Если (MIDsPendingPurge.Contains(MIDDataPair.Key))
548       Вызывает MIDsToPurgeNow.Add(MIDDataPair.Key)
550     Иначе
552       Вызывает MIDsToPurgeLater.Add(MIDDataPair.Key)
557 Перебор — for (const FKey& MIDKey : MIDsToPurgeNow)
559   Вызывает CachedMIDs.Remove(MIDKey)
562 Вызывает StaleMIDs.RemoveAll([](const FMIDDataWeakPtr& InStaleMID) { return !InStaleMID.IsValid(); })
567 Записывает в MIDsPendingPurge значение MoveTemp(MIDsToPurgeLater)
```

<a id="sym-1323559"></a>

## FTextRenderComponentMIDCache::PurgeUnreferencedMIDs::__anon41ae04c50102

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 563 · function

```
FTextRenderComponentMIDCache::PurgeUnreferencedMIDs::__anon41ae04c50102(const FMIDDataWeakPtr& InStaleMID)
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — []
564 Возвращает !InStaleMID.IsValid()
```

<a id="sym-1323560"></a>

## FTextRenderSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 589 · function

```
SIZE_T FTextRenderSceneProxy::GetTypeHash() const
```

AST · строки 589–593

```
591 Объявляет — static size_t UniquePointer;
592 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1323561"></a>

## FTextRenderSceneProxy::FTextRenderSceneProxy

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 596 · prototype

```
FTextRenderSceneProxy::FTextRenderSceneProxy(UTextRenderComponent * Component)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323578)

Комментарий исходника

```
constructor / destructor
```

<a id="sym-1323562"></a>

## FTextRenderSceneProxy::~FTextRenderSceneProxy

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 597 · prototype

```
FTextRenderSceneProxy::~FTextRenderSceneProxy()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323579)

<a id="sym-1323563"></a>

## FTextRenderSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 600 · prototype

```
void FTextRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323582)

Комментарий исходника

```
Begin FPrimitiveSceneProxy interface
```

<a id="sym-1323564"></a>

## FTextRenderSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 601 · prototype

```
void FTextRenderSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323583)

<a id="sym-1323565"></a>

## FTextRenderSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 602 · prototype

```
FPrimitiveViewRelevance FTextRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323586)

<a id="sym-1323566"></a>

## FTextRenderSceneProxy::CanBeOccluded

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 603 · prototype

```
bool FTextRenderSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323584)

<a id="sym-1323567"></a>

## FTextRenderSceneProxy::IsUsingDistanceCullFade

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 604 · prototype

```
bool FTextRenderSceneProxy::IsUsingDistanceCullFade() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323585)

<a id="sym-1323568"></a>

## FTextRenderSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 605 · prototype

```
uint32 FTextRenderSceneProxy::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323587)

<a id="sym-1323569"></a>

## FTextRenderSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 606 · prototype

```
uint32 FTextRenderSceneProxy::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1324.md#sym-1323588)

<a id="sym-1323570"></a>

## FTextRenderSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 608 · prototype

```
void FTextRenderSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323589)

<a id="sym-1323571"></a>

## FTextRenderSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 609 · function

```
bool FTextRenderSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 609–609

```
609 Возвращает true
```

<a id="sym-1323572"></a>

## FTextRenderSceneProxy::IsRayTracingRelevant

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 610 · function

```
bool FTextRenderSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 610–610

```
610 Возвращает true
```

<a id="sym-1323573"></a>

## FTextRenderSceneProxy::IsRayTracingStaticRelevant

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 611 · function

```
bool FTextRenderSceneProxy::IsRayTracingStaticRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 611–614

```
613 Возвращает false
```

<a id="sym-1323574"></a>

## FTextRenderSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 620 · prototype

```
void FTextRenderSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323580)

Комментарий исходника

```
Begin FPrimitiveSceneProxy interface
```

<a id="sym-1323575"></a>

## FTextRenderSceneProxy::ReleaseRenderThreadResources

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 623 · prototype

```
void FTextRenderSceneProxy::ReleaseRenderThreadResources()
```

[Разбор связанной реализации](symbols-1324.md#sym-1323581)

<a id="sym-1323576"></a>

## FTextRenderSceneProxy::BuildStringMesh

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 624 · prototype

```
bool FTextRenderSceneProxy::BuildStringMesh(TArray<FDynamicMeshVertex> & OutVertices,TArray<uint32> & OutIndices)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323590)

<a id="sym-1323577"></a>

## FTextRenderSceneProxy::UpdateRayTracingGeometry_RenderingThread

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 665 · prototype

```
void FTextRenderSceneProxy::UpdateRayTracingGeometry_RenderingThread(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1324.md#sym-1323592)

<a id="sym-1323578"></a>

## FTextRenderSceneProxy::FTextRenderSceneProxy

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 669 · function

```
FTextRenderSceneProxy::FTextRenderSceneProxy(UTextRenderComponent * Component)
```

AST · строки 669–720

```
669 Инициализирует — : FPrimitiveSceneProxy(Component), VertexFactory(GetScene().GetFeatureLevel(), "FTextRenderSceneProxy"), TextRenderColor(Component->TextRenderColor), Font(Component->Font), Text(Component->Text), XScale(Component->WorldSize * Component->XScale * Component->InvDefaultSize), YScale(Component->WorldSize * Component->YScale * Component->InvDefaultSize), HorizSpacingAdjust(Component->HorizSpacingAdjust), VertSpacingAdjust(Component->VertSpacingAdjust), HorizontalAlignment(Component->HorizontalAlignment), VerticalAlignment(Component->VerticalAlignment), bAlwaysRenderAsText(Component->bAlwaysRenderAsText)
683 Вызывает SetWireframeColor(FLinearColor(1.f, 0.f, 0.f))
684 Объявляет — UMaterialInterface* EffectiveMaterial = nullptr;
686 Если (Component->TextMaterial)
688   Объявляет — const UMaterial* BaseMaterial = Component->TextMaterial->GetMaterial_Concurrent();
690   Если (BaseMaterial->MaterialDomain == MD_Surface || BaseMaterial->MaterialDomain == MD_DeferredDecal)
692     Записывает в EffectiveMaterial значение Component->TextMaterial
696 Если (!EffectiveMaterial)
698   Записывает в EffectiveMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
701 Записывает в TextMaterial значение EffectiveMaterial
702 Обновляет MaterialRelevance операцией |= с TextMaterial->GetMaterial_Concurrent()->GetRelevance(GetScene().GetShaderPlatform())
704 Если (Font && Font->FontCacheType == EFontCacheType::Offline)
706   Если (FTextRenderComponentMIDCache::IsValid())
708     Записывает в FontMIDs значение FTextRenderComponentMIDCache::Get().GetMIDData(TextMaterial, Font)
713 Записывает в bVerifyUsedMaterials значение false
715 Ветка препроцессора — #if RHI_RAYTRACING
716   Записывает в bSupportRayTracing значение IsRayTracingEnabled()
717   Записывает в bNeedsToUpdateRayTracingCache значение true
718   Записывает в bRayTracingWithWPO значение MaterialRelevance.bUsesWorldPositionOffset
```

<a id="sym-1323579"></a>

## FTextRenderSceneProxy::~FTextRenderSceneProxy

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 722 · function

```
FTextRenderSceneProxy::~FTextRenderSceneProxy()
```

Передаёт управление ReleaseRenderThreadResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает ReleaseRenderThreadResources()
```

<a id="sym-1323580"></a>

## FTextRenderSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 727 · function

```
void FTextRenderSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 727–759

```
729 Если (Font && Font->FontCacheType == EFontCacheType::Runtime)
733   Завершает вызов без значения
736 Объявляет — TArray<FDynamicMeshVertex> OutVertices;
737 Если (BuildStringMesh(OutVertices, IndexBuffer.Indices))
739   Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
740     Объявляет — FName Name = FName(TEXT("FTextRenderSceneProxy ") + GetOwnerName().ToString());
741     Вызывает VertexBuffers.SetOwnerName(Name)
742     Вызывает IndexBuffer.SetOwnerName(Name)
744   Ветка препроцессора — #if RHI_RAYTRACING
745     Вызывает EnumAddFlags(IndexBuffer.UsageFlags, EBufferUsageFlags::ShaderResource)
747   Вызывает VertexBuffers.InitFromDynamicVertex(RHICmdList, &VertexFactory, OutVertices)
749   Вызывает IndexBuffer.InitResource(RHICmdList)
751   Ветка препроцессора — #if RHI_RAYTRACING
752     Если (bSupportRayTracing)
754       Вызывает UpdateRayTracingGeometry_RenderingThread(RHICmdList)
755       Записывает в bNeedsToUpdateRayTracingCache значение true
```

<a id="sym-1323581"></a>

## FTextRenderSceneProxy::ReleaseRenderThreadResources

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 761 · function

```
void FTextRenderSceneProxy::ReleaseRenderThreadResources()
```

AST · строки 761–772

```
763 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
764 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
765 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
766 Вызывает IndexBuffer.ReleaseResource()
767 Вызывает VertexFactory.ReleaseResource()
769 Ветка препроцессора — #if RHI_RAYTRACING
770   Вызывает RayTracingGeometry.ReleaseResource()
```

<a id="sym-1323582"></a>

## FTextRenderSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 774 · function

```
void FTextRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 774–816

```
776 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_TextRenderSceneProxy_GetDynamicMeshElements )
779 Если (VertexFactory.IsInitialized())
781   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
783     Если (VisibilityMap & (1 << ViewIndex))
785       Объявляет — const FSceneView* View = Views[ViewIndex];
787       Перебор — for (const FTextBatch& TextBatch : TextBatches)
790         Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
791         Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
792         Записывает в BatchElement.IndexBuffer значение &IndexBuffer
793         Записывает в Mesh.VertexFactory значение &VertexFactory
794         Записывает в BatchElement.FirstIndex значение TextBatch.IndexBufferOffset
795         Записывает в BatchElement.NumPrimitives значение TextBatch.IndexBufferCount / 3
796         Записывает в BatchElement.MinVertexIndex значение TextBatch.VertexBufferOffset
797         Записывает в BatchElement.MaxVertexIndex значение TextBatch.VertexBufferOffset + TextBatch.VertexBufferCount - 1
798         Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
799         Записывает в Mesh.bDisableBackfaceCulling значение false
800         Записывает в Mesh.Type значение PT_TriangleList
801         Записывает в Mesh.DepthPriorityGroup значение SDPG_World
802         Записывает в Mesh.MaterialRenderProxy значение TextBatch.Material->GetRenderProxy()
803         Записывает в Mesh.bCanApplyViewModeOverrides значение !bAlwaysRenderAsText
804         Записывает в Mesh.LODIndex значение 0
805         Записывает в Mesh.bUseWireframeSelectionColoring значение IsSelected() ? 1 : 0
807         Вызывает Collector.AddMesh(ViewIndex, Mesh)
810       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
811         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), View->Family->EngineShowFlags, GetBounds(), IsSelected())
```

<a id="sym-1323583"></a>

## FTextRenderSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 818 · function

```
void FTextRenderSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 818–845

```
821 Если (VertexFactory.IsInitialized())
823   Вызывает PDI->ReserveMemoryForMeshes(TextBatches.Num())
825   Перебор — for (const FTextBatch& TextBatch : TextBatches)
828     Объявляет — FMeshBatch Mesh;
829     Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
830     Записывает в BatchElement.IndexBuffer значение &IndexBuffer
831     Записывает в Mesh.VertexFactory значение &VertexFactory
832     Записывает в Mesh.MaterialRenderProxy значение TextBatch.Material->GetRenderProxy()
833     Записывает в BatchElement.FirstIndex значение TextBatch.IndexBufferOffset
834     Записывает в BatchElement.NumPrimitives значение TextBatch.IndexBufferCount / 3
835     Записывает в BatchElement.MinVertexIndex значение TextBatch.VertexBufferOffset
836     Записывает в BatchElement.MaxVertexIndex значение TextBatch.VertexBufferOffset + TextBatch.VertexBufferCount - 1
837     Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
838     Записывает в Mesh.bDisableBackfaceCulling значение false
839     Записывает в Mesh.Type значение PT_TriangleList
840     Записывает в Mesh.DepthPriorityGroup значение SDPG_World
841     Записывает в Mesh.LODIndex значение 0
842     Вызывает PDI->DrawMesh(Mesh, 1.0f)
```

<a id="sym-1323584"></a>

## FTextRenderSceneProxy::CanBeOccluded

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 847 · function

```
bool FTextRenderSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 847–850

```
849 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-1323585"></a>

## FTextRenderSceneProxy::IsUsingDistanceCullFade

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 852 · function

```
bool FTextRenderSceneProxy::IsUsingDistanceCullFade() const
```

AST · строки 852–855

```
854 Возвращает MaterialRelevance.bUsesDistanceCullFade
```

<a id="sym-1323586"></a>

## FTextRenderSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 857 · function

```
FPrimitiveViewRelevance FTextRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 857–884

```
859 Объявляет — FPrimitiveViewRelevance Result;
860 Записывает в Result.bDrawRelevance значение IsShown(View) && View->Family->EngineShowFlags.TextRender
861 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
862 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
863 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
864 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
865 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
867 Если ( IsRichView(*View->Family) || View->Family->EngineShowFlags.Bounds || View->Family->EngineShowFlags.Collision || IsSelected() || IsHovered() )
874   Записывает в Result.bDynamicRelevance значение true
876 Иначе
878   Записывает в Result.bStaticRelevance значение true
881 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
882 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
883 Возвращает Result
```

<a id="sym-1323587"></a>

## FTextRenderSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 886 · function

```
uint32 FTextRenderSceneProxy::GetMemoryFootprint() const
```

AST · строки 886–889

```
888 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-1323588"></a>

## FTextRenderSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 891 · function

```
uint32 FTextRenderSceneProxy::GetAllocatedSize() const
```

AST · строки 891–894

```
893 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-1323589"></a>

## FTextRenderSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 897 · function

```
void FTextRenderSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 897–991

```
899 Если (CVarRayTracingTextMeshes.GetValueOnRenderThread() == 0 || !bSupportRayTracing)
901   Завершает вызов без значения
904 Если (!VertexFactory.IsInitialized())
906   Завершает вызов без значения
909 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
910 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
914 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
915 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
917 Объявляет — const FSceneView* FirstActiveView = Views[FirstActiveViewIndex];
919 Объявляет — FRayTracingInstance RayTracingInstance;
921 Если (bNeedsToUpdateRayTracingCache)
923   Вызывает CachedRayTracingMaterials.Reset()
924   Объявляет — int NumBatches = TextBatches.Num();
925   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
927     Объявляет — const FTextBatch& TextBatch = TextBatches[BatchIndex];
928     Объявляет — FMeshBatch& MeshBatch = CachedRayTracingMaterials.AddDefaulted_GetRef();
929     Объявляет — FMeshBatchElement& BatchElement = MeshBatch.Elements[0];
930     Записывает в BatchElement.IndexBuffer значение &IndexBuffer
931     Записывает в MeshBatch.VertexFactory значение &VertexFactory
932     Записывает в BatchElement.FirstIndex значение TextBatch.IndexBufferOffset
933     Записывает в BatchElement.NumPrimitives значение TextBatch.IndexBufferCount / 3
934     Записывает в BatchElement.MinVertexIndex значение TextBatch.VertexBufferOffset
935     Записывает в BatchElement.MaxVertexIndex значение TextBatch.VertexBufferOffset + TextBatch.VertexBufferCount - 1
936     Записывает в MeshBatch.bDisableBackfaceCulling значение false
937     Записывает в MeshBatch.Type значение PT_TriangleList
938     Записывает в MeshBatch.DepthPriorityGroup значение SDPG_World
939     Записывает в MeshBatch.MaterialRenderProxy значение TextBatch.Material->GetRenderProxy()
940     Записывает в MeshBatch.bCanApplyViewModeOverrides значение !bAlwaysRenderAsText
941     Записывает в MeshBatch.CastRayTracedShadow значение IsShadowCast(FirstActiveView)
942     Записывает в MeshBatch.LODIndex значение 0
943     Записывает в MeshBatch.bUseWireframeSelectionColoring значение IsSelected() ? 1 : 0
944     Записывает в MeshBatch.SegmentIndex значение BatchIndex
945     Записывает в MeshBatch.MeshIdInPrimitive значение 0
947   Записывает в bNeedsToUpdateRayTracingCache значение false
949 Иначе
951   Записывает в RayTracingInstance.bInstanceMaskAndFlagsDirty значение false
954 Записывает в RayTracingInstance.MaterialsView значение MakeArrayView(CachedRayTracingMaterials)
955 Записывает в RayTracingInstance.Geometry значение &RayTracingGeometry
956 Объявляет — const FMatrix& ThisLocalToWorld = GetLocalToWorld();
957 Записывает в RayTracingInstance.InstanceTransformsView значение MakeArrayView(&ThisLocalToWorld, 1)
959 Если (bRayTracingWithWPO && VertexFactory.GetType()->SupportsRayTracingDynamicGeometry())
961   Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
962   Записывает в UpdateParams.MeshBatchesView значение CachedRayTracingMaterials
963   Записывает в UpdateParams.NumVertices значение (uint32)VertexBuffers.PositionVertexBuffer.GetNumVertices()
964   Записывает в UpdateParams.VertexBufferSize значение uint32((SIZE_T)VertexBuffers.PositionVertexBuffer.GetNumVertices() * sizeof(FVector3f))
965   Записывает в UpdateParams.NumTriangles значение RayTracingGeometry.GetInitializer().TotalPrimitiveCount
966   Записывает в UpdateParams.Geometry значение &RayTracingGeometry
968   Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
970 Иначе
970   Если (RayTracingGeometry.IsEvicted())
972     Вызывает Collector.AddReferencedGeometry(RayTracingGeometry.GetGeometryHandle())
973     Завершает вызов без значения
976 Вызывает check(CachedRayTracingMaterials.Num() == RayTracingInstance.GetMaterials().Num())
977 Вызывает checkf(RayTracingInstance.Geometry->GetInitializer().Segments.Num() == CachedRayTracingMaterials.Num(), TEXT("Segments/Materials mismatch. Number of segments: %d. Number of Materials: %d."), RayTracingInstance.Geometry->GetInitializer().Segments.Num(), CachedRayTracingMaterials.Num())
981 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
983   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
985     Переходит к следующей итерации — continue;
988   Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-1323590"></a>

## FTextRenderSceneProxy::BuildStringMesh

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 997 · function

```
bool FTextRenderSceneProxy::BuildStringMesh(TArray<FDynamicMeshVertex> & OutVertices,TArray<uint32> & OutIndices)
```

AST · строки 997–1162

```
999 Вызывает TextBatches.Reset()
1001 Если (!Font || Text.IsEmpty())
1003   Возвращает false
1006 Объявляет — float FirstLineHeight = -1.f;
1007 Объявляет — float StartY = 0.f;
1009 Объявляет — const float CharIncrement = ( (float)Font->Kerning + HorizSpacingAdjust ) * XScale;
1011 Объявляет — float LineX = 0.f;
1013 Объявляет — int32 PageIndex = INDEX_NONE;
1015 Объявляет — int32 FirstVertexIndexInTextBatch = 0;
1016 Объявляет — int32 FirstIndiceIndexInTextBatch = 0;
1017 Объявляет — auto FinishTextBatch = [&]() { if (OutVertices.Num() > FirstVertexIndexInTextBatch && OutIndices.Num() > FirstIndiceIndexInTextBatch) { FTextBatch& TextBatch = TextBatches[TextBatches.AddUninitialized()]; TextBatch.IndexBufferOffset = FirstIndiceIndexInTextBatch; TextBatch.IndexBufferCount = OutIndices.Num() - FirstIndiceIndexInTextBatch; TextBatch.VertexBufferOffset = FirstVertexIndexInTextBatch; TextBatch.VertexBufferCount = OutVertices.Num() - FirstVertexIndexInTextBatch; TextBatch.Material = nullptr; if (FontMIDs.IsValid() && FontMIDs->MIDs.IsValidIndex(PageIndex)) { TextBatch.Material = FontMIDs->MIDs[PageIndex]; } if (!TextBatch.Material) { TextBatch.Material = TextMaterial; } } FirstVertexIndexInTextBatch = OutVertices.Num(); FirstIndiceIndexInTextBatch = OutIndices.Num(); };
1045 Объявляет — const uint64 MaxVerts = MAX_int32 - OutVertices.Num();
1046 Объявляет — const uint64 MaxIndices = MAX_int32 - OutIndices.Num();
1047 Объявляет — const uint64 MaxQuads = FMath::Min(MaxVerts / 4, MaxIndices / 6);
1050 Объявляет — const FString& Str = Text.ToString();
1051 Объявляет — const uint64 NumQuads = FMath::Min((uint64)Str.Len(), MaxQuads);
1052 Вызывает OutVertices.Reserve(OutVertices.Num() + NumQuads * 4)
1053 Вызывает OutIndices.Reserve(OutIndices.Num() + NumQuads * 6)
1055 Объявляет — uint64 QuadIdx = 0;
1056 Объявляет — FTextIterator It(*Str);
1057 Цикл с условием — while (It.NextLine() && QuadIdx < NumQuads)
1059   Объявляет — FVector2D LineSize = ComputeTextSize(It, Font, XScale, YScale, HorizSpacingAdjust, VertSpacingAdjust);
1060   Объявляет — float StartX = ComputeHorizontalAlignmentOffset(LineSize, HorizontalAlignment);
1062   Если (FirstLineHeight < 0.f)
1064     Записывает в FirstLineHeight значение LineSize.Y
1067   Записывает в LineX значение 0.f
1069   Объявляет — TCHAR Ch = 0;
1070   Цикл с условием — while (It.NextCharacterInLine(Ch) && QuadIdx < NumQuads)
1072     Записывает в Ch значение Font->RemapChar(Ch)
1074     Если (!Font->Characters.IsValidIndex(Ch))
1076       Переходит к следующей итерации — continue;
1079     Объявляет — FFontCharacter& Char = Font->Characters[Ch];
1081     Если (!Font->Textures.IsValidIndex(Char.TextureIndex))
1083       Переходит к следующей итерации — continue;
1087     Если (PageIndex != Char.TextureIndex)
1089       Если (PageIndex != INDEX_NONE)
1091         Вызывает FinishTextBatch()
1094       Записывает в PageIndex значение Char.TextureIndex
1097     Объявляет — UTexture2D* Tex = Font->Textures[Char.TextureIndex];
1099     Если (Tex)
1101       Объявляет — FIntPoint ImportedTextureSize = Tex->GetImportedSize();
1102       Объявляет — FVector2f InvTextureSize(1.0f / (float)ImportedTextureSize.X, 1.0f / (float)ImportedTextureSize.Y);
1104       Объявляет — const float X = LineX + StartX;
1105       Объявляет — const float Y = StartY + Char.VerticalOffset * YScale;
1106       Объявляет — const float SizeX = Char.USize * XScale;
1107       Объявляет — const float SizeY = Char.VSize * YScale;
1108       Объявляет — const float U = Char.StartU * InvTextureSize.X;
1109       Объявляет — const float V = Char.StartV * InvTextureSize.Y;
1110       Объявляет — const float SizeU = Char.USize * InvTextureSize.X;
1111       Объявляет — const float SizeV = Char.VSize * InvTextureSize.Y;
1113       Объявляет — const float Left = X;
1114       Объявляет — const float Top = Y;
1115       Объявляет — const float Right = X + SizeX;
1116       Объявляет — const float Bottom = Y + SizeY;
1119       Объявляет — const FVector4f V0(0.f, -Left, -Top, 0.f);
1120       Объявляет — const FVector4f V1(0.f, -Right, -Top, 0.f);
1121       Объявляет — const FVector4f V2(0.f, -Left, -Bottom, 0.f);
1122       Объявляет — const FVector4f V3(0.f, -Right, -Bottom, 0.f);
1124       Объявляет — const FVector3f TangentX(0.f, -1.f, 0.f);
1125       Объявляет — const FVector3f TangentY(0.f, 0.f, -1.f);
1126       Объявляет — const FVector3f TangentZ(1.f, 0.f, 0.f);
1128       Объявляет — const int32 V00 = OutVertices.Add(FDynamicMeshVertex(V0, TangentX, TangentZ, FVector2f(U, V), TextRenderColor));
1129       Объявляет — const int32 V10 = OutVertices.Add(FDynamicMeshVertex(V1, TangentX, TangentZ, FVector2f(U + SizeU, V), TextRenderColor));
1130       Объявляет — const int32 V01 = OutVertices.Add(FDynamicMeshVertex(V2, TangentX, TangentZ, FVector2f(U, V + SizeV), TextRenderColor));
1131       Объявляет — const int32 V11 = OutVertices.Add(FDynamicMeshVertex(V3, TangentX, TangentZ, FVector2f(U + SizeU, V + SizeV), TextRenderColor));
1133       Вызывает OutIndices.Add(V00)
1134       Вызывает OutIndices.Add(V11)
1135       Вызывает OutIndices.Add(V10)
1137       Вызывает OutIndices.Add(V00)
1138       Вызывает OutIndices.Add(V01)
1139       Вызывает OutIndices.Add(V11)
1141       Обновляет LineX операцией += с SizeX
1144       Объявляет — TCHAR NextChar = 0;
1145       Если ( It.Peek(NextChar) && !FChar::IsWhitespace(NextChar) )
1147         Обновляет LineX операцией += с CharIncrement
1150       Операция — ++QuadIdx
1155   Обновляет StartY операцией += с LineSize.Y > 0.f ? LineSize.Y : Font->GetMaxCharHeight()
1158 Вызывает FinishTextBatch()
1161 Возвращает (OutVertices.Num() > 0)
```

<a id="sym-1323591"></a>

## FTextRenderSceneProxy::BuildStringMesh::__anon41ae04c50202

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1018 · function

```
FTextRenderSceneProxy::BuildStringMesh::__anon41ae04c50202()
```

Лямбда AST · строки 1018–1042

```
1017 Захват лямбды — [&]
1019 Если (OutVertices.Num() > FirstVertexIndexInTextBatch && OutIndices.Num() > FirstIndiceIndexInTextBatch)
1021   Объявляет — FTextBatch& TextBatch = TextBatches[TextBatches.AddUninitialized()];
1023   Записывает в TextBatch.IndexBufferOffset значение FirstIndiceIndexInTextBatch
1024   Записывает в TextBatch.IndexBufferCount значение OutIndices.Num() - FirstIndiceIndexInTextBatch
1026   Записывает в TextBatch.VertexBufferOffset значение FirstVertexIndexInTextBatch
1027   Записывает в TextBatch.VertexBufferCount значение OutVertices.Num() - FirstVertexIndexInTextBatch
1029   Записывает в TextBatch.Material значение nullptr
1030   Если (FontMIDs.IsValid() && FontMIDs->MIDs.IsValidIndex(PageIndex))
1032     Записывает в TextBatch.Material значение FontMIDs->MIDs[PageIndex]
1034   Если (!TextBatch.Material)
1036     Записывает в TextBatch.Material значение TextMaterial
1040 Записывает в FirstVertexIndexInTextBatch значение OutVertices.Num()
1041 Записывает в FirstIndiceIndexInTextBatch значение OutIndices.Num()
```

<a id="sym-1323592"></a>

## FTextRenderSceneProxy::UpdateRayTracingGeometry_RenderingThread

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1165 · function

```
void FTextRenderSceneProxy::UpdateRayTracingGeometry_RenderingThread(FRHICommandListBase & RHICmdList)
```

AST · строки 1165–1198

```
1167 Объявляет — static const FName DebugName("FTextRenderSceneProxy");
1168 Объявляет — static int32 DebugNumber = 0;
1171 Объявляет — FRayTracingGeometryInitializer Initializer;
1172 Записывает в Initializer.DebugName значение FDebugName(DebugName, DebugNumber++)
1173 Записывает в Initializer.IndexBuffer значение IndexBuffer.IndexBufferRHI
1174 Записывает в Initializer.TotalPrimitiveCount значение IndexBuffer.Indices.Num() / 3
1175 Записывает в Initializer.GeometryType значение RTGT_Triangles
1176 Записывает в Initializer.bFastBuild значение true
1177 Записывает в Initializer.bAllowUpdate значение false
1179 Цикл — for (int BatchIndex = 0; BatchIndex < TextBatches.Num(); ++BatchIndex)
1181   Объявляет — const FTextBatch& TextBatch = TextBatches[BatchIndex];
1182   Объявляет — FRayTracingGeometrySegment Segment;
1183   Записывает в Segment.VertexBuffer значение VertexBuffers.PositionVertexBuffer.VertexBufferRHI
1184   Записывает в Segment.VertexBufferElementType значение VET_Float3
1185   Записывает в Segment.VertexBufferStride значение VertexBuffers.PositionVertexBuffer.GetStride()
1186   Записывает в Segment.VertexBufferOffset значение 0
1187   Записывает в Segment.MaxVertices значение VertexBuffers.PositionVertexBuffer.GetNumVertices()
1188   Записывает в Segment.FirstPrimitive значение TextBatch.IndexBufferOffset / 3
1189   Записывает в Segment.NumPrimitives значение TextBatch.IndexBufferCount / 3
1190   Записывает в Segment.bEnabled значение true
1191   Записывает в Segment.bForceOpaque значение false
1193   Вызывает Initializer.Segments.Add(Segment)
1196 Вызывает RayTracingGeometry.SetInitializer(Initializer)
1197 Вызывает RayTracingGeometry.InitResource(RHICmdList)
```

<a id="sym-1323593"></a>

## FTextRenderComponentCultureChangedFixUp::FTextRenderComponentCultureChangedFixUp

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1207 · function

```
FTextRenderComponentCultureChangedFixUp::FTextRenderComponentCultureChangedFixUp()
```

AST · строки 1207–1211

```
1208 Инициализирует — : ImplPtr(MakeShareable(new FImpl()))
1210 Вызывает ImplPtr->Register()
```

<a id="sym-1323594"></a>

## FTextRenderComponentCultureChangedFixUp::FImpl::Register

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1216 · function

```
void FTextRenderComponentCultureChangedFixUp::FImpl::Register()
```

AST · строки 1216–1219

```
1218 Вызывает FTextLocalizationManager::Get().OnTextRevisionChangedEvent.AddSP(this, &FImpl::HandleLocalizedTextChanged)
```

<a id="sym-1323595"></a>

## FTextRenderComponentCultureChangedFixUp::FImpl::HandleLocalizedTextChanged

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1221 · function

```
void FTextRenderComponentCultureChangedFixUp::FImpl::HandleLocalizedTextChanged()
```

AST · строки 1221–1227

```
1223 Перебор — for (UTextRenderComponent* TextRenderComponent : TObjectRange<UTextRenderComponent>())
1225   Вызывает TextRenderComponent->MarkRenderStateDirty()
```

<a id="sym-1323596"></a>

## UTextRenderComponent::UTextRenderComponent

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1235 · function

```
UTextRenderComponent::UTextRenderComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1235–1290

```
1236 Инициализирует — : Super(ObjectInitializer)
1238 Если ( !IsRunningDedicatedServer() )
1241   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UFont> Font; ConstructorHelpers::FObjectFinderOptional<UMaterial> TextMaterial; FConstructorStatics() : Font(TEXT("/Engine/EngineFonts/RobotoDistanceField")) , TextMaterial(TEXT("/Engine/EngineMaterials/DefaultTextMaterialOpaque")) { } }
1251   Объявляет — static FConstructorStatics ConstructorStatics;
1256   Объявляет — static FTextRenderComponentCultureChangedFixUp TextRenderComponentCultureChangedFixUp;
1259   Записывает в PrimaryComponentTick.bCanEverTick значение false
1260   Записывает в bTickInEditor значение false
1262   Записывает в Text значение LOCTEXT("DefaultText", "Text")
1264   Записывает в Font значение ConstructorStatics.Font.Get()
1265   Записывает в TextMaterial значение ConstructorStatics.TextMaterial.Get()
1267   Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
1268   Записывает в TextRenderColor значение FColor::White
1269   Записывает в XScale значение 1.f
1270   Записывает в YScale значение 1.f
1271   Записывает в HorizSpacingAdjust значение 0.f
1272   Записывает в VertSpacingAdjust значение 0.f
1273   Записывает в HorizontalAlignment значение EHTA_Left
1274   Записывает в VerticalAlignment значение EVRTA_TextBottom
1276   Вызывает SetGenerateOverlapEvents(false)
1278   Если (Font)
1280     Вызывает Font->ConditionalPostLoad()
1281     Записывает в WorldSize значение Font->GetMaxCharHeight()
1282     Записывает в InvDefaultSize значение 1.0f / WorldSize
1284   Иначе
1286     Записывает в WorldSize значение 30.0f
1287     Записывает в InvDefaultSize значение 1.0f / 30.0f
```

<a id="sym-1323597"></a>

## UTextRenderComponent::UTextRenderComponent::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1245 · function

```
UTextRenderComponent::UTextRenderComponent::FConstructorStatics::FConstructorStatics()
```

AST · строки 1245–1249

```
1246 Инициализирует — : Font(TEXT("/Engine/EngineFonts/RobotoDistanceField")) , TextMaterial(TEXT("/Engine/EngineMaterials/DefaultTextMaterialOpaque"))
1248 Пустое тело функции.
```

<a id="sym-1323598"></a>

## UTextRenderComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1292 · function

```
FPrimitiveSceneProxy * UTextRenderComponent::CreateSceneProxy()
```

AST · строки 1292–1295

```
1294 Возвращает new FTextRenderSceneProxy(this)
```

<a id="sym-1323599"></a>

## UTextRenderComponent::GetUsedMaterials

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1297 · function

```
void UTextRenderComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление OutMaterials.Add с аргументами TextMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 1297–1300

```
1299 Вызывает OutMaterials.Add(TextMaterial)
```

<a id="sym-1323600"></a>

## UTextRenderComponent::GetNumMaterials

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1302 · function

```
int32 UTextRenderComponent::GetNumMaterials() const
```

AST · строки 1302–1305

```
1304 Возвращает 1
```

<a id="sym-1323601"></a>

## UTextRenderComponent::GetMaterialPropertyPath

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1308 · function

```
bool UTextRenderComponent::GetMaterialPropertyPath(int32 ElementIndex,UObject * & OutOwner,FString & OutPropertyPath,FProperty * & OutProperty)
```

AST · строки 1308–1319

```
1310 Если (ElementIndex == 0)
1312   Записывает в OutOwner значение this
1313   Записывает в OutPropertyPath значение GET_MEMBER_NAME_STRING_CHECKED(UTextRenderComponent, TextMaterial)
1314   Записывает в OutProperty значение UTextRenderComponent::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UTextRenderComponent, TextMaterial))
1315   Возвращает true
1318 Возвращает false
```

<a id="sym-1323602"></a>

## UTextRenderComponent::SetMaterial

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1322 · function

```
void UTextRenderComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * InMaterial)
```

AST · строки 1322–1328

```
1324 Если (ElementIndex == 0)
1326   Вызывает SetTextMaterial(InMaterial)
```

<a id="sym-1323603"></a>

## UTextRenderComponent::GetMaterial

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1330 · function

```
UMaterialInterface * UTextRenderComponent::GetMaterial(int32 ElementIndex) const
```

AST · строки 1330–1333

```
1332 Возвращает (ElementIndex == 0) ? TextMaterial : nullptr
```

<a id="sym-1323604"></a>

## UTextRenderComponent::ShouldRecreateProxyOnUpdateTransform

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1335 · function

```
bool UTextRenderComponent::ShouldRecreateProxyOnUpdateTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1335–1340

```
1339 Возвращает false
```

<a id="sym-1323605"></a>

## UTextRenderComponent::CalcBounds

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1342 · function

```
FBoxSphereBounds UTextRenderComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 1342–1385

```
1344 Если (!Text.IsEmpty() && Font)
1346   Объявляет — FVector2D Size(FLT_MIN, 0.f);
1347   Объявляет — FVector2D LeftTop(FLT_MAX, FLT_MAX);
1348   Объявляет — float FirstLineHeight = -1.f;
1350   Объявляет — FTextIterator It(*Text.ToString());
1352   Объявляет — const float AdjustedXScale = WorldSize * XScale * InvDefaultSize;
1353   Объявляет — const float AdjustedYScale = WorldSize * YScale * InvDefaultSize;
1355   Цикл с условием — while (It.NextLine())
1357     Объявляет — const FVector2D LineSize = ComputeTextSize(It, Font, AdjustedXScale, AdjustedYScale, HorizSpacingAdjust, VertSpacingAdjust);
1358     Объявляет — const float LineLeft = ComputeHorizontalAlignmentOffset(LineSize, HorizontalAlignment);
1360     Записывает в Size.X значение FMath::Max(LineSize.X, Size.X)
1361     Обновляет Size.Y операцией += с LineSize.Y > 0.f ? LineSize.Y : Font->GetMaxCharHeight()
1362     Записывает в LeftTop.X значение FMath::Min(LeftTop.X, LineLeft)
1364     Если (FirstLineHeight < 0.f)
1366       Записывает в FirstLineHeight значение LineSize.Y
1369     Объявляет — TCHAR Ch = 0;
1370     Цикл с условием — while (It.NextCharacterInLine(Ch))
1373   Объявляет — const FBox LocalBox(FVector(0.f, -Size.X - LeftTop.X, -Size.Y), FVector(0.f, -LeftTop.X, 0.0f));
1374   Объявляет — FBoxSphereBounds Ret(LocalBox.TransformBy(LocalToWorld));
1376   Обновляет Ret.BoxExtent операцией *= с BoundsScale
1377   Обновляет Ret.SphereRadius операцией *= с BoundsScale
1379   Возвращает Ret
1381 Иначе
1383   Возвращает FBoxSphereBounds(ForceInit).TransformBy(LocalToWorld)
```

<a id="sym-1323606"></a>

## UTextRenderComponent::UpdateBounds

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1387 · function

```
void UTextRenderComponent::UpdateBounds()
```

AST · строки 1387–1390

```
1389 Записывает в Bounds значение CalcBounds(FTransform(GetRenderMatrix()))
```

<a id="sym-1323607"></a>

## UTextRenderComponent::RequiresGameThreadEndOfFrameUpdates

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1392 · function

```
bool UTextRenderComponent::RequiresGameThreadEndOfFrameUpdates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1392–1395

```
1394 Возвращает true
```

<a id="sym-1323608"></a>

## UTextRenderComponent::GetRenderMatrix

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1397 · function

```
FMatrix UTextRenderComponent::GetRenderMatrix() const
```

AST · строки 1397–1431

```
1400 Если (!Text.IsEmpty() && Font)
1402   Объявляет — float SizeY = 0.f;
1403   Объявляет — float FirstLineHeight = -1.f;
1404   Объявляет — const float AdjustedXScale = WorldSize * XScale * InvDefaultSize;
1405   Объявляет — const float AdjustedYScale = WorldSize * YScale * InvDefaultSize;
1407   Объявляет — FTextIterator It(*Text.ToString());
1408   Цикл с условием — while (It.NextLine())
1410     Объявляет — const FVector2D LineSize = ComputeTextSize(It, Font, AdjustedXScale, AdjustedYScale, HorizSpacingAdjust, VertSpacingAdjust);
1411     Обновляет SizeY операцией += с LineSize.Y > 0.f ? LineSize.Y : Font->GetMaxCharHeight()
1413     Если (FirstLineHeight < 0.f)
1415       Записывает в FirstLineHeight значение LineSize.Y
1418     Объявляет — TCHAR Ch = 0;
1419     Цикл с условием — while (It.NextCharacterInLine(Ch))
1423   Объявляет — FMatrix VerticalTransform = FMatrix::Identity;
1424   Объявляет — const float VerticalAlignmentOffset = -ComputeVerticalAlignmentOffset(SizeY, VerticalAlignment, FirstLineHeight);
1425   Записывает в VerticalTransform значение VerticalTransform.ConcatTranslation(FVector(0.f, 0.f, VerticalAlignmentOffset))
1427   Возвращает VerticalTransform * GetComponentTransform().ToMatrixWithScale()
1430 Возвращает UPrimitiveComponent::GetRenderMatrix()
```

<a id="sym-1323609"></a>

## UTextRenderComponent::SetText

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1433 · function

```
void UTextRenderComponent::SetText(const FText & Value)
```

Передаёт управление K2_SetText с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1433–1436

```
1435 Вызывает K2_SetText(Value)
```

<a id="sym-1323610"></a>

## UTextRenderComponent::K2_SetText

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1438 · function

```
void UTextRenderComponent::K2_SetText(const FText & Value)
```

AST · строки 1438–1442

```
1440 Записывает в Text значение Value
1441 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323611"></a>

## UTextRenderComponent::SetTextMaterial

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1444 · function

```
void UTextRenderComponent::SetTextMaterial(class UMaterialInterface * Value)
```

AST · строки 1444–1448

```
1446 Записывает в TextMaterial значение Value
1447 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323612"></a>

## UTextRenderComponent::SetFont

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1450 · function

```
void UTextRenderComponent::SetFont(UFont * Value)
```

AST · строки 1450–1463

```
1452 Записывает в Font значение Value
1453 Если ( Font )
1455   Записывает в InvDefaultSize значение 1.0f / Font->GetMaxCharHeight()
1457 Иначе
1459   Записывает в InvDefaultSize значение 1.0f
1462 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323613"></a>

## UTextRenderComponent::SetHorizontalAlignment

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1465 · function

```
void UTextRenderComponent::SetHorizontalAlignment(EHorizTextAligment Value)
```

AST · строки 1465–1469

```
1467 Записывает в HorizontalAlignment значение Value
1468 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323614"></a>

## UTextRenderComponent::SetVerticalAlignment

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1471 · function

```
void UTextRenderComponent::SetVerticalAlignment(EVerticalTextAligment Value)
```

AST · строки 1471–1475

```
1473 Записывает в VerticalAlignment значение Value
1474 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323615"></a>

## UTextRenderComponent::SetTextRenderColor

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1477 · function

```
void UTextRenderComponent::SetTextRenderColor(FColor Value)
```

AST · строки 1477–1481

```
1479 Записывает в TextRenderColor значение Value
1480 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323616"></a>

## UTextRenderComponent::SetXScale

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1483 · function

```
void UTextRenderComponent::SetXScale(float Value)
```

AST · строки 1483–1487

```
1485 Записывает в XScale значение Value
1486 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323617"></a>

## UTextRenderComponent::SetYScale

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1489 · function

```
void UTextRenderComponent::SetYScale(float Value)
```

AST · строки 1489–1493

```
1491 Записывает в YScale значение Value
1492 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323618"></a>

## UTextRenderComponent::SetHorizSpacingAdjust

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1495 · function

```
void UTextRenderComponent::SetHorizSpacingAdjust(float Value)
```

AST · строки 1495–1499

```
1497 Записывает в HorizSpacingAdjust значение Value
1498 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323619"></a>

## UTextRenderComponent::SetVertSpacingAdjust

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1501 · function

```
void UTextRenderComponent::SetVertSpacingAdjust(float Value)
```

AST · строки 1501–1505

```
1503 Записывает в VertSpacingAdjust значение Value
1504 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323620"></a>

## UTextRenderComponent::SetWorldSize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1507 · function

```
void UTextRenderComponent::SetWorldSize(float Value)
```

AST · строки 1507–1511

```
1509 Записывает в WorldSize значение Value
1510 Вызывает MarkRenderStateDirty()
```

<a id="sym-1323621"></a>

## UTextRenderComponent::GetTextLocalSize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1513 · function

```
FVector UTextRenderComponent::GetTextLocalSize() const
```

AST · строки 1513–1517

```
1515 Объявляет — const FBoxSphereBounds TextBounds = CalcBounds(FTransform::Identity);
1516 Возвращает TextBounds.GetBox().GetSize()
```

<a id="sym-1323622"></a>

## UTextRenderComponent::GetTextWorldSize

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1519 · function

```
FVector UTextRenderComponent::GetTextWorldSize() const
```

AST · строки 1519–1523

```
1521 Объявляет — const FBoxSphereBounds TextBounds = CalcBounds(GetComponentTransform());
1522 Возвращает TextBounds.GetBox().GetSize()
```

<a id="sym-1323623"></a>

## UTextRenderComponent::PostLoad

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1525 · function

```
void UTextRenderComponent::PostLoad()
```

AST · строки 1525–1563

```
1529 Если (GetLinkerUEVersion() < VER_UE4_PACKAGE_REQUIRES_LOCALIZATION_GATHER_FLAGGING)
1531   Объявляет — const float Offset = CalculateVerticalAlignmentOffset(*Text.ToString(), Font, XScale, YScale, HorizSpacingAdjust, VertSpacingAdjust, VerticalAlignment);
1532   Объявляет — const FTransform RelativeTransform = GetRelativeTransform();
1533   Объявляет — FTransform CorrectionLeft = FTransform::Identity;
1534   Объявляет — FTransform CorrectionRight = FTransform::Identity;
1535   Вызывает CorrectionLeft.SetTranslation(FVector(0.0f, 0.0f, -Offset))
1536   Вызывает CorrectionRight.SetTranslation(FVector(0.0f, 0.0f, Offset))
1537   Вызывает SetRelativeTransform(CorrectionLeft * RelativeTransform * CorrectionRight)
1540 Если (GetLinkerUEVersion() < VER_UE4_ADD_TEXT_COMPONENT_VERTICAL_ALIGNMENT)
1542   Записывает в VerticalAlignment значение EVRTA_QuadTop
1545 Если ( GetLinkerUEVersion() < VER_UE4_TEXT_RENDER_COMPONENTS_WORLD_SPACE_SIZING )
1547   Если ( Font )
1549     Записывает в WorldSize значение Font->GetMaxCharHeight()
1550     Записывает в InvDefaultSize значение 1.0f / WorldSize
1552   Иначе
1555     Записывает в WorldSize значение 30.0f
1556     Записывает в InvDefaultSize значение 1.0f / 30.0f
1560 Вызывает PrecachePSOs()
1562 Вызывает Super::PostLoad()
```

<a id="sym-1323624"></a>

## InitDummyVertexDeclarationElementsForText

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1565 · function

```
FVertexDeclarationElementList InitDummyVertexDeclarationElementsForText()
```

AST · строки 1565–1587

```
1567 Объявляет — FStaticMeshVertexBuffers VertexBuffers;
1568 Вызывает VertexBuffers.PositionVertexBuffer.Init(1)
1569 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(1, 1)
1570 Вызывает VertexBuffers.ColorVertexBuffer.Init(1)
1572 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(0) значение FVector3f(0, 0, 0)
1573 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), FVector3f(0, 0, 1))
1574 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(0, 0, FVector2f(0, 0))
1575 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(0) значение FColor(1,1,1,1)
1577 Объявляет — FLocalVertexFactory::FDataType Data;
1578 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(nullptr, Data)
1579 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(nullptr, Data)
1580 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindPackedTexCoordVertexBuffer(nullptr, Data)
1581 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindLightMapVertexBuffer(nullptr, Data, 0)
1582 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(nullptr, Data)
1584 Объявляет — FVertexDeclarationElementList Elements;
1585 Вызывает FLocalVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, false, Data, Elements)
1586 Возвращает Elements
```

<a id="sym-1323625"></a>

## UTextRenderComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1589 · function

```
void UTextRenderComponent::PrecachePSOs()
```

AST · строки 1589–1614

```
1591 Если (IsComponentPSOPrecachingEnabled() && TextMaterial)
1593   Объявляет — FPSOPrecacheParams PrecachePSOParams;
1594   Вызывает SetupPrecachePSOParams(PrecachePSOParams)
1598   Записывает в PrecachePSOParams.bCastShadow значение true
1600   Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
1601   Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1603     Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
1605   Иначе
1607     Объявляет — const static FVertexDeclarationElementList Elements = InitDummyVertexDeclarationElementsForText();
1608     Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType, Elements))
1611   Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPrecacheRequestIDs;
1612   Вызывает TextMaterial->PrecachePSOs(VertexFactoryDataList, PrecachePSOParams, EPSOPrecachePriority::Medium, MaterialPrecacheRequestIDs)
```

<a id="sym-1323626"></a>

## UTextRenderComponent::InitializeMIDCache

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1616 · function

```
void UTextRenderComponent::InitializeMIDCache()
```

Передаёт управление FTextRenderComponentMIDCache::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1616–1619

```
1618 Вызывает FTextRenderComponentMIDCache::Initialize()
```

<a id="sym-1323627"></a>

## UTextRenderComponent::ShutdownMIDCache

Source/Runtime/Engine/Private/Components/TextRenderComponent.cpp, строка 1621 · function

```
void UTextRenderComponent::ShutdownMIDCache()
```

Передаёт управление FTextRenderComponentMIDCache::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1621–1624

```
1623 Вызывает FTextRenderComponentMIDCache::Shutdown()
```

<a id="sym-1323628"></a>

## UVolumetricCloudComponent::UVolumetricCloudComponent

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 38 · function

```
UVolumetricCloudComponent::UVolumetricCloudComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 38–73

```
39 Инициализирует — : Super(ObjectInitializer) , LayerBottomAltitude(5.0f) , LayerHeight(10.0f) , TracingStartMaxDistance(350.0f) , TracingStartDistanceFromCamera(0.0f) , TracingMaxDistanceMode(EVolumetricCloudTracingMaxDistanceMode::DistanceFromCloudLayerEntryPoint) , TracingMaxDistance(50.0f) , PlanetRadius(6360.0f) // Default to earth-like , GroundAlbedo(FColor(170, 170, 170)) // 170 => 0.4f linear , Material(nullptr) , bUsePerSampleAtmosphericLightTransmittance(false) , SkyLightCloudBottomOcclusion(0.5f) , ViewSampleCountScale(1.0f) , ReflectionViewSampleCountScaleValue(1.0f) , ReflectionViewSampleCountScale_DEPRECATED(0.15f) // Roughly equivalent to previous default 1.0f, scaled by OldToNewReflectionViewRaySampleCount , ReflectionSampleCountScale_DEPRECATED(1.0f) , ShadowViewSampleCountScale(1.0f) , ShadowReflectionViewSampleCountScaleValue(1.0f) , ShadowReflectionViewSampleCountScale_DEPRECATED(0.3f) // Roughly equivalent to previous default 1.0f, scaled by OldToNewReflectionShadowRaySampleCount , ShadowReflectionSampleCountScale_DEPRECATED(1.0f) , ShadowTracingDistance(15.0f) , StopTracingTransmittanceThreshold(0.005f) , AerialPespectiveRayleighScatteringStartDistance(0.0f) , AerialPespectiveRayleighScatteringFadeDistance(0.0f) , AerialPespectiveMieScatteringStartDistance(0.0f) , AerialPespectiveMieScatteringFadeDistance(0.0f) , bHoldout(false) , bRenderInMainPass(true) , bVisibleInRealTimeSkyCaptures(true) , VolumetricCloudSceneProxy(nullptr) , MaterialLifetimePtr(nullptr)
72 Записывает в Material значение TSoftObjectPtr<UMaterialInterface>(FSoftObjectPath(TEXT("/Engine/EngineSky/VolumetricClouds/m_SimpleVolumetricCloud_Inst.m_SimpleVolumetricCloud_Inst")))
```

<a id="sym-1323629"></a>

## UVolumetricCloudComponent::~UVolumetricCloudComponent

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 75 · function

```
UVolumetricCloudComponent::~UVolumetricCloudComponent()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1323630"></a>

## UVolumetricCloudComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 79 · function

```
void UVolumetricCloudComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 79–101

```
81 Вызывает Super::CreateRenderState_Concurrent(Context)
84 Объявляет — bool bHidden = false;
85 Ветка препроцессора — #if WITH_EDITORONLY_DATA
86   Записывает в bHidden значение GetOwner() ? GetOwner()->bHiddenEdLevel : false
88 Если (!ShouldComponentAddToScene())
90   Записывает в bHidden значение true
93 Если (GetVisibleFlag() && !bHidden && ShouldComponentAddToScene() && ShouldRender() && IsRegistered() && (GetOuter() == NULL || !GetOuter()->HasAnyFlags(RF_ClassDefaultObject)))
97   Записывает в VolumetricCloudSceneProxy значение new FVolumetricCloudSceneProxy(this)
98   Вызывает GetWorld()->Scene->AddVolumetricCloud(VolumetricCloudSceneProxy)
```

<a id="sym-1323631"></a>

## UVolumetricCloudComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 103 · function

```
void UVolumetricCloudComponent::DestroyRenderState_Concurrent()
```

AST · строки 103–120

```
105 Вызывает Super::DestroyRenderState_Concurrent()
107 Если (VolumetricCloudSceneProxy)
109   Вызывает GetWorld()->Scene->RemoveVolumetricCloud(VolumetricCloudSceneProxy)
111   Объявляет — FVolumetricCloudSceneProxy* SceneProxy = VolumetricCloudSceneProxy;
112   Вызывает ENQUEUE_RENDER_COMMAND(FDestroyVolumetricCloudSceneProxyCommand)( [SceneProxy](FRHICommandList& RHICmdList) { delete SceneProxy; })
118   Записывает в VolumetricCloudSceneProxy значение nullptr
```

<a id="sym-1323632"></a>

## UVolumetricCloudComponent::DestroyRenderState_Concurrent::__anon1506aa210102

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 114 · function

```
UVolumetricCloudComponent::DestroyRenderState_Concurrent::__anon1506aa210102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [SceneProxy]
115 Операция — delete SceneProxy
```

<a id="sym-1323633"></a>

## UVolumetricCloudComponent::OnCookEvent

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 124 · function

```
void UVolumetricCloudComponent::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

AST · строки 124–134

```
126 Вызывает Super::OnCookEvent(CookEvent, CookContext)
128 Если (CookEvent == UE::Cook::ECookEvent::PlatformCookDependencies && CookContext.IsCooking())
131   Объявляет — const FString MaterialLongPackageName = Material.GetLongPackageName();
132   Вызывает CookContext.AddRuntimeDependency(MaterialLongPackageName)
```

<a id="sym-1323634"></a>

## UVolumetricCloudComponent::CheckForErrors

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 136 · function

```
void UVolumetricCloudComponent::CheckForErrors()
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-1323635"></a>

## UVolumetricCloudComponent::PostEditChangeProperty

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 141 · function

```
void UVolumetricCloudComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1323636"></a>

## UVolumetricCloudComponent::Serialize

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 148 · function

```
void UVolumetricCloudComponent::Serialize(FArchive & Ar)
```

AST · строки 148–166

```
150 Вызывает Super::Serialize(Ar)
152 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
153 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
155 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::VolumetricCloudSampleCountUnification && Ar.IsLoading())
157   Записывает в ReflectionViewSampleCountScale_DEPRECATED значение ReflectionSampleCountScale_DEPRECATED * UVolumetricCloudComponent::OldToNewReflectionViewRaySampleCount
158   Записывает в ShadowReflectionViewSampleCountScale_DEPRECATED значение ShadowReflectionSampleCountScale_DEPRECATED * UVolumetricCloudComponent::OldToNewReflectionShadowRaySampleCount
161 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::VolumetricCloudReflectionSampleCountDefaultUpdate && Ar.IsLoading())
163   Записывает в ReflectionViewSampleCountScaleValue значение ReflectionViewSampleCountScale_DEPRECATED
164   Записывает в ShadowReflectionViewSampleCountScaleValue значение ShadowReflectionViewSampleCountScale_DEPRECATED
```

<a id="sym-1323637"></a>

## UVolumetricCloudComponent::PostLoad

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 168 · function

```
void UVolumetricCloudComponent::PostLoad()
```

AST · строки 168–172

```
170 Вызывает Super::PostLoad()
171 Вызывает PrecachePSOs()
```

<a id="sym-1323638"></a>

## UVolumetricCloudComponent::OnRegister

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 174 · function

```
void UVolumetricCloudComponent::OnRegister()
```

AST · строки 174–182

```
176 Вызывает Super::OnRegister()
180 Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::UsedInGame);
181 Записывает в MaterialLifetimePtr значение Material.LoadSynchronous()
```

<a id="sym-1323639"></a>

## UVolumetricCloudComponent::PrecachePSOs

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 184 · function

```
void UVolumetricCloudComponent::PrecachePSOs()
```

AST · строки 184–203

```
186 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
187   Если (!FApp::CanEverRender() || !IsComponentPSOPrecachingEnabled())
189     Завершает вызов без значения
192   Если (Material && !Material->HasAnyFlags(RF_NeedPostLoad))
194     Объявляет — FPSOPrecacheParams PSOPrecacheParams;
195     Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
196     Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
199     Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
200     Вызывает Material->PrecachePSOs(VertexFactoryDataList, PSOPrecacheParams, EPSOPrecachePriority::High, MaterialPSOPrecacheRequestIDs)
```

<a id="sym-1323640"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 214 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,LayerBottomAltitude)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323641"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 215 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,LayerHeight)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323642"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 216 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,TracingStartMaxDistance)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323643"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 217 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,TracingStartDistanceFromCamera)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323644"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 218 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,TracingMaxDistance)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323645"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 219 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,PlanetRadius)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323646"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 220 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(FColor,GroundAlbedo)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323647"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 221 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(bool,bUsePerSampleAtmosphericLightTransmittance)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323648"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 222 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,SkyLightCloudBottomOcclusion)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323649"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 223 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,ViewSampleCountScale)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323650"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 224 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,ShadowViewSampleCountScale)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323651"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 225 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,ShadowTracingDistance)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323652"></a>

## CLOUD_DECLARE_BLUEPRINT_SETFUNCTION

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 226 · prototype

```
CLOUD_DECLARE_BLUEPRINT_SETFUNCTION(float,StopTracingTransmittanceThreshold)
```

[Одноимённые определения макроса](macros.md#macro-187)

<a id="sym-1323653"></a>

## UVolumetricCloudComponent::SetMaterial

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 228 · function

```
void UVolumetricCloudComponent::SetMaterial(UMaterialInterface * NewValue)
```

AST · строки 228–238

```
230 Если (AreDynamicDataChangesAllowed() && MaterialLifetimePtr.Get() != NewValue)
232   Записывает в Material значение NewValue
233   Записывает в MaterialLifetimePtr значение Material.LoadSynchronous()
234   Вызывает MarkRenderStateDirty()
236   Вызывает PrecachePSOs()
```

<a id="sym-1323654"></a>

## UVolumetricCloudComponent::SetHoldout

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 240 · function

```
void UVolumetricCloudComponent::SetHoldout(bool bNewHoldout)
```

AST · строки 240–247

```
242 Если (bHoldout != bNewHoldout)
244   Записывает в bHoldout значение bNewHoldout
245   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323655"></a>

## UVolumetricCloudComponent::SetRenderInMainPass

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 249 · function

```
void UVolumetricCloudComponent::SetRenderInMainPass(bool bValue)
```

AST · строки 249–256

```
251 Если (bRenderInMainPass != bValue)
253   Записывает в bRenderInMainPass значение bValue
254   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323656"></a>

## UVolumetricCloudComponent::SetVisibleInRealTimeSkyCaptures

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 258 · function

```
void UVolumetricCloudComponent::SetVisibleInRealTimeSkyCaptures(bool bValue)
```

AST · строки 258–265

```
260 Если (bVisibleInRealTimeSkyCaptures != bValue)
262   Записывает в bVisibleInRealTimeSkyCaptures значение bValue
263   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323657"></a>

## UVolumetricCloudComponent::SetReflectionViewSampleCountScale

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 267 · function

```
void UVolumetricCloudComponent::SetReflectionViewSampleCountScale(float NewValue)
```

AST · строки 267–274

```
269 Если (AreDynamicDataChangesAllowed() && ReflectionViewSampleCountScaleValue != NewValue)
271   Записывает в ReflectionViewSampleCountScaleValue значение NewValue
272   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323658"></a>

## UVolumetricCloudComponent::SetShadowReflectionViewSampleCountScale

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 275 · function

```
void UVolumetricCloudComponent::SetShadowReflectionViewSampleCountScale(float NewValue)
```

AST · строки 275–282

```
277 Если (AreDynamicDataChangesAllowed() && ShadowReflectionViewSampleCountScaleValue != NewValue)
279   Записывает в ShadowReflectionViewSampleCountScaleValue значение NewValue
280   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323659"></a>

## UVolumetricCloudComponent::SetReflectionSampleCountScale

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 284 · function

```
void UVolumetricCloudComponent::SetReflectionSampleCountScale(float NewValue)
```

AST · строки 284–291

```
286 Если (AreDynamicDataChangesAllowed() && ReflectionViewSampleCountScaleValue != NewValue * UVolumetricCloudComponent::OldToNewReflectionViewRaySampleCount)
288   Записывает в ReflectionViewSampleCountScaleValue значение NewValue * UVolumetricCloudComponent::OldToNewReflectionViewRaySampleCount
289   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323660"></a>

## UVolumetricCloudComponent::SetShadowReflectionSampleCountScale

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 292 · function

```
void UVolumetricCloudComponent::SetShadowReflectionSampleCountScale(float NewValue)
```

AST · строки 292–299

```
294 Если (AreDynamicDataChangesAllowed() && ShadowReflectionViewSampleCountScaleValue != NewValue * UVolumetricCloudComponent::OldToNewReflectionShadowRaySampleCount)
296   Записывает в ShadowReflectionViewSampleCountScaleValue значение NewValue * UVolumetricCloudComponent::OldToNewReflectionShadowRaySampleCount
297   Вызывает MarkRenderStateDirty()
```

<a id="sym-1323661"></a>

## AVolumetricCloud::AVolumetricCloud

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 308 · function

```
AVolumetricCloud::AVolumetricCloud(const FObjectInitializer & ObjectInitializer)
```

AST · строки 308–346

```
309 Инициализирует — : Super(ObjectInitializer)
311 Записывает в VolumetricCloudComponent значение CreateDefaultSubobject<UVolumetricCloudComponent>(TEXT("VolumetricCloudComponent"))
312 Записывает в RootComponent значение VolumetricCloudComponent
314 Ветка препроцессора — #if WITH_EDITORONLY_DATA
316   Если (!IsRunningCommandlet())
319     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> VolumetricCloudTextureObject; FName ID_VolumetricCloud; FText NAME_VolumetricCloud; FConstructorStatics() : VolumetricCloudTextureObject(TEXT("/Engine/EditorResources/S_VolumetricCloud")) , ID_VolumetricCloud(TEXT("Fog")) , NAME_VolumetricCloud(NSLOCTEXT("SpriteCategory", "Fog", "Fog")) { } }
331     Объявляет — static FConstructorStatics ConstructorStatics;
333     Если (GetSpriteComponent())
335       Записывает в GetSpriteComponent()->Sprite значение ConstructorStatics.VolumetricCloudTextureObject.Get()
336       Вызывает GetSpriteComponent()->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
337       Записывает в GetSpriteComponent()->SpriteInfo.Category значение ConstructorStatics.ID_VolumetricCloud
338       Записывает в GetSpriteComponent()->SpriteInfo.DisplayName значение ConstructorStatics.NAME_VolumetricCloud
339       Вызывает GetSpriteComponent()->SetupAttachment(VolumetricCloudComponent)
344 Записывает в PrimaryActorTick.bCanEverTick значение true
345 Вызывает SetHidden(false)
```

<a id="sym-1323662"></a>

## AVolumetricCloud::AVolumetricCloud::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/Components/VolumetricCloudComponent.cpp, строка 324 · function

```
AVolumetricCloud::AVolumetricCloud::FConstructorStatics::FConstructorStatics()
```

AST · строки 324–329

```
325 Инициализирует — : VolumetricCloudTextureObject(TEXT("/Engine/EditorResources/S_VolumetricCloud")) , ID_VolumetricCloud(TEXT("Fog")) , NAME_VolumetricCloud(NSLOCTEXT("SpriteCategory", "Fog", "Fog"))
328 Пустое тело функции.
```

<a id="sym-1323663"></a>

## UWorldPartitionStreamingSourceComponent::UWorldPartitionStreamingSourceComponent

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 11 · function

```
UWorldPartitionStreamingSourceComponent::UWorldPartitionStreamingSourceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–23

```
12 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , DefaultVisualizerLoadingRange(10000.f) #endif , TargetBehavior(EStreamingSourceTargetBehavior::Include) , DebugColor(FColor::MakeRedToGreenColorFromScalar(FRandomStream(GetFName()).GetFraction())) , Priority(EStreamingSourcePriority::Normal) , TargetState(EStreamingSourceTargetState::Activated) , bStreamingSourceEnabled(true)
22 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-1323664"></a>

## UWorldPartitionStreamingSourceComponent::OnRegister

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 25 · function

```
void UWorldPartitionStreamingSourceComponent::OnRegister()
```

AST · строки 25–41

```
27 Вызывает Super::OnRegister()
29 Объявляет — UWorld* World = GetWorld();
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (!World->IsGameWorld())
34     Завершает вызов без значения
38 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = GetWorld()->GetSubsystem<UWorldPartitionSubsystem>();
39 Вызывает check(WorldPartitionSubsystem)
40 Вызывает WorldPartitionSubsystem->RegisterStreamingSourceProvider(this)
```

<a id="sym-1323665"></a>

## UWorldPartitionStreamingSourceComponent::OnUnregister

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 43 · function

```
void UWorldPartitionStreamingSourceComponent::OnUnregister()
```

AST · строки 43–59

```
45 Вызывает Super::OnUnregister()
47 Объявляет — UWorld* World = GetWorld();
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (!World->IsGameWorld())
52     Завершает вызов без значения
56 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = GetWorld()->GetSubsystem<UWorldPartitionSubsystem>();
57 Вызывает check(WorldPartitionSubsystem)
58 Вызывает verify(WorldPartitionSubsystem->UnregisterStreamingSourceProvider(this))
```

<a id="sym-1323666"></a>

## UWorldPartitionStreamingSourceComponent::Serialize

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 61 · function

```
void UWorldPartitionStreamingSourceComponent::Serialize(FArchive & Ar)
```

AST · строки 61–66

```
63 Вызывает Super::Serialize(Ar)
65 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-1323667"></a>

## UWorldPartitionStreamingSourceComponent::PostLoad

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 68 · function

```
void UWorldPartitionStreamingSourceComponent::PostLoad()
```

AST · строки 68–79

```
70 Вызывает Super::PostLoad()
72 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldPartitionStreamingSourceComponentTargetDeprecation)
74   Если (!TargetGrid_DEPRECATED.IsNone())
76     Вызывает TargetGrids.Add(TargetGrid_DEPRECATED)
```

<a id="sym-1323668"></a>

## UWorldPartitionStreamingSourceComponent::GetStreamingSource

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 81 · function

```
bool UWorldPartitionStreamingSourceComponent::GetStreamingSource(FWorldPartitionStreamingSource & OutStreamingSource) const
```

AST · строки 81–107

```
83 Если (bStreamingSourceEnabled)
85   Объявляет — AActor* Actor = GetOwner();
87   Записывает в OutStreamingSource.Name значение *Actor->GetActorNameOrLabel()
88   Записывает в OutStreamingSource.Location значение Actor->GetActorLocation()
89   Записывает в OutStreamingSource.Rotation значение Actor->GetActorRotation()
90   Записывает в OutStreamingSource.TargetState значение TargetState
91   Записывает в OutStreamingSource.DebugColor значение DebugColor
92   Записывает в OutStreamingSource.TargetBehavior значение TargetBehavior
93   Записывает в OutStreamingSource.Priority значение Priority
95   Если (!Shapes.IsEmpty())
97     Вызывает OutStreamingSource.Shapes.Append(Shapes)
100   Если (!TargetGrids.IsEmpty())
102     Вызывает OutStreamingSource.TargetGrids.Append(TargetGrids)
104   Возвращает true
106 Возвращает false
```

<a id="sym-1323669"></a>

## UWorldPartitionStreamingSourceComponent::IsStreamingCompleted

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 109 · function

```
bool UWorldPartitionStreamingSourceComponent::IsStreamingCompleted() const
```

AST · строки 109–116

```
111 Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(GetWorld()))
113   Возвращает WorldPartitionSubsystem->IsStreamingCompleted(this)
115 Возвращает true
```

<a id="sym-1323670"></a>

## UWorldPartitionStreamingSourceComponent::DrawVisualization

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 118 · function

```
void UWorldPartitionStreamingSourceComponent::DrawVisualization(const FSceneView * View,FPrimitiveDrawInterface * PDI) const
```

AST · строки 118–138

```
120 Ветка препроцессора — #if WITH_EDITOR
121   Объявляет — AActor* Actor = GetOwner();
122   Вызывает FStreamingSourceShapeHelper::ForEachShape(DefaultVisualizerLoadingRange, DefaultVisualizerLoadingRange, /*bInProjectIn2D*/ false, Actor->GetActorLocation(), Actor->GetActorRotation(), Shapes, [&PDI](const FSphericalSector& Shape) { if (Shape.IsSphere()) { DrawWireSphere(PDI, Shape.GetCenter(), FColor::White, Shape.GetRadius(), 32, SDPG_World, 1.0, 0, true); } else { TArray<TPair<FVector, FVector>> Lines = Shape.BuildDebugMesh(); for (const auto& Line : Lines) { PDI->DrawLine(Line.Key, Line.Value, FColor::White, SDPG_World, 1.0, 0, true); }; } })
```

<a id="sym-1323671"></a>

## UWorldPartitionStreamingSourceComponent::DrawVisualization::__anonc60b82fd0102

Source/Runtime/Engine/Private/Components/WorldPartitionStreamingSourceComponent.cpp, строка 123 · function

```
UWorldPartitionStreamingSourceComponent::DrawVisualization::__anonc60b82fd0102(const FSphericalSector& Shape)
```

Лямбда AST · строки 123–136

```
122 Захват лямбды — [&PDI]
124 Если (Shape.IsSphere())
126   Вызывает DrawWireSphere(PDI, Shape.GetCenter(), FColor::White, Shape.GetRadius(), 32, SDPG_World, 1.0, 0, true)
128 Иначе
130   Объявляет — TArray<TPair<FVector, FVector>> Lines = Shape.BuildDebugMesh();
131   Перебор — for (const auto& Line : Lines)
133     Вызывает PDI->DrawLine(Line.Key, Line.Value, FColor::White, SDPG_World, 1.0, 0, true)
134   Операция — ;
```

<a id="sym-1323672"></a>

## UCompositeCurveTable::UCompositeCurveTable

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 18 · function

```
UCompositeCurveTable::UCompositeCurveTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bIsLoading значение false
```

<a id="sym-1323673"></a>

## UCompositeCurveTable::GetPreloadDependencies

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 24 · function

```
void UCompositeCurveTable::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 24–34

```
26 Вызывает Super::GetPreloadDependencies(OutDeps)
27 Перебор — for (const TObjectPtr<UCurveTable>& ParentTable : ParentTables)
29   Если (ParentTable)
31     Вызывает OutDeps.Add(ParentTable)
```

<a id="sym-1323674"></a>

## UCompositeCurveTable::PostLoad

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 36 · function

```
void UCompositeCurveTable::PostLoad()
```

AST · строки 36–41

```
38 Вызывает Super::PostLoad()
40 Записывает в bIsLoading значение false
```

<a id="sym-1323675"></a>

## UCompositeCurveTable::Serialize

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 43 · function

```
void UCompositeCurveTable::Serialize(FArchive & Ar)
```

AST · строки 43–71

```
45 Если (Ar.IsLoading())
47   Записывает в bIsLoading значение true
50 Вызывает Super::Serialize(Ar)
52 Ветка препроцессора — #if WITH_EDITORONLY_DATA
53   Если (Ar.IsLoading() && GIsTransacting)
55     Записывает в bIsLoading значение false
59 Если (bIsLoading)
61   Перебор — for (UCurveTable* ParentTable : ParentTables)
63     Если (ParentTable)
65       Вызывает ParentTable->ConditionalPreload()
69   Вызывает OnParentTablesUpdated()
```

<a id="sym-1323676"></a>

## UCompositeCurveTable::UpdateCachedRowMap

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 73 · function

```
void UCompositeCurveTable::UpdateCachedRowMap(bool bWarnOnInvalidChildren)
```

AST с фрагментами · строки 73–190

```
75 Объявляет — bool bLeaveEmpty = false;
77 Если (const UCompositeCurveTable* LoopTable = FindLoops(TArray<const UCompositeCurveTable*>()))
79   Если (bWarnOnInvalidChildren)
81     Объявляет — const FText ErrorMsg = FText::Format(LOCTEXT("FoundLoopError", "Cyclic dependency found. Table {0} depends on itself. Please fix your data"), FText::FromString(LoopTable->GetPathName()));
82     Ветка препроцессора — #if WITH_EDITOR
83       Если (!bIsLoading)
85         Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
87       Фрагмент с неоднозначным синтаксисом — else
90     Вызывает UE_LOGF(LogCurveTable, Warning, "%ls", *ErrorMsg.ToString())
93   Записывает в bLeaveEmpty значение true
96   Если (RowMap.Num() == 0)
98     Завершает вызов без значения
102 Ветка препроцессора — #if WITH_EDITOR
103   Вызывает FCurveTableEditorUtils::BroadcastPreChange(this, FCurveTableEditorUtils::ECurveTableChangeInfo::RowList)
105 Вызывает UCurveTable::EmptyTable()
107 Если (!bLeaveEmpty)
109   Записывает в CurveTableMode значение ECurveTableMode::SimpleCurves
112   Перебор — for (const UCurveTable* ParentTable : ParentTables)
114     Если (ParentTable && ParentTable->GetCurveTableMode() == ECurveTableMode::RichCurves)
116       Записывает в CurveTableMode значение ECurveTableMode::RichCurves
117       Выходит из ближайшего цикла или switch — break;
122   Перебор — for (const UCurveTable* ParentTable : ParentTables)
124     Если (ParentTable == nullptr)
126       Переходит к следующей итерации — continue;
130     Объявляет — auto AddCurveToMap = [&RowMap=RowMap](FName CurveName, FRealCurve* NewCurve) { if (FRealCurve** Curve = RowMap.Find(CurveName)) { delete *Curve; *Curve = NewCurve; } else { RowMap.Add(CurveName, NewCurve); } };
143     Объявляет — UE::TScopeLock ScopeLock(UCurveTable::GetCurveTableChangeCriticalSection());
146     Если (CurveTableMode == ECurveTableMode::SimpleCurves)
148       Перебор — for (const TPair<FName, FSimpleCurve*>& CurveRow : ParentTable->GetSimpleCurveRowMap())
150         Объявляет — FSimpleCurve* NewCurve = new FSimpleCurve();
151         Объявляет — FSimpleCurve* InCurve = CurveRow.Value;
152         Вызывает NewCurve->SetKeys(InCurve->GetConstRefOfKeys())
153         Вызывает NewCurve->SetKeyInterpMode(InCurve->GetKeyInterpMode())
154         Вызывает AddCurveToMap(CurveRow.Key, NewCurve)
158     Иначе
158       Если (ParentTable->GetCurveTableMode() == ECurveTableMode::SimpleCurves)
160         Перебор — for (const TPair<FName, FSimpleCurve*>& CurveRow : ParentTable->GetSimpleCurveRowMap())
162           Объявляет — FRichCurve* NewCurve = new FRichCurve();
163           Объявляет — FSimpleCurve* InCurve = CurveRow.Value;
164           Перебор — for (const FSimpleCurveKey& CurveKey : InCurve->GetConstRefOfKeys())
166             Объявляет — FKeyHandle KeyHandle = NewCurve->AddKey(CurveKey.Time, CurveKey.Value);
167             Вызывает NewCurve->SetKeyInterpMode(KeyHandle, InCurve->GetKeyInterpMode())
169           Вызывает NewCurve->AutoSetTangents()
170           Вызывает AddCurveToMap(CurveRow.Key, NewCurve)
174       Иначе
176         Перебор — for (const TPair<FName, FRichCurve*>& CurveRow : ParentTable->GetRichCurveRowMap())
178           Объявляет — FRichCurve* NewCurve = new FRichCurve();
179           Объявляет — FRichCurve* InCurve = CurveRow.Value;
180           Вызывает NewCurve->SetKeys(InCurve->GetConstRefOfKeys())
181           Вызывает AddCurveToMap(CurveRow.Key, NewCurve)
187 Ветка препроцессора — #if WITH_EDITOR
188   Вызывает FCurveTableEditorUtils::BroadcastPostChange(this, FCurveTableEditorUtils::ECurveTableChangeInfo::RowList)
```

<a id="sym-1323677"></a>

## UCompositeCurveTable::UpdateCachedRowMap::__anon5feec1580102

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 131 · function

```
UCompositeCurveTable::UpdateCachedRowMap::__anon5feec1580102(FName CurveName, FRealCurve* NewCurve)
```

Лямбда AST · строки 131–141

```
130 Захват лямбды — [&RowMap=RowMap]
132 Если (FRealCurve** Curve = RowMap.Find(CurveName))
134   Операция — delete *Curve
135   Записывает в *Curve значение NewCurve
137 Иначе
139   Вызывает RowMap.Add(CurveName, NewCurve)
```

<a id="sym-1323678"></a>

## UCompositeCurveTable::PostEditChangeProperty

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 193 · function

```
void UCompositeCurveTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 193–206

```
195 Объявляет — static FName Name_ParentTables = GET_MEMBER_NAME_CHECKED(UCompositeCurveTable, ParentTables);
197 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
198 Объявляет — const FName PropertyName = PropertyThatChanged != nullptr ? PropertyThatChanged->GetFName() : NAME_None;
200 Если (PropertyName == Name_ParentTables)
202   Вызывает OnParentTablesUpdated(PropertyChangedEvent.ChangeType)
205 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1323679"></a>

## UCompositeCurveTable::PostEditUndo

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 208 · function

```
void UCompositeCurveTable::PostEditUndo()
```

AST · строки 208–213

```
210 Вызывает OnParentTablesUpdated()
212 Вызывает Super::PostEditUndo()
```

<a id="sym-1323680"></a>

## UCompositeCurveTable::OnParentTablesUpdated

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 216 · function

```
void UCompositeCurveTable::OnParentTablesUpdated(EPropertyChangeType::Type ChangeType)
```

AST · строки 216–246

```
219 Если (bUpdatingParentTables)
221   Завершает вызов без значения
223 Записывает в bUpdatingParentTables значение true
225 Перебор — for (UCurveTable* Table : OldParentTables)
227   Если (Table && ParentTables.Find(Table) == INDEX_NONE)
229     Вызывает Table->OnCurveTableChanged().RemoveAll(this)
233 Вызывает UpdateCachedRowMap(ChangeType == EPropertyChangeType::ValueSet || ChangeType == EPropertyChangeType::Duplicate)
235 Перебор — for (UCurveTable* Table : ParentTables)
237   Если ((Table != nullptr) && (Table != this) && (OldParentTables.Find(Table) == INDEX_NONE))
239     Вызывает Table->OnCurveTableChanged().AddUObject(this, &UCompositeCurveTable::OnParentTablesUpdated, EPropertyChangeType::Unspecified)
243 Записывает в OldParentTables значение ParentTables
245 Записывает в bUpdatingParentTables значение false
```

<a id="sym-1323681"></a>

## UCompositeCurveTable::EmptyTable

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 248 · function

```
void UCompositeCurveTable::EmptyTable()
```

AST · строки 248–254

```
251 Вызывает ParentTables.Empty()
253 Вызывает Super::EmptyTable()
```

<a id="sym-1323682"></a>

## UCompositeCurveTable::AppendParentTables

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 256 · function

```
void UCompositeCurveTable::AppendParentTables(const TArray<UCurveTable * > & NewTables)
```

AST · строки 256–260

```
258 Вызывает ParentTables.Append(NewTables)
259 Вызывает OnParentTablesUpdated()
```

<a id="sym-1323683"></a>

## UCompositeCurveTable::FindLoops

Source/Runtime/Engine/Private/CompositeCurveTable.cpp, строка 262 · function

```
const UCompositeCurveTable * UCompositeCurveTable::FindLoops(TArray<const UCompositeCurveTable * > AlreadySeenTables) const
```

AST · строки 262–290

```
264 Вызывает AlreadySeenTables.Add(this)
266 Перебор — for (const TObjectPtr<UCurveTable>& CurveTable : ParentTables)
269   Если (UCompositeCurveTable* CompositeCurveTable = Cast<UCompositeCurveTable>(CurveTable))
272     Перебор — for (const UCompositeCurveTable* SeenTable : AlreadySeenTables)
274       Если (SeenTable == CompositeCurveTable)
276         Возвращает CompositeCurveTable
281     Если (const UCompositeCurveTable* FoundLoop = CompositeCurveTable->FindLoops(AlreadySeenTables))
283       Возвращает FoundLoop
289 Возвращает nullptr
```

<a id="sym-1323684"></a>

## UCompositeDataTable::UCompositeDataTable

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 18 · function

```
UCompositeDataTable::UCompositeDataTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bIsLoading значение false
22 Записывает в bShouldNotClearParentTablesOnEmpty значение false
```

<a id="sym-1323685"></a>

## UCompositeDataTable::GetPreloadDependencies

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 25 · function

```
void UCompositeDataTable::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 25–35

```
27 Вызывает Super::GetPreloadDependencies(OutDeps)
28 Перебор — for (UDataTable* Parent : ParentTables)
30   Если (Parent != nullptr)
32     Вызывает OutDeps.Add(Parent)
```

<a id="sym-1323686"></a>

## UCompositeDataTable::PostLoad

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 37 · function

```
void UCompositeDataTable::PostLoad()
```

AST · строки 37–42

```
39 Записывает в bIsLoading значение false
41 Вызывает Super::PostLoad()
```

<a id="sym-1323687"></a>

## UCompositeDataTable::GetRowState

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 45 · function

```
UCompositeDataTable::ERowState UCompositeDataTable::GetRowState(FName RowName) const
```

AST · строки 45–50

```
47 Объявляет — const ERowState* RowState = RowSourceMap.Find(RowName);
49 Возвращает RowState != nullptr ? *RowState : ERowState::Invalid
```

<a id="sym-1323688"></a>

## UCompositeDataTable::UpdateCachedRowMap

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 53 · function

```
void UCompositeDataTable::UpdateCachedRowMap(bool bWarnOnInvalidChildren)
```

AST с фрагментами · строки 53–142

```
55 Объявляет — bool bLeaveEmpty = false;
57 Если (const UCompositeDataTable* LoopTable = FindLoops(TArray<const UCompositeDataTable*>()))
59   Если (bWarnOnInvalidChildren)
61     Объявляет — const FText ErrorMsg = FText::Format(LOCTEXT("FoundLoopError", "Cyclic dependency found. Table {0} depends on itself. Please fix your data"), FText::FromString(LoopTable->GetPathName()));
62     Ветка препроцессора — #if WITH_EDITOR
63       Если (!bIsLoading)
65         Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
67       Фрагмент с неоднозначным синтаксисом — else
70     Вызывает UE_LOGF(LogDataTable, Warning, "%ls", *ErrorMsg.ToString())
73   Записывает в bLeaveEmpty значение true
76   Если (RowMap.Num() == 0)
78     Завершает вызов без значения
82 Вызывает DATATABLE_CHANGE_SCOPE()
84 Ветка препроцессора — #if WITH_EDITOR
85   Вызывает FDataTableEditorUtils::BroadcastPreChange(this, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
87 Вызывает UDataTable::EmptyTable()
89 Если (!bLeaveEmpty)
91   Объявляет — bool bParentsHaveDifferentRowStruct = false;
93   Перебор — for (const UDataTable* ParentTable : ParentTables)
95     Если (ParentTable == nullptr)
97       Переходит к следующей итерации — continue;
99     Если (ParentTable->RowStruct != RowStruct)
101       Если (bWarnOnInvalidChildren)
103         Записывает в bParentsHaveDifferentRowStruct значение true
104         Объявляет — FString CompositeRowStructName = RowStruct ? RowStruct->GetName() : "Missing row struct";
105         Объявляет — FString ParentRowStructName = ParentTable->RowStruct ? ParentTable->RowStruct->GetName() : "Missing row struct";
106         Вызывает UE_LOGF(LogDataTable, Error, "Composite tables must have the same row struct as their parent tables. Composite Table: %ls, Composite Row Struct: %ls, Parent Table: %ls, Parent Row Struct: %ls.", *GetName(), *CompositeRowStructName, *ParentTable->GetName(), *ParentRowStructName)
108       Переходит к следующей итерации — continue;
112     Цикл — for (TMap<FName, uint8*>::TConstIterator RowMapIter(ParentTable->GetRowMap().CreateConstIterator()); RowMapIter; ++RowMapIter)
114       Если (ensure(RowMapIter.Value() != nullptr))
117         Объявляет — FTableRowBase* TableRowBase = (FTableRowBase*)RowMapIter.Value();
118         Вызывает UDataTable::AddRow(RowMapIter.Key(), *TableRowBase)
123   Если (bParentsHaveDifferentRowStruct)
125     Объявляет — const FText ErrorMsg = FText::Format(LOCTEXT("ParentsIncludesOtherRowStructError", "Composite table '{0}' must have the same row struct as it's parent tables. See output log for list of invalid rows."), FText::FromString(GetName()));
127     Ветка препроцессора — #if WITH_EDITOR
128       Если (!bIsLoading)
130         Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMsg)
132       Фрагмент с неоднозначным синтаксисом — else
135     Вызывает UE_LOGF(LogDataTable, Warning, "%ls", *ErrorMsg.ToString())
139 Ветка препроцессора — #if WITH_EDITOR
140   Вызывает FDataTableEditorUtils::BroadcastPostChange(this, FDataTableEditorUtils::EDataTableChangeInfo::RowList)
```

<a id="sym-1323689"></a>

## UCompositeDataTable::FindLoops

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 144 · function

```
const UCompositeDataTable * UCompositeDataTable::FindLoops(TArray<const UCompositeDataTable * > AlreadySeenTables) const
```

AST · строки 144–172

```
146 Вызывает AlreadySeenTables.Add(this)
148 Перебор — for (const UDataTable* DataTable : ParentTables)
151   Если (const UCompositeDataTable* CompositeDataTable = Cast<UCompositeDataTable>(DataTable))
154     Перебор — for (const UCompositeDataTable* SeenTable : AlreadySeenTables)
156       Если (SeenTable == CompositeDataTable)
158         Возвращает CompositeDataTable
163     Если (const UCompositeDataTable* FoundLoop = CompositeDataTable->FindLoops(AlreadySeenTables))
165       Возвращает FoundLoop
171 Возвращает nullptr
```

<a id="sym-1323690"></a>

## UCompositeDataTable::EmptyTable

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 174 · function

```
void UCompositeDataTable::EmptyTable()
```

Передаёт управление EmptyCompositeTable с аргументами !bIsLoading && !bShouldNotClearParentTablesOnEmpty. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает EmptyCompositeTable(!bIsLoading && !bShouldNotClearParentTablesOnEmpty)
```

<a id="sym-1323691"></a>

## UCompositeDataTable::EmptyCompositeTable

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 179 · function

```
void UCompositeDataTable::EmptyCompositeTable(bool bClearParentTables)
```

AST · строки 179–189

```
181 Если (bClearParentTables)
183   Вызывает ParentTables.Empty()
185 Ветка препроцессора — #if WITH_EDITORONLY_DATA
186   Вызывает RowSourceMap.Empty()
188 Вызывает UDataTable::EmptyTable()
```

<a id="sym-1323692"></a>

## UCompositeDataTable::RemoveRow

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 191 · function

```
void UCompositeDataTable::RemoveRow(FName RowName)
```

AST · строки 191–194

```
192 Пустое тело функции.
```

<a id="sym-1323693"></a>

## UCompositeDataTable::AddRow

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 196 · function

```
void UCompositeDataTable::AddRow(FName RowName,const FTableRowBase & RowData)
```

AST · строки 196–199

```
197 Пустое тело функции.
```

<a id="sym-1323694"></a>

## UCompositeDataTable::AddRow

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 201 · function

```
void UCompositeDataTable::AddRow(FName RowName,const uint8 * RowData,const UScriptStruct * RowType)
```

AST · строки 201–204

```
202 Пустое тело функции.
```

<a id="sym-1323695"></a>

## UCompositeDataTable::Serialize

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 206 · function

```
void UCompositeDataTable::Serialize(FArchive & Ar)
```

AST · строки 206–234

```
208 Если (Ar.IsLoading())
210   Записывает в bIsLoading значение true
213 Вызывает Super::Serialize(Ar)
215 Ветка препроцессора — #if WITH_EDITORONLY_DATA
216   Если (Ar.IsLoading() && GIsTransacting)
218     Записывает в bIsLoading значение false
222 Если (bIsLoading)
224   Перебор — for (UDataTable* ParentTable : ParentTables)
226     Если (ParentTable)
228       Вызывает ParentTable->ConditionalPreload()
232   Вызывает OnParentTablesUpdated()
```

<a id="sym-1323696"></a>

## UCompositeDataTable::CleanBeforeStructChange

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 237 · function

```
void UCompositeDataTable::CleanBeforeStructChange()
```

AST · строки 237–242

```
239 Записывает в bShouldNotClearParentTablesOnEmpty значение true
240 Вызывает Super::CleanBeforeStructChange()
241 Записывает в bShouldNotClearParentTablesOnEmpty значение false
```

<a id="sym-1323697"></a>

## UCompositeDataTable::RestoreAfterStructChange

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 244 · function

```
void UCompositeDataTable::RestoreAfterStructChange()
```

AST · строки 244–251

```
246 Записывает в bShouldNotClearParentTablesOnEmpty значение true
247 Вызывает Super::RestoreAfterStructChange()
248 Записывает в bShouldNotClearParentTablesOnEmpty значение false
250 Вызывает UpdateCachedRowMap()
```

<a id="sym-1323698"></a>

## UCompositeDataTable::PostEditChangeProperty

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 253 · function

```
void UCompositeDataTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 253–266

```
255 Объявляет — static FName Name_ParentTables = GET_MEMBER_NAME_CHECKED(UCompositeDataTable, ParentTables);
257 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
258 Объявляет — const FName PropertyName = PropertyThatChanged != nullptr ? PropertyThatChanged->GetFName() : NAME_None;
260 Если (PropertyName == Name_ParentTables)
262   Вызывает OnParentTablesUpdated(PropertyChangedEvent.ChangeType)
265 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1323699"></a>

## UCompositeDataTable::PostEditUndo

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 268 · function

```
void UCompositeDataTable::PostEditUndo()
```

AST · строки 268–273

```
270 Вызывает OnParentTablesUpdated(EPropertyChangeType::ValueSet)
272 Вызывает Super::PostEditUndo()
```

<a id="sym-1323700"></a>

## UCompositeDataTable::AppendParentTables

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 277 · function

```
void UCompositeDataTable::AppendParentTables(const TArray<UDataTable * > & NewTables)
```

AST · строки 277–294

```
279 Объявляет — const bool bIsDisregardForGC = GUObjectArray.IsDisregardForGC(this);
280 Перебор — for (UDataTable* DataTable : NewTables)
282   Если (DataTable)
284     Если (bIsDisregardForGC)
286       Вызывает DataTable->AddToRoot()
289     Вызывает ParentTables.Add(DataTable)
293 Вызывает OnParentTablesUpdated(EPropertyChangeType::ValueSet)
```

<a id="sym-1323701"></a>

## UCompositeDataTable::RemoveParentTables

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 296 · function

```
void UCompositeDataTable::RemoveParentTables(const TArray<UDataTable * > & TablesToRemove)
```

AST · строки 296–307

```
298 Перебор — for(UDataTable* DataTable : TablesToRemove)
300   Если (DataTable)
302     Вызывает DataTable->RemoveFromRoot()
303     Вызывает ParentTables.Remove(DataTable)
306 Вызывает OnParentTablesUpdated(EPropertyChangeType::ValueSet)
```

<a id="sym-1323702"></a>

## UCompositeDataTable::AddParentTable

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 309 · function

```
void UCompositeDataTable::AddParentTable(const TObjectPtr<UDataTable> & TableToAdd)
```

AST · строки 309–323

```
311 Если (TableToAdd == nullptr)
313   Завершает вызов без значения
316 Если (GUObjectArray.IsDisregardForGC(this))
318   Вызывает TableToAdd->AddToRoot()
321 Вызывает ParentTables.Add(TableToAdd)
322 Вызывает OnParentTablesUpdated(EPropertyChangeType::ValueSet)
```

<a id="sym-1323703"></a>

## UCompositeDataTable::RemoveParentTable

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 325 · function

```
void UCompositeDataTable::RemoveParentTable(const TObjectPtr<UDataTable> & TableToRemove)
```

AST · строки 325–335

```
327 Если (TableToRemove == nullptr)
329   Завершает вызов без значения
332 Вызывает TableToRemove->RemoveFromRoot()
333 Вызывает ParentTables.Remove(TableToRemove)
334 Вызывает OnParentTablesUpdated(EPropertyChangeType::ValueSet)
```

<a id="sym-1323704"></a>

## UCompositeDataTable::GetParentTables

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 337 · function

```
const TArray<UDataTable * > & UCompositeDataTable::GetParentTables() const
```

Границы Ctags · строки 337–340

```
339 Возвращает ParentTables
```

<a id="sym-1323705"></a>

## UCompositeDataTable::OnParentTablesUpdated

Source/Runtime/Engine/Private/CompositeDataTable.cpp, строка 343 · function

```
void UCompositeDataTable::OnParentTablesUpdated(EPropertyChangeType::Type ChangeType)
```

AST · строки 343–373

```
346 Если (bUpdatingParentTables)
348   Завершает вызов без значения
350 Записывает в bUpdatingParentTables значение true
352 Перебор — for (UDataTable* Table : OldParentTables)
354   Если (Table && ParentTables.Find(Table) == INDEX_NONE)
356     Вызывает Table->OnDataTableChanged().RemoveAll(this)
360 Вызывает UpdateCachedRowMap(ChangeType == EPropertyChangeType::ValueSet || ChangeType == EPropertyChangeType::Duplicate)
362 Перебор — for (UDataTable* Table : ParentTables)
364   Если ((Table != nullptr) && (Table != this) && (OldParentTables.Find(Table) == INDEX_NONE))
366     Вызывает Table->OnDataTableChanged().AddUObject(this, &UCompositeDataTable::OnParentTablesUpdated, EPropertyChangeType::Unspecified)
370 Записывает в OldParentTables значение ParentTables
372 Записывает в bUpdatingParentTables значение false
```

<a id="sym-1323706"></a>

## IComputeTaskWorker::SubmitWork

Source/Runtime/Engine/Private/ComputeWorkerInterface.cpp, строка 6 · function

```
void IComputeTaskWorker::SubmitWork(FRDGBuilder & GraphBuilder,FName InExecutionGroupName,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 6–18

```
8 Объявляет — FComputeContext Context = FComputeContext { .GraphBuilder = GraphBuilder, .ExecutionGroupName = InExecutionGroupName, .FeatureLevel = InFeatureLevel, .Scene = nullptr, .View = nullptr, };
17 Вызывает SubmitWork(Context)
```

<a id="sym-1323707"></a>

## FlushResourceStreaming

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 61 · function

```
void FlushResourceStreaming()
```

AST · строки 61–65

```
63 Операция — RETURN_IF_EXIT_REQUESTED
64 Вызывает IStreamingManager::Get().BlockTillAllRequestsFinished()
```

<a id="sym-1323708"></a>

## FTrackedRenderAssetEvent::FTrackedRenderAssetEvent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 77 · function

```
FTrackedRenderAssetEvent::FTrackedRenderAssetEvent(TCHAR * InAssetName=NULL)
```

AST · строки 77–85

```
78 Инициализирует — : RenderAssetName(InAssetName) , NumResidentMips(0) , NumRequestedMips(0) , WantedMips(0) , Timestamp(0.0f) , BoostFactor(1.0f)
84 Пустое тело функции.
```

<a id="sym-1323709"></a>

## FTrackedRenderAssetEvent::FTrackedRenderAssetEvent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 86 · function

```
FTrackedRenderAssetEvent::FTrackedRenderAssetEvent(const FString & InAssetNameString)
```

AST · строки 86–94

```
87 Инициализирует — : RenderAssetName(InAssetNameString) , NumResidentMips(0) , NumRequestedMips(0) , WantedMips(0) , Timestamp(0.0f) , BoostFactor(1.0f)
93 Пустое тело функции.
```

<a id="sym-1323710"></a>

## TrackRenderAssetInit

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 119 · function

```
void TrackRenderAssetInit()
```

AST · строки 119–136

```
121 Если ( GConfig && GConfig->IsReadyForUse() )
123   Вызывает GTrackedRenderAssetNames.Empty()
124   Записывает в GTrackedRenderAssetsInitialized значение true
125   Вызывает GConfig->GetArray(TEXT("RenderAssetTracking"), TEXT("RenderAssetName"), GTrackedRenderAssetNames, GEngineIni)
126   Объявляет — TArray<FString> Tmp;
127   Вызывает GConfig->GetArray( TEXT("TextureTracking"), TEXT("TextureName"), Tmp, GEngineIni )
128   Если (Tmp.Num() > 0)
130     Вызывает GTrackedRenderAssetNames.Append(MoveTemp(Tmp))
131     Вызывает check(!Tmp.Num())
132     Вызывает GConfig->SetArray(TEXT("TextureTracking"), TEXT("TextureName"), Tmp, GEngineIni)
133     Вызывает GConfig->SetArray(TEXT("RenderAssetTracking"), TEXT("RenderAssetName"), GTrackedRenderAssetNames, GEngineIni)
```

<a id="sym-1323711"></a>

## TrackRenderAsset

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 144 · function

```
bool TrackRenderAsset(const FString & AssetName)
```

AST · строки 144–162

```
146 Если ( GConfig && AssetName.Len() > 0 )
148   Цикл — for ( int32 TrackedAssetIndex=0; TrackedAssetIndex < GTrackedRenderAssetNames.Num(); ++TrackedAssetIndex)
150     Объявляет — const FString& TrackedAssetName = GTrackedRenderAssetNames[TrackedAssetIndex];
151     Если ( FCString::Stricmp(*AssetName, *TrackedAssetName) == 0 )
153       Возвращает false
157   Вызывает GTrackedRenderAssetNames.Add( *AssetName )
158   Вызывает GConfig->SetArray( TEXT("RenderAssetTracking"), TEXT("RenderAssetName"), GTrackedRenderAssetNames, GEngineIni )
159   Возвращает true
161 Возвращает false
```

<a id="sym-1323712"></a>

## UntrackRenderAsset

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 171 · function

```
bool UntrackRenderAsset(const FString & AssetName)
```

AST · строки 171–193

```
173 Если ( GConfig && AssetName.Len() > 0 )
175   Объявляет — int32 TrackedAssetIndex = 0;
176   Цикл — for ( ; TrackedAssetIndex < GTrackedRenderAssetNames.Num(); ++TrackedAssetIndex)
178     Объявляет — const FString& TrackedAssetName = GTrackedRenderAssetNames[TrackedAssetIndex];
179     Если ( FCString::Stricmp(*AssetName, *TrackedAssetName) == 0 )
181       Выходит из ближайшего цикла или switch — break;
184   Если ( TrackedAssetIndex < GTrackedRenderAssetNames.Num() )
186     Вызывает GTrackedRenderAssetNames.RemoveAt( TrackedAssetIndex )
187     Вызывает GConfig->SetArray( TEXT("RenderAssetTracking"), TEXT("RenderAssetName"), GTrackedRenderAssetNames, GEngineIni )
189     Возвращает true
192 Возвращает false
```

<a id="sym-1323713"></a>

## ListTrackedRenderAssets

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 201 · function

```
void ListTrackedRenderAssets(FOutputDevice & Ar,int32 NumAssets)
```

AST · строки 201–210

```
203 Записывает в NumAssets значение (NumAssets > 0) ? FMath::Min(NumAssets, GTrackedRenderAssetNames.Num()) : GTrackedRenderAssetNames.Num()
204 Цикл — for ( int32 TrackedAssetIndex=0; TrackedAssetIndex < NumAssets; ++TrackedAssetIndex )
206   Объявляет — const FString& TrackedAssetName = GTrackedRenderAssetNames[TrackedAssetIndex];
207   Вызывает Ar.Log( TrackedAssetName )
209 Вызывает Ar.Logf( TEXT("%d render assets are being tracked."), NumAssets )
```

<a id="sym-1323714"></a>

## TrackRenderAssetEvent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 219 · function

```
bool TrackRenderAssetEvent(FStreamingRenderAsset * StreamingRenderAsset,UStreamableRenderAsset * RenderAsset,bool bForceMipLevelsToBeResident,const FRenderAssetStreamingManager * Manager)
```

AST · строки 219–299

```
222 Объявляет — const bool bIsDestroying = !StreamingRenderAsset;
223 Объявляет — const bool bEnableLogging = ENABLE_RENDER_ASSET_LOGGING;
226 Если ( !GTrackedRenderAssetsInitialized )
228   Вызывает TrackRenderAssetInit()
231 Объявляет — int32 NumTrackedAssets = GTrackedRenderAssetNames.Num();
232 Если (NumTrackedAssets && RenderAsset)
234   Объявляет — const FStreamableRenderResourceState ResourceState = RenderAsset->GetStreamableResourceState();
237   Объявляет — FString AssetNameString = RenderAsset->GetFullName();
238   Объявляет — const TCHAR* AssetName = *AssetNameString;
239   Цикл — for ( int32 TrackedAssetIndex=0; TrackedAssetIndex < NumTrackedAssets; ++TrackedAssetIndex )
241     Объявляет — const FString& TrackedAssetName = GTrackedRenderAssetNames[TrackedAssetIndex];
242     Если ( FCString::Stristr(AssetName, *TrackedAssetName) != NULL )
244       Если ( bEnableLogging )
247         Объявляет — FTrackedRenderAssetEvent* LastEvent = NULL;
248         Цикл — for ( int32 LastEventIndex=0; LastEventIndex < GTrackedRenderAssets.Num(); ++LastEventIndex )
250           Объявляет — FTrackedRenderAssetEvent* Event = &GTrackedRenderAssets[LastEventIndex];
251           Если ( FCString::Strcmp(AssetName, *Event->RenderAssetName) == 0 )
253             Записывает в LastEvent значение Event
254             Выходит из ближайшего цикла или switch — break;
258         Если ( LastEvent == NULL )
260           Объявляет — int32 NewIndex = GTrackedRenderAssets.Add(FTrackedRenderAssetEvent(AssetNameString));
261           Записывает в LastEvent значение &GTrackedRenderAssets[NewIndex]
264         Объявляет — int32 WantedMips = ResourceState.NumRequestedLODs;
265         Объявляет — float BoostFactor = 1.0f;
266         Объявляет — EStreamableRenderAssetType AssetType = EStreamableRenderAssetType::None;
267         Если ( StreamingRenderAsset )
269           Записывает в WantedMips значение StreamingRenderAsset->WantedMips
270           Записывает в BoostFactor значение StreamingRenderAsset->BoostFactor
271           Записывает в AssetType значение StreamingRenderAsset->RenderAssetType
274         Если ( LastEvent->NumResidentMips != ResourceState.NumResidentLODs || LastEvent->NumRequestedMips != ResourceState.NumRequestedLODs || LastEvent->WantedMips != WantedMips || LastEvent->BoostFactor != BoostFactor || bIsDestroying )
280           Записывает в GTrackedRenderAssetEventIndex значение (GTrackedRenderAssetEventIndex + 1) % NUM_TRACKEDRENDERASSETEVENTS
281           Объявляет — FTrackedRenderAssetEvent& NewEvent = GTrackedRenderAssetEvents[GTrackedRenderAssetEventIndex];
282           Записывает в NewEvent.RenderAssetName значение LastEvent->RenderAssetName
283           Записывает в NewEvent.NumResidentMips значение LastEvent->NumResidentMips = ResourceState.NumResidentLODs
284           Записывает в NewEvent.NumRequestedMips значение LastEvent->NumRequestedMips = ResourceState.NumResidentLODs
285           Записывает в NewEvent.WantedMips значение LastEvent->WantedMips = WantedMips
286           Записывает в NewEvent.Timestamp значение LastEvent->Timestamp = float(FPlatformTime::Seconds() - GStartTime)
287           Записывает в NewEvent.BoostFactor значение LastEvent->BoostFactor = BoostFactor
288           Вызывает UE_LOGF(LogContentStreaming, Log, "%ls: \"%ls\", ResidentMips: %d/%d, RequestedMips: %d, WantedMips: %d, Boost: %.1f (%ls)", FStreamingRenderAsset::GetStreamingAssetTypeStr(AssetType), AssetName, LastEvent->NumResidentMips, ResourceState.MaxNumLODs, bIsDestroying ? 0 : LastEvent->NumRequestedMips, LastEvent->WantedMips, BoostFactor, bIsDestroying ? TEXT("DESTROYED") : TEXT("updated") )
294       Возвращает true
298 Возвращает false
```

<a id="sym-1323715"></a>

## TrackRenderAsset

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 302 · function

```
bool TrackRenderAsset(const FString & AssetName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–305

```
304 Возвращает false
```

<a id="sym-1323716"></a>

## UntrackRenderAsset

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 306 · function

```
bool UntrackRenderAsset(const FString & AssetName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–309

```
308 Возвращает false
```

<a id="sym-1323717"></a>

## ListTrackedRenderAssets

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 310 · function

```
void ListTrackedRenderAssets(FOutputDevice & Ar,int32 NumAssets)
```

AST · строки 310–312

```
311 Пустое тело функции.
```

<a id="sym-1323718"></a>

## TrackRenderAssetEvent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 313 · function

```
bool TrackRenderAssetEvent(FStreamingRenderAsset * StreamingRenderAsset,UStreamableRenderAsset * RenderAsset,bool bForceMipLevelsToBeResident,const FRenderAssetStreamingManager * Manager)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–316

```
315 Возвращает false
```

<a id="sym-1323719"></a>

## IStreamingManager::Get

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 325 · function

```
FStreamingManagerCollection & IStreamingManager::Get()
```

Границы Ctags с фрагментами · строки 325–341

```
327 Если (StreamingManagerCollection == nullptr)
329   Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
330   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
331   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
332   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
335   Операция — UE_AUTORTFM_OPEN { StreamingManagerCollection = new FStreamingManagerCollection(); }
340 Возвращает *StreamingManagerCollection
```

<a id="sym-1323720"></a>

## IStreamingManager::Get_Concurrent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 343 · function

```
FStreamingManagerCollection * IStreamingManager::Get_Concurrent()
```

AST · строки 343–353

```
345 Если (StreamingManagerCollection != (FStreamingManagerCollection*)-1)
347   Возвращает StreamingManagerCollection
349 Иначе
351   Возвращает nullptr
```

<a id="sym-1323721"></a>

## IStreamingManager::Shutdown

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 355 · function

```
void IStreamingManager::Shutdown()
```

AST · строки 355–362

```
357 Если (StreamingManagerCollection != nullptr)
359   Операция — delete StreamingManagerCollection
360   Записывает в StreamingManagerCollection значение (FStreamingManagerCollection*)-1
```

<a id="sym-1323722"></a>

## IStreamingManager::HasShutdown

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 364 · function

```
bool IStreamingManager::HasShutdown()
```

AST · строки 364–367

```
366 Возвращает (StreamingManagerCollection == nullptr) || (StreamingManagerCollection == (FStreamingManagerCollection*)-1)
```

<a id="sym-1323723"></a>

## IStreamingManager::AddViewInfoToArray

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 381 · function

```
void IStreamingManager::AddViewInfoToArray(TArray<FStreamingViewInfo> & ViewInfos,const FVector & ViewOrigin,float ScreenSize,float FOVScreenSize,float BoostFactor,bool bOverrideLocation,float Duration,TWeakObjectPtr<AActor> InActorToBoost,TWeakObjectPtr<UWorld> InWorld)
```

AST · строки 381–405

```
384 Объявляет — bool bShouldAddView = true;
385 Цикл — for ( int32 ViewIndex=0; ViewIndex < ViewInfos.Num(); ++ViewIndex )
387   Объявляет — FStreamingViewInfo& ViewInfo = ViewInfos[ ViewIndex ];
388   Если ( ViewOrigin.Equals( ViewInfo.ViewOrigin, 0.5f ) && FMath::IsNearlyEqual( ScreenSize, ViewInfo.ScreenSize ) && FMath::IsNearlyEqual( FOVScreenSize, ViewInfo.FOVScreenSize ) && ViewInfo.bOverrideLocation == bOverrideLocation )
394     Записывает в ViewInfo.Duration значение Duration
396     Записывает в ViewInfo.BoostFactor значение FMath::IsNearlyEqual(BoostFactor, 1.0f) ? ViewInfo.BoostFactor : BoostFactor
397     Записывает в bShouldAddView значение false
401 Если ( bShouldAddView )
403   Операция — new (ViewInfos) FStreamingViewInfo( ViewOrigin, ScreenSize, FOVScreenSize, BoostFactor, bOverrideLocation, Duration, InActorToBoost, InWorld )
```

<a id="sym-1323724"></a>

## IStreamingManager::RemoveViewInfoFromArray

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 413 · function

```
void IStreamingManager::RemoveViewInfoFromArray(TArray<FStreamingViewInfo> & ViewInfos,const FVector & ViewOrigin)
```

AST · строки 413–423

```
415 Цикл — for ( int32 ViewIndex=0; ViewIndex < ViewInfos.Num(); ++ViewIndex )
417   Объявляет — FStreamingViewInfo& ViewInfo = ViewInfos[ ViewIndex ];
418   Если ( ViewOrigin.Equals( ViewInfo.ViewOrigin, 0.5f ) )
420     Вызывает ViewInfos.RemoveAtSwap( ViewIndex-- )
```

<a id="sym-1323725"></a>

## IStreamingManager::SetupViewInfos

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 435 · function

```
void IStreamingManager::SetupViewInfos(float DeltaTime)
```

AST · строки 435–586

```
438 Вызывает CurrentViewInfos.Empty( PendingViewInfos.Num() + LastingViewInfos.Num() + SecondaryLocations.Num() )
440 Объявляет — bool bHaveMultiplePlayerViews = (PendingViewInfos.Num() > 1) ? true : false;
443 Объявляет — float ScreenSize = 1280.0f;
444 Объявляет — float FOVScreenSize = ScreenSize / FMath::Tan( 80.0f * float(UE_PI) / 360.0f );
445 Если ( PendingViewInfos.Num() > 0 )
447   Записывает в ScreenSize значение PendingViewInfos[0].ScreenSize
448   Записывает в FOVScreenSize значение PendingViewInfos[0].FOVScreenSize
450 Иначе
450   Если ( LastingViewInfos.Num() > 0 )
452     Записывает в ScreenSize значение LastingViewInfos[0].ScreenSize
453     Записывает в FOVScreenSize значение LastingViewInfos[0].FOVScreenSize
459 Объявляет — const bool bPendingRemoveViewsBackup = bPendingRemoveViews;
460 Записывает в bPendingRemoveViews значение false
462 Цикл — for ( int32 SecondaryLocationIndex=0; SecondaryLocationIndex < SecondaryLocations.Num(); SecondaryLocationIndex++ )
464   Объявляет — const FSecondaryLocation& SecondaryLocation = SecondaryLocations[ SecondaryLocationIndex ];
465   Вызывает AddViewInformation( SecondaryLocation.Location, ScreenSize, FOVScreenSize, SecondaryLocation.BoostFactor, SecondaryLocation.bOverrideLocation, SecondaryLocation.Duration )
468 Записывает в bPendingRemoveViews значение bPendingRemoveViewsBackup
472 Объявляет — float SplitScreenFactor = 1.0f;
474 Если ( bHaveMultiplePlayerViews && GEngine->HasMultipleLocalPlayers(NULL) )
476   Записывает в SplitScreenFactor значение 0.75f
480 Объявляет — bool bUseOverrideViews = false;
481 Объявляет — bool bIsMoviePlaying = false;
482 Если ( bIsMoviePlaying )
485   Цикл — for ( int32 ViewIndex=0; !bUseOverrideViews && ViewIndex < LastingViewInfos.Num(); ++ViewIndex )
487     Объявляет — const FStreamingViewInfo& ViewInfo = LastingViewInfos[ ViewIndex ];
488     Если ( ViewInfo.bOverrideLocation )
490       Записывает в bUseOverrideViews значение true
493   Цикл — for ( int32 ViewIndex=0; !bUseOverrideViews && ViewIndex < PendingViewInfos.Num(); ++ViewIndex )
495     Объявляет — const FStreamingViewInfo& ViewInfo = PendingViewInfos[ ViewIndex ];
496     Если ( ViewInfo.bOverrideLocation )
498       Записывает в bUseOverrideViews значение true
504 Цикл — for ( int32 ViewIndex=0; ViewIndex < LastingViewInfos.Num(); ++ViewIndex )
506   Объявляет — const FStreamingViewInfo& ViewInfo = LastingViewInfos[ ViewIndex ];
507   Если ( bUseOverrideViews == ViewInfo.bOverrideLocation )
509     Вызывает AddViewInfoToArray( CurrentViewInfos, ViewInfo.ViewOrigin, ViewInfo.ScreenSize * SplitScreenFactor, ViewInfo.FOVScreenSize, ViewInfo.BoostFactor, ViewInfo.bOverrideLocation, ViewInfo.Duration, ViewInfo.ActorToBoost, ViewInfo.World )
514 Цикл — for ( int32 ViewIndex=0; ViewIndex < PendingViewInfos.Num(); ++ViewIndex )
516   Объявляет — const FStreamingViewInfo& ViewInfo = PendingViewInfos[ ViewIndex ];
517   Если ( bUseOverrideViews == ViewInfo.bOverrideLocation )
519     Вызывает AddViewInfoToArray( CurrentViewInfos, ViewInfo.ViewOrigin, ViewInfo.ScreenSize * SplitScreenFactor, ViewInfo.FOVScreenSize, ViewInfo.BoostFactor, ViewInfo.bOverrideLocation, ViewInfo.Duration, ViewInfo.ActorToBoost, ViewInfo.World )
524 Цикл — for ( int32 ViewIndex=0; ViewIndex < LastingViewInfos.Num(); ++ViewIndex )
526   Объявляет — FStreamingViewInfo& ViewInfo = LastingViewInfos[ ViewIndex ];
527   Обновляет ViewInfo.Duration операцией -= с DeltaTime
530   Если ( ViewInfo.Duration <= 0.0f )
532     Вызывает LastingViewInfos.RemoveAtSwap( ViewIndex-- )
536 Ветка препроцессора — #if STREAMING_LOG_VIEWCHANGES
539   Цикл — for ( int32 ViewIndex = 0; ViewIndex < CurrentViewInfos.Num(); ++ViewIndex )
541     Объявляет — FStreamingViewInfo& ViewInfo = CurrentViewInfos[ViewIndex];
542     Объявляет — bool bFound = false;
543     Цикл — for ( int32 PrevView=0; PrevView < GPrevViewLocations.Num(); ++PrevView )
545       Если ( (ViewInfo.ViewOrigin - GPrevViewLocations[PrevView].ViewOrigin).SizeSquared() < 10000.0f )
547         Записывает в bFound значение true
548         Выходит из ближайшего цикла или switch — break;
551     Если ( !bFound )
553       Вызывает UE_LOGF(LogContentStreaming, Log, "Adding location: X=%.1f, Y=%.1f, Z=%.1f (override=%d, boost=%.1f)", ViewInfo.ViewOrigin.X, ViewInfo.ViewOrigin.Y, ViewInfo.ViewOrigin.Z, ViewInfo.bOverrideLocation, ViewInfo.BoostFactor )
558   Цикл — for ( int32 PrevView=0; PrevView < GPrevViewLocations.Num(); ++PrevView )
560     Объявляет — bool bFound = false;
561     Цикл — for ( int32 ViewIndex = 0; ViewIndex < CurrentViewInfos.Num(); ++ViewIndex )
563       Объявляет — FStreamingViewInfo& ViewInfo = CurrentViewInfos[ViewIndex];
564       Если ( (ViewInfo.ViewOrigin - GPrevViewLocations[PrevView].ViewOrigin).SizeSquared() < 10000.0f )
566         Записывает в bFound значение true
567         Выходит из ближайшего цикла или switch — break;
570     Если ( !bFound )
572       Объявляет — FStreamingViewInfo& PrevViewInfo = GPrevViewLocations[PrevView];
573       Вызывает UE_LOGF(LogContentStreaming, Log, "Removing location: X=%.1f, Y=%.1f, Z=%.1f (override=%d, boost=%.1f)", PrevViewInfo.ViewOrigin.X, PrevViewInfo.ViewOrigin.Y, PrevViewInfo.ViewOrigin.Z, PrevViewInfo.bOverrideLocation, PrevViewInfo.BoostFactor )
578   Вызывает GPrevViewLocations.Empty(CurrentViewInfos.Num())
579   Цикл — for ( int32 ViewIndex = 0; ViewIndex < CurrentViewInfos.Num(); ++ViewIndex )
581     Объявляет — FStreamingViewInfo& ViewInfo = CurrentViewInfos[ ViewIndex ];
582     Вызывает GPrevViewLocations.Add( ViewInfo )
```

<a id="sym-1323726"></a>

## IStreamingManager::AddViewInformation

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 599 · function

```
void IStreamingManager::AddViewInformation(const FVector & ViewOrigin,float ScreenSize,float FOVScreenSize,float BoostFactor,bool bOverrideLocation,float Duration,TWeakObjectPtr<AActor> InActorToBoost,TWeakObjectPtr<UWorld> InWorld)
```

AST · строки 599–636

```
602 Если ( FMath::Abs(ViewOrigin.X) < (1.0e+20f) && FMath::Abs(ViewOrigin.Y) < (1.0e+20f) && FMath::Abs(ViewOrigin.Z) < (1.0e+20f) )
604   Объявляет — const float MinBoost = CVarStreamingMinBoost.GetValueOnGameThread();
605   Объявляет — const float BoostScale = FMath::Max(CVarStreamingBoost.GetValueOnGameThread(),MinBoost);
606   Обновляет BoostFactor операцией *= с BoostScale
608   Если ( bPendingRemoveViews )
610     Записывает в bPendingRemoveViews значение false
613     Вызывает RemoveStreamingViews( RemoveStreamingViews_Normal )
617   Если ( Duration <= 0.0f )
619     Вызывает RemoveViewInfoFromArray( LastingViewInfos, ViewOrigin )
623   Если ( Duration > 0.0f )
625     Вызывает AddViewInfoToArray( LastingViewInfos, ViewOrigin, ScreenSize, FOVScreenSize, BoostFactor, bOverrideLocation, Duration, InActorToBoost, InWorld )
627   Иначе
629     Вызывает AddViewInfoToArray( PendingViewInfos, ViewOrigin, ScreenSize, FOVScreenSize, BoostFactor, bOverrideLocation, 0.0f, InActorToBoost, InWorld )
632 Иначе
634   Объявляет — int SetDebugBreakpointHere = 0;
```

<a id="sym-1323727"></a>

## IStreamingManager::AddViewLocation

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 647 · function

```
void IStreamingManager::AddViewLocation(const FVector & Location,float BoostFactor,bool bOverrideLocation,float Duration)
```

AST · строки 647–662

```
649 Объявляет — const float MinBoost = CVarStreamingMinBoost.GetValueOnGameThread();
650 Объявляет — const float BoostScale = FMath::Max(CVarStreamingBoost.GetValueOnGameThread(),MinBoost);
651 Обновляет BoostFactor операцией *= с BoostScale
653 Если ( bPendingRemoveViews )
655   Записывает в bPendingRemoveViews значение false
658   Вызывает RemoveStreamingViews( RemoveStreamingViews_Normal )
661 Операция — new (SecondaryLocations) FSecondaryLocation(Location, BoostFactor, bOverrideLocation, Duration )
```

<a id="sym-1323728"></a>

## IStreamingManager::RemoveStreamingViews

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 669 · function

```
void IStreamingManager::RemoveStreamingViews(ERemoveStreamingViews RemovalType)
```

AST · строки 669–677

```
671 Вызывает PendingViewInfos.Empty()
672 Вызывает SecondaryLocations.Empty()
673 Если ( RemovalType == RemoveStreamingViews_All )
675   Вызывает LastingViewInfos.Empty()
```

<a id="sym-1323729"></a>

## IStreamingManager::Tick

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 685 · function

```
void IStreamingManager::Tick(float DeltaTime,bool bProcessEverything)
```

AST · строки 685–693

```
687 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
689 Вызывает UpdateResourceStreaming( DeltaTime, bProcessEverything )
692 Записывает в bPendingRemoveViews значение true
```

<a id="sym-1323730"></a>

## IStreamingManager::StreamAllResources

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 695 · function

```
int32 IStreamingManager::StreamAllResources(float TimeLimit)
```

AST · строки 695–698

```
697 Возвращает 0
```

<a id="sym-1323731"></a>

## IRenderAssetStreamingManager::UpdateIndividualTexture

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 704 · function

```
void IRenderAssetStreamingManager::UpdateIndividualTexture(UTexture2D * Texture)
```

Передаёт управление UpdateIndividualRenderAsset с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает UpdateIndividualRenderAsset(Texture)
```

<a id="sym-1323732"></a>

## IRenderAssetStreamingManager::StreamOutTextureData

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 709 · function

```
bool IRenderAssetStreamingManager::StreamOutTextureData(int64 RequiredMemorySize)
```

Возвращает результат StreamOutRenderAssetData с аргументами RequiredMemorySize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–712

```
711 Возвращает StreamOutRenderAssetData(RequiredMemorySize)
```

<a id="sym-1323733"></a>

## IRenderAssetStreamingManager::AddStreamingTexture

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 714 · function

```
void IRenderAssetStreamingManager::AddStreamingTexture(UTexture2D * Texture)
```

Передаёт управление AddStreamingRenderAsset с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает AddStreamingRenderAsset(Texture)
```

<a id="sym-1323734"></a>

## IRenderAssetStreamingManager::RemoveStreamingTexture

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 719 · function

```
void IRenderAssetStreamingManager::RemoveStreamingTexture(UTexture2D * Texture)
```

Передаёт управление RemoveStreamingRenderAsset с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает RemoveStreamingRenderAsset(Texture)
```

<a id="sym-1323735"></a>

## IRenderAssetStreamingManager::PauseTextureStreaming

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 724 · function

```
void IRenderAssetStreamingManager::PauseTextureStreaming(bool bInShouldPause)
```

Передаёт управление PauseRenderAssetStreaming с аргументами bInShouldPause. Сам вызов записан как отдельная инструкция.

AST · строки 724–727

```
726 Вызывает PauseRenderAssetStreaming(bInShouldPause)
```

<a id="sym-1323736"></a>

## FStreamingManagerCollection::FStreamingManagerCollection

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 733 · function

```
FStreamingManagerCollection::FStreamingManagerCollection()
```

AST · строки 733–775

```
734 Инициализирует — : NumIterations(1) , DisableResourceStreamingCount(0) , LoadMapTimeLimit(5.0f) , RenderAssetStreamingManager(nullptr) PRAGMA_DISABLE_DEPRECATION_WARNINGS , NaniteCoarseMeshStreamingManager(nullptr)
742 Ветка препроцессора — #if PLATFORM_SUPPORTS_TEXTURE_STREAMING
744   Если ( FParse::Param( FCommandLine::Get(), TEXT( "NoTextureStreaming" ) ) )
746     Вызывает CVarSetTextureStreaming.AsVariable()->Set(0, ECVF_SetByCommandline)
750 Вызывает AddOrRemoveTextureStreamingManagerIfNeeded(true)
752 Если (FApp::CanEverRenderAudio())
754   Объявляет — FCachedAudioStreamingManagerParams Params = FPlatformCompressionUtilities::BuildCachedStreamingManagerParams();
755   Записывает в AudioStreamingManager значение new FCachedAudioStreamingManager(Params)
757 Иначе
760   Записывает в AudioStreamingManager значение new FDummyAudioStreamingManager()
763 Вызывает AddStreamingManager( AudioStreamingManager )
765 Записывает в AnimationStreamingManager значение new FAnimationStreamingManager()
766 Вызывает AddStreamingManager(AnimationStreamingManager)
768 Записывает в VirtualTextureStreamingManager значение new FVirtualTextureChunkStreamingManager()
769 Вызывает AddStreamingManager(VirtualTextureStreamingManager)
771 Если (FSimpleStreamableAssetManager::IsEnabled())
773   Вызывает FSimpleStreamableAssetManager::Init()
```

<a id="sym-1323737"></a>

## FStreamingManagerCollection::~FStreamingManagerCollection

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 777 · function

```
FStreamingManagerCollection::~FStreamingManagerCollection()
```

AST · строки 777–801

```
779 Если (FSimpleStreamableAssetManager::IsEnabled())
781   Вызывает FSimpleStreamableAssetManager::Shutdown()
784 Вызывает RemoveStreamingManager(VirtualTextureStreamingManager)
785 Операция — delete VirtualTextureStreamingManager
786 Записывает в VirtualTextureStreamingManager значение nullptr
788 Вызывает RemoveStreamingManager(AnimationStreamingManager)
789 Операция — delete AnimationStreamingManager
790 Записывает в AnimationStreamingManager значение nullptr
792 Вызывает RemoveStreamingManager(AudioStreamingManager)
793 Операция — delete AudioStreamingManager
794 Записывает в AudioStreamingManager значение nullptr
796 Вызывает RemoveStreamingManager(RenderAssetStreamingManager)
797 Операция — delete RenderAssetStreamingManager
798 Записывает в RenderAssetStreamingManager значение nullptr
800 Вызывает UE_CLOGF(StreamingManagers.Num() > 0, LogContentStreaming, Display, "There are %d unreleased StreamingManagers", StreamingManagers.Num())
```

<a id="sym-1323738"></a>

## FStreamingManagerCollection::SetNumIterationsForNextFrame

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 809 · function

```
void FStreamingManagerCollection::SetNumIterationsForNextFrame(int32 InNumIterations)
```

Выполняет присваивание NumIterations из InNumIterations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в NumIterations значение InNumIterations
```

<a id="sym-1323739"></a>

## FStreamingManagerCollection::Tick

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 820 · function

```
void FStreamingManagerCollection::Tick(float DeltaTime,bool bProcessEverything)
```

AST · строки 820–827

```
822 Вызывает LLM_SCOPE(ELLMTag::StreamingManager)
824 Вызывает AddOrRemoveTextureStreamingManagerIfNeeded()
826 Вызывает IStreamingManager::Tick(DeltaTime, bProcessEverything)
```

<a id="sym-1323740"></a>

## FStreamingManagerCollection::UpdateResourceStreaming

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 836 · function

```
void FStreamingManagerCollection::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST · строки 836–864

```
838 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamingManagerCollection::UpdateResourceStreaming)
839 Вызывает SetupViewInfos( DeltaTime )
842 Если (DisableResourceStreamingCount == 0)
844   Цикл — for( int32 Iteration=0; Iteration<NumIterations; Iteration++ )
848     Если ( Iteration > 0 )
850       Вызывает FlushRenderingCommands()
854     Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
856       Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
857       Вызывает StreamingManager->UpdateResourceStreaming( DeltaTime, bProcessEverything )
862   Записывает в NumIterations значение 1
```

<a id="sym-1323741"></a>

## FStreamingManagerCollection::StreamAllResources

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 872 · function

```
int32 FStreamingManagerCollection::StreamAllResources(float TimeLimit)
```

AST · строки 872–888

```
874 Вызывает FlushRenderingCommands()
876 Если (FMath::IsNearlyZero(TimeLimit))
878   Записывает в TimeLimit значение LoadMapTimeLimit
882 Вызывает UpdateResourceStreaming(0, true)
885 Объявляет — int32 NumPendingRequests = BlockTillAllRequestsFinished(TimeLimit, true);
887 Возвращает NumPendingRequests
```

<a id="sym-1323742"></a>

## FStreamingManagerCollection::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 897 · function

```
int32 FStreamingManagerCollection::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST · строки 897–909

```
899 Объявляет — int32 NumPendingRequests = 0;
902 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
904   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
905   Обновляет NumPendingRequests операцией += с StreamingManager->BlockTillAllRequestsFinished( TimeLimit, bLogResults )
908 Возвращает NumPendingRequests
```

<a id="sym-1323743"></a>

## FStreamingManagerCollection::GetNumWantingResources

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 912 · function

```
int32 FStreamingManagerCollection::GetNumWantingResources() const
```

AST · строки 912–924

```
914 Объявляет — int32 NumResourcesWantingStreaming = 0;
917 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
919   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
920   Обновляет NumResourcesWantingStreaming операцией += с StreamingManager->GetNumWantingResources()
923 Возвращает NumResourcesWantingStreaming
```

<a id="sym-1323744"></a>

## FStreamingManagerCollection::GetNumWantingResourcesID

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 932 · function

```
int32 FStreamingManagerCollection::GetNumWantingResourcesID() const
```

AST · строки 932–944

```
934 Объявляет — int32 NumWantingResourcesStreamingCounter = MAX_int32;
937 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
939   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
940   Записывает в NumWantingResourcesStreamingCounter значение FMath::Min( NumWantingResourcesStreamingCounter, StreamingManager->GetNumWantingResourcesID() )
943 Возвращает NumWantingResourcesStreamingCounter
```

<a id="sym-1323745"></a>

## FStreamingManagerCollection::CancelForcedResources

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 949 · function

```
void FStreamingManagerCollection::CancelForcedResources()
```

AST · строки 949–957

```
952 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
954   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
955   Вызывает StreamingManager->CancelForcedResources()
```

<a id="sym-1323746"></a>

## FStreamingManagerCollection::NotifyLevelChange

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 962 · function

```
void FStreamingManagerCollection::NotifyLevelChange()
```

AST · строки 962–970

```
965 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
967   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
968   Вызывает StreamingManager->NotifyLevelChange()
```

<a id="sym-1323747"></a>

## FStreamingManagerCollection::IsStreamingEnabled

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 972 · function

```
bool FStreamingManagerCollection::IsStreamingEnabled() const
```

Результат определяет оператор == для левого операнда DisableResourceStreamingCount и правого операнда 0.

AST · строки 972–975

```
974 Возвращает DisableResourceStreamingCount == 0
```

<a id="sym-1323748"></a>

## FStreamingManagerCollection::IsTextureStreamingEnabled

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 977 · function

```
bool FStreamingManagerCollection::IsTextureStreamingEnabled() const
```

Возвращает результат IsRenderAssetStreamingEnabled с аргументами EStreamableRenderAssetType::Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–980

```
979 Возвращает IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::Texture)
```

<a id="sym-1323749"></a>

## FStreamingManagerCollection::IsRenderAssetStreamingEnabled

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 982 · function

```
bool FStreamingManagerCollection::IsRenderAssetStreamingEnabled(EStreamableRenderAssetType FilteredAssetType) const
```

AST · строки 982–1000

```
984 Если (RenderAssetStreamingManager)
986   Выбор ветви — switch (FilteredAssetType)
988     Ветка EStreamableRenderAssetType::None
989       Возвращает true
990     Ветка EStreamableRenderAssetType::Texture
991       Возвращает FPlatformProperties::SupportsTextureStreaming()
992     Ветка EStreamableRenderAssetType::StaticMesh
993     Ветка EStreamableRenderAssetType::SkeletalMesh
994       Возвращает FPlatformProperties::SupportsMeshLODStreaming() && CVarMeshStreaming.GetValueOnAnyThread() != 0
995     Ветка default
996       Выходит из ближайшего цикла или switch — break;
999 Возвращает false
```

<a id="sym-1323750"></a>

## FStreamingManagerCollection::GetTextureStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1002 · function

```
IRenderAssetStreamingManager & FStreamingManagerCollection::GetTextureStreamingManager() const
```

Возвращает результат GetRenderAssetStreamingManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1002–1005

```
1004 Возвращает GetRenderAssetStreamingManager()
```

<a id="sym-1323751"></a>

## FStreamingManagerCollection::GetRenderAssetStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1007 · function

```
IRenderAssetStreamingManager & FStreamingManagerCollection::GetRenderAssetStreamingManager() const
```

Границы Ctags · строки 1007–1011

```
1009 Вызывает check(RenderAssetStreamingManager != 0)
1010 Возвращает *RenderAssetStreamingManager
```

<a id="sym-1323752"></a>

## FStreamingManagerCollection::GetAudioStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1013 · function

```
IAudioStreamingManager & FStreamingManagerCollection::GetAudioStreamingManager() const
```

Границы Ctags · строки 1013–1021

```
1015 Ветка препроцессора — #if WITH_EDITOR
1016   Объявляет — FScopeLock ScopeLock(&AudioStreamingManagerCriticalSection);
1019 Вызывает check(AudioStreamingManager)
1020 Возвращает *AudioStreamingManager
```

<a id="sym-1323753"></a>

## FStreamingManagerCollection::GetAnimationStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1023 · function

```
IAnimationStreamingManager & FStreamingManagerCollection::GetAnimationStreamingManager() const
```

Границы Ctags · строки 1023–1027

```
1025 Вызывает check(AnimationStreamingManager)
1026 Возвращает *AnimationStreamingManager
```

<a id="sym-1323754"></a>

## FStreamingManagerCollection::GetVirtualTextureStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1029 · function

```
FVirtualTextureChunkStreamingManager & FStreamingManagerCollection::GetVirtualTextureStreamingManager() const
```

Границы Ctags · строки 1029–1033

```
1031 Вызывает check(VirtualTextureStreamingManager)
1032 Возвращает *VirtualTextureStreamingManager
```

<a id="sym-1323755"></a>

## FStreamingManagerCollection::GetNaniteCoarseMeshStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1036 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Nanite::FCoarseMeshStreamingManager * FStreamingManagerCollection::GetNaniteCoarseMeshStreamingManager() const
```

AST · строки 1036–1039

```
1038 Возвращает NaniteCoarseMeshStreamingManager
```

<a id="sym-1323756"></a>

## FStreamingManagerCollection::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1043 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FStreamingManagerCollection::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 1043–1051

```
1046 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1048   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1049   Вызывает StreamingManager->SetDisregardWorldResourcesForFrames(NumFrames)
```

<a id="sym-1323757"></a>

## FStreamingManagerCollection::AddStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1058 · function

```
void FStreamingManagerCollection::AddStreamingManager(IStreamingManager * StreamingManager)
```

Передаёт управление StreamingManagers.Add с аргументами  StreamingManager . Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает StreamingManagers.Add( StreamingManager )
```

<a id="sym-1323758"></a>

## FStreamingManagerCollection::RemoveStreamingManager

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1068 · function

```
void FStreamingManagerCollection::RemoveStreamingManager(IStreamingManager * StreamingManager)
```

Передаёт управление StreamingManagers.Remove с аргументами  StreamingManager . Сам вызов записан как отдельная инструкция.

AST · строки 1068–1071

```
1070 Вызывает StreamingManagers.Remove( StreamingManager )
```

<a id="sym-1323759"></a>

## FStreamingManagerCollection::DisableResourceStreaming

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1076 · function

```
void FStreamingManagerCollection::DisableResourceStreaming()
```

Передаёт управление FPlatformAtomics::InterlockedIncrement с аргументами &DisableResourceStreamingCount. Сам вызов записан как отдельная инструкция.

AST · строки 1076–1080

```
1079 Вызывает FPlatformAtomics::InterlockedIncrement(&DisableResourceStreamingCount)
```

<a id="sym-1323760"></a>

## FStreamingManagerCollection::EnableResourceStreaming

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1086 · function

```
void FStreamingManagerCollection::EnableResourceStreaming()
```

AST · строки 1086–1092

```
1089 Вызывает FPlatformAtomics::InterlockedDecrement(&DisableResourceStreamingCount)
1091 Вызывает checkf(DisableResourceStreamingCount >= 0, TEXT("Mismatched number of calls to FStreamingManagerCollection::DisableResourceStreaming/EnableResourceStreaming"))
```

<a id="sym-1323761"></a>

## FStreamingManagerCollection::Exec

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1101 · function

```
bool FStreamingManagerCollection::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1101–1113

```
1104 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1106   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1107   Если ( StreamingManager->Exec( InWorld, Cmd, Ar ) )
1109     Возвращает true
1112 Возвращает false
```

<a id="sym-1323762"></a>

## FStreamingManagerCollection::AddLevel

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1116 · function

```
void FStreamingManagerCollection::AddLevel(ULevel * Level)
```

AST · строки 1116–1128

```
1118 Ветка препроцессора — #if STREAMING_LOG_LEVELS
1119   Вызывает UE_LOGF(LogContentStreaming, Log, "FStreamingManagerCollection::AddLevel(\"%ls\")", *Level->GetOutermost()->GetName())
1123 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1125   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1126   Вызывает StreamingManager->AddLevel( Level )
```

<a id="sym-1323763"></a>

## FStreamingManagerCollection::RemoveLevel

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1131 · function

```
void FStreamingManagerCollection::RemoveLevel(ULevel * Level)
```

AST · строки 1131–1143

```
1133 Ветка препроцессора — #if STREAMING_LOG_LEVELS
1134   Вызывает UE_LOGF(LogContentStreaming, Log, "FStreamingManagerCollection::RemoveLevel(\"%ls\")", *Level->GetOutermost()->GetName())
1138 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1140   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1141   Вызывает StreamingManager->RemoveLevel( Level )
```

<a id="sym-1323764"></a>

## FStreamingManagerCollection::NotifyLevelOffset

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1145 · function

```
void FStreamingManagerCollection::NotifyLevelOffset(ULevel * Level,const FVector & Offset)
```

AST · строки 1145–1153

```
1148 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1150   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1151   Вызывает StreamingManager->NotifyLevelOffset( Level, Offset )
```

<a id="sym-1323765"></a>

## FStreamingManagerCollection::NotifyActorDestroyed

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1156 · function

```
void FStreamingManagerCollection::NotifyActorDestroyed(AActor * Actor)
```

AST · строки 1156–1164

```
1159 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1161   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1162   Вызывает StreamingManager->NotifyActorDestroyed( Actor )
```

<a id="sym-1323766"></a>

## FStreamingManagerCollection::NotifyPrimitiveDetached

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1167 · function

```
void FStreamingManagerCollection::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

AST · строки 1167–1175

```
1170 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1172   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1173   Вызывает StreamingManager->NotifyPrimitiveDetached( Primitive )
```

<a id="sym-1323767"></a>

## FStreamingManagerCollection::NotifyPrimitiveUpdated

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1178 · function

```
void FStreamingManagerCollection::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

AST · строки 1178–1186

```
1181 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1183   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1184   Вызывает StreamingManager->NotifyPrimitiveUpdated( Primitive )
```

<a id="sym-1323768"></a>

## FStreamingManagerCollection::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1189 · function

```
void FStreamingManagerCollection::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

AST · строки 1189–1197

```
1192 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1194   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1195   Вызывает StreamingManager->NotifyPrimitiveUpdated_Concurrent( Primitive )
```

<a id="sym-1323769"></a>

## FStreamingManagerCollection::PropagateLightingScenarioChange

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1199 · function

```
void FStreamingManagerCollection::PropagateLightingScenarioChange()
```

AST · строки 1199–1207

```
1202 Цикл — for( int32 ManagerIndex=0; ManagerIndex<StreamingManagers.Num(); ManagerIndex++ )
1204   Объявляет — IStreamingManager* StreamingManager = StreamingManagers[ManagerIndex];
1205   Вызывает StreamingManager->PropagateLightingScenarioChange()
```

<a id="sym-1323770"></a>

## FStreamingManagerCollection::OnAudioStreamingParamsChanged

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1211 · function

```
void FStreamingManagerCollection::OnAudioStreamingParamsChanged()
```

AST · строки 1211–1237

```
1214 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1215 Объявляет — TArray<FAudioDevice*> AudioDevices = DeviceManager->GetAudioDevices();
1216 Перебор — for (FAudioDevice* AudioDevice : AudioDevices)
1218   Если (AudioDevice)
1220     Вызывает AudioDevice->StopAllSounds(true)
1224 Объявляет — FScopeLock ScopeLock(&AudioStreamingManagerCriticalSection);
1226 Вызывает RemoveStreamingManager(AudioStreamingManager)
1228 Операция — delete AudioStreamingManager
1229 Записывает в AudioStreamingManager значение nullptr
1232 Вызывает FPlatformCompressionUtilities::RecacheCookOverrides()
1235 Объявляет — FCachedAudioStreamingManagerParams Params = FPlatformCompressionUtilities::BuildCachedStreamingManagerParams();
1236 Вызывает AddStreamingManager(new FCachedAudioStreamingManager(Params))
```

<a id="sym-1323771"></a>

## FStreamingManagerCollection::AddOrRemoveTextureStreamingManagerIfNeeded

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1240 · function

```
void FStreamingManagerCollection::AddOrRemoveTextureStreamingManagerIfNeeded(bool bIsInit)
```

AST · строки 1240–1319

```
1242 Объявляет — bool bUseTextureStreaming = false;
1244 Ветка препроцессора — #if PLATFORM_SUPPORTS_TEXTURE_STREAMING
1246   Записывает в bUseTextureStreaming значение CVarSetTextureStreaming.GetValueOnGameThread() != 0
1249   Если ( !GRHISupportsTextureStreaming || IsRunningDedicatedServer() )
1251     Если (bUseTextureStreaming)
1253       Записывает в bUseTextureStreaming значение false
1256       Вызывает CVarSetTextureStreaming.AsVariable()->Set(0, ECVF_SetByCode)
1261 Если ( bUseTextureStreaming )
1264   Если ( !RenderAssetStreamingManager )
1266     Вызывает FlushRenderingCommands()
1268     Вызывает GConfig->GetFloat( TEXT("TextureStreaming"), TEXT("LoadMapTimeLimit"), LoadMapTimeLimit, GEngineIni )
1270     Записывает в RenderAssetStreamingManager значение new FRenderAssetStreamingManager()
1271     Вызывает AddStreamingManager( RenderAssetStreamingManager )
1277     Если ( !bIsInit )
1279       Цикл — for( TObjectIterator<UStreamableRenderAsset>It; It; ++It )
1281         Вызывает It->LinkStreaming()
1286 Иначе
1289   Если ( RenderAssetStreamingManager )
1291     Вызывает FlushRenderingCommands()
1292     Вызывает RenderAssetStreamingManager->BlockTillAllRequestsFinished()
1295     Цикл — for( TObjectIterator<UStreamableRenderAsset>It; It; ++It )
1297       Если (It->IsStreamable())
1300         Вызывает It->SetForceMipLevelsToBeResident(30.f, 0xFFFFFFFF)
1301         Вызывает It->StreamIn(FStreamableRenderResourceState::MAX_LOD_COUNT, true)
1304     Вызывает RenderAssetStreamingManager->BlockTillAllRequestsFinished()
1306     Цикл — for( TObjectIterator<UStreamableRenderAsset>It; It; ++It )
1308       Вызывает It->UnlinkStreaming()
1312     Вызывает UnhashUnreachableObjects(false)
1314     Вызывает RemoveStreamingManager(RenderAssetStreamingManager)
1315     Операция — delete RenderAssetStreamingManager
1316     Записывает в RenderAssetStreamingManager значение nullptr
```

<a id="sym-1323772"></a>

## operator <<

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1332 · function

```
FArchive & operator <<(FArchive & Ar,FStreamableTextureInstance & TextureInstance)
```

Границы Ctags · строки 1332–1359

```
1334 Если (Ar.UEVer() >= VER_UE4_STREAMABLE_TEXTURE_AABB)
1336   Операция — Ar << TextureInstance.Bounds
1338 Иначе
1338   Если (Ar.IsLoading())
1340     Объявляет — FSphere BoundingSphere;
1341     Операция — Ar << BoundingSphere
1342     Записывает в TextureInstance.Bounds значение FBoxSphereBounds(BoundingSphere)
1345 Если (Ar.UEVer() >= VER_UE4_STREAMABLE_TEXTURE_MIN_MAX_DISTANCE)
1347   Операция — Ar << TextureInstance.MinDistance
1348   Операция — Ar << TextureInstance.MaxDistance
1350 Иначе
1350   Если (Ar.IsLoading())
1352     Записывает в TextureInstance.MinDistance значение 0
1353     Записывает в TextureInstance.MaxDistance значение FLT_MAX
1356 Операция — Ar << TextureInstance.TexelFactor
1358 Возвращает Ar
```

<a id="sym-1323773"></a>

## operator <<

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1368 · function

```
FArchive & operator <<(FArchive & Ar,FDynamicTextureInstance & TextureInstance)
```

Границы Ctags · строки 1368–1377

```
1370 Объявляет — FStreamableTextureInstance& Super = TextureInstance;
1371 Операция — Ar << Super
1373 Операция — Ar << TextureInstance.Texture
1374 Операция — Ar << TextureInstance.bAttached
1375 Операция — Ar << TextureInstance.OriginalRadius
1376 Возвращает Ar
```

<a id="sym-1323774"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1383 · function

```
FAudioChunkHandle::FAudioChunkHandle()
```

AST · строки 1383–1392

```
1384 Инициализирует — : CachedData(nullptr) , CachedDataNumBytes(0) , ChunkIndex(INDEX_NONE) #if WITH_EDITOR , CorrespondingWave(nullptr) , ChunkRevision(INDEX_NONE)
1391 Пустое тело функции.
```

<a id="sym-1323775"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1394 · function

```
FAudioChunkHandle::FAudioChunkHandle(const uint8 * InData,uint32 NumBytes,const TSharedRef<const FSoundWaveData> & InSoundWave,const FName & SoundWaveName,uint32 InChunkIndex,uint64 InCacheLookupID)
```

AST · строки 1394–1405

```
1395 Инициализирует — : CachedData(InData) , CachedDataNumBytes(NumBytes) , CorrespondingWaveName(SoundWaveName) , CorrespondingWaveGuid(InSoundWave->GetGUID()) , ChunkIndex(InChunkIndex) #if WITH_EDITOR , CorrespondingWave(InSoundWave) , ChunkRevision(InSoundWave->GetCurrentChunkRevision())
1404 Пустое тело функции.
```

<a id="sym-1323776"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1407 · function

```
FAudioChunkHandle::FAudioChunkHandle(const FAudioChunkHandle & Other)
```

AST · строки 1407–1411

```
1408 Инициализирует — : FAudioChunkHandle()
1410 Записывает в *this значение Other
```

<a id="sym-1323777"></a>

## FAudioChunkHandle::FAudioChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1413 · function

```
FAudioChunkHandle::FAudioChunkHandle(FAudioChunkHandle && Other)
```

AST · строки 1413–1417

```
1414 Инициализирует — : FAudioChunkHandle()
1416 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1323778"></a>

## FAudioChunkHandle::operator =

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1419 · function

```
FAudioChunkHandle & FAudioChunkHandle::operator =(FAudioChunkHandle && Other)
```

Границы Ctags · строки 1419–1450

```
1422 Если (IsValid())
1424   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveReferenceToChunk(*this)
1427 Записывает в CachedData значение Other.CachedData
1428 Записывает в CachedDataNumBytes значение Other.CachedDataNumBytes
1429 Записывает в CorrespondingWaveName значение Other.CorrespondingWaveName
1430 Записывает в CorrespondingWaveGuid значение Other.CorrespondingWaveGuid
1431 Записывает в ChunkIndex значение Other.ChunkIndex
1432 Ветка препроцессора — #if WITH_EDITOR
1433   Записывает в CorrespondingWave значение MoveTemp(Other.CorrespondingWave)
1434   Записывает в ChunkRevision значение Other.ChunkRevision
1439 Записывает в Other.CachedData значение nullptr
1440 Записывает в Other.CachedDataNumBytes значение 0
1441 Записывает в Other.CorrespondingWaveName значение FName()
1442 Записывает в Other.CorrespondingWaveGuid значение FGuid()
1443 Записывает в Other.ChunkIndex значение INDEX_NONE
1444 Ветка препроцессора — #if WITH_EDITOR
1445   Записывает в Other.CorrespondingWave значение nullptr
1446   Записывает в Other.ChunkRevision значение INDEX_NONE
1449 Возвращает *this
```

<a id="sym-1323779"></a>

## FAudioChunkHandle::operator =

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1452 · function

```
FAudioChunkHandle & FAudioChunkHandle::operator =(const FAudioChunkHandle & Other)
```

Границы Ctags · строки 1452–1477

```
1455 Если (IsValid())
1457   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveReferenceToChunk(*this)
1460 Записывает в CachedData значение Other.CachedData
1461 Записывает в CachedDataNumBytes значение Other.CachedDataNumBytes
1462 Записывает в CorrespondingWaveName значение Other.CorrespondingWaveName
1463 Записывает в CorrespondingWaveGuid значение Other.CorrespondingWaveGuid
1464 Записывает в ChunkIndex значение Other.ChunkIndex
1465 Ветка препроцессора — #if WITH_EDITOR
1466   Записывает в CorrespondingWave значение Other.CorrespondingWave
1467   Записывает в ChunkRevision значение Other.ChunkRevision
1470 Если (IsValid())
1473   Вызывает IStreamingManager::Get().GetAudioStreamingManager().AddReferenceToChunk(*this)
1476 Возвращает *this
```

<a id="sym-1323780"></a>

## FAudioChunkHandle::~FAudioChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1479 · function

```
FAudioChunkHandle::~FAudioChunkHandle()
```

AST · строки 1479–1485

```
1481 Если (IsValid())
1483   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveReferenceToChunk(*this)
```

<a id="sym-1323781"></a>

## FAudioChunkHandle::GetData

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1487 · function

```
const uint8 * FAudioChunkHandle::GetData() const
```

AST · строки 1487–1490

```
1489 Возвращает CachedData
```

<a id="sym-1323782"></a>

## FAudioChunkHandle::Num

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1492 · function

```
uint32 FAudioChunkHandle::Num() const
```

AST · строки 1492–1495

```
1494 Возвращает CachedDataNumBytes
```

<a id="sym-1323783"></a>

## FAudioChunkHandle::IsValid

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1497 · function

```
bool FAudioChunkHandle::IsValid() const
```

AST · строки 1497–1500

```
1499 Возвращает (nullptr != GetData())
```

<a id="sym-1323784"></a>

## FAudioChunkHandle::IsStale

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1503 · function

```
bool FAudioChunkHandle::IsStale() const
```

AST · строки 1503–1516

```
1505 Объявляет — TSharedPtr<const FSoundWaveData, ESPMode::ThreadSafe> SoundWaveDataPtr = CorrespondingWave.Pin();
1507 Если (SoundWaveDataPtr.IsValid())
1510   Возвращает ChunkRevision != SoundWaveDataPtr->GetCurrentChunkRevision()
1512 Иначе
1514   Возвращает false
```

<a id="sym-1323785"></a>

## IAudioStreamingManager::RequestChunk

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1519 · function

```
bool IAudioStreamingManager::RequestChunk(const TSharedRef<const FSoundWaveData> & SoundWave,uint32 ChunkIndex,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted,ENamedThreads::Type ThreadToCallOnLoadCompletedOn,bool bForImmediatePlayback)
```

AST с фрагментами · строки 1519–1532

```
1522 Объявляет — static bool bDidWarn = false;
1523 Если (!bDidWarn)
1525   Вызывает UE_LOG(LogContentStreaming, Warning, TEXT("This virtual function must be overridden, and will be pure virtual in a future release."))
1526   Записывает в bDidWarn значение true
1529 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RequestChunk(FSoundWaveProxy::CreateNonUpdatingCopy(SoundWave), ChunkIndex, OnLoadCompleted, ThreadToCallOnLoadCompletedOn, bForImmediatePlayback);
1531 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1323786"></a>

## IAudioStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1534 · function

```
FAudioChunkHandle IAudioStreamingManager::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & SoundWave,uint32 ChunkIndex,bool bBlockForLoad,bool bForImmediatePlayback) const
```

AST с фрагментами · строки 1534–1546

```
1536 Объявляет — static bool bDidWarn = false;
1537 Если (!bDidWarn)
1539   Вызывает UE_LOG(LogContentStreaming, Warning, TEXT("This virtual function must be overridden, and will be pure virtual in a future release."))
1540   Записывает в bDidWarn значение true
1543 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetLoadedChunk(FSoundWaveProxy::CreateNonUpdatingCopy(SoundWave), ChunkIndex, bBlockForLoad, bForImmediatePlayback);
1545 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1323787"></a>

## IAudioStreamingManager::HandleStarvation

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1548 · function

```
void IAudioStreamingManager::HandleStarvation(const TSharedPtr<FSoundWaveProxy> & SoundWave,const uint32 ChunkIndex,const uint32 InBytesProduced,const uint32 InBytesExpected)
```

AST · строки 1548–1555

```
1551 Если (ensure(SoundWave.IsValid()))
1553   Вызывает HandleStarvation(SoundWave->GetSoundWaveDataRef(), ChunkIndex, InBytesProduced, InBytesExpected)
```

<a id="sym-1323788"></a>

## IAudioStreamingManager::BuildChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1557 · function

```
FAudioChunkHandle IAudioStreamingManager::BuildChunkHandle(const uint8 * InData,uint32 NumBytes,const TSharedRef<const FSoundWaveData> & InSoundWaveData,const FName & SoundWaveName,uint32 InChunkIndex,uint64 InCacheLookupID)
```

Возвращает результат FAudioChunkHandle с аргументами InData, NumBytes, InSoundWaveData, SoundWaveName, InChunkIndex, InCacheLookupID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1557–1560

```
1559 Возвращает FAudioChunkHandle(InData, NumBytes, InSoundWaveData, SoundWaveName, InChunkIndex, InCacheLookupID)
```

<a id="sym-1323789"></a>

## IAudioStreamingManager::BuildChunkHandle

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1562 · function

```
FAudioChunkHandle IAudioStreamingManager::BuildChunkHandle(const uint8 * InData,uint32 NumBytes,const FSoundWaveProxyPtr & InSoundWave,const FName & SoundWaveName,uint32 InChunkIndex,uint64 CacheLookupID)
```

AST · строки 1562–1571

```
1565 Если (ensure(InSoundWave.IsValid()))
1567   Возвращает BuildChunkHandle(InData, NumBytes, InSoundWave->GetSoundWaveDataRef(), SoundWaveName, InChunkIndex, CacheLookupID)
1570 Возвращает {}
```

<a id="sym-1323790"></a>

## IAudioStreamingManager::LogWarning

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1573 · function

```
void IAudioStreamingManager::LogWarning()
```

Передаёт управление UE_LOGF с аргументами LogContentStreaming, Warning, "This function is now deprecated on IAudioStreamingManager and no-ops.". Сам вызов записан как отдельная инструкция.

AST · строки 1573–1576

```
1575 Вызывает UE_LOGF(LogContentStreaming, Warning, "This function is now deprecated on IAudioStreamingManager and no-ops.")
```

<a id="sym-1323791"></a>

## IStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1578 · function

```
void IStreamingManager::NotifyPrimitiveDetached(const UPrimitiveComponent * Primitive)
```

AST · строки 1578–1581

```
1580 Вызывает NotifyPrimitiveDetached(Primitive->GetPrimitiveComponentInterface())
```

<a id="sym-1323792"></a>

## IStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1583 · function

```
void IStreamingManager::NotifyPrimitiveUpdated(const UPrimitiveComponent * Primitive)
```

AST · строки 1583–1586

```
1585 Вызывает NotifyPrimitiveUpdated(Primitive->GetPrimitiveComponentInterface())
```

<a id="sym-1323793"></a>

## IStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Private/ContentStreaming.cpp, строка 1588 · function

```
void IStreamingManager::NotifyPrimitiveUpdated_Concurrent(const UPrimitiveComponent * Primitive)
```

AST · строки 1588–1591

```
1590 Вызывает NotifyPrimitiveUpdated_Concurrent(Primitive->GetPrimitiveComponentInterface())
```

<a id="sym-1323794"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Controller.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogController)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1323795"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Controller.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogPath)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1323796"></a>

## AController::AController

Source/Runtime/Engine/Private/Controller.cpp, строка 58 · function

```
AController::AController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–83

```
59 Инициализирует — : Super(ObjectInitializer)
62 Записывает в PrimaryActorTick.bCanEverTick значение true
63 Вызывает SetHidden(true)
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
65   Записывает в bHiddenEd значение true
67 Записывает в bOnlyRelevantToOwner значение true
69 Записывает в TransformComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("TransformComponent0"))
70 Записывает в RootComponent значение TransformComponent
72 Вызывает SetCanBeDamaged(false)
73 Записывает в bAttachToPawn значение false
74 Записывает в bIsPlayerController значение false
75 Записывает в bCanPossessWithoutAuthority значение false
77 Если (RootComponent)
81   Вызывает RootComponent->SetUsingAbsoluteRotation(true)
```

<a id="sym-1323797"></a>

## AController::K2_DestroyActor

Source/Runtime/Engine/Private/Controller.cpp, строка 85 · function

```
void AController::K2_DestroyActor()
```

AST · строки 85–88

```
86 Пустое тело функции.
```

<a id="sym-1323798"></a>

## AController::IsLocalController

Source/Runtime/Engine/Private/Controller.cpp, строка 90 · function

```
bool AController::IsLocalController() const
```

AST · строки 90–113

```
92 Объявляет — const ENetMode NetMode = GetNetMode();
94 Если (NetMode == NM_Standalone)
97   Возвращает true
100 Если (NetMode == NM_Client && GetLocalRole() == ROLE_AutonomousProxy)
103   Возвращает true
106 Если (GetRemoteRole() != ROLE_AutonomousProxy && GetLocalRole() == ROLE_Authority)
109   Возвращает true
112 Возвращает false
```

<a id="sym-1323799"></a>

## AController::FailedToSpawnPawn

Source/Runtime/Engine/Private/Controller.cpp, строка 115 · function

```
void AController::FailedToSpawnPawn()
```

Передаёт управление ChangeState с аргументами NAME_Inactive. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает ChangeState(NAME_Inactive)
```

<a id="sym-1323800"></a>

## AController::SetInitialLocationAndRotation

Source/Runtime/Engine/Private/Controller.cpp, строка 120 · function

```
void AController::SetInitialLocationAndRotation(const FVector & NewLocation,const FRotator & NewRotation)
```

AST · строки 120–124

```
122 Вызывает SetActorLocationAndRotation(NewLocation, NewRotation, false, nullptr, ETeleportType::ResetPhysics)
123 Вызывает SetControlRotation(NewRotation)
```

<a id="sym-1323801"></a>

## AController::GetControlRotation

Source/Runtime/Engine/Private/Controller.cpp, строка 126 · function

```
FRotator AController::GetControlRotation() const
```

AST · строки 126–130

```
128 Вызывает ControlRotation.DiagnosticCheckNaN()
129 Возвращает ControlRotation
```

<a id="sym-1323802"></a>

## AController::SetControlRotation

Source/Runtime/Engine/Private/Controller.cpp, строка 132 · function

```
void AController::SetControlRotation(const FRotator & NewRotation)
```

AST · строки 132–153

```
134 Если (!IsValidControlRotation(NewRotation))
136   Вызывает logOrEnsureNanError(TEXT("AController::SetControlRotation attempted to apply NaN-containing or NaN-causing rotation! (%s)"), *NewRotation.ToString())
137   Завершает вызов без значения
140 Если (!ControlRotation.Equals(NewRotation, 1e-3f))
142   Записывает в ControlRotation значение NewRotation
144   Если (RootComponent && RootComponent->IsUsingAbsoluteRotation())
146     Вызывает RootComponent->SetWorldRotation(GetControlRotation())
149 Иначе
```

<a id="sym-1323803"></a>

## AController::IsValidControlRotation

Source/Runtime/Engine/Private/Controller.cpp, строка 155 · function

```
bool AController::IsValidControlRotation(FRotator CheckRotation) const
```

AST · строки 155–172

```
157 Если (CheckRotation.ContainsNaN())
159   Возвращает false
164 Если (FMath::Abs(CheckRotation.Pitch) >= UE::Gameplay::CVars::InvalidControlRotationMagnitude || FMath::Abs(CheckRotation.Yaw ) >= UE::Gameplay::CVars::InvalidControlRotationMagnitude || FMath::Abs(CheckRotation.Roll ) >= UE::Gameplay::CVars::InvalidControlRotationMagnitude)
168   Возвращает false
171 Возвращает true
```

<a id="sym-1323804"></a>

## AController::SetIgnoreMoveInput

Source/Runtime/Engine/Private/Controller.cpp, строка 175 · function

```
void AController::SetIgnoreMoveInput(bool bNewMoveInput)
```

AST · строки 175–178

```
177 Записывает в IgnoreMoveInput значение FMath::Max(IgnoreMoveInput + (bNewMoveInput ? +1 : -1), 0)
```

<a id="sym-1323805"></a>

## AController::ResetIgnoreMoveInput

Source/Runtime/Engine/Private/Controller.cpp, строка 180 · function

```
void AController::ResetIgnoreMoveInput()
```

Выполняет присваивание IgnoreMoveInput из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в IgnoreMoveInput значение 0
```

<a id="sym-1323806"></a>

## AController::IsMoveInputIgnored

Source/Runtime/Engine/Private/Controller.cpp, строка 185 · function

```
bool AController::IsMoveInputIgnored() const
```

AST · строки 185–188

```
187 Возвращает (IgnoreMoveInput > 0)
```

<a id="sym-1323807"></a>

## AController::SetIgnoreLookInput

Source/Runtime/Engine/Private/Controller.cpp, строка 190 · function

```
void AController::SetIgnoreLookInput(bool bNewLookInput)
```

AST · строки 190–193

```
192 Записывает в IgnoreLookInput значение FMath::Max(IgnoreLookInput + (bNewLookInput ? +1 : -1), 0)
```

<a id="sym-1323808"></a>

## AController::ResetIgnoreLookInput

Source/Runtime/Engine/Private/Controller.cpp, строка 195 · function

```
void AController::ResetIgnoreLookInput()
```

Выполняет присваивание IgnoreLookInput из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в IgnoreLookInput значение 0
```

<a id="sym-1323809"></a>

## AController::IsLookInputIgnored

Source/Runtime/Engine/Private/Controller.cpp, строка 200 · function

```
bool AController::IsLookInputIgnored() const
```

AST · строки 200–203

```
202 Возвращает (IgnoreLookInput > 0)
```

<a id="sym-1323810"></a>

## AController::ResetIgnoreInputFlags

Source/Runtime/Engine/Private/Controller.cpp, строка 205 · function

```
void AController::ResetIgnoreInputFlags()
```

AST · строки 205–209

```
207 Вызывает ResetIgnoreMoveInput()
208 Вызывает ResetIgnoreLookInput()
```

<a id="sym-1323811"></a>

## AController::AttachToPawn

Source/Runtime/Engine/Private/Controller.cpp, строка 212 · function

```
void AController::AttachToPawn(APawn * InPawn)
```

AST · строки 212–231

```
214 Если (bAttachToPawn && RootComponent)
216   Если (InPawn)
219     Если (InPawn->GetRootComponent() && RootComponent->GetAttachParent() != InPawn->GetRootComponent())
221       Вызывает RootComponent->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
222       Вызывает RootComponent->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
223       Вызывает RootComponent->AttachToComponent(InPawn->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
226   Иначе
228     Вызывает DetachFromPawn()
```

<a id="sym-1323812"></a>

## AController::DetachFromPawn

Source/Runtime/Engine/Private/Controller.cpp, строка 233 · function

```
void AController::DetachFromPawn()
```

AST · строки 233–239

```
235 Если (bAttachToPawn && RootComponent && RootComponent->GetAttachParent() && Cast<APawn>(RootComponent->GetAttachmentRootActor()))
237   Вызывает RootComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
```

<a id="sym-1323813"></a>

## AController::GetViewTarget

Source/Runtime/Engine/Private/Controller.cpp, строка 242 · function

```
AActor * AController::GetViewTarget() const
```

AST · строки 242–250

```
244 Если (Pawn)
246   Возвращает Pawn
249 Возвращает const_cast<AController*>(this)
```

<a id="sym-1323814"></a>

## AController::GetPlayerViewPoint

Source/Runtime/Engine/Private/Controller.cpp, строка 252 · function

```
void AController::GetPlayerViewPoint(FVector & out_Location,FRotator & out_Rotation) const
```

Передаёт управление GetActorEyesViewPoint с аргументами  out_Location, out_Rotation. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает GetActorEyesViewPoint( out_Location, out_Rotation)
```

<a id="sym-1323815"></a>

## AController::LineOfSightTo

Source/Runtime/Engine/Private/Controller.cpp, строка 257 · function

```
bool AController::LineOfSightTo(const AActor * Other,FVector ViewPoint,bool bAlternateChecks) const
```

AST · строки 257–301

```
259 Если ( !Other )
261   Возвращает false
264 Если ( ViewPoint.IsZero() )
266   Объявляет — FRotator ViewRotation;
267   Вызывает GetActorEyesViewPoint(ViewPoint, ViewRotation)
270 Объявляет — FCollisionQueryParams CollisionParms(SCENE_QUERY_STAT(LineOfSight), true, Other);
271 Вызывает CollisionParms.AddIgnoredActor(this->GetPawn())
272 Объявляет — FVector TargetLocation = Other->GetTargetLocation(Pawn);
273 Объявляет — bool bHit = GetWorld()->LineTraceTestByChannel(ViewPoint, TargetLocation, ECC_Visibility, CollisionParms);
274 Если ( !bHit )
276   Возвращает true
281 Если (!Cast<const APawn>(Other) && Cast<UCapsuleComponent>(Other->GetRootComponent()) == NULL)
283   Возвращает false
285 Объявляет — float distSq = (Other->GetActorLocation() - ViewPoint).SizeSquared();
286 Если ( distSq > FARSIGHTTHRESHOLDSQUARED )
288   Возвращает false
290 Если ( !Cast<const APawn>(Other) && (distSq > NEARSIGHTTHRESHOLDSQUARED) )
292   Возвращает false
295 Объявляет — float OtherRadius, OtherHeight;
296 Вызывает Other->GetSimpleCollisionCylinder(OtherRadius, OtherHeight)
299 Записывает в bHit значение GetWorld()->LineTraceTestByChannel(ViewPoint, Other->GetActorLocation() + FVector(0.f,0.f,OtherHeight), ECC_Visibility, CollisionParms)
300 Возвращает !bHit
```

<a id="sym-1323816"></a>

## AController::PostInitializeComponents

Source/Runtime/Engine/Private/Controller.cpp, строка 303 · function

```
void AController::PostInitializeComponents()
```

AST · строки 303–318

```
305 Вызывает Super::PostInitializeComponents()
307 Если (IsValidChecked(this))
309   Вызывает GetWorld()->AddController( this )
313   Если (RootComponent && RootComponent->IsUsingAbsoluteRotation())
315     Вызывает RootComponent->SetWorldRotation(GetControlRotation())
```

<a id="sym-1323817"></a>

## AController::Possess

Source/Runtime/Engine/Private/Controller.cpp, строка 320 · function

```
void AController::Possess(APawn * InPawn)
```

AST · строки 320–354

```
322 Если (!bCanPossessWithoutAuthority && !HasAuthority())
324   Вызывает FMessageLog("PIE").Warning(FText::Format( LOCTEXT("ControllerPossessAuthorityOnly", "Possess function should only be used by the network authority for {0}"), FText::FromName(GetFName()) ))
328   Вызывает UE_LOGF(LogController, Warning, "Trying to possess %ls without network authority! Request will be ignored.", *GetNameSafe(InPawn))
329   Завершает вызов без значения
332 Вызывает REDIRECT_OBJECT_TO_VLOG(InPawn, this)
334 Объявляет — APawn* CurrentPawn = GetPawn();
337 Объявляет — const bool bNotificationRequired = (CurrentPawn != nullptr) && (CurrentPawn->GetController() == nullptr);
342 Вызывает OnPossess(InPawn)
345 Объявляет — APawn* NewPawn = GetPawn();
346 Если ((NewPawn != CurrentPawn) || bNotificationRequired)
348   Вызывает ReceivePossess(NewPawn)
349   Вызывает OnNewPawn.Broadcast(NewPawn)
350   Вызывает OnPossessedPawnChanged.Broadcast(bNotificationRequired ? nullptr : CurrentPawn, NewPawn)
353 Вызывает TRACE_PAWN_POSSESS(this, InPawn)
```

<a id="sym-1323818"></a>

## AController::OnPossess

Source/Runtime/Engine/Private/Controller.cpp, строка 356 · function

```
void AController::OnPossess(APawn * InPawn)
```

AST · строки 356–384

```
358 Объявляет — const bool bNewPawn = GetPawn() != InPawn;
361 Если (bNewPawn && GetPawn() != nullptr)
363   Вызывает UnPossess()
366 Если (InPawn == nullptr)
368   Завершает вызов без значения
371 Если (InPawn->GetController() != nullptr)
373   Вызывает UE_CLOGF(InPawn->GetController() == this, LogController, Warning, "Asking %ls to possess pawn %ls more than once; pawn will be restarted! Should call Unpossess first.", *GetNameSafe(this), *GetNameSafe(InPawn))
374   Вызывает InPawn->GetController()->UnPossess()
377 Вызывает InPawn->PossessedBy(this)
378 Вызывает SetPawn(InPawn)
381 Вызывает SetControlRotation(Pawn->GetActorRotation())
383 Вызывает Pawn->DispatchRestart(false)
```

<a id="sym-1323819"></a>

## AController::UnPossess

Source/Runtime/Engine/Private/Controller.cpp, строка 386 · function

```
void AController::UnPossess()
```

AST с фрагментами · строки 386–408

```
388 Объявляет — APawn* CurrentPawn = GetPawn();
391 Если (CurrentPawn == nullptr)
393   Завершает вызов без значения
396 Вызывает OnUnPossess()
399 Объявляет — APawn* NewPawn = GetPawn();
400 Если (NewPawn != CurrentPawn)
402   Вызывает ReceiveUnPossess(CurrentPawn)
403   Вызывает OnNewPawn.Broadcast(NewPawn)
404   Вызывает OnPossessedPawnChanged.Broadcast(CurrentPawn, NewPawn)
407 Вызывает TRACE_PAWN_POSSESS(this, (APawn*)nullptr)
```

<a id="sym-1323820"></a>

## AController::OnUnPossess

Source/Runtime/Engine/Private/Controller.cpp, строка 410 · function

```
void AController::OnUnPossess()
```

AST · строки 410–419

```
414 Если ( Pawn != NULL )
416   Вызывает Pawn->UnPossessed()
417   Вызывает SetPawn(NULL)
```

<a id="sym-1323821"></a>

## AController::PawnPendingDestroy

Source/Runtime/Engine/Private/Controller.cpp, строка 421 · function

```
void AController::PawnPendingDestroy(APawn * inPawn)
```

AST · строки 421–440

```
423 Если ( IsInState(NAME_Inactive) )
425   Вызывает UE_LOGF(LogController, Log, "PawnPendingDestroy while inactive %ls", *GetName())
428 Если ( inPawn != Pawn )
430   Завершает вызов без значения
433 Вызывает UnPossess()
434 Вызывает ChangeState(NAME_Inactive)
436 Если (PlayerState == NULL)
438   Вызывает Destroy()
```

<a id="sym-1323822"></a>

## AController::Reset

Source/Runtime/Engine/Private/Controller.cpp, строка 442 · function

```
void AController::Reset()
```

AST · строки 442–446

```
444 Вызывает Super::Reset()
445 Записывает в StartSpot значение NULL
```

<a id="sym-1323823"></a>

## AController::ClientSetLocation_Validate

Source/Runtime/Engine/Private/Controller.cpp, строка 450 · function

```
bool AController::ClientSetLocation_Validate(FVector NewLocation,FRotator NewRotation)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 450–453

```
452 Возвращает true
```

<a id="sym-1323824"></a>

## AController::ClientSetLocation_Implementation

Source/Runtime/Engine/Private/Controller.cpp, строка 455 · function

```
void AController::ClientSetLocation_Implementation(FVector NewLocation,FRotator NewRotation)
```

AST · строки 455–462

```
457 Вызывает ClientSetRotation(NewRotation)
458 Если (Pawn != NULL)
460   Вызывает Pawn->TeleportTo(NewLocation, Pawn->GetActorRotation())
```

<a id="sym-1323825"></a>

## AController::ClientSetRotation_Validate

Source/Runtime/Engine/Private/Controller.cpp, строка 464 · function

```
bool AController::ClientSetRotation_Validate(FRotator NewRotation,bool bResetCamera)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 464–467

```
466 Возвращает true
```

<a id="sym-1323826"></a>

## AController::ClientSetRotation_Implementation

Source/Runtime/Engine/Private/Controller.cpp, строка 469 · function

```
void AController::ClientSetRotation_Implementation(FRotator NewRotation,bool bResetCamera)
```

AST · строки 469–476

```
471 Вызывает SetControlRotation(NewRotation)
472 Если (Pawn != NULL)
474   Вызывает Pawn->FaceRotation( NewRotation, 0.f )
```

<a id="sym-1323827"></a>

## AController::RemovePawnTickDependency

Source/Runtime/Engine/Private/Controller.cpp, строка 480 · function

```
void AController::RemovePawnTickDependency(APawn * InOldPawn)
```

AST · строки 480–492

```
482 Если (InOldPawn != NULL)
484   Объявляет — UPawnMovementComponent* PawnMovement = InOldPawn->GetMovementComponent();
485   Если (PawnMovement)
487     Вызывает PawnMovement->PrimaryComponentTick.RemovePrerequisite(this, this->PrimaryActorTick)
490   Вызывает InOldPawn->PrimaryActorTick.RemovePrerequisite(this, this->PrimaryActorTick)
```

<a id="sym-1323828"></a>

## AController::AddPawnTickDependency

Source/Runtime/Engine/Private/Controller.cpp, строка 495 · function

```
void AController::AddPawnTickDependency(APawn * NewPawn)
```

AST · строки 495–517

```
497 Если (NewPawn != NULL)
499   Объявляет — bool bNeedsPawnPrereq = true;
500   Объявляет — UPawnMovementComponent* PawnMovement = NewPawn->GetMovementComponent();
501   Если (PawnMovement && PawnMovement->PrimaryComponentTick.bCanEverTick)
503     Вызывает PawnMovement->PrimaryComponentTick.AddPrerequisite(this, this->PrimaryActorTick)
506     Если (PawnMovement->bTickBeforeOwner || NewPawn->PrimaryActorTick.GetPrerequisites().Contains(FTickPrerequisite(PawnMovement, PawnMovement->PrimaryComponentTick)))
508       Записывает в bNeedsPawnPrereq значение false
512   Если (bNeedsPawnPrereq)
514     Вызывает NewPawn->PrimaryActorTick.AddPrerequisite(this, this->PrimaryActorTick)
```

<a id="sym-1323829"></a>

## AController::SetPawn_Direct

Source/Runtime/Engine/Private/Controller.cpp, строка 519 · function

```
void AController::SetPawn_Direct(APawn * InPawn)
```

AST · строки 519–528

```
521 Если (UE::Gameplay::CVars::bIsControllerPushBased)
523   Вызывает COMPARE_ASSIGN_AND_MARK_PROPERTY_DIRTY(AController, Pawn, InPawn, this)
524   Завершает вызов без значения
527 Записывает в Pawn значение InPawn
```

<a id="sym-1323830"></a>

## AController::SetPawn

Source/Runtime/Engine/Private/Controller.cpp, строка 530 · function

```
void AController::SetPawn(APawn * InPawn)
```

AST · строки 530–540

```
532 Вызывает RemovePawnTickDependency(Pawn)
534 Вызывает SetPawn_Direct(InPawn)
535 Записывает в Character значение (Pawn ? Cast<ACharacter>(Pawn) : NULL)
537 Вызывает AttachToPawn(Pawn)
539 Вызывает AddPawnTickDependency(Pawn)
```

<a id="sym-1323831"></a>

## AController::SetPawnFromRep

Source/Runtime/Engine/Private/Controller.cpp, строка 542 · function

```
void AController::SetPawnFromRep(APawn * InPawn)
```

AST · строки 542–549

```
546 Вызывает RemovePawnTickDependency(Pawn)
547 Вызывает SetPawn_Direct(InPawn)
548 Вызывает OnRep_Pawn()
```

<a id="sym-1323832"></a>

## AController::OnRep_Pawn

Source/Runtime/Engine/Private/Controller.cpp, строка 551 · function

```
void AController::OnRep_Pawn()
```

AST · строки 551–574

```
553 Объявляет — APawn* StrongOldPawn = OldPawn.Get();
555 Если ((StrongOldPawn != nullptr) && (Pawn != StrongOldPawn) && (StrongOldPawn->GetController() == this))
558   Вызывает StrongOldPawn->SetController(nullptr)
559   Если (UE::Gameplay::CVars::bAlwaysNotifyClientOnControllerChange)
562     Вызывает StrongOldPawn->OnRep_Controller()
566 Записывает в OldPawn значение Pawn
568 Вызывает SetPawn(Pawn)
570 Если (StrongOldPawn != Pawn)
572   Вызывает OnPossessedPawnChanged.Broadcast(StrongOldPawn, Pawn)
```

<a id="sym-1323833"></a>

## AController::SetPlayerState

Source/Runtime/Engine/Private/Controller.cpp, строка 576 · function

```
void AController::SetPlayerState(APlayerState * InPlayerState)
```

AST · строки 576–585

```
578 Если (UE::Gameplay::CVars::bIsControllerPushBased)
580   Вызывает COMPARE_ASSIGN_AND_MARK_PROPERTY_DIRTY(AController, PlayerState, InPlayerState, this)
581   Завершает вызов без значения
584 Записывает в PlayerState значение InPlayerState
```

<a id="sym-1323834"></a>

## AController::OnRep_PlayerState

Source/Runtime/Engine/Private/Controller.cpp, строка 587 · function

```
void AController::OnRep_PlayerState()
```

AST · строки 587–593

```
589 Если (PlayerState != NULL)
591   Вызывает PlayerState->ClientInitialize(this)
```

<a id="sym-1323835"></a>

## AController::Destroyed

Source/Runtime/Engine/Private/Controller.cpp, строка 595 · function

```
void AController::Destroyed()
```

AST · строки 595–612

```
597 Если (GetLocalRole() == ROLE_Authority && PlayerState != NULL)
600   Объявляет — AGameModeBase* const GameMode = GetWorld()->GetAuthGameMode();
601   Если (GameMode)
603     Вызывает GameMode->Logout(this)
606   Вызывает CleanupPlayerState()
609 Вызывает UnPossess()
610 Вызывает GetWorld()->RemoveController( this )
611 Вызывает Super::Destroyed()
```

<a id="sym-1323836"></a>

## AController::GetPreferredRemoteServer

Source/Runtime/Engine/Private/Controller.cpp, строка 615 · function

```
FRemoteServerId AController::GetPreferredRemoteServer() const
```

AST · строки 615–637

```
617 Объявляет — TObjectPtr<APawn> PawnPtr = GetPawn();
618 Если (!AutoRTFM::IsClosed() && PawnPtr.GetResidence() == EResidence::Remote)
622   Объявляет — FRemoteServerId PawnServerId = UE::RemoteObject::Handle::GetOwnerServerId(PawnPtr.GetRemoteId());
623   Если (PawnServerId.IsValid())
625     Возвращает PawnServerId
628 Иначе
628   Если (APawn* LocalPawn = PawnPtr.Get())
631     Возвращает LocalPawn->GetPreferredRemoteServer()
636 Возвращает UE::RemoteObject::Handle::GetOwnerServerId(this)
```

<a id="sym-1323837"></a>

## AController::CleanupPlayerState

Source/Runtime/Engine/Private/Controller.cpp, строка 640 · function

```
void AController::CleanupPlayerState()
```

AST · строки 640–644

```
642 Вызывает PlayerState->Destroy()
643 Вызывает SetPlayerState(NULL)
```

<a id="sym-1323838"></a>

## AController::InstigatedAnyDamage

Source/Runtime/Engine/Private/Controller.cpp, строка 646 · function

```
void AController::InstigatedAnyDamage(float Damage,const class UDamageType * DamageType,class AActor * DamagedActor,class AActor * DamageCauser)
```

AST · строки 646–650

```
648 Вызывает ReceiveInstigatedAnyDamage(Damage, DamageType, DamagedActor, DamageCauser)
649 Вызывает OnInstigatedAnyDamage.Broadcast(Damage, DamageType, DamagedActor, DamageCauser)
```

<a id="sym-1323839"></a>

## AController::InitPlayerState

Source/Runtime/Engine/Private/Controller.cpp, строка 652 · function

```
void AController::InitPlayerState()
```

AST · строки 652–695

```
654 Если ( GetNetMode() != NM_Client )
656   Объявляет — UWorld* const World = GetWorld();
657   Объявляет — const AGameModeBase* GameMode = World ? World->GetAuthGameMode() : NULL;
662   Если (GameMode == NULL)
664     Объявляет — const AGameStateBase* const GameState = World ? World->GetGameState() : NULL;
665     Записывает в GameMode значение GameState ? GameState->GetDefaultGameMode() : NULL
668   Если (GameMode != NULL)
670     Объявляет — FActorSpawnParameters SpawnInfo;
671     Записывает в SpawnInfo.Owner значение this
672     Записывает в SpawnInfo.Instigator значение GetInstigator()
673     Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
674     Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
676     Объявляет — TSubclassOf<APlayerState> PlayerStateClassToSpawn = GameMode->PlayerStateClass;
677     Если (PlayerStateClassToSpawn.Get() == nullptr)
679       Вызывает UE_LOGF(LogPlayerController, Log, "AController::InitPlayerState: the PlayerStateClass of game mode %ls is null, falling back to APlayerState.", *GameMode->GetName())
680       Записывает в PlayerStateClassToSpawn значение APlayerState::StaticClass()
683     Вызывает SetPlayerState(World->SpawnActor<APlayerState>(PlayerStateClassToSpawn, SpawnInfo))
686     Если (PlayerState && PlayerState->GetPlayerName().IsEmpty())
691       Вызывает PlayerState->SetPlayerNameInternal(GameMode->DefaultPlayerName.ToString())
```

<a id="sym-1323840"></a>

## AController::GameHasEnded

Source/Runtime/Engine/Private/Controller.cpp, строка 698 · function

```
void AController::GameHasEnded(AActor * EndGameFocus,bool bIsWinner)
```

AST · строки 698–700

```
699 Пустое тело функции.
```

<a id="sym-1323841"></a>

## AController::GetDesiredRotation

Source/Runtime/Engine/Private/Controller.cpp, строка 703 · function

```
FRotator AController::GetDesiredRotation() const
```

Возвращает результат GetControlRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает GetControlRotation()
```

<a id="sym-1323842"></a>

## AController::GetActorEyesViewPoint

Source/Runtime/Engine/Private/Controller.cpp, строка 709 · function

```
void AController::GetActorEyesViewPoint(FVector & out_Location,FRotator & out_Rotation) const
```

AST · строки 709–717

```
712 Если ( Pawn != NULL )
714   Вызывает Pawn->GetActorEyesViewPoint( out_Location, out_Rotation )
```

<a id="sym-1323843"></a>

## AController::DisplayDebug

Source/Runtime/Engine/Private/Controller.cpp, строка 720 · function

```
void AController::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 720–739

```
722 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
723 Если ( Pawn == NULL )
725   Если (PlayerState == NULL)
727     Вызывает DisplayDebugManager.DrawString(TEXT("NO PlayerState"))
729   Иначе
731     Вызывает PlayerState->DisplayDebug(Canvas, DebugDisplay, YL, YPos)
733   Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
734   Завершает вызов без значения
737 Вызывает DisplayDebugManager.SetDrawColor(FColor(255, 0, 0))
738 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("CONTROLLER %s Pawn %s"), *GetName(), *Pawn->GetName()))
```

<a id="sym-1323844"></a>

## AController::GetHumanReadableName

Source/Runtime/Engine/Private/Controller.cpp, строка 741 · function

```
FString AController::GetHumanReadableName() const
```

AST · строки 741–744

```
743 Возвращает PlayerState ? PlayerState->GetPlayerName() : *GetName()
```

<a id="sym-1323845"></a>

## AController::CurrentLevelUnloaded

Source/Runtime/Engine/Private/Controller.cpp, строка 746 · function

```
void AController::CurrentLevelUnloaded()
```

AST · строки 746–746

```
746 Пустое тело функции.
```

<a id="sym-1323846"></a>

## AController::ChangeState

Source/Runtime/Engine/Private/Controller.cpp, строка 748 · function

```
void AController::ChangeState(FName NewState)
```

AST · строки 748–767

```
750 Если (NewState != StateName)
753   Если (StateName == NAME_Inactive)
755     Вызывает EndInactiveState()
759   Записывает в StateName значение NewState
762   Если (StateName == NAME_Inactive)
764     Вызывает BeginInactiveState()
```

<a id="sym-1323847"></a>

## AController::GetStateName

Source/Runtime/Engine/Private/Controller.cpp, строка 769 · function

```
FName AController::GetStateName() const
```

AST · строки 769–772

```
771 Возвращает StateName
```

<a id="sym-1323848"></a>

## AController::IsInState

Source/Runtime/Engine/Private/Controller.cpp, строка 774 · function

```
bool AController::IsInState(FName InStateName) const
```

AST · строки 774–777

```
776 Возвращает (StateName == InStateName)
```

<a id="sym-1323849"></a>

## AController::BeginInactiveState

Source/Runtime/Engine/Private/Controller.cpp, строка 779 · function

```
void AController::BeginInactiveState()
```

AST · строки 779–779

```
779 Пустое тело функции.
```

<a id="sym-1323850"></a>

## AController::EndInactiveState

Source/Runtime/Engine/Private/Controller.cpp, строка 781 · function

```
void AController::EndInactiveState()
```

AST · строки 781–781

```
781 Пустое тело функции.
```

<a id="sym-1323851"></a>

## AController::K2_GetPawn

Source/Runtime/Engine/Private/Controller.cpp, строка 783 · function

```
APawn * AController::K2_GetPawn() const
```

Возвращает результат GetPawn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает GetPawn()
```

<a id="sym-1323852"></a>

## AController::GetNavAgentPropertiesRef

Source/Runtime/Engine/Private/Controller.cpp, строка 788 · function

```
const FNavAgentProperties & AController::GetNavAgentPropertiesRef() const
```

Границы Ctags · строки 788–791

```
790 Возвращает Pawn ? Pawn->GetNavAgentPropertiesRef() : FNavAgentProperties::DefaultProperties
```

<a id="sym-1323853"></a>

## AController::GetNavAgentLocation

Source/Runtime/Engine/Private/Controller.cpp, строка 793 · function

```
FVector AController::GetNavAgentLocation() const
```

AST · строки 793–796

```
795 Возвращает Pawn ? Pawn->GetNavAgentLocation() : FVector::ZeroVector
```

<a id="sym-1323854"></a>

## AController::GetMoveGoalReachTest

Source/Runtime/Engine/Private/Controller.cpp, строка 798 · function

```
void AController::GetMoveGoalReachTest(const AActor * MovingActor,const FVector & MoveOffset,FVector & GoalOffset,float & GoalRadius,float & GoalHalfHeight) const
```

AST · строки 798–804

```
800 Если (Pawn)
802   Вызывает Pawn->GetMoveGoalReachTest(MovingActor, MoveOffset, GoalOffset, GoalRadius, GoalHalfHeight)
```

<a id="sym-1323855"></a>

## AController::ShouldPostponePathUpdates

Source/Runtime/Engine/Private/Controller.cpp, строка 806 · function

```
bool AController::ShouldPostponePathUpdates() const
```

AST · строки 806–809

```
808 Возвращает Pawn ? Pawn->ShouldPostponePathUpdates() : false
```

<a id="sym-1323856"></a>

## AController::IsFollowingAPath

Source/Runtime/Engine/Private/Controller.cpp, строка 811 · function

```
bool AController::IsFollowingAPath() const
```

Возвращает результат FNavigationSystem::IsFollowingAPath с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает FNavigationSystem::IsFollowingAPath(*this)
```

<a id="sym-1323857"></a>

## AController::GetPathFollowingAgent

Source/Runtime/Engine/Private/Controller.cpp, строка 816 · function

```
IPathFollowingAgentInterface * AController::GetPathFollowingAgent() const
```

Возвращает результат FNavigationSystem::FindPathFollowingAgentForActor с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает FNavigationSystem::FindPathFollowingAgentForActor(*this)
```

<a id="sym-1323858"></a>

## AController::StopMovement

Source/Runtime/Engine/Private/Controller.cpp, строка 821 · function

```
void AController::StopMovement()
```

Передаёт управление FNavigationSystem::StopMovement с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает FNavigationSystem::StopMovement(*this)
```

<a id="sym-1323859"></a>

## AController::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/Controller.cpp, строка 826 · function

```
void AController::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 826–835

```
828 Вызывает Super::GetLifetimeReplicatedProps( OutLifetimeProps )
830 Объявляет — FDoRepLifetimeParams Params;
831 Записывает в Params.bIsPushBased значение UE::Gameplay::CVars::bIsControllerPushBased
832 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AController, PlayerState, Params)
833 Записывает в Params.RepNotifyCondition значение REPNOTIFY_Always
834 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(AController, Pawn, Params)
```

<a id="sym-1323860"></a>

## AController::ShouldParticipateInSeamlessTravel

Source/Runtime/Engine/Private/Controller.cpp, строка 837 · function

```
bool AController::ShouldParticipateInSeamlessTravel() const
```

AST · строки 837–840

```
839 Возвращает (PlayerState != nullptr)
```

<a id="sym-1323861"></a>

## FConvexVolume::Init

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 14 · function

```
void FConvexVolume::Init(void)
```

AST · строки 14–70

```
16 Объявляет — int32 NumToAdd = Planes.Num() / 4;
17 Объявляет — int32 NumRemaining = Planes.Num() % 4;
19 Вызывает PermutedPlanes.Empty(NumToAdd * 4 + (NumRemaining ? 4 : 0))
21 Цикл — for (int32 Count = 0, Offset = 0; Count < NumToAdd; Count++, Offset += 4)
24   Операция — new(PermutedPlanes)FPlane(Planes[Offset + 0].X,Planes[Offset + 1].X,Planes[Offset + 2].X,Planes[Offset + 3].X)
25   Операция — new(PermutedPlanes)FPlane(Planes[Offset + 0].Y,Planes[Offset + 1].Y,Planes[Offset + 2].Y,Planes[Offset + 3].Y)
26   Операция — new(PermutedPlanes)FPlane(Planes[Offset + 0].Z,Planes[Offset + 1].Z,Planes[Offset + 2].Z,Planes[Offset + 3].Z)
27   Операция — new(PermutedPlanes)FPlane(Planes[Offset + 0].W,Planes[Offset + 1].W,Planes[Offset + 2].W,Planes[Offset + 3].W)
30 Если (NumRemaining)
32   Объявляет — FPlane Last1, Last2, Last3, Last4;
34   Выбор ветви — switch (NumRemaining)
36     Ветка 3
38       Записывает в Last1 значение Planes[NumToAdd * 4 + 0]
39       Записывает в Last2 значение Planes[NumToAdd * 4 + 1]
40       Записывает в Last3 значение Planes[NumToAdd * 4 + 2]
41       Записывает в Last4 значение Last1
42       Выходит из ближайшего цикла или switch — break;
44     Ветка 2
46       Записывает в Last1 значение Planes[NumToAdd * 4 + 0]
47       Записывает в Last2 значение Planes[NumToAdd * 4 + 1]
48       Записывает в Last3 значение Last4 = Last1
49       Выходит из ближайшего цикла или switch — break;
51     Ветка 1
53       Записывает в Last1 значение Planes[NumToAdd * 4 + 0]
54       Записывает в Last2 значение Last3 = Last4 = Last1
55       Выходит из ближайшего цикла или switch — break;
57     Ветка default
59       Записывает в Last1 значение FPlane(0, 0, 0, 0)
60       Записывает в Last2 значение Last3 = Last4 = Last1
61       Выходит из ближайшего цикла или switch — break;
65   Операция — new(PermutedPlanes)FPlane(Last1.X,Last2.X,Last3.X,Last4.X)
66   Операция — new(PermutedPlanes)FPlane(Last1.Y,Last2.Y,Last3.Y,Last4.Y)
67   Операция — new(PermutedPlanes)FPlane(Last1.Z,Last2.Z,Last3.Z,Last4.Z)
68   Операция — new(PermutedPlanes)FPlane(Last1.W,Last2.W,Last3.W,Last4.W)
```

<a id="sym-1323862"></a>

## FConvexVolume::ClipPolygon

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 76 · function

```
bool FConvexVolume::ClipPolygon(FPoly & Polygon) const
```

AST · строки 76–85

```
78 Цикл — for(int32 PlaneIndex = 0;PlaneIndex < Planes.Num();PlaneIndex++)
80   Объявляет — const FPlane& Plane = Planes[PlaneIndex];
81   Если (!Polygon.Split(-FVector3f(Plane), (FVector3f)Plane * Plane.W))
82     Возвращает 0
84 Возвращает 1
```

<a id="sym-1323863"></a>

## FConvexVolume::GetBoxIntersectionOutcode

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 92 · function

```
FOutcode FConvexVolume::GetBoxIntersectionOutcode(const FVector & Origin,const FVector & Extent) const
```

AST с фрагментами · строки 92–154

```
94 Объявляет — FOutcode Result(true,false);
96 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
99 Объявляет — VectorRegister Orig = VectorLoadFloat3(&Origin);
100 Объявляет — VectorRegister Ext = VectorLoadFloat3(&Extent);
102 Объявляет — VectorRegister OrigX = VectorReplicate(Orig, 0);
103 Объявляет — VectorRegister OrigY = VectorReplicate(Orig, 1);
104 Объявляет — VectorRegister OrigZ = VectorReplicate(Orig, 2);
106 Объявляет — VectorRegister ExtentX = VectorReplicate(Ext, 0);
107 Объявляет — VectorRegister ExtentY = VectorReplicate(Ext, 1);
108 Объявляет — VectorRegister ExtentZ = VectorReplicate(Ext, 2);
110 Объявляет — VectorRegister AbsExt = VectorAbs(Ext);
111 Объявляет — VectorRegister AbsExtentX = VectorReplicate(AbsExt, 0);
112 Объявляет — VectorRegister AbsExtentY = VectorReplicate(AbsExt, 1);
113 Объявляет — VectorRegister AbsExtentZ = VectorReplicate(AbsExt, 2);
115 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
117 Цикл — for (int32 Count = 0; Count < PermutedPlanes.Num(); Count += 4)
120   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
121   Операция — PermutedPlanePtr++
122   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
123   Операция — PermutedPlanePtr++
124   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
125   Операция — PermutedPlanePtr++
126   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
127   Операция — PermutedPlanePtr++
129   Объявляет — VectorRegister DistX = VectorMultiply(OrigX,PlanesX);
130   Объявляет — VectorRegister DistY = VectorMultiplyAdd(OrigY,PlanesY,DistX);
131   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(OrigZ,PlanesZ,DistY);
132   Объявляет — VectorRegister Distance = VectorSubtract(DistZ,PlanesW);
134   Объявляет — VectorRegister PushX = VectorMultiply(AbsExtentX,VectorAbs(PlanesX));
135   Объявляет — VectorRegister PushY = VectorMultiplyAdd(AbsExtentY,VectorAbs(PlanesY),PushX);
136   Объявляет — VectorRegister PushOut = VectorMultiplyAdd(AbsExtentZ,VectorAbs(PlanesZ),PushY);
139   Если (VectorAnyGreaterThan(Distance,PushOut))
141     Вызывает Result.SetInside(false)
142     Вызывает Result.SetOutside(true)
143     Выходит из ближайшего цикла или switch — break;
147   Если (VectorAnyGreaterThan(Distance,VectorNegate(PushOut)))
149     Вызывает Result.SetOutside(true)
153 Возвращает Result
```

<a id="sym-1323864"></a>

## IntersectBoxWithPermutedPlanes

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 160 · function

```
bool IntersectBoxWithPermutedPlanes(const FConvexVolume::FPermutedPlaneArray & PermutedPlanes,const VectorRegister & BoxOrigin,const VectorRegister & BoxExtent)
```

AST с фрагментами · строки 160–211

```
165 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
168 Объявляет — VectorRegister OrigX = VectorReplicate(BoxOrigin, 0);
169 Объявляет — VectorRegister OrigY = VectorReplicate(BoxOrigin, 1);
170 Объявляет — VectorRegister OrigZ = VectorReplicate(BoxOrigin, 2);
172 Объявляет — VectorRegister ExtentX = VectorReplicate(BoxExtent, 0);
173 Объявляет — VectorRegister ExtentY = VectorReplicate(BoxExtent, 1);
174 Объявляет — VectorRegister ExtentZ = VectorReplicate(BoxExtent, 2);
176 Объявляет — VectorRegister AbsExt = VectorAbs(BoxExtent);
177 Объявляет — VectorRegister AbsExtentX = VectorReplicate(AbsExt, 0);
178 Объявляет — VectorRegister AbsExtentY = VectorReplicate(AbsExt, 1);
179 Объявляет — VectorRegister AbsExtentZ = VectorReplicate(AbsExt, 2);
181 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
183 Цикл — for ( int32 Count = 0, Num = PermutedPlanes.Num(); Count < Num; Count += 4 )
186   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
187   Операция — PermutedPlanePtr++
188   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
189   Операция — PermutedPlanePtr++
190   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
191   Операция — PermutedPlanePtr++
192   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
193   Операция — PermutedPlanePtr++
195   Объявляет — VectorRegister DistX = VectorMultiply(OrigX,PlanesX);
196   Объявляет — VectorRegister DistY = VectorMultiplyAdd(OrigY,PlanesY,DistX);
197   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(OrigZ,PlanesZ,DistY);
198   Объявляет — VectorRegister Distance = VectorSubtract(DistZ,PlanesW);
200   Объявляет — VectorRegister PushX = VectorMultiply(AbsExtentX,VectorAbs(PlanesX));
201   Объявляет — VectorRegister PushY = VectorMultiplyAdd(AbsExtentY,VectorAbs(PlanesY),PushX);
202   Объявляет — VectorRegister PushOut = VectorMultiplyAdd(AbsExtentZ,VectorAbs(PlanesZ),PushY);
205   Если ( VectorAnyGreaterThan(Distance,PushOut) )
207     Возвращает false
210 Возвращает true
```

<a id="sym-1323865"></a>

## FConvexVolume::IntersectBox

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 217 · function

```
bool FConvexVolume::IntersectBox(const FVector & Origin,const FVector & Extent) const
```

AST · строки 217–223

```
220 Объявляет — const VectorRegister Orig = VectorLoadFloat3( &Origin );
221 Объявляет — const VectorRegister Ext = VectorLoadFloat3( &Extent );
222 Возвращает IntersectBoxWithPermutedPlanes( PermutedPlanes, Orig, Ext )
```

<a id="sym-1323866"></a>

## FConvexVolume::IntersectBox

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 229 · function

```
bool FConvexVolume::IntersectBox(const FVector & Origin,const FVector & Translation,const FVector & Extent) const
```

AST · строки 229–236

```
231 Объявляет — const VectorRegister Orig = VectorLoadFloat3( &Origin );
232 Объявляет — const VectorRegister Trans = VectorLoadFloat3( &Translation );
233 Объявляет — const VectorRegister BoxExtent = VectorLoadFloat3( &Extent );
234 Объявляет — const VectorRegister BoxOrigin = VectorAdd( Orig, Trans );
235 Возвращает IntersectBoxWithPermutedPlanes( PermutedPlanes, BoxOrigin, BoxExtent )
```

<a id="sym-1323867"></a>

## FConvexVolume::IntersectBox

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 242 · function

```
bool FConvexVolume::IntersectBox(const FVector & Origin,const FVector & Extent,bool & bOutFullyContained) const
```

AST с фрагментами · строки 242–304

```
245 Записывает в bOutFullyContained значение true
247 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
250 Объявляет — VectorRegister Orig = VectorLoadFloat3(&Origin);
251 Объявляет — VectorRegister Ext = VectorLoadFloat3(&Extent);
253 Объявляет — VectorRegister OrigX = VectorReplicate(Orig, 0);
254 Объявляет — VectorRegister OrigY = VectorReplicate(Orig, 1);
255 Объявляет — VectorRegister OrigZ = VectorReplicate(Orig, 2);
257 Объявляет — VectorRegister ExtentX = VectorReplicate(Ext, 0);
258 Объявляет — VectorRegister ExtentY = VectorReplicate(Ext, 1);
259 Объявляет — VectorRegister ExtentZ = VectorReplicate(Ext, 2);
261 Объявляет — VectorRegister AbsExt = VectorAbs(Ext);
262 Объявляет — VectorRegister AbsExtentX = VectorReplicate(AbsExt, 0);
263 Объявляет — VectorRegister AbsExtentY = VectorReplicate(AbsExt, 1);
264 Объявляет — VectorRegister AbsExtentZ = VectorReplicate(AbsExt, 2);
266 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
268 Цикл — for (int32 Count = 0; Count < PermutedPlanes.Num(); Count += 4)
271   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
272   Операция — PermutedPlanePtr++
273   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
274   Операция — PermutedPlanePtr++
275   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
276   Операция — PermutedPlanePtr++
277   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
278   Операция — PermutedPlanePtr++
280   Объявляет — VectorRegister DistX = VectorMultiply(OrigX,PlanesX);
281   Объявляет — VectorRegister DistY = VectorMultiplyAdd(OrigY,PlanesY,DistX);
282   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(OrigZ,PlanesZ,DistY);
283   Объявляет — VectorRegister Distance = VectorSubtract(DistZ,PlanesW);
285   Объявляет — VectorRegister PushX = VectorMultiply(AbsExtentX,VectorAbs(PlanesX));
286   Объявляет — VectorRegister PushY = VectorMultiplyAdd(AbsExtentY,VectorAbs(PlanesY),PushX);
287   Объявляет — VectorRegister PushOut = VectorMultiplyAdd(AbsExtentZ,VectorAbs(PlanesZ),PushY);
288   Объявляет — VectorRegister PushOutNegative = VectorNegate(PushOut);
291   Если (VectorAnyGreaterThan(Distance,PushOut))
293     Записывает в bOutFullyContained значение false
294     Возвращает false
298   Если (VectorAnyGreaterThan(Distance,PushOutNegative))
300     Записывает в bOutFullyContained значение false
303 Возвращает true
```

<a id="sym-1323868"></a>

## FConvexVolume::IntersectSphere

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 310 · function

```
bool FConvexVolume::IntersectSphere(const FVector & Origin,const float & Radius) const
```

AST с фрагментами · строки 310–348

```
312 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
315 Объявляет — VectorRegister Orig = VectorLoadFloat3(&Origin);
316 Объявляет — VectorRegister VRadius = VectorLoadFloat1(&Radius);
318 Объявляет — VectorRegister OrigX = VectorReplicate(Orig, 0);
319 Объявляет — VectorRegister OrigY = VectorReplicate(Orig, 1);
320 Объявляет — VectorRegister OrigZ = VectorReplicate(Orig, 2);
322 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
324 Цикл — for (int32 Count = 0; Count < PermutedPlanes.Num(); Count += 4)
327   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
328   Операция — PermutedPlanePtr++
329   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
330   Операция — PermutedPlanePtr++
331   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
332   Операция — PermutedPlanePtr++
333   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
334   Операция — PermutedPlanePtr++
336   Объявляет — VectorRegister DistX = VectorMultiply(OrigX,PlanesX);
337   Объявляет — VectorRegister DistY = VectorMultiplyAdd(OrigY,PlanesY,DistX);
338   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(OrigZ,PlanesZ,DistY);
339   Объявляет — VectorRegister Distance = VectorSubtract(DistZ,PlanesW);
342   Если (VectorAnyGreaterThan(Distance,VRadius))
344     Возвращает false
347 Возвращает true
```

<a id="sym-1323869"></a>

## FConvexVolume::IntersectSphere

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 355 · function

```
bool FConvexVolume::IntersectSphere(const FVector & Origin,const float & Radius,bool & bOutFullyContained) const
```

AST с фрагментами · строки 355–406

```
358 Записывает в bOutFullyContained значение true
360 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
363 Объявляет — VectorRegister Orig = VectorLoadFloat3(&Origin);
364 Объявляет — VectorRegister VRadius = VectorLoadFloat1(&Radius);
365 Объявляет — VectorRegister NegativeVRadius = VectorNegate(VRadius);
367 Объявляет — VectorRegister OrigX = VectorReplicate(Orig, 0);
368 Объявляет — VectorRegister OrigY = VectorReplicate(Orig, 1);
369 Объявляет — VectorRegister OrigZ = VectorReplicate(Orig, 2);
371 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
373 Цикл — for (int32 Count = 0; Count < PermutedPlanes.Num(); Count += 4)
376   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
377   Операция — PermutedPlanePtr++
378   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
379   Операция — PermutedPlanePtr++
380   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
381   Операция — PermutedPlanePtr++
382   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
383   Операция — PermutedPlanePtr++
385   Объявляет — VectorRegister DistX = VectorMultiply(OrigX,PlanesX);
386   Объявляет — VectorRegister DistY = VectorMultiplyAdd(OrigY,PlanesY,DistX);
387   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(OrigZ,PlanesZ,DistY);
388   Объявляет — VectorRegister Distance = VectorSubtract(DistZ,PlanesW);
391   Объявляет — int32 Mask = VectorAnyGreaterThan(Distance,VRadius);
392   Если (Mask)
394     Записывает в bOutFullyContained значение false
395     Возвращает false
399   Записывает в Mask значение VectorAnyGreaterThan(Distance,NegativeVRadius)
400   Если (Mask)
402     Записывает в bOutFullyContained значение false
405 Возвращает true
```

<a id="sym-1323870"></a>

## FConvexVolume::IntersectTriangle

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 412 · function

```
bool FConvexVolume::IntersectTriangle(const FVector & PointA,const FVector & PointB,const FVector & PointC,bool & bOutFullyContained) const
```

AST с фрагментами · строки 412–610

```
414 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
417 Записывает в bOutFullyContained значение false
420 Объявляет — VectorRegister A = VectorLoadFloat3(&PointA);
421 Объявляет — VectorRegister B = VectorLoadFloat3(&PointB);
422 Объявляет — VectorRegister C = VectorLoadFloat3(&PointC);
423 Объявляет — VectorRegister Zero = VectorZero();
426 Объявляет — VectorRegister AX = VectorReplicate(A, 0);
427 Объявляет — VectorRegister AY = VectorReplicate(A, 1);
428 Объявляет — VectorRegister AZ = VectorReplicate(A, 2);
430 Объявляет — VectorRegister BX = VectorReplicate(B, 0);
431 Объявляет — VectorRegister BY = VectorReplicate(B, 1);
432 Объявляет — VectorRegister BZ = VectorReplicate(B, 2);
434 Объявляет — VectorRegister CX = VectorReplicate(C, 0);
435 Объявляет — VectorRegister CY = VectorReplicate(C, 1);
436 Объявляет — VectorRegister CZ = VectorReplicate(C, 2);
439 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
442 Объявляет — bool IsAInside = true;
443 Объявляет — bool IsBInside = true;
444 Объявляет — bool IsCInside = true;
447 Цикл — for (int32 Count = 0; Count < PermutedPlanes.Num(); Count += 4)
450   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
451   Операция — PermutedPlanePtr++
452   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
453   Операция — PermutedPlanePtr++
454   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
455   Операция — PermutedPlanePtr++
456   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
457   Операция — PermutedPlanePtr++
462   Объявляет — VectorRegister DistX = VectorMultiply(AX, PlanesX);
463   Объявляет — VectorRegister DistY = VectorMultiplyAdd(AY, PlanesY, DistX);
464   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(AZ, PlanesZ, DistY);
465   Объявляет — VectorRegister Distance = VectorSubtract(DistZ, PlanesW);
466   Объявляет — int32 MaskA = VectorAnyGreaterThan(Distance, Zero);
467   Если (MaskA)
469     Записывает в IsAInside значение false
472   Записывает в DistX значение VectorMultiply(BX, PlanesX)
473   Записывает в DistY значение VectorMultiplyAdd(BY, PlanesY, DistX)
474   Записывает в DistZ значение VectorMultiplyAdd(BZ, PlanesZ, DistY)
475   Записывает в Distance значение VectorSubtract(DistZ, PlanesW)
476   Объявляет — int32 MaskB = VectorAnyGreaterThan(Distance, Zero);
477   Если (MaskB)
479     Записывает в IsBInside значение false
482   Записывает в DistX значение VectorMultiply(CX, PlanesX)
483   Записывает в DistY значение VectorMultiplyAdd(CY, PlanesY, DistX)
484   Записывает в DistZ значение VectorMultiplyAdd(CZ, PlanesZ, DistY)
485   Записывает в Distance значение VectorSubtract(DistZ, PlanesW)
486   Объявляет — int32 MaskC = VectorAnyGreaterThan(Distance, Zero);
487   Если (MaskC)
489     Записывает в IsCInside значение false
493   Если (MaskA & MaskB & MaskC)
495     Возвращает false
500 Если (IsAInside || IsBInside || IsCInside)
502   Записывает в bOutFullyContained значение IsAInside && IsBInside && IsCInside
503   Возвращает true
509 Объявляет — const int32 Slack = 16;
510 Объявляет — TArray<FVector> Vertices;
511 Вызывает Vertices.Reserve(Slack)
512 Вызывает Vertices.Add(PointA)
513 Вызывает Vertices.Add(PointB)
514 Вызывает Vertices.Add(PointC)
517 Объявляет — TArray<bool> Sides;
518 Вызывает Sides.Reserve(Slack)
520 Объявляет — TArray<FVector> NewVertices;
521 Вызывает NewVertices.Reserve(Slack)
523 Перебор — for (const FPlane& Plane : Planes)
525   Объявляет — bool bVertexInside = false;
526   Объявляет — bool bVertexOutside = false;
528   Объявляет — VectorRegister PlaneRegist = VectorLoadAligned(&Plane);
531   Цикл — for (int32 Index = 0; Index < Vertices.Num(); ++Index)
534     Объявляет — const float DotProduct = VectorDot3Scalar(VectorLoadFloat3(&Vertices[Index]), PlaneRegist);
535     Если (DotProduct - Plane.W <= 0.0)
537       Записывает в bVertexInside значение true
538       Вызывает Sides.Add(true)
540     Иначе
542       Записывает в bVertexOutside значение true
543       Вызывает Sides.Add(false)
547   Если (!bVertexInside)
549     Возвращает false
552   Если (!bVertexOutside)
554     Переходит к следующей итерации — continue;
558   Объявляет — const int32 LastValidIndex = Vertices.Num() - 1;
559   Объявляет — const FVector* PreviousVertex = &Vertices[LastValidIndex];
560   Объявляет — bool PreviousIsInside = Sides[LastValidIndex];
562   Цикл — for (int32 Index = 0; Index < Vertices.Num(); ++Index)
564     Объявляет — bool bIsInside = Sides[Index];
565     Объявляет — const FVector& Vertex = Vertices[Index];
566     Если (bIsInside != PreviousIsInside)
569       Объявляет — VectorRegister Start = VectorLoadFloat3(PreviousVertex);
570       Объявляет — VectorRegister End = VectorLoadFloat3(&Vertex);
571       Объявляет — VectorRegister Line = VectorSubtract(End, Start);
577       Объявляет — const FVector::FReal Scalar = (Plane.W - VectorDot3Scalar(Start, PlaneRegist)) / VectorDot3Scalar(Line, PlaneRegist);
580       Объявляет — VectorRegister Intersection = VectorMultiplyAdd(Line, VectorLoadFloat1(&Scalar), Start);
582       Вызывает NewVertices.Emplace(VectorGetComponent(Intersection, 0), VectorGetComponent(Intersection, 1), VectorGetComponent(Intersection, 2))
584       Если (bIsInside)
586         Вызывает NewVertices.Add(Vertex)
589     Иначе
589       Если (bIsInside)
591         Вызывает NewVertices.Add(Vertex)
594     Записывает в PreviousIsInside значение bIsInside
595     Записывает в PreviousVertex значение &Vertex
599   Если (NewVertices.IsEmpty())
601     Возвращает false
604   Вызывает Sides.Reset(NewVertices.Num())
605   Вызывает Swap(Vertices, NewVertices)
606   Вызывает NewVertices.Reset()
609 Возвращает true
```

<a id="sym-1323871"></a>

## FConvexVolume::IntersectLineSegment

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 616 · function

```
bool FConvexVolume::IntersectLineSegment(const FVector & InStart,const FVector & InEnd) const
```

AST · строки 616–659

```
623 Объявляет — FVector Start(InStart);
624 Объявляет — FVector End(InEnd);
629 Перебор — for (const FPlane& Plane : Planes)
631   Объявляет — const float DistanceFromStart = Plane.PlaneDot(Start);
632   Объявляет — const float DistanceFromEnd = Plane.PlaneDot(End);
634   Если (DistanceFromStart > 0.0f && DistanceFromEnd > 0.0f)
637     Возвращает false
640   Если (DistanceFromStart < 0.0f && DistanceFromEnd < 0.0f)
643     Переходит к следующей итерации — continue;
647   Объявляет — const FVector IntersectionPoint = FMath::LinePlaneIntersection(Start, End, Plane);
648   Если (DistanceFromStart > 0.0f)
650     Записывает в Start значение IntersectionPoint
652   Иначе
654     Записывает в End значение IntersectionPoint
658 Возвращает true
```

<a id="sym-1323872"></a>

## FConvexVolume::DistanceTo

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 666 · function

```
float FConvexVolume::DistanceTo(const FVector & Point) const
```

AST с фрагментами · строки 666–712

```
668 Вызывает checkSlow(PermutedPlanes.Num() % 4 == 0)
670 Объявляет — constexpr VectorRegister4Float VMinimumDistance = MakeVectorRegisterFloatConstant(-UE_BIG_NUMBER, -UE_BIG_NUMBER, -UE_BIG_NUMBER, -UE_BIG_NUMBER);
673 Объявляет — VectorRegister VPoint = VectorLoadFloat3(&Point);
674 Объявляет — VectorRegister VMinDistance = VMinimumDistance;
676 Объявляет — VectorRegister VPointX = VectorReplicate(VPoint, 0);
677 Объявляет — VectorRegister VPointY = VectorReplicate(VPoint, 1);
678 Объявляет — VectorRegister VPointZ = VectorReplicate(VPoint, 2);
680 Объявляет — const FPlane* RESTRICT PermutedPlanePtr = (FPlane*)PermutedPlanes.GetData();
682 Цикл — for (int32 Count = 0; Count < PermutedPlanes.Num(); Count += 4)
685   Объявляет — VectorRegister PlanesX = VectorLoadAligned(PermutedPlanePtr);
686   Операция — PermutedPlanePtr++
687   Объявляет — VectorRegister PlanesY = VectorLoadAligned(PermutedPlanePtr);
688   Операция — PermutedPlanePtr++
689   Объявляет — VectorRegister PlanesZ = VectorLoadAligned(PermutedPlanePtr);
690   Операция — PermutedPlanePtr++
691   Объявляет — VectorRegister PlanesW = VectorLoadAligned(PermutedPlanePtr);
692   Операция — PermutedPlanePtr++
694   Объявляет — VectorRegister DistX = VectorMultiply(VPointX, PlanesX);
695   Объявляет — VectorRegister DistY = VectorMultiplyAdd(VPointY, PlanesY, DistX);
696   Объявляет — VectorRegister DistZ = VectorMultiplyAdd(VPointZ, PlanesZ, DistY);
697   Объявляет — VectorRegister Distance = VectorSubtract(DistZ, PlanesW);
699   Записывает в VMinDistance значение VectorMax(Distance, VMinDistance)
702 Объявляет — const VectorRegister VMinDistanceWXYZ = VectorSwizzle(VMinDistance, 3, 0, 1, 2);
703 Объявляет — const VectorRegister t0 = VectorMax(VMinDistance, VMinDistanceWXYZ);
704 Объявляет — const VectorRegister VMinDistanceZWXY = VectorSwizzle(VMinDistance, 2, 3, 0, 1);
705 Объявляет — const VectorRegister t1 = VectorMax(t0, VMinDistanceZWXY);
706 Объявляет — const VectorRegister VMinDistanceYZWX = VectorSwizzle(VMinDistance, 1, 2, 3, 0);
707 Объявляет — const VectorRegister t2 = VectorMax(t1, VMinDistanceYZWX);
709 Объявляет — float MinDistance;
710 Вызывает VectorStoreFloat1(t2, &MinDistance)
711 Возвращает MinDistance
```

<a id="sym-1323873"></a>

## GetViewFrustumBoundsInternal

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 714 · function

```
void GetViewFrustumBoundsInternal(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,bool bUseNearPlane,bool bUseFarPlane,const FPlane * InFarPlaneOverride)
```

AST · строки 714–766

```
716 Вызывает OutResult.Planes.Empty(6)
717 Объявляет — FPlane Temp;
723 Если (bUseNearPlane && ViewProjectionMatrix.GetFrustumNearPlane(Temp))
725   Вызывает OutResult.Planes.Add(Temp)
729 Если (ViewProjectionMatrix.GetFrustumLeftPlane(Temp))
731   Вызывает OutResult.Planes.Add(Temp)
735 Если (ViewProjectionMatrix.GetFrustumRightPlane(Temp))
737   Вызывает OutResult.Planes.Add(Temp)
741 Если (ViewProjectionMatrix.GetFrustumTopPlane(Temp))
743   Вызывает OutResult.Planes.Add(Temp)
747 Если (ViewProjectionMatrix.GetFrustumBottomPlane(Temp))
749   Вызывает OutResult.Planes.Add(Temp)
753 Если (bUseFarPlane)
755   Если (InFarPlaneOverride != nullptr)
757     Вызывает OutResult.Planes.Add(*InFarPlaneOverride)
759   Иначе
759     Если (ViewProjectionMatrix.GetFrustumFarPlane(Temp))
761       Вызывает OutResult.Planes.Add(Temp)
765 Вызывает OutResult.Init()
```

<a id="sym-1323874"></a>

## GetViewFrustumBounds

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 768 · function

```
void GetViewFrustumBounds(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,bool bUseNearPlane)
```

Передаёт управление GetViewFrustumBoundsInternal с аргументами OutResult, ViewProjectionMatrix, bUseNearPlane, true, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает GetViewFrustumBoundsInternal(OutResult, ViewProjectionMatrix, bUseNearPlane, true, nullptr)
```

<a id="sym-1323875"></a>

## GetViewFrustumBounds

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 773 · function

```
void GetViewFrustumBounds(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,bool bUseNearPlane,bool bUseFarPlane)
```

Передаёт управление GetViewFrustumBoundsInternal с аргументами OutResult, ViewProjectionMatrix, bUseNearPlane, bUseFarPlane, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает GetViewFrustumBoundsInternal(OutResult, ViewProjectionMatrix, bUseNearPlane, bUseFarPlane, nullptr)
```

<a id="sym-1323876"></a>

## GetViewFrustumBounds

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 778 · function

```
void GetViewFrustumBounds(FConvexVolume & OutResult,const FMatrix & ViewProjectionMatrix,const FPlane & InFarPlane,bool bOverrideFarPlane,bool bUseNearPlane)
```

Передаёт управление GetViewFrustumBoundsInternal с аргументами OutResult, ViewProjectionMatrix, bUseNearPlane, true, bOverrideFarPlane ? &InFarPlane : nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает GetViewFrustumBoundsInternal(OutResult, ViewProjectionMatrix, bUseNearPlane, true, bOverrideFarPlane ? &InFarPlane : nullptr)
```

<a id="sym-1323877"></a>

## operator <<

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 791 · function

```
FArchive & operator <<(FArchive & Ar,FConvexVolume & ConvexVolume)
```

Границы Ctags · строки 791–796

```
793 Операция — Ar << ConvexVolume.Planes
794 Операция — Ar << ConvexVolume.PermutedPlanes
795 Возвращает Ar
```

<a id="sym-1323878"></a>

## DrawFrustumWireframe

Source/Runtime/Engine/Private/ConvexVolume.cpp, строка 798 · function

```
void DrawFrustumWireframe(FPrimitiveDrawInterface * PDI,const FMatrix & FrustumToWorld,FColor Color,uint8 DepthPriority)
```

AST · строки 798–839

```
805 Объявляет — FVector Vertices[2][2][2];
806 Цикл — for(uint32 Z = 0;Z < 2;Z++)
808   Цикл — for(uint32 Y = 0;Y < 2;Y++)
810     Цикл — for(uint32 X = 0;X < 2;X++)
812       Объявляет — FVector4 UnprojectedVertex = FrustumToWorld.TransformFVector4( FVector4( (X ? -1.0f : 1.0f), (Y ? -1.0f : 1.0f), (Z ? 0.0f : 1.0f), 1.0f ) );
820       Записывает в Vertices[X][Y][Z] значение FVector(UnprojectedVertex) / UnprojectedVertex.W
825 Вызывает PDI->DrawLine(Vertices[0][0][0],Vertices[0][0][1],Color,DepthPriority)
826 Вызывает PDI->DrawLine(Vertices[1][0][0],Vertices[1][0][1],Color,DepthPriority)
827 Вызывает PDI->DrawLine(Vertices[0][1][0],Vertices[0][1][1],Color,DepthPriority)
828 Вызывает PDI->DrawLine(Vertices[1][1][0],Vertices[1][1][1],Color,DepthPriority)
830 Вызывает PDI->DrawLine(Vertices[0][0][0],Vertices[0][1][0],Color,DepthPriority)
831 Вызывает PDI->DrawLine(Vertices[1][0][0],Vertices[1][1][0],Color,DepthPriority)
832 Вызывает PDI->DrawLine(Vertices[0][0][1],Vertices[0][1][1],Color,DepthPriority)
833 Вызывает PDI->DrawLine(Vertices[1][0][1],Vertices[1][1][1],Color,DepthPriority)
835 Вызывает PDI->DrawLine(Vertices[0][0][0],Vertices[1][0][0],Color,DepthPriority)
836 Вызывает PDI->DrawLine(Vertices[0][1][0],Vertices[1][1][0],Color,DepthPriority)
837 Вызывает PDI->DrawLine(Vertices[0][0][1],Vertices[1][0][1],Color,DepthPriority)
838 Вызывает PDI->DrawLine(Vertices[0][1][1],Vertices[1][1][1],Color,DepthPriority)
```

<a id="sym-1323879"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/CoreSettings.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCoreSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1323880"></a>

## UStreamingSettings::UStreamingSettings

Source/Runtime/Engine/Private/CoreSettings.cpp, строка 191 · function

```
UStreamingSettings::UStreamingSettings()
```

AST · строки 191–213

```
192 Инициализирует — : Super()
194 Записывает в SectionName значение TEXT("Streaming")
196 Записывает в AsyncLoadingThreadEnabled значение false
197 Записывает в WarnIfTimeLimitExceeded значение false
198 Записывает в TimeLimitExceededMultiplier значение 1.5f
199 Записывает в TimeLimitExceededMinTime значение 0.005f
200 Записывает в MinBulkDataSizeForAsyncLoading значение 131072
201 Записывает в UseBackgroundLevelStreaming значение true
202 Записывает в AsyncLoadingTimeLimit значение 5.0f
203 Записывает в AsyncLoadingUseFullTimeLimit значение true
204 Записывает в PriorityAsyncLoadingExtraTime значение 15.0f
205 Записывает в LevelStreamingActorsUpdateTimeLimit значение 5.0f
206 Записывает в PriorityLevelStreamingActorsUpdateExtraTime значение 5.0f
207 Записывает в LevelStreamingComponentsRegistrationGranularity значение 10
208 Записывает в LevelStreamingAddPrimitiveGranularity значение 120
209 Записывает в LevelStreamingUnregisterComponentsTimeLimit значение 1.0f
210 Записывает в LevelStreamingComponentsUnregistrationGranularity значение 5
211 Записывает в EventDrivenLoaderEnabled значение false
212 Записывает в FlushStreamingOnExit значение true
```

<a id="sym-1323881"></a>

## UStreamingSettings::PostInitProperties

Source/Runtime/Engine/Private/CoreSettings.cpp, строка 215 · function

```
void UStreamingSettings::PostInitProperties()
```

AST · строки 215–225

```
217 Вызывает Super::PostInitProperties()
219 Ветка препроцессора — #if WITH_EDITOR
220   Если (IsTemplate())
222     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1323882"></a>

## UGarbageCollectionSettings::UGarbageCollectionSettings

Source/Runtime/Engine/Private/CoreSettings.cpp, строка 227 · function

```
UGarbageCollectionSettings::UGarbageCollectionSettings()
```

AST · строки 227–247

```
228 Инициализирует — : Super()
230 Записывает в SectionName значение TEXT("Garbage Collection")
232 Записывает в TimeBetweenPurgingPendingKillObjects значение 60.0f
233 Записывает в FlushStreamingOnGC значение false
234 Записывает в AllowParallelGC значение true
235 Записывает в IncrementalBeginDestroyEnabled значение true
236 Записывает в NumRetriesBeforeForcingGC значение 0
237 Записывает в MaxObjectsNotConsideredByGC значение 0
238 Записывает в MaxObjectsInEditor значение 12 * 1024 * 1024
239 Записывает в MaxObjectsInGame значение 2 * 1024 * 1024
240 Записывает в CreateGCClusters значение true
241 Записывает в MinGCClusterSize значение 5
242 Записывает в AssetClusteringEnabled значение true
243 Записывает в ActorClusteringEnabled значение true
244 Записывает в VerifyUObjectsAreNotFGCObjects значение true
245 Записывает в GarbageEliminationEnabled значение false
246 Записывает в DumpObjectCountsToLogWhenMaxObjectLimitExceeded значение false
```

<a id="sym-1323883"></a>

## UGarbageCollectionSettings::PostInitProperties

Source/Runtime/Engine/Private/CoreSettings.cpp, строка 249 · function

```
void UGarbageCollectionSettings::PostInitProperties()
```

AST · строки 249–267

```
251 Вызывает Super::PostInitProperties()
253 Ветка препроцессора — #if WITH_EDITOR
254   Если (IsTemplate())
256     Вызывает ImportConsoleVariableValues()
259     Объявляет — bool bGarbageEliminationEnabledIni = false;
260     Если (GConfig->GetBool(TEXT("/Script/Engine.GarbageCollectionSettings"), TEXT("gc.PendingKillEnabled"), bGarbageEliminationEnabledIni, GEngineIni))
263       Записывает в GarbageEliminationEnabled значение bGarbageEliminationEnabledIni
```

<a id="sym-1323884"></a>

## UGarbageCollectionSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/CoreSettings.cpp, строка 270 · function

```
void UGarbageCollectionSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 270–278

```
272 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
274 Если (PropertyChangedEvent.Property)
276   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1323885"></a>

## CubemapHelpers::GenerateLongLatUnwrap

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 41 · function

```
bool CubemapHelpers::GenerateLongLatUnwrap(const FTextureResource * TextureResource,const uint32 AxisDimenion,const EPixelFormat SourcePixelFormat,TArray64<uint8> & BitsOUT,FIntPoint & SizeOUT,EPixelFormat & FormatOUT)
```

AST · строки 41–107

```
43 Объявляет — TRefCountPtr<FBatchedElementParameters> BatchedElementParameters;
44 Записывает в BatchedElementParameters значение new FMipLevelBatchedElementParameters((float)0, (float)-1, false, FMatrix44f::Identity, true, true, false)
45 Объявляет — const FIntPoint LongLatDimensions(AxisDimenion * 2, AxisDimenion);
48 Объявляет — const EPixelFormat TargetPixelFormat = CalculateImageBytes(1, 1, 0, SourcePixelFormat) <= 4 ? PF_B8G8R8A8 : PF_FloatRGBA;
50 Объявляет — UTextureRenderTarget2D* RenderTargetLongLat = NewObject<UTextureRenderTarget2D>();
51 Вызывает check(RenderTargetLongLat)
52 Вызывает RenderTargetLongLat->AddToRoot()
53 Записывает в RenderTargetLongLat->ClearColor значение FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
54 Вызывает RenderTargetLongLat->InitCustomFormat(LongLatDimensions.X, LongLatDimensions.Y, TargetPixelFormat, false)
55 Записывает в RenderTargetLongLat->TargetGamma значение 0
56 Объявляет — FRenderTarget* RenderTarget = RenderTargetLongLat->GameThread_GetRenderTargetResource();
58 Объявляет — FCanvas* Canvas = new FCanvas(RenderTarget, NULL, FGameTime(), GMaxRHIFeatureLevel);
59 Вызывает Canvas->SetRenderTarget_GameThread(RenderTarget)
62 Вызывает Canvas->Clear(FLinearColor(0, 0, 0, 0))
64 Объявляет — FCanvasTileItem TileItem(FVector2D(0.0f, 0.0f), TextureResource, FVector2D(LongLatDimensions.X, LongLatDimensions.Y), FLinearColor::White);
65 Записывает в TileItem.BatchedElementParameters значение BatchedElementParameters
66 Записывает в TileItem.BlendMode значение SE_BLEND_Opaque
67 Вызывает Canvas->DrawItem(TileItem)
69 Вызывает Canvas->Flush_GameThread()
70 Вызывает FlushRenderingCommands()
71 Вызывает Canvas->SetRenderTarget_GameThread(NULL)
72 Вызывает FlushRenderingCommands()
74 Объявляет — int32 ImageBytes = CalculateImageBytes(LongLatDimensions.X, LongLatDimensions.Y, 0, TargetPixelFormat);
76 Вызывает BitsOUT.AddUninitialized(ImageBytes)
78 Объявляет — bool bReadSuccess = false;
79 Выбор ветви — switch (TargetPixelFormat)
81   Ветка PF_B8G8R8A8
82     Записывает в bReadSuccess значение RenderTarget->ReadPixelsPtr((FColor*)BitsOUT.GetData())
83     Выходит из ближайшего цикла или switch — break;
84   Ветка PF_FloatRGBA
86     Объявляет — TArray<FFloat16Color> FloatColors;
87     Записывает в bReadSuccess значение RenderTarget->ReadFloat16Pixels(FloatColors)
88     Вызывает FMemory::Memcpy(BitsOUT.GetData(), FloatColors.GetData(), ImageBytes)
90     Выходит из ближайшего цикла или switch — break;
93 Вызывает RenderTargetLongLat->ReleaseResource()
94 Вызывает RenderTargetLongLat->RemoveFromRoot()
95 Записывает в RenderTargetLongLat значение NULL
96 Операция — delete Canvas
98 Записывает в SizeOUT значение LongLatDimensions
99 Записывает в FormatOUT значение TargetPixelFormat
100 Если (bReadSuccess == false)
103   Вызывает BitsOUT.Empty()
106 Возвращает bReadSuccess
```

<a id="sym-1323886"></a>

## CubemapHelpers::GenerateLongLatUnwrap

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 109 · function

```
bool CubemapHelpers::GenerateLongLatUnwrap(const UTextureCube * CubeTexture,TArray64<uint8> & BitsOUT,FIntPoint & SizeOUT,EPixelFormat & FormatOUT)
```

AST · строки 109–113

```
111 Вызывает check(CubeTexture != NULL)
112 Возвращает GenerateLongLatUnwrap(CubeTexture->GetResource(), CubeTexture->GetSizeX(), CubeTexture->GetPixelFormat(), BitsOUT, SizeOUT, FormatOUT)
```

<a id="sym-1323887"></a>

## CubemapHelpers::GenerateLongLatUnwrap

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 115 · function

```
bool CubemapHelpers::GenerateLongLatUnwrap(const UTextureRenderTargetCube * CubeTarget,TArray64<uint8> & BitsOUT,FIntPoint & SizeOUT,EPixelFormat & FormatOUT)
```

AST · строки 115–119

```
117 Вызывает check(CubeTarget != NULL)
118 Возвращает GenerateLongLatUnwrap(CubeTarget->GetResource(), CubeTarget->SizeX, CubeTarget->GetFormat(), BitsOUT, SizeOUT, FormatOUT)
```

<a id="sym-1323888"></a>

## FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 122 · function

```
FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS()
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1323889"></a>

## FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 124 · function

```
FCubemapTexturePropertiesVS::FCubemapTexturePropertiesVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 124–128

```
124 Инициализирует — : FGlobalShader(Initializer)
127 Вызывает Transform.Bind(Initializer.ParameterMap, TEXT("Transform"), SPF_Mandatory)
```

<a id="sym-1323890"></a>

## FCubemapTexturePropertiesVS::ShouldCompilePermutation

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 130 · function

```
bool FCubemapTexturePropertiesVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsPCPlatform с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает IsPCPlatform(Parameters.Platform)
```

<a id="sym-1323891"></a>

## FCubemapTexturePropertiesVS::SetParameters

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 135 · function

```
void FCubemapTexturePropertiesVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FMatrix & TransformValue)
```

AST · строки 135–139

```
137 Объявляет — FMatrix44f TransformValues[2] = { FMatrix44f(TransformValue), FMatrix44f(TransformValue) };
138 Вызывает SetShaderValue(BatchedParameters, Transform, TransformValues)
```

<a id="sym-1323892"></a>

## FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 141 · prototype

```
FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1323893"></a>

## FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 143 · function

```
FCubemapTexturePropertiesPS::FCubemapTexturePropertiesPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 143–154

```
144 Инициализирует — : FGlobalShader(Initializer)
146 Вызывает CubeTexture.Bind(Initializer.ParameterMap, TEXT("CubeTexture"))
147 Вызывает CubeTextureSampler.Bind(Initializer.ParameterMap, TEXT("CubeTextureSampler"))
148 Вызывает ColorWeights.Bind(Initializer.ParameterMap, TEXT("ColorWeights"))
149 Вызывает PackedProperties0.Bind(Initializer.ParameterMap, TEXT("PackedProperties0"))
150 Вызывает Gamma.Bind(Initializer.ParameterMap, TEXT("Gamma"))
151 Вызывает NumSlices.Bind(Initializer.ParameterMap, TEXT("NumSlices"))
152 Вызывает SliceIndex.Bind(Initializer.ParameterMap, TEXT("SliceIndex"))
153 Вызывает ViewMatrix.Bind(Initializer.ParameterMap, TEXT("ViewMatrix"))
```

<a id="sym-1323894"></a>

## FCubemapTexturePropertiesPS::ShouldCompilePermutation

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 156 · function

```
bool FCubemapTexturePropertiesPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 156–169

```
158 Если (!IsPCPlatform(Parameters.Platform))
160   Возвращает false
163 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
164 Если (PermutationVector.Get<FCubeArray>() && !IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5))
166   Возвращает false
168 Возвращает true
```

<a id="sym-1323895"></a>

## FCubemapTexturePropertiesPS::SetParameters

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 171 · function

```
void FCubemapTexturePropertiesPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * InTexture,const FMatrix & InColorWeightsValue,float InMipLevel,float InSliceIndex,bool bInIsTextureCubeArray,const FMatrix44f & InViewMatrix,bool bInShowLongLatUnwrap,float InGammaValue,bool bInUsePointSampling)
```

AST · строки 171–194

```
173 Если (InTexture != nullptr)
175   Объявляет — FRHISamplerState* SamplerState = bInUsePointSampling ? TStaticSamplerState<SF_Point>::GetRHI() : InTexture->SamplerStateRHI.GetReference();
176   Вызывает SetTextureParameter(BatchedParameters, CubeTexture, CubeTextureSampler, SamplerState, InTexture->TextureRHI)
179 Объявляет — FVector4f PackedProperties0Value(InMipLevel, bInShowLongLatUnwrap ? 1.0f : -1.0f, 0, 0);
180 Вызывает SetShaderValue(BatchedParameters, PackedProperties0, PackedProperties0Value)
181 Вызывает SetShaderValue(BatchedParameters, ColorWeights, (FMatrix44f)InColorWeightsValue)
182 Вызывает SetShaderValue(BatchedParameters, Gamma, InGammaValue)
183 Вызывает SetShaderValue(BatchedParameters, ViewMatrix, InViewMatrix)
186 Если (bInIsTextureCubeArray)
190   Объявляет — const float NumSlicesData = (float)(InTexture != nullptr ? FMath::Max((int32)InTexture->GetSizeZ() / 6, 1) : 1);
191   Вызывает SetShaderValue(BatchedParameters, NumSlices, NumSlicesData)
192   Вызывает SetShaderValue(BatchedParameters, SliceIndex, InSliceIndex)
```

<a id="sym-1323896"></a>

## FMipLevelBatchedElementParameters::BindShaders

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 196 · function

```
void FMipLevelBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 196–218

```
198 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
200 Объявляет — TShaderMapRef<FCubemapTexturePropertiesVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
202 Объявляет — typename FCubemapTexturePropertiesPS::FPermutationDomain PermutationVector;
203 Вызывает PermutationVector.Set<FCubemapTexturePropertiesPS::FHDROutput>(bHDROutput)
204 Вызывает PermutationVector.Set<FCubemapTexturePropertiesPS::FCubeArray>(bIsTextureCubeArray)
206 Объявляет — TShaderMapRef<FCubemapTexturePropertiesPS> PixelShader(GetGlobalShaderMap(InFeatureLevel), PermutationVector);
208 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
209 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
210 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
211 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
213 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
214 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
216 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
217 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, Texture, ColorWeights, MipLevel, SliceIndex, bIsTextureCubeArray, ViewMatrix, bShowLongLatUnwrap, InGamma, bUsePointSampling)
```

<a id="sym-1323897"></a>

## FIESLightProfilePS::FIESLightProfilePS

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 220 · prototype

```
FIESLightProfilePS::FIESLightProfilePS()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1323898"></a>

## FIESLightProfilePS::FIESLightProfilePS

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 222 · function

```
FIESLightProfilePS::FIESLightProfilePS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 222–228

```
223 Инициализирует — : FGlobalShader(Initializer)
225 Вызывает IESTexture.Bind(Initializer.ParameterMap, TEXT("IESTexture"))
226 Вызывает IESTextureSampler.Bind(Initializer.ParameterMap, TEXT("IESTextureSampler"))
227 Вызывает BrightnessInLumens.Bind(Initializer.ParameterMap, TEXT("BrightnessInLumens"))
```

<a id="sym-1323899"></a>

## FIESLightProfilePS::ShouldCompilePermutation

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 230 · function

```
bool FIESLightProfilePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 230–233

```
232 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && !IsConsolePlatform(Parameters.Platform)
```

<a id="sym-1323900"></a>

## FIESLightProfilePS::SetParameters

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 235 · function

```
void FIESLightProfilePS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FTexture * Texture,float InBrightnessInLumens)
```

AST · строки 235–239

```
237 Вызывает SetTextureParameter(BatchedParameters, IESTexture, IESTextureSampler, Texture)
238 Вызывает SetShaderValue(BatchedParameters, BrightnessInLumens, InBrightnessInLumens)
```

<a id="sym-1323901"></a>

## FIESLightProfileBatchedElementParameters::BindShaders

Source/Runtime/Engine/Private/CubemapUnwrapUtils.cpp, строка 241 · function

```
void FIESLightProfileBatchedElementParameters::BindShaders(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,ERHIFeatureLevel::Type InFeatureLevel,const FMatrix & InTransform,const float InGamma,const FMatrix & ColorWeights,const FTexture * Texture)
```

AST · строки 241–258

```
243 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
245 Объявляет — TShaderMapRef<FSimpleElementVS> VertexShader(GetGlobalShaderMap(InFeatureLevel));
246 Объявляет — TShaderMapRef<FIESLightProfilePS> PixelShader(GetGlobalShaderMap(InFeatureLevel));
248 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GSimpleElementVertexDeclaration.VertexDeclarationRHI
249 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
250 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
251 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
253 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
254 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
256 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InTransform)
257 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, Texture, BrightnessInLumens)
```

<a id="sym-1323902"></a>

## ACullDistanceVolume::ACullDistanceVolume

Source/Runtime/Engine/Private/CullDistanceVolume.cpp, строка 10 · function

```
ACullDistanceVolume::ACullDistanceVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–20

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает GetBrushComponent()->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
14 Записывает в GetBrushComponent()->bAlwaysCreatePhysicsState значение true
16 Вызывает CullDistances.Add(FCullDistanceSizePair(0,0))
17 Вызывает CullDistances.Add(FCullDistanceSizePair(10000,0))
19 Записывает в bEnabled значение true
```

<a id="sym-1323903"></a>

## ACullDistanceVolume::Destroyed

Source/Runtime/Engine/Private/CullDistanceVolume.cpp, строка 23 · function

```
void ACullDistanceVolume::Destroyed()
```

AST · строки 23–35

```
25 Вызывает Super::Destroyed()
27 Если (GIsEditor)
29   Объявляет — UWorld* World = GetWorld();
30   Если (World && !World->IsGameWorld())
32     Записывает в World->bDoDelayedUpdateCullDistanceVolumes значение true
```

<a id="sym-1323904"></a>

## ACullDistanceVolume::PostEditChangeProperty

Source/Runtime/Engine/Private/CullDistanceVolume.cpp, строка 37 · function

```
void ACullDistanceVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 37–41

```
39 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
40 Записывает в GetWorld()->bDoDelayedUpdateCullDistanceVolumes значение true
```

<a id="sym-1323905"></a>

## ACullDistanceVolume::PostEditMove

Source/Runtime/Engine/Private/CullDistanceVolume.cpp, строка 43 · function

```
void ACullDistanceVolume::PostEditMove(bool bFinished)
```

AST · строки 43–50

```
45 Вызывает Super::PostEditMove(bFinished)
46 Если (bFinished)
48   Записывает в GetWorld()->bDoDelayedUpdateCullDistanceVolumes значение true
```

<a id="sym-1323906"></a>

## ACullDistanceVolume::CanBeAffectedByVolumes

Source/Runtime/Engine/Private/CullDistanceVolume.cpp, строка 53 · function

```
bool ACullDistanceVolume::CanBeAffectedByVolumes(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 53–76

```
55 Объявляет — AActor* Owner = PrimitiveComponent ? PrimitiveComponent->GetOwner() : nullptr;
58 Если ( Owner // Disregard dynamic actors && (PrimitiveComponent->Mobility == EComponentMobility::Static) // Require cull distance volume support to be enabled. && PrimitiveComponent->bAllowCullDistanceVolume // Skip primitives that is hidden set as we don't want to cull out brush rendering or other helper objects. && PrimitiveComponent->IsVisible() // Disregard prefabs. && !PrimitiveComponent->IsTemplate())
69   Объявляет — UWorld* OwnerWorld = Owner->GetWorld();
70   Если (OwnerWorld && (PrimitiveComponent->GetScene() == Owner->GetWorld()->Scene))
72     Возвращает true
75 Возвращает false
```

<a id="sym-1323907"></a>

## ACullDistanceVolume::GetPrimitiveMaxDrawDistances

Source/Runtime/Engine/Private/CullDistanceVolume.cpp, строка 78 · function

```
void ACullDistanceVolume::GetPrimitiveMaxDrawDistances(TMap<UPrimitiveComponent *,float> & OutCullDistances)
```

AST · строки 78–119

```
81 Если (GetBrushComponent() && CullDistances.Num() > 0 && bEnabled)
83   Перебор — for (TPair<UPrimitiveComponent*, float>& PrimitiveMaxDistancePair : OutCullDistances)
85     Объявляет — UPrimitiveComponent* PrimitiveComponent = PrimitiveMaxDistancePair.Key;
88     Если (EncompassesPoint(PrimitiveComponent->GetComponentLocation()))
91       Объявляет — const float PrimitiveSize = PrimitiveComponent->Bounds.SphereRadius * 2;
92       Объявляет — float CurrentError = FLT_MAX;
93       Объявляет — float CurrentCullDistance = 0.f;
94       Перебор — for (const FCullDistanceSizePair& CullDistancePair : CullDistances)
96         Объявляет — const float Error = FMath::Abs( PrimitiveSize - CullDistancePair.Size );
97         Если (Error < CurrentError)
99           Записывает в CurrentError значение Error
100           Записывает в CurrentCullDistance значение CullDistancePair.CullDistance
104       Объявляет — float& CullDistance = PrimitiveMaxDistancePair.Value;
107       Если (CullDistance > 0.f)
109         Записывает в CullDistance значение FMath::Min(CullDistance, CurrentCullDistance)
112       Иначе
114         Записывает в CullDistance значение CurrentCullDistance
```

<a id="sym-1323908"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/CurveTable.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogCurveTable)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1323909"></a>

## __anona1ea31450111::FScopedCurveTableChange::FScopedCurveTableChange

Source/Runtime/Engine/Private/CurveTable.cpp, строка 32 · function

```
__anona1ea31450111::FScopedCurveTableChange::FScopedCurveTableChange(UCurveTable * InTable)
```

AST · строки 32–38

```
33 Инициализирует — : Table(InTable)
35 Вызывает CriticalSection.Lock()
36 Объявляет — int32& Count = ScopeCount.FindOrAdd(Table);
37 Операция — ++Count
```

<a id="sym-1323910"></a>

## __anona1ea31450111::FScopedCurveTableChange::~FScopedCurveTableChange

Source/Runtime/Engine/Private/CurveTable.cpp, строка 39 · function

```
__anona1ea31450111::FScopedCurveTableChange::~FScopedCurveTableChange()
```

AST · строки 39–50

```
41 Объявляет — int32& Count = ScopeCount.FindChecked(Table);
42 Операция — --Count
43 Если (Count == 0)
45   Вызывает Table->OnCurveTableChanged().Broadcast()
46   Вызывает ScopeCount.Remove(Table)
49 Вызывает CriticalSection.Unlock()
```

<a id="sym-1323911"></a>

## UCurveTable::GetCurveTableChangeCriticalSection

Source/Runtime/Engine/Private/CurveTable.cpp, строка 67 · function

```
FTransactionallySafeCriticalSection & UCurveTable::GetCurveTableChangeCriticalSection()
```

Границы Ctags · строки 67–70

```
69 Возвращает FScopedCurveTableChange::CriticalSection
```

<a id="sym-1323912"></a>

## UCurveTable::UCurveTable

Source/Runtime/Engine/Private/CurveTable.cpp, строка 73 · function

```
UCurveTable::UCurveTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 73–76

```
74 Инициализирует — : Super(ObjectInitializer)
75 Пустое тело функции.
```

<a id="sym-1323913"></a>

## UCurveTable::MakeValidName

Source/Runtime/Engine/Private/CurveTable.cpp, строка 79 · function

```
FName UCurveTable::MakeValidName(const FString & InString)
```

AST · строки 79–100

```
81 Объявляет — FString InvalidChars(INVALID_NAME_CHARACTERS);
83 Объявляет — FString FixedString;
84 Объявляет — TArray<TCHAR, FString::AllocatorType>& FixedCharArray = FixedString.GetCharArray();
87 Цикл — for (int32 CharIdx=0; CharIdx<InString.Len(); CharIdx++)
90   Объявляет — FString Char = InString.Mid(CharIdx, 1);
91   Если (!InvalidChars.Contains(Char))
94     Вызывает FixedCharArray.Add(Char[0])
97 Вызывает FixedCharArray.Add(0)
99 Возвращает FName(*FixedString)
```

<a id="sym-1323914"></a>

## UCurveTable::Serialize

Source/Runtime/Engine/Private/CurveTable.cpp, строка 102 · function

```
void UCurveTable::Serialize(FArchive & Ar)
```

AST · строки 102–264

```
104 Вызывает Super::Serialize(Ar)
106 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
108 Если (Ar.IsLoading())
110   Вызывает CURVETABLE_CHANGE_SCOPE()
112   Объявляет — int32 NumRows;
113   Операция — Ar << NumRows
115   Объявляет — const bool bUpgradingCurveTable = (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ShrinkCurveTableSize);
116   Если (bUpgradingCurveTable)
118     Записывает в CurveTableMode значение (NumRows > 0 ? ECurveTableMode::RichCurves : ECurveTableMode::Empty)
120   Иначе
122     Операция — Ar << CurveTableMode
125   Объявляет — bool bCouldConvertToSimpleCurves = bUpgradingCurveTable;
128   Объявляет — TMap<FName, FRealCurve*> TempMap(RowMap);
130   Вызывает RowMap.Empty(NumRows)
131   Цикл — for (int32 RowIdx = 0; RowIdx < NumRows; RowIdx++)
134     Объявляет — FName RowName;
135     Операция — Ar << RowName
138     Если (CurveTableMode == ECurveTableMode::SimpleCurves)
140       Объявляет — FSimpleCurve* NewCurve = new FSimpleCurve();
141       Вызывает FSimpleCurve::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)NewCurve, FSimpleCurve::StaticStruct(), nullptr)
144       Вызывает RowMap.Add(RowName, NewCurve)
146     Иначе
148       Объявляет — FRichCurve* NewCurve = new FRichCurve();
149       Вызывает FRichCurve::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)NewCurve, FRichCurve::StaticStruct(), nullptr)
152       Вызывает RowMap.Add(RowName, NewCurve)
154       Если (bCouldConvertToSimpleCurves)
156         Объявляет — const TArray<FRichCurveKey>& CurveKeys = NewCurve->GetConstRefOfKeys();
157         Если (CurveKeys.Num() > 0)
159           Объявляет — const ERichCurveInterpMode CommonInterpMode = CurveKeys[0].InterpMode;
160           Перебор — for (const FRichCurveKey& CurveKey : CurveKeys)
162             Если (CurveKey.InterpMode == RCIM_Cubic || CurveKey.InterpMode != CommonInterpMode)
164               Записывает в bCouldConvertToSimpleCurves значение false
165               Выходит из ближайшего цикла или switch — break;
173   Если (bCouldConvertToSimpleCurves)
175     Записывает в CurveTableMode значение (RowMap.Num() > 0 ? ECurveTableMode::SimpleCurves : ECurveTableMode::Empty)
176     Перебор — for (TPair<FName, FRealCurve*>& Curve : RowMap)
178       Объявляет — FSimpleCurve* NewCurve = new FSimpleCurve();
179       Объявляет — FRichCurve* OldCurve = (FRichCurve*)Curve.Value;
181       Объявляет — const TArray<FRichCurveKey>& CurveKeys = OldCurve->GetConstRefOfKeys();
182       Если (CurveKeys.Num() > 0)
184         Вызывает NewCurve->SetKeyInterpMode(CurveKeys[0].InterpMode)
185         Перебор — for (const FRichCurveKey& CurveKey : CurveKeys)
187           Вызывает NewCurve->AddKey(CurveKey.Time, CurveKey.Value)
191       Операция — delete OldCurve
192       Записывает в Curve.Value значение NewCurve
196   Перебор — for (TPair<FName, FRealCurve*>& Curve : TempMap)
198     Операция — delete Curve.Value
201 Иначе
201   Если (Ar.IsSaving())
203     Объявляет — int32 NumRows = RowMap.Num();
204     Операция — Ar << NumRows
206     Операция — Ar << CurveTableMode
209     Цикл — for (auto RowIt = RowMap.CreateIterator(); RowIt; ++RowIt)
212       Объявляет — FName RowName = RowIt.Key();
213       Операция — Ar << RowName
216       Если (CurveTableMode == ECurveTableMode::SimpleCurves)
218         Объявляет — FSimpleCurve* Curve = (FSimpleCurve*)RowIt.Value();
219         Если (Ar.IsCooking() && Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData() && CVar_CurveTable_RemoveRedundantKeys > 0)
221           Вызывает Curve->RemoveRedundantKeys(0.f)
223         Вызывает FSimpleCurve::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)Curve, FSimpleCurve::StaticStruct(), nullptr)
225       Иначе
227         Вызывает check(CurveTableMode == ECurveTableMode::RichCurves)
228         Объявляет — FRichCurve* Curve = (FRichCurve*)RowIt.Value();
229         Если (Ar.IsCooking() && Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData() && CVar_CurveTable_RemoveRedundantKeys > 0)
231           Вызывает Curve->RemoveRedundantAutoTangentKeys(0.f)
233         Вызывает FRichCurve::StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)Curve, FRichCurve::StaticStruct(), nullptr)
237   Иначе
237     Если (Ar.IsCountingMemory())
239       Вызывает RowMap.CountBytes(Ar)
241       Если (CurveTableMode == ECurveTableMode::SimpleCurves)
243         Объявляет — const size_t SizeOfDirectCurveAllocs = sizeof(FSimpleCurve) * RowMap.Num();
244         Вызывает Ar.CountBytes(SizeOfDirectCurveAllocs, SizeOfDirectCurveAllocs)
246         Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : RowMap)
248           Объявляет — FSimpleCurve* Curve = (FSimpleCurve*)CurveRow.Value;
249           Вызывает Curve->Keys.CountBytes(Ar)
252       Иначе
252         Если (CurveTableMode == ECurveTableMode::RichCurves)
254           Объявляет — const size_t SizeOfDirectCurveAllocs = sizeof(FRichCurve) * RowMap.Num();
255           Вызывает Ar.CountBytes(SizeOfDirectCurveAllocs, SizeOfDirectCurveAllocs)
257           Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : RowMap)
259             Объявляет — FRichCurve* Curve = (FRichCurve*)CurveRow.Value;
260             Вызывает Curve->Keys.CountBytes(Ar)
```

<a id="sym-1323915"></a>

## UCurveTable::FinishDestroy

Source/Runtime/Engine/Private/CurveTable.cpp, строка 266 · function

```
void UCurveTable::FinishDestroy()
```

AST · строки 266–273

```
268 Вызывает CURVETABLE_CHANGE_SCOPE()
270 Вызывает Super::FinishDestroy()
272 Вызывает EmptyTable()
```

<a id="sym-1323916"></a>

## UCurveTable::GetAssetRegistryTags

Source/Runtime/Engine/Private/CurveTable.cpp, строка 276 · function

```
void UCurveTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 276–284

```
278 Если (AssetImportData)
280   Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
283 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1323917"></a>

## UCurveTable::PostInitProperties

Source/Runtime/Engine/Private/CurveTable.cpp, строка 286 · function

```
void UCurveTable::PostInitProperties()
```

AST · строки 286–294

```
288 Если (!HasAnyFlags(RF_ClassDefaultObject))
290   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
293 Вызывает Super::PostInitProperties()
```

<a id="sym-1323918"></a>

## UCurveTable::PostLoad

Source/Runtime/Engine/Private/CurveTable.cpp, строка 296 · function

```
void UCurveTable::PostLoad()
```

AST · строки 296–305

```
298 Вызывает Super::PostLoad()
299 Если (!ImportPath_DEPRECATED.IsEmpty() && AssetImportData)
301   Объявляет — FAssetImportInfo Info;
302   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(ImportPath_DEPRECATED))
303   Записывает в AssetImportData->SourceData значение MoveTemp(Info)
```

<a id="sym-1323919"></a>

## GetTableAsString_Internal

Source/Runtime/Engine/Private/CurveTable.cpp, строка 309 · function

```
void GetTableAsString_Internal(const TMap<FName,T * > & RowMap,FString & Result)
```

AST · строки 309–350

```
311 Объявляет — TArray<FName> Names;
312 Объявляет — TArray<T*> Curves;
315 Вызывает RowMap.GenerateKeyArray(Names)
316 Вызывает RowMap.GenerateValueArray(Curves)
319 Объявляет — int32 LongestCurveIndex = 0;
320 Цикл — for (int32 CurvesIdx = 1; CurvesIdx < Curves.Num(); CurvesIdx++)
322   Если (Curves[CurvesIdx]->GetNumKeys() > Curves[LongestCurveIndex]->GetNumKeys())
324     Записывает в LongestCurveIndex значение CurvesIdx
329 Обновляет Result операцией += с TEXT("---")
330 Цикл — for (auto It(Curves[LongestCurveIndex]->GetKeyIterator()); It; ++It)
332   Обновляет Result операцией += с FString::Printf(TEXT(",%f"), It->Time)
334 Обновляет Result операцией += с TEXT("\n")
337 Цикл — for (int32 CurvesIdx = 0; CurvesIdx < Curves.Num(); CurvesIdx++)
340   Обновляет Result операцией += с Names[CurvesIdx].ToString()
343   Цикл — for (auto It(Curves[CurvesIdx]->GetKeyIterator()); It; ++It)
345     Обновляет Result операцией += с FString::Printf(TEXT(",%f"), It->Value)
348   Обновляет Result операцией += с TEXT("\n")
```

<a id="sym-1323920"></a>

## UCurveTable::GetTableAsString

Source/Runtime/Engine/Private/CurveTable.cpp, строка 352 · function

```
FString UCurveTable::GetTableAsString() const
```

AST · строки 352–372

```
354 Объявляет — FString Result;
356 Если (RowMap.Num() > 0)
358   Если (CurveTableMode == ECurveTableMode::SimpleCurves)
360     Вызывает GetTableAsString_Internal<FSimpleCurve>(*reinterpret_cast<const TMap<FName, FSimpleCurve*>*>(&RowMap), Result)
362   Иначе
364     Вызывает GetTableAsString_Internal<FRichCurve>(*reinterpret_cast<const TMap<FName, FRichCurve*>*>(&RowMap), Result)
367 Иначе
369   Обновляет Result операцией += с FString("No data in row curve!\n")
371 Возвращает Result
```

<a id="sym-1323921"></a>

## GetTableAsCSV_Internal

Source/Runtime/Engine/Private/CurveTable.cpp, строка 375 · function

```
void GetTableAsCSV_Internal(const TMap<FName,T * > & RowMap,FString & Result)
```

AST · строки 375–416

```
377 Объявляет — TArray<FName> Names;
378 Объявляет — TArray<T*> Curves;
381 Вызывает RowMap.GenerateKeyArray(Names)
382 Вызывает RowMap.GenerateValueArray(Curves)
385 Объявляет — int32 LongestCurveIndex = 0;
386 Цикл — for (int32 CurvesIdx = 1; CurvesIdx < Curves.Num(); CurvesIdx++)
388   Если (Curves[CurvesIdx]->GetNumKeys() > Curves[LongestCurveIndex]->GetNumKeys())
390     Записывает в LongestCurveIndex значение CurvesIdx
395 Обновляет Result операцией += с TEXT("---")
396 Цикл — for (auto It(Curves[LongestCurveIndex]->GetKeyIterator()); It; ++It)
398   Обновляет Result операцией += с FString::Printf(TEXT(",%f"), It->Time)
400 Обновляет Result операцией += с TEXT("\n")
403 Цикл — for (int32 CurvesIdx = 0; CurvesIdx < Curves.Num(); CurvesIdx++)
406   Обновляет Result операцией += с Names[CurvesIdx].ToString()
409   Цикл — for (auto It(Curves[CurvesIdx]->GetKeyIterator()); It; ++It)
411     Обновляет Result операцией += с FString::Printf(TEXT(",%f"), It->Value)
414   Обновляет Result операцией += с TEXT("\n")
```

<a id="sym-1323922"></a>

## UCurveTable::GetTableAsCSV

Source/Runtime/Engine/Private/CurveTable.cpp, строка 418 · function

```
FString UCurveTable::GetTableAsCSV() const
```

AST · строки 418–435

```
420 Объявляет — FString Result;
422 Если (RowMap.Num() > 0)
424   Если (CurveTableMode == ECurveTableMode::SimpleCurves)
426     Вызывает GetTableAsCSV_Internal<FSimpleCurve>(*reinterpret_cast<const TMap<FName, FSimpleCurve*>*>(&RowMap), Result)
428   Иначе
430     Вызывает GetTableAsCSV_Internal<FRichCurve>(*reinterpret_cast<const TMap<FName, FRichCurve*>*>(&RowMap), Result)
434 Возвращает Result
```

<a id="sym-1323923"></a>

## UCurveTable::GetTableAsJSON

Source/Runtime/Engine/Private/CurveTable.cpp, строка 437 · function

```
FString UCurveTable::GetTableAsJSON() const
```

AST · строки 437–448

```
440 Объявляет — FString Result;
441 Объявляет — TSharedRef< TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&Result);
442 Если (!WriteTableAsJSON(JsonWriter))
444   Возвращает TEXT("No data in row curve!\n")
446 Вызывает JsonWriter->Close()
447 Возвращает Result
```

<a id="sym-1323924"></a>

## WriteTableAsJSON_Internal

Source/Runtime/Engine/Private/CurveTable.cpp, строка 451 · function

```
void WriteTableAsJSON_Internal(const TMap<FName,T * > & RowMap,const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,bool bAsArray)
```

AST · строки 451–502

```
453 Объявляет — TArray<FName> Names;
454 Объявляет — TArray<T*> Curves;
457 Вызывает RowMap.GenerateKeyArray(Names)
458 Вызывает RowMap.GenerateValueArray(Curves)
461 Объявляет — int32 LongestCurveIndex = 0;
462 Цикл — for (int32 CurvesIdx = 1; CurvesIdx < Curves.Num(); CurvesIdx++)
464   Если (Curves[CurvesIdx]->GetNumKeys() > Curves[LongestCurveIndex]->GetNumKeys())
466     Записывает в LongestCurveIndex значение CurvesIdx
470 Если (bAsArray)
472   Вызывает JsonWriter->WriteArrayStart()
476 Цикл — for (int32 CurvesIdx = 0; CurvesIdx < Curves.Num(); CurvesIdx++)
478   Если (bAsArray)
480     Вызывает JsonWriter->WriteObjectStart()
482     Вызывает JsonWriter->WriteValue(TEXT("Name"), Names[CurvesIdx].ToString())
484   Иначе
486     Вызывает JsonWriter->WriteObjectStart(Names[CurvesIdx].ToString())
489   Объявляет — auto LongIt(Curves[LongestCurveIndex]->GetKeyIterator());
490   Цикл — for (auto It(Curves[CurvesIdx]->GetKeyIterator()); It; ++It)
492     Вызывает JsonWriter->WriteValue(FString::SanitizeFloat(LongIt->Time, 0), It->Value)
493     Операция — ++LongIt
495   Вызывает JsonWriter->WriteObjectEnd()
498 Если (bAsArray)
500   Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1323925"></a>

## UCurveTable::WriteTableAsJSON

Source/Runtime/Engine/Private/CurveTable.cpp, строка 505 · function

```
bool UCurveTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,bool bAsArray) const
```

AST · строки 505–522

```
507 Если (RowMap.Num() <= 0)
509   Возвращает false
512 Если (CurveTableMode == ECurveTableMode::SimpleCurves)
514   Вызывает WriteTableAsJSON_Internal<CharType, FSimpleCurve>(*reinterpret_cast<const TMap<FName, FSimpleCurve*>*>(&RowMap), JsonWriter, bAsArray)
516 Иначе
518   Вызывает WriteTableAsJSON_Internal<CharType, FRichCurve>(*reinterpret_cast<const TMap<FName, FRichCurve*>*>(&RowMap), JsonWriter, bAsArray)
521 Возвращает true
```

<a id="sym-1323926"></a>

## UCurveTable::WriteTableAsJSON

Source/Runtime/Engine/Private/CurveTable.cpp, строка 524 · prototype

```
bool UCurveTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<TCHAR,TPrettyJsonPrintPolicy<TCHAR>>> & JsonWriter,bool bAsArray) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1323927"></a>

## UCurveTable::WriteTableAsJSON

Source/Runtime/Engine/Private/CurveTable.cpp, строка 525 · prototype

```
bool UCurveTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<ANSICHAR,TPrettyJsonPrintPolicy<ANSICHAR>>> & JsonWriter,bool bAsArray) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1323928"></a>

## UCurveTable::EmptyTable

Source/Runtime/Engine/Private/CurveTable.cpp, строка 527 · function

```
void UCurveTable::EmptyTable()
```

AST · строки 527–551

```
529 Вызывает CURVETABLE_CHANGE_SCOPE()
531 Если (RowMap.Num() > 0)
533   Перебор — for (const TPair<FName, FRealCurve*>& CurveRow : RowMap)
535     Операция — delete CurveRow.Value
539   Вызывает RowMap.Empty()
541   Если (HasAnyFlags(RF_LoadCompleted) || !HasAnyFlags(RF_WasLoaded))
546     Вызывает UCurveTable::InvalidateAllCachedCurves()
550 Записывает в CurveTableMode значение ECurveTableMode::Empty
```

<a id="sym-1323929"></a>

## UCurveTable::RemoveRow

Source/Runtime/Engine/Private/CurveTable.cpp, строка 553 · function

```
void UCurveTable::RemoveRow(FName RowName)
```

AST · строки 553–561

```
555 Объявляет — FRealCurve* Curve = nullptr;
556 Вызывает RowMap.RemoveAndCopyValue(RowName, Curve)
557 Если (Curve != nullptr)
559   Операция — delete Curve
```

<a id="sym-1323930"></a>

## UCurveTable::AddRichCurve

Source/Runtime/Engine/Private/CurveTable.cpp, строка 563 · function

```
FRichCurve & UCurveTable::AddRichCurve(FName RowName)
```

Границы Ctags · строки 563–580

```
565 Вызывает check(CurveTableMode != ECurveTableMode::SimpleCurves)
566 Записывает в CurveTableMode значение ECurveTableMode::RichCurves
568 Объявляет — FRichCurve* Result = new FRichCurve();
569 Если (FRealCurve** Curve = RowMap.Find(RowName))
571   Операция — delete *Curve
572   Записывает в *Curve значение Result
574 Иначе
576   Вызывает RowMap.Add(RowName, Result)
579 Возвращает *Result
```

<a id="sym-1323931"></a>

## UCurveTable::AddSimpleCurve

Source/Runtime/Engine/Private/CurveTable.cpp, строка 582 · function

```
FSimpleCurve & UCurveTable::AddSimpleCurve(FName RowName)
```

Границы Ctags · строки 582–599

```
584 Вызывает check(CurveTableMode != ECurveTableMode::RichCurves)
585 Записывает в CurveTableMode значение ECurveTableMode::SimpleCurves
587 Объявляет — FSimpleCurve* Result = new FSimpleCurve();
588 Если (FRealCurve** Curve = RowMap.Find(RowName))
590   Операция — delete *Curve
591   Записывает в *Curve значение Result
593 Иначе
595   Вызывает RowMap.Add(RowName, Result)
598 Возвращает *Result
```

<a id="sym-1323932"></a>

## UCurveTable::RenameRow

Source/Runtime/Engine/Private/CurveTable.cpp, строка 601 · function

```
void UCurveTable::RenameRow(const FName & CurveName,const FName & NewCurveName)
```

AST · строки 601–611

```
603 Если (CurveName != NewCurveName && !RowMap.Contains(NewCurveName))
605   Если (FRealCurve** Curve = RowMap.Find(CurveName))
607     Вызывает RowMap.Add(NewCurveName, *Curve)
608     Вызывает RowMap.Remove(CurveName)
```

<a id="sym-1323933"></a>

## UCurveTable::DeleteRow

Source/Runtime/Engine/Private/CurveTable.cpp, строка 613 · function

```
void UCurveTable::DeleteRow(const FName & CurveName)
```

AST · строки 613–620

```
615 Объявляет — FRealCurve* CurveToDelete = nullptr;
616 Если (RowMap.RemoveAndCopyValue(CurveName, CurveToDelete))
618   Операция — delete CurveToDelete
```

<a id="sym-1323934"></a>

## GetCurveValues

Source/Runtime/Engine/Private/CurveTable.cpp, строка 623 · function

```
void GetCurveValues(const TArray<const TCHAR * > & Cells,TArray<float> & Values)
```

AST · строки 623–635

```
626 Если (Cells.Num() >= 2)
628   Вызывает Values.Reserve(Values.Num() + Cells.Num() - 1)
630   Цикл — for (int32 ColIdx = 1; ColIdx < Cells.Num(); ColIdx++)
632     Вызывает Values.Add(FCString::Atof(Cells[ColIdx]))
```

<a id="sym-1323935"></a>

## FindDuplicateXValues

Source/Runtime/Engine/Private/CurveTable.cpp, строка 637 · function

```
bool FindDuplicateXValues(const TArray<float> & XValues,const FString & ContextString,TArray<FString> & OutProblems)
```

AST · строки 637–654

```
639 Объявляет — bool bDoesContainDuplicates = false;
640 Объявляет — int32 NumColumns = XValues.Num();
641 Цикл — for (int32 ColIdx = 0; ColIdx < NumColumns; ++ColIdx)
643   Цикл — for (int32 InnerIdx = ColIdx + 1; InnerIdx < NumColumns; ++InnerIdx)
645     Если (XValues[ColIdx] == XValues[InnerIdx])
647       Записывает в bDoesContainDuplicates значение true
648       Вызывает OutProblems.Add(FString::Printf(TEXT("Found duplicate columns in %s. %f is used in columns %d and %d"), *ContextString, XValues[ColIdx], ColIdx, InnerIdx))
653 Возвращает bDoesContainDuplicates
```

<a id="sym-1323936"></a>

## UCurveTable::CreateTableFromCSVString

Source/Runtime/Engine/Private/CurveTable.cpp, строка 656 · function

```
TArray<FString> UCurveTable::CreateTableFromCSVString(const FString & InString,ERichCurveInterpMode InterpMode)
```

AST · строки 656–760

```
658 Вызывает CURVETABLE_CHANGE_SCOPE()
661 Объявляет — TArray<FString> OutProblems;
663 Объявляет — const FCsvParser Parser(InString);
664 Объявляет — const FCsvParser::FRows& Rows = Parser.GetRows();
667 Если (Rows.Num() <= 1)
669   Вызывает OutProblems.Add(FString("Too few rows."))
670   Возвращает OutProblems
674 Вызывает EmptyTable()
676 Записывает в CurveTableMode значение (InterpMode != RCIM_Cubic ? ECurveTableMode::SimpleCurves : ECurveTableMode::RichCurves)
678 Ветка препроцессора — #if WITH_EDITORONLY_DATA
679   Записывает в ImportCurveInterpMode значение InterpMode
682 Объявляет — TArray<float> XValues;
683 Вызывает GetCurveValues(Rows[0], XValues)
686 Если (FindDuplicateXValues(XValues, TEXT("UCurveTable::CreateTableFromCSVString"), OutProblems))
688   Возвращает OutProblems
692 Цикл — for (int32 RowIdx = 1; RowIdx < Rows.Num(); RowIdx++)
694   Объявляет — const TArray<const TCHAR*>& Row = Rows[RowIdx];
697   Если (Row.Num() < 1)
699     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' has too few cells."), RowIdx))
700     Переходит к следующей итерации — continue;
704   Объявляет — FName RowName = MakeValidName(Row[0]);
707   Если (RowName == NAME_None)
709     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' missing a name."), RowIdx))
710     Переходит к следующей итерации — continue;
714   Если (RowMap.Find(RowName) != nullptr)
716     Вызывает OutProblems.Add(FString::Printf(TEXT("Duplicate row name '%s'."), *RowName.ToString()))
717     Переходит к следующей итерации — continue;
720   Объявляет — TArray<float> YValues;
721   Вызывает GetCurveValues(Row, YValues)
723   Если (XValues.Num() != YValues.Num())
725     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%s' does not have the right number of columns."), *RowName.ToString()))
726     Переходит к следующей итерации — continue;
729   Если (CurveTableMode == ECurveTableMode::SimpleCurves)
731     Объявляет — FSimpleCurve* NewCurve = new FSimpleCurve();
732     Вызывает NewCurve->SetKeyInterpMode(InterpMode)
734     Цикл — for (int32 ColumnIdx = 0; ColumnIdx < XValues.Num(); ColumnIdx++)
736       Вызывает NewCurve->AddKey(XValues[ColumnIdx], YValues[ColumnIdx])
739     Вызывает RowMap.Add(RowName, NewCurve)
741   Иначе
743     Объявляет — FRichCurve* NewCurve = new FRichCurve();
745     Цикл — for (int32 ColumnIdx = 0; ColumnIdx < XValues.Num(); ColumnIdx++)
747       Объявляет — FKeyHandle KeyHandle = NewCurve->AddKey(XValues[ColumnIdx], YValues[ColumnIdx]);
748       Вызывает NewCurve->SetKeyInterpMode(KeyHandle, InterpMode)
751     Вызывает RowMap.Add(RowName, NewCurve)
755 Вызывает OnCurveTableChanged().Broadcast()
757 Вызывает Modify(true)
759 Возвращает OutProblems
```

<a id="sym-1323937"></a>

## CopySharedInterpolationMode

Source/Runtime/Engine/Private/CurveTable.cpp, строка 763 · function

```
void CopySharedInterpolationMode(const CurveType * SourceCurve,CurveType * TargetCurve)
```

AST · строки 763–763

```
763 Пустое тело функции.
```

<a id="sym-1323938"></a>

## CopySharedInterpolationMode

Source/Runtime/Engine/Private/CurveTable.cpp, строка 766 · function

```
void CopySharedInterpolationMode(const FSimpleCurve * SourceCurve,FSimpleCurve * TargetCurve)
```

AST · строки 766–772

```
768 Если (SourceCurve && TargetCurve)
770   Вызывает TargetCurve->SetKeyInterpMode(SourceCurve->GetKeyInterpMode())
```

<a id="sym-1323939"></a>

## CopyRowsToTable

Source/Runtime/Engine/Private/CurveTable.cpp, строка 775 · function

```
void CopyRowsToTable(const TMap<FName,CurveType * > & SourceRows,TMap<FName,FRealCurve * > & RowMap,TArray<FString> & OutProblems)
```

AST · строки 775–805

```
777 Перебор — for (const TPair<FName, CurveType*>& CurveRow : SourceRows)
779   Объявляет — CurveType* NewCurve = new CurveType();
780   Объявляет — CurveType* InCurve = CurveRow.Value;
781   Объявляет — const TArray<CurveKeyType>& CurveKeys = InCurve->GetConstRefOfKeys();
782   Вызывает NewCurve->SetKeys(CurveKeys)
785   Вызывает CopySharedInterpolationMode(InCurve, NewCurve)
787   Ветка препроцессора — #if WITH_EDITOR
789     Объявляет — TArray<float> XValues;
790     Вызывает XValues.Reserve(CurveKeys.Num())
791     Перебор — for (const CurveKeyType& Key : CurveKeys)
793       Вызывает XValues.Add(Key.Time)
795     Объявляет — FString ContextString = FString::Printf(TEXT("UCurveTable::CreateTableFromOtherTable (row=%s)"), *CurveRow.Key.ToString());
797     Если (FindDuplicateXValues(XValues, ContextString, OutProblems))
799       Переходит к следующей итерации — continue;
803   Вызывает RowMap.Add(CurveRow.Key, NewCurve)
```

<a id="sym-1323940"></a>

## UCurveTable::CreateTableFromOtherTable

Source/Runtime/Engine/Private/CurveTable.cpp, строка 807 · function

```
TArray<FString> UCurveTable::CreateTableFromOtherTable(const UCurveTable * InTable)
```

AST · строки 807–845

```
809 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UCurveTable::CreateTableFromOtherTable)
811 Вызывает CURVETABLE_CHANGE_SCOPE()
814 Объявляет — TArray<FString> OutProblems;
816 Если (InTable == nullptr)
818   Вызывает OutProblems.Add(TEXT("No input table provided"))
819   Возвращает OutProblems
822 Объявляет — const bool bUseSimpleCurves = (InTable->CurveTableMode == ECurveTableMode::SimpleCurves);
824 Если (bUseSimpleCurves)
827   Объявляет — TMap<FName, FSimpleCurve*> InRowMapCopy = InTable->GetSimpleCurveRowMap();
828   Вызывает EmptyTable()
829   Вызывает CopyRowsToTable<FSimpleCurve, FSimpleCurveKey>(InRowMapCopy, RowMap, OutProblems)
831 Иначе
834   Объявляет — TMap<FName, FRichCurve*> InRowMapCopy = InTable->GetRichCurveRowMap();
835   Вызывает EmptyTable()
836   Вызывает CopyRowsToTable<FRichCurve, FRichCurveKey>(InRowMapCopy, RowMap, OutProblems)
839 Записывает в CurveTableMode значение InTable->CurveTableMode
844 Возвращает OutProblems
```

<a id="sym-1323941"></a>

## UCurveTable::CreateTableFromJSONString

Source/Runtime/Engine/Private/CurveTable.cpp, строка 847 · function

```
TArray<FString> UCurveTable::CreateTableFromJSONString(const FString & InString,ERichCurveInterpMode InterpMode)
```

AST · строки 847–1003

```
849 Вызывает CURVETABLE_CHANGE_SCOPE()
852 Объявляет — TArray<FString> OutProblems;
854 Если (InString.IsEmpty())
856   Вызывает OutProblems.Add(TEXT("Input data is empty."))
857   Возвращает OutProblems
860 Объявляет — TArray< TSharedPtr<FJsonValue> > ParsedTableRows;
862 Объявляет — const TSharedRef< TJsonReader<TCHAR> > JsonReader = TJsonReaderFactory<TCHAR>::Create(InString);
863 Если (!FJsonSerializer::Deserialize(JsonReader, ParsedTableRows) || ParsedTableRows.Num() == 0)
865   Вызывает OutProblems.Add(FString::Printf(TEXT("Failed to parse the JSON data. Error: %s"), *JsonReader->GetErrorMessage()))
866   Возвращает OutProblems
871 Вызывает EmptyTable()
873 Записывает в CurveTableMode значение (InterpMode != RCIM_Cubic ? ECurveTableMode::SimpleCurves : ECurveTableMode::RichCurves)
875 Ветка препроцессора — #if WITH_EDITORONLY_DATA
876   Записывает в ImportCurveInterpMode значение InterpMode
880 Цикл — for (int32 RowIdx = 0; RowIdx < ParsedTableRows.Num(); ++RowIdx)
882   Объявляет — const TSharedPtr<FJsonValue>& ParsedTableRowValue = ParsedTableRows[RowIdx];
883   Объявляет — TSharedPtr<FJsonObject> ParsedTableRowObject = ParsedTableRowValue->AsObject();
884   Если (!ParsedTableRowObject.IsValid())
886     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' is not a valid JSON object."), RowIdx))
887     Переходит к следующей итерации — continue;
891   Объявляет — static const FString RowNameJsonKey = "Name";
892   Объявляет — const FName RowName = MakeValidName(ParsedTableRowObject->GetStringField(RowNameJsonKey));
895   Если (RowName == NAME_None)
897     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' missing a name."), RowIdx))
898     Переходит к следующей итерации — continue;
902   Если (RowMap.Find(RowName) != nullptr)
904     Вызывает OutProblems.Add(FString::Printf(TEXT("Duplicate row name '%s'."), *RowName.ToString()))
905     Переходит к следующей итерации — continue;
909   Объявляет — FSimpleCurve* NewSimpleCurve = nullptr;
910   Объявляет — FRichCurve* NewRichCurve = nullptr;
912   Если (CurveTableMode == ECurveTableMode::SimpleCurves)
914     Записывает в NewSimpleCurve значение new FSimpleCurve()
915     Вызывает NewSimpleCurve->SetKeyInterpMode(InterpMode)
917   Иначе
919     Записывает в NewRichCurve значение new FRichCurve()
922   Перебор — for (const auto& ParsedTableRowEntry : ParsedTableRowObject->Values)
925     Если (FStringView(ParsedTableRowEntry.Key) == RowNameJsonKey)
927       Переходит к следующей итерации — continue;
931     Объявляет — float EntryKey = 0.0f;
932     Если (!LexTryParseString(EntryKey, *ParsedTableRowEntry.Key))
934       Вызывает OutProblems.Add(FString::Printf(TEXT("Key '%s' on row '%s' is not a float and cannot be parsed."), *ParsedTableRowEntry.Key, *RowName.ToString()))
935       Переходит к следующей итерации — continue;
939     Объявляет — double EntryValue = 0.0;
940     Если (!ParsedTableRowEntry.Value->TryGetNumber(EntryValue))
942       Вызывает OutProblems.Add(FString::Printf(TEXT("Entry '%s' on row '%s' is not a float and cannot be parsed."), *ParsedTableRowEntry.Key, *RowName.ToString()))
943       Переходит к следующей итерации — continue;
946     Если (NewSimpleCurve)
948       Вызывает NewSimpleCurve->AddKey(EntryKey, static_cast<float>(EntryValue))
950     Иначе
952       Вызывает checkSlow(NewRichCurve)
953       Объявляет — FKeyHandle KeyHandle = NewRichCurve->AddKey(EntryKey, static_cast<float>(EntryValue));
954       Вызывает NewRichCurve->SetKeyInterpMode(KeyHandle, InterpMode)
959   Объявляет — TArray<float> XValues;
960   Если (NewSimpleCurve)
962     Объявляет — const TArray<FSimpleCurveKey>& CurveKeys = NewSimpleCurve->GetConstRefOfKeys();
963     Вызывает XValues.Reserve(CurveKeys.Num())
964     Перебор — for (const FSimpleCurveKey& Key : CurveKeys)
966       Вызывает XValues.Add(Key.Time)
969   Иначе
971     Вызывает checkSlow(NewRichCurve)
972     Объявляет — const TArray<FRichCurveKey>& CurveKeys = NewRichCurve->GetConstRefOfKeys();
973     Вызывает XValues.Reserve(CurveKeys.Num())
974     Перебор — for (const FRichCurveKey& Key : CurveKeys)
976       Вызывает XValues.Add(Key.Time)
981   Объявляет — FString ContextString = FString::Printf(TEXT("UCurveTable::CreateTableFromJSONString (row=%s)"), *RowName.ToString());
982   Если (FindDuplicateXValues(XValues, ContextString, OutProblems))
984     Переходит к следующей итерации — continue;
987   Если (NewSimpleCurve)
989     Вызывает RowMap.Add(RowName, NewSimpleCurve)
991   Иначе
993     Вызывает checkSlow(NewRichCurve)
994     Вызывает RowMap.Add(RowName, NewRichCurve)
998 Вызывает OnCurveTableChanged().Broadcast()
1000 Вызывает Modify(true)
1002 Возвращает OutProblems
```

<a id="sym-1323942"></a>

## UCurveTable::GetCurves

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1005 · function

```
TArray<FRichCurveEditInfoConst> UCurveTable::GetCurves() const
```

AST · строки 1005–1015

```
1007 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
1009 Цикл — for (auto Iter = RowMap.CreateConstIterator(); Iter; ++Iter)
1011   Вызывает Curves.Add(FRichCurveEditInfoConst(Iter.Value(), Iter.Key()))
1014 Возвращает Curves
```

<a id="sym-1323943"></a>

## UCurveTable::GetCurves

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1017 · function

```
void UCurveTable::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 1017–1023

```
1019 Цикл — for (auto Iter = RowMap.CreateConstIterator(); Iter; ++Iter)
1021   Вызывает Curves.Add(FRichCurveEditInfoConst(Iter.Value(), Iter.Key()))
```

<a id="sym-1323944"></a>

## UCurveTable::GetCurves

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1025 · function

```
TArray<FRichCurveEditInfo> UCurveTable::GetCurves()
```

AST · строки 1025–1035

```
1027 Объявляет — TArray<FRichCurveEditInfo> Curves;
1029 Цикл — for (auto Iter = RowMap.CreateIterator(); Iter; ++Iter)
1031   Вызывает Curves.Add(FRichCurveEditInfo(Iter.Value(), Iter.Key()))
1034 Возвращает Curves
```

<a id="sym-1323945"></a>

## UCurveTable::ModifyOwner

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1037 · function

```
void UCurveTable::ModifyOwner()
```

Передаёт управление Modify с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1037–1040

```
1039 Вызывает Modify(true)
```

<a id="sym-1323946"></a>

## UCurveTable::MakeTransactional

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1042 · function

```
void UCurveTable::MakeTransactional()
```

AST · строки 1042–1045

```
1044 Вызывает SetFlags(GetFlags() | RF_Transactional)
```

<a id="sym-1323947"></a>

## UCurveTable::OnCurveChanged

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1047 · function

```
void UCurveTable::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 1047–1051

```
1049 Вызывает CURVETABLE_CHANGE_SCOPE()
1050 Вызывает OnCurveTableChanged().Broadcast()
```

<a id="sym-1323948"></a>

## UCurveTable::IsValidCurve

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1053 · function

```
bool UCurveTable::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 1053–1064

```
1055 Цикл — for (auto Iter = RowMap.CreateConstIterator(); Iter; ++Iter)
1057   Если (CurveInfo.CurveToEdit == Iter.Value())
1059     Возвращает true
1063 Возвращает false
```

<a id="sym-1323949"></a>

## UCurveTable::InvalidateAllCachedCurves

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1066 · function

```
void UCurveTable::InvalidateAllCachedCurves()
```

AST · строки 1066–1069

```
1068 Операция — GlobalCachedCurveID++
```

<a id="sym-1323950"></a>

## UCurveTable::GetOwners

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1072 · function

```
TArray<const UObject * > UCurveTable::GetOwners() const
```

AST · строки 1072–1078

```
1074 Объявляет — TArray<const UObject*> Owners;
1075 Вызывает Owners.Add(this)
1077 Возвращает Owners
```

<a id="sym-1323951"></a>

## UCurveTable::PostEditChangeProperty

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1081 · function

```
void UCurveTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1081–1086

```
1083 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1085 Вызывает OnCurveTableChanged().Broadcast()
```

<a id="sym-1323952"></a>

## FCurveTableRowHandle::GetCurve

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1092 · function

```
FRealCurve * FCurveTableRowHandle::GetCurve(const FString & ContextString,bool bWarnIfNotFound) const
```

AST · строки 1092–1104

```
1094 Если (CurveTable == nullptr)
1096   Если (RowName != NAME_None)
1098     Вызывает UE_CLOGF(bWarnIfNotFound, LogCurveTable, Warning, "FCurveTableRowHandle::FindRow : No CurveTable for row %ls (%ls).", *RowName.ToString(), *ContextString)
1100   Возвращает nullptr
1103 Возвращает CurveTable->FindCurve(RowName, ContextString, bWarnIfNotFound)
```

<a id="sym-1323953"></a>

## FCurveTableRowHandle::GetRichCurve

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1106 · function

```
FRichCurve * FCurveTableRowHandle::GetRichCurve(const FString & ContextString,bool bWarnIfNotFound) const
```

AST · строки 1106–1118

```
1108 Если (CurveTable == nullptr)
1110   Если (RowName != NAME_None)
1112     Вызывает UE_CLOGF(bWarnIfNotFound, LogCurveTable, Warning, "FCurveTableRowHandle::FindRow : No CurveTable for row %ls (%ls).", *RowName.ToString(), *ContextString)
1114   Возвращает nullptr
1117 Возвращает CurveTable->FindRichCurve(RowName, ContextString, bWarnIfNotFound)
```

<a id="sym-1323954"></a>

## FCurveTableRowHandle::GetSimpleCurve

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1120 · function

```
FSimpleCurve * FCurveTableRowHandle::GetSimpleCurve(const FString & ContextString,bool bWarnIfNotFound) const
```

AST · строки 1120–1132

```
1122 Если (CurveTable == nullptr)
1124   Если (RowName != NAME_None)
1126     Вызывает UE_CLOGF(bWarnIfNotFound, LogCurveTable, Warning, "FCurveTableRowHandle::FindRow : No CurveTable for row %ls (%ls).", *RowName.ToString(), *ContextString)
1128   Возвращает nullptr
1131 Возвращает CurveTable->FindSimpleCurve(RowName, ContextString, bWarnIfNotFound)
```

<a id="sym-1323955"></a>

## FCurveTableRowHandle::Eval

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1134 · function

```
bool FCurveTableRowHandle::Eval(float XValue,float * YValue,const FString & ContextString) const
```

AST · строки 1134–1146

```
1136 Вызывает SCOPE_CYCLE_COUNTER(STAT_CurveTableRowHandleEval)
1138 Объявляет — FRealCurve* Curve = GetCurve(ContextString);
1139 Если (Curve != nullptr && YValue != nullptr)
1141   Записывает в *YValue значение Curve->Eval(XValue)
1142   Возвращает true
1145 Возвращает false
```

<a id="sym-1323956"></a>

## FCurveTableRowHandle::operator ==

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1148 · function

```
bool FCurveTableRowHandle::operator ==(const FCurveTableRowHandle & Other) const
```

AST · строки 1148–1151

```
1150 Возвращает ((Other.CurveTable == CurveTable) && (Other.RowName == RowName))
```

<a id="sym-1323957"></a>

## FCurveTableRowHandle::operator !=

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1153 · function

```
bool FCurveTableRowHandle::operator !=(const FCurveTableRowHandle & Other) const
```

AST · строки 1153–1156

```
1155 Возвращает ((Other.CurveTable != CurveTable) || (Other.RowName != RowName))
```

<a id="sym-1323958"></a>

## FCurveTableRowHandle::PostSerialize

Source/Runtime/Engine/Private/CurveTable.cpp, строка 1157 · function

```
void FCurveTableRowHandle::PostSerialize(const FArchive & Ar)
```

AST · строки 1157–1164

```
1159 Если (Ar.IsSaving() && !IsNull() && CurveTable)
1162   Вызывает Ar.MarkSearchableName(CurveTable, RowName)
```

<a id="sym-1323959"></a>

## UE::CubicBezier::SplitAt

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 10 · function

```
void UE::CubicBezier::SplitAt(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float t,FVector OutResult[5])
```

AST · строки 10–24

```
13 Объявляет — const FVector P01 = FMath::Lerp(P0, P1, t);
14 Объявляет — const FVector P12 = FMath::Lerp(P1, P2, t);
15 Объявляет — const FVector P23 = FMath::Lerp(P2, P3, t);
17 Записывает в OutResult[0] значение P01
18 Записывает в OutResult[1] значение FMath::Lerp(P01, P12, t)
20 Записывает в OutResult[3] значение FMath::Lerp(P12, P23, t)
21 Записывает в OutResult[4] значение P23
23 Записывает в OutResult[2] значение FMath::Lerp(OutResult[1], OutResult[3], t)
```

<a id="sym-1323960"></a>

## UE::CubicBezier::CalcBounds

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 26 · function

```
FBox UE::CubicBezier::CalcBounds(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3)
```

AST · строки 26–82

```
28 Объявляет — FBox Result(EForceInit::ForceInit);
31 Обновляет Result операцией += с P0
32 Обновляет Result операцией += с P3
36 Если (Result.IsInsideOrOn(P1) && Result.IsInsideOrOn(P2))
37   Возвращает Result
40 Объявляет — const FVector A = -3.0f * P0 + 9.0f * P1 - 9.0f * P2 + 3.0f * P3;
41 Объявляет — const FVector B = 6.0f * P0 - 12.0f * P1 + 6.0f * P2;
42 Объявляет — const FVector C = 3.0f * P1 - 3.0f * P0;
44 Цикл — for (int32 Axis = 0; Axis < 3; Axis++)
46   Объявляет — float Roots[2];
47   Объявляет — int32 RootNum = 0;
48   Если (FMath::IsNearlyZero(A[Axis]))
51     Если (!FMath::IsNearlyZero(B[Axis]))
53       Записывает в Roots[0] значение -C[Axis] / B[Axis]
54       Записывает в RootNum значение 1
57   Иначе
60     Объявляет — float Disc = B[Axis] * B[Axis] - 4.0f * C[Axis] * A[Axis];
61     Если (Disc > UE_KINDA_SMALL_NUMBER)
63       Записывает в Disc значение FMath::Sqrt(Disc)
64       Объявляет — const float Denom = 1.0f / (2.0f * A[Axis]);
65       Записывает в Roots[0] значение (-B[Axis] + Disc) * Denom
66       Записывает в Roots[1] значение (-B[Axis] - Disc) * Denom
67       Записывает в RootNum значение 2
70   Цикл — for (int32 i = 0; i < RootNum; i++)
73     Объявляет — const float t = Roots[i];
74     Если (t > UE_KINDA_SMALL_NUMBER && t < (1.0f - UE_KINDA_SMALL_NUMBER))
76       Обновляет Result операцией += с Eval(P0, P1, P2, P3, t)
81 Возвращает Result
```

<a id="sym-1323961"></a>

## UE::CubicBezier::ClosestPointApproximate

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 84 · function

```
void UE::CubicBezier::ClosestPointApproximate(const FVector & FromPoint,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,FVector & OutClosestPoint,float & OutClosestT,const int Steps)
```

AST · строки 84–118

```
86 Объявляет — float ClosestDistanceSqr = TNumericLimits<float>::Max();
87 Объявляет — FVector ClosestPoint = P0;
88 Объявляет — float ClosestT = 0.0f;
90 Объявляет — const int NumSteps = FMath::Max(1, Steps);
91 Объявляет — const float Step = 1.0f / (float)NumSteps;
93 Объявляет — FVector PrevPoint = P0;
95 Цикл — for (int j = 0; j < Steps; j++)
97   Объявляет — const float t = (float)(j + 1) * Step;
98   Объявляет — const FVector CurrPoint = Eval(P0, P1, P2, P3, t);
100   Объявляет — const FVector Closest = FMath::ClosestPointOnSegment(FromPoint, PrevPoint, CurrPoint);
102   Объявляет — const float DistanceSqr = FVector::DistSquared(Closest, FromPoint);
103   Если (DistanceSqr < ClosestDistanceSqr)
105     Записывает в ClosestDistanceSqr значение DistanceSqr
106     Записывает в ClosestPoint значение Closest
108     Объявляет — const float SegLengthSqr = FVector::DistSquared(PrevPoint, CurrPoint);
109     Объявляет — const float SegT = SegLengthSqr > UE_KINDA_SMALL_NUMBER ? FVector::DistSquared(PrevPoint, Closest) / SegLengthSqr : 0.0f;
110     Записывает в ClosestT значение (t - Step) + SegT * Step
113   Записывает в PrevPoint значение CurrPoint
116 Записывает в OutClosestPoint значение ClosestPoint
117 Записывает в OutClosestT значение ClosestT
```

<a id="sym-1323962"></a>

## UE::CubicBezier::SegmentClosestPointApproximate

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 120 · function

```
void UE::CubicBezier::SegmentClosestPointApproximate(const FVector & SegStart,const FVector & SegEnd,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,FVector & OutClosestPoint,float & OutClosestT,const int Steps)
```

AST · строки 120–156

```
122 Объявляет — float ClosestDistanceSqr = TNumericLimits<float>::Max();
123 Объявляет — FVector ClosestPoint = P0;
124 Объявляет — float ClosestT = 0.0f;
126 Объявляет — const int NumSteps = FMath::Max(1, Steps);
127 Объявляет — const float Step = 1.0f / (float)NumSteps;
129 Объявляет — FVector PrevPoint = P0;
131 Цикл — for (int j = 0; j < NumSteps; j++)
133   Объявляет — const float t = (float)(j + 1) * Step;
134   Объявляет — const FVector CurrPoint = Eval(P0, P1, P2, P3, t);
136   Объявляет — FVector Closest;
137   Объявляет — FVector SegClosest;
138   Вызывает FMath::SegmentDistToSegmentSafe(PrevPoint, CurrPoint, SegStart, SegEnd, Closest, SegClosest)
140   Объявляет — const float DistanceSqr = FVector::DistSquared(Closest, SegClosest);
141   Если (DistanceSqr < ClosestDistanceSqr)
143     Записывает в ClosestDistanceSqr значение DistanceSqr
144     Записывает в ClosestPoint значение Closest
146     Объявляет — const float SegLengthSqr = FVector::DistSquared(PrevPoint, CurrPoint);
147     Объявляет — const float SegT = SegLengthSqr > UE_KINDA_SMALL_NUMBER ? FVector::DistSquared(PrevPoint, Closest) / SegLengthSqr : 0.0f;
148     Записывает в ClosestT значение (t - Step) + SegT * Step
151   Записывает в PrevPoint значение CurrPoint
154 Записывает в OutClosestPoint значение ClosestPoint
155 Записывает в OutClosestT значение ClosestT
```

<a id="sym-1323963"></a>

## UE::CubicBezier::ArcLengthApproximate

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 158 · function

```
float UE::CubicBezier::ArcLengthApproximate(const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3)
```

AST · строки 158–163

```
160 Объявляет — FVector Result[5];
161 Вызывает SplitAt(P0, P1, P2, P3, 0.5f, Result)
162 Возвращает FVector::Dist(P0, Result[0]) + FVector::Dist(Result[1], Result[2]) + FVector::Dist(Result[2], Result[3]) + FVector::Dist(Result[3], Result[4]) + FVector::Dist(Result[4], P3)
```

<a id="sym-1323964"></a>

## UE::CubicBezier::TessellateRecursive

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 165 · function

```
void UE::CubicBezier::TessellateRecursive(TArray<FVector> & Output,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float ToleranceSqr,int Level,const int MaxLevel)
```

AST · строки 165–205

```
167 Если (Level >= MaxLevel)
169   Вызывает Output.Add(P3)
170   Завершает вызов без значения
174 Объявляет — FVector Dir = P3 - P0;
175 Если (Dir.IsNearlyZero())
177   Вызывает Output.Add(P3)
178   Завершает вызов без значения
182 Записывает в Dir значение Dir.GetUnsafeNormal()
183 Объявляет — const FVector RelP1 = P1 - P0;
184 Объявляет — const FVector RelP2 = P2 - P0;
185 Объявляет — const FVector ProjP1 = Dir * FVector::DotProduct(Dir, RelP1);
186 Объявляет — const FVector ProjP2 = Dir * FVector::DotProduct(Dir, RelP2);
187 Объявляет — const float DistP1Sqr = FVector::DistSquared(RelP1, ProjP1);
188 Объявляет — const float DistP2Sqr = FVector::DistSquared(RelP2, ProjP2);
189 Если (DistP1Sqr < ToleranceSqr && DistP2Sqr < ToleranceSqr)
191   Вызывает Output.Add(P3)
192   Завершает вызов без значения
196 Объявляет — const FVector P01 = FMath::Lerp(P0, P1, 0.5f);
197 Объявляет — const FVector P12 = FMath::Lerp(P1, P2, 0.5f);
198 Объявляет — const FVector P23 = FMath::Lerp(P2, P3, 0.5f);
199 Объявляет — const FVector P012 = FMath::Lerp(P01, P12, 0.5f);
200 Объявляет — const FVector P123 = FMath::Lerp(P12, P23, 0.5f);
201 Объявляет — const FVector P0123 = FMath::Lerp(P012, P123, 0.5f);
203 Вызывает TessellateRecursive(Output, P0, P01, P012, P0123, ToleranceSqr, Level + 1, MaxLevel)
204 Вызывает TessellateRecursive(Output, P0123, P123, P23, P3, ToleranceSqr, Level + 1, MaxLevel)
```

<a id="sym-1323965"></a>

## UE::CubicBezier::Tessellate

Source/Runtime/Engine/Private/Curves/BezierUtilities.cpp, строка 207 · function

```
void UE::CubicBezier::Tessellate(TArray<FVector> & Output,const FVector & P0,const FVector & P1,const FVector & P2,const FVector & P3,const float Tolerance,const int MaxLevel)
```

Передаёт управление TessellateRecursive с аргументами Output, P0, P1, P2, P3, Tolerance * Tolerance, 0, MaxLevel. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает TessellateRecursive(Output, P0, P1, P2, P3, Tolerance * Tolerance, 0, MaxLevel)
```

<a id="sym-1323966"></a>

## UCurveBase::UCurveBase

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 16 · function

```
UCurveBase::UCurveBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–18

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1323967"></a>

## UCurveBase::GetTimeRange

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 21 · function

```
void UCurveBase::GetTimeRange(float & MinTime,float & MaxTime) const
```

AST · строки 21–41

```
23 Объявляет — TArray<FRichCurveEditInfoConst, TInlineAllocator<16>> Curves;
24 Вызывает GetCurves(Curves)
26 Если (Curves.Num() > 0)
28   Вызывает check(Curves[0].CurveToEdit)
29   Вызывает Curves[0].CurveToEdit->GetTimeRange(MinTime, MaxTime)
31   Цикл — for (int32 i=1; i<Curves.Num(); i++)
33     Объявляет — float CurveMin, CurveMax;
34     Вызывает check(Curves[i].CurveToEdit != NULL)
35     Вызывает Curves[i].CurveToEdit->GetTimeRange(CurveMin, CurveMax)
37     Записывает в MinTime значение FMath::Min(CurveMin, MinTime)
38     Записывает в MaxTime значение FMath::Max(CurveMax, MaxTime)
```

<a id="sym-1323968"></a>

## UCurveBase::GetTimeRange

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 42 · function

```
void UCurveBase::GetTimeRange(double & MinTime,double & MaxTime) const
```

AST · строки 42–48

```
44 Объявляет — float Min = MinTime, Max = MaxTime;
45 Вызывает GetTimeRange(Min, Max)
46 Записывает в MinTime значение Min
47 Записывает в MaxTime значение Max
```

<a id="sym-1323969"></a>

## UCurveBase::GetValueRange

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 50 · function

```
void UCurveBase::GetValueRange(float & MinValue,float & MaxValue) const
```

AST · строки 50–70

```
52 Объявляет — TArray<FRichCurveEditInfoConst, TInlineAllocator<16>> Curves;
53 Вызывает GetCurves(Curves)
55 Если (Curves.Num() > 0)
57   Вызывает check(Curves[0].CurveToEdit)
58   Вызывает Curves[0].CurveToEdit->GetValueRange(MinValue, MaxValue)
60   Цикл — for (int32 i=1; i<Curves.Num(); i++)
62     Объявляет — float CurveMin, CurveMax;
63     Вызывает check(Curves[i].CurveToEdit != NULL)
64     Вызывает Curves[i].CurveToEdit->GetValueRange(CurveMin, CurveMax)
66     Записывает в MinValue значение FMath::Min(CurveMin, MinValue)
67     Записывает в MaxValue значение FMath::Max(CurveMax, MaxValue)
```

<a id="sym-1323970"></a>

## UCurveBase::GetValueRange

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 71 · function

```
void UCurveBase::GetValueRange(double & MinValue,double & MaxValue) const
```

AST · строки 71–77

```
73 Объявляет — float Min = MinValue, Max = MaxValue;
74 Вызывает GetValueRange(Min, Max)
75 Записывает в MinValue значение Min
76 Записывает в MaxValue значение Max
```

<a id="sym-1323971"></a>

## UCurveBase::ModifyOwner

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 79 · function

```
void UCurveBase::ModifyOwner()
```

Передаёт управление Modify с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Modify(true)
```

<a id="sym-1323972"></a>

## UCurveBase::GetOwners

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 84 · function

```
TArray<const UObject * > UCurveBase::GetOwners() const
```

AST · строки 84–90

```
86 Объявляет — TArray<const UObject*> Owners;
87 Вызывает Owners.Add(this)
89 Возвращает Owners
```

<a id="sym-1323973"></a>

## UCurveBase::MakeTransactional

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 93 · function

```
void UCurveBase::MakeTransactional()
```

AST · строки 93–96

```
95 Вызывает SetFlags(GetFlags() | RF_Transactional)
```

<a id="sym-1323974"></a>

## UCurveBase::SetOnCurveChangedIsInteractive

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 99 · function

```
void UCurveBase::SetOnCurveChangedIsInteractive(bool bInteractive)
```

AST · строки 99–104

```
101 Ветка препроцессора — #if WITH_EDITOR
102   Записывает в bOnCurveUpdateInteractive значение bInteractive
```

<a id="sym-1323975"></a>

## UCurveBase::OnCurveChanged

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 106 · function

```
void UCurveBase::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 106–114

```
108 Ветка препроцессора — #if WITH_EDITOR
111   Объявляет — EPropertyChangeType::Type ChangeType = bOnCurveUpdateInteractive ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet;
112   Вызывает OnUpdateCurve.Broadcast(this, ChangeType)
```

<a id="sym-1323976"></a>

## UCurveBase::ResetCurve

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 117 · function

```
void UCurveBase::ResetCurve()
```

AST · строки 117–128

```
119 Объявляет — TArray<FRichCurveEditInfo> Curves = GetCurves();
121 Цикл — for (int32 CurveIdx=0; CurveIdx<Curves.Num(); CurveIdx++)
123   Если (Curves[CurveIdx].CurveToEdit != NULL)
125     Вызывает Curves[CurveIdx].CurveToEdit->Reset()
```

<a id="sym-1323977"></a>

## UCurveBase::CreateCurveFromCSVString

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 131 · function

```
TArray<FString> UCurveBase::CreateCurveFromCSVString(const FString & InString)
```

AST · строки 131–191

```
134 Объявляет — TArray<FString> OutProblems;
136 Объявляет — TArray<FRichCurveEditInfo> Curves = GetCurves();
137 Объявляет — const int32 NumCurves = Curves.Num();
139 Объявляет — const FCsvParser Parser(InString);
140 Объявляет — const FCsvParser::FRows& Rows = Parser.GetRows();
142 Если (Rows.Num() == 0)
144   Вызывает OutProblems.Add(FString("No data."))
145   Возвращает OutProblems
149 Вызывает ResetCurve()
152 Цикл — for (int32 RowIdx=0; RowIdx<Rows.Num(); RowIdx++)
154   Объявляет — const TArray<const TCHAR*>& Cells = Rows[RowIdx];
155   Объявляет — const int32 NumCells = Cells.Num();
158   Если (NumCells < 2)
160     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' has less than 2 cells."), RowIdx))
161     Переходит к следующей итерации — continue;
164   Объявляет — float Time = FCString::Atof(Cells[0]);
166   Цикл — for (int32 CellIdx=1; CellIdx<NumCells && CellIdx<(NumCurves+1); CellIdx++)
168     Объявляет — FRealCurve* Curve = Curves[CellIdx-1].CurveToEdit;
169     Если (Curve != NULL)
171       Объявляет — FKeyHandle KeyHandle = Curve->AddKey(Time, FCString::Atof(Cells[CellIdx]));
172       Вызывает Curve->SetKeyInterpMode(KeyHandle, RCIM_Linear)
176   Если (NumCells > (NumCurves + 1))
179     Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' has too many cells for the curve(s)."), RowIdx))
181   Иначе
181     Если (NumCells < (NumCurves + 1))
184       Вызывает OutProblems.Add(FString::Printf(TEXT("Row '%d' has too few cells for the curve(s)."), RowIdx))
188 Вызывает Modify(true)
190 Возвращает OutProblems
```

<a id="sym-1323978"></a>

## UCurveBase::ImportFromJSONString

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 193 · function

```
void UCurveBase::ImportFromJSONString(const FString & InString,TArray<FString> & OutProblems)
```

AST · строки 193–222

```
195 Объявляет — TSharedPtr<FJsonObject> JsonObject;
197 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(InString);
198 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
200   Вызывает OutProblems.Add(FString::Printf(TEXT("Failed to parse the JSON data. Error: %s"), *JsonReader->GetErrorMessage()))
201   Завершает вызов без значения
205 Объявляет — const TSharedRef<FJsonObject> BackupJSONObject = MakeShared<FJsonObject>();
206 Если (!FJsonObjectConverter::UStructToJsonAttributes(GetClass(), this, BackupJSONObject))
208   Вызывает OutProblems.Add(FString::Printf(TEXT("Failed to backup existing data before import.")))
209   Завершает вызов без значения
212 Если (!FJsonObjectConverter::JsonAttributesToUStruct(JsonObject->Values, GetClass(), this, 0, CPF_Deprecated | CPF_Transient, true))
215   Вызывает FJsonObjectConverter::JsonAttributesToUStruct(BackupJSONObject->Values, GetClass(), this, 0, CPF_Deprecated | CPF_Transient, true)
217   Вызывает OutProblems.Add(FString::Printf(TEXT("Failed to import JSON data. Check logs for details.")))
218   Завершает вызов без значения
221 Вызывает Modify(true)
```

<a id="sym-1323979"></a>

## UCurveBase::ExportAsJSONString

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 224 · function

```
FString UCurveBase::ExportAsJSONString() const
```

AST · строки 224–234

```
226 Объявляет — FString Result;
227 Объявляет — const TSharedRef<FJsonObject> JSONObject = MakeShared<FJsonObject>();
228 Если (FJsonObjectConverter::UStructToJsonAttributes(GetClass(), this, JSONObject, 0, CPF_Deprecated | CPF_Transient))
230   Объявляет — const TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&Result);
231   Вызывает FJsonSerializer::Serialize(JSONObject, JsonWriter)
233 Возвращает Result
```

<a id="sym-1323980"></a>

## UCurveBase::GetAssetRegistryTags

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 240 · function

```
void UCurveBase::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 240–248

```
242 Если (AssetImportData)
244   Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
247 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1323981"></a>

## UCurveBase::PostInitProperties

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 250 · function

```
void UCurveBase::PostInitProperties()
```

AST · строки 250–258

```
252 Если (IsAsset())
254   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
257 Вызывает Super::PostInitProperties()
```

<a id="sym-1323982"></a>

## UCurveBase::PostLoad

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 260 · function

```
void UCurveBase::PostLoad()
```

AST · строки 260–276

```
262 Вызывает Super::PostLoad()
264 Если (!IsAsset() && AssetImportData)
267   Записывает в AssetImportData значение nullptr
270 Если (!ImportPath_DEPRECATED.IsEmpty() && AssetImportData)
272   Объявляет — FAssetImportInfo Info;
273   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(ImportPath_DEPRECATED))
274   Записывает в AssetImportData->SourceData значение MoveTemp(Info)
```

<a id="sym-1323983"></a>

## UCurveBase::PostEditChangeProperty

Source/Runtime/Engine/Private/Curves/CurveBase.cpp, строка 281 · function

```
void UCurveBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 281–286

```
283 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
285 Вызывает OnUpdateCurve.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-1323984"></a>

## UDEPRECATED_CurveEdPresetCurve::UDEPRECATED_CurveEdPresetCurve

Source/Runtime/Engine/Private/Curves/CurveEdPresetCurve.cpp, строка 15 · function

```
UDEPRECATED_CurveEdPresetCurve::UDEPRECATED_CurveEdPresetCurve(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1323985"></a>

## UE::Curves::SolveCubic

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 10 · function

```
int32 UE::Curves::SolveCubic(double Coeff[4],double Solution[3])
```

AST · строки 10–79

```
12 Объявляет — auto Cbrt = [](double x) -> double { return ((x) > 0.0 ? pow((x), 1.0 / 3.0) : ((x) < 0.0 ? -pow((double)-(x), 1.0 / 3.0) : 0.0)); };
16 Объявляет — int32 NumSolutions = 0;
19 Объявляет — double Denominator = (Coeff[3] != 0.0) ? Coeff[3] : UE_DOUBLE_SMALL_NUMBER * UE_DOUBLE_SMALL_NUMBER;
20 Объявляет — double A = Coeff[2] / Denominator;
21 Объявляет — double B = Coeff[1] / Denominator;
22 Объявляет — double C = Coeff[0] / Denominator;
25 Объявляет — double SqOfA = A * A;
26 Объявляет — double P = 1.0 / 3 * (-1.0 / 3 * SqOfA + B);
27 Объявляет — double Q = 1.0 / 2 * (2.0 / 27 * A * SqOfA - 1.0 / 3 * A * B + C);
30 Объявляет — double CubeOfP = P * P * P;
31 Объявляет — double D = Q * Q + CubeOfP;
32 Если (FMath::IsNearlyZero(D))
35   Если (FMath::IsNearlyZero(Q))
37     Записывает в Solution[0] значение 0
38     Записывает в NumSolutions значение 1
41   Иначе
43     Объявляет — double U = Cbrt(-Q);
44     Записывает в Solution[0] значение 2 * U
45     Записывает в Solution[1] значение -U
46     Записывает в NumSolutions значение 2
50 Иначе
50   Если (D < 0)
52     Объявляет — double Phi = 1.0 / 3 * acos(-Q / sqrt(-CubeOfP));
53     Объявляет — double T = 2 * sqrt(-P);
55     Записывает в Solution[0] значение T * cos(Phi)
56     Записывает в Solution[1] значение -T * cos(Phi + UE_DOUBLE_PI / 3)
57     Записывает в Solution[2] значение -T * cos(Phi - UE_DOUBLE_PI / 3)
58     Записывает в NumSolutions значение 3
61   Иначе
63     Объявляет — double SqrtD = sqrt(D);
64     Объявляет — double U = Cbrt(SqrtD - Q);
65     Объявляет — double V = -Cbrt(SqrtD + Q);
67     Записывает в Solution[0] значение U + V
68     Записывает в NumSolutions значение 1
72 Объявляет — double Sub = 1.0 / 3 * A;
73 Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
75   Обновляет Solution[Index] операцией -= с Sub
78 Возвращает NumSolutions
```

<a id="sym-1323986"></a>

## UE::Curves::SolveCubic::__anond52f52fc0102

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 13 · function

```
double UE::Curves::SolveCubic::__anond52f52fc0102(double x)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — []
14 Возвращает ((x) > 0.0 ? pow((x), 1.0 / 3.0) : ((x) < 0.0 ? -pow((double)-(x), 1.0 / 3.0) : 0.0))
```

<a id="sym-1323987"></a>

## UE::Curves::BezierToPower

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 81 · function

```
void UE::Curves::BezierToPower(double A1,double B1,double C1,double D1,double * A2,double * B2,double * C2,double * D2)
```

AST · строки 81–91

```
83 Объявляет — double A = B1 - A1;
84 Объявляет — double B = C1 - B1;
85 Объявляет — double C = D1 - C1;
86 Объявляет — double D = B - A;
87 Записывает в *A2 значение C - B - D
88 Записывает в *B2 значение 3.0 * D
89 Записывает в *C2 значение 3.0 * A
90 Записывает в *D2 значение A1
```

<a id="sym-1323988"></a>

## UE::Curves::WeightedEvalForTwoKeys

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 93 · function

```
float UE::Curves::WeightedEvalForTwoKeys(float Key1Value,float Key1Time,float Key1LeaveTangent,float Key1LeaveTangentWeight,ERichCurveTangentWeightMode Key1TangentWeightMode,float Key2Value,float Key2Time,float Key2ArriveTangent,float Key2ArriveTangentWeight,ERichCurveTangentWeightMode Key2TangentWeightMode,float InTime)
```

AST · строки 93–191

```
98 Объявляет — const float Diff = Key2Time - Key1Time;
99 Объявляет — const float Alpha = (InTime - Key1Time) / Diff;
100 Объявляет — const float OneThird = 1.0f / 3.0f;
101 Объявляет — const double Time1 = Key1Time;
102 Объявляет — const double Time2 = Key2Time;
103 Объявляет — const float X = Time2 - Time1;
104 Объявляет — float CosAngle, SinAngle;
105 Объявляет — float Angle = FMath::Atan(Key1LeaveTangent);
106 Вызывает FMath::SinCos(&SinAngle, &CosAngle, Angle)
107 Объявляет — float LeaveWeight;
108 Если (Key1TangentWeightMode == RCTWM_WeightedNone || Key1TangentWeightMode == RCTWM_WeightedArrive)
110   Объявляет — const float LeaveTangentNormalized = Key1LeaveTangent;
111   Объявляет — const float Y = LeaveTangentNormalized * X;
112   Записывает в LeaveWeight значение FMath::Sqrt(X * X + Y * Y) * OneThird
114 Иначе
116   Записывает в LeaveWeight значение Key1LeaveTangentWeight
118 Объявляет — const float Key1TanX = CosAngle * LeaveWeight + Time1;
119 Объявляет — const float Key1TanY = SinAngle * LeaveWeight + Key1Value;
121 Записывает в Angle значение FMath::Atan(Key2ArriveTangent)
122 Вызывает FMath::SinCos(&SinAngle, &CosAngle, Angle)
123 Объявляет — float ArriveWeight;
124 Если (Key2TangentWeightMode == RCTWM_WeightedNone || Key2TangentWeightMode == RCTWM_WeightedLeave)
126   Объявляет — const float ArriveTangentNormalized = Key2ArriveTangent;
127   Объявляет — const float Y = ArriveTangentNormalized * X;
128   Записывает в ArriveWeight значение FMath::Sqrt(X * X + Y * Y) * OneThird
130 Иначе
132   Записывает в ArriveWeight значение Key2ArriveTangentWeight
134 Объявляет — const float Key2TanX = -CosAngle * ArriveWeight + Time2;
135 Объявляет — const float Key2TanY = -SinAngle * ArriveWeight + Key2Value;
138 Объявляет — const float RangeX = Time2 - Time1;
140 Объявляет — const float Dx1 = Key1TanX - Time1;
141 Объявляет — const float Dx2 = Key2TanX - Time1;
144 Объявляет — const float NormalizedX1 = Dx1 / RangeX;
145 Объявляет — const float NormalizedX2 = Dx2 / RangeX;
147 Объявляет — double Coeff[4];
148 Объявляет — double Results[3];
151 Вызывает BezierToPower( 0.0, NormalizedX1, NormalizedX2, 1.0, &(Coeff[3]), &(Coeff[2]), &(Coeff[1]), &(Coeff[0]) )
156 Записывает в Coeff[0] значение Coeff[0] - Alpha
158 Объявляет — const int32 NumResults = SolveCubic(Coeff, Results);
159 Объявляет — double NewInterp = Alpha;
160 Если (NumResults == 1)
162   Записывает в NewInterp значение Results[0]
164 Иначе
166   Записывает в NewInterp значение TNumericLimits<double>::Lowest()
167   Перебор — for (double Result : Results)
169     Если ((Result > 0.0 || FMath::IsNearlyEqual(Result, 0.0)) && (Result < 1.0 || FMath::IsNearlyEqual(Result, 1.0)))
171       Если (NewInterp < 0.0 || Result > NewInterp)
173         Записывает в NewInterp значение Result
178   Если (NewInterp == TNumericLimits<double>::Lowest())
180     Записывает в NewInterp значение 0.0
185 Объявляет — const float P0 = Key1Value;
186 Объявляет — const float P1 = Key1TanY;
187 Объявляет — const float P3 = Key2Value;
188 Объявляет — const float P2 = Key2TanY;
190 Возвращает BezierInterp(P0, P1, P2, P3, NewInterp)
```

<a id="sym-1323989"></a>

## UE::Curves::IsItNotWeighted

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 193 · function

```
bool UE::Curves::IsItNotWeighted(const FRichCurveKey & Key1,const FRichCurveKey & Key2)
```

AST · строки 193–197

```
195 Возвращает ((Key1.TangentWeightMode == RCTWM_WeightedNone || Key1.TangentWeightMode == RCTWM_WeightedArrive) && (Key2.TangentWeightMode == RCTWM_WeightedNone || Key2.TangentWeightMode == RCTWM_WeightedLeave))
```

<a id="sym-1323990"></a>

## UE::Curves::IsWeighted

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 199 · function

```
bool UE::Curves::IsWeighted(const FRichCurveKey & Key1,const FRichCurveKey & Key2)
```

AST · строки 199–203

```
201 Возвращает (Key1.TangentMode != RCTM_None && (Key1.TangentWeightMode == RCTWM_WeightedBoth || Key1.TangentWeightMode == RCTWM_WeightedLeave)) && (Key2.TangentMode != RCTM_None && (Key2.TangentWeightMode == RCTWM_WeightedBoth || Key2.TangentWeightMode == RCTWM_WeightedArrive))
```

<a id="sym-1323991"></a>

## UE::Curves::EvalForTwoKeys

Source/Runtime/Engine/Private/Curves/CurveEvaluation.cpp, строка 205 · function

```
float UE::Curves::EvalForTwoKeys(const FRichCurveKey & Key1,const FRichCurveKey & Key2,const float InTime)
```

AST · строки 205–250

```
207 Объявляет — const float Diff = Key2.Time - Key1.Time;
209 Если (Diff > 0.f)
211   Если (Key1.InterpMode != RCIM_Constant)
213     Объявляет — const float Alpha = (InTime - Key1.Time) / Diff;
214     Объявляет — const float P0 = Key1.Value;
215     Объявляет — const float P3 = Key2.Value;
217     Если (Key1.InterpMode == RCIM_Linear)
219       Возвращает FMath::Lerp(P0, P3, Alpha)
221     Иначе
223       Если (IsItNotWeighted(Key1,Key2))
225         Объявляет — const float OneThird = 1.0f / 3.0f;
226         Объявляет — const float P1 = P0 + (Key1.LeaveTangent * Diff * OneThird);
227         Объявляет — const float P2 = P3 - (Key2.ArriveTangent * Diff * OneThird);
229         Возвращает BezierInterp(P0, P1, P2, P3, Alpha)
232       Иначе
234         Возвращает WeightedEvalForTwoKeys( Key1.Value, Key1.Time, Key1.LeaveTangent, Key1.LeaveTangentWeight, Key1.TangentWeightMode, Key2.Value, Key2.Time, Key2.ArriveTangent, Key2.ArriveTangentWeight, Key2.TangentWeightMode, InTime)
241   Иначе
243     Возвращает InTime < Key2.Time ? Key1.Value : Key2.Value
246 Иначе
248   Возвращает Key1.Value
```

<a id="sym-1323992"></a>

## FRuntimeFloatCurve::FRuntimeFloatCurve

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 11 · function

```
FRuntimeFloatCurve::FRuntimeFloatCurve()
```

AST · строки 11–14

```
12 Инициализирует — : ExternalCurve(nullptr)
13 Пустое тело функции.
```

<a id="sym-1323993"></a>

## FRuntimeFloatCurve::GetRichCurve

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 16 · function

```
FRichCurve * FRuntimeFloatCurve::GetRichCurve()
```

AST · строки 16–26

```
18 Если (ExternalCurve != nullptr)
20   Возвращает &(ExternalCurve->FloatCurve)
22 Иначе
24   Возвращает &EditorCurveData
```

<a id="sym-1323994"></a>

## FRuntimeFloatCurve::GetRichCurveConst

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 28 · function

```
const FRichCurve * FRuntimeFloatCurve::GetRichCurveConst() const
```

AST · строки 28–38

```
30 Если (ExternalCurve != nullptr)
32   Возвращает &(ExternalCurve->FloatCurve)
34 Иначе
36   Возвращает &EditorCurveData
```

<a id="sym-1323995"></a>

## UCurveFloat::UCurveFloat

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 40 · function

```
UCurveFloat::UCurveFloat(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–43

```
41 Инициализирует — : Super(ObjectInitializer)
42 Пустое тело функции.
```

<a id="sym-1323996"></a>

## UCurveFloat::GetFloatValue

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 45 · function

```
float UCurveFloat::GetFloatValue(float InTime) const
```

Возвращает результат FloatCurve.Eval с аргументами InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FloatCurve.Eval(InTime)
```

<a id="sym-1323997"></a>

## UCurveFloat::GetCurves

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 50 · function

```
TArray<FRichCurveEditInfoConst> UCurveFloat::GetCurves() const
```

AST · строки 50–55

```
52 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
53 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurve))
54 Возвращает Curves
```

<a id="sym-1323998"></a>

## UCurveFloat::GetCurves

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 57 · function

```
void UCurveFloat::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 57–60

```
59 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurve))
```

<a id="sym-1323999"></a>

## UCurveFloat::GetCurves

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 62 · function

```
TArray<FRichCurveEditInfo> UCurveFloat::GetCurves()
```

AST · строки 62–67

```
64 Объявляет — TArray<FRichCurveEditInfo> Curves;
65 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurve, FName(*GetName())))
66 Возвращает Curves
```

<a id="sym-1324000"></a>

## UCurveFloat::IsValidCurve

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 69 · function

```
bool UCurveFloat::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 69–72

```
71 Возвращает CurveInfo.CurveToEdit == &FloatCurve
```

